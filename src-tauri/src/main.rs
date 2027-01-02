//! HaveN Launcher: the window (../ui) asks, these functions answer. Everything slow runs off the main thread.

mod activity;
mod browse;
mod bench;
mod calm;
mod checkup;
mod cinnabar;
mod copies;
mod cover;
mod cures;
mod curtain;
mod dev;
mod disk;
mod display;
mod engine;
mod fit;
mod games;
mod inside;
mod java;
mod java_more;
mod invites;
mod link;
mod mac;
mod menus;
mod meter;
mod net;
mod news;
mod own;
mod packs;
mod photos;
mod points;
mod raise;
mod ran;
mod ready;
mod spill;
mod report;
mod safe;
mod servers;
mod sensors;
mod shaders;
mod starts;
mod stays;
mod talk;
mod tools;
mod update;
mod vanilla;
mod versions;
mod wardrobe;
mod window;
mod worlds;

use engine::Engine;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri::{async_runtime::spawn_blocking, AppHandle, Emitter, Manager, WebviewWindowBuilder};
use crate::safe::Held;

type Answer<T> = Result<T, String>;

/// one long thing at a time: a sign-in, a download or the game
static BUSY: AtomicBool = AtomicBool::new(false);
struct Turn;
impl Turn {
    fn take() -> Answer<Turn> {
        BUSY.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).map(|_| Turn).map_err(|_| "One moment, I'm still busy with the last thing.".into())
    }
}
impl Drop for Turn {
    fn drop(&mut self) {
        BUSY.store(false, Ordering::SeqCst);
    }
}

async fn off_main<T: Send + 'static>(work: impl FnOnce() -> Answer<T> + Send + 'static) -> Answer<T> {
    spawn_blocking(work).await.map_err(|_| "Something went wrong. Please try again.".to_string())?
}

/// tells the window what is going on; only words, never what else a message carries
fn say(app: &AppHandle, words: &str) {
    let _ = app.emit("say", words);
}
/// how far a download is: in the window, and on the launcher's picture in the Dock for whoever does something else meanwhile
fn load(app: &AppHandle, done: u64, all: u64) {
    static TOLD: AtomicU64 = AtomicU64::new(0);
    let _ = app.emit("load", json!({ "done": done.min(all), "all": all }));
    let percent = 100 * done.min(all) / all.max(1);
    if TOLD.swap(percent, Ordering::SeqCst) != percent {
        dock(app, Some(percent));
    }
}
fn dock(app: &AppHandle, percent: Option<u64>) {
    use tauri::window::{ProgressBarState, ProgressBarStatus};
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_progress_bar(ProgressBarState { status: Some(if percent.is_some() { ProgressBarStatus::Normal } else { ProgressBarStatus::None }), progress: percent });
    }
}
/// something that takes minutes. At its end the Dock's bar goes, and the picture jumps once if the player is somewhere else
struct Long(AppHandle);
impl Drop for Long {
    fn drop(&mut self) {
        dock(&self.0, None);
        if let Some(w) = self.0.get_webview_window("main") {
            let _ = w.request_user_attention(Some(tauri::UserAttentionType::Informational));
        }
    }
}
fn pass_on(app: &AppHandle, event: &Value) {
    if let (Some(done), Some(all)) = (event["completedBytes"].as_u64(), event["totalBytes"].as_u64().filter(|all| *all > 0)) {
        load(app, done, all);
    } else if let Some(words) = event["message"].as_str().or(event["line"].as_str()).and_then(engine::friendly) {
        say(app, words);
    } else if event["phase"] == "verifying" {
        say(app, "Checking the download...");
    }
}

#[tauri::command]
async fn start() -> Answer<Value> {
    off_main(|| {
        calm::back();
        // (what a game left in memory when something went wrong. On the side: nobody waits for it)
        std::thread::spawn(|| if !meter::running() { spill::clean(); });
        update::opened();
        safe::opened();
        // (its own engine: made once, in about two seconds, and again after an update of Blockintosh. Without it, Blockintosh's)
        let _ = own::renew();
        let (mac, power) = mac::this_mac();
        Ok(json!({ "mac": mac, "plans": mac::plans(&power), "engine": Engine::told(), "cinnabar": cinnabar::find().is_some(), "version": env!("CARGO_PKG_VERSION"), "quiet": safe::quiet(), "pack": shader_place().is_ok_and(|(_, list)| menus::fits(&list)) }))
    })
    .await
}

/// the player's own worlds. (Empty when there are none yet)
#[tauri::command]
async fn my_worlds() -> Answer<Vec<worlds::World>> {
    off_main(|| {
        let users = engine::users()?;
        worlds::begin(&users);
        let known = worlds::known();
        let mut all = worlds::all(&users, &known);
        for w in &mut all {
            w.copies = copies::all(&copies::folder().join(&w.id)).len();
        }
        all.extend(copies::gone(&users, &copies::folder()));
        all.extend(worlds::others(&users, &known));
        Ok(all)
    })
    .await
}

/// the switch for it, also while the game runs
#[tauri::command]
fn room(on: bool) {
    if on { calm::watch() } else { calm::stop() }
}

/// the program whose window is in front (on the main thread, as macOS wants it): the display's tests look at it
#[cfg(debug_assertions)]
fn in_front() -> Option<i32> {
    use objc2::{class, msg_send, runtime::AnyObject};
    // SAFETY: AppKit is there in every window program; an object that is not there is null and is not asked
    unsafe {
        let space: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        let program: *mut AnyObject = msg_send![space.as_ref()?, frontmostApplication];
        Some(msg_send![program.as_ref()?, processIdentifier])
    }
}

#[tauri::command]
async fn session() -> Answer<Value> {
    off_main(|| Engine::or_say()?.session()).await
}

/// the player's Xbox picture, asked once after the page is there: it may have to come from Xbox
#[tauri::command]
async fn my_face() -> Answer<Option<String>> {
    off_main(|| Ok(Engine::or_say()?.face())).await
}

/// the friends, and which of them have a world open. The numbers behind them stay on this side
#[tauri::command]
async fn friends() -> Answer<Value> {
    off_main(|| {
        let engine = Engine::or_say()?;
        let (all, worlds) = std::thread::scope(|s| {
            let worlds = s.spawn(|| engine.worlds());
            (engine.ask(&["friends"]), worlds.join().unwrap_or_default())
        });
        let all = all?;
        let list: Vec<Value> = all["friends"].as_array().into_iter().flatten().map(|f| {
            let world = worlds.iter().find(|w| w["who"].is_string() && w["who"] == f["id"]).map(|w| json!({ "key": w["key"], "name": w["name"], "players": w["players"], "most": w["most"], "full": w["full"], "closed": w["closed"], "version": w["version"] }));
            json!({ "name": f["name"], "online": f["online"], "away": f["away"], "minecraft": f["bedrock"], "doing": f["presence"], "face": f["avatarURL"], "world": world })
        }).collect();
        Ok(json!({ "state": all["state"], "message": all["message"], "friends": list }))
    })
    .await
}

#[tauri::command]
async fn sign_in(app: AppHandle) -> Answer<()> {
    let turn = Turn::take()?;
    off_main(move || {
        let _turn = turn;
        say(&app, "Please sign in, in Microsoft's window. After it closes, give me a moment...");
        Engine::or_say()?.sign_in(|e| pass_on(&app, &e)).map_err(explain)
    })
    .await
}

#[tauri::command]
async fn sign_out() -> Answer<()> {
    let turn = Turn::take()?;
    off_main(move || {
        let _turn = turn;
        Engine::or_say()?.sign_out()
    })
    .await
}

#[tauri::command]
async fn get_game(app: AppHandle, version: Option<String>) -> Answer<()> {
    let turn = Turn::take()?;
    off_main(move || {
        let (_turn, _long) = (turn, Long(app.clone()));
        ready::room_for(6)?;
        say(&app, "Getting Minecraft from the Microsoft Store...");
        Engine::or_say()?.get_game(version.as_deref(), |e| pass_on(&app, &e))
    })
    .await
}
/// looks at all of Minecraft's files, and gets the same version again if some are broken. True: it had to
#[tauri::command]
async fn mend(app: AppHandle) -> Answer<bool> {
    let turn = Turn::take()?;
    off_main(move || {
        let (_turn, _long) = (turn, Long(app.clone()));
        if meter::running() {
            return Err("Close Minecraft first.".into());
        }
        say(&app, "Looking at all of Minecraft's files...");
        Engine::or_say()?.mend_game(|e| pass_on(&app, &e), || {
            say(&app, "Some files are broken. Getting them again...");
            ready::room_for(6)
        })
    })
    .await
}
/// whether all files of Minecraft are there (none: it could not be told, or the game runs)
#[tauri::command]
async fn whole() -> Answer<Option<bool>> {
    off_main(|| if meter::running() { Ok(None) } else { Engine::or_say()?.whole() }).await
}
/// a newer Minecraft than the installed one, if there is one
#[tauri::command]
async fn newer() -> Answer<Option<String>> {
    off_main(|| Engine::or_say()?.newer()).await
}
/// "not now": the download ends, and the version that is there can be played
#[tauri::command]
async fn stop_load() -> Answer<bool> {
    off_main(|| Ok(engine::stop_load())).await
}

