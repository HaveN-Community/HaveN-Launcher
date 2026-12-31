//! HaveN's part of Minecraft's own menu. The newer menus of Minecraft are a web page inside the game (data/gui/dist/hbui), and no pack may
//! change them. The engine puts the game together anew for every start, in a place in memory; there, and only there, this page gets a look
//! of its own and one small script (menu/haven.js). The installed game stays exactly as Microsoft's store made it, and nothing of it is in
//! this launcher: its page is read on the player's Mac, and what is written beside it is the difference.
//!
//! The script opens the world the player picked, in the game that already runs. So launcher and script have to talk: the script reads small
//! files (it may do no more), and the launcher sees by a file's time of last reading that it was read.
//!
//! Others read files too. On 31 December 2026 Spotlight went through all of them, the launcher took every one for a word and set each back,
//! which made Spotlight read it again: the menu came to the front 47 times a second, nothing could be closed any more, and the Mac had to be
//! switched off. Since then: a folder Spotlight leaves out, an order only the script knows (Order), and a brake (Brake).
use serde_json::Value;
use std::fs::{self, FileTimes, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// where the page lies in the game. (In the previews of 27.0 the folder has another name: then this part is simply not used)
const PAGE: &str = "data/gui/dist/hbui";
const SCRIPT: &str = include_str!("../menu/haven.js");
const STYLE: &str = include_str!("../menu/haven.css");
/// our own pages: the first page, play, a new world, the settings
const PAGES: &str = include_str!("../menu/pages.js");
const PAGES_STYLE: &str = include_str!(concat!(env!("OUT_DIR"), "/pages.css"));
const TILE: &[u8] = include_bytes!("../menu/tile.jpg");
const SHIP: &[u8] = include_bytes!("../menu/ship.png");
/// the nine squares of the launcher, instead of the little ring that Minecraft turns while something loads
const WAIT: &[u8] = include_bytes!("../menu/wait.gif");
const BACK: &[u8] = include_bytes!("../menu/back.jpg");
const LOGO: &[u8] = include_bytes!("../../ui/art/title.png");
const FONT: &[u8] = include_bytes!("../../ui/art/haven.ttf");
include!(concat!(env!("OUT_DIR"), "/skin.rs"));
/// what the script can say, and how many files there are for each word: a page keeps what it has read, so every time it reads another one
const WORDS: [&str; 9] = ["ready", "heard", "yes", "no", "in", "back", "open", "chat", "here"];
/// (a prime number: so every step goes through all of them)
const EACH: usize = 61;
const MANY: usize = 4000;
/// the same length always: it is written over while the game may be reading
const LONG: usize = 8000;

/// Minecraft's colours, and the realm's instead (ui/style.css)
const HUES: [(&str, &str); 9] = [("#1e1e1f", "#0b0b0e"), ("#242425", "#17181c"), ("#313233", "#1c1d21"), ("#48494a", "#24262b"), ("#58585a", "#33353c"), ("#6e6f70", "#4a4d58"), ("#3c8527", "#557f45"), ("#6cc349", "#aeee7a"), ("#b1b2b5", "#a8acb8")];

/// (Spotlight leaves out a folder whose name ends like this)
pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join("Library/Application Support/HaveN Launcher/menu.noindex")
}
/// a menu that did not answer once is not tried again with the same Minecraft: the player gets the way that was there before
fn mute() -> PathBuf {
    home().with_file_name("menu-is-quiet")
}
fn round(game: &Path) -> String {
    format!("{} {}", env!("CARGO_PKG_VERSION"), game.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
}
pub fn quiet(game: &Path) {
    let _ = fs::write(mute(), round(game));
}
/// our pages can be laid in
pub fn works(game: &Path) -> bool {
    game.join(PAGE).join("index.html").is_file()
}
/// and the script in them answers, so that our menu can stand over the game and open worlds in it
pub fn speaks(game: &Path) -> bool {
    fs::read_to_string(mute()).map_or(true, |t| t != round(game))
}
/// what happened between the launcher and the game's page in the last start: times and our own few words, nothing else
pub struct Diary(Option<fs::File>, Instant, usize);
impl Diary {
    pub fn new() -> Diary {
        let file = home().with_file_name("menu-diary.txt");
        Diary(fs::File::create(file).ok(), Instant::now(), 0)
    }
    pub fn note(&mut self, what: &str) {
        self.2 += 1;
        if let Some(f) = self.0.as_mut().filter(|_| self.2 < 2000) {
            let _ = writeln!(f, "{:.1} {what}", self.1.elapsed().as_secs_f64());
        }
    }
}

/// the page of the game, with our style and script at the end of its head: they come after its own
fn page(theirs: &str) -> Option<String> {
    (theirs.matches("</head>").count() == 1 && theirs.contains("/hbui/index-")).then(|| theirs.replace("</head>", "<link href=\"/hbui/haven/haven.css\" rel=\"stylesheet\"><link href=\"/hbui/haven/pages.css\" rel=\"stylesheet\"><script defer=\"defer\" src=\"/hbui/haven/haven.js\"></script><script defer=\"defer\" src=\"/hbui/haven/pages.js\"></script></head>"))
}
/// the version the page was built for, as it is written in its script. Minecraft asks its question about old worlds by this number, and so do we
fn version(script: &str) -> &str {
    let Some(at) = script.find("currentGameVersion:(") else { return "" };
    let rest = &script[at..script.len().min(at + 600)];
    let Some(from) = rest.find("})(\"") else { return "" };
    let v = &rest[from + 4..];
    v.split('"').next().filter(|v| !v.is_empty() && v.chars().all(|c| c.is_ascii_digit() || c == '.')).unwrap_or("")
}
/// a style sheet of the game with our colours and our small pictures. A picture's name ends in 20 signs that change with every version
fn style(theirs: &str) -> String {
    const FOLDER: &str = "/hbui/assets/";
    let mut out = String::with_capacity(theirs.len() + 4096);
    let mut rest = theirs;
    while let Some(at) = rest.find(FOLDER) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.find([')', '"', '\'', ' ']).unwrap_or(rest.len());
        let name = &rest[FOLDER.len()..end];
        let plain = name.len().checked_sub(25).filter(|n| name.is_char_boundary(*n) && name.as_bytes()[*n] == b'-').map(|n| &name[..n]);
        match plain {
            Some("background-main") => out.push_str("/hbui/haven/back.jpg"),
            Some(p) if SKIN.iter().any(|(n, _)| *n == p) => out.push_str(&format!("/hbui/haven/skin/{p}.png")),
            _ => out.push_str(&rest[..end]),
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    HUES.iter().fold(out, |t, (from, to)| t.replace(from, to))
}

fn put(to: &Path, what: &[u8]) -> std::io::Result<()> {
    if fs::read(to).is_ok_and(|now| now == what) {
        return Ok(());
    }
    fs::write(to, what)
}
/// "nobody has read this": the time of its last reading lies long before it was written, and macOS moves it on at the next reading
fn unread(file: &Path) -> std::io::Result<()> {
    let now = SystemTime::now();
    OpenOptions::new().write(true).open(file)?.set_times(FileTimes::new().set_accessed(now - Duration::from_secs(86400)).set_modified(now - Duration::from_secs(3600)))
}
fn was_read(file: &Path) -> bool {
    fs::metadata(file).ok().and_then(|m| Some((m.accessed().ok()?, m.modified().ok()?))).is_some_and(|(a, m)| a > m)
}

/// everything that is laid over the game's page, made ready for this Minecraft. The folder has the page's own order: index.html, the style
/// sheets, and "haven" with ours
pub fn ready(game: &Path, to: &Path) -> Option<()> {
    let theirs = game.join(PAGE);
    let index = page(&fs::read_to_string(theirs.join("index.html")).ok()?)?;
    let ours = to.join("haven");
    // (up to 0.7.1 all this lay in "menu", where Spotlight read it)
    let before = to.with_file_name("menu");
    if to.file_name().is_some_and(|n| n == "menu.noindex") && before.join("haven/haven.js").is_file() {
        std::thread::spawn(move || fs::remove_dir_all(before));
    }
    fs::create_dir_all(ours.join("skin")).ok()?;
    fs::create_dir_all(ours.join("icon")).ok()?;
    let mut now = String::new();
    // (style sheets of an older Minecraft have other names: they would lie there for nothing)
    for old in fs::read_dir(to).ok()?.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "css")) {
        if !theirs.join(old.file_name()).exists() {
            let _ = fs::remove_file(old.path());
        }
    }
    for one in fs::read_dir(&theirs).ok()?.flatten() {
        let name = one.file_name().to_string_lossy().into_owned();
        if name.ends_with(".css") && (name.starts_with("index-") || name.starts_with("menus-theme-")) {
            put(&to.join(&name), style(&fs::read_to_string(one.path()).ok()?).as_bytes()).ok()?;
        }
        if now.is_empty() && name.starts_with("index-") && name.ends_with(".js") {
            now = version(&fs::read_to_string(one.path()).unwrap_or_default()).to_string();
        }
    }
    put(&to.join("index.html"), index.as_bytes()).ok()?;
    let order = Order::new();
    put(&ours.join("haven.js"), order.into(SCRIPT).as_bytes()).ok()?;
    put(&ours.join("haven.css"), STYLE.as_bytes()).ok()?;
    put(&ours.join("pages.js"), PAGES.replace("%GAME%", &now).as_bytes()).ok()?;
    put(&ours.join("pages.css"), PAGES_STYLE.as_bytes()).ok()?;
    put(&ours.join("back.jpg"), BACK).ok()?;
    put(&ours.join("tile.jpg"), TILE).ok()?;
    put(&ours.join("ship.png"), SHIP).ok()?;
    put(&ours.join("title.png"), LOGO).ok()?;
    put(&ours.join("haven.ttf"), FONT).ok()?;
    // (a picture the page's script asks for by its full name: ours lies there under the same one)
    let _ = fs::remove_dir_all(to.join("assets"));
    let rings: Vec<_> = fs::read_dir(theirs.join("assets")).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with("animation-") && n.ends_with(".gif")).collect();
    if let [one] = &rings[..] {
        fs::create_dir_all(to.join("assets")).ok()?;
        put(&to.join("assets").join(one), WAIT).ok()?;
    }
    for (folder, all) in [("skin", SKIN), ("icon", ICONS)] {
        for (name, picture) in all {
            put(&ours.join(folder).join(format!("{name}.png")), picture).ok()?;
        }
    }
    // one file with many names: what is written into it stands under every name at once
    let one = ours.join("wish.js");
    write(&one, "").ok()?;
    for k in 1..=MANY {
        let name = ours.join(format!("n-{k}.js"));
        if !name.exists() {
            fs::hard_link(&one, &name).ok()?;
        }
    }
    for w in WORDS {
        for k in 1..=EACH {
            let file = ours.join(format!("say-{w}-{k}.js"));
            put(&file, b"1;").ok()?;
            unread(&file).ok()?;
        }
    }
    Some(())
}
/// in place, never a new file: all its other names are this very file
fn write(file: &Path, text: &str) -> std::io::Result<()> {
    let mut all = text.as_bytes().to_vec();
    all.resize(LONG, b' ');
    OpenOptions::new().write(true).create(true).truncate(false).open(file)?.write_all(&all)
}

