//! The chat at the window's right side: one channel of the HaveN Discord, picked by its owner, and what players write from here. The HaveN bot
//! passes it on. Reading needs nothing. To write, a player types a code into Discord once; from then on the bot knows this launcher by a key
//! that is made here by chance, lies in a file only this Mac's user can read, and says nothing about the player or the Mac.

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use crate::safe::Held;

/// whether it is to be seen right now. When it is not, nothing is asked
static SHOWN: AtomicBool = AtomicBool::new(false);
static NOW: Mutex<Value> = Mutex::new(Value::Null);

/// where the bot listens. Empty until it has an address
fn place() -> Option<String> {
    #[cfg(debug_assertions)]
    if let Ok(p) = std::env::var("HAVEN_CHAT") {
        return Some(p);
    }
    let realm: Value = serde_json::from_str(include_str!("../../ui/content/realm.json")).ok()?;
    realm["chat"].as_str().filter(|p| p.starts_with("https://")).map(|p| p.trim_end_matches('/').to_string())
}
fn note() -> PathBuf {
    super::home().join("Library/Application Support/HaveN Launcher/chat.key")
}
fn fine(key: &str) -> bool {
    key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}
fn key_in(file: PathBuf) -> Option<String> {
    if let Some(k) = std::fs::read_to_string(&file).ok().map(|k| k.trim().to_string()).filter(|k| fine(k)) {
        return Some(k);
    }
    use std::os::unix::fs::OpenOptionsExt;
    let mut by_chance = [0u8; 32];
    std::fs::File::open("/dev/urandom").ok()?.read_exact(&mut by_chance).ok()?;
    let key: String = by_chance.iter().map(|b| format!("{b:02x}")).collect();
    let _ = file.parent().map(std::fs::create_dir_all);
    let _ = std::fs::remove_file(&file);
    std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(file).ok()?.write_all(key.as_bytes()).ok()?;
    Some(key)
}

/// what curl is told, on its input: so the key is in no program's arguments
enum Body<'a> {
    Words(&'a Value),
    File(&'a std::path::Path),
}
fn wish(to: &str, key: &str, body: Option<Body>, longest: u64) -> String {
    let quoted = |t: &str| format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', " "));
    let mut how = format!("url = {}\nsilent\nmax-time = {longest}\nconnect-timeout = 10\nuser-agent = \"HaveN-Launcher\"\nheader = {}\n", quoted(to), quoted(&format!("X-Haven-Key: {key}")));
    match body {
        Some(Body::Words(b)) => how += &format!("header = \"Content-Type: application/json\"\ndata-raw = {}\n", quoted(&b.to_string())),
        Some(Body::File(f)) => how += &format!("header = \"Content-Type: image/jpeg\"\ndata-binary = {}\n", quoted(&format!("@{}", f.to_string_lossy()))),
        None => {}
    }
    how
}
fn call(path: &str, body: Option<&Value>, longest: u64) -> Option<Value> {
    call_with(path, body.map(Body::Words), longest)
}
fn call_with(path: &str, body: Option<Body>, longest: u64) -> Option<Value> {
    let how = wish(&format!("{}{path}", place()?), &key_in(note())?, body, longest);
    let mut c = Command::new("/usr/bin/curl").args(["-q", "--config", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    c.stdin.take()?.write_all(how.as_bytes()).ok()?;
    let mut said = vec![];
    c.stdout.take()?.take(256 << 10).read_to_end(&mut said).ok()?;
    let _ = c.wait();
    serde_json::from_slice(&said).ok().filter(Value::is_object)
}

/// it asks once and waits: the bot answers as soon as somebody wrote something, or after 25 seconds
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut wrong = 0;
        while place().is_some() {
            if !SHOWN.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(400));
                continue;
            }
            let had = NOW.held()["rev"].as_u64().unwrap_or(0);
            match call(&format!("/chat?rev={had}"), None, 40).filter(|v| v["rev"].is_u64()) {
                Some(v) => {
                    wrong = 0;
                    if v["rev"].as_u64() != Some(had) {
                        *NOW.held() = v.clone();
                        let _ = app.emit("talk", v);
                    } else {
                        // (it should have waited; if not, it is not asked in a hurry)
                        std::thread::sleep(Duration::from_millis(500));
                    }
                }
                None => {
                    wrong = (wrong + 1).min(6);
                    std::thread::sleep(Duration::from_secs(5 * wrong));
                }
            }
        }
    });
}

