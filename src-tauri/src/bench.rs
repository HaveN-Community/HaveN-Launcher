//! The benchmark: a minute of play, measured second by second, so that a player can try one setting after the other and see which one
//! helps. Control + Option + B starts it in a world. It asks the game for nothing: the engine writes its frames down anyway (meter.rs), and
//! nothing is drawn over the picture while it measures, because a window over the game costs frames itself.
//! The last runs stay in a file on this Mac; they are sent nowhere.

use crate::{calm, display, home, meter, off_main, ran, sensors, Answer};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

pub const KEY: &str = "Ctrl+Alt+B";
const KEPT: usize = 12;
/// a run that was cut short still counts from here on
const ENOUGH: usize = 20;
/// of Minecraft's own settings those that decide how fast it runs (inside.rs)
const COUNTS: [&str; 15] = ["graphics", "distance", "edges", "light", "leaves", "sky", "clouds", "vsize", "vfar", "shadows", "fog", "mirror", "lamps", "vclouds", "half"];
static ON: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);
static LONG: AtomicU64 = AtomicU64::new(60);
/// the settings the game was started with, by the names of the page's rows
static WITH: Mutex<Option<Map<String, Value>>> = Mutex::new(None);

pub fn file() -> PathBuf {
    home().join("Library/Application Support/HaveN Launcher/benchmarks.json")
}

/// a game starts: what it runs with, and how long a benchmark takes (seconds)
pub fn ready(with: Option<Map<String, Value>>, long: Option<u64>) {
    *WITH.lock().unwrap() = Some(with.unwrap_or_default().into_iter().filter(|(k, v)| k.len() < 20 && (v.is_boolean() || v.is_number() || v.as_str().is_some_and(|s| s.len() < 80))).take(40).collect());
    LONG.store(long.unwrap_or(60).clamp(30, 180), Ordering::SeqCst);
}

/// all that is added up while it runs
#[derive(Default)]
struct Sum {
    /// each second: its length, its frames, the longest one (ms)
    seconds: Vec<(f64, f64, f64)>,
    delay: Vec<f64>,
    mouse: Vec<f64>,
    keys: Vec<f64>,
    memory: Vec<f64>,
    own: f64,
    chip: Vec<f64>,
    heat: isize,
    pressure: (i32, i32),
}
fn mean(all: &[f64]) -> Option<f64> {
    (!all.is_empty()).then(|| all.iter().sum::<f64>() / all.len() as f64)
}
/// (one key that waited behind a loading world says nothing about all the others)
fn middle(all: &[f64]) -> Option<f64> {
    let mut all = all.to_vec();
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied()
}
fn round(v: f64, by: f64) -> f64 {
    (v * by).round() / by
}
impl Sum {
    fn take(&mut self, lines: &str) {
        for l in lines.lines() {
            let of = |name| meter::number(l, name);
            if l.contains("BOM_INPUT_FRAMES") {
                if let (Some(span), Some(n), Some(worst)) = (of("spanSeconds"), of("frames"), of("intervalMaxMs")) {
                    if span > 0.0 && meter::frames(l).is_some_and(|f| !f.rests()) {
                        self.seconds.push((span, n, worst));
                    }
                }
            } else if l.contains("BOM_INPUT_PRESENT") {
                self.delay.extend(of("acquireToPresentMeanMs"));
            } else if l.contains("BOM_INPUT_DELIVERY") {
                self.mouse.extend(of("mouseMeanMs").filter(|_| of("mouseCount") > Some(0.0)));
                self.keys.extend(of("keyboardMeanMs").filter(|_| of("keyboardCount") > Some(0.0)));
            }
        }
    }
    fn told(&self) -> Option<Value> {
        let n = self.seconds.len();
        if n < ENOUGH {
            return None;
        }
        let (long, frames) = self.seconds.iter().fold((0.0, 0.0), |a, s| (a.0 + s.0, a.1 + s.1));
        let mut each: Vec<f64> = self.seconds.iter().map(|s| s.1 / s.0).collect();
        each.sort_by(f64::total_cmp);
        // (the slowest twentieth of all seconds begins here)
        let low = each[((n as f64 * 0.05).ceil() as usize).max(1) - 1];
        let over = |ms: f64| self.seconds.iter().filter(|s| s.2 >= ms).count();
        let worst = self.seconds.iter().map(|s| s.2).fold(0.0, f64::max);
        let gb = |v: f64| round(v / (1u64 << 30) as f64, 100.0);
        Some(json!({
            "seconds": long.round(), "fps": (frames / long).round(), "low": low.round(), "worst": worst.round(),
            "over33": over(33.4), "over100": over(100.0), "over500": over(500.0),
            "delay": middle(&self.delay).map(|v| v.round()), "mouse": middle(&self.mouse).map(|v| round(v, 10.0)), "keys": middle(&self.keys).map(|v| round(v, 10.0)),
            "memory": mean(&self.memory).map(gb), "most": self.memory.iter().copied().reduce(f64::max).map(gb), "own": gb(self.own),
            "chip": mean(&self.chip).map(|v| v.round()), "heat": self.heat, "tight": self.pressure.1 >= 4 || self.pressure.1 > self.pressure.0,
            "graph": each_in_order(&self.seconds),
        }))
    }
}
/// the frames of each second in the order they came, at most ninety of them
fn each_in_order(all: &[(f64, f64, f64)]) -> Vec<u32> {
    let by = all.len().div_ceil(90).max(1);
    all.chunks(by).map(|c| (c.iter().map(|s| s.1).sum::<f64>() / c.iter().map(|s| s.0).sum::<f64>()).round() as u32).collect()
}