/// the part that runs Minecraft, for a player who has none yet
#[tauri::command]
async fn get_engine(app: AppHandle) -> Answer<()> {
    let turn = Turn::take()?;
    off_main(move || {
        let (_turn, _long) = (turn, Long(app.clone()));
        ready::room_for(6)?;
        let _alone = safe::alone(&safe::folder().join("engine.lock")).ok_or("Another launcher is working on it right now.")?;
        say(&app, "Getting the part that runs Minecraft...");
        let r = own::release();
        own::want(true)?;
        own::fetch(&r, &own::place(), |done| {
            load(&app, done, r.size);
            if done >= r.size {
                say(&app, "Checking it and unpacking it...");
            }
        })
    })
    .await
}
/// the launcher's own engine, or Blockintosh's program
#[tauri::command]
async fn engine_of(own: bool) -> Answer<()> {
    off_main(move || {
        if meter::running() {
            return Err("Close Minecraft first.".into());
        }
        own::want(own)?;
        own::renew().map(|_| ())
    })
    .await
}

/// the other way to play: Cinnabar, a Bedrock game of its own for the Mac
#[tauri::command]
async fn get_cinnabar(app: AppHandle) -> Answer<()> {
    let turn = Turn::take()?;
    off_main(move || {
        let (_turn, _long) = (turn, Long(app.clone()));
        say(&app, "Getting Cinnabar...");
        cinnabar::get(|done, all| load(&app, done, all))
    })
    .await
}
#[tauri::command]
async fn play_cinnabar() -> Answer<()> {
    off_main(cinnabar::play).await
}

/// what would make Minecraft slow right now
#[tauri::command]
async fn ready() -> Answer<Value> {
    off_main(|| Ok(ready::look().into())).await
}

/// where packets get lost
#[tauri::command]
async fn net_look() -> Answer<Value> {
    off_main(|| Ok(net::look())).await
}

/// a cleaned file about the last start, in Downloads
#[tauri::command]
async fn report(about: Value, name: Option<String>) -> Answer<String> {
    off_main(move || {
        let me = home().file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let (downloads, told) = (home().join("Downloads"), json!({ "launcher": env!("CARGO_PKG_VERSION"), "mac": mac::this_mac().0, "engine": Engine::told(), "now": ready::look(), "starts": starts::told(&starts_file()), "benchmarks": bench::told(&bench::file()), "notes": safe::noted(), "page": about }));
        let name = report::write(&downloads, &home().join("Library/Application Support/BedrockOnMacOS/logs/launches"), &told, &[&me, name.as_deref().unwrap_or("")])?;
        let _ = Command::new("/usr/bin/open").arg("-R").arg(downloads.join(&name)).status();
        Ok(name)
    })
    .await
}

/// a sign-in that failed may be Xbox's own trouble: then the player hears that, and not that they did something wrong
fn explain(wrong: String) -> String {
    if wrong.starts_with("Microsoft") && ready::xbox_down() { "Xbox itself has a problem right now. It is not you. Please try again later.".into() } else { wrong }
}

/// what counts for this start only. (What the page does not say is off: a page in trouble can start the game with nothing said at all)
#[derive(Deserialize, Default)]
#[serde(default)]
struct Extras {
    /// fewer frames when the Mac is hot (only a newer Blockintosh can)
    cool: bool,
    /// Apple's own display, drawn into the game
    apple: bool,
    /// three frames in line instead of two
    buffer: bool,
    /// two pictures in line and nothing else that sets a pace (parts.js, calmly)
    calm: bool,
    /// slower while another app is in front, so that the Mac has room for it
    room: bool,
    /// Wine's faster way to wait (only the own engine)
    quick: bool,
    /// the number of the realm to start in (only the own engine)
    realm: Option<String>,
    /// one of the servers the player wrote down (only the own engine)
    server: Option<String>,
    /// the friend's world to start in, by its key (only the own engine)
    world: Option<String>,
    /// the folder of the player's own world to start in (only the own engine)
    load: Option<String>,
    /// the launcher's own window goes away while the game is in front
    rest: bool,
    /// HaveN's loading screen over the game, with this name on it
    cover: Option<String>,
    /// a copy of every world that was played, once the game is closed
    copies: bool,
    /// no sound while the player is in another app (only the own engine)
    hush: bool,
    /// how HaveN's realm is right now, as the page shows it. Nothing: not known
    ours: Option<String>,
    /// for a benchmark: the settings as the page names them, and how long one takes (seconds)
    with: Option<Map<String, Value>>,
    bench: Option<u64>,
}

/// at the end of a game, however it came to that
struct Shut(AppHandle);
impl Drop for Shut {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let _ = self.0.emit("game", false);
        }
        OPEN.store(false, Ordering::SeqCst);
    }
}

fn number(id: &str) -> bool {
    !id.is_empty() && id.len() <= 20 && id.bytes().all(|b| b.is_ascii_digit())
}
/// The way into a realm (realms.py, way_in): its invite, and the realm awake. It answers while the rest is made ready. How long the waking took is kept, without which realm it was
fn way_in(id: String) -> std::sync::mpsc::Receiver<Value> {
    let (done, door) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let args = [id.clone(), invites::of(&invites_file(), &id)];
        let way = Engine::or_say().and_then(|e| e.realms("door", &args)).unwrap_or_default();
        if way["awake"].is_boolean() {
            let _ = safe::keep(&safe::folder().join("realm-woke.json"), &json!({ "awake": way["awake"], "seconds": way["seconds"], "tries": way["tries"] }));
        }
        let _ = done.send(way);
    });
    door
}
fn invites_file() -> PathBuf {
    home().join("Library/Application Support/HaveN Launcher/realm-invites.json")
}