/// how many play on HaveN Clash right now, of how many that fit: two numbers, as the bot sees them. None: nobody knows
#[tauri::command(async)]
pub fn crowd() -> Option<Value> {
    counted(&call("/realm", None, 10)?)
}
fn counted(v: &Value) -> Option<Value> {
    let (here, most) = (v["here"].as_u64()?, v["most"].as_u64()?);
    (most > 0 && most < 1000 && here < 1000).then(|| json!({ "here": here, "most": most }))
}

/// our server in Discord, as the bot sees it: how many are online, names where its owner lets Discord show them, and what is planned
#[tauri::command(async)]
pub fn discord_look() -> Option<Value> {
    ours(&call("/server", None, 15)?)
}
/// only what it should be: words as short as they are shown, and links to an event of Discord and to nothing else
fn ours(v: &Value) -> Option<Value> {
    let word = |v: &Value, most: usize| v.as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(most).collect::<String>();
    let (online, members) = (v["online"].as_u64()?, v["members"].as_u64()?);
    let names: Vec<String> = v["names"].as_array().into_iter().flatten().map(|n| word(n, 24)).filter(|n| !n.is_empty()).take(24).collect();
    let events: Vec<Value> = v["events"].as_array().into_iter().flatten().filter_map(|e| {
        let link = e["link"].as_str().filter(|l| is_event(l))?;
        (e["at"].is_u64() && !word(&e["name"], 80).is_empty()).then(|| json!({ "name": word(&e["name"], 80), "at": e["at"], "live": e["live"] == true, "where": word(&e["where"], 60), "coming": e["coming"].as_u64().unwrap_or(0), "link": link }))
    }).take(5).collect();
    (v["on"] == true).then(|| json!({ "name": word(&v["name"], 40), "online": online, "members": members, "names": names, "events": events }))
}
fn is_event(link: &str) -> bool {
    let number = |n: &str| (1..=20).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit());
    link.strip_prefix("https://discord.com/events/").and_then(|r| r.split_once('/')).is_some_and(|(a, b)| number(a) && number(b))
}
#[tauri::command]
pub fn discord_event(link: String) -> Result<(), String> {
    if !is_event(&link) {
        return Err("There is no such link.".into());
    }
    Command::new("/usr/bin/open").arg(link).status().map(|_| ()).map_err(|_| "I couldn't open that.".into())
}
/// a screenshot for our Discord. It goes as a smaller JPEG, made anew, so nothing hidden in the file goes along; the bot says who may
#[tauri::command(async)]
pub fn photo_send(id: String) -> Value {
    let wrong = |why: &str| json!({ "wrong": why });
    let Ok(p) = crate::engine::users().and_then(|u| crate::photos::find(&u, &id)) else { return wrong("This picture is not there any more.") };
    let dir = std::env::temp_dir().join(format!("haven-send-{}", std::process::id()));
    let sent = crate::photos::small(&p, 1920, &dir).filter(|b| b.len() < 6 << 20).and_then(|b| {
        let file = dir.join("send.jpg");
        std::fs::write(&file, b).ok()?;
        call_with("/chat/photo", Some(Body::File(&file)), 60)
    });
    let _ = std::fs::remove_dir_all(&dir);
    sent.unwrap_or(wrong("I couldn't send it. Check your internet."))
}

