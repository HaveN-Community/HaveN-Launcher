//! Realm updates on Discord. A channel's own link (a webhook) is enough to post there; the HaveN bot's link can also send DMs, to the
//! people who asked the bot for them. The link is a key: it lies in the Mac's keychain, it is never shown again, and never in a
//! program's arguments, where other programs could read it. Nothing goes out by itself.

use serde_json::{json, Value};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;
type Answer<T> = Result<T, String>;

const DISCORD: &str = "https://discord.com/api/v10";
const SERVICE: &str = "HaveN Launcher Discord";
pub const TITLE: usize = 200;
pub const TEXT: usize = 1800;

#[derive(Debug, PartialEq, Clone)]
struct Link {
    id: String,
    key: String,
    /// the HaveN bot that made this link and listens to it
    bot: Option<String>,
}
/// https://discord.com/api/webhooks/<number>/<key>, and "#haven-<the bot's number>" behind it when the bot made it
fn read(text: &str) -> Option<Link> {
    let (link, bot) = text.trim().split_once("#haven-").map_or((text.trim(), None), |(l, b)| (l, Some(b)));
    let rest = link.strip_prefix("https://")?;
    let (host, path) = rest.split_once('/')?;
    if !["discord.com", "discordapp.com", "ptb.discord.com", "canary.discord.com"].contains(&host) {
        return None;
    }
    let mut parts: Vec<_> = path.trim_end_matches('/').split('/').collect();
    if parts.get(1).is_some_and(|v| v.len() > 1 && v.starts_with('v') && v[1..].bytes().all(|b| b.is_ascii_digit())) {
        parts.remove(1);
    }
    let [api, hooks, id, key] = parts[..] else { return None };
    let number = |t: &str| (17..=20).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_digit());
    let fine = api == "api" && hooks == "webhooks" && number(id) && (40..=120).contains(&key.len()) && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') && bot.is_none_or(number);
    fine.then(|| Link { id: id.into(), key: key.into(), bot: bot.map(String::from) })
}

/// one question to Discord. The address goes to curl on its input, not as an argument
fn call(base: &str, l: &Link, method: &str, more: &str, body: Option<&Value>) -> Answer<Value> {
    let quoted = |t: &str| format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\""));
    let mut how = format!("url = {}\nrequest = {method}\nsilent\nmax-time = 20\nuser-agent = \"HaveN-Launcher\"\nwrite-out = \"\\n%{{http_code}}\"\n", quoted(&format!("{base}/webhooks/{}/{}{more}", l.id, l.key)));
    if let Some(b) = body {
        how += &format!("header = \"Content-Type: application/json\"\ndata-raw = {}\n", quoted(&b.to_string()));
    }
    let mut c = Command::new("/usr/bin/curl").args(["-q", "--config", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_| "I couldn't reach Discord.")?;
    c.stdin.take().unwrap().write_all(how.as_bytes()).map_err(|_| "I couldn't reach Discord.")?;
    let out = c.wait_with_output().map_err(|_| "I couldn't reach Discord.")?;
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    let (text, code) = said.rsplit_once('\n').unwrap_or(("", "0"));
    match code.trim().parse::<u16>().unwrap_or(0) {
        200..=299 => Ok(serde_json::from_str(text).unwrap_or(Value::Null)),
        401 | 403 | 404 => Err("This Discord link does not work any more. Make a new one and connect it again.".into()),
        429 => Err("Discord asks us to wait a moment. Try again in a minute.".into()),
        0 => Err("I couldn't reach Discord. Check your internet.".into()),
        code => Err(format!("Discord did not take it ({code}). Nothing was sent.")),
    }
}

fn note() -> PathBuf {
    super::home().join("Library/Application Support/HaveN Launcher/discord.json")
}
fn keychain(words: &str) -> Answer<String> {
    let mut c = Command::new("/usr/bin/security").arg("-i").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_| "I couldn't open your keychain.")?;
    c.stdin.take().unwrap().write_all(format!("{words}\n").as_bytes()).map_err(|_| "I couldn't open your keychain.")?;
    let out = c.wait_with_output().map_err(|_| "I couldn't open your keychain.")?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}
fn keep(service: &str, l: &Link) -> Answer<()> {
    let whole = format!("{DISCORD}/webhooks/{}/{}{}", l.id, l.key, l.bot.as_ref().map(|b| format!("#haven-{b}")).unwrap_or_default());
    // (everything in it is letters, numbers and a few signs: read() let nothing else in)
    keychain(&format!("add-generic-password -U -a launcher -s \"{service}\" -w \"{whole}\""))?;
    (kept(service).as_ref() == Some(l)).then_some(()).ok_or("I couldn't keep the link in your keychain.".into())
}
fn kept(service: &str) -> Option<Link> {
    read(&keychain(&format!("find-generic-password -a launcher -s \"{service}\" -w")).ok()?)
}
fn drop_it(service: &str) -> Answer<()> {
    keychain(&format!("delete-generic-password -a launcher -s \"{service}\"")).map(|_| ())
}