#[tauri::command]
async fn play(app: AppHandle, extras: Extras) -> Answer<()> {
    let turn = Turn::take()?;
    off_main(move || {
        let _turn = turn;
        let mut start = starts::Start::now();
        let engine = Engine::or_say()?;
        say(&app, "Looking for your Minecraft...");
        let door = extras.realm.clone().filter(|id| number(id)).map(way_in);
        let now = engine.ask(&["status"])?;
        if now["running"].as_bool().unwrap_or(false) {
            return Err("Minecraft is already open.".into());
        }
        let game = engine::newest(&now["installed"]).and_then(|b| b["path"].as_str()).ok_or("Minecraft is not installed yet.")?.to_string();
        let backend = now["graphicsBackend"].as_str().ok_or("Blockintosh gave no graphics choice.")?.to_string();
        let with = ["--game-dir", game.as_str(), "--graphics-backend", backend.as_str()];
        // (the start itself does both of these once more, with the same words when something is wrong. An engine of another version may not)
        if !engine.own {
            say(&app, "Checking your sign-in...");
            if !engine.ask(&[&["launch-check"], &with[..]].concat()).map_err(explain)?["ready"].as_bool().unwrap_or(false) {
                return Err(explain("Microsoft did not accept the saved sign-in. Sign in once more and Minecraft starts by itself.".into()));
            }
            let _ = engine.ask(&[&["arke-prepare"], &with[..]].concat());
        }
        say(&app, "Starting Minecraft...");
        let mut noted = extras.with;
        if let (Some(w), Ok((place, list))) = (noted.as_mut(), shader_place()) {
            let on = shaders::on(&place, &list);
            if !on.is_empty() { w.insert("pack".into(), on.join(", ").into()); }
        }
        bench::ready(noted, extras.bench);
        // (the game's own icon and name in the Dock: this Wine turns AVX on for Rosetta by starting itself once more, as plain
        // "wine", and so loses Blockintosh's Minecraft program around it. With the same value already set it does not have to.
        // Blockintosh's next version, with Wine 10, starts that program again instead; then this changes nothing)
        let mut extra = vec![("ROSETTA_ADVERTISE_AVX", "1".to_string())];
        // (the same four values Blockintosh's own window sends: fewer frames in the background and when the Mac is hot)
        extra.extend([("BOM_METAL_BACKGROUND_FPS", "30".to_string()), ("BOM_BACKGROUND_FPS", "30".to_string()), ("BOM_METAL_THERMAL_FPS", if extras.cool { "45" } else { "0" }.to_string())]);
        if extras.quick && engine.can("quick") {
            extra.push(("HAVEN_MSYNC", "1".to_string()));
        }
        // (the link only where the engine takes it. The game's own list has the server in any case)
        let mut by_hand = None;
        if let Some(id) = &extras.server {
            let options = Engine::place().ok().and_then(|p| inside::file(&p));
            let link = servers::way_in(id, options.as_deref()).ok_or("This server is not in your list any more.")?;
            if engine.own && own::takes_servers(engine.app()) { extra.push(("HAVEN_SERVER", link)) } else { by_hand = Some("now press play, then servers") }
        }
        if let Some(link) = extras.world.filter(|_| engine.can("join")).and_then(|key| engine::link_of(&key)) {
            extra.push(("HAVEN_JOIN", link));
        }
        if let Some(guard) = engine.can("window").then(|| window::ready(&home().join("Library/Application Support/HaveN Launcher"))).flatten() {
            extra.push(("HAVEN_WINDOW", guard.to_string_lossy().into()));
            if extras.hush {
                extra.push(("HAVEN_HUSH", "1".into()));
            }
        }
        // (Minecraft switches the packs off when it was closed while it loaded them: ours goes back on)
        let mut stays = shader_place().ok().map(|(place, list)| stays::Stays::begin(safe::folder().join("stays.json"), &place, list)).map(|(stays, back)| {
            if back { say(&app, "Switching the HaveN Resource Pack back on..."); }
            stays
        });
        // (never in full screen: neither the engine's own, nor the one the game remembers from F11. The player asked for a window, always)
        if engine.own {
            own::starts_in_a_window(engine.app());
        }
        if let Some(file) = Engine::place().ok().and_then(|p| inside::file(&p)) {
            let _ = inside::in_a_window(&file);
        }
        // (the newer menus, and the way into the player's own world: Minecraft opens at its Play page, and a script of ours presses the world there)
        let mine = engine::users().map(|users| worlds::all(&users, &worlds::known())).unwrap_or_default();
        let realm = extras.ours.as_deref().filter(|s| ["open now", "closed right now"].contains(s)).unwrap_or_default();
        // (made bigger by the Mac afterwards, the picture has fewer dots again)
        let fine = now["highDPI"] == true && [Value::Null, "off".into()].contains(&now[if backend == "dxmt" { "mullionMetalFXScale" } else { "gptkMetalFXScale" }]);
        let pages = menus::With { fine, again: mine.first().map(|w| (w.id.as_str(), w.name.as_str())), worlds: mine.len(), realm, pack: has_menus(&engine), menus: true, world: extras.load.as_deref().filter(|_| engine.own && own::takes_play(engine.app())) };
        let laid = (engine.own && own::takes_menus(engine.app()) && (pages.pack || pages.world.is_some())).then(|| menus::start(&menus_folder(), Path::new(&game), pages)).flatten();
        let (menus, all) = (laid.as_ref().map(|(place, _)| place), pages.pack && pages.menus);
        if let Some(menus) = menus {
            extra.push(("HAVEN_MENUS", menus.to_string_lossy().into()));
        }
        if laid.as_ref().is_some_and(|(_, leads)| *leads) {
            extra.push(("HAVEN_PLAY", "1".into()));
        } else if extras.load.is_some() {
            by_hand = Some("now press play, then your world");
        }
        // (awake, it answers while the rest is made ready, and nobody waits. Asleep, it needs up to a minute)
        if let Some(door) = door {
            let way = door.recv_timeout(Duration::from_secs(4)).unwrap_or_else(|_| {
                say(&app, "Waking up the realm...");
                let way = door.recv_timeout(Duration::from_secs(70)).unwrap_or_default();
                start = starts::Start::now(); // (how long a start takes is about this Mac, not about the realm)
                say(&app, "Starting Minecraft...");
                way
            });
            match way["code"].as_str() {
                Some(code) if engine.own && own::takes_invites(engine.app()) => extra.push(("HAVEN_INVITE", code.into())),
                None if way["mine"] == true => return Err("Minecraft needs your realm's invite to go right in. Press Make an invite on your realm's page, then press Play again.".into()),
                _ => by_hand = Some("now press play, then realms"), // (Minecraft opens its menu, and the loading screen says where the realm is)
            }
        }
        // (the game counts as open when its own process says so; should those words ever change, after 45 seconds of quiet)
        let (mut open, since) = (false, Instant::now());
        // (whatever goes wrong from here on: afterwards the game counts as closed again, or the launcher's window could not be closed any more)
        let _shut = Shut(app.clone());
        games::begins();
        let began = std::time::SystemTime::now();
        if extras.room {
            room(true);
        }
        let to = |name: &str| extra.iter().any(|(k, _)| *k == name);
        let to = if to("HAVEN_PLAY") { curtain::To::World } else if to("HAVEN_INVITE") || to("HAVEN_JOIN") || to("HAVEN_SERVER") { curtain::To::Far } else { curtain::To::Menu };
        let cover = extras.cover.map(|name| cover::Cover::ready(&app, to, by_hand.map_or(name, Into::into)));
        // (the game always tells its frames, one line a second: so the debug display can come on at any time)
        let more = [(true, "--latency-trace"), (extras.apple, "--metal-hud"), (extras.buffer, "--triple-buffering")];
        let more: Vec<&str> = more.iter().filter(|(on, _)| *on).map(|(_, word)| *word).collect();
        // (and how it runs is remembered, so vibrant visuals can be made to fit this Mac: ran.rs)
        let inside = || Engine::place().ok().and_then(|p| inside::file(&p)).and_then(|f| std::fs::read_to_string(f).ok()).map(|t| inside::read(&t)).unwrap_or_default();
        let shader = || shader_place().ok().and_then(|(place, list)| shaders::key(&place, &list));
        let (before, pack, mut watch) = (inside(), shader(), None);
        let ended = engine.follow(&[&["play"], &with[..], &more].concat(), &extra, |e| {
            if !open && (e["line"].as_str().is_some_and(|l| l.contains("BOM_GAME_HOST_STARTED")) || e.is_null() && since.elapsed().as_secs() > 45) {
                open = true;
                OPEN.store(true, Ordering::SeqCst);
                let _ = app.global_shortcut().register(bench::KEY);
                if extras.rest {
                    rests(&app);
                }
                let _ = app.emit("game", true);
            }
            let told = e["line"].as_str().is_some_and(|l| start.line(l));
            if let Some(s) = stays.as_mut() {
                s.line(start.reached("menu"));
            }
            if told {
                start.keep(&starts_file());
                if let Some(menus) = menus.filter(|_| start.reached("world")) {
                    menus::went(menus);
                }
            }
            if let Some(log) = e["line"].as_str().and_then(|l| l.strip_prefix("Persistent launch log: ")) {
                if let Some(cover) = &cover {
                    cover.follow(PathBuf::from(log));
                }
                watch.get_or_insert_with(|| ran::Watch::start(PathBuf::from(log)));
            }
            pass_on(&app, &e);
        });
        OPEN.store(false, Ordering::SeqCst);
        if let Some(s) = stays.filter(|_| open) {
            s.end();
        }
        menus.into_iter().for_each(|m| menus::went(m));
        let _ = app.global_shortcut().unregister(bench::KEY);
        drop(cover);
        let seen = watch.map(ran::Watch::end);
        let tight = seen.as_ref().is_some_and(|s| s.tight);
        if let Some(seen) = seen {
            // (the steady way: for the engine vsync is off and there is no limit, and yet the screen sets the pace)
            let paced = json!({ "vsync": true, "fps": mac::hz() });
            if let Some(with) = ran::with(&before, &inside(), if extras.calm { &paced } else { &now["graphics"] }, mac::hz()) {
                ran::keep(&ran_file(), &seen, with, pack.filter(|p| shader().as_ref() == Some(p)));
            }
        }
        let _ = app.emit("game", false);
        std::thread::spawn(spill::clean);
        if extras.copies && open {
            if let Ok(users) = engine::users() {
                copies::after_game(&users, &copies::folder(), copies::now());
            }
        }
        // (should a game ever fall before its menu with what we laid beside it: the next start goes without. A sentence of the engine that says what is wrong
        // has nothing to do with that, and the player needs to read it)
        let menu = start.reached("menu");
        let fell = menus.is_some() && !menu && !games::asked() && since.elapsed().as_secs() < 120 && ended.as_ref().is_err_and(|e| e.contains("returned exit status"));
        if fell {
            menus::rest(&menus_folder(), Path::new(&game), all);
        } else if menus.is_some() && menu {
            menus::well(&menus_folder());
        }
        if fell && !open {
            return Err(ANOTHER_WAY.into());
        }
        // (should the own engine ever not start the game: the next try is with Blockintosh's, if that is there)
        if ended.as_ref().is_err_and(|e| !open && !["Microsoft", "Blockintosh is busy"].iter().any(|w| e.starts_with(w))) && engine.own && Engine::installed().is_some() {
            let _ = own::want(false);
            return Err(ANOTHER_WAY.into());
        }
        // (the page that asked may be gone by now: the next one is told)
        let ended = ended.map_err(|e| if fell { ANOTHER_WAY.into() } else if open { closed(e, tight) } else { explain(e) });
        let long = if open { since.elapsed().as_secs() } else { 0 };
        if open {
            games::over(&games::file(), long, ended.is_err());
            // (what this game wrote itself: its settings, should they ever break, and whose folder it is)
            if let Some(file) = Engine::place().ok().and_then(|p| inside::file(&p)).filter(|f| f.metadata().and_then(|m| m.modified()).is_ok_and(|t| t >= began)) {
                worlds::learn(&file);
                if ended.is_ok() {
                    inside::remember(&file);
                }
            }
        }
        *LAST.held() = json!({ "wrong": ended.as_ref().err().filter(|_| open), "long": long });
        ended
    })
    .await
}

