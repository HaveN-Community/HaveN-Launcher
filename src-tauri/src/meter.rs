//! The debug display's numbers. How many frames came and how evenly tells Blockintosh's own part inside the game, once a
//! second, in the start's log (it does so only when the display was on at the start: `--latency-trace`). The rest tells macOS.

use crate::sensors;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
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
struct Ticks {
    up: u32,
    down: u32,
}
extern "C" {
    fn proc_pid_rusage(pid: i32, flavor: i32, into: *mut std::ffi::c_void) -> i32;
    fn mach_timebase_info(into: *mut Ticks) -> i32;
}
fn used(pid: i32) -> Option<Used> {
    let mut u = Used::default();
    // SAFETY: macOS fills exactly this struct for flavor 0
    (unsafe { proc_pid_rusage(pid, 0, (&mut u as *mut Used).cast()) } == 0).then_some(u)
}

/// the number behind `name=` in a line of the log
pub fn number(line: &str, name: &str) -> Option<f64> {
    let at = line.find(&format!(" {name}="))? + name.len() + 2;
    line[at..].split([' ', ',']).next()?.parse().ok()
}
/// one second of frames
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frames {
    pub fps: f64,
    /// from one picture to the next (ms): the middle, and the longest
    pub mean: f64,
    pub worst: f64,
    /// how long the engine held them back on purpose, for the frame limit or the screen (ms)
    pub held: f64,
}
impl Frames {
    /// nobody plays right now: after a minute in its pause menu Minecraft draws 10 pictures a second, one as late as the other. (when it is slow, they come at all times)
    pub fn rests(&self) -> bool {
        self.fps <= 12.0 && self.mean >= 80.0 && self.worst < self.mean * 1.6
    }
}
pub fn frames(line: &str) -> Option<Frames> {
    let (span, count) = (number(line, "spanSeconds")?, number(line, "frames")?);
    let one = |name| (number(line, name).unwrap_or(0.0) * 10.0).round() / 10.0;
    (line.contains("BOM_INPUT_FRAMES") && span > 0.0).then(|| Frames { fps: (count / span).round(), mean: one("intervalMeanMs"), worst: one("intervalMaxMs"), held: one("helperMeanMs") })
}
/// how long a finished picture waits until the screen shows it (ms)
fn delay(line: &str) -> Option<f64> {
    line.contains("BOM_INPUT_PRESENT").then(|| number(line, "acquireToPresentMeanMs")).flatten()
}
fn size(line: &str) -> Option<[u32; 2]> {
    let (w, h) = line.split_once(" drawable=")?.1.split(' ').next()?.split_once(',')?;
    line.contains("BOM_METAL_WINDOW").then_some([w.parse().ok()?, h.parse().ok()?])
}
fn find(all: &str, name: &str) -> Option<i32> {
    all.lines().find(|l| l.ends_with(name)).and_then(|l| l.split_whitespace().next()?.parse().ok())
}
/// every program of this player, by the name it was started with: the same list as `ps -axo pid=,comm=` gives, but without starting a
/// program for it. (A program of somebody else tells its name to nobody, and is not in it)
pub fn programs() -> String {
    // SAFETY: macOS writes at most as many numbers as there is room for
    let all = unsafe {
        let mut all = vec![0i32; libc::proc_listallpids(std::ptr::null_mut(), 0).max(0) as usize + 64];
        let n = libc::proc_listallpids(all.as_mut_ptr().cast(), (all.len() * 4) as i32).max(0) as usize;
        all.truncate(n);
        all
    };
    let (mut told, mut room) = (String::new(), vec![0u8; 1 << 20]);
    for pid in all {
        if let Some(name) = started_as(pid, &mut room) {
            told.push_str(&format!("{pid} {name}\n"));
        }
    }
    told
}
/// the first of a program's own words. Before it macOS puts how many there are, and the file it came from
fn started_as(pid: i32, room: &mut [u8]) -> Option<String> {
    let (mut what, mut size) = ([libc::CTL_KERN, libc::KERN_PROCARGS2, pid], room.len());
    // SAFETY: at most `size` bytes are written into `room`
    let went = unsafe { libc::sysctl(what.as_mut_ptr(), 3, room.as_mut_ptr().cast(), &mut size, std::ptr::null_mut(), 0) };
    let words = room.get(4..size).filter(|_| went == 0)?;
    let file = words.iter().position(|b| *b == 0)?;
    let from = file + words[file..].iter().position(|b| *b != 0)?;
    let name = words[from..].split(|b| *b == 0).next()?;
    (!name.is_empty()).then(|| String::from_utf8_lossy(name).replace('\n', " "))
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

/// the log of the last start: their names begin with the time
pub fn newest(logs: &std::path::Path) -> Option<PathBuf> {
    std::fs::read_dir(logs).ok()?.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "log")).max()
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

/// what one look at the game and the Mac told
#[derive(Clone, Debug, Default)]
pub struct Seen {
    pub running: bool,
    /// slowed on purpose, because nobody can see it
    pub calm: bool,
    /// None: the game told no frames in the last three seconds
    pub frames: Option<Frames>,
    pub delay: Option<f64>,
    pub size: Option<[u32; 2]>,
    /// percent of one core
    pub work: f64,
    pub memory: u64,
    pub helper: Option<f64>,
    pub mac: sensors::Mac,
}

