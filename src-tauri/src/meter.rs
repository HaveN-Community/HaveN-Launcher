//! The debug display's numbers. How many frames came and how evenly tells Blockintosh's own part inside the game, once a
//! second, in the start's log (it does so only when the display was on at the start: `--latency-trace`). The rest tells macOS.

use serde_json::{json, Value};
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

/// macOS's own count for a process (libproc's rusage_info_v0)
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Used {
    id: [u8; 16],
    user: u64,
    system: u64,
    idle_wakes: u64,
    wakes: u64,
    page_ins: u64,
    wired: u64,
    resident: u64,
    footprint: u64,
    started: u64,
    ended: u64,
}
#[repr(C)]
#[derive(Default)]
struct Swap {
    total: u64,
    free: u64,
    used: u64,
    page: u32,
    encrypted: u32,
}
#[repr(C)]
#[derive(Default)]
struct Ticks {
    up: u32,
    down: u32,
}
extern "C" {
    fn proc_pid_rusage(pid: i32, flavor: i32, into: *mut std::ffi::c_void) -> i32;
    fn sysctlbyname(name: *const i8, into: *mut std::ffi::c_void, size: *mut usize, new: *mut std::ffi::c_void, new_size: usize) -> i32;
    fn mach_timebase_info(into: *mut Ticks) -> i32;
}
fn used(pid: i32) -> Option<Used> {
    let mut u = Used::default();
    // SAFETY: macOS fills exactly this struct for flavor 0
    (unsafe { proc_pid_rusage(pid, 0, (&mut u as *mut Used).cast()) } == 0).then_some(u)
}
fn system<T: Default>(name: &std::ffi::CStr) -> T {
    let (mut into, mut size) = (T::default(), std::mem::size_of::<T>());
    // SAFETY: at most `size` bytes are written into `into`
    unsafe { sysctlbyname(name.as_ptr().cast(), (&mut into as *mut T).cast(), &mut size, std::ptr::null_mut(), 0) };
    into
}

/// the number behind `name=` in a line of the log
fn number(line: &str, name: &str) -> Option<f64> {
    let at = line.find(&format!(" {name}="))? + name.len() + 2;
    line[at..].split([' ', ',']).next()?.parse().ok()
}
/// one second of frames
fn frames(line: &str) -> Option<Value> {
    let (span, count) = (number(line, "spanSeconds")?, number(line, "frames")?);
    let one = |name| (number(line, name).unwrap_or(0.0) * 10.0).round() / 10.0;
    (line.contains("BOM_INPUT_FRAMES") && span > 0.0).then(|| json!({ "fps": (count / span).round(), "mean": one("intervalMeanMs"), "worst": one("intervalMaxMs"), "wait": one("drawableMeanMs"), "held": one("helperMeanMs") }))
}
fn size(line: &str) -> Option<[u32; 2]> {
    let (w, h) = line.split_once(" drawable=")?.1.split(' ').next()?.split_once(',')?;
    line.contains("BOM_METAL_WINDOW").then_some([w.parse().ok()?, h.parse().ok()?])
}
/// how hot the Mac is (0 to 3), and whether it saves power
fn heat() -> (isize, bool) {
    use objc2::{class, msg_send, runtime::AnyObject};
    // SAFETY: NSProcessInfo may be asked from any thread
    unsafe {
        let info: *mut AnyObject = msg_send![class!(NSProcessInfo), processInfo];
        info.as_ref().map_or((0, false), |i| (msg_send![i, thermalState], msg_send![i, isLowPowerModeEnabled]))
    }
}
fn after<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.split_once(key)?.1.split([',', '}']).next()
}