const ANOTHER_WAY: &str = "Minecraft did not start. Press Play again: then I try it another way.";
fn menus_folder() -> PathBuf {
    home().join("Library/Application Support/HaveN Launcher/menus")
}
/// the newer menus go with the HaveN Resource Pack, and only our own engine can show them
fn has_menus(engine: &Engine) -> bool {
    engine.own && shader_place().is_ok_and(|(_, list)| menus::fits(&list))
}
fn starts_file() -> PathBuf {
    home().join("Library/Application Support/HaveN Launcher/starts.json")
}
fn ran_file() -> PathBuf {
    home().join("Library/Application Support/HaveN Launcher/ran.json")
}
/// the last game: why it ended, if something was wrong, and after how many seconds
static LAST: Mutex<Value> = Mutex::new(Value::Null);
/// a game that ended by itself, in words a player can do something with
fn closed(wrong: String, tight: bool) -> String {
    if tight {
        "Your Mac had no memory left, so Minecraft closed. Close other apps before you play.".into()
    } else if wrong.starts_with("Blockintosh stopped") {
        "Minecraft closed by itself. That happens now and then: just start it again.".into()
    } else if wrong.contains("returned exit status") {
        // (it can also fall over its own feet while the player closes it: "by itself" would be wrong then)
        "Minecraft closed with an error. That happens now and then: just start it again.".into()
    } else {
        wrong
    }
}
/// once, when the steady way comes (app.js, steady)
#[tauri::command]
fn ran_anew() {
    ran::anew(&ran_file());
}
/// how the last game ran, and what that means for vibrant visuals
#[tauri::command]
fn how_it_ran() -> Value {
    let mut told = ran::told(&ran_file());
    let last = LAST.held().take();
    (told["wrong"], told["long"]) = (last["wrong"].clone(), last["long"].clone());
    (told["played"], told["fell"]) = (games::played(&games::file()), json!(games::fell(&games::file())));
    told
}

#[tauri::command]
async fn stop() -> Answer<()> {
    games::asked_to_end();
    off_main(|| Engine::or_say()?.ask(&["stop-game"]).map(|_| ())).await
}

/// writes the player's choice into Blockintosh's settings, for the next start
#[tauri::command]
async fn save(wish: mac::Wish) -> Answer<()> {
    let turn = Turn::take()?;
    off_main(move || {
        let _turn = turn;
        if !wish.fine() {
            return Err("There is no such choice.".into());
        }
        let engine = Engine::or_say()?;
        let on = |yes: bool| if yes { "on" } else { "off" };
        if let (Some(fps), Some(vsync)) = (wish.fps, wish.vsync) {
            engine.set(&["graphics", "--edition", "release", "--vsync", on(vsync), "--fps", &fps.to_string()])?;
        }
        if let Some(sharp) = wish.sharp {
            engine.set(&["display-setting", "--hidpi", on(sharp)])?;
        }
        if let Some(draw) = wish.draw.as_deref() {
            let apple = if mac::system().split('.').next().and_then(|n| n.parse().ok()).unwrap_or(0) >= 27 { "d3dmetal" } else { "d3dmetal-gptk3" };
            engine.set(&["graphics-backend", "--backend", if draw == "mullion" { "dxmt" } else { apple }])?;
        }
        // (each way to draw keeps its own upscaling)
        let upscaling: &[&str] = if (wish.scale.is_some() || wish.edge.is_some()) && engine.ask(&["status"])?["graphicsBackend"] == "dxmt" {
            &["fex-metalfx-setting", "--lane", "mullion"]
        } else {
            &["gptk-metalfx-setting"]
        };
        if let Some(scale) = &wish.scale {
            engine.set(&[upscaling, &["--scale", scale]].concat())?;
        }
        if let Some(edge) = &wish.edge {
            engine.set(&[upscaling, &["--sharpness", edge]].concat())?;
        }
        if let Some(older) = wish.older {
            engine.set(&["metal3-setting", "--enabled", on(older)])?;
        }
        if let Some(fresh) = wish.fresh {
            engine.set(&["treatment-cache-setting", "--edition", "release", "--enabled", on(fresh)])?;
        }
        Ok(())
    })
    .await
}

/// the same for Minecraft's own settings. "open": it runs, and would write its own over them when it closes
#[tauri::command]
async fn save_inside(wish: Map<String, Value>) -> Answer<()> {
    off_main(move || {
        if meter::running() {
            return Err("open".into());
        }
        inside::write(&inside::file(&Engine::place()?).ok_or("Start Minecraft once, then you can change its settings here.")?, &wish)
    })
    .await
}

/// opens a link with whatever takes it. False: nothing does
pub(crate) fn open_link(link: &str) -> bool {
    Command::new("/usr/bin/open").arg(link).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}
/// fills it with numbers nobody can guess
pub(crate) fn chance(into: &mut [u8]) -> Option<()> {
    std::io::Read::read_exact(&mut std::fs::File::open("/dev/urandom").ok()?, into).ok()
}
fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

