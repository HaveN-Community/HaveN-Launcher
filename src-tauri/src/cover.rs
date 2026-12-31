//! HaveN's own window over Minecraft. As the loading screen (ui/cover.html) it lies there from the moment the game opens until the world is
//! there; when it comes and goes is curtain.rs. As the menu (ui/index.html#over) it is there the moment the player presses Play, while
//! Minecraft opens behind it, and it comes back whenever they leave a world; how that goes on is menu.rs.
use crate::curtain::{Curtain, Step, To};
use crate::menu::{self, Brake, Diary, Do, Gone, Line, Way};
use crate::talk;
use serde_json::{json, Value};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

pub const NAME: &str = "cover";
/// what it says now: the page asks for it when it opens
static NOW: Mutex<Value> = Mutex::new(Value::Null);
/// which start of the game it belongs to; another number: that one is over
static TURN: AtomicU64 = AtomicU64::new(0);
/// where the game was drawn the last time: there it opens again
static LAST: Mutex<Option<[f64; 4]>> = Mutex::new(None);
/// the whole window fades, so what is behind it comes through: the world, or Minecraft's menu
const FADE: Duration = Duration::from_millis(450);
/// what was picked in the menu over the game, until the one who follows the game takes it
static PICKED: Mutex<Option<Picked>> = Mutex::new(None);
enum Picked {
    /// one's own world or not, and what the script in the game is told
    World(bool, Value),
    Minecraft,
    /// a page of the menu
    Page(Value),
}
/// the game's program, and whether our window should be seen now. When the player goes to another program it steps aside, and comes back
static GAME: AtomicI32 = AtomicI32::new(0);
static STANDS: AtomicBool = AtomicBool::new(false);

