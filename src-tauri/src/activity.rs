//! "Playing HaveN Launcher" under the player's name on Discord. Discord's own program on the same Mac takes it through a local socket; no
//! sign-in, no password, and nothing goes to the internet from here (https://docs.discord.com/developers/topics/rpc). It is told that
//! the launcher or Minecraft is open and since when, the line the player wrote, and what kind of place they started in (DOING): never a
//! world's or a friend's name, and only HaveN Clash itself is called by its own.

use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{ErrorKind, Read, Write};
#[cfg(unix)]
use std::os::unix::net::UnixStream as Stream;
#[cfg(windows)]
use crate::pipe::Stream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use crate::safe::Held;

/// the number of HaveN's application at Discord: public, as in every invite of its bot. Empty: Discord is not asked at all
const APPLICATION: &str = include_str!("discord-application.txt");
const NAME: &str = "HaveN Launcher";
/// the pictures to choose from, all of them square: Discord cuts the rest off (seen_: with air round them). Discord gets them from the launcher's public files
/// (the first one is the usual one. All of them square, for Discord cuts the rest off: ui/art/discord. The pictures beside that folder whose names begin with icon_ and seen_ are those of the launchers before 0.11.4:
/// they ask for them still, so they stay)
const PICTURES: [&str; 35] = [
    "haven", "clash", // icons
    "skerry", "twill", "bramble", "quill", "clover", "latch", "hal", "dot", "cobb", "fenn", "rocky", "ping", // faces: portraits.py in the bot's tools-art
    "skerry_wave", "twill_love", "bramble_deal", "quill_sold", "clover_yay", "latch_psst", "hal_charge", "dot_bread", "cobb_jackpot", "fenn_brew", "rocky_cool", "ping_hello", // stickers
    "ship", "portal", "generator", "core", "swords", "chest", "key", "coins", "treasure",
];
const FILES: &str = "https://raw.githubusercontent.com/HaveN-Community/HaveN-Launcher-Mac/main/";
/// Discord takes a new line only every few seconds
const PAUSE: Duration = Duration::from_secs(4);
const AGAIN: Duration = Duration::from_secs(20);

#[derive(Deserialize, Clone, Default, Debug, PartialEq)]
pub struct Wish {
    on: bool,
    /// the player's own lines, one for the launcher and one for the game; empty: a plain one
    text: String,
    game: String,
    picture: String,
    /// a small one in its corner; empty: none
    #[serde(default)]
    small: String,
    /// under the player's name, friends read the line instead of the launcher's name
    #[serde(default)]
    line: bool,
    /// where the game was started, one of DOING; empty: that is not told
    #[serde(default)]
    place: String,
}
/// (Discord itself writes "Playing" before it)
const DOING: [(&str, &str); 5] = [("clash", "HaveN Clash"), ("world", "Minecraft, in a world"), ("friend", "Minecraft, with a friend"), ("realm", "Minecraft, in a realm"), ("server", "Minecraft, on a server")];
static WISH: Mutex<Option<Wish>> = Mutex::new(None);
static RUNS: AtomicBool = AtomicBool::new(false);
/// what the page says about it: "off", "looking", "shown", "refused"
static STATE: Mutex<&str> = Mutex::new("off");

/// one line of plain letters: Discord wants at least two of them, and at most 128 bytes
fn line(text: &str) -> Option<String> {
    let text: String = text.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(60).collect();
    (text.chars().count() >= 2 && text.len() <= 128).then_some(text)
}
/// what Discord shows. game: since when Minecraft is open
fn shown(w: &Wish, since: u64, game: Option<u64>) -> Value {
    let doing = if game.is_some() { DOING.iter().find(|(id, _)| *id == w.place).map_or("Minecraft", |d| d.1) } else { "In the launcher" };
    let own = line(if game.is_some() { &w.game } else { &w.text });
    let picture = PICTURES.iter().find(|name| **name == w.picture).unwrap_or(&PICTURES[0]);
    let mut all = json!({
        "name": NAME, "type": 0, "status_display_type": if w.line { 2 } else { 0 }, // (0: the name, 2: the line "details")
        "instance": false,
        "details": own.as_deref().unwrap_or(doing),
        "timestamps": { "start": game.unwrap_or(since) },
        "assets": { "large_image": format!("{FILES}ui/art/discord/{picture}.png"), "large_text": NAME },
        "buttons": [{ "label": "Get HaveN Launcher", "url": if cfg!(windows) { "https://github.com/HaveN-Community/HaveN-Launcher-Windows/releases/latest" } else { "https://github.com/HaveN-Community/HaveN-Launcher-Mac/releases/latest" } }, { "label": "HaveN on Discord", "url": "https://discord.gg/b3a3xSM4A9" }],
    });
    if let Some(small) = PICTURES.iter().find(|name| **name == w.small) {
        all["assets"]["small_image"] = json!(format!("{FILES}ui/art/discord/{small}.png"));
        all["assets"]["small_text"] = json!("HaveN");
    }
    if own.is_some() {
        all["state"] = json!(doing);
    }
    all
}

