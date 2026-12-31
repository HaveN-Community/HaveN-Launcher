//! How big the launcher is drawn, and where its window stands. The same pages have to be right on a small MacBook and on a big
//! screen beside a Mac mini: so the window opens as big as the screen has room for, everything in it grows with it, and it opens
//! again where it was. (Without this the letters were 16 points high everywhere: tiny on a screen of 2560 points)

use crate::points::{Point, Rect};
use objc2::{class, msg_send, runtime::AnyObject};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, WebviewWindow};

/// the size the pages are made for
const PAGE: Point = Point(1180.0, 740.0);
/// what a page needs to look as it should, and what it can still do with
const GOOD: Point = Point(1080.0, 640.0);
const LEAST: Point = Point(880.0, 540.0);

/// as the player wants it: by itself, a step smaller or a step bigger
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Wish {
    #[default]
    Auto,
    Smaller,
    Bigger,
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(default)]
struct Kept {
    /// its place on the screens, as macOS counts it: from the bottom left of the first one
    at: Option<[f64; 4]>,
    size: Wish,
}

/// sizes at which the art's little squares still end on whole dots of the screen
fn steps(dots: f64) -> &'static [f64] {
    if dots < 2.0 { &[1.0, 1.5, 2.0, 3.0] } else { &[1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] }
}
/// how big the pages are drawn in a window of this size
fn zoom(window: Point, dots: f64, wish: Wish) -> f64 {
    let (all, fits) = (steps(dots), |z: f64, need: Point| window.0 / z >= need.0 && window.1 / z >= need.1);
    let own = all.iter().rposition(|z| fits(*z, GOOD)).unwrap_or(0);
    all[match wish {
        Wish::Auto => own,
        Wish::Smaller => own.saturating_sub(1),
        Wish::Bigger => own + usize::from(all.get(own + 1).is_some_and(|z| fits(*z, LEAST))),
    }]
}
/// the very first time: in the middle, as big as the screen has room for, with something of the desktop around it
fn first(room: Rect, dots: f64) -> Rect {
    let z = steps(dots).iter().rfind(|z| PAGE.0 * **z <= room.size.0 * 0.8 && PAGE.1 * **z <= room.size.1 * 0.88).copied().unwrap_or(1.0);
    let size = Point((PAGE.0 * z).min(room.size.0 * 0.96).round(), (PAGE.1 * z).min(room.size.1 * 0.96).round());
    Rect { at: Point((room.at.0 + (room.size.0 - size.0) / 2.0).round(), (room.at.1 + (room.size.1 - size.1) / 2.0).round()), size }
}
/// where it stood the last time, if one can still take hold of it there: a screen may be gone, or another one now
fn again(at: Rect, rooms: &[Rect]) -> Option<Rect> {
    const TOP: f64 = 30.0;
    let top = at.at.1 + at.size.1;
    let held = |r: &Rect| {
        let wide = (at.at.0 + at.size.0).min(r.at.0 + r.size.0) - at.at.0.max(r.at.0);
        (wide >= 160.0 && top <= r.at.1 + r.size.1 + 1.0 && top - TOP >= r.at.1).then_some(wide)
    };
    let (room, _) = rooms.iter().filter_map(|r| held(r).map(|w| (r, w))).max_by(|a, b| a.1.total_cmp(&b.1))?;
    let size = Point(at.size.0.clamp(LEAST.0.min(room.size.0), room.size.0), at.size.1.clamp(LEAST.1.min(room.size.1), room.size.1));
    if size == at.size {
        return Some(at);
    }
    // (made smaller for this screen: all of it is on it)
    Some(Rect { at: Point(at.at.0.clamp(room.at.0, room.at.0 + room.size.0 - size.0), (top - size.1).max(room.at.1)), size })
}

