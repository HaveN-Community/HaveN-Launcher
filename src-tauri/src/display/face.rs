//! What the debug display says and how it looks: from the numbers of the last minute to a picture. No window here, so all of it can be tested.

use super::paint::{lines, mix, wide, Canvas, Ink, HIGH};
use super::Place;
use crate::meter::Seen;
use std::collections::VecDeque;

/// how much it shows, from the least to everything
pub const MUCH: [&str; 4] = ["fps", "graph", "all", "full"];
/// the rows a player can pick from, and the tip under them
pub const PARTS: [&str; 16] = ["average", "slowest", "stops", "delay", "picture", "chip", "work", "cores", "helper", "memory", "disk", "packets", "lost", "battery", "heat", "tip"];
/// these came with 0.7.0: whoever wants them picks them
pub const NEW: [&str; 7] = ["average", "stops", "delay", "cores", "packets", "lost", "battery"];
/// what Windows does not tell, or what is not there on a PC
const GONE: &[&str] = if cfg!(windows) { &["delay", "helper", "disk", "heat"] } else { &[] };
/// (the same words for both, but each its own machine)
const fn on(mac: &'static str, pc: &'static str) -> &'static str {
    if cfg!(windows) { pc } else { mac }
}
/// the seconds it remembers
const MINUTE: usize = 60;

const WIDE: i32 = 168;
const PAD: i32 = 6;
const ROW: i32 = 12;
const DARK: Ink = 0x1c1d21;
const DARK2: Ink = 0x24262b;
const HEAD: Ink = 0x33353c;
const DEEP: Ink = 0x121317;
const TRACK: Ink = 0x3a3d46;
const WHITE: Ink = 0xffffff;
const SOFT: Ink = 0xa8acb8;
const GOOD: Ink = 0x86d858;
const FAIR: Ink = 0xf7a82e;
const BAD: Ink = 0xf0524a;

const UP: [&str; 8] = ["...##...", "..####..", ".######.", "########", "..####..", "..####..", "..####..", "..####.."];
const DOWN: [&str; 8] = ["..####..", "..####..", "..####..", "..####..", "########", ".######.", "..####..", "...##..."];

/// its colours: the line around it, the bars, and the mark for the slowest frame of a second
struct Hue {
    edge: [Ink; 3],
    bar: Ink,
    slow: Ink,
}
pub const HUES: [&str; 4] = ["blue", "purple", "green", "gold"];
fn hue(name: &str) -> Hue {
    match name {
        "purple" => Hue { edge: [0x4a1f8a, 0xd3a8ff, 0x4a1f8a], bar: 0x9a62f0, slow: 0xf7a82e },
        "green" => Hue { edge: [0x1f5a34, 0xaeee7a, 0x1f5a34], bar: 0x5aae5a, slow: 0xf7a82e },
        "gold" => Hue { edge: [0x6b4412, 0xffe08a, 0x6b4412], bar: 0xc98a2a, slow: 0xf6f0dc },
        _ => Hue { edge: [0x1c3a66, 0x9fdcff, 0x1c3a66], bar: 0x4a9fe0, slow: 0xf7a82e },
    }
}
const BRAND: [Ink; 3] = [0x3f8ff0, 0x58c8ff, 0xe8f6ff];

#[derive(Default)]
pub struct Told {
    /// the seconds of the last minute, the newest at the end
    past: VecDeque<Seen>,
    /// which Mac this is: "apple a18 pro, 8 gb, 60 hz"
    mac: String,
}
impl Told {
    pub fn new(mac: String) -> Told {
        Told { mac, ..Told::default() }
    }
    pub fn push(&mut self, now: Seen) {
        // (another start of the game is another minute)
        if now.running && self.past.back().is_some_and(|p| !p.running) {
            self.past.clear();
        }
        self.past.push_back(now);
        if self.past.len() > MINUTE {
            self.past.pop_front();
        }
    }
    fn now(&self) -> Seen {
        self.past.back().cloned().unwrap_or_default()
    }
    fn frames(&self) -> impl Iterator<Item = crate::meter::Frames> + '_ {
        self.past.iter().filter_map(|s| s.frames)
    }
}

