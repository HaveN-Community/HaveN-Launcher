//! How well a game ran, seen from the launcher while it runs, and what follows from it for vibrant visuals. How fast they are
//! differs from Mac to Mac, so nobody has to guess: the first try is light, and each look at a real game makes it lighter or
//! leaves it. Counted are only seconds in a world with the game's window in sight: menus are quick, and a hidden game is
//! slowed on purpose (calm.rs). Kept are a few numbers in a file on this Mac; they are sent nowhere.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// a world is still being built for so long after it opened
const SETTLE: Duration = Duration::from_secs(15);
const LOOK: Duration = Duration::from_secs(2);
/// fewer seconds than this say nothing
const ENOUGH: usize = 60;
/// more than this is not asked of vibrant visuals, also on a screen that could show more
const MOST: u32 = 60;

#[derive(Default)]
pub struct Seen {
    /// each second: how many frames, and the longest wait for one (ms)
    seconds: Vec<(f64, f64)>,
    /// how busy the graphics chip was, now and then (percent)
    chip: Vec<f64>,
    /// the Mac had next to no memory left at the last look
    pub tight: bool,
}
/// what a game ran with
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct With {
    pub graphics: i64,
    pub vsize: i64,
    pub vsync: bool,
    /// the most frames, 0: no limit
    pub most: u32,
    pub hz: u32,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Ran {
    pub seconds: usize,
    /// the middle second, and one of the slow ones (a tenth is slower)
    pub fps: u32,
    pub low: u32,
    /// seconds of a minute in which the picture stood still for a tenth of a second or more
    pub stops: u32,
    /// how often it stood still for half a second or more in the whole game, and the longest time of all (ms)
    #[serde(default)]
    pub freezes: u32,
    #[serde(default)]
    pub longest: u32,
    pub chip: Option<u32>,
    #[serde(flatten)]
    pub with: With,
}

fn part(all: &mut [f64], of: f64) -> Option<f64> {
    all.sort_by(f64::total_cmp);
    all.get(((all.len() as f64 * of) as usize).min(all.len().saturating_sub(1))).copied()
}
impl Seen {
    fn sum(&self, with: With) -> Option<Ran> {
        let n = self.seconds.len();
        if n < ENOUGH {
            return None;
        }
        let mut fps: Vec<f64> = self.seconds.iter().map(|s| s.0).collect();
        let stops = self.seconds.iter().filter(|s| s.1 >= 100.0).count();
        Some(Ran { seconds: n, fps: part(&mut fps, 0.5)?.round() as u32, low: part(&mut fps, 0.1)?.round() as u32, stops: (stops * 60).div_ceil(n) as u32, freezes: self.seconds.iter().filter(|s| s.1 >= 500.0).count() as u32, longest: self.seconds.iter().map(|s| s.1).fold(0.0, f64::max).round() as u32, chip: part(&mut self.chip.clone(), 0.5).map(|c| c.round() as u32), with })
    }
}

/// reads what is new in the log since the last look: whole lines only
pub struct Tail {
    log: PathBuf,
    at: u64,
}
impl Tail {
    /// only what is written from now on
    pub fn end(log: PathBuf) -> Tail {
        let at = std::fs::metadata(&log).map_or(0, |m| m.len());
        Tail { log, at }
    }
    pub fn new_lines(&mut self) -> String {
        let mut new = Vec::new();
        let read = std::fs::File::open(&self.log).and_then(|mut f| f.seek(SeekFrom::Start(self.at)).and_then(|_| f.take(4 << 20).read_to_end(&mut new)));
        if read.is_err() {
            return String::new();
        }
        let whole = new.iter().rposition(|b| *b == b'\n').map_or(0, |n| n + 1);
        self.at += whole as u64;
        String::from_utf8_lossy(&new[..whole]).into_owned()
    }
}

#[derive(Default)]
struct Rule {
    seen: Seen,
    world: Option<Instant>,
    sight: bool,
}
impl Rule {
    fn take(&mut self, lines: &str, sight: bool, now: Instant) {
        // (these lines are from the time since the last look: they count when the game was in sight then and is now)
        let counts = std::mem::replace(&mut self.sight, sight) && sight;
        for l in lines.lines() {
            if l.contains("Opening level") {
                self.world = Some(now);
            } else if counts && self.world.is_some_and(|w| now.duration_since(w) >= SETTLE) {
                if let Some(f) = crate::meter::frames(l).filter(|f| !f.rests()) {
                    self.seen.seconds.push((f.fps, f.worst));
                }
            }
        }
    }
}

/// watches one game from its start to its end
pub struct Watch {
    over: Arc<AtomicBool>,
    hand: std::thread::JoinHandle<Seen>,
}
impl Watch {
    pub fn start(log: PathBuf) -> Watch {
        let over = Arc::new(AtomicBool::new(false));
        let end = over.clone();
        let hand = std::thread::spawn(move || {
            crate::calm::aside();
            let (mut rule, mut tail, mut game, mut turn) = (Rule::default(), Tail { log, at: 0 }, None, 0u32);
            while !end.load(Ordering::SeqCst) {
                let t = Instant::now();
                while t.elapsed() < LOOK && !end.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(250));
                }
                game = game.or_else(crate::meter::game);
                let sight = game.and_then(crate::calm::seen).unwrap_or(false);
                rule.take(&tail.new_lines(), sight, Instant::now());
                turn += 1;
                rule.seen.tight = crate::sensors::pressure() >= 4;
                if turn % 5 == 0 && sight && !rule.seen.seconds.is_empty() {
                    rule.seen.chip.extend(crate::sensors::chip());
                }
            }
            rule.seen
        });
        Watch { over, hand }
    }
    pub fn end(self) -> Seen {
        self.over.store(true, Ordering::SeqCst);
        self.hand.join().unwrap_or_default()
    }
}