// ------------------------------------------------------------------ the menu bar and the launcher's own window
/// the small H at the top of the screen, there while the launcher is open, also over the game
fn menu_bar(app: &tauri::App) -> tauri::Result<()> {
    use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
    let tick = CheckMenuItem::with_id(app, "display", "Debug display", true, false, Some("Ctrl+Alt+D"))?;
    let item = |id: &str, name: &str| MenuItem::with_id(app, id, name, true, None::<&str>);
    let shows = Submenu::with_items(app, "Show", true, &[&item("much fps", "Only FPS")?, &item("much graph", "FPS and graph")?, &item("much all", "What I picked")?, &item("much full", "Everything")?])?;
    let sizes = Submenu::with_items(app, "Size", true, &[&item("big 75", "Small")?, &item("big 100", "Normal")?, &item("big 125", "Big")?, &item("big 150", "Very big")?])?;
    let menu = Menu::with_items(app, &[
        &tick,
        &shows,
        &sizes,
        &MenuItem::with_id(app, "corner", "Put it back in its corner", true, None::<&str>)?,
        &PredefinedMenuItem::separator(app)?,
        &MenuItem::with_id(app, "bench", "Benchmark (in a world)", true, Some(bench::KEY))?,
        &PredefinedMenuItem::separator(app)?,
        &MenuItem::with_id(app, "launcher", "Open HaveN Launcher", true, None::<&str>)?,
    ])?;
    app.manage(display::Tick(tick));
    let mut icon = tauri::tray::TrayIconBuilder::with_id("haven").menu(&menu).tooltip("HaveN Launcher").on_menu_event(|app, e| match e.id().as_ref() {
        "display" => display::flip(app),
        "bench" => bench::flip(app),
        "corner" => {
            let app = app.clone();
            std::thread::spawn(move || display::home_again(&app));
        }
        "launcher" => come_back(app),
        id => {
            let change = match id.split_once(' ') {
                Some(("much", much)) => json!({ "much": much }),
                Some(("big", big)) => json!({ "big": big.parse::<u64>().ok() }),
                _ => return,
            };
            let app = app.clone();
            std::thread::spawn(move || display::look_like(&app, &change));
        }
    });
    if let Some(i) = app.default_window_icon() {
        icon = icon.icon(i.clone());
    }
    icon.build(app)?;
    Ok(())
}
/// Minecraft is open
static OPEN: AtomicBool = AtomicBool::new(false);
/// the launcher's window, from wherever it is: hidden, in the Dock, or resting
fn come_back(app: &AppHandle) {
    wake(app, true);
}
fn wake(app: &AppHandle, front: bool) {
    let (app, quiet) = (app.clone(), !front);
    // (never on the main thread itself: a window is made there)
    std::thread::spawn(move || {
        let there = app.get_webview_window("main").or_else(|| WebviewWindowBuilder::from_config(&app, &app.config().app.windows[0]).and_then(|w| w.focused(!quiet).build()).ok().inspect(|w| stand(&app, w)));
        if let (Some(w), true) = (there, front) {
            let _ = (w.unminimize(), w.show(), w.set_focus());
        }
    });
}
/// a new window goes to its place and gets its size before anybody sees it. Waits until that is done
fn stand(app: &AppHandle, w: &tauri::WebviewWindow) {
    let (done, wait) = std::sync::mpsc::channel();
    let w = w.clone();
    let _ = app.run_on_main_thread(move || {
        fit::settle(&w);
        let _ = done.send(());
    });
    let _ = wait.recv_timeout(Duration::from_secs(2));
}
/// lets the window go, and with it everything its page holds: about 100 MB that the game can use. True: it is gone
fn rest(app: &AppHandle) -> bool {
    app.get_webview_window("main").is_some_and(|w| w.destroy().is_ok())
}
/// while the game runs and nobody has seen the launcher's window for a while, it rests. A click on the Dock brings it back
const UNSEEN: Duration = Duration::from_secs(20);
fn rests(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        calm::aside();
        let (me, mut since) = (std::process::id() as i32, None);
        while OPEN.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_secs(2));
            if app.get_webview_window("main").is_none() || calm::stands_open(me).unwrap_or(true) {
                since = None;
            } else if since.get_or_insert_with(Instant::now).elapsed() >= UNSEEN && OPEN.load(Ordering::SeqCst) {
                rest(&app);
            }
        }
        if app.get_webview_window("main").is_none() {
            come_back(&app);
        }
    });
}
fn shortcut(app: &AppHandle, key: &tauri_plugin_global_shortcut::Shortcut) {
    let is = |name: &str| name.parse::<tauri_plugin_global_shortcut::Shortcut>().is_ok_and(|s| s.id() == key.id());
    if is(bench::KEY) {
        return bench::flip(app);
    }
    let by = if is(display::KEYS[0]) { -1 } else if is(display::KEYS[1]) { 1 } else { return display::flip(app) };
    let app = app.clone();
    std::thread::spawn(move || display::step(&app, by));
}

// ------------------------------------------------------------------ Developer mode
/// packs that were replaced by an import stay here
fn kept() -> Answer<PathBuf> {
    let p = home().join("Library/Application Support/HaveN Launcher/replaced packs");
    std::fs::create_dir_all(&p).map(|_| p).map_err(|_| "I couldn't make a folder.".into())
}
fn editor() -> Option<&'static str> {
    ["Visual Studio Code", "Cursor", "Zed", "Sublime Text"].into_iter().find(|name| [PathBuf::from("/Applications"), home().join("Applications")].iter().any(|p| p.join(format!("{name}.app")).exists()))
}
fn show(args: &[&std::ffi::OsStr]) -> Answer<()> {
    Command::new("/usr/bin/open").args(args).status().ok().filter(|s| s.success()).map(|_| ()).ok_or("I couldn't open that.".into())
}

/// a file, marked in its folder; or a folder, open
pub(crate) fn reveal(at: &Path) -> Answer<()> {
    if at.is_dir() { show(&[at.as_os_str()]) } else { show(&["-R".as_ref(), at.as_os_str()]) }
}
#[tauri::command]
async fn dev_look(app: AppHandle) -> Answer<Value> {
    off_main(move || {
        let place = Engine::place()?;
        Ok(json!({ "packs": dev::packs(&place), "editor": editor(), "port": link::PORT, "linked": app.state::<link::Link>().on() }))
    })
    .await
}

/// a folder of com.mojang, or one pack; `edit`: in the code editor instead of Finder
#[tauri::command]
async fn dev_open(what: String, folder: Option<String>, edit: bool) -> Answer<()> {
    off_main(move || {
        let place = Engine::place()?;
        let users = place.ancestors().nth(4).map(Path::to_path_buf).unwrap_or_default();
        let path = match (what.as_str(), folder) {
            (kind, Some(name)) => dev::pack(&place, kind, &name)?,
            ("mojang", None) => place,
            ("bp", None) => place.join("development_behavior_packs"),
            ("rp", None) => place.join("development_resource_packs"),
            ("worlds", None) => inside::file(&place).and_then(|f| Some(f.ancestors().nth(2)?.join("minecraftWorlds"))).ok_or("There are no worlds yet.")?,
            ("logs", None) => users.join("logs"),
            ("kept", None) => kept()?,
            _ => return Err("There is no such folder.".into()),
        };
        if !path.is_dir() {
            return Err("This folder is not there yet.".into());
        }
        match editor().filter(|_| edit) {
            Some(program) => show(&["-a".as_ref(), program.as_ref(), path.as_os_str()]),
            None => show(&[path.as_os_str()]),
        }
    })
    .await
}

/// the packs as one file in Downloads, shown in Finder. Gives back its name
#[tauri::command]
async fn dev_export(packs: Vec<(String, String)>) -> Answer<String> {
    off_main(move || {
        let place = Engine::place()?;
        let packs = packs.iter().map(|(kind, name)| dev::pack(&place, kind, name)).collect::<Answer<Vec<_>>>()?;
        let file = dev::export(&packs, &home().join("Downloads"))?;
        show(&["-R".as_ref(), file.as_os_str()])?;
        Ok(file.file_name().unwrap_or_default().to_string_lossy().into_owned())
    })
    .await
}

/// a new version of these packs. `least`: what the realm has. Only while Minecraft is closed: it writes its worlds' lists itself
#[tauri::command]
async fn dev_raise(packs: Vec<(String, String)>, least: Vec<(String, String)>) -> Answer<Vec<Value>> {
    off_main(move || {
        if meter::running() {
            return Err("Close Minecraft first. It holds the packs right now.".into());
        }
        let place = Engine::place()?;
        let packs = packs.iter().map(|(kind, name)| dev::pack(&place, kind, name)).collect::<Answer<Vec<_>>>()?;
        raise::raise(&packs, &least, place.ancestors().nth(3).ok_or("I can't find your worlds.")?, &kept()?)
    })
    .await
}

/// a file dropped on the window, or one the player picks: a world or packs, the way Blockintosh takes them. For a developer a pack goes to
/// the ones that are being made, over the one that is there. Empty: nothing picked
#[tauri::command]
async fn bring_in(file: Option<PathBuf>, dev: bool) -> Answer<Vec<String>> {
    off_main(move || {
        let Some(file) = file.or_else(|| pick("Pick a world or a pack: .mcworld, .mcpack, .mcaddon or .zip")) else { return Ok(vec![]) };
        match file.extension().map(|e| e.to_string_lossy().to_lowercase()).as_deref() {
            Some("mcpack" | "mcaddon" | "zip") if dev => dev::import(&Engine::place()?, &file, &kept()?),
            Some("mcworld" | "mctemplate" | "mcpack" | "mcaddon" | "zip") => {
                if meter::running() {
                    return Err("Close Minecraft first.".into());
                }
                // (the engine does one long thing at a time: a download that began meanwhile would fail)
                let _turn = Turn::take()?;
                Engine::or_say()?.set(&["import-content", "--files", &file.to_string_lossy()])?;
                Ok(vec![file.file_stem().unwrap_or_default().to_string_lossy().into_owned()])
            }
            _ => Err("I can take .mcpack, .mcaddon, .zip and .mcworld files.".into()),
        }
    })
    .await
}

