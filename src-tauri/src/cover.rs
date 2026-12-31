//! HaveN's own loading screen: a window that lies over Minecraft from the moment the game opens until the world is there. What it shows
//! is ui/cover.html; when it comes and goes is curtain.rs.
use crate::curtain::{Curtain, Step, To};
use serde_json::{json, Value};
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::atomic::{AtomicPtr, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

pub const NAME: &str = "cover";
/// what it says now: the page asks for it when it opens
static NOW: Mutex<Value> = Mutex::new(Value::Null);
/// which start of the game it belongs to; another number: that one is over
static TURN: AtomicU64 = AtomicU64::new(0);
/// where the game was drawn the last time: there it opens again
static LAST: Mutex<Option<[f64; 4]>> = Mutex::new(None);
/// how long the page takes to fade (cover.html)
const FADE: Duration = Duration::from_millis(450);

/// lives as long as the game does
pub struct Cover {
    app: AppHandle,
    to: To,
    turn: u64,
}
impl Cover {
    /// the window is made while the sign-in is still checked, and waits unseen: later there is no time for it
    pub fn ready(app: &AppHandle, to: To, name: String) -> Cover {
        let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
        close(app);
        *NOW.lock().unwrap() = json!({ "name": name.chars().take(60).collect::<String>(), "far": 20, "says": "Opening Minecraft...", "menu": to == To::Menu });
        let made = WebviewWindowBuilder::new(app, NAME, WebviewUrl::App("cover.html".into())).title("HaveN is loading").inner_size(960.0, 600.0).decorations(false).resizable(false).focused(false).visible(false).accept_first_mouse(true).shadow(false).background_color(tauri::window::Color(5, 5, 8, 255)).build();
        if let Ok(w) = made {
            let _ = app.run_on_main_thread(move || over_everything(&w));
        }
        Cover { app: app.clone(), to, turn }
    }
    /// reads what the game writes down, as it comes
    pub fn follow(&self, log: PathBuf) {
        let (app, to, turn) = (self.app.clone(), self.to, self.turn);
        std::thread::spawn(move || {
            let (mut curtain, mut at, mut rest) = (Curtain::new(to), 0, Vec::new());
            while TURN.load(Ordering::SeqCst) == turn {
                let mut steps = vec![];
                if let Ok(mut f) = std::fs::File::open(&log) {
                    if f.seek(SeekFrom::Start(at)).is_ok() {
                        at += f.take(4 << 20).read_to_end(&mut rest).unwrap_or(0) as u64;
                    }
                }
                if let Some(end) = rest.iter().rposition(|b| *b == b'\n') {
                    let whole: Vec<u8> = rest.drain(..=end).collect();
                    for l in String::from_utf8_lossy(&whole).lines() {
                        steps.extend(curtain.line(l, Instant::now()));
                    }
                }
                steps.extend(curtain.tick(Instant::now()));
                for s in steps {
                    if s == Step::Lift {
                        // (a link the game did not follow: the launcher tells the player what to press)
                        let _ = app.emit("arrived", to == To::Menu || curtain.arrived);
                        lift(&app, turn);
                        return;
                    }
                    show(&app, s);
                }
                std::thread::sleep(Duration::from_millis(120));
            }
        });
    }
}
impl Drop for Cover {
    fn drop(&mut self) {
        if TURN.compare_exchange(self.turn, self.turn + 1, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            lift(&self.app, self.turn + 1);
        }
    }
}

/// the launcher ends while it is still there
pub fn end(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(NAME) {
        plain_again(&w);
    }
}
/// what kind of window it was before it became a panel. Before it closes it has to be that again: others hold on to it as that, and
/// macOS ends the launcher otherwise
static WAS: AtomicPtr<objc2::runtime::AnyClass> = AtomicPtr::new(std::ptr::null_mut());
fn plain_again(window: &tauri::WebviewWindow) {
    let was = WAS.swap(std::ptr::null_mut(), Ordering::SeqCst);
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
/// that don't wake it up, no plain windows. So this window is made one
fn over_everything(window: &tauri::WebviewWindow) {
    use objc2::{class, ffi::object_setClass, msg_send, runtime::{AnyClass, AnyObject}, sel};
    const WAKES_NOBODY: usize = 1 << 7;
    const JOIN_ALL: usize = 1 | 1 << 4 | 1 << 6 | 1 << 8;
    const OVER_GAMES: isize = 1000;
    if let Ok(w) = window.ns_window() {
        // SAFETY: this window lives, and this runs on the main thread
        unsafe {
            let panel: &AnyClass = class!(NSPanel);
            WAS.store(object_setClass(w.cast::<AnyObject>(), panel).cast_mut(), Ordering::SeqCst);
            let w = &*w.cast::<AnyObject>();
            let style: usize = msg_send![w, styleMask];
            let _: () = msg_send![w, setStyleMask: style | WAKES_NOBODY];
            // (macOS notes only while a window is made that it wakes nobody up. Made later, it has to be told again, or a click on it
            // takes the player out of the full screen)
            let knows: bool = msg_send![w, respondsToSelector: sel!(_setPreventsActivation:)];
            if knows {
                let _: () = msg_send![w, _setPreventsActivation: true];
            }
            let _: () = msg_send![w, setHidesOnDeactivate: false];
            let _: () = msg_send![w, setCollectionBehavior: JOIN_ALL];
            let _: () = msg_send![w, setLevel: OVER_GAMES];
        }
    }
}

fn show(app: &AppHandle, step: Step) {
    match step {
        Step::Cover => stand(app, *LAST.lock().unwrap()),
        Step::At(place) => {
            *LAST.lock().unwrap() = Some(place);
            stand(app, Some(place));
        }
        Step::Far(far, says) => {
            let now = {
                let mut now = NOW.lock().unwrap();
                (now["far"], now["says"]) = (json!(far), json!(says));
                now.clone()
            };
            let _ = app.emit_to(NAME, "cover", now);
        }
        Step::Lift => {}
    }
}
/// puts it over the game and shows it, without waking the launcher: the game keeps the keyboard. None: over the whole screen
fn stand(app: &AppHandle, place: Option<[f64; 4]>) {
    use objc2::encode::{Encode, Encoding};
    use objc2::{class, msg_send, runtime::AnyObject};
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect([f64; 4]);
    // SAFETY: the same four numbers in the same order as macOS's own rectangle
    unsafe impl Encode for Rect {
        const ENCODING: Encoding = Encoding::Struct("CGRect", &[Encoding::Struct("CGPoint", &[Encoding::Double, Encoding::Double]), Encoding::Struct("CGSize", &[Encoding::Double, Encoding::Double])]);
    }
    let Some(w) = app.get_webview_window(NAME) else { return };
    let _ = app.run_on_main_thread(move || {
        let Ok(n) = w.ns_window() else { return };
        // SAFETY: this window lives, and this runs on the main thread
        unsafe {
            let n = &*n.cast::<AnyObject>();
            let frame = match place {
                Some(p) => Rect(p),
                None => {
                    let screen: *mut AnyObject = msg_send![class!(NSScreen), mainScreen];
                    match screen.as_ref() {
                        Some(s) => msg_send![s, frame],
                        None => return,
                    }
                }
            };
            // (a window that counts as see-through: macOS slows a program down whose window is covered whole by a solid one)
            let _: () = msg_send![n, setOpaque: false];
            let _: () = msg_send![n, setFrame: frame, display: true];
            let _: () = msg_send![n, orderFrontRegardless];
        }
    });
}
/// fades it out, then takes it away
fn lift(app: &AppHandle, turn: u64) {
    let app = app.clone();
    std::thread::spawn(move || {
        let _ = app.emit_to(NAME, "lift", ());
        std::thread::sleep(FADE);
        if TURN.load(Ordering::SeqCst) == turn {
            close(&app);
        }
    });
}
fn close(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(NAME) {
        let _ = app.run_on_main_thread(move || {
            plain_again(&w);
            let _ = w.close();
        });
        // (its name is free only when it is really gone)
        for _ in 0..40 {
            if app.get_webview_window(NAME).is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}

#[tauri::command]
pub fn cover_now() -> Value {
    NOW.lock().unwrap().clone()
}
/// the player wants to see the game now
#[tauri::command]
pub fn cover_off(app: AppHandle) {
    let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
    lift(&app, turn);
}

/// for developers of the launcher: HAVEN_TRY=cover cargo run. Shows the loading screen far outside the screen, plays the lines of a start
/// into a file as the game would, and says what the window did
#[cfg(debug_assertions)]
pub fn try_it(app: AppHandle) {
    use std::io::Write;
    std::thread::spawn(move || {
        let far = [-9000.0, -9000.0, 1200.0, 750.0];
        *LAST.lock().unwrap() = Some(far);
        let log = std::env::temp_dir().join(format!("haven-cover-{}.log", std::process::id()));
        let say = |l: &str| writeln!(std::fs::OpenOptions::new().append(true).open(&log).unwrap(), "{l}").unwrap();
        let there = || app.get_webview_window(NAME).map(|w| (w.is_visible().unwrap_or(false), w.outer_position().map(|p| p.x).ok(), w.inner_size().map(|s| (s.width, s.height)).ok()));
        for round in 0..3 {
            std::fs::write(&log, "").unwrap();
            let cover = Cover::ready(&app, To::World, "Test world".into());
            cover.follow(log.clone());
            std::thread::sleep(Duration::from_secs(1));
            println!("{round} ready {:?}", there());
            say("BOM_GAME_HOST_STARTED pid=1");
            std::thread::sleep(Duration::from_secs(1));
            println!("{round} up {:?} {}", there(), cover_now());
            if round == 1 {
                cover_off(app.clone());
            } else if round == 0 {
                say("Opening level 'x/minecraftWorlds/a=/db'");
                say("Player Spawned: x");
            }
            std::thread::sleep(Duration::from_millis(if round == 2 { 50 } else { 2000 }));
            println!("{round} after {:?} {}", there(), cover_now()["far"]);
            drop(cover);
            std::thread::sleep(Duration::from_secs(1));
            println!("{round} closed {:?}", there());
        }
        let _ = std::fs::remove_file(&log);
        app.exit(0);
    });
}
