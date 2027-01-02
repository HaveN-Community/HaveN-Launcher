//! The debug display: a small window over the game. This part knows how the player wants it, where it stands, and turns it on and off;
//! its numbers come from ../meter.rs, its look from face.rs, its window from panel.rs.

mod face;
mod paint;
#[cfg_attr(windows, path = "../../../src-windows/src/panel.rs")]
mod panel;

use crate::{meter, off_main, Answer};
use face::{Key, Told};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::GlobalShortcutExt;
use crate::safe::Held;

static ON: AtomicBool = AtomicBool::new(false);
static APP: OnceLock<AppHandle> = OnceLock::new();
static TOLD: Mutex<Option<Told>> = Mutex::new(None);

/// where it stands: the corner it was opened for, and the spot it was dragged to since. How it looks: how much it shows, how big it
/// is (percent), how solid (percent), its graph, its colour, and the rows a player took out. Kept in a file between two starts
#[derive(Clone, PartialEq, Debug)]
struct Place {
    corner: String,
    spot: Option<(f64, f64)>,
    much: String,
    big: u64,
    solid: u64,
    graph: String,
    hue: String,
    out: Vec<String>,
}
impl Default for Place {
    fn default() -> Place {
        Place { corner: "top right".into(), spot: None, much: "all".into(), big: 100, solid: 100, graph: GRAPHS[0].into(), hue: face::HUES[0].into(), out: face::NEW.map(String::from).to_vec() }
    }
}
static STANDS: Mutex<Option<Place>> = Mutex::new(None);
const BIG: [u64; 4] = [75, 100, 125, 150];
const SOLID: [u64; 3] = [100, 80, 55];
const GRAPHS: [&str; 2] = ["bars", "line"];
/// how big the last picture was at the normal size, in points
static SIZE: Mutex<(f64, f64)> = Mutex::new((336.0, 500.0));
/// where the launcher itself put it last: only from there on a move is a player's
static PUT: Mutex<(f64, f64)> = Mutex::new((0.0, 0.0));

fn sized(p: &Place) -> (f64, f64) {
    let (s, by) = (*SIZE.held(), panel::by(p.big));
    (s.0 * by, s.1 * by)
}
fn shown(p: &Place) -> Value {
    json!({ "much": p.much, "big": p.big, "solid": p.solid, "graph": p.graph, "hue": p.hue, "out": p.out })
}
/// takes over what is a real choice, and leaves the rest as it was
fn choose(p: &mut Place, v: &Value) {
    let one = |name: &str, list: &[&str], now: &str| v[name].as_str().filter(|m| list.contains(m)).unwrap_or(now).to_string();
    (p.much, p.graph, p.hue) = (one("much", &face::MUCH, &p.much), one("graph", &GRAPHS, &p.graph), one("hue", &face::HUES, &p.hue));
    p.big = v["big"].as_u64().filter(|b| BIG.contains(b)).unwrap_or(p.big);
    p.solid = v["solid"].as_u64().filter(|s| SOLID.contains(s)).unwrap_or(p.solid);
    if let Some(out) = v["out"].as_array() {
        p.out = out.iter().filter_map(|x| x.as_str()).filter(|x| face::PARTS.contains(x)).map(String::from).collect();
    }
}

