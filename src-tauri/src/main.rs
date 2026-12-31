//! HaveN Launcher: the window (../ui) asks, these functions answer. Everything slow runs off the main thread.

mod calm;
mod cinnabar;
mod cover;
mod curtain;
mod dev;
mod engine;
mod inside;
mod link;
mod mac;
mod menu;
mod meter;
mod news;
mod own;
mod raise;
mod talk;
mod vanilla;
mod ready;
mod report;
mod worlds;

use engine::Engine;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri::{async_runtime::spawn_blocking, AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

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
fn pass_on(app: &AppHandle, event: &Value) {
    if let (Some(done), Some(all)) = (event["completedBytes"].as_u64(), event["totalBytes"].as_u64().filter(|all| *all > 0)) {
        let _ = app.emit("load", json!({ "done": done, "all": all }));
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
        // (its own engine: made once, in about two seconds, and again after an update of Blockintosh. Without it, Blockintosh's)
        let _ = own::renew();
        Ok(json!({ "mac": mac::this_mac(), "plans": mac::plans(), "engine": Engine::told(), "cinnabar": cinnabar::find().is_some() }))
    })
    .await
}

/// the player's own worlds. (Empty when there are none yet)
#[tauri::command]
async fn my_worlds() -> Answer<Vec<worlds::World>> {
    off_main(|| {
        let users = Engine::place()?.ancestors().nth(3).map(Path::to_path_buf).unwrap_or_default();
        Ok(worlds::all(&users))
    })
    .await
}

/// the switch for it, also while the game runs
#[tauri::command]
fn room(on: bool) {
    if on { calm::watch() } else { calm::stop() }
}

/// the program whose window is in front, by its number and its name (on the main thread, as macOS wants it)
fn in_front() -> Option<(i32, String)> {
    use objc2::{class, msg_send, runtime::AnyObject};
    // SAFETY: AppKit is there in every window program; an object that is not there is null and is not asked
    unsafe {
        let space: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        let program: *mut AnyObject = msg_send![space.as_ref()?, frontmostApplication];
        let program = program.as_ref()?;
        let name: *mut AnyObject = msg_send![program, localizedName];
        let text: *const std::ffi::c_char = name.as_ref().map_or(std::ptr::null(), |n| msg_send![n, UTF8String]);
        let name = if text.is_null() { String::new() } else { std::ffi::CStr::from_ptr(text).to_string_lossy().into_owned() };
        Some((msg_send![program, processIdentifier], name))
    }
}

