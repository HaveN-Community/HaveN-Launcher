//! Developer mode's reload button. Bedrock can open a line to a program itself (`/connect localhost:19135`, typed in the chat
//! by a player who may use commands); over it that program may send commands. This one sends two: /reload and /reload all.
//! It listens on this Mac only, and to nobody that comes from a web page.
//!
//! The same line joins the chat of a player's own world with the HaveN Discord, if the player switched that on: the game then tells what is
//! written, and only what this player wrote goes on. What others write in that world stays there.

use serde_json::{json, Value};
use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tungstenite::{accept_hdr, Error, Message};

pub const PORT: u16 = 19135;
type Tell = Arc<dyn Fn(Value) + Send + Sync>;

#[derive(Default)]
pub struct Link {
    line: Line,
    open: Mutex<bool>,
    chat: Arc<AtomicBool>,
}
/// what is still to be sent: ready made
type Line = Arc<Mutex<Option<Sender<String>>>>;

/// how the numbers of the chat's own commands begin: nobody has to hear how those went
const QUIET: &str = "4a5e0001";
fn ask(command: &str) -> String {
    order("4a5e0000", command)
}
fn order(kind: &str, command: &str) -> String {
    static COUNT: AtomicU64 = AtomicU64::new(1);
    let id = format!("{kind}-0000-4000-8000-{:012x}", COUNT.fetch_add(1, Ordering::Relaxed));
    json!({ "header": { "version": 1, "requestId": id, "messageType": "commandRequest", "messagePurpose": "commandRequest" }, "body": { "version": 1, "commandLine": command, "origin": { "type": "player" } } }).to_string()
}
/// the game tells (or no longer) what is written in the chat
fn hear(on: bool) -> String {
    let what = if on { "subscribe" } else { "unsubscribe" };
    json!({ "header": { "version": 1, "requestId": format!("{QUIET}-0000-4000-8000-000000000000"), "messageType": "commandRequest", "messagePurpose": what }, "body": { "eventName": "PlayerMessage" } }).to_string()
}
/// one line in this player's chat, seen by nobody else. The words are shown as they are: no colours, no line breaks from outside
fn shown(who: &str, text: &str) -> String {
    let clean = |t: &str, most: usize| t.chars().filter(|c| !c.is_control() && *c != '§').take(most).collect::<String>();
    let line = if who.is_empty() { format!("§7{}", clean(text, 200)) } else { format!("§9discord §b{}§7: §f{}", clean(who, 24), clean(text, 200)) };
    order(QUIET, &format!("tellraw @s {}", json!({ "rawtext": [{ "text": line }] })))
}
/// this player's name, from either of the two questions for it
fn name(v: &Value) -> Option<String> {
    let mine = v["header"]["requestId"].as_str()?.starts_with(QUIET);
    let name = v["body"]["localplayername"].as_str().or(v["body"]["victim"][0].as_str())?;
    (mine && !name.is_empty()).then(|| name.to_string())
}
/// what `me` wrote for everybody. (Older games put the words one step deeper)
fn wrote(v: &Value, me: &str) -> Option<String> {
    if v["header"]["messagePurpose"] != "event" || v["header"]["eventName"].as_str().or(v["body"]["eventName"].as_str()) != Some("PlayerMessage") {
        return None;
    }
    let (new, old) = (&v["body"], &v["body"]["properties"]);
    let get = |a: &str, b: &str| new[a].as_str().or(old[b].as_str()).unwrap_or("").to_string();
    let text = get("message", "Message");
    (get("type", "MessageType") == "chat" && get("sender", "Sender") == me && !text.trim().is_empty()).then(|| text.trim().to_string())
}
/// what the game answered, in one line
fn answer(all: &Value) -> Option<Value> {
    let purpose = all["header"]["messagePurpose"].as_str()?;
    if !["commandResponse", "error"].contains(&purpose) || all["header"]["requestId"].as_str().is_some_and(|id| id.starts_with(QUIET)) {
        return None;
    }
    let fine = purpose == "commandResponse" && all["body"]["statusCode"].as_i64().unwrap_or(0) >= 0;
    let words: String = all["body"]["statusMessage"].as_str().unwrap_or("").chars().take(200).collect();
    Some(json!({ "on": true, "fine": fine, "said": words }))
}