/// files somebody opened with the launcher, until the page takes them: while the game runs they wait here, for the page may be gone
static HANDED: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
/// the launcher has its window. (macOS hands the file over before that, if the file is what opened the launcher: a second window must not be made then)
static READY: AtomicBool = AtomicBool::new(false);
fn takes(file: &Path) -> bool {
    file.is_file() && file.extension().is_some_and(|x| ["mcworld", "mctemplate", "mcpack", "mcaddon"].iter().any(|e| x.eq_ignore_ascii_case(e)))
}
#[tauri::command]
async fn handed(take: bool) -> Answer<Value> {
    off_main(move || {
        let (open, busy) = (meter::running(), BUSY.load(Ordering::SeqCst));
        Ok(json!({ "open": open, "busy": busy, "files": files(take && !open && !busy) }))
    })
    .await
}
fn files(take: bool) -> Vec<PathBuf> {
    // (a trial brings nothing into anybody's game)
    #[cfg(debug_assertions)]
    if std::env::var("HAVEN_TRY").is_ok() {
        println!("the page asks for the files (take: {take}): {:?}", HANDED.held());
        return vec![];
    }
    let mut all = HANDED.held();
    if take { std::mem::take(&mut *all) } else { all.clone() }
}
fn hand(files: Vec<PathBuf>) -> bool {
    let mut all = HANDED.held();
    let new: Vec<PathBuf> = files.into_iter().filter(|f| takes(f) && !all.contains(f)).take(20).collect();
    all.extend(new.iter().cloned());
    !new.is_empty()
}

/// the shader packs. The game reads its list when it starts and writes it when it ends, so it is changed only while the game is closed
fn shader_place() -> Answer<(PathBuf, PathBuf)> {
    let place = Engine::place()?;
    let list = inside::file(&place).ok_or("Start Minecraft once, then shaders work here.")?.with_file_name("global_resource_packs.json");
    Ok((place, list))
}
fn only_closed() -> Answer<()> {
    if meter::running() { Err("Close Minecraft first.".into()) } else { Ok(()) }
}
#[tauri::command]
async fn game_open() -> Answer<bool> {
    off_main(|| Ok(meter::running())).await
}
#[tauri::command]
async fn shaders() -> Answer<Value> {
    off_main(|| shader_place().map(|(place, list)| shaders::look(&place, &list, memory()))).await
}
/// none: there is no shader pack in this file. Empty: nothing picked
#[tauri::command]
async fn shader_add(file: Option<PathBuf>) -> Answer<Option<Vec<String>>> {
    off_main(move || {
        let Some(file) = file.or_else(|| pick("Pick a shader pack made for vibrant visuals: .mcpack, .mcaddon or .zip")) else { return Ok(Some(vec![])) };
        if !file.extension().is_some_and(|x| ["mcpack", "mcaddon", "zip"].iter().any(|e| x.eq_ignore_ascii_case(e))) {
            return Ok(None);
        }
        only_closed()?;
        shaders::add(&shader_place()?.0, &file, &kept()?)
    })
    .await
}
#[tauri::command]
async fn shader_on(folder: String, on: bool, sub: Option<String>) -> Answer<()> {
    off_main(move || only_closed().and_then(|_| shader_place()).and_then(|(place, list)| shaders::turn(&place, &list, &folder, on, sub.as_deref()))).await
}
#[tauri::command]
async fn shader_mend(folder: String, sub: Option<String>) -> Answer<usize> {
    off_main(move || only_closed().and_then(|_| shader_place()).and_then(|(place, _)| shaders::mend(&place, &folder, sub.as_deref()))).await
}
#[tauri::command]
async fn shader_drop(folder: String) -> Answer<()> {
    off_main(move || only_closed().and_then(|_| shader_place()).and_then(|(place, list)| shaders::drop_it(&place, &list, &folder, &kept()?))).await
}
/// a pack leaves the list of those that count everywhere, by its number: one that keeps vibrant visuals off
#[tauri::command]
async fn pack_off(id: String) -> Answer<()> {
    off_main(move || only_closed().and_then(|_| shader_place()).and_then(|(_, list)| shaders::take_out(&list, &id))).await
}
/// the launcher's picture in the Dock, as long as it is open. (The app's own file stays as it is: a changed one would no longer fit its signature.) Anything else: its own one again
#[tauri::command]
fn dock_face(app: AppHandle, icon: String) {
    let png: Option<&'static [u8]> = match icon.as_str() {
        "launcher" => Some(include_bytes!("../icons/dock/launcher.png")),
        "realm" => Some(include_bytes!("../icons/dock/realm.png")),
        "pack" => Some(include_bytes!("../icons/dock/pack.png")),
        "realms" => Some(include_bytes!("../icons/dock/realms.png")),
        _ => None,
    };
    let _ = app.run_on_main_thread(move || {
        use objc2::{class, msg_send, runtime::AnyObject};
        objc2::rc::autoreleasepool(|_| unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            let mut image: *mut AnyObject = std::ptr::null_mut();
            if let Some(b) = png {
                let data: *mut AnyObject = msg_send![class!(NSData), dataWithBytes: b.as_ptr().cast::<std::ffi::c_void>(), length: b.len()];
                let new: *mut AnyObject = msg_send![class!(NSImage), alloc];
                image = msg_send![new, initWithData: data];
                image = msg_send![image, autorelease];
            }
            let _: () = msg_send![app, setApplicationIconImage: image];
        });
    });
}
// ------------------------------------------------------------------ the page of the packs (packs.rs, java.rs)
#[tauri::command]
async fn packs_look() -> Answer<Value> {
    off_main(|| shader_place().map(|(place, list)| packs::look(&place, &list, memory()))).await
}
#[tauri::command]
async fn pack_turn(folder: String, on: bool) -> Answer<()> {
    off_main(move || only_closed().and_then(|_| shader_place()).and_then(|(place, list)| packs::turn(&place, &list, &folder, on))).await
}
#[tauri::command]
async fn pack_fit(folder: String) -> Answer<()> {
    off_main(move || only_closed().and_then(|_| shader_place()).and_then(|(place, _)| packs::fit(&place, &folder))).await
}
#[tauri::command]
async fn pack_throw(kind: String, folder: String) -> Answer<()> {
    off_main(move || only_closed().and_then(|_| shader_place()).and_then(|(place, list)| packs::throw(&place, &list, &kind, &folder, &kept()?))).await
}
/// into Downloads, shown in Finder. Gives back the file's name
#[tauri::command]
async fn pack_save(kind: String, folder: String) -> Answer<String> {
    off_main(move || {
        let file = packs::file(&Engine::place()?, &kind, &folder, &home().join("Downloads"))?;
        show(&["-R".as_ref(), file.as_os_str()])?;
        Ok(file.file_name().unwrap_or_default().to_string_lossy().into_owned())
    })
    .await
}
/// the player picks a file. None: they picked nothing
#[tauri::command]
async fn pack_pick() -> Answer<Option<PathBuf>> {
    off_main(|| Ok(pick("Pick a pack or a world: .mcpack, .mcaddon, .mcworld, or the .zip of a Java texture pack"))).await
}
/// where the installed Minecraft lies
fn java_game() -> Option<PathBuf> {
    let s = Engine::or_say().ok()?.ask(&["status"]).ok()?;
    engine::newest(&s["installed"]).and_then(|b| b["path"].as_str().map(PathBuf::from))
}
/// a texture pack of Minecraft Java. None: the file is something else. The page hears "java" with the percent
#[tauri::command]
async fn java_bring(app: AppHandle, file: PathBuf) -> Answer<Option<Value>> {
    off_main(move || {
        // (a folder may be one too. What is from Java and can't work here says so)
        if !file.is_dir() && !file.extension().is_some_and(|x| ["zip", "jar", "mcpack", "rar", "7z"].iter().any(|e| x.eq_ignore_ascii_case(e))) || !java::is_it(&file)? {
            return Ok(None);
        }
        only_closed()?;
        let _ = app.emit("java", 0);
        let told = std::sync::atomic::AtomicUsize::new(0);
        let game = java_game();
        let (folder, done) = match java::bring(&shader_place()?.0, &file, &kept()?, game.as_deref(), &|n| { if told.fetch_max(n, Ordering::Relaxed) < n { let _ = app.emit("java", n); } }) { Err(e) if e == java::NONE => return Ok(None), x => x? };
        Ok(Some(json!({ "folder": folder, "name": done.name, "taken": done.taken, "all": done.all, "more": done.more })))
    })
    .await
}
/// the HaveN Resource Pack (vanilla.rs). `ask`: our page may be asked whether there is a newer one
#[tauri::command]
async fn vanilla_look(ask: bool) -> Answer<Value> {
    off_main(move || shader_place().map(|(place, list)| vanilla::look(&place, &list, ask))).await
}
#[tauri::command]
async fn vanilla_on(on: bool) -> Answer<()> {
    off_main(move || only_closed().and_then(|_| shader_place()).and_then(|(place, list)| vanilla::turn(&place, &list, on, &menus_folder()))).await
}
/// the player brought a file. True: it was HaveN Resource Pack, and it is in and on now
#[tauri::command]
async fn vanilla_file(file: PathBuf) -> Answer<bool> {
    off_main(move || {
        if !vanilla::is_it(&file) {
            return Ok(false);
        }
        only_closed()?;
        let (place, list) = shader_place()?;
        // (in the makers' folder lies somebody's own work: the usual way goes over it there)
        if shaders::lies(&place, menus::PACK).is_some_and(|(p, _)| p.parent().is_some_and(|f| f.ends_with("development_resource_packs"))) {
            return Ok(false);
        }
        vanilla::put_in(&place, &file, &kept()?)?;
        vanilla::turn(&place, &list, true, &menus_folder()).map(|_| true)
    })
    .await
}
/// the page hears "vanilla" with the percent
#[tauri::command]
async fn vanilla_get(app: AppHandle) -> Answer<String> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    off_main(move || {
        let Ok(_one) = ONE.try_lock() else { return Err("One moment, I'm getting it already.".into()) };
        only_closed()?;
        let (place, list) = shader_place()?;
        vanilla::get(&place, &list, &kept()?, |done| { let _ = app.emit("vanilla", done); })
    })
    .await
}
// ------------------------------------------------------------------ the dressing room
fn room_() -> Answer<wardrobe::Room> {
    let (place, home) = (Engine::place()?, home().join("Library/Application Support/HaveN Launcher/wardrobe"));
    std::fs::create_dir_all(&home).map_err(|_| "I couldn't make a folder.".to_string())?;
    let game = Engine::or_say()?.ask(&["status"]).ok().and_then(|s| engine::newest(&s["installed"]).and_then(|b| b["path"].as_str().map(PathBuf::from)));
    Ok(wardrobe::Room { home, options: inside::file(&place), place, game })
}
#[tauri::command]
async fn wardrobe() -> Answer<Value> {
    off_main(|| Ok(room_()?.look())).await
}
/// none: the player picked nothing
#[tauri::command]
async fn wardrobe_read(file: Option<PathBuf>, cape: bool) -> Answer<Option<Value>> {
    off_main(move || file.or_else(|| pick(if cape { "Pick a picture for your cape: .png or .jpg" } else { "Pick a skin: a .png picture" })).map(|f| wardrobe::read(&f)).transpose()).await
}
#[tauri::command]
async fn wardrobe_skin(wish: wardrobe::Wish) -> Answer<String> {
    off_main(move || room_()?.skin(&wish)).await
}
#[tauri::command]
async fn wardrobe_cape(name: String, png: String) -> Answer<String> {
    off_main(move || room_()?.cape(&name, &png)).await
}
#[tauri::command]
async fn wardrobe_throw(id: String) -> Answer<()> {
    off_main(move || room_()?.throw(&id, wardrobe::trash)).await
}
/// none: what was worn before
#[tauri::command]
async fn wardrobe_wear(key: Option<String>) -> Answer<()> {
    off_main(move || { only_closed()?; let r = room_()?; key.map_or_else(|| r.back(), |k| r.wear(&k)) }).await
}

