//! The chat on the menu's right side: one channel of the HaveN Discord, picked by its owner, and what players write from here. The HaveN bot
//! passes it on. Reading needs nothing. To write, a player types a code into Discord once; from then on the bot knows this launcher by a key
//! that is made here by chance, lies in a file only this Mac's user can read, and says nothing about the player or the Mac.

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// who shows it right now: the launcher's own window, and the menu over the game. When nobody does, nothing is asked
pub const LAUNCHER: u8 = 1;
pub const GAME: u8 = 2;
/// a player's own world, joined with the Discord over the line to the game (link.rs)
const WORLD: u8 = 4;
/// what was written in the world and passed on: it comes back from Discord, and must not be shown twice
static SENT: Mutex<Vec<String>> = Mutex::new(Vec::new());
static SHOWN: AtomicU8 = AtomicU8::new(0);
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
fn wish(to: &str, key: &str, body: Option<&Value>, longest: u64) -> String {
    let quoted = |t: &str| format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', " "));
    let mut how = format!("url = {}\nsilent\nmax-time = {longest}\nconnect-timeout = 10\nuser-agent = \"HaveN-Launcher\"\nheader = {}\n", quoted(to), quoted(&format!("X-Haven-Key: {key}")));
    if let Some(b) = body {
        how += &format!("header = \"Content-Type: application/json\"\ndata-raw = {}\n", quoted(&b.to_string()));
    }
    how
}
fn call(path: &str, body: Option<&Value>, longest: u64) -> Option<Value> {
    let how = wish(&format!("{}{path}", place()?), &key_in(note())?, body, longest);
    let mut c = Command::new("/usr/bin/curl").args(["-q", "--config", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    c.stdin.take()?.write_all(how.as_bytes()).ok()?;
    let mut said = vec![];
    c.stdout.take()?.take(256 << 10).read_to_end(&mut said).ok()?;
    let _ = c.wait();
    serde_json::from_slice(&said).ok().filter(Value::is_object)
}

pub fn shown(who: u8, on: bool) {
    if on { SHOWN.fetch_or(who, Ordering::SeqCst) } else { SHOWN.fetch_and(!who, Ordering::SeqCst) };
}
/// what is new since `seen`, for Minecraft's own page: only the last few, and nothing long, because it is read again and again
pub fn newer(seen: &mut u64) -> Option<Value> {
    let now = NOW.lock().unwrap();
    let rev = now["rev"].as_u64()?;
    if rev == *seen {
        return None;
    }
    *seen = rev;
    Some(few(&now))
}
fn few(now: &Value) -> Value {
    let all = now["list"].as_array().cloned().unwrap_or_default();
    let short = |v: &Value, most: usize| v.as_str().unwrap_or("").chars().take(most).collect::<String>();
    let last: Vec<Value> = all.iter().skip(all.len().saturating_sub(14)).map(|m| json!([short(&m["who"], 24), short(&m["text"], 160), short(&m["by"], 8)])).collect();
    json!({ "rev": now["rev"], "on": now["on"], "me": now["me"].is_string(), "list": last })
}

/// the lines that came after number `last`, without those that were written in this world a moment ago
fn fresh(now: &Value, last: &mut u64, sent: &mut Vec<String>) -> Vec<(String, String)> {
    let all = now["list"].as_array().cloned().unwrap_or_default();
    let new: Vec<_> = all.iter().filter(|m| m["n"].as_u64().is_some_and(|n| n > *last)).collect();
    *last = all.iter().filter_map(|m| m["n"].as_u64()).chain([*last]).max().unwrap_or(0);
    new.iter().filter_map(|m| Some((m["who"].as_str()?, m["text"].as_str()?))).filter(|(who, text)| {
        let own = (now["me"].as_str() == Some(who)).then(|| sent.iter().position(|s| s == text)).flatten();
        own.map(|k| sent.remove(k)).is_none()
    }).map(|(who, text)| (who.to_string(), text.to_string())).collect()
}
/// what the game's line says about the chat. true: it was that, and nobody else has to hear it
pub fn world(app: &AppHandle, v: &Value) -> bool {
    let link = app.state::<super::link::Link>();
    if let Some(on) = v["on"].as_bool() {
        shown(WORLD, on && link.chats());
        return false;
    }
    if v["chat"] == true {
        link.say("", "Your chat and the HaveN Discord are one now. Everybody there can read what you write here.");
        return true;
    }
    let Some(text) = v["wrote"].as_str().map(|t| t.chars().take(200).collect::<String>()) else { return false };
    let app = app.clone();
    std::thread::spawn(move || {
        SENT.lock().unwrap().push(text.clone());
        let got = talk_say(&text);
        if got["ok"] == true {
            return;
        }
        SENT.lock().unwrap().retain(|s| *s != text);
        let why = if got["join"] == true { "To write to Discord from here, press Write too in the launcher once." } else { got["wrong"].as_str().unwrap_or("That did not reach Discord.") };
        app.state::<super::link::Link>().say("", why);
    });
    true
}
/// the setting: the chat of a player's own world, joined with the Discord
#[tauri::command]
pub fn talk_world(app: AppHandle, on: bool) {
    let link = app.state::<super::link::Link>();
    link.chat(on);
    shown(WORLD, on && link.on());
}

/// it asks once and waits: the bot answers as soon as somebody wrote something, or after 25 seconds
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut wrong = 0;
        let mut last = None::<u64>;
        while place().is_some() {
            if SHOWN.load(Ordering::SeqCst) == 0 {
                std::thread::sleep(Duration::from_millis(400));
                continue;
            }
            let had = NOW.lock().unwrap()["rev"].as_u64().unwrap_or(0);
            // (a world hears what comes from now on, not what was written before)
            if SHOWN.load(Ordering::SeqCst) & WORLD == 0 {
                last = None;
            } else if last.is_none() && had > 0 {
                let mut n = 0;
                fresh(&NOW.lock().unwrap(), &mut n, &mut vec![]);
                last = Some(n);
            }
            match call(&format!("/chat?rev={had}"), None, 40).filter(|v| v["rev"].is_u64()) {
                Some(v) => {
                    wrong = 0;
                    if v["rev"].as_u64() != Some(had) {
                        *NOW.lock().unwrap() = v.clone();
                        if let Some(last) = &mut last {
                            for (who, text) in fresh(&v, last, &mut SENT.lock().unwrap()) {
                                app.state::<super::link::Link>().say(&who, &text);
                            }
                        }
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

#[tauri::command]
pub fn talk_now(on: Option<bool>) -> Value {
    if let Some(on) = on {
        shown(LAUNCHER, on);
    }
    let now = NOW.lock().unwrap().clone();
    if place().is_none() { json!({ "on": false }) } else { now }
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
    fn words_stay_words() {
        let w = wish("https://x/chat", "ab", Some(&json!({ "text": "a \"b\"\nurl = \"file:///etc/x\" \\" })), 20);
        assert_eq!(w.lines().filter(|l| l.starts_with("url")).count(), 1, "{w}");
        assert!(w.lines().last().unwrap().starts_with("data-raw = \"{\\\"text\\\":\\\"a \\\\\\\"b\\\\\\\"\\\\nurl"), "{w}");
    }
    #[test]
    fn a_world_hears_what_is_new_and_nothing_twice() {
        let list = |k: std::ops::Range<u64>| k.map(|n| json!({ "n": n, "who": if n == 5 { "Plump" } else { "Sunny" }, "text": format!("line {n}") })).collect::<Vec<_>>();
        let (mut last, mut sent) = (0, vec!["line 5".to_string()]);
        fresh(&json!({ "me": "Plump", "list": list(1..4) }), &mut last, &mut vec![]);
        assert_eq!(last, 3);
        let new = fresh(&json!({ "me": "Plump", "list": list(2..7) }), &mut last, &mut sent);
        assert_eq!((new.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(), last, sent.len()), (vec!["line 4", "line 6"], 6, 0));
        assert!(fresh(&json!({ "me": "Plump", "list": list(2..7) }), &mut last, &mut sent).is_empty());
        assert!(fresh(&Value::Null, &mut last, &mut sent).is_empty() && last == 6);
    }
    #[test]
    fn the_game_gets_a_few() {
        let all: Vec<Value> = (0..30).map(|k| json!({ "n": k, "who": "x".repeat(50), "text": "ü".repeat(300), "at": 1, "by": "staff" })).collect();
        let f = few(&json!({ "rev": 7, "on": true, "me": null, "list": all }));
        assert_eq!(f["list"].as_array().unwrap().len(), 14);
        assert!(f.to_string().len() < 7000, "{}", f.to_string().len());
        assert_eq!(few(&Value::Null)["list"], json!([]));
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