fn talk(stream: TcpStream, line: &Line, chat: &AtomicBool, tell: &Tell) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    // (a browser always says which page it comes from; the game does not)
    let only_the_game = |r: &Request, ok: Response| if r.headers().contains_key("origin") { Err(ErrorResponse::new(None)) } else { Ok(ok) };
    let Ok(mut socket) = accept_hdr(stream, only_the_game) else { return };
    let _ = socket.get_ref().set_read_timeout(Some(Duration::from_millis(150)));
    let (send, mine) = channel::<String>();
    *line.lock().unwrap() = Some(send);
    tell(json!({ "on": true }));
    let (mut hears, mut me) = (false, None::<String>);
    loop {
        let want = chat.load(Ordering::SeqCst);
        let first = if want == hears { vec![] } else if want { vec![hear(true), order(QUIET, "getlocalplayername"), order(QUIET, "testfor @s")] } else { vec![hear(false)] };
        hears = want;
        if first.into_iter().chain(mine.try_iter()).any(|one| socket.send(Message::text(one)).is_err()) {
            break;
        }
        match socket.read() {
            Ok(Message::Text(text)) => {
                let v: Value = serde_json::from_str(&text).unwrap_or_default();
                if let Some(name) = name(&v) {
                    if me.is_none() {
                        tell(json!({ "chat": true }));
                    }
                    me.get_or_insert(name);
                } else if let Some(text) = me.as_ref().filter(|_| hears).and_then(|me| wrote(&v, me)) {
                    tell(json!({ "wrote": text }));
                } else if let Some(said) = answer(&v) {
                    tell(said);
                }
            }
            Ok(Message::Close(_)) => break,
            Ok(_) => {}
            Err(Error::Io(e)) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(_) => break,
        }
    }
    *line.lock().unwrap() = None;
    tell(json!({ "on": false }));
}

impl Link {
    pub fn on(&self) -> bool {
        self.line.lock().unwrap().is_some()
    }

    /// starts to listen, once; stays for as long as the launcher is open
    pub fn listen(&self, port: u16, tell: impl Fn(Value) + Send + Sync + 'static) -> Result<(), String> {
        let mut open = self.open.lock().unwrap();
        if *open {
            return Ok(());
        }
        let doors: Vec<_> = [format!("127.0.0.1:{port}"), format!("[::1]:{port}")].iter().filter_map(|a| TcpListener::bind(a).ok()).collect();
        if doors.is_empty() {
            return Err("Another program uses the line to Minecraft. Close it and try again.".into());
        }
        *open = true;
        let tell: Tell = Arc::new(tell);
        for door in doors {
            let (line, chat, tell) = (self.line.clone(), self.chat.clone(), tell.clone());
            std::thread::spawn(move || door.incoming().flatten().for_each(|stream| talk(stream, &line, &chat, &tell)));
        }
        Ok(())
    }

    /// `all`: the packs' looks too; the world is entered anew for it
    pub fn reload(&self, all: bool) -> Result<(), String> {
        let line = self.line.lock().unwrap();
        line.as_ref().and_then(|l| l.send(ask(if all { "reload all" } else { "reload" })).ok()).ok_or(format!("Minecraft is not connected. Type /connect localhost:{PORT} in its chat."))
    }
}