/// what of Minecraft's own settings decides how a game is judged. Changed while it ran: then its numbers belong to neither
pub fn with(before: &Map<String, Value>, after: &Map<String, Value>, set: &Value, hz: u32) -> Option<With> {
    let same = ["graphics", "vsize", "vfar", "shadows", "fog", "mirror", "lamps", "half", "distance"].iter().all(|k| before.get(*k) == after.get(*k));
    let of = |k: &str| after.get(k).and_then(Value::as_i64);
    same.then_some(With { graphics: of("graphics")?, vsize: of("vsize").unwrap_or(0), vsync: set["vsync"].as_bool()?, most: set["fps"].as_u64()? as u32, hz })
}
/// remembers the last game, and the last one with vibrant visuals
pub fn keep(file: &Path, seen: &Seen, with: With, pack: Option<String>) {
    let Some(ran) = seen.sum(with) else { return };
    let mut all = crate::safe::read::<Value>(file).filter(Value::is_object).unwrap_or_else(|| json!({}));
    if ran.with.graphics == 2 {
        all["vibrant"] = json!(ran);
        // (and for each shader pack, so that the player sees how it really ran and not only what its files look like)
        if let Some(pack) = pack {
            if !all["packs"].is_object() { all["packs"] = json!({}); }
            all["packs"][pack] = json!(ran);
        }
    }
    all["last"] = json!(ran);
    let _ = crate::safe::keep(file, &all);
}