fn file() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Library/Application Support/HaveN Launcher/window.json")
}
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);
fn kept() -> Kept {
    *KEPT.lock().unwrap().get_or_insert_with(|| std::fs::read(file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default())
}
fn keep(new: Kept) {
    if kept() != new {
        *KEPT.lock().unwrap() = Some(new);
        let _ = file().parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(file(), json!(new).to_string());
    }
}

/// every screen's free room (without the menu bar and the Dock), the one with the menu bar first
fn rooms() -> Vec<(Rect, f64)> {
    // SAFETY: on the main thread, as AppKit wants it; what is not there is null and is not asked
    unsafe {
        let all: *mut AnyObject = msg_send![class!(NSScreen), screens];
        let Some(all) = all.as_ref() else { return vec![] };
        let many: usize = msg_send![all, count];
        (0..many).filter_map(|n| {
            let one: *mut AnyObject = msg_send![all, objectAtIndex: n];
            one.as_ref().map(|s| (msg_send![s, visibleFrame], msg_send![s, backingScaleFactor]))
        }).collect()
    }
}
fn with<T>(w: &WebviewWindow, work: impl FnOnce(&AnyObject) -> T) -> Option<T> {
    let n = w.ns_window().ok()?.cast::<AnyObject>();
    // SAFETY: the window lives as long as `w` does
    unsafe { n.as_ref() }.map(work)
}

/// before it is seen: to its place, and drawn as big as it has to be. (On the main thread, as all that follows)
pub fn settle(w: &WebviewWindow) {
    let rooms = rooms();
    if let Some((room, dots)) = rooms.first() {
        let all: Vec<Rect> = rooms.iter().map(|r| r.0).collect();
        let to = kept().at.and_then(|at| again(at.into(), &all)).unwrap_or_else(|| first(*room, *dots));
        // SAFETY: AppKit on the main thread
        with::<()>(w, |n| unsafe { msg_send![n, setFrame: to, display: false] });
    }
    grow(w);
}
/// after its size changed, or its screen: what is in it is drawn as big as it fits now. Gives back how big that is
pub fn grow(w: &WebviewWindow) -> f64 {
    static NOW: Mutex<Option<(String, f64)>> = Mutex::new(None);
    // SAFETY: AppKit on the main thread
    let z = with(w, |n| unsafe {
        let (frame, dots): (Rect, f64) = (msg_send![n, frame], msg_send![n, backingScaleFactor]);
        zoom(frame.size, dots, kept().size)
    }).unwrap_or(1.0);
    // (a new window has the size 1 again: it is another one each time)
    let this = with(w, |n| format!("{n:p}")).unwrap_or_default();
    let mut now = NOW.lock().unwrap();
    if now.as_ref().is_none_or(|(of, at)| *of != this || *at != z) && w.set_zoom(z).is_ok() {
        *now = Some((this, z));
    }
    z
}
/// remembers where it stands. Not while it fills a whole screen: that is no place
pub fn remember(w: &WebviewWindow) {
    const WHOLE: usize = 1 << 14;
    // SAFETY: AppKit on the main thread
    let at = with(w, |n| unsafe {
        let (style, seen): (usize, bool) = (msg_send![n, styleMask], msg_send![n, isVisible]);
        let frame: Rect = msg_send![n, frame];
        (style & WHOLE == 0 && seen).then_some(frame)
    }).flatten();
    if let Some(at) = at {
        keep(Kept { at: Some(at.into()), ..kept() });
    }
}

/// the setting for it. Without a wish it only tells how it is
#[tauri::command]
pub fn fit(app: AppHandle, wish: Option<Wish>) -> Value {
    if let Some(size) = wish {
        keep(Kept { size, ..kept() });
    }
    let z = app.get_webview_window("main").map_or(1.0, |w| grow(&w));
    json!({ "size": kept().size, "zoom": z })
}

/// for developers of the launcher: HAVEN_TRY=fit cargo run. The window takes several sizes without being seen, and its page tells what it got
#[cfg(debug_assertions)]
pub fn try_it(app: AppHandle) {
    use tauri::Listener;
    app.listen_any("tried", |e| println!("   page: {}", e.payload()));
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        for (w, h) in [(0.0, 0.0), (900.0, 560.0), (1180.0, 740.0), (1637.0, 906.0), (1728.0, 1050.0), (2560.0, 1400.0)] {
            let a = app.clone();
            let _ = app.run_on_main_thread(move || {
                let Some(win) = a.get_webview_window("main") else { return };
                if w > 0.0 {
                    let to = Rect::from([100.0, 100.0, w, h]);
                    // SAFETY: AppKit on the main thread
                    with::<()>(&win, |n| unsafe { msg_send![n, setFrame: to, display: false] });
                }
                // SAFETY: as above
                let at: Option<Rect> = with(&win, |n| unsafe { msg_send![n, frame] });
                println!("{at:?} drawn at {}", grow(&win));
            });
            std::thread::sleep(std::time::Duration::from_millis(700));
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.eval("window.__TAURI__.event.emit('tried', [innerWidth, innerHeight, outerWidth, devicePixelRatio, getComputedStyle(document.documentElement).getPropertyValue('--p'), document.body.className].join(' | '))");
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        app.exit(0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_with_the_window() {
        let z = |w, h, dots| zoom(Point(w, h), dots, Wish::Auto);
        assert_eq!(z(960.0, 620.0, 2.0), 1.0);
        assert_eq!(z(1180.0, 740.0, 2.0), 1.0);
        assert_eq!(z(1637.0, 906.0, 2.0), 1.25); // (the whole room of a MacBook Neo with "more space")
        assert_eq!(z(1637.0, 1024.0, 2.0), 1.5);
        assert_eq!(z(2560.0, 1400.0, 2.0), 2.0);
        assert_eq!(z(1470.0, 860.0, 1.0), 1.0); // (no quarter steps where a point is one dot)
        assert_eq!(z(1920.0, 1050.0, 1.0), 1.5);
        assert_eq!(z(3440.0, 1400.0, 1.0), 2.0);
    }
    #[test]
    fn a_step_smaller_or_bigger_and_never_too_small_to_use() {
        let of = |w, h, wish| zoom(Point(w, h), 2.0, wish);
        assert_eq!((of(1180.0, 740.0, Wish::Smaller), of(1180.0, 740.0, Wish::Bigger)), (1.0, 1.25));
        assert_eq!((of(1637.0, 906.0, Wish::Smaller), of(1637.0, 906.0, Wish::Bigger)), (1.0, 1.5));
        assert_eq!(of(960.0, 620.0, Wish::Bigger), 1.0);
    }
    #[test]
    fn opens_as_big_as_the_screen_has_room_for() {
        let size = |w, h, dots| { let r = first([0.0, 88.0, w, h].into(), dots); (r.size.0, r.size.1) };
        assert_eq!(size(1637.0, 906.0, 2.0), (1180.0, 740.0));
        assert_eq!(size(2240.0, 1150.0, 2.0), (1475.0, 925.0)); // (an iMac)
        assert_eq!(size(2560.0, 1340.0, 2.0), (1770.0, 1110.0)); // (a Studio Display)
        assert_eq!(size(1920.0, 990.0, 1.0), (1180.0, 740.0));
        // (a small MacBook with big letters: all of it is on the screen)
        let (wide, high) = size(1204.0, 640.0, 2.0);
        assert!(wide <= 1204.0 && high <= 640.0 && wide >= LEAST.0 && high >= LEAST.1);
        // (every Mac's first window is one the pages look good in)
        for (w, h) in [(1408.0, 770.0), (1440.0, 795.0), (1470.0, 840.0), (1512.0, 870.0), (1710.0, 995.0), (1728.0, 1005.0), (3008.0, 1580.0)] {
            let r = first([0.0, 0.0, w, h].into(), 2.0);
            assert!(r.size.0 <= w && r.size.1 <= h && r.at.0 >= 0.0 && r.at.1 >= 0.0, "{w}x{h}: {r:?}");
        }
    }
    #[test]
    fn comes_back_where_it_was_but_never_out_of_reach() {
        let one = [Rect::from([0.0, 88.0, 1637.0, 906.0])];
        let was = Rect::from([200.0, 120.0, 1180.0, 740.0]);
        assert_eq!(again(was, &one), Some(was));
        // (it stood on a second screen that is not there any more)
        assert_eq!(again([-1800.0, 120.0, 1180.0, 740.0].into(), &one), None);
        assert_eq!(again([1600.0, 120.0, 1180.0, 740.0].into(), &one), None);
        // (partly outside is as the player left it)
        assert!(again([900.0, 120.0, 1180.0, 740.0].into(), &one).is_some());
        // (from a big screen to a small one: it is made smaller, and all of it is there)
        assert_eq!(again([0.0, 0.0, 2000.0, 900.0].into(), &[Rect::from([0.0, 60.0, 1400.0, 860.0])]), Some([0.0, 60.0, 1400.0, 860.0].into()));
        let two = [one[0], Rect::from([1637.0, 0.0, 2560.0, 1400.0])];
        assert_eq!(again([2000.0, 100.0, 1770.0, 1110.0].into(), &two), Some([2000.0, 100.0, 1770.0, 1110.0].into()));
    }
}