fn find(all: &str, name: &str) -> Option<i32> {
    all.lines().find(|l| l.ends_with(name)).and_then(|l| l.split_whitespace().next()?.parse().ok())
}
fn programs() -> String {
    Command::new("/bin/ps").args(["-axo", "pid=,comm="]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}
/// Minecraft's own process, asked without Blockintosh
pub fn game() -> Option<i32> {
    find(&programs(), "/Minecraft.Windows.exe")
}
pub fn running() -> bool {
    game().is_some()
}
/// the memory a program holds, as the Activity Monitor counts it
pub fn held(pid: i32) -> Option<u64> {
    used(pid).map(|u| u.footprint)
}

struct Worker {
    pid: i32,
    before: Option<(Instant, u64)>,
}
impl Worker {
    /// how much of one processor core it took since the last look, and the memory it holds
    fn look(&mut self, scale: f64) -> Option<(f64, u64)> {
        let (u, now) = (used(self.pid)?, Instant::now());
        let spent = u.user + u.system;
        let part = self.before.map_or(0.0, |(then, was)| (spent.saturating_sub(was)) as f64 * scale / now.duration_since(then).as_nanos().max(1) as f64);
        self.before = Some((now, spent));
        Some(((part * 100.0).round(), u.footprint))
    }
}

pub struct Meter {
    logs: PathBuf,
    log: Option<(PathBuf, u64)>,
    game: Option<Worker>,
    server: Option<Worker>,
    scale: f64,
    frames: Option<(Instant, Value)>,
    size: Option<[u32; 2]>,
    turn: u32,
    gpu: Option<f64>,
}
impl Meter {
    pub fn new(logs: PathBuf) -> Meter {
        let mut t = Ticks::default();
        // SAFETY: fills two numbers
        unsafe { mach_timebase_info(&mut t) };
        Meter { logs, log: None, game: None, server: None, scale: t.up as f64 / t.down.max(1) as f64, frames: None, size: None, turn: 0, gpu: None }
    }

    fn read_log(&mut self) {
        // (a new start has a new log: its names begin with the time)
        let newest = std::fs::read_dir(&self.logs).ok().into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "log")).max();
        let Some(newest) = newest else { return };
        if self.log.as_ref().is_none_or(|(p, _)| *p != newest) {
            (self.log, self.size, self.frames) = (Some((newest, 0)), None, None);
        }
        let Some((path, at)) = self.log.as_mut() else { return };
        let mut new = Vec::new();
        let Ok(mut file) = std::fs::File::open(path) else { return };
        // (never more than the last two megabytes at once)
        let end = file.metadata().map(|m| m.len()).unwrap_or(0);
        let from = (*at).max(end.saturating_sub(2 << 20));
        if file.seek(SeekFrom::Start(from)).is_err() || file.take(2 << 20).read_to_end(&mut new).is_err() {
            return;
        }
        let whole = new.iter().rposition(|b| *b == b'\n').map_or(0, |n| n + 1);
        *at = from + whole as u64;
        for line in String::from_utf8_lossy(&new[..whole]).lines() {
            if let Some(f) = frames(line) {
                self.frames = Some((Instant::now(), f));
            } else if let Some(s) = size(line) {
                self.size = Some(s);
            }
        }
    }

    pub fn look(&mut self) -> Value {
        if self.turn % 5 == 0 || self.game.is_none() {
            let all = programs();
            for (slot, name) in [(&mut self.game, "/Minecraft.Windows.exe"), (&mut self.server, "/wineserver")] {
                match find(&all, name) {
                    Some(pid) if slot.as_ref().is_some_and(|w| w.pid == pid) => {}
                    Some(pid) => *slot = Some(Worker { pid, before: None }),
                    None => *slot = None,
                }
            }
        }
        if self.turn % 2 == 0 {
            let out = Command::new("/usr/sbin/ioreg").args(["-r", "-d", "1", "-w", "0", "-c", "IOAccelerator"]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
            self.gpu = after(&out, "\"Device Utilization %\"=").and_then(|n| n.trim().parse().ok());
        }
        self.turn += 1;
        self.read_log();
        let scale = self.scale;
        let game = self.game.as_mut().and_then(|w| w.look(scale));
        let server = self.server.as_mut().and_then(|w| w.look(scale));
        let swap: Swap = system(c"vm.swapusage");
        let (heat, saving) = heat();
        let mut all = json!({
            "heat": heat, "saving": saving,
            "running": game.is_some(), "cpu": game.map(|g| g.0), "memory": game.map(|g| g.1), "server": server.map(|s| s.0), "gpu": self.gpu, "size": self.size,
            "swap": swap.used, "ram": system::<u64>(c"hw.memsize"), "pressure": system::<i32>(c"kern.memorystatus_vm_pressure_level"),
            "calm": crate::calm::CALM.load(std::sync::atomic::Ordering::SeqCst),
        });
        // (frames older than three seconds are no frames of now)
        if let Some((_, f)) = self.frames.as_ref().filter(|(when, _)| game.is_some() && when.elapsed().as_secs() < 3) {
            for (k, v) in f.as_object().into_iter().flatten() {
                all[k] = v.clone();
            }
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_games_own_lines() {
        let f = frames("BOM_INPUT_FRAMES layer=0x7f spanSeconds=1.002 frames=59 intervalMeanMs=16.94 intervalMaxMs=34.120 helperMeanMs=9.100 drawableMeanMs=0.230 drawableMaxMs=1.100 vsync=1 drawableCount=2").unwrap();
        assert_eq!(f, json!({ "fps": 59.0, "mean": 16.9, "worst": 34.1, "wait": 0.2, "held": 9.1 }));
        assert!(frames("BOM_INPUT_PRESENT spanSeconds=1.002 frames=59 acquireToPresentMeanMs=16.94").is_none());
        assert_eq!(size("BOM_METAL_WINDOW nativeFullscreen=0 coversScreen=0 drawable=2444,1224 screen={{0, 0}, {1637, 1024}}"), Some([2444, 1224]));
        assert_eq!(size("something else drawable=1,2 x"), None);
    }

    #[test]
    fn follows_the_newest_log() {
        let logs = std::env::temp_dir().join(format!("haven-meter-{}", std::process::id()));
        std::fs::create_dir_all(&logs).unwrap();
        let line = |fps: u32| format!("BOM_INPUT_FRAMES layer=0x7f spanSeconds=1.0 frames={fps} intervalMeanMs=1 intervalMaxMs=2\n");
        let mut m = Meter::new(logs.clone());
        std::fs::write(logs.join("launch-1.log"), line(30) + &line(40) + "BOM_INPUT_FRAMES layer=0x7f spanSec").unwrap();
        m.read_log();
        assert_eq!(m.frames.as_ref().unwrap().1["fps"], 40.0);
        std::fs::write(logs.join("launch-1.log"), line(30) + &line(40) + &line(50)).unwrap();
        m.read_log();
        assert_eq!(m.frames.as_ref().unwrap().1["fps"], 50.0);
        std::fs::write(logs.join("launch-2.log"), "nothing yet\n").unwrap();
        m.read_log();
        assert!(m.frames.is_none());
        std::fs::remove_dir_all(logs).unwrap();
    }

    #[test]
    fn counts_itself() {
        let mut me = Worker { pid: std::process::id() as i32, before: None };
        let t = { let mut t = Ticks::default(); unsafe { mach_timebase_info(&mut t) }; t.up as f64 / t.down as f64 };
        me.look(t).unwrap();
        let (end, mut n) = (Instant::now() + std::time::Duration::from_millis(400), 0u64);
        while Instant::now() < end { n = n.wrapping_add(std::hint::black_box(1)); }
        let (cpu, memory) = me.look(t).unwrap();
        assert!((40.0..700.0).contains(&cpu) && memory > 100_000, "{cpu} {memory} {n}");
        assert!(system::<u64>(c"hw.memsize") > 1 << 30 && system::<i32>(c"kern.memorystatus_vm_pressure_level") > 0);
    }
}