/// what the page may know: where it goes, and whether the bot is there for DMs
pub fn look() -> Value {
    std::fs::read(note()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null)
}
pub fn connect(text: &str) -> Answer<Value> {
    let l = read(text).ok_or("That is not a Discord link for messages. It begins with https://discord.com/api/webhooks/")?;
    let told = call(DISCORD, &l, "GET", "", None)?;
    let about = json!({ "name": told["name"].as_str().unwrap_or("your channel"), "bot": l.bot.is_some() });
    keep(SERVICE, &l)?;
    let file = note();
    let _ = file.parent().map(std::fs::create_dir_all);
    std::fs::write(file, about.to_string()).map_err(|_| "I couldn't remember that.")?;
    Ok(about)
}
pub fn forget() -> Answer<()> {
    drop_it(SERVICE)?;
    let _ = std::fs::remove_file(note());
    Ok(())
}

/// the message as Discord takes it. For the bot it also says where it wants to go, and it can ping nobody but the bot
fn message(l: &Link, title: &str, text: &str, channel: bool, dms: bool, once: &str) -> Value {
    let mut card = json!({ "title": title, "description": text, "color": 0x7d8ff2 });
    match &l.bot {
        None => json!({ "embeds": [card], "allowed_mentions": { "parse": [] } }),
        Some(b) => {
            card["footer"] = json!({ "text": format!("launcher {once}{}{}", if channel { " channel" } else { "" }, if dms { " dms" } else { "" }) });
            json!({ "content": format!("<@{b}>"), "embeds": [card], "allowed_mentions": { "users": [b] } })
        }
    }
}
fn send_with(base: &str, l: &Link, title: &str, text: &str, channel: bool, dms: bool, pause: Duration) -> Answer<String> {
    let (title, text) = (title.trim(), text.trim());
    if title.is_empty() && text.is_empty() {
        return Err("Write something first.".into());
    }
    if title.chars().count() > TITLE || text.chars().count() > TEXT {
        return Err("That is too long. Make it a bit shorter.".into());
    }
    if l.bot.is_none() && dms {
        return Err("Only the HaveN bot can send DMs. Connect its link first.".into());
    }
    if l.bot.is_some() && !channel && !dms {
        return Err("Pick where it goes first.".into());
    }
    let once = format!("{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    let sent = call(base, l, "POST", "?wait=true", Some(&message(l, title, text, channel, dms, &once)))?;
    if l.bot.is_none() {
        return Ok("It is in your channel.".into());
    }
    // (the bot writes under it what became of it)
    let id = sent["id"].as_str().filter(|i| i.bytes().all(|b| b.is_ascii_digit())).unwrap_or("0");
    for _ in 0..8 {
        std::thread::sleep(pause);
        if let Ok(now) = call(base, l, "GET", &format!("/messages/{id}"), None) {
            if let Some(said) = now["embeds"][0]["footer"]["text"].as_str().and_then(|t| t.strip_prefix("done: ")) {
                return Ok(said.to_string());
            }
        }
    }
    Err("The bot got it but does not answer. Look in your staff channel before you send it again.".into())
}
pub fn send(title: &str, text: &str, channel: bool, dms: bool) -> Answer<String> {
    let l = kept(SERVICE).ok_or("Connect Discord first.")?;
    send_with(DISCORD, &l, title, text, channel, dms, Duration::from_millis(1200))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read};

    const KEY: &str = "abcdefghijklmnopqrstuvwxyz_ABCDEFGHIJKLMNOPQRSTUVWXYZ-0123456789";
    fn link(bot: Option<&str>) -> Link { Link { id: "123456789012345678".into(), key: KEY.into(), bot: bot.map(String::from) } }

    #[test]
    fn takes_only_real_links() {
        let l = format!("https://discord.com/api/webhooks/123456789012345678/{KEY}");
        assert_eq!(read(&format!("  {l}/ ")), Some(link(None)));
        assert_eq!(read(&l.replace("/api/", "/api/v10/").replace("discord.com", "canary.discord.com")), Some(link(None)));
        assert_eq!(read(&format!("{l}#haven-900000000000000009")), Some(link(Some("900000000000000009"))));
        for bad in [l.replace("https", "http"), l.replace("discord.com", "discord.com.evil.net"), l.replace("discord.com", "me@discord.com"), format!("{l}/github"), format!("{l}\" x"), format!("{l}#haven-1"), l.replace("webhooks", "users"), String::new()] {
            assert_eq!(read(&bad), None, "{bad}");
        }
    }

    /// a Discord of our own on this Mac: answers each question with the next of these, and tells what was asked
    fn discord(answers: Vec<(u16, &'static str)>) -> (String, std::thread::JoinHandle<Vec<(String, String)>>) {
        let ear = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", ear.local_addr().unwrap());
        (at, std::thread::spawn(move || answers.into_iter().map(|(code, body)| {
            let (mut s, _) = ear.accept().unwrap();
            let mut r = BufReader::new(s.try_clone().unwrap());
            let (mut first, mut long) = (String::new(), 0);
            r.read_line(&mut first).unwrap();
            loop {
                let mut line = String::new();
                r.read_line(&mut line).unwrap();
                if let Some(n) = line.to_lowercase().strip_prefix("content-length:") { long = n.trim().parse().unwrap(); }
                if line.trim().is_empty() { break; }
            }
            let mut got = vec![0; long];
            r.read_exact(&mut got).unwrap();
            write!(s, "HTTP/1.1 {code} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
            (first.trim().to_string(), String::from_utf8(got).unwrap())
        }).collect()))
    }
    const NOW: Duration = Duration::from_millis(1);

    #[test]
    fn posts_into_a_channel() {
        let (at, asked) = discord(vec![(200, "{\"id\":\"1\"}")]);
        let text = "New crops!\n\"Quotes\" \\ and @everyone § ✓";
        assert_eq!(send_with(&at, &link(None), " Update 0.1.19 ", text, true, false, NOW).unwrap(), "It is in your channel.");
        let (first, body) = asked.join().unwrap().remove(0);
        assert_eq!(first, format!("POST /webhooks/123456789012345678/{KEY}?wait=true HTTP/1.1"));
        let body: Value = serde_json::from_str(&body).unwrap();
        assert_eq!((&body["embeds"][0]["title"], &body["embeds"][0]["description"], &body["allowed_mentions"]), (&json!("Update 0.1.19"), &json!(text), &json!({ "parse": [] })));
    }

    #[test]
    fn asks_the_bot_and_hears_what_it_did() {
        let (at, asked) = discord(vec![(200, "{\"id\":\"55\"}"), (200, "{\"embeds\":[{\"footer\":{\"text\":\"launcher 1 channel\"}}]}"), (200, "{\"embeds\":[{\"footer\":{\"text\":\"done: It is posted.\"}}]}")]);
        assert_eq!(send_with(&at, &link(Some("900000000000000009")), "Hi", "", true, true, NOW).unwrap(), "It is posted.");
        let all = asked.join().unwrap();
        let body: Value = serde_json::from_str(&all[0].1).unwrap();
        assert!(body["content"] == "<@900000000000000009>" && body["embeds"][0]["footer"]["text"].as_str().unwrap().ends_with(" channel dms"));
        assert!(all[1].0.contains("/messages/55 "));
    }

    #[test]
    fn says_what_is_wrong() {
        let (at, asked) = discord(vec![(404, "{}"), (429, "{}"), (500, "")]);
        for want in ["any more", "wait a moment", "(500)"] {
            assert!(send_with(&at, &link(None), "a", "", true, false, NOW).unwrap_err().contains(want), "{want}");
        }
        asked.join().unwrap();
        for (title, text, channel, dms) in [("", "  ", true, false), ("a", &*"x".repeat(TEXT + 1), true, false), ("a", "", true, true)] {
            assert!(send_with("http://127.0.0.1:1", &link(None), title, text, channel, dms, NOW).is_err());
        }
        assert!(send_with("http://127.0.0.1:1", &link(Some("900000000000000009")), "a", "", false, false, NOW).unwrap_err().contains("where"));
        assert!(send_with("http://127.0.0.1:1", &link(None), "a", "", true, false, NOW).unwrap_err().contains("internet"));
    }

    /// the Mac's real keychain, with a made-up link under a name of its own, which is gone again afterwards
    #[test]
    #[ignore = "writes one made-up entry into the keychain and takes it out again"]
    fn real_keychain() {
        const HERE: &str = "HaveN Launcher test";
        keep(HERE, &link(Some("900000000000000009"))).unwrap();
        assert_eq!(kept(HERE), Some(link(Some("900000000000000009"))));
        keep(HERE, &link(None)).unwrap();
        assert_eq!(kept(HERE), Some(link(None)));
        drop_it(HERE).unwrap();
        assert_eq!(kept(HERE), None);
    }
}
