//! Developer mode's reload button. Bedrock can open a line to a program itself (`/connect localhost:19135`, typed in the chat
//! by a player who may use commands); over it that program may send commands. This one sends two: /reload and /reload all.
//! It listens on this Mac only, and to nobody that comes from a web page.

use serde_json::{json, Value};
use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tungstenite::{accept_hdr, Error, Message};

pub const PORT: u16 = 19135;
type Tell = Arc<dyn Fn(Value) + Send + Sync>;

#[derive(Default)]
pub struct Link {
    line: Arc<Mutex<Option<Sender<String>>>>,
    open: Mutex<bool>,
}

fn ask(command: &str) -> String {
    static COUNT: AtomicU64 = AtomicU64::new(1);
    let id = format!("4a5e0000-0000-4000-8000-{:012x}", COUNT.fetch_add(1, Ordering::Relaxed));
    json!({ "header": { "version": 1, "requestId": id, "messageType": "commandRequest", "messagePurpose": "commandRequest" }, "body": { "version": 1, "commandLine": command, "origin": { "type": "player" } } }).to_string()
}
/// what the game answered, in one line
fn answer(text: &str) -> Option<Value> {
    let all: Value = serde_json::from_str(text).ok()?;
    let purpose = all["header"]["messagePurpose"].as_str()?;
    if !["commandResponse", "error"].contains(&purpose) {
        return None;
    }
    let fine = purpose == "commandResponse" && all["body"]["statusCode"].as_i64().unwrap_or(0) >= 0;
    let words: String = all["body"]["statusMessage"].as_str().unwrap_or("").chars().take(200).collect();
    Some(json!({ "on": true, "fine": fine, "said": words }))
}

fn talk(stream: TcpStream, line: &Mutex<Option<Sender<String>>>, tell: &Tell) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    // (a browser always says which page it comes from; the game does not)
    let only_the_game = |r: &Request, ok: Response| if r.headers().contains_key("origin") { Err(ErrorResponse::new(None)) } else { Ok(ok) };
    let Ok(mut socket) = accept_hdr(stream, only_the_game) else { return };
    let _ = socket.get_ref().set_read_timeout(Some(Duration::from_millis(150)));
    let (send, mine) = channel::<String>();
    *line.lock().unwrap() = Some(send);
    tell(json!({ "on": true }));
    loop {
        if mine.try_iter().any(|command| socket.send(Message::text(ask(&command))).is_err()) {
            break;
        }
        match socket.read() {
            Ok(Message::Text(text)) => {
                if let Some(said) = answer(&text) {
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
            let (line, tell) = (self.line.clone(), tell.clone());
            std::thread::spawn(move || door.incoming().flatten().for_each(|stream| talk(stream, &line, &tell)));
        }
        Ok(())
    }

    /// `all`: the packs' looks too; the world is entered anew for it
    pub fn reload(&self, all: bool) -> Result<(), String> {
        let line = self.line.lock().unwrap();
        line.as_ref().and_then(|l| l.send(if all { "reload all" } else { "reload" }.into()).ok()).ok_or(format!("Minecraft is not connected. Type /connect localhost:{PORT} in its chat."))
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
        assert_eq!(answer(r#"{"header":{"messagePurpose":"commandResponse"},"body":{"statusCode":-2147483648,"statusMessage":"no"}}"#).unwrap()["fine"], false);
        assert!(answer(r#"{"header":{"messagePurpose":"event"},"body":{}}"#).is_none());
    }
}