/// the next try for vibrant visuals. slow: it did not run well, and there is something left to do about it
#[derive(Serialize, Debug, PartialEq)]
pub struct Next {
    pub vsize: i64,
    /// fewer frames, but each one as long as the other
    pub even: bool,
    pub slow: bool,
    pub says: String,
}
pub fn next(last: Option<&Ran>) -> Next {
    let Some(r) = last.filter(|r| r.with.graphics == 2) else {
        return Next { vsize: 75, even: false, slow: false, says: "Vibrant visuals, as light as they still look good. Play for a while: I watch how it runs and make it fit your Mac.".into() };
    };
    // (0 is the game's own choice of a size: that is not one of ours, and counts as the full one)
    let size = if r.with.vsize == 0 { 100 } else { r.with.vsize };
    let top = if r.with.most == 0 { r.with.hz } else { r.with.most };
    let (want, even) = (f64::from(top.min(r.with.hz).min(MOST)), top < 45);
    if f64::from(r.fps) >= want * 0.95 && f64::from(r.low) >= want * 0.7 {
        return Next { vsize: size, even, slow: false, says: format!("It ran well last time, with {} frames a second. So the picture stays as sharp as it is.", r.fps) };
    }
    if even && size <= 50 {
        return Next { vsize: 50, even: true, slow: false, says: format!("It ran at {} frames a second, and this is the lightest there is. Fancy graphics are faster.", r.fps) };
    }
    let smaller = [75, 66, 50].into_iter().find(|s| *s < size);
    match smaller {
        // (a chip with time left does not get faster by a smaller picture)
        Some(vsize) if r.chip.is_none_or(|c| c >= 70) => Next { vsize, even, slow: true, says: format!("It ran at {} frames a second last time, so Minecraft draws a smaller picture now.", r.fps) },
        _ if !even => Next { vsize: size, even: true, slow: true, says: format!("It ran at {} frames a second last time. Now it draws fewer frames, but each one comes on time.", r.fps) },
        _ => Next { vsize: size, even, slow: false, says: format!("It ran at {} frames a second. A smaller picture would not help: Minecraft's own work takes the time.", r.fps) },
    }
}
/// what was measured with another way of waiting for the screen says nothing about the new one: vibrant visuals begin from the start again (app.js, steady)
pub fn anew(file: &Path) {
    let Some(mut all) = crate::safe::read::<Value>(file).filter(Value::is_object) else { return };
    for k in ["vibrant", "packs"] { all.as_object_mut().map(|a| a.remove(k)); }
    let _ = crate::safe::keep(file, &all);
}
/// for the page: how the last game ran, and the next try
pub fn told(file: &Path) -> Value {
    let all = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or_default();
    let of = |k: &str| serde_json::from_value::<Ran>(all[k].clone()).ok();
    json!({ "last": of("last"), "vibrant": of("vibrant"), "next": next(of("vibrant").as_ref()), "packs": all["packs"] })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ran(fps: u32, low: u32, chip: Option<u32>, vsize: i64, cap: u32) -> Ran {
        Ran { seconds: 300, fps, low, stops: 0, freezes: 0, longest: 0, chip, with: With { graphics: 2, vsize, vsync: true, most: cap, hz: 60 } }
    }
    fn try_after(r: Ran) -> (i64, bool, bool) {
        let n = next(Some(&r));
        (n.vsize, n.even, n.slow)
    }

    #[test]
    fn each_real_game_makes_it_fit_better() {
        assert_eq!((next(None).vsize, next(None).slow), (75, false));
        assert_eq!(try_after(ran(60, 55, Some(80), 66, 60)), (66, false, false), "it runs: nothing changes");
        assert_eq!(try_after(ran(41, 33, Some(97), 100, 0)), (75, false, true));
        assert_eq!(try_after(ran(41, 33, Some(97), 66, 60)), (50, false, true));
        assert_eq!(try_after(ran(41, 33, None, 66, 60)), (50, false, true), "not known what holds it: the picture first");
        assert_eq!(try_after(ran(41, 33, Some(40), 66, 60)), (66, true, true), "the chip has time left");
        assert_eq!(try_after(ran(41, 33, Some(97), 50, 60)), (50, true, true));
        assert_eq!(try_after(ran(30, 29, Some(97), 50, 30)), (50, true, false), "30 even frames were asked, and came");
        assert_eq!(try_after(ran(22, 15, Some(97), 50, 30)), (50, true, false), "the end of the way");
        assert_eq!(try_after(ran(22, 15, Some(20), 66, 30)), (66, true, false));
        assert_eq!(try_after(ran(60, 30, Some(97), 66, 60)), (50, false, true), "often slow is slow, too");
        assert_eq!(try_after(Ran { with: With { hz: 120, vsync: true, vsize: 66, graphics: 2, most: 120 }, ..ran(61, 50, Some(97), 66, 0) }).2, false, "60 are enough");
        // (from any beginning it comes to an end)
        for size in [0, 100, 75, 66, 50] {
            let (mut r, mut steps) = (ran(20, 10, Some(99), size, 60), 0);
            while next(Some(&r)).slow {
                let n = next(Some(&r));
                r = ran(20, 10, Some(99), n.vsize, if n.even { 30 } else { 60 });
                steps += 1;
                assert!(steps < 6);
            }
        }
    }

    #[test]
    fn counts_only_what_the_player_saw_in_a_world() {
        let line = |fps: u32, worst: u32| format!("BOM_INPUT_FRAMES layer=0x7f spanSeconds=1.0 frames={fps} intervalMeanMs=1 intervalMaxMs={worst} helperMeanMs=0 drawableMeanMs=0\n");
        let (mut r, t) = (Rule::default(), Instant::now());
        let at = |s| t + Duration::from_secs(s);
        r.take(&line(120, 9), true, at(0));
        r.take(&line(120, 9), true, at(2));
        assert!(r.seen.seconds.is_empty(), "the menu");
        r.take("Opening level 'x/minecraftWorlds/a=/db'\n", true, at(4));
        r.take(&line(12, 900), true, at(8));
        assert!(r.seen.seconds.is_empty(), "still being built");
        r.take(&line(50, 30), true, at(20));
        r.take(&line(7, 400), false, at(22));
        r.take(&line(7, 400), true, at(24));
        assert_eq!(r.seen.seconds, [(50.0, 30.0)], "hidden, and just back");
        r.take(&line(48, 150), true, at(26));
        assert_eq!(r.seen.seconds.len(), 2);
        assert!(r.seen.sum(With::default()).is_none(), "two seconds say nothing");
        let many = Seen { seconds: (0..100).map(|k| if k < 20 { (30.0, 150.0) } else { (60.0, 20.0) }).collect(), chip: vec![90.0, 95.0, 40.0], ..Default::default() };
        let sum = many.sum(With::default()).unwrap();
        assert_eq!((sum.fps, sum.low, sum.stops, sum.chip), (60, 30, 12, Some(90)));
        assert_eq!((sum.freezes, sum.longest), (0, 150));
    }

    #[test]
    fn is_remembered_and_told() {
        let file = std::env::temp_dir().join(format!("haven-ran-{}.json", std::process::id()));
        assert_eq!(told(&file)["next"]["vsize"], 75, "no file yet");
        let seen = |fps| Seen { seconds: vec![(fps, 20.0); 90], chip: vec![95.0], ..Default::default() };
        keep(&file, &seen(40.0), With { graphics: 2, vsize: 66, vsync: true, most: 60, hz: 60 }, Some("a/low".into()));
        assert_eq!(told(&file)["packs"]["a/low"]["fps"], 40);
        keep(&file, &seen(60.0), With { graphics: 1, vsize: 66, vsync: true, most: 60, hz: 60 }, Some("b/".into()));
        assert!(told(&file)["packs"]["b/"].is_null(), "no vibrant visuals, no shader");
        let all = told(&file);
        assert_eq!((all["last"]["fps"].as_u64(), all["vibrant"]["fps"].as_u64(), all["next"]["vsize"].as_i64(), all["next"]["slow"].as_bool()), (Some(60), Some(40), Some(50), Some(true)));
        // (another way of waiting for the screen: what was seen with the old one is no reason any more, the last game itself stays)
        anew(&file);
        let all = told(&file);
        assert_eq!((all["last"]["fps"].as_u64(), all["vibrant"].is_null(), all["packs"].is_null(), all["next"]["vsize"].as_i64(), all["next"]["slow"].as_bool()), (Some(60), true, true, Some(75), Some(false)));
        std::fs::write(&file, "broken").unwrap();
        anew(&file);
        assert_eq!(told(&file)["next"]["vsize"], 75);
        crate::safe::forget(&file);
    }

    #[test]
    fn a_change_while_it_ran_counts_for_nobody() {
        let of = |v: Value| v.as_object().unwrap().clone();
        let (a, set) = (of(json!({ "graphics": 2, "vsize": 66 })), json!({ "vsync": true, "fps": 60 }));
        assert_eq!(with(&a, &a, &set, 60), Some(With { graphics: 2, vsize: 66, vsync: true, most: 60, hz: 60 }));
        assert_eq!(with(&a, &of(json!({ "graphics": 1, "vsize": 66 })), &set, 60), None);
        assert_eq!(with(&a, &a, &json!({}), 60), None);
    }

    /// this Mac's real games: cargo test real_games -- --ignored --nocapture
    #[test]
    #[ignore = "needs this Mac's logs"]
    fn real_games() {
        let logs = PathBuf::from(std::env::var_os("HOME").unwrap()).join("Library/Application Support/BedrockOnMacOS/logs/launches");
        let mut all: Vec<_> = std::fs::read_dir(logs).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "log")).collect();
        all.sort();
        for log in all.iter().rev().take(8).rev() {
            let (mut rule, mut now) = (Rule { sight: true, ..Default::default() }, Instant::now());
            let mut tail = Tail { log: log.clone(), at: 0 };
            for l in tail.new_lines().lines() {
                now += Duration::from_millis(if l.contains("BOM_INPUT_FRAMES") { 1000 } else { 0 });
                rule.take(l, true, now);
            }
            println!("{:?}", rule.seen.sum(With::default()).map(|r| (r.seconds, r.fps, r.low, r.stops)));
        }
    }
}