fn list(file: &Path) -> Vec<Value> {
    std::fs::read(file).ok().and_then(|b| serde_json::from_slice::<Vec<Value>>(&b).ok()).unwrap_or_default().into_iter().filter(|r| r["fps"].is_number() && r["when"].is_number()).collect()
}
fn write(file: &Path, all: &[Value]) {
    let _ = file.parent().map(std::fs::create_dir_all);
    let _ = std::fs::write(file, json!(all[all.len().saturating_sub(KEPT)..]).to_string());
}
/// for the page and the report: the newest is the last one
pub fn told(file: &Path) -> Value {
    json!(list(file))
}

/// from its shortcut or the menu bar. While it runs, the same ends it
pub fn flip(app: &AppHandle) {
    if ON.swap(true, Ordering::SeqCst) {
        STOP.store(true, Ordering::SeqCst);
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        calm::aside();
        STOP.store(false, Ordering::SeqCst);
        let said = run(&app);
        let (big, small, long) = match &said {
            Ok(r) => (Some(format!("{:.0} fps", r["fps"].as_f64().unwrap_or(0.0))), summary(r), 9),
            Err(e) => (None, e.clone(), 5),
        };
        display::note(&app, Some(("benchmark", big.as_deref(), &small)));
        if said.is_ok() {
            let _ = app.emit("bench", ());
        }
        for _ in 0..long * 4 {
            if STOP.swap(false, Ordering::SeqCst) {
                break;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        display::note(&app, None);
        ON.store(false, Ordering::SeqCst);
    });
}

/// what stands over the game when it is done
fn summary(r: &Value) -> String {
    let worst = r["worst"].as_f64().unwrap_or(0.0);
    let stop = if worst < 100.0 { "it never stopped.".to_string() } else { format!("the longest stop took {:.1} seconds.", worst / 1000.0) };
    format!("{:.0} fps in its slowest seconds. {stop} see it all in the launcher: settings, benchmark.", r["low"].as_f64().unwrap_or(0.0))
}

fn run(app: &AppHandle) -> Answer<Value> {
    let game = meter::game().ok_or("open minecraft first.")?;
    let log = meter::newest(&home().join("Library/Application Support/BedrockOnMacOS/logs/launches")).ok_or("open minecraft with this launcher first.")?;
    if !std::fs::read(&log).is_ok_and(|b| String::from_utf8_lossy(&b).contains("Opening level")) {
        return Err("go into a world first. then press it again.".into());
    }
    let stopped = || STOP.swap(false, Ordering::SeqCst);
    for n in ["3", "2", "1"] {
        display::note(app, Some(("benchmark", Some(n), "walk the same way each time. then two runs can be compared.")));
        for _ in 0..4 {
            std::thread::sleep(Duration::from_millis(250));
            if stopped() {
                return Err("stopped.".into());
            }
        }
    }
    display::note(app, None);
    // (the second in which the countdown went away counts for nothing)
    std::thread::sleep(Duration::from_millis(1100));
    let (mut tail, mut sum, began, long) = (ran::Tail::end(log), Sum::default(), Instant::now(), LONG.load(Ordering::SeqCst));
    let mut away = 0;
    sum.pressure = (sensors::pressure(), 0);
    'all: for turn in 1u64.. {
        while began.elapsed().as_millis() < u128::from(turn) * 1000 {
            std::thread::sleep(Duration::from_millis(100));
            // (ended early: what is there counts, if it is enough)
            if stopped() {
                if sum.seconds.len() < ENOUGH {
                    return Err("stopped.".into());
                }
                break 'all;
            }
        }
        sum.take(&tail.new_lines());
        let Some(held) = meter::held(game) else { return Err("minecraft was closed.".into()) };
        sum.memory.push(held as f64);
        sum.own = sum.own.max(meter::held(std::process::id() as i32).unwrap_or(0) as f64);
        if turn % 2 == 0 {
            sum.chip.extend(sensors::chip());
            sum.heat = sum.heat.max(sensors::heat().0);
            sum.pressure.1 = sum.pressure.1.max(sensors::pressure());
        }
        // (a hidden game is slowed on purpose)
        away = if calm::seen(game) == Some(false) { away + 1 } else { 0 };
        if away >= 2 {
            return Err("you left the game, so this one does not count.".into());
        }
        if turn >= long {
            break;
        }
    }
    let mut told = sum.told().ok_or("the game told too few frames. try it once more.")?;
    // (what was changed inside Minecraft since its start is in its own file)
    let mut with = WITH.lock().unwrap().clone().unwrap_or_default();
    let inside = crate::engine::Engine::place().ok().and_then(|p| crate::inside::file(&p)).and_then(|f| std::fs::read_to_string(f).ok()).map(|t| crate::inside::read(&t)).unwrap_or_default();
    with.extend(inside.into_iter().filter(|(k, _)| COUNTS.contains(&k.as_str())));
    let battery = sensors::battery();
    (told["with"], told["when"]) = (json!(with), json!(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())));
    (told["plugged"], told["saving"]) = (json!(battery.map(|b| b.plugged)), json!(sensors::heat().1));
    let mut all = list(&file());
    all.push(told.clone());
    write(&file(), &all);
    Ok(told)
}