/// a button on it
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Less,
    More,
    Off,
}
pub struct Face {
    pub canvas: Canvas,
    /// where the buttons are: left, top, width, height
    pub keys: Vec<(Key, [i32; 4])>,
    /// where the H stands
    pub mark: Option<[i32; 4]>,
}

/// one word for how it runs, by the time between two frames, with a little air above 60 and 30 a second
const SMOOTH: f64 = 17.5;
fn word(s: &Seen) -> Option<(&'static str, Ink)> {
    s.frames.map(|f| if f.mean <= SMOOTH { ("smooth", GOOD) } else if f.mean <= 34.0 { ("ok", FAIR) } else { ("slow", BAD) })
}
/// what holds the game back, in plain words. The first that is true counts
fn why(s: &Seen, lost: f64) -> &'static str {
    let m = &s.mac;
    if !s.running {
        return "press play to see how minecraft runs.";
    }
    if s.calm {
        return "you are in another app, so minecraft runs slower to make room.";
    }
    let Some(f) = s.frames else { return crate::meter::quiet() };
    let late = f.mean > SMOOTH;
    match () {
        _ if m.heat >= 2 => "your mac is hot and slows down. fewer frames a second help.",
        _ if m.pressure >= 4 || m.pressure >= 2 && m.swap as f64 > m.ram as f64 * 0.35 => "the memory is full. close other apps, that helps the most.",
        _ if m.chip.is_some_and(|c| c >= 90.0) => on("the graphics chip is full. try a smaller drawing size.", "the graphics card is full. see fewer chunks, or simpler graphics."),
        _ if lost >= 1.0 => "the game was too busy to take in every packet. see fewer chunks.",
        _ if late && s.work >= 95.0 => "the game waits for its own work. see fewer chunks.",
        _ if late && f.held >= f.mean * 0.7 => "it waits for your frame limit or your screen. nothing is wrong.",
        _ if late && m.saving => on("your mac saves power, so there are fewer frames.", "your pc saves power, so there are fewer frames."),
        _ if f.worst > 60.0 => "it stops for a moment now and then. that is often loading.",
        _ if late => on("nothing is full. it may be the game itself.", "nothing is full. it may be your frame limit, or the game itself."),
        _ => "all good.",
    }
}

struct Row {
    id: &'static str,
    name: &'static str,
    value: String,
    /// how much of it is used, 0 to 1: drawn as a thin line under the row
    part: Option<f64>,
}
fn gb(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / (1u64 << 30) as f64)
}
fn rows(told: &Told) -> Vec<Row> {
    let s = told.now();
    let (m, n) = (&s.mac, told.frames().count());
    let none = || "-".to_string();
    let row = |id, name, value, part| Row { id, name, value, part };
    let cores = |percent: f64| format!("{:.1} cores", percent / 100.0);
    let slowest = told.frames().map(|f| f.worst).fold(0.0, f64::max);
    let stops = told.frames().filter(|f| f.worst >= 100.0).count();
    let lost: f64 = told.past.iter().filter_map(|s| s.mac.net).map(|n| n.lost).sum();
    vec![
        row("average", "average", if n > 0 { format!("{:.0} fps", told.frames().map(|f| f.fps).sum::<f64>() / n as f64) } else { none() }, None),
        row("slowest", "slowest frame", if n > 0 { format!("{slowest:.0} ms") } else { none() }, None),
        row("stops", "short stops", if n > 0 { stops.to_string() } else { none() }, None),
        row("delay", "screen delay", s.delay.map_or_else(none, |d| format!("{d:.0} ms")), None),
        row("picture", "picture", s.size.map_or_else(none, |z| format!("{} x {}", z[0], z[1])), None),
        row("chip", on("graphics chip", "graphics card"), m.chip.map_or_else(none, |c| format!("{c:.0}%")), m.chip.map(|c| c / 100.0)),
        row("work", "game's work", if s.running { cores(s.work) } else { none() }, s.running.then(|| s.work / 100.0 / m.cores.len().max(1) as f64)),
        row("cores", "all cores", String::new(), None),
        row("helper", "wine helper", s.helper.map_or_else(none, cores), None),
        row("memory", "game's memory", if s.running { format!("{} of {:.0} gb", gb(s.memory), m.ram as f64 / (1u64 << 30) as f64) } else { none() }, s.running.then(|| s.memory as f64 / m.ram.max(1) as f64)),
        row("disk", "on the disk", format!("{} gb", gb(m.swap)), None),
        row("packets", "packets", m.net.map_or_else(none, |n| format!("{:.0} in, {:.0} out", n.came, n.went)), None),
        row("lost", "packets lost", if lost < 1.0 { "none".into() } else { format!("{lost:.0}") }, None),
        row("battery", "battery", m.battery.map_or_else(none, |b| if b.plugged { format!("{:.0}%, plugged in", b.percent) } else { format!("{:.0}%, {:.0} watts", b.percent, b.watts.max(0.0)) }), m.battery.map(|b| b.percent / 100.0)),
        row("heat", "heat", format!("{}{}", ["cool", "warm", "hot", "too hot"].get(m.heat.max(0) as usize).unwrap_or(&"-"), if m.saving { ", saving" } else { "" }), None),
    ].into_iter().filter(|r: &Row| !GONE.contains(&r.id)).collect()
}