/// in which order the script reads the files of a word. Both sides know it, nobody else does: it is another one at every start
#[derive(Clone, Copy, PartialEq, Debug)]
struct Order {
    first: usize,
    step: usize,
}
const ORDER: &str = "ORDER = [0, 1]";
impl Order {
    fn new() -> Order {
        let n = SystemTime::now().duration_since(UNIX_EPOCH).map_or(7, |d| d.as_nanos() as usize / 1000);
        // (never the next one or the one before: that is how others go through a folder)
        Order { first: n % EACH, step: 7 + n / EACH % (EACH - 14) }
    }
    fn into(self, script: &str) -> String {
        script.replace(ORDER, &format!("ORDER = [{}, {}]", self.first, self.step))
    }
    /// the one that stands in the script
    fn of(script: &str) -> Option<Order> {
        let (first, step) = script.split_once("ORDER = [")?.1.split_once(']')?.0.split_once(", ")?;
        Some(Order { first: first.parse().ok()?, step: step.parse().ok()? })
    }
    /// the file for a word that is said for the n-th time (1, 2, 3...)
    fn file(self, n: usize) -> usize {
        1 + (self.first + n * self.step) % EACH
    }
}

/// for the tests: the file the script reads when it says a word for the n-th time
#[cfg(debug_assertions)]
pub fn said_as(to: &Path, word: &str, n: usize) -> PathBuf {
    to.join(format!("haven/say-{word}-{}.js", Line::new(to).order.file(n)))
}
pub struct Line {
    ours: PathBuf,
    order: Order,
    /// how often each word was said
    said: [usize; WORDS.len()],
    /// somebody else reads our files: until then nothing counts, and nothing is touched
    noise: Option<Instant>,
    /// how often that happened. After the third time the launcher does not listen any more
    noises: u32,
    next: u64,
    /// the two things the script is told: what to open, and the chat
    wish: String,
    chat: String,
}
impl Line {
    pub fn new(to: &Path) -> Line {
        let ours = to.join("haven");
        let order = fs::read_to_string(ours.join("haven.js")).ok().and_then(|s| Order::of(&s)).unwrap_or_else(Order::new);
        Line { ours, order, said: [0; WORDS.len()], noise: None, noises: 0, next: SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_millis() as u64), wish: String::new(), chat: String::new() }
    }
    /// {world}, {realm} or {friend}: the script reads it within a third of a second
    pub fn send(&mut self, wish: &Value) -> bool {
        self.next += 1;
        let mut m = wish.clone();
        m["n"] = self.next.into();
        m["at"] = (SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)).into();
        self.wish = format!("window.HaveN&&HaveN.told({m});");
        self.tell()
    }
    /// what is written on the menu's right side
    pub fn chat(&mut self, now: &Value) -> bool {
        self.chat = format!("window.HaveN&&HaveN.chat({now});");
        self.tell()
    }
    fn tell(&self) -> bool {
        // (should both ever be too long for one file, the world matters more)
        let both = format!("{}{}", self.wish, self.chat);
        write(&self.ours.join("wish.js"), if both.len() < LONG { &both } else { &self.wish }).is_ok()
    }
    /// what was asked for is done: a page that opens anew must not do it once more
    pub fn clear(&mut self) {
        self.wish.clear();
        self.tell();
    }
    /// what the script said since the last time. `few`: only the words that count while the player is in a world, so that it costs next to nothing
    pub fn heard(&mut self, few: bool, now: Instant) -> Vec<&'static str> {
        if self.noises > 2 {
            return vec![];
        }
        if let Some(until) = self.noise {
            if now < until {
                return vec![];
            }
            self.noise = None;
            for w in 0..WORDS.len() {
                (1..=EACH).map(|k| self.file(w, k)).filter(|f| was_read(f)).for_each(|f| { let _ = unread(&f); });
            }
            return vec![];
        }
        let mut all = vec![];
        for (w, word) in WORDS.into_iter().enumerate().filter(|(_, w)| !few || ["back", "open", "ready", "chat", "here"].contains(w)) {
            let read: Vec<usize> = (1..=EACH).filter(|k| was_read(&self.file(w, *k))).collect();
            if read.is_empty() {
                continue;
            }
            // (one may have been missed)
            let mut n = self.said[w];
            let mut left = read.len();
            for next in self.said[w] + 1..=self.said[w] + 3 + read.len() {
                if read.contains(&self.order.file(next)) && left > 0 {
                    (n, left) = (next, left - 1);
                }
            }
            // (a page that opened anew begins from the start, and says so first of all)
            let anew = word == "here" && read == [self.order.file(1)];
            if left > 0 && !anew || read.len() > 6 {
                self.noises += 1;
                self.noise = Some(now + Duration::from_secs(20 << self.noises));
                return vec![];
            }
            all.push((w, if anew { 1 } else { n }, read));
        }
        if all.iter().any(|(w, n, _)| WORDS[*w] == "here" && *n == 1) {
            self.said = [0; WORDS.len()];
        }
        let mut words = vec![];
        for (w, n, read) in all {
            self.said[w] = n;
            for k in read {
                let _ = unread(&self.file(w, k));
                words.push(WORDS[w]);
            }
        }
        words
    }
    fn file(&self, w: usize, k: usize) -> PathBuf {
        self.ours.join(format!("say-{}-{k}.js", WORDS[w]))
    }
    /// somebody else reads our files
    pub fn is_noisy(&self) -> bool {
        self.noise.is_some() || self.noises > 2
    }
}