/// the chat of the player's own world and the HaveN Discord
impl Link {
    pub fn chat(&self, on: bool) {
        self.chat.store(on, Ordering::SeqCst);
    }
    pub fn chats(&self) -> bool {
        self.chat.load(Ordering::SeqCst)
    }
    /// a line for this player's chat; without a name it is a word from the launcher itself
    pub fn say(&self, who: &str, text: &str) {
        if let Some(l) = self.line.lock().unwrap().as_ref().filter(|_| self.chats()) {
            let _ = l.send(shown(who, text));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tungstenite::client::IntoClientRequest;

    #[test]
    fn a_game_connects_and_reloads() {
        let (link, port) = (Link::default(), 29135);
        let heard = Arc::new(Mutex::new(Vec::new()));
        let ears = heard.clone();
        link.listen(port, move |v| ears.lock().unwrap().push(v)).unwrap();
        link.listen(port, |_| ()).unwrap();
        assert!(link.reload(false).is_err());

        // a page in a browser is turned away
        let mut page = format!("ws://127.0.0.1:{port}").into_client_request().unwrap();
        page.headers_mut().insert("origin", "https://example.com".parse().unwrap());
        assert!(tungstenite::connect(page).is_err() && !link.on());

        let (mut game, _) = tungstenite::connect(format!("ws://localhost:{port}")).unwrap();
        while !link.on() { std::thread::sleep(Duration::from_millis(5)); }
        link.reload(false).unwrap();
        link.reload(true).unwrap();
        for wanted in ["reload", "reload all"] {
            let got: Value = serde_json::from_str(game.read().unwrap().to_text().unwrap()).unwrap();
            assert_eq!((got["body"]["commandLine"].as_str(), got["header"]["messagePurpose"].as_str()), (Some(wanted), Some("commandRequest")));
            game.send(Message::text(json!({ "header": { "messagePurpose": "commandResponse", "requestId": got["header"]["requestId"] }, "body": { "statusCode": 0, "statusMessage": "done" } }).to_string())).unwrap();
        }
        let _ = game.close(None);
        let end = std::time::Instant::now() + Duration::from_secs(3);
        while link.on() && std::time::Instant::now() < end { let _ = game.read(); std::thread::sleep(Duration::from_millis(5)); }
        let done = json!({ "on": true, "fine": true, "said": "done" });
        assert_eq!(*heard.lock().unwrap(), [json!({ "on": true }), done.clone(), done, json!({ "on": false })]);
    }

    #[test]
    fn says_when_a_command_failed() {
        let read = |t: &str| answer(&serde_json::from_str(t).unwrap());
        assert_eq!(read(r#"{"header":{"messagePurpose":"commandResponse"},"body":{"statusCode":-2147483648,"statusMessage":"no"}}"#).unwrap()["fine"], false);
        assert!(read(r#"{"header":{"messagePurpose":"event"},"body":{}}"#).is_none());
    }

    #[test]
    fn only_the_players_own_words_leave_the_world() {
        let (link, port) = (Link::default(), 29136);
        let heard = Arc::new(Mutex::new(Vec::new()));
        let ears = heard.clone();
        link.listen(port, move |v| ears.lock().unwrap().push(v)).unwrap();
        let (mut game, _) = tungstenite::connect(format!("ws://localhost:{port}")).unwrap();
        while !link.on() { std::thread::sleep(Duration::from_millis(5)); }
        // (not switched on: nothing is asked for, and nothing is shown)
        link.say("Sunny", "hello");
        link.chat(true);
        let mut next = || serde_json::from_str::<Value>(game.read().unwrap().to_text().unwrap()).unwrap();
        let (listen, who) = (next(), [next(), next()]);
        assert_eq!((listen["header"]["messagePurpose"].as_str(), listen["body"]["eventName"].as_str()), (Some("subscribe"), Some("PlayerMessage")));
        assert_eq!(who.clone().map(|w| w["body"]["commandLine"].as_str().unwrap().to_string()), ["getlocalplayername", "testfor @s"]);
        let write = |sender: &str, kind: &str, text: &str| json!({ "header": { "messagePurpose": "event", "eventName": "PlayerMessage" }, "body": { "type": kind, "sender": sender, "message": text } });
        let old = json!({ "header": { "messagePurpose": "event" }, "body": { "eventName": "PlayerMessage", "properties": { "MessageType": "chat", "Sender": "Plump", "Message": "the old way" } } });
        for v in [
            write("Plump", "chat", "too early: nobody knows yet who plays"),
            json!({ "header": { "messagePurpose": "commandResponse", "requestId": who[0]["header"]["requestId"] }, "body": { "statusCode": -1, "statusMessage": "unknown" } }),
            json!({ "header": { "messagePurpose": "commandResponse", "requestId": who[1]["header"]["requestId"] }, "body": { "statusCode": 0, "victim": ["Plump"] } }),
            write("Plump", "chat", " hello discord "), write("A Friend", "chat", "not mine"), write("Plump", "tell", "a secret"), old,
        ] {
            game.send(Message::text(v.to_string())).unwrap();
        }
        link.say("Sun§cny\n", "it \"works\" §k!");
        let got: Value = serde_json::from_str(game.read().unwrap().to_text().unwrap()).unwrap();
        let line = got["body"]["commandLine"].as_str().unwrap().strip_prefix("tellraw @s ").unwrap().to_string();
        assert_eq!(serde_json::from_str::<Value>(&line).unwrap()["rawtext"][0]["text"], "§9discord §bSuncny§7: §fit \"works\" k!");
        // (what was written before the chat is switched off has to arrive first: on a busy Mac it can be later)
        let end = std::time::Instant::now() + Duration::from_secs(5);
        while heard.lock().unwrap().len() < 4 && std::time::Instant::now() < end { std::thread::sleep(Duration::from_millis(5)); }
        link.chat(false);
        let off: Value = serde_json::from_str(game.read().unwrap().to_text().unwrap()).unwrap();
        assert_eq!(off["header"]["messagePurpose"], "unsubscribe");
        assert_eq!(*heard.lock().unwrap(), [json!({ "on": true }), json!({ "chat": true }), json!({ "wrote": "hello discord" }), json!({ "wrote": "the old way" })]);
    }
}