/// which Mac this is, for the last line of the display
pub fn machine() -> String {
    let mac = crate::mac::this_mac().0;
    format!("{}, {} gb, {} hz", mac.chip.to_lowercase(), mac.memory, mac.hz)
}
/// why there are no frames to see. (On a PC Windows has to allow it first: src-windows/src/meter.rs)
pub fn quiet() -> &'static str {
    "minecraft shows its frames here in a moment."
}
pub fn may() -> Option<&'static str> {
    None
}

pub struct Meter {
    logs: PathBuf,
    log: Option<(PathBuf, u64)>,
    game: Option<Worker>,
    server: Option<Worker>,
    scale: f64,
    frames: Option<(Instant, Frames)>,
    delay: Option<f64>,
    size: Option<[u32; 2]>,
    looked: Option<Instant>,
    sensors: sensors::Sensors,
}
impl Meter {
    pub fn here() -> Meter {
        Meter::new(crate::home().join("Library/Application Support/BedrockOnMacOS/logs/launches"))
    }
    pub fn new(logs: PathBuf) -> Meter {
        let mut t = Ticks::default();
        // SAFETY: fills two numbers
        unsafe { mach_timebase_info(&mut t) };
        Meter { logs, log: None, game: None, server: None, scale: t.up as f64 / t.down.max(1) as f64, frames: None, delay: None, size: None, looked: None, sensors: sensors::Sensors::new() }
    }

    fn read_log(&mut self) {
        // (a new start has a new log: its names begin with the time)
        let Some(newest) = newest(&self.logs) else { return };
        if self.log.as_ref().is_none_or(|(p, _)| *p != newest) {
            (self.log, self.size, self.frames, self.delay) = (Some((newest, 0)), None, None, None);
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
            } else if let Some(d) = delay(line) {
                self.delay = Some(d);
            } else if let Some(s) = size(line) {
                self.size = Some(s);
            }
        }
    }

    /// (looking for a program by its name starts another one, `ps`, which takes one of the fast cores for a moment: so it is done only
    /// while the game or its helper is not known. A known one is asked directly, and is gone when it does not answer)
    fn find(&mut self) {
        if self.game.as_ref().is_some_and(|w| used(w.pid).is_none()) {
            (self.game, self.server) = (None, None);
        }
        if self.game.is_some() && self.server.is_some() || self.looked.is_some_and(|t| t.elapsed().as_secs() < 3) {
            return;
        }
        self.looked = Some(Instant::now());
        let all = programs();
        for (slot, name) in [(&mut self.game, "/Minecraft.Windows.exe"), (&mut self.server, "/wineserver")] {
            if slot.is_none() {
                *slot = find(&all, name).map(|pid| Worker { pid, before: None });
            }
        }
    }

    pub fn look(&mut self) -> Seen {
        self.find();
        self.read_log();
        let scale = self.scale;
        let game = self.game.as_mut().and_then(|w| w.look(scale));
        let server = self.server.as_mut().and_then(|w| w.look(scale));
        Seen {
            running: game.is_some(),
            calm: crate::calm::CALM.load(std::sync::atomic::Ordering::SeqCst),
            // (frames older than three seconds are no frames of now)
            frames: self.frames.filter(|(when, _)| game.is_some() && when.elapsed().as_secs() < 3).map(|(_, f)| f),
            delay: self.delay.filter(|_| game.is_some()),
            size: self.size.filter(|_| game.is_some()),
            work: game.map_or(0.0, |g| g.0),
            memory: game.map_or(0, |g| g.1),
            helper: server.map(|s| s.0),
            mac: self.sensors.look(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_a_break_from_a_slow_game() {
        let f = |fps, mean, worst| Frames { fps, mean, worst, held: 0.0 }.rests();
        assert_eq!([f(10.0, 100.0, 104.0), f(10.0, 98.0, 640.0), f(11.0, 90.0, 180.0), f(30.0, 33.0, 34.0), f(60.0, 16.7, 20.0)], [true, false, false, false, false]);
    }

    #[test]
    fn reads_the_games_own_lines() {
        let f = frames("BOM_INPUT_FRAMES layer=0x7f spanSeconds=1.002 frames=59 intervalMeanMs=16.94 intervalMaxMs=34.120 helperMeanMs=9.100 drawableMeanMs=0.230 drawableMaxMs=1.100 vsync=1 drawableCount=2").unwrap();
        assert_eq!(f, Frames { fps: 59.0, mean: 16.9, worst: 34.1, held: 9.1 });
        let shown = "BOM_INPUT_PRESENT spanSeconds=1.002 frames=59 acquireToPresentMeanMs=46.029 acquireToPresentMaxMs=49.3";
        assert!(frames(shown).is_none());
        assert_eq!((delay(shown), delay("BOM_INPUT_FRAMES acquireToPresentMeanMs=1")), (Some(46.029), None));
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
        assert_eq!(m.frames.as_ref().unwrap().1.fps, 40.0);
        std::fs::write(logs.join("launch-1.log"), line(30) + &line(40) + &line(50)).unwrap();
        m.read_log();
        assert_eq!(m.frames.as_ref().unwrap().1.fps, 50.0);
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
    }
}