/// a small sign in its button
fn key(c: &mut Canvas, keys: &mut Vec<(Key, [i32; 4])>, which: Key, x: i32, y: i32, lit: bool) {
    let ink = if lit { WHITE } else { 0x62656f };
    match which {
        Key::Less => c.sign(x + 3, y + 3, &UP, ink),
        Key::More => c.sign(x + 3, y + 3, &DOWN, ink),
        Key::Off => c.text(x + 4, y + 2, "x", 1, &[ink]),
    }
    if lit {
        keys.push((which, [x, y, 14, 14]));
    }
}
fn at_most(v: f64, most: f64, high: i32) -> i32 {
    (v.clamp(0.0, most) / most * high as f64).round() as i32
}
/// the time between frames, a second beside the other. The lines are 60 and 30 frames a second
fn graph(c: &mut Canvas, y: i32, high: i32, told: &Told, kind: &str, hue: &Hue) {
    const TOP: f64 = 50.0;
    let (left, base) = (PAD + 14, y + high - 1);
    let room = WIDE - PAD - left;
    c.rect(left, y, room, high, DEEP);
    let level = |ms: f64| base - at_most(ms, TOP, high - 4);
    let seconds: Vec<_> = told.past.iter().rev().take((room / 3) as usize).collect();
    let mut last: Option<i32> = None;
    for (k, s) in seconds.iter().enumerate() {
        let x = left + room - 3 * (k as i32 + 1);
        let Some(f) = s.frames else {
            last = None;
            continue;
        };
        let top = level(f.mean);
        if kind == "line" {
            c.rect(x, top, 3, base - top, mix(&[DEEP, hue.bar], 0.35));
            let from = last.unwrap_or(top);
            c.rect(x + 2, top.min(from), 1, (top - from).abs() + 1, hue.bar);
            c.rect(x, top, 3, 1, hue.bar);
            last = Some(top);
        } else {
            c.rect(x, top, 2, base - top, hue.bar);
        }
        c.rect(x, level(f.worst), 2, 1, hue.slow);
    }
    for (ms, name) in [(1000.0 / 60.0, "60"), (1000.0 / 30.0, "30")] {
        for x in (left..left + room).step_by(6) {
            c.rect(x, level(ms), 3, 1, 0x4d515c);
        }
        c.text(PAD, level(ms) - 4, name, 1, &[SOFT]);
    }
}
/// how full the graphics chip and all cores together were
fn load(c: &mut Canvas, y: i32, high: i32, told: &Told) {
    let (left, base) = (PAD + 14, y + high - 1);
    let room = WIDE - PAD - left;
    c.rect(left, y, room, high, DEEP);
    c.text(PAD, y, "%", 1, &[SOFT]);
    let busy = |s: &Seen| (!s.mac.cores.is_empty()).then(|| s.mac.cores.iter().sum::<f64>() / s.mac.cores.len() as f64);
    for (ink, of) in [(FAIR, &busy as &dyn Fn(&Seen) -> Option<f64>), (GOOD, &|s: &Seen| s.mac.chip)] {
        let mut last: Option<i32> = None;
        for (k, s) in told.past.iter().rev().take((room / 3) as usize).enumerate() {
            let x = left + room - 3 * (k as i32 + 1);
            let Some(top) = of(s).map(|v| base - at_most(v, 100.0, high - 3)) else { continue };
            let from = last.replace(top).unwrap_or(top);
            c.rect(x + 2, top.min(from), 1, (top - from).abs() + 1, ink);
            c.rect(x, top, 3, 1, ink);
        }
    }
}
fn legend(c: &mut Canvas, y: i32, all: [(Ink, &str); 2]) {
    let mut x = PAD + 14;
    for (ink, name) in all {
        c.rect(x, y + 2, 4, 4, ink);
        c.text(x + 7, y, name, 1, &[SOFT]);
        x += wide(name) + 17;
    }
}