#[tauri::command]
pub fn talk_now(on: Option<bool>) -> Value {
    if let Some(on) = on {
        SHOWN.store(on, Ordering::SeqCst);
    }
    let now = NOW.held().clone();
    if place().is_none() { json!({ "on": false }) } else { now }
}
/// a message is reported to the staff; staff can take it away ("gone") or give who wrote it a break ("break"). The bot knows who is who
#[tauri::command(async)]
pub fn talk_touch(what: &str, n: f64) -> Value {
    if !["report", "gone", "break"].contains(&what) || !n.is_finite() {
        return json!({ "wrong": "That did not work." });
    }
    call("/chat/touch", Some(&json!({ "what": what, "n": n })), 20).unwrap_or(json!({ "wrong": "I couldn't reach the chat. Check your internet." }))
}
#[tauri::command(async)]
pub fn talk_say(text: &str) -> Value {
    let text: String = text.chars().take(200).collect();
    call("/chat", Some(&json!({ "text": text })), 20).unwrap_or(json!({ "wrong": "I couldn't reach the chat. Check your internet." }))
}
#[tauri::command(async)]
pub fn talk_join() -> Value {
    call("/chat/join", Some(&json!({})), 20).unwrap_or(json!({ "wrong": "I couldn't reach the chat. Check your internet." }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_key_of_its_own() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("haven-chat-{}", std::process::id()));
        let file = dir.join("a/chat.key");
        let one = key_in(file.clone()).unwrap();
        assert!(fine(&one));
        assert_eq!(key_in(file.clone()).unwrap(), one, "it stays");
        assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
        std::fs::write(&file, "broken\"\nurl = \"x").unwrap();
        assert!(fine(&key_in(file.clone()).unwrap()), "a broken one is made anew");
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn two_numbers_or_nothing() {
        assert_eq!(counted(&json!({ "here": 3, "most": 10, "names": ["x"] })), Some(json!({ "here": 3, "most": 10 })));
        for bad in [json!({ "here": null, "most": null }), json!({ "wrong": "x" }), json!({ "here": "3", "most": 10 }), json!({ "here": 0, "most": 0 }), json!({ "here": -1, "most": 10 }), json!({ "here": 5, "most": 1e9 })] {
            assert_eq!(counted(&bad), None, "{bad}");
        }
    }
    #[test]
    fn our_server_and_nothing_else() {
        let v = |link: &str| json!({ "on": true, "name": "HaveN\u{0}", "online": 3, "members": 9, "names": ["a", "", 5], "x": "secret", "events": [{ "name": "Raid", "at": 5, "live": true, "where": "w", "coming": 2, "link": link, "text": "t" }] });
        let good = ours(&v("https://discord.com/events/12/34")).unwrap();
        assert_eq!(good, json!({ "name": "HaveN", "online": 3, "members": 9, "names": ["a"], "events": [{ "name": "Raid", "at": 5, "live": true, "where": "w", "coming": 2, "link": "https://discord.com/events/12/34" }] }));
        for bad in ["https://evil.example/events/1/2", "https://discord.com/events/1/2/../x", "https://discord.com/events/1", "file:///etc/passwd", "https://discord.com/events/a/b", "https://discord.com/events/1/2?x"] {
            assert_eq!(ours(&v(bad)).unwrap()["events"], json!([]), "{bad}");
            assert!(discord_event(bad.into()).is_err());
        }
        assert_eq!(ours(&json!({ "on": false })), None);
    }
    #[test]
    fn words_stay_words() {
        let w = wish("https://x/chat", "ab", Some(Body::Words(&json!({ "text": "a \"b\"\nurl = \"file:///etc/x\" \\" }))), 20);
        assert_eq!(w.lines().filter(|l| l.starts_with("url")).count(), 1, "{w}");
        assert!(w.lines().last().unwrap().starts_with("data-raw = \"{\\\"text\\\":\\\"a \\\\\\\"b\\\\\\\"\\\\nurl"), "{w}");
    }
    /// with the bot's own chat code running on this Mac: HAVEN_CHAT is its address, HAVEN_CHAT_HAND where somebody in Discord is played
    #[test]
    #[ignore]
    fn against_the_bot() {
        let hand = |p: &str| {
            let o = Command::new("/usr/bin/curl").args(["-s", "-G", &format!("{}{p}", std::env::var("HAVEN_CHAT_HAND").unwrap())]).output().unwrap();
            String::from_utf8_lossy(&o.stdout).to_string()
        };
        let first = call("/chat?rev=0", None, 40).unwrap();
        assert_eq!((first["on"].as_bool(), first["me"].is_null(), first["list"][0]["text"].as_str()), (Some(true), true, Some("first line")));
        assert!(talk_say("hi")["join"].as_bool().unwrap(), "not before the code");
        let code = talk_join()["code"].as_str().unwrap().to_string();
        assert!(hand(&format!("/link?code={code}")).contains("Done"));
        assert_eq!(talk_say("good \"day\" \\ \nurl = x \u{fc}\u{1f600}"), json!({ "ok": true }));
        println!("sent: {}", hand("/sent"));
        let now = call("/chat?rev=0", None, 40).unwrap();
        assert_eq!(now["me"].as_str(), Some("Sunny"));
        println!("{}", now["list"]);
        let since = std::time::Instant::now();
        let other = std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(2));
            Command::new("/usr/bin/curl").args(["-s", &format!("{}/say?t=hello", std::env::var("HAVEN_CHAT_HAND").unwrap())]).output().unwrap();
        });
        let next = call(&format!("/chat?rev={}", now["rev"]), None, 40).unwrap();
        println!("the next line came after {:.2} s", since.elapsed().as_secs_f32());
        assert_eq!(next["list"].as_array().unwrap().last().unwrap()["text"], "hello");
        assert!(since.elapsed() < Duration::from_secs(4) && since.elapsed() > Duration::from_millis(1900));
        other.join().unwrap();
        assert!(talk_say("see www.free.example")["wrong"].is_string());
    }
}
