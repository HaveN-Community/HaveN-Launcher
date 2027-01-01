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
    fn words_stay_words() {
        let w = wish("https://x/chat", "ab", Some(&json!({ "text": "a \"b\"\nurl = \"file:///etc/x\" \\" })), 20);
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