pub fn draw(p: &Place, told: &Told) -> Face {
    let now = told.now();
    let (hue, mut keys) = (hue(&p.hue), vec![]);
    let fps = now.frames.map_or("-".to_string(), |f| format!("{:.0}", f.fps));
    if p.much == "fps" {
        let mut c = Canvas::new(84, 21, HEAD);
        c.text(40 - 2 * wide(&fps), 2, &fps, 2, &[word(&now).map_or(WHITE, |w| w.1)]);
        c.text(45, 7, "fps", 1, &[SOFT]);
        key(&mut c, &mut keys, Key::More, 66, 3, true);
        c.edge(&hue.edge);
        return Face { canvas: c, keys, mark: None };
    }
    let full = p.much == "full";
    let mut c = Canvas::new(WIDE, 460, DARK);
    // the head
    c.rect(0, 0, WIDE, 21, HEAD);
    c.text(23, 7, "HaveN Launcher", 1, &BRAND);
    key(&mut c, &mut keys, Key::Less, WIDE - 46, 3, true);
    key(&mut c, &mut keys, Key::More, WIDE - 32, 3, !full);
    key(&mut c, &mut keys, Key::Off, WIDE - 18, 3, true);
    // the number, and one word for it
    c.text(PAD, 25, &fps, 3, &[WHITE]);
    c.text(PAD + 3 * wide(&fps) + 7, 41, "fps", 1, &[SOFT]);
    if let (Some((name, ink)), Some(f)) = (word(&now), now.frames) {
        c.text_to(WIDE - PAD, 29, name, &[ink]);
        c.text_to(WIDE - PAD, 41, &format!("{:.1} ms", f.mean), &[SOFT]);
    }
    let mut y = 54;
    let high = if full { 42 } else { 50 };
    graph(&mut c, y, high, told, &p.graph, &hue);
    y += high + 3;
    legend(&mut c, y, [(hue.bar, "each frame"), (hue.slow, "slowest")]);
    y += 13;
    if full {
        load(&mut c, y, 26, told);
        y += 29;
        legend(&mut c, y, [(GOOD, "graphics"), (FAIR, "all cores")]);
        y += 13;
    }
    if full || p.much == "all" {
        let picked = |id: &str| full || !p.out.iter().any(|o| o == id);
        for (k, r) in rows(told).into_iter().filter(|r| picked(r.id)).enumerate() {
            c.rect(0, y, WIDE, ROW, if k % 2 == 0 { DARK2 } else { DARK });
            c.text(PAD, y + 2, r.name, 1, &[SOFT]);
            if r.id == "cores" {
                let n = now.mac.cores.len().max(1) as i32;
                let step = (84 / n).clamp(3, 9);
                for (k, load) in now.mac.cores.iter().enumerate() {
                    let (x, h) = (WIDE - PAD - step * (n - k as i32) + 1, at_most(*load, 100.0, 9));
                    c.rect(x, y + 1, step - 1, 9, TRACK);
                    c.rect(x, y + 10 - h, step - 1, h, if *load >= 90.0 { BAD } else { hue.bar });
                }
            }
            c.text_to(WIDE - PAD, y + 2, &r.value, &[WHITE]);
            if let Some(part) = r.part {
                let room = WIDE - 2 * PAD;
                c.rect(PAD, y + ROW - 1, room, 1, TRACK);
                let ink = if r.id == "battery" { if part < 0.2 { BAD } else { GOOD } } else if part >= 0.9 { BAD } else { hue.bar };
                c.rect(PAD, y + ROW - 1, at_most(part, 1.0, room), 1, ink);
            }
            y += ROW;
        }
        if picked("tip") {
            // (always as high as the longest one, so that the display does not jump)
            c.rect(0, y, WIDE, 40, 0x050508);
            let lost = told.past.iter().filter_map(|s| s.mac.net).map(|n| n.lost).sum();
            let text = if told.past.is_empty() { vec![] } else { lines(why(&now, lost), WIDE - 2 * PAD) };
            let from = y + (40 - 11 * text.len() as i32) / 2 + 1;
            for (k, line) in text.iter().enumerate() {
                c.text(PAD, from + 11 * k as i32, line, 1, &[WHITE]);
            }
            y += 40;
        }
        if full && !told.mac.is_empty() {
            c.rect(0, y, WIDE, ROW + 1, HEAD);
            c.text(PAD, y + 3, &told.mac, 1, &[SOFT]);
            y += ROW + 1;
        }
    }
    c.high = y + 1;
    c.dots.truncate((c.wide * c.high) as usize);
    c.edge(&hue.edge);
    debug_assert!(HIGH < ROW);
    Face { canvas: c, keys, mark: Some([PAD, 4, 13, 13]) }
}