/// the wire to Discord's program: a kind, a length, and a text in JSON
struct Wire {
    stream: Stream,
    rest: Vec<u8>,
}
#[derive(Debug, PartialEq)]
enum Heard {
    Nothing,
    Said(Value),
    Gone,
}
impl Wire {
    fn open(places: &[PathBuf]) -> Option<Wire> {
        let stream = places.iter().find_map(|p| Stream::connect(p).ok())?;
        stream.set_read_timeout(Some(Duration::from_millis(400))).ok()?;
        stream.set_write_timeout(Some(Duration::from_secs(2))).ok()?;
        Some(Wire { stream, rest: vec![] })
    }
    fn say(&mut self, kind: u32, what: &Value) -> bool {
        let text = what.to_string();
        let all = [&kind.to_le_bytes()[..], &(text.len() as u32).to_le_bytes()[..], text.as_bytes()].concat();
        self.stream.write_all(&all).is_ok()
    }
    fn hear(&mut self) -> Heard {
        loop {
            if self.rest.len() >= 8 {
                let number = |at: usize| u32::from_le_bytes(self.rest[at..at + 4].try_into().unwrap());
                let (kind, long) = (number(0), number(4) as usize);
                if long > 1 << 20 {
                    return Heard::Gone;
                }
                if self.rest.len() >= 8 + long {
                    let what = serde_json::from_slice(&self.rest[8..8 + long]).unwrap_or(Value::Null);
                    self.rest.drain(..8 + long);
                    match kind {
                        1 => return Heard::Said(what),
                        2 => return Heard::Gone,
                        // (it asks whether we are still there)
                        3 if !self.say(4, &what) => return Heard::Gone,
                        _ => continue,
                    }
                }
            }
            let mut new = [0; 4096];
            match self.stream.read(&mut new) {
                Ok(0) => return Heard::Gone,
                Ok(n) => self.rest.extend(&new[..n]),
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => return Heard::Nothing,
                Err(_) => return Heard::Gone,
            }
        }
    }
    /// says who we are. False: Discord does not know this number, or it is gone
    fn greet(&mut self, application: &str) -> bool {
        let until = Instant::now() + Duration::from_secs(8);
        if !self.say(0, &json!({ "v": 1, "client_id": application })) {
            return false;
        }
        while Instant::now() < until {
            match self.hear() {
                // (its answer also names the player: that is not looked at)
                Heard::Said(v) => return v["evt"] == "READY",
                Heard::Gone => return false,
                Heard::Nothing => {}
            }
        }
        false
    }
    fn show(&mut self, what: &Value) -> bool {
        self.say(1, &json!({ "cmd": "SET_ACTIVITY", "nonce": format!("{:?}", Instant::now()), "args": { "pid": std::process::id(), "activity": what } }))
    }
}
fn places() -> Vec<PathBuf> {
    if cfg!(windows) {
        return (0..10).map(|n| PathBuf::from(format!("\\\\.\\pipe\\discord-ipc-{n}"))).collect();
    }
    let folder = std::env::var_os("TMPDIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    (0..10).map(|n| folder.join(format!("discord-ipc-{n}"))).collect()
}
fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// what the player wants right now (a copy: nobody has to wait for the lock while Discord is slow)
fn wished() -> Option<Wish> {
    WISH.held().clone().filter(|w| w.on)
}
/// keeps Discord told until it is not wanted any more. `open`: is Minecraft open?
fn run(application: &str, places: &[PathBuf], open: impl Fn() -> bool, tell: impl Fn(&'static str)) {
    let (since, mut game, mut wire, mut sent): (u64, Option<u64>, Option<Wire>, Option<(Instant, Value)>) = (now(), None, None, None);
    let mut tried: Option<Instant> = None;
    while let Some(w) = wished() {
        game = if open() { game.or_else(|| Some(now())) } else { None };
        if wire.is_none() && tried.is_none_or(|t| t.elapsed() >= AGAIN) {
            tried = Some(Instant::now());
            sent = None;
            wire = Wire::open(places);
            if let Some(false) = wire.as_mut().map(|w| w.greet(application)) {
                wire = None;
                tell("refused");
            } else if wire.is_none() {
                tell("looking");
            }
        }
        let Some(line) = wire.as_mut() else {
            std::thread::sleep(Duration::from_millis(700));
            continue;
        };
        let new = shown(&w, since, game);
        let mut there = true;
        if sent.as_ref().is_none_or(|(when, old)| *old != new && when.elapsed() >= PAUSE) {
            there = line.show(&new);
            sent = Some((Instant::now(), new));
        }
        match line.hear() {
            Heard::Said(v) if v["cmd"] == "SET_ACTIVITY" => tell(if v["evt"] == "ERROR" { "refused" } else { "shown" }),
            Heard::Gone => there = false,
            _ => {}
        }
        if !there {
            wire = None;
            tell("looking");
        }
        std::thread::sleep(Duration::from_millis(600));
    }
    // (nothing is shown any more, also when Discord is slow to see that we are gone)
    if let Some(mut line) = wire {
        line.show(&Value::Null);
    }
    tell("off");
}

/// the page tells what the player wants, at its start and after each change
#[tauri::command]
pub fn activity(app: AppHandle, wish: Wish) -> String {
    let on = wish.on && !APPLICATION.trim().is_empty();
    // (a try of the launcher is nothing that friends should see)
    #[cfg(debug_assertions)]
    let on = on && std::env::var("HAVEN_TRY").is_err();
    *WISH.held() = Some(Wish { on, ..wish });
    if on && !RUNS.swap(true, Ordering::SeqCst) {
        std::thread::spawn(move || {
            crate::calm::aside();
            loop {
                run(APPLICATION.trim(), &places(), || crate::OPEN.load(Ordering::SeqCst), |state| {
                    if std::mem::replace(&mut *STATE.held(), state) != state {
                        let _ = app.emit("activity", state);
                    }
                });
                // (switched on again in the very moment it ended: it goes on)
                RUNS.store(false, Ordering::SeqCst);
                if wished().is_none() || RUNS.swap(true, Ordering::SeqCst) {
                    return;
                }
            }
        });
    }
    if on { STATE.held().to_string() } else { "off".into() }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::net::{UnixListener, UnixStream};

    #[test]
    fn tells_only_what_it_should() {
        let w = |text: &str, picture: &str| Wish { on: true, text: text.into(), game: text.into(), picture: picture.into(), ..Default::default() };
        let plain = shown(&w("", "logo"), 100, None);
        assert_eq!((&plain["name"], &plain["details"], &plain["state"], &plain["timestamps"]["start"]), (&json!("HaveN Launcher"), &json!("In the launcher"), &Value::Null, &json!(100)));
        let game = shown(&w("  building my\n island ", "portal"), 100, Some(200));
        assert_eq!((&game["details"], &game["state"], &game["timestamps"]["start"]), (&json!("building my island"), &json!("Minecraft"), &json!(200)));
        assert!(game["assets"]["large_image"].as_str().unwrap().ends_with("portal.png"));
        assert!(shown(&w("", "../../secret"), 1, None)["assets"]["large_image"].as_str().unwrap().ends_with("/haven.png"), "only its own pictures");
        let two = shown(&Wish { small: "haven".into(), line: true, ..w("digging", "hal") }, 1, None);
        assert!(two["assets"]["small_image"].as_str().unwrap().ends_with("/haven.png") && two["status_display_type"] == 2 && plain["status_display_type"] == 0);
        assert!(plain["assets"]["small_image"].is_null() && shown(&Wish { small: "../x".into(), ..w("", "hal") }, 1, None)["assets"]["small_image"].is_null());
        let at = |place: &str, game| shown(&Wish { place: place.into(), ..w("", "hal") }, 1, game)["details"].clone();
        assert_eq!((at("clash", Some(2)), at("world", Some(2)), at("", Some(2)), at("my secret world", Some(2)), at("clash", None)), (json!("HaveN Clash"), json!("Minecraft, in a world"), json!("Minecraft"), json!("Minecraft"), json!("In the launcher")));
        assert_eq!(line("a"), None);
        assert!(line(&"ä".repeat(500)).unwrap().len() <= 128);
        for b in plain["buttons"].as_array().unwrap() {
            assert!(b["label"].as_str().unwrap().len() <= 32 && b["url"].as_str().unwrap().starts_with("https://"));
        }
        for name in PICTURES {
            let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/art/discord").join(format!("{name}.png"));
            assert!(file.is_file(), "{file:?}");
        }
    }

    /// a made-up Discord: it says hello, asks whether we are there, answers, and goes away in the middle
    #[test]
    fn talks_with_discord() {
        let file = std::env::temp_dir().join(format!("haven-discord-{}", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let there = UnixListener::bind(&file).unwrap();
        let discord = std::thread::spawn(move || {
            let mut line = Wire { stream: there.accept().unwrap().0, rest: vec![] };
            line.stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            // (the hello is of kind 0)
            let mut head = [0; 8];
            line.stream.read_exact(&mut head).unwrap();
            let mut hello = vec![0; u32::from_le_bytes(head[4..].try_into().unwrap()) as usize];
            line.stream.read_exact(&mut hello).unwrap();
            line.say(1, &json!({ "cmd": "DISPATCH", "evt": "READY", "data": { "user": { "username": "somebody" } } }));
            line.say(3, &json!({ "n": 1 }));
            let first = line.hear();
            line.say(1, &json!({ "cmd": "SET_ACTIVITY", "evt": null, "data": {} }));
            WISH.lock().unwrap().as_mut().unwrap().on = false;
            (serde_json::from_slice::<Value>(&hello).unwrap(), first, line.hear())
        });
        *WISH.lock().unwrap() = Some(Wish { on: true, text: "in the launcher".into(), game: "hello there".into(), picture: "ship".into(), ..Default::default() });
        let told = Mutex::new(vec![]);
        run("123", &[file.with_extension("not there"), file.clone()], || true, |s| told.lock().unwrap().push(s));
        let (hello, first, last) = discord.join().unwrap();
        assert_eq!(hello, json!({ "v": 1, "client_id": "123" }));
        let Heard::Said(first) = first else { panic!("{first:?}") };
        assert_eq!((&first["cmd"], &first["args"]["activity"]["details"], &first["args"]["activity"]["state"]), (&json!("SET_ACTIVITY"), &json!("hello there"), &json!("Minecraft")));
        let Heard::Said(last) = last else { panic!("{last:?}") };
        assert!(last["args"]["activity"].is_null(), "switched off: nothing is shown any more");
        assert_eq!(told.into_inner().unwrap(), ["shown", "off"]);
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn a_wire_that_breaks_is_gone() {
        let (a, mut b) = UnixStream::pair().unwrap();
        a.set_read_timeout(Some(Duration::from_millis(50))).unwrap();
        let mut a = Wire { stream: a, rest: vec![] };
        assert_eq!(a.hear(), Heard::Nothing);
        // (one message in two pieces)
        b.write_all(&[1, 0, 0, 0, 2, 0]).unwrap();
        assert_eq!(a.hear(), Heard::Nothing);
        b.write_all(b"\0\0{}").unwrap();
        assert_eq!(a.hear(), Heard::Said(json!({})));
        b.write_all(&[1, 0, 0, 0, 255, 255, 255, 255]).unwrap();
        assert_eq!(a.hear(), Heard::Gone);
        drop(b);
    }
}