#[tauri::command]
async fn session() -> Answer<Value> {
    off_main(|| Engine::or_say()?.session()).await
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
        let _turn = turn;
        ready::room_for(6)?;
        say(&app, "Getting Minecraft from the Microsoft Store...");
        Engine::or_say()?.get_game(version.as_deref(), |e| pass_on(&app, &e))
    })
    .await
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
        let _turn = turn;
        ready::room_for(6)?;
        say(&app, "Getting the part that runs Minecraft...");
        let r = own::release();
        own::want(true)?;
        own::fetch(&r, &own::place(), |done| {
            let _ = app.emit("load", json!({ "done": done.min(r.size), "all": r.size }));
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
        let _turn = turn;
        say(&app, "Getting Cinnabar...");
        cinnabar::get(|done, all| {
            let _ = app.emit("load", json!({ "done": done.min(all), "all": all }));
        })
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

/// a cleaned file about the last start, in Downloads
#[tauri::command]
async fn report(about: Value, name: Option<String>) -> Answer<String> {
    off_main(move || {
        let me = home().file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let (downloads, told) = (home().join("Downloads"), json!({ "launcher": env!("CARGO_PKG_VERSION"), "mac": mac::this_mac(), "engine": Engine::told(), "now": ready::look(), "page": about }));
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

/// what counts for this start only
#[derive(Deserialize)]
struct Extras {
    /// fewer frames when the Mac is hot (only a newer Blockintosh can)
    cool: bool,
    /// Apple's own display, drawn into the game
    apple: bool,
    /// three frames in line instead of two
    buffer: bool,
    /// slower while another app is in front, so that the Mac has room for it
    room: bool,
    /// Wine's faster way to wait (only the own engine)
    quick: bool,
    /// the number of the realm to start in (only the own engine)
    realm: Option<String>,
    /// the friend's world to start in, by its key (only the own engine)
    world: Option<String>,
    /// the folder of the player's own world to start in (only the own engine)
    load: Option<String>,
    /// HaveN's loading screen over the game, with this name on it
    cover: Option<String>,
    /// HaveN's own menu over the game, from now until the player picks a world, and again when they leave it
    menu: bool,
    /// our own pages instead of Minecraft's, whatever this start opens
    pages: bool,
    /// our own pack for Minecraft's older screens (vanilla.rs): in, or out again
    vanilla: bool,
}

#[tauri::command]
async fn play(app: AppHandle, extras: Extras) -> Answer<()> {
    let turn = Turn::take()?;
    off_main(move || {
        let _turn = turn;
        let engine = Engine::or_say()?;
        say(&app, "Looking for your Minecraft...");
        // (our menu comes up before anything is asked: the game it was made for is the one of the last time, nearly always)
        let (page, short) = (menu::home(), extras.cover.is_none());
        let guess = std::fs::read_to_string(page.with_file_name("menu-game")).map(PathBuf::from).ok().filter(|g| extras.menu && engine.can("menu") && menu::works(g) && menu::speaks(g));
        let mut over = guess.as_ref().filter(|_| !meter::running()).map(|g| cover::Over::ready(&app, &page, g.clone(), short));
        let now = engine.ask(&["status"])?;
        if now["running"].as_bool().unwrap_or(false) {
            return Err("Minecraft is already open.".into());
        }
        let game = engine::newest(&now["installed"]).and_then(|b| b["path"].as_str()).ok_or("Minecraft is not installed yet.")?.to_string();
        let laid = (extras.pages || extras.menu) && engine.can("menu") && menu::works(Path::new(&game)) && menu::ready(Path::new(&game), &page).is_some();
        let stands = laid && extras.menu && menu::speaks(Path::new(&game));
        if laid {
            let _ = std::fs::write(page.with_file_name("menu-game"), &game);
        }
        if !stands {
            over = None;
        } else {
            over.get_or_insert_with(|| cover::Over::ready(&app, &page, PathBuf::from(&game), short));
        }
        let backend = now["graphicsBackend"].as_str().ok_or("Blockintosh gave no graphics choice.")?.to_string();
        let with = ["--game-dir", game.as_str(), "--graphics-backend", backend.as_str()];
        say(&app, "Checking your sign-in...");
        if !engine.ask(&[&["launch-check"], &with[..]].concat()).map_err(explain)?["ready"].as_bool().unwrap_or(false) {
            return Err(explain("Microsoft did not accept the saved sign-in. Sign in once more and Minecraft starts by itself.".into()));
        }
        let _ = engine.ask(&[&["arke-prepare"], &with[..]].concat());
        // (if it cannot be put in, Minecraft starts all the same, with its own look)
        if let Err(e) = Engine::place().and_then(|place| vanilla::put(&place, extras.vanilla)) {
            eprintln!("HaveN Vanilla: {e}");
        }
        say(&app, "Starting Minecraft...");
        // (the same four values Blockintosh's own window sends: fewer frames in the background and when the Mac is hot)
        let mut extra = vec![("BOM_METAL_BACKGROUND_FPS", "30".to_string()), ("BOM_BACKGROUND_FPS", "30".to_string()), ("BOM_METAL_THERMAL_FPS", if extras.cool { "45" } else { "0" }.to_string())];
        // (the game's own icon and name in the Dock: this Wine turns AVX on for Rosetta by starting itself once more, as plain
        // "wine", and so loses Blockintosh's Minecraft program around it. With the same value already set it does not have to.
        // Blockintosh's next version, with Wine 10, starts that program again instead; then this changes nothing)
        if !engine::fex() {
            extra.push(("ROSETTA_ADVERTISE_AVX", "1".to_string()));
        }
        if extras.quick && engine.can("quick") {
            extra.push(("HAVEN_MSYNC", "1".to_string()));
        }
        if let Some(link) = extras.load.as_deref().filter(|_| engine.can("load")).and_then(worlds::link) {
            extra.push(("HAVEN_LOAD", link));
        }
        if let Some(id) = extras.realm.filter(|id| engine.can("realm") && !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())) {
            extra.push(("HAVEN_REALM", id));
        }
        if let Some(link) = extras.world.filter(|_| engine.can("join")).and_then(|key| engine::link_of(&key)) {
            extra.push(("HAVEN_JOIN", link));
        }
        // (the game counts as open when its own process says so; should those words ever change, after 45 seconds of quiet)
        let (mut open, since) = (false, Instant::now());
        if extras.room {
            room(true);
        }
        if laid {
            extra.push(("HAVEN_MENU", page.to_string_lossy().into_owned()));
        }
        let to = |name: &str| extra.iter().any(|(k, _)| *k == name);
        let to = if to("HAVEN_LOAD") { curtain::To::World } else if to("HAVEN_REALM") || to("HAVEN_JOIN") { curtain::To::Far } else { curtain::To::Menu };
        let cover = extras.cover.filter(|_| over.is_none()).map(|name| cover::Cover::ready(&app, to, name));
        // (straight into a world: our menu comes when the player leaves it)
        let over = over.or_else(|| laid.then(|| cover::Over::later(&app, &page, PathBuf::from(&game), short)));
        // (the game always tells its frames, one line a second: so the debug display can come on at any time)
        let more = [(true, "--latency-trace"), (extras.apple, "--metal-hud"), (extras.buffer, "--triple-buffering")];
        let more: Vec<&str> = more.iter().filter(|(on, _)| *on).map(|(_, word)| *word).collect();
        let ended = engine.follow(&[&["play"], &with[..], &more].concat(), &extra, |e| {
            if !open && (e["line"].as_str().is_some_and(|l| l.contains("BOM_GAME_HOST_STARTED")) || e.is_null() && since.elapsed().as_secs() > 45) {
                open = true;
                let _ = app.emit("game", true);
            }
            if let Some(log) = e["line"].as_str().and_then(|l| l.strip_prefix("Persistent launch log: ")).map(PathBuf::from) {
                if let Some(over) = &over {
                    over.follow(log.clone());
                }
                if let Some(cover) = &cover {
                    cover.follow(log);
                }
            }
            pass_on(&app, &e);
        });
        drop(cover);
        drop(over);
        let _ = app.emit("game", false);
        // (should the own engine ever not start the game: the next try is with Blockintosh's, if that is there)
        if ended.as_ref().is_err_and(|e| !open && !["Microsoft", "Blockintosh is busy"].iter().any(|w| e.starts_with(w))) && engine.own && Engine::installed().is_some() {
            let _ = own::want(false);
            return Err("Minecraft did not start. Press Play again: then I try it another way.".into());
        }
        ended
    })
    .await
}

#[tauri::command]
async fn stop() -> Answer<()> {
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
        if let Some(draw) = wish.draw.as_deref().filter(|_| !engine::fex()) {
            let apple = if mac::this_mac().system.split('.').next().and_then(|n| n.parse().ok()).unwrap_or(0) >= 27 { "d3dmetal" } else { "d3dmetal-gptk3" };
            engine.set(&["graphics-backend", "--backend", if draw == "mullion" { "dxmt" } else { apple }])?;
        }
        // (each way to draw keeps its own upscaling)
        let upscaling: &[&str] = if engine::fex() {
            &["fex-metalfx-setting"]
        } else if (wish.scale.is_some() || wish.edge.is_some()) && engine.ask(&["status"])?["graphicsBackend"] == "dxmt" {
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

/// Rosetta or FEX
#[tauri::command]
async fn run_with(fex: bool) -> Answer<()> {
    off_main(move || engine::choose(fex)).await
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

// ------------------------------------------------------------------ the debug display: a small window over the game
static METER: AtomicBool = AtomicBool::new(false);

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

/// where it stands: the corner it was opened for, and the spot it was dragged to since. How it looks: how much it shows, how big it
/// is (percent), how solid (percent), and the rows a player took out. Kept in a file between two starts
#[derive(Clone, PartialEq, Debug)]
struct Place {
    corner: String,
    spot: Option<(f64, f64)>,
    much: String,
    big: u64,
    solid: u64,
    out: Vec<String>,
}
impl Default for Place {
    fn default() -> Place {
        Place { corner: "top right".into(), spot: None, much: MUCH[2].into(), big: 100, solid: 100, out: vec![] }
    }
}
static STANDS: Mutex<Option<Place>> = Mutex::new(None);
const MUCH: [&str; 3] = ["fps", "graph", "all"];
const BIG: [u64; 4] = [75, 100, 125, 150];
const SOLID: [u64; 3] = [100, 80, 55];
/// what its page measured last, before it is made bigger or smaller
static SIZE: Mutex<(f64, f64)> = Mutex::new((336.0, 542.0));
/// where the launcher itself put it last: only from there on a move is a player's
static PUT: Mutex<(f64, f64)> = Mutex::new((0.0, 0.0));
fn sized(p: &Place) -> (f64, f64) {
    let (s, by) = (*SIZE.lock().unwrap(), p.big as f64 / 100.0);
    ((s.0 * by).ceil(), (s.1 * by).ceil())
}
fn shown(p: &Place) -> Value {
    json!({ "much": p.much, "big": p.big, "solid": p.solid, "out": p.out })
}
/// takes over what is a real choice, and leaves the rest as it was
fn choose(p: &mut Place, v: &Value) {
    if let Some(m) = v["much"].as_str().filter(|m| MUCH.contains(m)) {
        p.much = m.into();
    }
    p.big = v["big"].as_u64().filter(|b| BIG.contains(b)).unwrap_or(p.big);
    p.solid = v["solid"].as_u64().filter(|s| SOLID.contains(s)).unwrap_or(p.solid);
    if let Some(out) = v["out"].as_array() {
        p.out = out.iter().filter_map(|x| x.as_str()).filter(|x| x.len() < 20).take(20).map(String::from).collect();
    }
}

fn place_file() -> PathBuf {
    home().join("Library/Application Support/HaveN Launcher/display.json")
}
fn place() -> Place {
    let mut now = STANDS.lock().unwrap();
    now.get_or_insert_with(|| {
        let v: Value = std::fs::read(place_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let mut p = Place { corner: v["corner"].as_str().unwrap_or("top right").into(), spot: v["x"].as_f64().zip(v["y"].as_f64()), ..Place::default() };
        choose(&mut p, &v);
        p
    })
    .clone()
}
fn stand(new: &Place) {
    *STANDS.lock().unwrap() = Some(new.clone());
}
fn keep_place(p: &Place) {
    let file = place_file();
    let _ = file.parent().map(std::fs::create_dir_all);
    let mut all = shown(p);
    (all["corner"], all["x"], all["y"]) = (json!(p.corner), json!(p.spot.map(|s| s.0)), json!(p.spot.map(|s| s.1)));
    let _ = std::fs::write(file, all.to_string());
}
/// the spot it was dragged to, if enough of it is still on one of the screens (x, y, width, height); else its corner of the first
fn spot(p: &Place, screens: &[(f64, f64, f64, f64)]) -> Option<(f64, f64)> {
    let size = sized(p);
    let on = |(x, y): (f64, f64)| screens.iter().any(|s| x + size.0 - 60.0 > s.0 && x + 60.0 < s.0 + s.2 && y >= s.1 && y + 60.0 < s.1 + s.3);
    let first = screens.first()?;
    Some(p.spot.filter(|s| on(*s)).unwrap_or((
        if p.corner.ends_with("left") { first.0 + 14.0 } else { first.0 + first.2 - size.0 - 14.0 },
        if p.corner.starts_with("top") { first.1 + 46.0 } else { first.1 + first.3 - size.1 - 90.0 },
    )))
}

/// the page's switch. Another corner than before also forgets where it was dragged to
#[tauri::command]
async fn meter(app: AppHandle, on: bool, corner: String) -> Answer<()> {
    if place().corner != corner && !corner.is_empty() {
        let new = Place { corner, spot: None, ..place() };
        stand(&new);
        keep_place(&new);
    }
    display(&app, on)
}
/// the display's own x
#[tauri::command]
async fn meter_off(app: AppHandle) {
    switch(&app, false);
}
/// from the menu bar, the shortcut or its x: the page hears about it, so that its switch is right
fn switch(app: &AppHandle, on: bool) {
    let went = display(app, on);
    let _ = app.emit("display", json!({ "on": METER.load(Ordering::SeqCst), "wrong": went.err() }));
}

/// the screens (x, y, width, height), the one the launcher is on first
fn screens(app: &AppHandle) -> Option<Vec<(f64, f64, f64, f64)>> {
    let main = app.get_webview_window("main")?;
    let mut all = main.available_monitors().ok()?;
    let here = main.current_monitor().ok().flatten().map(|m| *m.position());
    all.sort_by_key(|m| Some(*m.position()) != here);
    Some(all.iter().map(|m| { let (p, s) = (m.position().to_logical::<f64>(m.scale_factor()), m.size().to_logical::<f64>(m.scale_factor())); (p.x, p.y, s.width, s.height) }).collect())
}
/// the display as it is chosen now: as big as what it shows, and in its corner, unless somebody dragged it away from there
fn dress(app: &AppHandle) {
    let (Some(w), now) = (app.get_webview_window("meter"), place()) else { return };
    let (wide, high) = sized(&now);
    let _ = (w.set_zoom(now.big as f64 / 100.0), w.set_size(tauri::LogicalSize::new(wide, high)));
    if let Some(at) = screens(app).and_then(|s| spot(&now, &s)) {
        *PUT.lock().unwrap() = at;
        let _ = w.set_position(tauri::LogicalPosition::new(at.0, at.1));
    }
    let raw = w.clone();
    let _ = app.run_on_main_thread(move || {
        use objc2::{msg_send, runtime::AnyObject};
        if let Ok(n) = raw.ns_window() {
            // SAFETY: this window lives, and this runs on the main thread
            let _: () = unsafe { msg_send![&*n.cast::<AnyObject>(), setAlphaValue: now.solid as f64 / 100.0] };
        }
    });
}
/// how the display looks: from the settings, the menu bar or the display itself. All of them hear about it. Nothing given: only tells
fn look_like(app: &AppHandle, change: &Value) -> Value {
    let mut new = place();
    choose(&mut new, change);
    if new != place() {
        stand(&new);
        keep_place(&new);
        dress(app);
        let _ = app.emit("look", shown(&new));
    }
    shown(&new)
}
#[tauri::command]
async fn meter_look(app: AppHandle, change: Value) -> Value {
    look_like(&app, &change)
}
/// the display's page says how much room it needs
#[tauri::command]
async fn meter_fits(app: AppHandle, wide: f64, high: f64) {
    if (60.0..800.0).contains(&wide) && (20.0..1200.0).contains(&high) {
        *SIZE.lock().unwrap() = (wide, high);
        dress(&app);
    }
}

fn display(app: &AppHandle, on: bool) -> Answer<()> {
    let wrong = |_| "I couldn't open the debug display.".to_string();
    let tick = |on| {
        if let Some(c) = app.try_state::<Tick>() {
            let _ = c.0.set_checked(on);
        }
    };
    if !on {
        METER.store(false, Ordering::SeqCst);
        tick(false);
        let Some(w) = app.get_webview_window("meter") else { return Ok(()) };
        return app.run_on_main_thread(move || { plain_again(&w); let _ = w.close(); }).map_err(|_| "I couldn't close the debug display.".into());
    }
    let now = place();
    let (x, y) = spot(&now, &screens(app).ok_or("I can't see your screen.")?).ok_or("I can't see your screen.")?;
    *PUT.lock().unwrap() = (x, y);
    let window = match app.get_webview_window("meter") {
        Some(w) => w,
        None => {
            let (wide, high) = sized(&now);
            let w = WebviewWindowBuilder::new(app, "meter", WebviewUrl::App("meter.html".into())).title("HaveN debug display").inner_size(wide, high).position(x, y).decorations(false).resizable(false).focused(false).accept_first_mouse(true).always_on_top(true).visible_on_all_workspaces(true).shadow(false).build().map_err(wrong)?;
            let raw = w.clone();
            app.run_on_main_thread(move || over_everything(&raw)).map_err(wrong)?;
            w
        }
    };
    window.set_position(tauri::LogicalPosition::new(x, y)).map_err(wrong)?;
    dress(app);
    tick(true);
    if !METER.swap(true, Ordering::SeqCst) {
        let app = app.clone();
        std::thread::spawn(move || {
            let mut meter = meter::Meter::new(home().join("Library/Application Support/BedrockOnMacOS/logs/launches"));
            let mut kept = place();
            while METER.load(Ordering::SeqCst) {
                let _ = app.emit_to("meter", "meter", meter.look());
                std::thread::sleep(Duration::from_secs(1));
                let now = place();
                if now != kept {
                    keep_place(&now);
                    kept = now;
                }
            }
            keep_place(&place());
        });
    }
    Ok(())
}

/// the menu bar's tick beside "debug display"
struct Tick(tauri::menu::CheckMenuItem<tauri::Wry>);
/// the small H at the top of the screen, there while the launcher is open, also over the game
fn menu_bar(app: &tauri::App) -> tauri::Result<()> {
    use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
    let tick = CheckMenuItem::with_id(app, "display", "Debug display", true, false, Some("Ctrl+Alt+D"))?;
    let item = |id: &str, name: &str| MenuItem::with_id(app, id, name, true, None::<&str>);
    let shows = Submenu::with_items(app, "Show", true, &[&item("much fps", "Only FPS")?, &item("much graph", "FPS and graph")?, &item("much all", "Everything I picked")?])?;
    let sizes = Submenu::with_items(app, "Size", true, &[&item("big 75", "Small")?, &item("big 100", "Normal")?, &item("big 125", "Big")?, &item("big 150", "Very big")?])?;
    let menu = Menu::with_items(app, &[
        &tick,
        &shows,
        &sizes,
        &MenuItem::with_id(app, "corner", "Put it back in its corner", true, None::<&str>)?,
        &PredefinedMenuItem::separator(app)?,
        &MenuItem::with_id(app, "launcher", "Open HaveN Launcher", true, None::<&str>)?,
    ])?;
    app.manage(Tick(tick));
    let mut icon = tauri::tray::TrayIconBuilder::with_id("haven").menu(&menu).tooltip("HaveN Launcher").on_menu_event(|app, e| match e.id().as_ref() {
        "display" => flip(app),
        "corner" => {
            let new = Place { spot: None, ..place() };
            stand(&new);
            keep_place(&new);
            let app = app.clone();
            std::thread::spawn(move || switch(&app, true));
        }
        "launcher" => come_back(app),
        id => {
            let change = match id.split_once(' ') {
                Some(("much", much)) => json!({ "much": much }),
                Some(("big", big)) => json!({ "big": big.parse::<u64>().ok() }),
                _ => return,
            };
            let app = app.clone();
            std::thread::spawn(move || look_like(&app, &change));
        }
    });
    if let Some(i) = app.default_window_icon() {
        icon = icon.icon(i.clone());
    }
    icon.build(app)?;
    Ok(())
}
fn come_back(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = (w.unminimize(), w.show(), w.set_focus());
    }
}
/// (never on the main thread itself: a window is made there)
fn flip(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || switch(&app, !METER.load(Ordering::SeqCst)));
}
/// what kind of window it was before it became a panel
static WAS: AtomicPtr<objc2::runtime::AnyClass> = AtomicPtr::new(std::ptr::null_mut());
static COVER_WAS: AtomicPtr<objc2::runtime::AnyClass> = AtomicPtr::new(std::ptr::null_mut());
/// before it closes it has to be what it was made as: others hold on to it as that, and macOS ends the launcher otherwise
fn plain_again(window: &tauri::WebviewWindow) {
    let was = if window.label() == "meter" { &WAS } else { &COVER_WAS }.swap(std::ptr::null_mut(), Ordering::SeqCst);
    if let (false, Ok(w)) = (was.is_null(), window.ns_window()) {
        // SAFETY: this window lives, this runs on the main thread, and the class is the window's own
        unsafe {
            let n = &*w.cast::<objc2::runtime::AnyObject>();
            let _: () = objc2::msg_send![n, orderOut: std::ptr::null::<objc2::runtime::AnyObject>()];
            objc2::ffi::object_setClass(w.cast(), was);
        }
    }
}
/// on every desktop, and over a program in full screen. That is a desktop of its own, and there macOS shows of another program only panels
/// that don't wake it up, no plain windows (seen with both kinds over Minecraft, 30 December 2026). So this window is made one
fn over_everything(window: &tauri::WebviewWindow) {
    use objc2::{class, ffi::object_setClass, msg_send, runtime::{AnyClass, AnyObject}};
    const WAKES_NOBODY: usize = 1 << 7;
    const JOIN_ALL: usize = 1 | 1 << 4 | 1 << 6 | 1 << 8;
    const OVER_GAMES: isize = 1000;
    if let Ok(w) = window.ns_window() {
        // SAFETY: this window lives, and this runs on the main thread
        unsafe {
            let panel: &AnyClass = class!(NSPanel);
            let was = object_setClass(w.cast::<AnyObject>(), panel);
            if window.label() == "meter" { &WAS } else { &COVER_WAS }.store(was.cast_mut(), Ordering::SeqCst);
            let w = &*w.cast::<AnyObject>();
            let style: usize = msg_send![w, styleMask];
            let _: () = msg_send![w, setStyleMask: style | WAKES_NOBODY];
            let _: () = msg_send![w, setHidesOnDeactivate: false];
            let _: () = msg_send![w, setCollectionBehavior: JOIN_ALL];
            let _: () = msg_send![w, setLevel: OVER_GAMES];
        }
    }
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

/// a file dropped on the window, or one the player picks. A world goes the way Blockintosh takes worlds. Empty: nothing picked
#[tauri::command]
async fn dev_import(file: Option<PathBuf>) -> Answer<Vec<String>> {
    off_main(move || {
        let file = match file {
            Some(f) => f,
            None => {
                const ASK: &str = "POSIX path of (choose file with prompt \"Pick a pack: .mcpack, .mcaddon, .zip or .mcworld\")";
                let out = Command::new("/usr/bin/osascript").args(["-e", "activate", "-e", ASK]).output().map_err(|_| "I couldn't ask for a file.".to_string())?;
                match String::from_utf8_lossy(&out.stdout).trim() {
                    "" => return Ok(vec![]),
                    path => PathBuf::from(path),
                }
            }
        };
        match file.extension().map(|e| e.to_string_lossy().to_lowercase()).as_deref() {
            Some("mcpack" | "mcaddon" | "zip") => dev::import(&Engine::place()?, &file, &kept()?),
            Some("mcworld" | "mctemplate") => {
                Engine::or_say()?.set(&["import-content", "--files", &file.to_string_lossy()])?;
                Ok(vec![file.file_stem().unwrap_or_default().to_string_lossy().into_owned()])
            }
            _ => Err("I can take .mcpack, .mcaddon, .zip and .mcworld files.".into()),
        }
    })
    .await
}

/// waits for the game's line, and keeps looking whether a pack changed. The page hears "link" and "changed"
#[tauri::command]
async fn dev_link(app: AppHandle) -> Answer<()> {
    static WATCH: AtomicBool = AtomicBool::new(false);
    let ears = app.clone();
    app.state::<link::Link>().listen(link::PORT, move |v| {
        if !talk::world(&ears, &v) {
            let _ = ears.emit("link", v);
        }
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
    off_main(move || Engine::or_say()?.realms(&what, &args)).await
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
const LINKS: [(&str, &str); 10] = [
    ("cinnabar", "https://github.com/cinnabar-mc/cinnabar"),
    ("battery", "x-apple.systempreferences:com.apple.Battery-Settings.extension"),
    ("storage", "x-apple.systempreferences:com.apple.settings.Storage"),
    ("realms", "https://www.minecraft.net/en-us/realms"),
    ("realms pro", "https://www.minecraft.net/en-us/store/realms-pro"),
    ("my realms", "https://www.minecraft.net/en-us/msaprofile/mygames"),
    ("discord", "https://discord.gg/b3a3xSM4A9"),
    ("blockintosh", "https://blockintosh.org"),
    ("source", "https://github.com/multision/BedrockOnMacOS"),
    ("minecraft", "https://www.minecraft.net/en-us"),
];

#[tauri::command]
fn open(what: String) -> Answer<()> {
    let link = LINKS.iter().find(|(name, _)| *name == what).ok_or("There is no such link.")?.1;
    Command::new("/usr/bin/open").arg(link).status().map(|_| ()).map_err(|_| "I couldn't open that.".into())
}

/// for developers of the launcher: HAVEN_TRY=1 cargo run. Opens the debug display and two pages, says what they show, and ends
#[cfg(debug_assertions)]
fn try_out(app: AppHandle) {
    use tauri::Listener;
    app.listen_any("tried", |e| println!("{}", e.payload()));
    std::thread::spawn(move || {
        let pause = |s| std::thread::sleep(Duration::from_secs(s));
        let page = |label: &str, script: &str| {
            let w = app.get_webview_window(label).unwrap();
            w.eval(format!("(async () => {{ const it = await (async () => {{ {script} }})(); window.__TAURI__.event.emit('tried', it); }})().catch((e) => window.__TAURI__.event.emit('tried', 'WRONG ' + e))")).unwrap();
        };
        pause(4);
        let on = tauri::async_runtime::block_on(meter(app.clone(), true, "top right".into()));
        println!("display {on:?}");
        pause(4);
        page("meter", "return document.body.innerText + ' | window ' + innerWidth + 'x' + innerHeight + ' text ' + document.documentElement.scrollHeight");
        let (tell, told) = std::sync::mpsc::channel();
        let w = app.get_webview_window("meter").unwrap();
        let _ = app.run_on_main_thread(move || {
            use objc2::{msg_send, runtime::AnyObject};
            // SAFETY: as in over_everything
            let seen: (isize, usize, bool, bool) = unsafe {
                let n = &*w.ns_window().unwrap().cast::<AnyObject>();
                (msg_send![n, level], msg_send![n, collectionBehavior], msg_send![n, ignoresMouseEvents], msg_send![n, isVisible])
            };
            let _ = tell.send((seen, in_front()));
        });
        println!("level, spaces, click-through, visible; in front: {:?}", told.recv());
        println!("shortcut ours: {}, menu bar: {}", app.global_shortcut().is_registered("Ctrl+Alt+D"), app.tray_by_id("haven").is_some());
        let (old, at) = (place(), || app.get_webview_window("meter").map(|w| w.outer_position().unwrap().to_logical::<f64>(w.scale_factor().unwrap())));
        println!("stands {:?}", at());
        let _ = app.get_webview_window("meter").unwrap().set_position(tauri::LogicalPosition::new(210.0, 190.0));
        pause(1);
        flip(&app);
        pause(2);
        println!("switched off: {}", at().is_none());
        flip(&app);
        pause(3);
        println!("on again, where it was: {:?}", at());
        page("main", "return 'the page knows: ' + state.mine.meter");
        page("meter", "document.getElementById('off').click(); return 'pressed x'");
        pause(2);
        println!("off by its x: {}", at().is_none());
        page("main", "return 'the page knows: ' + state.mine.meter");
        stand(&old);
        keep_place(&old);
        for which in ["settings", "dev"] {
            page("main", &format!("state.mine.dev = true; show('{which}'); await new Promise((r) => setTimeout(r, 5000)); return document.querySelector('.win').innerText"));
            pause(6);
        }
        let off = tauri::async_runtime::block_on(meter(app.clone(), false, String::new()));
        pause(1);
        println!("display off {off:?}, gone: {}", app.get_webview_window("meter").is_none());
        app.exit(0);
    });
}

/// HAVEN_TRY=display cargo run: only the debug display, in the background, with nothing taken from whoever sits at the Mac
#[cfg(debug_assertions)]
fn try_display(app: AppHandle) {
    std::thread::spawn(move || {
        let pause = |ms| std::thread::sleep(Duration::from_millis(ms));
        let old = place();
        stand(&Place::default());
        println!("on {:?}", display(&app, true));
        let what = |name: &str| {
            let (tell, told) = std::sync::mpsc::channel();
            let Some(w) = app.get_webview_window("meter") else { return println!("{name}: no window") };
            let raw = w.clone();
            let _ = app.run_on_main_thread(move || {
                use objc2::{msg_send, runtime::AnyObject};
                // SAFETY: as in over_everything
                let seen: (usize, bool, bool, f64) = unsafe {
                    let n = &*raw.ns_window().unwrap().cast::<AnyObject>();
                    (msg_send![n, styleMask], msg_send![n, isFloatingPanel], msg_send![n, isVisible], msg_send![n, alphaValue])
                };
                let _ = tell.send(seen);
            });
            let by = w.scale_factor().unwrap();
            println!("{name}: size {:?} at {:?}, style, panel, visible, solid {:?}, in front {:?}, dragged {:?}", w.inner_size().unwrap().to_logical::<f64>(by), w.outer_position().unwrap().to_logical::<f64>(by), told.recv().unwrap(), in_front(), place().spot);
        };
        pause(3500);
        what("all");
        for (name, change) in [("graph", json!({ "much": "graph" })), ("fps", json!({ "much": "fps" })), ("small", json!({ "much": "all", "big": 75, "solid": 80 })), ("less rows", json!({ "big": 125, "solid": 100, "out": ["helper", "disk", "tip"] }))] {
            look_like(&app, &change);
            pause(1800);
            what(name);
        }
        let _ = app.get_webview_window("meter").unwrap().set_position(tauri::LogicalPosition::new(300.0, 200.0));
        pause(500);
        what("dragged");
        look_like(&app, &json!({ "much": "fps", "big": 100 }));
        pause(1500);
        what("dragged, fps");
        println!("off {:?}", display(&app, false));
        pause(800);
        println!("gone {}, on again {:?}", app.get_webview_window("meter").is_none(), display(&app, true));
        pause(1500);
        what("again");
        stand(&old);
        keep_place(&old);
        // (it is still open here: the launcher has to end well with it, too)
        app.exit(0);
    });
}

fn main() {
    #[allow(unused_mut)]
    let mut context = tauri::generate_context!();
    #[cfg(debug_assertions)]
    let quiet = std::env::var("HAVEN_TRY").is_ok_and(|v| v == "display" || v == "cover" || v == "menu");
    #[cfg(not(debug_assertions))]
    let quiet = false;
    if quiet {
        context.config_mut().app.windows[0].visible = false;
    }
    tauri::Builder::default()
        .activate_ignoring_other_apps(!quiet)
        .manage(link::Link::default())
        .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(|app, _, e| if e.state() == ShortcutState::Pressed { flip(app) }).build())
        .on_window_event(|w, e| {
            // (its red button only hides the window while the game runs; otherwise the launcher ends, with the display)
            if let (tauri::WindowEvent::CloseRequested { api, .. }, "main") = (e, w.label()) {
                if meter::running() {
                    api.prevent_close();
                    let _ = w.hide();
                } else {
                    w.app_handle().exit(0);
                }
            }
            if let (tauri::WindowEvent::Moved(at), "meter", true) = (e, w.label(), METER.load(Ordering::SeqCst)) {
                let at = at.to_logical::<f64>(w.scale_factor().unwrap_or(1.0));
                // (standing in its corner it was not dragged)
                let put = *PUT.lock().unwrap();
                if (at.x - put.0).abs() + (at.y - put.1).abs() > 2.0 {
                    stand(&Place { spot: Some((at.x, at.y)), ..place() });
                }
            }
        })
        .setup(|app| {
            talk::start(app.handle().clone());
            menu_bar(app)?;
            // (another program may have this shortcut: then the menu is still there)
            let _ = app.global_shortcut().register("Ctrl+Alt+D");
            #[cfg(debug_assertions)]
            match std::env::var("HAVEN_TRY").as_deref() {
                Ok("display") => try_display(app.handle().clone()),
                Ok("cover") => cover::try_it(app.handle().clone()),
                Ok("menu") => cover::try_menu(app.handle().clone()),
                Ok(_) => try_out(app.handle().clone()),
                Err(_) => {}
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![start, my_worlds, cover::cover_now, cover::cover_off, cover::menu_pick, talk::talk_now, talk::talk_say, talk::talk_join, talk::talk_world, get_cinnabar, play_cinnabar, get_engine, engine_of, ready, report, realm, news_look, news_connect, news_forget, news_send, run_with, room, meter_off, session, friends, sign_in, sign_out, get_game, newer, stop_load, play, stop, save, save_inside, open, meter, meter_look, meter_fits, dev_look, dev_open, dev_export, dev_raise, dev_import, dev_link, dev_reload])
        .build(context)
        .expect("HaveN Launcher could not open its window")
        .run(|app, event| match event {
            tauri::RunEvent::ExitRequested { .. } => {
                for w in ["meter", cover::NAME].iter().filter_map(|n| app.get_webview_window(n)) {
                    plain_again(&w);
                }
            }
            tauri::RunEvent::Exit => {
                engine::stop_load();
                for w in ["meter", cover::NAME].iter().filter_map(|n| app.get_webview_window(n)) {
                    plain_again(&w);
                }
                calm::stop();
                calm::back();
            }
            tauri::RunEvent::Reopen { .. } => come_back(app),
            _ => {}
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_display_stays_where_it_was_dragged() {
        let (one, two) = ((0.0, 0.0, 1600.0, 1000.0), (1600.0, 0.0, 1000.0, 800.0));
        let at = |corner: &str, spot| Place { corner: corner.into(), spot, ..Place::default() };
        assert_eq!(spot(&at("top right", None), &[one]), Some((1250.0, 46.0)));
        assert_eq!(spot(&at("bottom left", None), &[one]), Some((14.0, 368.0)));
        assert_eq!(spot(&at("top right", Some((300.0, 200.0))), &[one]), Some((300.0, 200.0)));
        assert_eq!(spot(&at("top right", Some((1900.0, 200.0))), &[one, two]), Some((1900.0, 200.0)));
        assert_eq!(spot(&at("top right", Some((1900.0, 200.0))), &[one]), Some((1250.0, 46.0)), "that screen is gone");
        assert_eq!(spot(&at("top right", None), &[]), None);
        // (a smaller one stands nearer to its corner)
        assert_eq!(spot(&Place { big: 75, ..at("bottom right", None) }, &[one]), Some((1334.0, 503.0)));
    }

    #[test]
    fn the_display_takes_only_real_choices() {
        let mut p = Place::default();
        choose(&mut p, &json!({ "much": "fps", "big": 75, "solid": 80, "out": ["heat", "tip", 5] }));
        assert_eq!(shown(&p), json!({ "much": "fps", "big": 75, "solid": 80, "out": ["heat", "tip"] }));
        let before = p.clone();
        choose(&mut p, &json!({ "much": "nothing", "big": 9000, "solid": 0, "out": null }));
        choose(&mut p, &Value::Null);
        assert_eq!(p, before);
    }
}