fn place_file() -> PathBuf {
    crate::safe::folder().join("display.json")
}
/// a file from before 0.7.0 knows nothing of the rows that came with it: they start taken out
fn read(v: &Value) -> Place {
    let mut p = Place { corner: v["corner"].as_str().unwrap_or("top right").into(), spot: v["x"].as_f64().zip(v["y"].as_f64()), ..Place::default() };
    choose(&mut p, v);
    if v["graph"].is_null() {
        p.out.extend(face::NEW.iter().filter(|n| !p.out.iter().any(|o| o == *n)).map(|n| n.to_string()).collect::<Vec<_>>());
    }
    p
}
fn place() -> Place {
    let mut now = STANDS.held();
    now.get_or_insert_with(|| read(&crate::safe::read(&place_file()).unwrap_or_default())).clone()
}
fn stand(new: &Place) {
    *STANDS.held() = Some(new.clone());
}
fn keep(p: &Place) {
    let file = place_file();
    let mut all = shown(p);
    (all["corner"], all["x"], all["y"]) = (json!(p.corner), json!(p.spot.map(|s| s.0)), json!(p.spot.map(|s| s.1)));
    let _ = crate::safe::keep(&file, &all);
}
/// the spot it was dragged to, if enough of it is still on one of the screens (x, y, width, height); else its corner of the first
fn spot(p: &Place, screens: &[(f64, f64, f64, f64)]) -> Option<(f64, f64)> {
    let size = sized(p);
    let on = |(x, y): (f64, f64)| screens.iter().any(|s| x + size.0 - 60.0 > s.0 && x + 60.0 < s.0 + s.2 && y >= s.1 && y + 30.0 < s.1 + s.3);
    let first = screens.first()?;
    Some(p.spot.filter(|s| on(*s)).unwrap_or((
        if p.corner.ends_with("left") { first.0 + 14.0 } else { first.0 + first.2 - size.0 - 14.0 },
        if p.corner.starts_with("top") { first.1 + 46.0 } else { (first.1 + first.3 - size.1 - 90.0).max(first.1 + 46.0) },
    )))
}
/// for try_it: as if the only screen stood far away
#[cfg(all(debug_assertions, not(windows)))]
static FAR: AtomicBool = AtomicBool::new(false);
/// the screens (x, y, width, height), the one the launcher is on first
fn screens(app: &AppHandle) -> Vec<(f64, f64, f64, f64)> {
    #[cfg(all(debug_assertions, not(windows)))]
    if FAR.load(Ordering::SeqCst) {
        return vec![(-9000.0, -9000.0, 1600.0, 1000.0)];
    }
    let mut all = app.available_monitors().unwrap_or_default();
    let here = app.get_webview_window("main").and_then(|w| w.current_monitor().ok().flatten()).or_else(|| app.primary_monitor().ok().flatten()).map(|m| *m.position());
    all.sort_by_key(|m| Some(*m.position()) != here);
    // (Windows counts in real dots, and each screen has its own size for things)
    #[cfg(windows)]
    {
        panel::scale(all.first().map_or(1.0, |m| m.scale_factor()));
        all.iter().map(|m| (m.position().x.into(), m.position().y.into(), m.size().width.into(), m.size().height.into())).collect()
    }
    #[cfg(not(windows))]
    all.iter().map(|m| { let (p, s) = (m.position().to_logical::<f64>(m.scale_factor()), m.size().to_logical::<f64>(m.scale_factor())); (p.x, p.y, s.width, s.height) }).collect()
}

/// draws it anew. It moves only when it got another size or another corner: while a player drags it, nothing pulls on it
fn refresh(app: &AppHandle, anew: bool) {
    if !ON.load(Ordering::SeqCst) || NOTE.load(Ordering::SeqCst) {
        return;
    }
    let mut now = place();
    let face = face::draw(&now, TOLD.held().get_or_insert_with(Told::default));
    let size = (face.canvas.wide as f64 * 2.0, face.canvas.high as f64 * 2.0);
    let same = std::mem::replace(&mut *SIZE.held(), size) == size && !anew;
    let screens = if same { vec![] } else { screens(app) };
    let _ = app.run_on_main_thread(move || {
        if !ON.load(Ordering::SeqCst) || NOTE.load(Ordering::SeqCst) {
            return;
        }
        if let Some((at, _)) = panel::stands() {
            let put = *PUT.held();
            if !anew && (at.0 - put.0).abs() + (at.1 - put.1).abs() > 2.0 {
                now = Place { spot: Some(at), ..place() };
                stand(&now);
                *PUT.held() = at;
            }
        }
        let to = spot(&now, &screens);
        if let Some(to) = to {
            *PUT.held() = to;
        }
        panel::show(face, to, sized(&now), now.solid as f64 / 100.0);
    });
}

/// a few words over the game, where the display stands (or would stand). None: they go away, and the display is as before
static NOTE: AtomicBool = AtomicBool::new(false);
pub fn note(app: &AppHandle, what: Option<(&str, Option<&str>, &str)>) {
    let Some((name, big, small)) = what else {
        if NOTE.swap(false, Ordering::SeqCst) {
            if ON.load(Ordering::SeqCst) {
                return refresh(app, true);
            }
            let _ = app.run_on_main_thread(|| if !ON.load(Ordering::SeqCst) { panel::close() });
        }
        return;
    };
    let now = place();
    let face = face::note(&now, name, big, small);
    let size = (face.canvas.wide as f64 * 2.0, face.canvas.high as f64 * 2.0);
    let same = std::mem::replace(&mut *SIZE.held(), size) == size && NOTE.load(Ordering::SeqCst);
    let to = if same { None } else { spot(&now, &screens(app)) };
    NOTE.store(true, Ordering::SeqCst);
    let _ = app.run_on_main_thread(move || {
        if let Some(to) = to {
            *PUT.held() = to;
        }
        panel::show(face, to, sized(&now), 1.0);
    });
}