/// the page: all runs, how long the last starts took, and how the last game ran
#[tauri::command]
pub async fn bench() -> Answer<Value> {
    off_main(|| Ok(json!({ "runs": told(&file()), "starts": crate::starts::told(&crate::starts_file()), "last": ran::told(&crate::ran_file())["last"] }))).await
}
/// forgets one run (by its time), or all of them
#[tauri::command]
pub async fn bench_drop(when: Option<u64>) -> Answer<Value> {
    off_main(move || {
        let all: Vec<Value> = list(&file()).into_iter().filter(|r| when.is_some_and(|w| r["when"].as_u64() != Some(w))).collect();
        write(&file(), &all);
        Ok(json!(all))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn second(fps: f64, worst: f64) -> String {
        format!("BOM_INPUT_FRAMES layer=0x7f spanSeconds=1.000 frames={fps} intervalMeanMs=9.0 intervalMaxMs={worst} helperMeanMs=0 drawableMeanMs=0\nBOM_INPUT_PRESENT spanSeconds=1.0 frames=9 acquireToPresentMeanMs=40.0 acquireToPresentMaxMs=50\n")
    }

    #[test]
    fn a_minute_becomes_a_few_numbers() {
        let mut s = Sum::default();
        for k in 0..60 {
            s.take(&if k < 2 { second(20.0, 665.0) } else if k < 6 { second(60.0, 120.0) } else { second(100.0, 14.0) });
            s.memory.push((3u64 << 30) as f64);
        }
        s.take("BOM_INPUT_DELIVERY spanSeconds=1.0 keyboardCount=2 keyboardMeanMs=9.04 keyboardMaxMs=12 mouseCount=0 mouseMeanMs=0.000 mouseMaxMs=0\n");
        let r = s.told().unwrap();
        assert_eq!((r["fps"].as_f64(), r["low"].as_f64(), r["worst"].as_f64()), (Some(95.0), Some(60.0), Some(665.0)));
        assert_eq!((&r["over33"], &r["over100"], &r["over500"]), (&json!(6), &json!(6), &json!(2)));
        assert_eq!((&r["delay"], &r["keys"], &r["mouse"], &r["memory"], &r["chip"]), (&json!(40.0), &json!(9.0), &Value::Null, &json!(3.0), &Value::Null));
        assert_eq!(r["graph"].as_array().unwrap().len(), 60);
        assert_eq!(summary(&r), "60 fps in its slowest seconds. the longest stop took 0.7 seconds. see it all in the launcher: settings, benchmark.");
    }

    #[test]
    fn a_few_seconds_say_nothing() {
        let mut s = Sum::default();
        s.take(&second(60.0, 17.0).repeat(ENOUGH - 1));
        assert!(s.told().is_none());
        s.take("BOM_INPUT_FRAMES layer=0x7f spanSeconds=0.000 frames=0 intervalMeanMs=0 intervalMaxMs=0\nBOM_INPUT_FRAMES half a li");
        assert!(s.told().is_none());
        s.take(&second(60.0, 17.0));
        assert_eq!(s.told().unwrap()["low"], 60.0);
    }

    #[test]
    fn long_runs_keep_a_short_graph() {
        assert_eq!(each_in_order(&[(1.0, 60.0, 0.0); 180]).len(), 90);
        assert_eq!(each_in_order(&[(2.0, 60.0, 0.0); 3]), [30, 30, 30]);
        assert!(each_in_order(&[]).is_empty());
    }

    #[test]
    fn only_the_last_ones_are_kept() {
        let file = std::env::temp_dir().join(format!("haven-bench-{}.json", std::process::id()));
        assert!(list(&file).is_empty());
        let all: Vec<Value> = (0..20).map(|k| json!({ "fps": 60, "when": k })).collect();
        write(&file, &all);
        assert_eq!((list(&file).len(), list(&file)[0]["when"].as_u64()), (KEPT, Some(8)));
        std::fs::write(&file, r#"[{"fps":1},5,{"fps":60,"when":3}]"#).unwrap();
        assert_eq!(list(&file).len(), 1, "what is no run is left out");
        std::fs::write(&file, "broken").unwrap();
        assert!(list(&file).is_empty());
        std::fs::remove_file(&file).unwrap();
    }

    /// this Mac's last games as if each had been a benchmark: cargo test real_benches -- --ignored --nocapture
    #[test]
    #[ignore = "needs this Mac's logs"]
    fn real_benches() {
        let logs = home().join("Library/Application Support/BedrockOnMacOS/logs/launches");
        let mut all: Vec<_> = std::fs::read_dir(logs).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "log")).collect();
        all.sort();
        for log in all.iter().rev().take(6).rev() {
            let mut s = Sum::default();
            let text = String::from_utf8_lossy(&std::fs::read(log).unwrap()).into_owned();
            s.take(text.split_once("Opening level").map_or("", |t| t.1));
            println!("{}", s.told().map_or("too short".into(), |mut r| { r["graph"] = Value::Null; r.to_string() }));
        }
    }
}