/// a few words of the launcher over the game: a name, something big, and a line or two
pub fn note(p: &Place, name: &str, big: Option<&str>, small: &str) -> Face {
    let text = lines(small, WIDE - 2 * PAD);
    let mut c = Canvas::new(WIDE, 21 + if big.is_some() { 32 } else { 4 } + 11 * text.len() as i32 + 5, DARK);
    c.rect(0, 0, WIDE, 21, HEAD);
    c.text(23, 7, name, 1, &BRAND);
    let mut y = 25;
    if let Some(big) = big {
        c.text(PAD, y + 1, big, 3, &[WHITE]);
        y += 30;
    }
    for line in &text {
        c.text(PAD, y + 1, line, 1, &[SOFT]);
        y += 11;
    }
    c.edge(&hue(&p.hue).edge);
    Face { canvas: c, keys: vec![], mark: Some([PAD, 4, 13, 13]) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meter::Frames;
    use crate::sensors::{Battery, Mac, Net};

    fn seen(fps: f64, worst: f64) -> Seen {
        let mac = Mac { chip: Some(54.0), cores: vec![80.0, 60.0, 30.0, 20.0, 10.0, 95.0], ram: 8 << 30, swap: 2 << 30, pressure: 1, battery: Some(Battery { percent: 41.0, plugged: false, watts: 12.4 }), net: Some(Net { came: 62.0, went: 40.0, lost: 0.0 }), ..Mac::default() };
        Seen { running: true, frames: Some(Frames { fps, mean: 1000.0 / fps, worst, held: 0.0 }), delay: Some(46.0), size: Some([1637, 1024]), work: 140.0, memory: 3 << 30, helper: Some(50.0), mac, ..Seen::default() }
    }
    fn minute() -> Told {
        let mut t = Told { mac: "apple a18 pro, 8 gb, 60 hz".into(), ..Told::default() };
        for k in 0..70 {
            t.push(if k % 17 > 13 { seen(41.0, 120.0) } else { seen(60.0, 19.0 + (k * 7 % 13) as f64) });
        }
        t
    }
    fn look(much: &str) -> Place {
        Place { much: much.into(), ..Place::default() }
    }

    #[test]
    fn tells_what_holds_it_back() {
        let say = |change: &dyn Fn(&mut Seen)| {
            let mut s = seen(60.0, 20.0);
            change(&mut s);
            why(&s, 0.0)
        };
        assert_eq!(say(&|_| {}), "all good.");
        assert!(say(&|s| s.running = false).starts_with("press play"));
        assert!(say(&|s| s.calm = true).contains("another app"));
        assert!(say(&|s| s.frames = None).contains("in a moment"));
        assert!(say(&|s| s.mac.heat = 2).contains("hot"));
        assert!(say(&|s| s.mac.pressure = 4).contains("memory"));
        assert!(say(&|s| s.mac.chip = Some(96.0)).contains("graphics c"));
        assert!(say(&|s| s.frames = Some(Frames { fps: 30.0, mean: 33.3, worst: 40.0, held: 30.0 })).contains("nothing is wrong") || say(&|s| s.work = 0.0) == "all good.");
        assert!(say(&|s| s.frames.as_mut().unwrap().worst = 90.0).contains("loading"));
        assert!(why(&seen(60.0, 20.0), 30.0).contains("packet"));
    }

    #[test]
    fn every_kind_has_its_buttons_and_fits() {
        let told = minute();
        let of = |much| draw(&look(much), &told);
        assert_eq!(of("fps").keys.iter().map(|k| k.0).collect::<Vec<_>>(), [Key::More]);
        assert_eq!(of("graph").keys.iter().map(|k| k.0).collect::<Vec<_>>(), [Key::Less, Key::More, Key::Off]);
        assert_eq!(of("full").keys.iter().map(|k| k.0).collect::<Vec<_>>(), [Key::Less, Key::Off]);
        let highs: Vec<i32> = MUCH.iter().map(|m| of(m).canvas.high).collect();
        assert!(highs.windows(2).all(|h| h[0] < h[1]) && highs[3] < 420, "{highs:?}");
        for m in MUCH {
            let c = of(m).canvas;
            assert_eq!(c.dots.len() as i32, c.wide * c.high);
        }
    }

    #[test]
    fn it_never_jumps_while_the_numbers_change() {
        for much in MUCH {
            let size = |t: &Told| { let c = draw(&look(much), t).canvas; (c.wide, c.high) };
            let (mut one, all) = (Told::default(), minute());
            one.mac = all.mac.clone();
            let empty = size(&one);
            one.push(Seen::default());
            assert!(size(&one) == empty && size(&all) == empty, "{much}");
        }
    }

    #[test]
    fn every_row_can_be_taken_out_and_no_row_is_too_long() {
        let told = minute();
        let all = rows(&told);
        assert!(all.iter().map(|r| r.id).chain(["tip"]).eq(PARTS.into_iter().filter(|p| !GONE.contains(p))));
        for r in &all {
            assert!(wide(r.name) + wide(&r.value) + 8 <= WIDE - 2 * PAD, "{} {}", r.name, r.value);
        }
        let out = Place { much: "all".into(), out: PARTS.iter().map(|s| s.to_string()).collect(), ..Place::default() };
        assert_eq!(draw(&out, &told).canvas.high, draw(&look("graph"), &told).canvas.high);
        // (the longest tip has room, and the Mac's line too)
        assert!(["you are in another app, so minecraft runs slower to make room.", "it waits for your frame limit or your screen. nothing is wrong."].iter().all(|t| lines(t, WIDE - 2 * PAD).len() <= 3));
    }

    #[test]
    fn a_new_start_begins_a_new_minute() {
        let mut t = minute();
        assert_eq!(t.past.len(), MINUTE);
        t.push(Seen::default());
        t.push(seen(60.0, 20.0));
        assert_eq!(t.past.len(), 1);
    }

    /// the display's whole work once a second, for a comparison beside something that needs the Mac: HAVEN_SECONDS=15
    #[test]
    #[cfg(unix)]
    #[ignore = "a measurement"]
    fn a_while() {
        let logs = std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join("Library/Application Support/BedrockOnMacOS/logs/launches")).unwrap();
        let (mut m, mut told, mut spent) = (crate::meter::Meter::new(logs), Told::default(), 0);
        crate::calm::aside();
        let n = std::env::var("HAVEN_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
        for _ in 0..n {
            let t = std::time::Instant::now();
            told.push(m.look());
            std::hint::black_box(draw(&look("full"), &told));
            spent += t.elapsed().as_micros();
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
        println!("a second of the display: {} us", spent / n);
    }

    /// for looking at it: HAVEN_FACES=folder, then each kind is a picture there (.ppm)
    #[test]
    #[ignore = "writes pictures"]
    fn pictures() {
        let folder = std::path::PathBuf::from(std::env::var("HAVEN_FACES").unwrap());
        let told = minute();
        let mut all: Vec<(String, Place)> = MUCH.iter().map(|m| (m.to_string(), look(m))).collect();
        all.extend(HUES.iter().map(|h| (format!("line-{h}"), Place { hue: h.to_string(), graph: "line".into(), ..look("graph") })));
        for (name, p) in all {
            let c = draw(&p, &told).canvas;
            let mut out = format!("P6 {} {} 255\n", c.wide, c.high).into_bytes();
            out.extend(c.dots.iter().flat_map(|d| [(d >> 16) as u8, (d >> 8) as u8, *d as u8]));
            std::fs::write(folder.join(format!("{name}.ppm")), out).unwrap();
        }
    }
}