/// from the settings, the menu bar, a shortcut or the display itself. All of them hear about it. Nothing given: only tells
pub fn look_like(app: &AppHandle, change: &Value) -> Value {
    let mut new = place();
    choose(&mut new, change);
    if new != place() {
        stand(&new);
        keep(&new);
        refresh(app, true);
        let _ = app.emit("look", shown(&new));
    }
    shown(&new)
}
/// one step more or less of it
pub fn step(app: &AppHandle, by: i32) {
    let at = face::MUCH.iter().position(|m| *m == place().much).unwrap_or(2) as i32 + by;
    if let Some(much) = usize::try_from(at).ok().and_then(|at| face::MUCH.get(at)) {
        look_like(app, &json!({ "much": much }));
    }
}
/// a button on the display (never on the main thread itself: it has to go on)
fn pressed(key: Key) {
    let Some(app) = APP.get().cloned() else { return };
    std::thread::spawn(move || match key {
        Key::Less => step(&app, -1),
        Key::More => step(&app, 1),
        Key::Off => switch(&app, false),
    });
}

/// the page's switch. Another corner than before also forgets where it was dragged to
#[tauri::command]
pub async fn meter(app: AppHandle, on: bool, corner: String) -> Answer<()> {
    if place().corner != corner && !corner.is_empty() {
        let new = Place { corner, spot: None, ..place() };
        stand(&new);
        keep(&new);
        refresh(&app, true);
    }
    off_main(move || {
        turn(&app, on);
        Ok(())
    })
    .await
}
#[tauri::command]
pub async fn meter_look(app: AppHandle, change: Value) -> Value {
    let mut told = look_like(&app, &change);
    // (a page that opens anew while the game runs has to know whether it is there: it may have been turned off meanwhile)
    told["frames"] = json!(meter::may());
    told["on"] = json!(APP.get().map(|_| ON.load(Ordering::SeqCst)));
    told
}
/// from the menu bar, the shortcut or its x: the page hears about it, so that its switch is right
pub fn switch(app: &AppHandle, on: bool) {
    turn(app, on);
    let _ = app.emit("display", json!({ "on": on }));
}
/// (never on the main thread itself: its window is made there)
pub fn flip(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || switch(&app, !ON.load(Ordering::SeqCst)));
}
/// back into its corner, from wherever it was dragged to
pub fn home_again(app: &AppHandle) {
    let new = Place { spot: None, ..place() };
    stand(&new);
    keep(&new);
    switch(app, true);
    refresh(app, true);
}
/// the menu bar's tick beside "debug display"
pub struct Tick(pub tauri::menu::CheckMenuItem<tauri::Wry>);
/// with the display on: more and less of it without the mouse, which the game holds
pub const KEYS: [&str; 2] = ["Ctrl+Alt+Up", "Ctrl+Alt+Down"];

fn turn(app: &AppHandle, on: bool) {
    let _ = APP.set(app.clone());
    if let Some(c) = app.try_state::<Tick>() {
        let _ = c.0.set_checked(on);
    }
    if ON.swap(on, Ordering::SeqCst) == on {
        return;
    }
    for key in KEYS {
        // (another program may have it: then there are still the arrows on the display)
        let _ = if on { app.global_shortcut().register(key) } else { app.global_shortcut().unregister(key) };
    }
    if !on {
        let _ = app.run_on_main_thread(panel::close);
        return;
    }
    refresh(app, true);
    let app = app.clone();
    std::thread::spawn(move || {
        crate::calm::aside();
        *TOLD.held() = Some(Told::new(meter::machine()));
        let mut meter = meter::Meter::here();
        let mut kept = place();
        meter.look();
        while ON.load(Ordering::SeqCst) {
            // (in short pieces: turned off and on again at once, there are never two of these)
            for _ in 0..4 {
                std::thread::sleep(Duration::from_millis(250));
            }
            let seen = meter.look();
            // (for the tests on GitHub's PC: what it counted)
            #[cfg(all(debug_assertions, windows))]
            if std::env::var("HAVEN_TRY").is_ok() {
                let _ = std::fs::write(crate::safe::folder().join("seen.txt"), format!("{seen:?}"));
            }
            if let Some(t) = TOLD.held().as_mut() {
                t.push(seen);
            }
            refresh(&app, false);
            let now = place();
            if now != kept {
                keep(&now);
                kept = now;
            }
        }
    });
}
/// the launcher ends
pub fn end() {
    ON.store(false, Ordering::SeqCst);
    panel::close();
}