/// whatever goes wrong: our window comes to the front a few times in a row at most, and then never again in this start
#[derive(Default)]
pub struct Brake(Vec<Instant>);
impl Brake {
    const MOST: usize = 4;
    /// it wants to come up. false: no more
    pub fn may(&mut self, now: Instant) -> bool {
        self.0.retain(|t| now.duration_since(*t) < Duration::from_secs(15));
        self.0.push(now);
        self.0.len() <= Self::MOST
    }
}

// ------------------------------------------------------------------ what happens when
#[derive(PartialEq, Debug)]
pub enum Do {
    /// our menu stands over the game
    Menu,
    /// the script is told to open what the player picked
    Send,
    /// the loading screen
    Load,
    Far(u8, &'static str),
    /// the player sees the game. true: they are where they wanted to be
    Lift(bool),
    /// the script never answered: from now on the old way
    Quiet,
}
#[derive(PartialEq, Clone, Copy, Debug)]
enum At {
    Menu,
    /// a world was picked, and is on its way
    Going,
    /// in a world, or in Minecraft's own menu
    Away,
}
/// the player's way through a start with our menu: the menu, the loading screen, the world, and back. Only times and words go in here
pub struct Way {
    at: At,
    up: Option<Instant>,
    /// Minecraft's own menu could be there since then
    menu: Option<Instant>,
    ready: bool,
    picked: Instant,
    sent: Option<Instant>,
    heard: bool,
    opened: bool,
    own: bool,
    /// not a world: a page of the menu
    page: bool,
    end: Option<Instant>,
    arrived: bool,
    /// Minecraft's own loading screen: ours goes as soon as the script opens the world
    short: bool,
}
const S: fn(u64) -> Duration = Duration::from_secs;
/// from Minecraft's own menu to the script's first word
const ANSWER: Duration = Duration::from_secs(25);
/// from the wish to "I read it"
const HEAR: Duration = Duration::from_secs(8);
/// from the wish to the first sign of the world. After that Minecraft's own page has something to say to the player
const OPEN: Duration = Duration::from_secs(25);
const LONGEST: Duration = Duration::from_secs(120);

impl Way {
    pub fn new(now: Instant, short: bool) -> Way {
        Way { at: At::Menu, up: None, menu: None, ready: false, picked: now, sent: None, heard: false, opened: false, own: true, page: false, end: None, arrived: false, short }
    }
    /// Minecraft's menu is there, and our script in it
    pub fn is_ready(&self) -> bool {
        self.ready
    }
    /// a start straight into a world: the player is on their way there already, and our menu comes when they leave it
    pub fn back(now: Instant, short: bool) -> Way {
        Way { ready: true, ..Way::new(now, short) }
    }
    pub fn covers(&self) -> bool {
        self.at != At::Away
    }
    /// `own`: one of the player's own worlds; else a realm or a friend's
    pub fn pick(&mut self, own: bool, now: Instant) -> Vec<Do> {
        if self.at == At::Going {
            return vec![];
        }
        (self.at, self.picked, self.sent, self.heard, self.opened, self.own, self.arrived) = (At::Going, now, None, false, false, own, false);
        (self.end, self.page) = (None, false);
        vec![Do::Load, if self.ready { Do::Far(50, "Opening your world...") } else { Do::Far(20, "Opening Minecraft...") }]
    }
    /// a page of the menu: the player is there as soon as the script has opened it
    pub fn page(&mut self, now: Instant) -> Vec<Do> {
        if self.at == At::Going {
            return vec![];
        }
        self.pick(false, now);
        self.page = true;
        vec![Do::Load, if self.ready { Do::Far(60, "Opening...") } else { Do::Far(20, "Opening Minecraft...") }]
    }
    /// in a world, and not only in Minecraft's own menu
    pub fn is_in(&self) -> bool {
        self.at == At::Away && self.arrived
    }
    /// the player wants Minecraft's own menu
    pub fn leave(&mut self) -> Vec<Do> {
        self.at = At::Away;
        vec![Do::Lift(true)]
    }
    pub fn word(&mut self, w: &str, now: Instant) -> Vec<Do> {
        match w {
            "ready" => {
                self.ready = true;
                // (a page that opened anew after a world: the player is back in the menu)
                if self.at == At::Away && self.arrived { self.home() } else { vec![] }
            }
            "back" => { self.ready = true; if self.at == At::Away || self.opened { self.home() } else { vec![] } }
            "open" | "chat" => { self.ready = true; self.home() }
            "heard" => { self.heard = true; vec![] }
            "yes" if self.at == At::Going && self.page => self.leave(),
            "yes" if self.at == At::Going && self.short => self.lift(true),
            "yes" if self.at == At::Going => { self.heard = true; vec![Do::Far(65, "Opening your world...")] }
            "no" if self.at == At::Going => self.lift(false),
            "in" if self.at == At::Going => { self.see(now); vec![Do::Far(85, "Building the world...")] }
            _ => vec![],
        }
    }
    fn home(&mut self) -> Vec<Do> {
        // (it stands there already)
        if self.at == At::Menu {
            return vec![];
        }
        (self.at, self.opened, self.arrived, self.end) = (At::Menu, false, false, None);
        vec![Do::Menu]
    }
    /// the world is on its way: nothing but time can go wrong now
    fn see(&mut self, now: Instant) {
        if !self.opened {
            self.opened = true;
            // (of a world on another Mac the game writes no line when the player stands in it)
            self.end = Some(now + if self.own { LONGEST } else { S(7) });
        }
    }
    fn lift(&mut self, there: bool) -> Vec<Do> {
        self.at = At::Away;
        self.arrived = there;
        vec![Do::Lift(there)]
    }
    /// a line of the game's log
    pub fn line(&mut self, l: &str, now: Instant) -> Vec<Do> {
        if l.contains("BOM_GAME_HOST_STARTED") && self.up.is_none() {
            self.up = Some(now);
            return if self.at == At::Going { vec![Do::Far(30, "Opening Minecraft...")] } else { vec![] };
        }
        if l.contains("Signing into signaling service") && self.menu.is_none() {
            self.menu = Some(now);
        }
        if self.at != At::Going {
            // (a world that was opened in Minecraft's own menu: leaving it leads back to ours, too)
            if self.at == At::Away && l.contains("Opening level") { self.arrived = true; }
            return vec![];
        }
        if l.contains("BOM_XBOX_SIGN_IN_RESULT") {
            return vec![Do::Far(42, "Signing you in...")];
        }
        if l.contains("Opening level") && (l.contains("minecraftWorlds") && self.own || l.contains("blob_cache") && !self.own) {
            self.see(now);
            return vec![Do::Far(80, "Building the world...")];
        }
        if self.own && self.opened && l.contains("Player connected:") {
            return vec![Do::Far(90, "Almost there...")];
        }
        if self.own && self.opened && l.contains("Player Spawned:") {
            self.end = Some(now + Duration::from_millis(500));
            return vec![Do::Far(100, "Here we go!")];
        }
        vec![]
    }
    /// asked a few times a second
    pub fn tick(&mut self, now: Instant) -> Vec<Do> {
        if self.at != At::Going {
            return vec![];
        }
        if self.end.is_some_and(|e| now >= e) {
            return self.lift(true);
        }
        match (self.sent, self.ready) {
            (None, true) => {
                self.sent = Some(now);
                vec![Do::Send]
            }
            // (Minecraft's menu is there, but not our script)
            (None, false) if self.menu.is_some_and(|m| now >= m.max(self.picked) + ANSWER) => [vec![Do::Quiet], self.lift(false)].concat_(),
            (None, false) if self.up.is_some_and(|u| now >= u.max(self.picked) + LONGEST) => self.lift(false),
            (Some(s), _) if !self.heard && now >= s + HEAR => [vec![Do::Quiet], self.lift(false)].concat_(),
            (Some(s), _) if !self.opened && now >= s + OPEN => self.lift(false),
            _ => vec![],
        }
    }
}
trait Joined {
    fn concat_(self) -> Vec<Do>;
}
impl Joined for [Vec<Do>; 2] {
    fn concat_(self) -> Vec<Do> {
        self.into_iter().flatten().collect()
    }
}

/// a start straight into a world, before our menu was there once: is the player back in the menu now, or do they ask for ours?
#[derive(Default)]
pub struct Gone(bool);
impl Gone {
    pub fn word(&mut self, w: &str) -> bool {
        match w {
            "in" => self.0 = true,
            "back" | "open" | "chat" => return true,
            // (a page that opened anew after the world)
            "ready" => return self.0,
            _ => {}
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const UP: &str = "BOM_GAME_HOST_STARTED pid=1";
    const MENU: &str = "NO LOG FILE! - Signing into signaling service using JsonRpc";
    const OPENING: &str = "Opening level 'C:/users/x/minecraftWorlds/Xul=/db'";
    fn lifted(d: &[Do]) -> Option<bool> {
        d.iter().find_map(|d| if let Do::Lift(b) = d { Some(*b) } else { None })
    }
    #[test]
    fn picked_before_the_game_is_there_and_back_again() {
        let t = Instant::now();
        let mut w = Way::new(t, false);
        assert!(w.covers() && w.tick(t + S(500)).is_empty(), "the menu waits as long as the player likes");
        assert_eq!(w.pick(true, t + S(2))[0], Do::Load);
        assert!(w.pick(true, t + S(2)).is_empty(), "one at a time");
        w.line(UP, t + S(8));
        w.line(MENU, t + S(20));
        assert!(w.tick(t + S(21)).is_empty(), "nothing is sent to a script that is not there");
        w.word("ready", t + S(22));
        assert_eq!(w.tick(t + S(22)), [Do::Send]);
        assert!(w.tick(t + S(23)).is_empty(), "sent once");
        w.word("heard", t + S(23));
        w.word("yes", t + S(24));
        w.line(OPENING, t + S(25));
        assert!(w.tick(t + S(60)).is_empty(), "a big world may take its time");
        w.line("Player Spawned: x", t + S(61));
        assert_eq!(lifted(&w.tick(t + S(62))), Some(true));
        assert!(!w.covers());
        assert_eq!(w.word("back", t + S(900)), [Do::Menu]);
        // the second world in the same start: no waiting for the game
        w.pick(true, t + S(910));
        assert_eq!(w.tick(t + S(910)), [Do::Send]);
    }
    #[test]
    fn a_quiet_script_never_keeps_the_player_waiting() {
        let t = Instant::now();
        let mut w = Way::new(t, false);
        w.line(UP, t);
        w.line(MENU, t + S(10));
        w.pick(true, t + S(60));
        assert!(w.tick(t + S(84)).is_empty(), "counted from the click");
        assert_eq!(w.tick(t + S(85)), [Do::Quiet, Do::Lift(false)]);
        let mut w = Way::new(t, false);
        w.line(UP, t);
        w.word("ready", t + S(10));
        w.pick(false, t + S(11));
        w.tick(t + S(11));
        assert_eq!(w.tick(t + S(19)), [Do::Quiet, Do::Lift(false)]);
    }
    #[test]
    fn a_realm_and_what_minecraft_has_to_say() {
        let t = Instant::now();
        let start = || { let mut w = Way::new(t, false); w.line(UP, t); w.word("ready", t + S(9)); w.pick(false, t + S(10)); w.tick(t + S(10)); w.word("yes", t + S(11)); w };
        let mut w = start();
        w.line("Opening level 'C:/x/minecraftpe/blob_cache'", t + S(14));
        assert!(w.tick(t + S(20)).is_empty());
        assert_eq!(lifted(&w.tick(t + S(21))), Some(true));
        let mut w = start(); // (it is closed: the game's own page says so)
        assert_eq!(w.tick(t + S(35)), [Do::Lift(false)]);
        let mut w = start();
        assert_eq!(w.word("no", t + S(12)), [Do::Lift(false)]);
        assert_eq!(w.word("open", t + S(40)), [Do::Menu]);
    }
    #[test]
    fn with_minecrafts_own_loading_screen() {
        let t = Instant::now();
        let mut w = Way::new(t, true);
        w.word("ready", t);
        assert!(w.is_ready());
        w.pick(true, t);
        assert_eq!(w.tick(t), [Do::Send]);
        assert_eq!(w.word("yes", t), [Do::Lift(true)]);
        assert_eq!(w.word("back", t + S(50)), [Do::Menu]);
    }
    #[test]
    fn straight_into_a_world_and_back_to_our_menu() {
        let mut g = Gone::default();
        assert!(!["here", "ready", "in", "yes"].iter().any(|w| g.word(w)), "on the way there and in the world nothing comes up");
        assert!(g.word("back"));
        let mut g = Gone::default();
        g.word("in");
        assert!(g.word("ready"), "the same for a page that opened anew");
        assert!(Gone::default().word("open"));
        let t = Instant::now();
        let mut w = Way::back(t, false);
        assert!(w.covers() && w.is_ready());
        w.pick(true, t);
        assert_eq!(w.tick(t), [Do::Send], "the next world opens at once");
    }
    #[test]
    fn never_again_and_again_to_the_front() {
        let t = Instant::now();
        let mut w = Way::new(t, false);
        assert!(["back", "open", "chat", "ready", "open"].iter().all(|x| w.word(x, t).is_empty()), "it stands there already");
        // (whatever sends it away and calls it back: a few times, then no more)
        let (mut b, mut up) = (Brake::default(), 0);
        for k in 0..500u64 { if b.may(t + Duration::from_millis(k * 21)) { up += 1; } }
        assert_eq!(up, 4);
        let mut b = Brake::default();
        assert!((0..50).all(|k| b.may(t + S(k * 8))), "somebody who goes in and out of worlds all the time");
    }
    #[test]
    fn a_page_from_our_menu() {
        let t = Instant::now();
        let mut w = Way::new(t, false);
        assert_eq!(w.page(t)[0], Do::Load);
        assert!(w.page(t).is_empty() && w.pick(true, t).is_empty(), "one at a time");
        w.line(UP, t + S(5));
        w.word("ready", t + S(9));
        assert_eq!(w.tick(t + S(9)), [Do::Send], "it waits for the game like a world does");
        assert_eq!(w.word("yes", t + S(10)), [Do::Lift(true)]);
        assert!(!w.is_in(), "that is the menu, not a world");
        assert!(w.word("ready", t + S(11)).is_empty() && w.tick(t + S(90)).is_empty());
        assert_eq!(w.word("open", t + S(95)), [Do::Menu]);
        w.pick(true, t + S(96));
        assert_eq!(w.tick(t + S(96)), [Do::Send]);
        assert_eq!(w.word("yes", t + S(97)), [Do::Far(65, "Opening your world...")], "the next pick is a world again");
    }
    #[test]
    fn a_world_from_minecrafts_own_menu() {
        let t = Instant::now();
        let mut w = Way::new(t, false);
        w.line(UP, t);
        w.word("ready", t);
        assert_eq!(w.leave(), [Do::Lift(true)]);
        assert!(w.word("ready", t).is_empty(), "its own menu stays");
        w.line(OPENING, t + S(30));
        assert_eq!(w.word("back", t + S(60)), [Do::Menu]);
    }
    #[test]
    fn the_look_of_the_page() {
        let h = "0123456789abcdef0123";
        let css = format!("a{{b:url(/hbui/assets/pressable_primary_default-{h}.png);c:#3c8527;d:url(/hbui/assets/other_thing-{h}.png);e:url(/hbui/assets/background-main-{h}.png)}}");
        assert_eq!(style(&css), format!("a{{b:url(/hbui/haven/skin/pressable_primary_default.png);c:#557f45;d:url(/hbui/assets/other_thing-{h}.png);e:url(/hbui/haven/back.jpg)}}"));
        assert!(page("<html><head><script src=\"/hbui/index-1.js\"></script></head></html>").unwrap().contains("haven.js"));
        assert!(page("<html><head></head></html>").is_none(), "another page than the one we know stays as it is");
        assert!(SKIN.len() > 50 && ICONS.len() > 35);
        assert_eq!(version("a;x={isBetaBuild:!1,currentGameVersion:(e=>{const[t=0]=e.split(\".\");return{major:t}})(\"1.26.71.1\"),b:2}"), "1.26.71.1");
        assert_eq!(version("nothing of the kind"), "");
        assert!(PAGES_STYLE.contains("font-size:1.826vh") && !PAGES_STYLE.contains("16u"), "every measure is a part of the window's height");
    }
    /// both ways of talking, with real files, as the game would read them
    #[test]
    fn the_line_between_them() {
        let p = std::env::temp_dir().join(format!("haven-menu-{}", std::process::id()));
        let game = p.join("game");
        fs::create_dir_all(game.join(PAGE)).unwrap();
        fs::write(game.join(PAGE).join("index.html"), "<head><script src=\"/hbui/index-1.js\"></script></head>").unwrap();
        fs::write(game.join(PAGE).join("index-1.css"), "a{color:#3c8527}").unwrap();
        fs::create_dir_all(game.join(PAGE).join("assets")).unwrap();
        fs::write(game.join(PAGE).join("assets/animation-0123.gif"), "theirs").unwrap();
        let to = p.join("menu");
        let since = Instant::now();
        ready(&game, &to).unwrap();
        println!("made in {:?}", since.elapsed());
        let since = Instant::now();
        ready(&game, &to).unwrap();
        println!("again in {:?}", since.elapsed());
        assert_eq!(fs::read_to_string(to.join("index-1.css")).unwrap(), "a{color:#557f45}");
        assert_eq!(fs::read(to.join("assets/animation-0123.gif")).unwrap(), WAIT, "the nine squares, under the name the page asks for");
        let mut line = Line::new(&to);
        let (order, now) = (line.order, Instant::now());
        assert_eq!(Order::of(&fs::read_to_string(to.join("haven/haven.js")).unwrap()), Some(order), "both sides have the same order");
        // the script: the n-th time it says a word
        let says = |w: &str, n: usize| { fs::read(to.join(format!("haven/say-{w}-{}.js", order.file(n)))).unwrap(); };
        assert!(line.heard(false, now).is_empty());
        assert!(line.send(&serde_json::json!({ "world": "Xul3=" })));
        let told = fs::read_to_string(to.join("haven/n-3777.js")).unwrap();
        assert!(told.contains("Xul3=") && told.len() == LONG);
        for n in 1..=200 {
            says("heard", n);
            assert_eq!(line.heard(false, now), ["heard"], "time {n}");
            assert!(line.heard(false, now).is_empty(), "every word once");
        }
        says("open", 1); says("open", 2);
        assert_eq!(line.heard(false, now), ["open", "open"], "twice in a row");
        says("open", 4);
        assert_eq!(line.heard(false, now), ["open"], "one was missed");
        // a page that opened anew begins from the start
        says("here", 1); says("ready", 1);
        assert_eq!(line.heard(false, now), ["ready", "here"]);
        says("open", 1); says("heard", 1);
        assert_eq!(line.heard(false, now), ["heard", "open"]);
        line.clear();
        assert!(fs::read_to_string(to.join("haven/n-12.js")).unwrap().trim().is_empty());
        let since = Instant::now();
        line.heard(false, now);
        println!("listened in {:?}", since.elapsed());
        let since = Instant::now();
        line.heard(true, now);
        println!("in a world in {:?}", since.elapsed());

        // Spotlight, or whoever goes through the whole folder, some files at a time and again and again (31 December 2026): hardly a word
        // comes of it, and after the third time nothing is even set back any more, so that nobody has a reason to read it again
        let (mut words, mut t) = (0, now);
        for _ in 0..4 {
            for w in WORDS {
                for k in 1..=EACH {
                    fs::read(to.join(format!("haven/say-{w}-{k}.js"))).unwrap();
                    if k % 12 == 0 { t += Duration::from_millis(250); words += line.heard(false, t).len(); }
                }
            }
            t += Duration::from_secs(200);
            words += line.heard(false, t).len();
        }
        assert!(words <= 3, "{words} false words");
        assert!(line.is_noisy() && line.noises == 3, "it does not listen any more: {}", line.noises);
        assert!(was_read(&to.join("haven/say-open-5.js")), "and it leaves them alone");
        let _ = fs::remove_dir_all(&p);
    }
    /// the real Minecraft's page: cargo test real_page -- --ignored --nocapture
    #[test]
    #[ignore = "needs Minecraft"]
    fn real_page() {
        let games = std::env::var_os("HOME").map(PathBuf::from).unwrap().join("Library/Application Support/BedrockOnMacOS/games/release");
        for g in fs::read_dir(games).unwrap().flatten().filter(|g| g.path().join(PAGE).is_dir()) {
            let to = std::env::temp_dir().join(format!("haven-page-{}", std::process::id()));
            println!("{:?} {:?}", g.file_name(), ready(&g.path(), &to));
            let all: String = fs::read_dir(&to).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "css")).map(|e| fs::read_to_string(e.path()).unwrap()).collect();
            println!("{} of our pictures in use, {} left of theirs, back {}", all.matches("/hbui/haven/skin/").count(), all.matches("/hbui/assets/pressable").count(), all.matches("haven/back.jpg").count());
            let _ = fs::remove_dir_all(&to);
        }
        // (HAVEN_KEEP=game folder:target: leaves one there, to look at it)
        if let Some((game, to)) = std::env::var("HAVEN_KEEP").ok().as_deref().and_then(|v| v.split_once(':')) {
            ready(Path::new(game), Path::new(to)).unwrap();
        }
    }
}