fn memory() -> u64 {
    sensors::system::<u64>(c"hw.memsize") >> 30
}
/// asks the player for a file. None: they closed the window
fn pick(why: &str) -> Option<PathBuf> {
    let out = Command::new("/usr/bin/osascript").args(["-e", "activate", "-e", &format!("POSIX path of (choose file with prompt \"{why}\")")]).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim()).filter(|p| !p.is_empty()).map(PathBuf::from)
}

/// waits for the game's line, and keeps looking whether a pack changed. The page hears "link" and "changed"
#[tauri::command]
async fn dev_link(app: AppHandle) -> Answer<()> {
    static WATCH: AtomicBool = AtomicBool::new(false);
    let ears = app.clone();
    app.state::<link::Link>().listen(link::PORT, move |v| {
        let _ = ears.emit("link", v);
    })?;
    if !WATCH.swap(true, Ordering::SeqCst) {
        std::thread::spawn(move || {
            let look = || Engine::place().map(|p| dev::changed(&p)).unwrap_or_default();
            // (told once the files are quiet again: a deploy writes many)
            let (mut told, mut last) = (look(), look());
            loop {
                std::thread::sleep(Duration::from_millis(1500));
                if !app.state::<link::Link>().on() {
                    (told, last) = (look(), look());
                    std::thread::sleep(Duration::from_secs(2));
                    continue;
                }
                let now = look();
                if now == last && now != told {
                    let _ = app.emit("changed", json!({ "code": now.0 != told.0, "rest": now.1 != told.1 }));
                    told = now;
                }
                last = now;
            }
        });
    }
    Ok(())
}

#[tauri::command]
fn dev_reload(app: AppHandle, all: bool) -> Answer<()> {
    app.state::<link::Link>().reload(all)
}

/// the realm page: its list, one realm, a code, an invite, a change
#[tauri::command]
async fn realm(what: String, args: Vec<String>) -> Answer<Value> {
    if !["list", "one", "packs", "join", "answer", "change"].contains(&what.as_str()) {
        return Err("There is no such choice.".into());
    }
    off_main(move || {
        let mut told = Engine::or_say()?.realms(&what, &args)?;
        // (the invite a player came in with opens the door again next time. The page does not need it)
        if let (Some(id), Some(code)) = (told["id"].as_str().map(String::from), told.as_object_mut().filter(|_| what == "join").and_then(|t| t.remove("code"))) {
            invites::keep(&invites_file(), &id, code.as_str().unwrap_or(""));
        }
        Ok(told)
    })
    .await
}

/// updates on Discord: whether it is connected, a new link, none any more, and a message
#[tauri::command]
fn news_look() -> Value {
    news::look()
}
#[tauri::command]
async fn news_connect(link: String) -> Answer<Value> {
    off_main(move || news::connect(&link)).await
}
#[tauri::command]
async fn news_forget() -> Answer<()> {
    off_main(news::forget).await
}
#[tauri::command]
async fn news_send(title: String, text: String, channel: bool, dms: bool) -> Answer<String> {
    let turn = Turn::take()?;
    off_main(move || {
        let _turn = turn;
        news::send(&title, &text, channel, dms)
    })
    .await
}

/// the only places the launcher opens; a page can't send a player anywhere else
const LINKS: [(&str, &str); 13] = [
    ("devices", "https://account.microsoft.com/devices/content"),
    ("newest", update::PAGE),
    ("cinnabar", "https://github.com/cinnabar-mc/cinnabar"),
    ("battery", "x-apple.systempreferences:com.apple.Battery-Settings.extension"),
    ("storage", "x-apple.systempreferences:com.apple.settings.Storage"),
    ("realms", "https://www.minecraft.net/en-us/realms"),
    ("realms pro", "https://www.minecraft.net/en-us/store/realms-pro"),
    ("my realms", "https://www.minecraft.net/en-us/msaprofile/mygames"),
    ("discord", "https://discord.gg/b3a3xSM4A9"),
    ("pack", "https://github.com/HaveN-Community/HaveN-Resource-Pack"),
    ("blockintosh", "https://blockintosh.org"),
    ("source", "https://github.com/multision/BedrockOnMacOS"),
    ("minecraft", "https://www.minecraft.net/en-us"),
];

#[tauri::command]
fn open(what: String) -> Answer<()> {
    let link = LINKS.iter().find(|(name, _)| *name == what).ok_or("There is no such link.")?.1;
    if what == "discord" { return talk::go(link); }
    Command::new("/usr/bin/open").arg(link).status().map(|_| ()).map_err(|_| "I couldn't open that.".into())
}