/// for developers of the launcher: HAVEN_TRY=display cargo run. Only the debug display, far outside the screen, with nothing taken from
/// whoever sits at the Mac. HAVEN_FACES=folder: a picture of each kind there, as macOS draws it
#[cfg(all(debug_assertions, not(windows)))]
pub fn try_it(app: AppHandle) {
    std::thread::spawn(move || {
        let pause = |ms| std::thread::sleep(Duration::from_millis(ms));
        let old = place();
        stand(&Place::default());
        FAR.store(true, Ordering::SeqCst);
        let what = |name: &str| {
            let (tell, told) = std::sync::mpsc::channel();
            let file = std::env::var("HAVEN_FACES").ok().map(|f| PathBuf::from(f).join(format!("panel-{name}.png")));
            let _ = app.run_on_main_thread(move || { let _ = tell.send((panel::tell(file.as_deref()), crate::in_front())); });
            println!("{name}: {:?}, dragged {:?}", told.recv().unwrap(), place().spot);
        };
        turn(&app, true);
        for much in face::MUCH {
            look_like(&app, &json!({ "much": much }));
                pause(2200);
            what(much);
        }
        let keys = KEYS.map(|k| app.global_shortcut().is_registered(k));
        note(&app, Some(("benchmark", Some("3"), "walk the same way each time. then two runs can be compared.")));
        pause(1500);
        what("note");
        note(&app, None);
        pause(500);
        what("after the note");
        turn(&app, false);
        pause(300);
        what("off");
        note(&app, Some(("benchmark", Some("118 fps"), "96 fps in its slowest seconds. the longest stop took 0.2 seconds. see it all in the launcher: settings, benchmark.")));
        pause(500);
        what("note alone");
        note(&app, None);
        pause(300);
        what("off again");
        turn(&app, true);
        pause(1500);
        what("again");
        println!("shortcuts {keys:?}");
        stand(&old);
        keep(&old);
        // (it is still open here: the launcher has to end well with it, too)
        app.exit(0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_where_it_was_dragged() {
        *SIZE.lock().unwrap() = (336.0, 542.0);
        let (one, two) = ((0.0, 0.0, 1600.0, 1000.0), (1600.0, 0.0, 1000.0, 800.0));
        let at = |corner: &str, spot| Place { corner: corner.into(), spot, ..Place::default() };
        assert_eq!(spot(&at("top right", None), &[one]), Some((1250.0, 46.0)));
        assert_eq!(spot(&at("bottom left", None), &[one]), Some((14.0, 368.0)));
        assert_eq!(spot(&at("top right", Some((300.0, 200.0))), &[one]), Some((300.0, 200.0)));
        assert_eq!(spot(&at("top right", Some((1900.0, 200.0))), &[one, two]), Some((1900.0, 200.0)));
        assert_eq!(spot(&at("top right", Some((1900.0, 200.0))), &[one]), Some((1250.0, 46.0)), "that screen is gone");
        assert_eq!(spot(&at("top right", None), &[]), None);
        // (a smaller one stands nearer to its corner, and one that is too high begins at the top)
        assert_eq!(spot(&Place { big: 75, ..at("bottom right", None) }, &[one]), Some((1334.0, 503.5)));
        assert_eq!(spot(&Place { big: 150, ..at("bottom right", None) }, &[(0.0, 0.0, 1200.0, 700.0)]), Some((682.0, 46.0)));
    }

    #[test]
    fn it_takes_only_real_choices() {
        let mut p = Place::default();
        choose(&mut p, &json!({ "much": "fps", "big": 75, "solid": 80, "graph": "line", "hue": "gold", "out": ["heat", "tip", 5, "nonsense"] }));
        assert_eq!(shown(&p), json!({ "much": "fps", "big": 75, "solid": 80, "graph": "line", "hue": "gold", "out": ["heat", "tip"] }));
        let before = p.clone();
        choose(&mut p, &json!({ "much": "nothing", "big": 9000, "solid": 0, "hue": "pink", "out": null }));
        choose(&mut p, &Value::Null);
        assert_eq!(p, before);
    }

    #[test]
    fn an_old_file_keeps_its_rows() {
        let p = read(&json!({ "big": 75, "corner": "top left", "much": "all", "out": ["heat"], "solid": 100, "x": 1453.0, "y": 118.0 }));
        assert_eq!((p.big, p.spot, p.corner.as_str()), (75, Some((1453.0, 118.0)), "top left"));
        assert!(p.out.contains(&"heat".to_string()) && face::NEW.iter().all(|n| p.out.iter().any(|o| o == n)));
        let new = read(&json!({ "graph": "bars", "out": [] }));
        assert!(new.out.is_empty(), "a player who picked every row keeps them");
    }
}