/// lives as long as the game does
pub struct Cover {
    app: AppHandle,
    to: To,
    turn: u64,
}
impl Cover {
    /// the window is made while the sign-in is still checked, and waits unseen: later there is no time for it
    pub fn ready(app: &AppHandle, to: To, name: String) -> Cover {
        let turn = window(app, "cover.html", "HaveN is loading", json!({ "name": name.chars().take(60).collect::<String>(), "far": 20, "says": "Opening Minecraft..." }));
        Cover { app: app.clone(), to, turn }
    }
    /// reads what the game writes down, as it comes
    pub fn follow(&self, log: PathBuf) {
        let (app, to, turn) = (self.app.clone(), self.to, self.turn);
        std::thread::spawn(move || {
            let (mut curtain, mut read) = (Curtain::new(to), Reader::default());
            while TURN.load(Ordering::SeqCst) == turn {
                let mut steps: Vec<Step> = read.lines(&log).iter().flat_map(|l| curtain.line(l, Instant::now())).collect();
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
fn window(app: &AppHandle, page: &str, title: &str, now: Value) -> u64 {
    let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
    close(app);
    *NOW.lock().unwrap() = now;
    let made = WebviewWindowBuilder::new(app, NAME, WebviewUrl::App(page.into())).title(title).inner_size(960.0, 600.0).decorations(false).resizable(false).focused(false).visible(false).accept_first_mouse(true).shadow(false).background_color(tauri::window::Color(5, 5, 8, 255)).build();
    if let Ok(w) = made {
        let _ = app.run_on_main_thread(move || crate::over_everything(&w));
    }
    turn
}

/// our menu over the game, for one start of it
pub struct Over {
    app: AppHandle,
    /// 0: it was not seen yet
    turn: Arc<AtomicU64>,
    log: Arc<Mutex<Option<PathBuf>>>,
    ended: Arc<AtomicBool>,
}
impl Over {
    /// it stands there at once; the game is started behind it. `page`: where our part of the game's menu page was laid (menu.rs). `short`: the
    /// player wants Minecraft's own loading screen
    pub fn ready(app: &AppHandle, page: &Path, game: PathBuf, short: bool) -> Over {
        let turn = open(app, json!({ "menu": true }));
        let log = Arc::new(Mutex::new(None));
        let over = Over { app: app.clone(), turn: Arc::new(AtomicU64::new(turn)), log: log.clone(), ended: Arc::default() };
        let (app, line) = (app.clone(), Line::new(page));
        std::thread::spawn(move || go(&app, turn, line, &log, &game, Way::new(Instant::now(), short), Diary::new()));
        over
    }
    /// for a start straight into a world, with the loading screen or without: nothing is seen of it until the player leaves that world
    pub fn later(app: &AppHandle, page: &Path, game: PathBuf, short: bool) -> Over {
        let over = Over { app: app.clone(), turn: Arc::default(), log: Arc::default(), ended: Arc::default() };
        let (app, mut line, turn, log, ended) = (app.clone(), Line::new(page), over.turn.clone(), over.log.clone(), over.ended.clone());
        std::thread::spawn(move || {
            let (mut gone, mut diary) = (Gone::default(), Diary::new());
            diary.note("straight into a world");
            loop {
                std::thread::sleep(Duration::from_millis(250));
                if ended.load(Ordering::SeqCst) {
                    return;
                }
                let all = line.heard(false, Instant::now());
                all.iter().for_each(|w| diary.note(w));
                if all.iter().fold(false, |home, w| gone.word(w) || home) {
                    break;
                }
            }
            let mine = open(&app, json!({ "menu": true, "ready": true }));
            turn.store(mine, Ordering::SeqCst);
            // (the game ended while the window was made)
            if ended.load(Ordering::SeqCst) {
                return away(&app, mine);
            }
            go(&app, mine, line, &log, &game, Way::back(Instant::now(), short), diary);
        });
        over
    }
    pub fn follow(&self, log: PathBuf) {
        *self.log.lock().unwrap() = Some(log);
    }
}
impl Drop for Over {
    fn drop(&mut self) {
        self.ended.store(true, Ordering::SeqCst);
        match self.turn.load(Ordering::SeqCst) {
            0 => {}
            turn => away(&self.app, turn),
        }
    }
}
fn open(app: &AppHandle, now: Value) -> u64 {
    *PICKED.lock().unwrap() = None;
    GAME.store(0, Ordering::SeqCst);
    let turn = window(app, "index.html#over", "HaveN Clash", now);
    STANDS.store(true, Ordering::SeqCst);
    let place = *LAST.lock().unwrap();
    stand(app, place.or_else(|| remembered(app)));
    turn
}
/// the game is over
fn away(app: &AppHandle, turn: u64) {
    STANDS.store(false, Ordering::SeqCst);
    if TURN.compare_exchange(turn, turn + 1, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
        lift(app, turn + 1);
    }
}
/// follows the game while it runs: its log, what our script in it says, and what the player picks
fn go(app: &AppHandle, turn: u64, mut line: Line, log: &Mutex<Option<PathBuf>>, game: &Path, mut way: Way, mut diary: Diary) {
    // (the second curtain only reads where the game is drawn)
    let (mut place, mut read, mut brake) = (Curtain::new(To::Place), Reader::default(), Brake::default());
    let (mut wish, mut aside, mut round, mut up, mut said) = (Value::Null, Aside::default(), 0u32, false, 0u64);
    while TURN.load(Ordering::SeqCst) == turn {
        let now = Instant::now();
        let mut all = vec![];
        if let Some(p) = PICKED.lock().unwrap().take() {
            all.extend(match p {
                Picked::Minecraft => way.leave(),
                Picked::Page(w) => {
                    let steps = way.page(now);
                    if !steps.is_empty() {
                        wish = w;
                    }
                    steps
                }
                Picked::World(own, w) => {
                    let steps = way.pick(own, now);
                    if !steps.is_empty() {
                        wish = w;
                    }
                    steps
                }
            });
        }
        if let Some(file) = log.lock().unwrap().as_ref() {
            for l in read.lines(file) {
                if let Some(id) = l.split_once("BOM_GAME_HOST_STARTED pid=").and_then(|(_, r)| r.split(' ').next()?.parse().ok()) {
                    GAME.store(id, Ordering::SeqCst);
                }
                all.extend(way.line(&l, now));
                for s in place.line(&l, now) {
                    placed(app, s);
                }
            }
        }
        if let Some(s) = place.tick(now) {
            placed(app, s);
        }
        let noisy = line.is_noisy();
        let words = line.heard(!way.covers(), now);
        if !noisy && line.is_noisy() {
            diary.note("somebody else reads our files");
        }
        for w in words {
            diary.note(w);
            if w == "chat" {
                let _ = app.emit("write", ());
            }
            all.extend(way.word(w, now));
        }
        all.extend(way.tick(now));
        for d in all {
            if !matches!(d, Do::Far(..)) {
                diary.note(&format!("-> {d:?}"));
            }
            match d {
                Do::Send => {
                    line.send(&wish);
                }
                Do::Menu if !brake.may(now) => {
                    // (never again what happened on 31 December 2026, menu.rs: then rather no menu of ours for the rest of this start)
                    diary.note("too often: our menu stays away");
                    line.clear();
                    talk::shown(talk::GAME, false);
                    return away(app, turn);
                }
                Do::Menu => {
                    line.clear();
                    tell(app, json!({ "menu": true, "ready": true }));
                    STANDS.store(true, Ordering::SeqCst);
                    let place = *LAST.lock().unwrap();
                    stand(app, place);
                    let _ = app.emit("arrived", true);
                }
                Do::Load => {}
                Do::Far(far, says) => {
                    let mut now = NOW.lock().unwrap().clone();
                    if far > now["far"].as_u64().unwrap_or(0) as u8 {
                        (now["far"], now["says"]) = (json!(far), json!(says));
                        tell(app, now);
                    }
                }
                Do::Lift(there) => {
                    line.clear();
                    STANDS.store(false, Ordering::SeqCst);
                    let _ = app.emit("arrived", there);
                    aside_softly(app, turn);
                }
                Do::Quiet => menu::quiet(game),
            }
        }
        // (the chat goes on while a menu is seen, ours or Minecraft's, and rests in a world)
        talk::shown(talk::GAME, !way.is_in());
        if let Some(new) = talk::newer(&mut said) {
            line.chat(&new);
        }
        if way.is_ready() && !up {
            up = true;
            if NOW.lock().unwrap()["menu"] == true {
                tell(app, json!({ "menu": true, "ready": true }));
            }
        }
        round = round.wrapping_add(1);
        if round % 3 == 0 && STANDS.load(Ordering::SeqCst) {
            step_aside(app, &mut aside);
        }
        std::thread::sleep(Duration::from_millis(if way.covers() { 120 } else { 250 }));
    }
    talk::shown(talk::GAME, false);
}
fn tell(app: &AppHandle, now: Value) {
    *NOW.lock().unwrap() = now.clone();
    let _ = app.emit_to(NAME, "cover", now);
}
/// where the game is drawn, kept for the next start: there our menu comes up before the game does
fn placed(app: &AppHandle, s: Step) {
    if let Step::At(p) = s {
        *LAST.lock().unwrap() = Some(p);
        let _ = std::fs::write(kept(), json!(p).to_string());
        if STANDS.load(Ordering::SeqCst) {
            stand(app, Some(p));
        }
    }
}
fn kept() -> PathBuf {
    menu::home().with_file_name("game-window.json")
}
/// only what lies on a screen that is there. Without it, where the launcher's own window is: from there the player comes
fn remembered(app: &AppHandle) -> Option<[f64; 4]> {
    use objc2::{class, msg_send, runtime::AnyObject};
    let kept = std::fs::read(kept()).ok().and_then(|b| serde_json::from_slice::<[f64; 4]>(&b).ok()).filter(|p| p.iter().all(|n| n.is_finite()) && p[2] > 300.0 && p[3] > 200.0);
    let main = app.get_webview_window("main");
    let (send, get) = std::sync::mpsc::channel();
    let _ = app.run_on_main_thread(move || {
        // SAFETY: AppKit's own lists on the main thread, and a window that lives
        let place = unsafe {
            let screens: *mut AnyObject = msg_send![class!(NSScreen), screens];
            let many: usize = screens.as_ref().map_or(0, |s| msg_send![s, count]);
            let on = |p: &[f64; 4]| (0..many).any(|k| {
                let one: *mut AnyObject = msg_send![&*screens, objectAtIndex: k];
                let Rect([x, y, w, h]) = msg_send![&*one, frame];
                let (mx, my) = (p[0] + p[2] / 2.0, p[1] + p[3] / 2.0);
                mx >= x && mx <= x + w && my >= y && my <= y + h
            });
            kept.filter(on).or_else(|| {
                let n = main?.ns_window().ok()?;
                let Rect(p) = msg_send![&*n.cast::<AnyObject>(), frame];
                Some(p)
            })
        };
        let _ = send.send(place);
    });
    get.recv_timeout(Duration::from_millis(500)).ok()?
}
/// fades it out and keeps it ready behind: the menu must be there at once when the player comes back
fn aside_softly(app: &AppHandle, turn: u64) {
    let app = app.clone();
    std::thread::spawn(move || {
        let _ = app.emit_to(NAME, "lift", ());
        fade(&app, 0.0);
        std::thread::sleep(FADE);
        if TURN.load(Ordering::SeqCst) == turn && !STANDS.load(Ordering::SeqCst) {
            seen(&app, false);
            // (unseen, it goes back to the menu's page: so that is there without a moment of anything else)
            tell(&app, json!({ "menu": true, "ready": true }));
        }
    });
}
/// how much of the window is seen, 0 to 1, over FADE. macOS mixes it on the graphics chip: neither our page nor the game draws anything for it.
/// Step by step and not with macOS's own animation: that one holds on to the window, and ends the launcher when it closes in the middle
fn fade(app: &AppHandle, to: f64) {
    static LATEST: AtomicU64 = AtomicU64::new(0);
    let (app, mine) = (app.clone(), LATEST.fetch_add(1, Ordering::SeqCst) + 1);
    std::thread::spawn(move || {
        let Some(from) = alpha(&app, None) else { return };
        let since = Instant::now();
        while (from - to).abs() > 0.001 && LATEST.load(Ordering::SeqCst) == mine {
            let x = (since.elapsed().as_secs_f64() / FADE.as_secs_f64()).min(1.0);
            if alpha(&app, Some(from + (to - from) * x * x * (3.0 - 2.0 * x))).is_none() || x == 1.0 {
                return;
            }
            std::thread::sleep(Duration::from_millis(8));
        }
    });
}
/// how much is seen now, after it was set to `new`
fn alpha(app: &AppHandle, new: Option<f64>) -> Option<f64> {
    use objc2::{msg_send, runtime::AnyObject};
    let w = app.get_webview_window(NAME)?;
    let (send, get) = std::sync::mpsc::channel();
    let _ = app.run_on_main_thread(move || {
        if let Ok(n) = w.ns_window() {
            // SAFETY: this window lives, and this runs on the main thread
            let _ = send.send(unsafe {
                let n = &*n.cast::<AnyObject>();
                if let Some(a) = new {
                    let _: () = msg_send![n, setAlphaValue: a];
                }
                msg_send![n, alphaValue]
            });
        }
    });
    get.recv_timeout(Duration::from_secs(1)).ok()
}
fn seen(app: &AppHandle, on: bool) {
    use objc2::{msg_send, runtime::AnyObject};
    let Some(w) = app.get_webview_window(NAME) else { return };
    let _ = app.run_on_main_thread(move || {
        if let Ok(n) = w.ns_window() {
            // SAFETY: this window lives, and this runs on the main thread
            unsafe {
                let n = &*n.cast::<AnyObject>();
                if on { let _: () = msg_send![n, orderFrontRegardless]; } else { let _: () = msg_send![n, orderOut: std::ptr::null::<AnyObject>()]; }
            }
        }
    });
}
/// a player who goes to another program wants to see that one: our window is there only over the game. Until the game was in front once, the
/// launcher counts too: there the player pressed Play
#[derive(Default)]
struct Aside {
    now: bool,
    played: bool,
}
impl Aside {
    /// Some: our window goes away (true) or comes back (false)
    fn look(&mut self, id: i32, name: &str, game: i32, launcher: i32) -> Option<bool> {
        let name = name.to_lowercase();
        let plays = id == game && game != 0 || ["minecraft", "wine"].iter().any(|w| name.contains(w));
        self.played |= plays;
        let away = !(plays || name.is_empty() || id == launcher && !self.played);
        (away != self.now).then(|| {
            self.now = away;
            away
        })
    }
}
fn step_aside(app: &AppHandle, aside: &mut Aside) {
    let (send, get) = std::sync::mpsc::channel();
    let _ = app.run_on_main_thread(move || {
        let _ = send.send(crate::in_front());
    });
    let Ok(Some((id, name))) = get.recv_timeout(Duration::from_millis(500)) else { return };
    #[cfg(debug_assertions)]
    if std::env::var_os("HAVEN_TRY").is_some() {
        return; // (while it is tried out, any program may be in front)
    }
    if let Some(away) = aside.look(id, &name, GAME.load(Ordering::SeqCst), std::process::id() as i32) {
        seen(app, !away);
    }
}
/// new lines of a file that grows, whole ones only
#[derive(Default)]
struct Reader {
    at: u64,
    rest: Vec<u8>,
}
impl Reader {
    fn lines(&mut self, file: &Path) -> Vec<String> {
        if let Ok(mut f) = std::fs::File::open(file) {
            if f.seek(SeekFrom::Start(self.at)).is_ok() {
                self.at += f.take(4 << 20).read_to_end(&mut self.rest).unwrap_or(0) as u64;
            }
        }
        let Some(end) = self.rest.iter().rposition(|b| *b == b'\n') else { return vec![] };
        let whole: Vec<u8> = self.rest.drain(..=end).collect();
        String::from_utf8_lossy(&whole).lines().map(String::from).collect()
    }
}
/// what the buttons under the menu open, by their address in Minecraft's page
const PAGES: [(&str, &str); 4] = [("new", "/create-new-world"), ("settings", "/oreui-settings/general"), ("skins", "/persona"), ("store", "/marketplace")];
/// a click in the menu over the game. kind: "world" (its folder), "realm" (its number), "friend" (the player's name) or "page" (PAGES)
#[tauri::command]
pub fn menu_pick(app: AppHandle, kind: &str, id: &str, name: &str) -> Result<(), String> {
    // (a page of the menu, not a world: ours or Minecraft's)
    let page = PAGES.iter().find(|(name, _)| kind == "page" && *name == id).map(|(_, at)| *at);
    let fine = match kind {
        "page" => page.is_some(),
        "world" => crate::worlds::fine(id),
        "realm" => !id.is_empty() && id.len() <= 20 && id.bytes().all(|b| b.is_ascii_digit()),
        "friend" => !id.is_empty() && id.chars().count() <= 40 && !id.chars().any(|c| c.is_control() || "<>\\\"".contains(c)),
        _ => false,
    };
    if !fine {
        return Err("I don't know this world.".into());
    }
    tell(&app, json!({ "name": name.chars().take(60).collect::<String>(), "far": 10, "says": "Opening Minecraft..." }));
    *PICKED.lock().unwrap() = Some(match page {
        Some(at) => Picked::Page(json!({ "page": at })),
        None => Picked::World(kind == "world", json!({ kind: id })),
    });
    Ok(())
}
/// the game as it is, without ours over it
fn menu_plain() {
    *PICKED.lock().unwrap() = Some(Picked::Minecraft);
}

impl Drop for Cover {
    fn drop(&mut self) {
        if TURN.compare_exchange(self.turn, self.turn + 1, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            lift(&self.app, self.turn + 1);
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
#[repr(C)]
#[derive(Clone, Copy)]
struct Rect([f64; 4]);
// SAFETY: the same four numbers in the same order as macOS's own rectangle
unsafe impl objc2::encode::Encode for Rect {
    const ENCODING: objc2::encode::Encoding = {
        use objc2::encode::Encoding::{Double, Struct};
        Struct("CGRect", &[Struct("CGPoint", &[Double, Double]), Struct("CGSize", &[Double, Double])])
    };
}
/// puts it over the game and shows it, without waking the launcher: the game keeps the keyboard. None: over the whole screen
fn stand(app: &AppHandle, place: Option<[f64; 4]>) {
    use objc2::{class, msg_send, runtime::AnyObject};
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
            let there: bool = msg_send![n, isVisible];
            if !there {
                let _: () = msg_send![n, setAlphaValue: 0.0f64];
                let _: () = msg_send![n, orderFrontRegardless];
            }
        }
    });
    fade(app, 1.0);
}
/// fades it out, then takes it away
fn lift(app: &AppHandle, turn: u64) {
    let app = app.clone();
    std::thread::spawn(move || {
        let _ = app.emit_to(NAME, "lift", ());
        fade(&app, 0.0);
        std::thread::sleep(FADE);
        if TURN.load(Ordering::SeqCst) == turn {
            close(&app);
        }
    });
}
fn close(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(NAME) {
        let _ = app.run_on_main_thread(move || {
            crate::plain_again(&w);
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
    if STANDS.load(Ordering::SeqCst) {
        return menu_plain();
    }
    let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
    lift(&app, turn);
}

/// for developers of the launcher: HAVEN_TRY=menu cargo run. The menu over the game, far outside the screen, with a made-up game: a log that
/// grows, and someone who reads and "says" what the script in Minecraft's page would
#[cfg(debug_assertions)]
pub fn try_menu(app: AppHandle) {
    use std::io::Write;
    std::thread::spawn(move || {
        *LAST.lock().unwrap() = Some([-9000.0, -9000.0, 1200.0, 750.0]);
        let p = std::env::temp_dir().join(format!("haven-over-{}", std::process::id()));
        let (game, page, log) = (p.join("game"), p.join("menu"), p.join("log"));
        std::fs::create_dir_all(game.join("data/gui/dist/hbui")).unwrap();
        std::fs::write(game.join("data/gui/dist/hbui/index.html"), "<head><script src=\"/hbui/index-1.js\"></script></head>").unwrap();
        std::fs::write(&log, "").unwrap();
        menu::ready(&game, &page).unwrap();
        let line = |l: &str| writeln!(std::fs::OpenOptions::new().append(true).open(&log).unwrap(), "{l}").unwrap();
        let mut times = std::collections::HashMap::new();
        let mut says = |w: &str| { let k = times.entry(w.to_string()).or_insert(0); *k += 1; std::fs::read(menu::said_as(&page, w, *k)).unwrap(); };
        let wish = || std::fs::read_to_string(page.join("haven/n-9.js")).unwrap().trim().to_string();
        let look = |what: &str| {
            use objc2::{msg_send, runtime::AnyObject};
            let (send, get) = std::sync::mpsc::channel();
            let w = app.get_webview_window(NAME);
            let _ = app.run_on_main_thread(move || {
                // SAFETY: the window lives, and this runs on the main thread
                let _ = send.send(w.map(|w| unsafe { let n = &*w.ns_window().unwrap().cast::<AnyObject>(); let (a, v): (f64, bool) = (msg_send![n, alphaValue], msg_send![n, isVisible]); (v, (a * 100.0).round()) }));
            });
            println!("{what}: seen {:?}, says {}", get.recv().unwrap(), cover_now());
        };
        let rest = |ms| std::thread::sleep(Duration::from_millis(ms));
        let since = Instant::now();
        let over = Over::ready(&app, &page, game.clone(), false);
        println!("made in {:?}", since.elapsed());
        rest(900);
        look("the menu is there");
        over.follow(log.clone());
        line("BOM_GAME_HOST_STARTED pid=1");
        rest(400);
        menu_pick(app.clone(), "world", "Xul3=", "Test world").unwrap();
        rest(700);
        look("picked early");
        println!("nothing sent yet: {:?}", wish());
        says("ready");
        rest(500);
        println!("sent: {}", wish());
        says("heard");
        says("yes");
        rest(400);
        line("Opening level 'C:/x/minecraftWorlds/Xul3=/db'");
        rest(400);
        look("on its way");
        line("Player Spawned: x");
        rest(1700);
        look("in the world");
        says("in");
        rest(300);
        says("back");
        rest(1200);
        look("back in the menu");
        println!("nothing left to do: {:?}", wish());
        menu_plain();
        rest(1000);
        look("minecraft's own menu");
        says("open");
        rest(1000);
        look("and back");
        menu_pick(app.clone(), "page", "new", "New world").unwrap();
        rest(500);
        println!("sent: {}", wish());
        says("yes");
        rest(1000);
        look("on the page for a new world");
        // (Spotlight and its like go through the whole folder, again and again)
        for _ in 0..2 {
            for f in std::fs::read_dir(page.join("haven")).unwrap().flatten().filter(|f| f.file_name().to_string_lossy().starts_with("say-")) {
                let _ = std::fs::read(f.path());
                rest(3);
            }
        }
        look("somebody read all files");
        println!("bad picks: {:?} {:?} {:?}", menu_pick(app.clone(), "realm", "12;x", ""), menu_pick(app.clone(), "world", "../x", ""), menu_pick(app.clone(), "page", "/x", ""));
        drop(over);
        rest(1300);
        println!("closed: {}", app.get_webview_window(NAME).is_none());
        let _ = std::fs::remove_dir_all(&p);
        app.exit(0);
    });
}
/// for developers of the launcher: HAVEN_TRY=cover cargo run. Shows the loading screen far outside the screen, plays the lines of a start
/// into a file as the game would, and says what the window did
#[cfg(debug_assertions)]
pub fn try_it(app: AppHandle) {
    use std::io::Write;
    std::thread::spawn(move || {
        let far = [-9000.0, -9000.0, 1200.0, 750.0];
        let part = || (0..5).map(|_| { std::thread::sleep(Duration::from_millis(80)); alpha(&app, None).map(|a| (a * 100.0).round()) }).collect::<Vec<_>>();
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
            std::thread::sleep(Duration::from_millis(100));
            println!("{round} fades in {:?}", part());
            std::thread::sleep(Duration::from_millis(500));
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_steps_aside_for_other_programs_only() {
        let mut a = Aside::default();
        assert_eq!(a.look(7, "HaveN Launcher", 0, 7), None, "right after Play the launcher is in front");
        assert_eq!(a.look(9, "Safari", 0, 7), Some(true), "also while Minecraft still opens");
        assert_eq!(a.look(9, "Safari", 0, 7), None);
        assert_eq!(a.look(5, "", 5, 7), Some(false));
        assert_eq!(a.look(7, "HaveN Launcher", 5, 7), Some(true), "later the player goes to the launcher on purpose");
        assert_eq!(a.look(6, "Minecraft", 5, 7), Some(false));
    }
    #[test]
    fn whole_lines_only() {
        let f = std::env::temp_dir().join(format!("haven-lines-{}", std::process::id()));
        std::fs::write(&f, "one\ntw").unwrap();
        let mut r = Reader::default();
        assert_eq!(r.lines(&f), ["one"]);
        std::fs::write(&f, "one\ntwo\n").unwrap();
        assert_eq!(r.lines(&f), ["two"]);
        assert!(r.lines(&f).is_empty());
        let _ = std::fs::remove_file(&f);
    }
}