/// for developers of the launcher, in test builds only: HAVEN_HAND=<file>. What is written into that file, the page does, and its answer lies beside it in <file>.said
#[cfg(debug_assertions)]
fn by_hand(app: AppHandle) {
    let Ok(file) = std::env::var("HAVEN_HAND") else { return };
    std::thread::spawn(move || {
        let mut had = None;
        loop {
            std::thread::sleep(Duration::from_millis(300));
            let at = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
            if at.is_none() || at == had {
                continue;
            }
            had = at;
            let (Ok(words), Some(w)) = (std::fs::read_to_string(&file), app.get_webview_window("main")) else { continue };
            let said = format!("{file}.said");
            let _ = w.eval_with_callback(words, move |r| drop(std::fs::write(&said, r)));
        }
    });
}
/// for developers of the launcher: HAVEN_TRY=rest cargo run. Its window goes and comes back, as it does around a game, without being seen
#[cfg(debug_assertions)]
fn try_rest(app: AppHandle) {
    use tauri::Listener;
    app.listen_any("tried", |e| println!("{}", e.payload()));
    std::thread::spawn(move || {
        let pause = |s| std::thread::sleep(Duration::from_secs(s));
        let page = |script: &str| app.get_webview_window("main").unwrap().eval(format!("(async () => {{ {script} }})().then((it) => window.__TAURI__.event.emit('tried', it)).catch((e) => window.__TAURI__.event.emit('tried', 'WRONG ' + e))")).unwrap();
        pause(4);
        page("return 'first page: ' + document.querySelector('nav').innerText.length + ' letters at the side'");
        OPEN.store(true, Ordering::SeqCst);
        println!("rests: {}", rest(&app));
        pause(2);
        println!("window there: {}", app.get_webview_window("main").is_some());
        wake(&app, false);
        pause(4);
        page("return 'second page: ' + state.page + ', ' + document.querySelector('nav').innerText.length + ' letters at the side'");
        page("const told = PARTS.map(([id]) => { state.part = id; show('settings'); return id + ' ' + document.querySelectorAll('#rows > *').length; }); for (const p of ['realm', 'friends', 'story', 'book', 'learn', 'worlds', 'home']) show(p); return 'rows: ' + told.join(', ') + '. own picture: ' + !!state.me?.face + ', discord: ' + state.discord");
        pause(2);
        OPEN.store(false, Ordering::SeqCst);
        app.exit(0);
    });
}

fn main() {
    safe::watch();
    let context = tauri::generate_context!();
    #[cfg(debug_assertions)]
    let quiet = std::env::var("HAVEN_TRY").is_ok();
    #[cfg(not(debug_assertions))]
    let quiet = false;
    // (not in a version that is only being made)
    if !cfg!(debug_assertions) && update::begin() {
        return;
    }
    tauri::Builder::default()
        .activate_ignoring_other_apps(!quiet)
        .manage(link::Link::default())
        .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(|app, key, e| if e.state() == ShortcutState::Pressed { shortcut(app, key) }).build())
        .on_window_event(|w, e| {
            let Some(own) = w.app_handle().get_webview_window(w.label()).filter(|_| w.label() == "main") else { return };
            match e {
                // (its red button only hides the window while the game runs; otherwise the launcher ends, with the display)
                tauri::WindowEvent::CloseRequested { api, .. } => {
                    fit::remember(&own);
                    if OPEN.load(Ordering::SeqCst) || meter::running() {
                        api.prevent_close();
                        let _ = w.hide();
                    } else {
                        w.app_handle().exit(0);
                    }
                }
                tauri::WindowEvent::Resized(_) | tauri::WindowEvent::ScaleFactorChanged { .. } => {
                    fit::grow(&own);
                }
                tauri::WindowEvent::Focused(false) => fit::remember(&own),
                _ => {}
            }
        })
        .setup(|app| {
            menu_bar(app)?;
            // (it ended twice before its page was there: then without the chat, and with its window where a new one goes)
            if safe::opening() {
                fit::anew();
            } else {
                talk::start(app.handle().clone());
            }
            // (another program may have this shortcut: then the menu is still there)
            let _ = app.global_shortcut().register("Ctrl+Alt+D");
            // (its window is made unseen, see tauri.conf.json: first it goes to its place)
            if let Some(w) = app.get_webview_window("main") {
                fit::settle(&w);
                #[cfg(debug_assertions)]
                let seen = std::env::var("HAVEN_TRY").is_err();
                #[cfg(not(debug_assertions))]
                let seen = true;
                if seen {
                    let _ = (w.show(), w.set_focus());
                }
            }
            #[cfg(debug_assertions)]
            by_hand(app.handle().clone());
            #[cfg(debug_assertions)]
            match std::env::var("HAVEN_TRY").as_deref() {
                Ok("display") => display::try_it(app.handle().clone()),
                Ok("cover") => cover::try_it(app.handle().clone()),
                Ok("fit") => fit::try_it(app.handle().clone()),
                Ok(_) => try_rest(app.handle().clone()),
                Err(_) => {}
            }
            READY.store(true, Ordering::SeqCst);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![browse::browse, browse::browse_get, talk::discord_mine, talk::discord_remind, ran_anew, ready::apps, ready::app_close, safe::oops, safe::mine_look, safe::mine_keep, checkup::check, checkup::check_fix, handed, versions::versions, servers::servers, servers::server_look, servers::server_add, servers::server_drop, talk::talk_now, talk::talk_say, talk::talk_touch, talk::discord_look, talk::discord_event, talk::photo_send, dock_face, talk::talk_join, talk::crowd, game_open, whole, wardrobe, wardrobe_read, wardrobe_skin, wardrobe_cape, wardrobe_throw, wardrobe_wear, shaders, packs_look, pack_turn, pack_fit, pack_throw, pack_save, pack_pick, java_bring, pack_off, vanilla_look, vanilla_on, vanilla_get, vanilla_file, shader_add, shader_on, shader_mend, shader_drop, activity::activity, bench::bench, bench::bench_drop, fit::fit, start, my_worlds, copies::world, copies::world_do, copies::keep_worlds, disk::disk, disk::disk_clear, photos::photos, photos::photo, photos::photo_do, update::update_look, update::update_get, update::update_change, cover::cover_now, cover::cover_off, get_cinnabar, play_cinnabar, get_engine, engine_of, ready, net_look, report, realm, news_look, news_connect, news_forget, news_send, room, session, my_face, friends, sign_in, sign_out, get_game, mend, newer, stop_load, play, how_it_ran, stop, save, save_inside, open, display::meter, display::meter_look, dev_look, dev_open, dev_export, dev_raise, bring_in, dev_link, dev_reload])
        .build(context)
        .expect("HaveN Launcher could not open its window")
        .run(|app, event| match event {
            // (its window rests while the game runs: that is no reason to end)
            tauri::RunEvent::ExitRequested { code: None, api, .. } if OPEN.load(Ordering::SeqCst) => api.prevent_exit(),
            tauri::RunEvent::ExitRequested { .. } => {
                if let Some(w) = app.get_webview_window("main") {
                    fit::remember(&w);
                }
                cover::end(app);
            }
            tauri::RunEvent::Exit => {
                safe::opened();
                engine::stop_load();
                display::end();
                cover::end(app);
                calm::stop();
                calm::back();
            }
            tauri::RunEvent::Reopen { .. } => come_back(app),
            // (a world or a pack was double-clicked, or dropped on the launcher in the Dock. The page may not be there yet: it asks when it is)
            tauri::RunEvent::Opened { urls } => {
                #[cfg(debug_assertions)]
                println!("opened with {} files, ready: {}", urls.len(), READY.load(Ordering::SeqCst));
                if hand(urls.iter().filter_map(|u| u.to_file_path().ok()).collect()) && READY.load(Ordering::SeqCst) {
                    come_back(app);
                    let _ = app.emit("handed", ());
                }
            }
            _ => {}
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opened_files_wait_until_they_can_go_in() {
        let p = std::env::temp_dir().join(format!("haven-handed-{}", std::process::id()));
        std::fs::create_dir_all(p.join("folder.mcpack")).unwrap();
        for name in ["a.mcworld", "B.MCPACK", "c.txt", "d"] {
            std::fs::write(p.join(name), "x").unwrap();
        }
        assert!(hand(["a.mcworld", "c.txt", "d", "gone.mcpack", "folder.mcpack"].map(|n| p.join(n)).to_vec()));
        assert!(!hand(vec![p.join("a.mcworld")]), "twice the same is once");
        assert!(hand(vec![p.join("B.MCPACK")]));
        assert_eq!(files(false).len(), 2);
        assert_eq!(files(true), [p.join("a.mcworld"), p.join("B.MCPACK")]);
        assert!(files(true).is_empty());
        std::fs::remove_dir_all(&p).unwrap();
    }
}
