//! What keeps the launcher itself whole. Its small files are never half written, and each has the one from before beside it: so a power cut,
//! a full disk or a crash in the wrong moment loses nothing. A program that is asked something may not take for ever. And what went wrong in
//! the launcher is noted down, for the problem report; the notes stay on this Mac.

use serde::de::DeserializeOwned;
use serde_json::Value;
use std::io::{Read, Write};
#[cfg(unix)]
use std::os::{fd::AsRawFd, unix::{fs::OpenOptionsExt, fs::PermissionsExt, process::CommandExt}};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

pub fn folder() -> PathBuf {
    crate::home().join(if cfg!(windows) { "AppData/Roaming/HaveN Launcher" } else { "Library/Application Support/HaveN Launcher" })
}
/// a new file only the player can read. (On Windows the folder it lies in already belongs to them alone)
#[cfg(unix)]
pub fn mine(o: &mut std::fs::OpenOptions) -> &mut std::fs::OpenOptions {
    o.mode(0o600)
}
#[cfg(windows)]
pub fn mine(o: &mut std::fs::OpenOptions) -> &mut std::fs::OpenOptions {
    o
}

// ------------------------------------------------------------------ files
/// the one from before: the last one that could be read
pub fn before(file: &Path) -> PathBuf {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    file.with_file_name(format!("{name}.before"))
}
fn parsed<T: DeserializeOwned>(file: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}
/// what a file of the launcher holds. Broken: what it held before. None: it is not there (somebody who throws it away wants to begin anew)
pub fn read<T: DeserializeOwned>(file: &Path) -> Option<T> {
    if !file.exists() {
        return None;
    }
    parsed(file).or_else(|| parsed(&before(file)))
}
/// All of it or nothing: it is written beside the old one and really on the disk before the two change places. Only the player can read a new one
pub fn write(file: &Path, what: &[u8]) -> std::io::Result<()> {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    if let Some(at) = file.parent() {
        std::fs::create_dir_all(at)?;
    }
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    // (each write has its own: two at once can't write into the same)
    let half = file.with_file_name(format!(".{name}.{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::SeqCst)));
    let done = (|| {
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create_new(true);
        // (one that is there keeps its rights: the game's own settings are not only ours)
        #[cfg(unix)]
        o.mode(std::fs::metadata(file).map_or(0o600, |m| m.permissions().mode() & 0o777));
        let mut f = o.open(&half)?;
        f.write_all(what)?;
        // SAFETY: a file that is open. (macOS keeps what is written for a while: this asks it to hand it to the disk, in the right order)
        #[cfg(unix)]
        let kept = unsafe { libc::fcntl(f.as_raw_fd(), libc::F_BARRIERFSYNC) } == 0;
        #[cfg(windows)]
        let kept = false;
        if !kept {
            f.sync_all()?;
        }
        drop(f);
        // (a second name for the old one, and not a move: so there is no moment in which the file is missing)
        if parsed::<Value>(file).is_some() {
            let _ = std::fs::remove_file(before(file));
            let _ = std::fs::hard_link(file, before(file));
        }
        std::fs::rename(&half, file)
    })();
    if done.is_err() {
        let _ = std::fs::remove_file(&half);
    }
    done
}
pub fn keep(file: &Path, what: &Value) -> std::io::Result<()> {
    write(file, what.to_string().as_bytes())
}
/// while this is held, no other launcher on this Mac has it. None: one has it
pub fn alone(file: &Path) -> Option<std::fs::File> {
    let _ = file.parent().map(std::fs::create_dir_all);
    let f = mine(std::fs::OpenOptions::new().write(true).create(true).truncate(false)).open(file).ok()?;
    // SAFETY: a file that is open. The lock ends with it, also when the program ends
    #[cfg(unix)]
    let got = unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0;
    #[cfg(windows)]
    let got = f.try_lock().is_ok();
    got.then_some(f)
}
pub fn forget(file: &Path) {
    let _ = std::fs::remove_file(file);
    let _ = std::fs::remove_file(before(file));
}

// ------------------------------------------------------------------ locks
/// Something went wrong while a part held this: what it holds is still the last whole value, so the launcher goes on with it
pub trait Held<T> {
    fn held(&self) -> MutexGuard<'_, T>;
}
impl<T> Held<T> for Mutex<T> {
    fn held(&self) -> MutexGuard<'_, T> {
        self.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

// ------------------------------------------------------------------ programs that are asked something
pub const SLOW: &str = "That took too long, so I stopped it. Please try again.";
/// runs it to its end, like `output()`, but not longer than `most`. Then it ends, with whatever it had started itself
pub fn output(c: &mut Command, most: Duration) -> Result<Output, String> {
    #[cfg(unix)]
    c.process_group(0);
    let mut child = c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "The engine did not start.".to_string())?;
    let (send, got) = mpsc::channel();
    let pipe = |from: Option<Box<dyn Read + Send>>, wrong: bool| {
        let send = send.clone();
        std::thread::spawn(move || {
            let mut all = vec![];
            if let Some(mut from) = from {
                let _ = from.read_to_end(&mut all);
            }
            let _ = send.send((wrong, all));
        });
    };
    pipe(child.stdout.take().map(|p| Box::new(p) as _), false);
    pipe(child.stderr.take().map(|p| Box::new(p) as _), true);
    drop(send);
    let since = Instant::now();
    let (mut out, mut err, mut left) = (vec![], vec![], 2);
    while left > 0 {
        match got.recv_timeout(most.saturating_sub(since.elapsed())) {
            Ok((true, all)) => (err, left) = (all, left - 1),
            Ok((false, all)) => (out, left) = (all, left - 1),
            Err(_) => {
                end(&mut child);
                return Err(SLOW.into());
            }
        }
    }
    // (both pipes are closed: it ends in this moment, or hangs at its very end)
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(Output { status, stdout: out, stderr: err }),
            Ok(None) if since.elapsed() < most => std::thread::sleep(Duration::from_millis(4)),
            _ => {
                end(&mut child);
                return Err(SLOW.into());
            }
        }
    }
}
#[cfg(windows)]
fn end(child: &mut Child) {
    // (it and what it started itself)
    let _ = crate::tools::program("taskkill").args(["/F", "/T", "/PID", &child.id().to_string()]).output();
    let _ = (child.kill(), child.wait());
}
#[cfg(unix)]
fn end(child: &mut Child) {
    let group = -(child.id() as i32);
    // SAFETY: the group this child was made the head of; it is not waited for yet, so its number is still its own
    unsafe { libc::kill(group, libc::SIGTERM) };
    for _ in 0..40 {
        if matches!(child.try_wait(), Ok(Some(_))) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    // SAFETY: as above. Whatever it left running goes too
    unsafe { libc::kill(group, libc::SIGKILL) };
    let _ = child.wait();
}

// ------------------------------------------------------------------ what went wrong in the launcher
/// how much is kept (bytes)
const MOST: u64 = 60_000;
fn notes() -> PathBuf {
    folder().join("notes.txt")
}
pub fn note(what: &str) {
    note_in(&notes(), what);
}
fn note_in(file: &Path, what: &str) {
    let _ = file.parent().map(std::fs::create_dir_all);
    if std::fs::metadata(file).is_ok_and(|m| m.len() > MOST) {
        let _ = std::fs::rename(file, before(file));
    }
    let line: String = what.chars().map(|c| if c.is_control() { ' ' } else { c }).take(600).collect();
    if let Ok(mut f) = mine(std::fs::OpenOptions::new().append(true).create(true)).open(file) {
        let _ = writeln!(f, "{} {} {line}", crate::copies::now(), env!("CARGO_PKG_VERSION"));
    }
}
/// the last ones, for the problem report
pub fn noted() -> Vec<String> {
    let text = std::fs::read(notes()).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(40)..].iter().map(|l| l.to_string()).collect()
}
/// a part of the launcher that breaks says where, and the rest goes on
pub fn watch() {
    let was = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let at = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let why = info.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| info.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
        note(&format!("broke at {at}: {why}"));
        was(info);
    }));
}
/// the page tells what went wrong in it. (A page that breaks in a circle can't fill the disk)
#[tauri::command]
pub fn oops(what: String) {
    static TOLD: AtomicU64 = AtomicU64::new(0);
    if TOLD.fetch_add(1, Ordering::SeqCst) < 30 {
        note(&format!("page: {what}"));
    }
}

// ------------------------------------------------------------------ a launcher that does not get up
static QUIET: AtomicBool = AtomicBool::new(false);
/// so often it may end before its page was there. Then something it remembers is in its way, and it opens with as little as possible
const TRIES: u32 = 2;
/// The launcher opens. True: the last times it ended before its page was there
pub fn opening() -> bool {
    let quiet = opening_in(&folder().join("opening"));
    QUIET.store(quiet, Ordering::SeqCst);
    if quiet {
        note("opened quietly, after ending twice at its start");
    }
    quiet
}
fn opening_in(file: &Path) -> bool {
    let before: u32 = std::fs::read_to_string(file).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0);
    let _ = write(file, (before + 1).to_string().as_bytes());
    before >= TRIES
}
/// its page is there, or the player closed it: nothing was wrong
pub fn opened() {
    let _ = std::fs::remove_file(folder().join("opening"));
}
pub fn quiet() -> bool {
    QUIET.load(Ordering::SeqCst)
}

// ------------------------------------------------------------------ the player's own choices, kept a second time
/// The page remembers the launcher's own switches. macOS may throw away what a page remembers: so they are here too, and come back from here
#[tauri::command]
pub async fn mine_look() -> Option<Value> {
    read(&folder().join("settings.json")).filter(Value::is_object)
}
#[tauri::command]
pub async fn mine_keep(mine: Value) -> bool {
    let text = mine.to_string();
    mine.is_object() && text.len() < 200_000 && write(&folder().join("settings.json"), text.as_bytes()).is_ok()
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use serde_json::json;

    fn room(name: &str) -> PathBuf {
        let r = std::env::temp_dir().join(format!("haven-safe-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&r);
        r
    }
    #[test]
    fn a_broken_file_gives_what_it_held_before() {
        let r = room("files");
        let file = r.join("deep/one.json");
        assert_eq!(read::<Value>(&file), None);
        keep(&file, &json!({ "n": 1 })).unwrap();
        keep(&file, &json!({ "n": 2 })).unwrap();
        assert_eq!(read::<Value>(&file), Some(json!({ "n": 2 })));
        for broken in ["", "{\"n\":", "\0\0\0\0"] {
            std::fs::write(&file, broken).unwrap();
            assert_eq!(read::<Value>(&file), Some(json!({ "n": 1 })), "{broken:?}");
        }
        // (a broken one never takes the place of the good one from before)
        keep(&file, &json!({ "n": 3 })).unwrap();
        assert_eq!(read::<Value>(&before(&file)), Some(json!({ "n": 1 })));
        for f in [&file, &before(&file)] { std::fs::write(f, "{").unwrap(); }
        assert_eq!(read::<Value>(&file), None);
        // (thrown away: it begins anew. And nothing half written is left beside them)
        keep(&file, &json!({ "n": 4 })).unwrap();
        std::fs::remove_file(&file).unwrap();
        assert_eq!(read::<Value>(&file), None);
        let left: Vec<_> = std::fs::read_dir(file.parent().unwrap()).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(left, ["one.json.before"]);
        forget(&file);
        assert_eq!(read::<Value>(&file), None);
        std::fs::remove_dir_all(&r).unwrap();
    }
    #[test]
    fn a_file_keeps_its_rights_and_a_lock_has_one_owner() {
        let r = room("rights");
        let (file, lock) = (r.join("options.txt"), r.join("x.lock"));
        write(&file, b"new").unwrap();
        let mode = |f: &Path| std::fs::metadata(f).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&file), 0o600);
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        write(&file, b"newer").unwrap();
        assert_eq!((mode(&file), std::fs::read(&file).unwrap()), (0o644, b"newer".to_vec()));
        let one = alone(&lock).unwrap();
        assert!(alone(&lock).is_none());
        drop(one);
        assert!(alone(&lock).is_some());
        std::fs::remove_dir_all(&r).unwrap();
    }
    #[test]
    fn many_at_once_leave_one_whole_file() {
        let r = room("many");
        let file = r.join("one.json");
        std::thread::scope(|s| for n in 0..8 { let file = &file; s.spawn(move || for k in 0..20 { keep(file, &json!({ "n": n, "k": k, "long": "x".repeat(5000) })).unwrap(); }); });
        let it: Value = parsed(&file).expect("whole");
        assert_eq!(it["long"].as_str().unwrap().len(), 5000);
        assert_eq!(std::fs::read_dir(&r).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with('.')).count(), 0);
        std::fs::remove_dir_all(&r).unwrap();
    }
    #[test]
    fn a_folder_that_takes_nothing_is_told_and_loses_nothing() {
        let r = room("full");
        let file = r.join("one.json");
        keep(&file, &json!(1)).unwrap();
        std::fs::set_permissions(&r, std::fs::Permissions::from_mode(0o500)).unwrap();
        let went = keep(&file, &json!(2));
        std::fs::set_permissions(&r, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(went.is_err());
        assert_eq!(read::<Value>(&file), Some(json!(1)));
        std::fs::remove_dir_all(&r).unwrap();
    }
    #[test]
    fn a_lock_goes_on_after_a_break() {
        let m = std::sync::Arc::new(Mutex::new(5));
        let m2 = m.clone();
        let quiet = std::thread::spawn(move || { let _g = m2.held(); std::panic::resume_unwind(Box::new(())); });
        assert!(quiet.join().is_err() && m.lock().is_err());
        *m.held() += 1;
        assert_eq!(*m.held(), 6);
    }
    #[test]
    fn nothing_hangs_for_ever() {
        let sh = |what: &str| { let mut c = Command::new("/bin/sh"); c.args(["-c", what]); c };
        let fine = output(&mut sh("echo out; echo err >&2; exit 3"), Duration::from_secs(20)).unwrap();
        assert_eq!((fine.stdout.as_slice(), fine.stderr.as_slice(), fine.status.code()), (&b"out\n"[..], &b"err\n"[..], Some(3)));
        let much = output(&mut sh("/usr/bin/head -c 3000000 /dev/zero"), Duration::from_secs(20)).unwrap();
        assert_eq!(much.stdout.len(), 3_000_000);
        // (one that hangs, one whose helper hangs, and one that does not want to end)
        for what in ["sleep 60", "sleep 60 & wait", "trap '' TERM; while :; do sleep 1; done"] {
            let since = Instant::now();
            assert_eq!(output(&mut sh(what), Duration::from_millis(300)).unwrap_err(), SLOW);
            assert!(since.elapsed() < Duration::from_secs(8), "{what}: {:?}", since.elapsed());
        }
        assert!(output(&mut Command::new("/not/there"), Duration::from_secs(1)).is_err());
    }
    #[test]
    fn after_two_starts_that_failed_it_opens_quietly() {
        let r = room("opening");
        let file = r.join("opening");
        assert_eq!([opening_in(&file), opening_in(&file), opening_in(&file), opening_in(&file)], [false, false, true, true]);
        std::fs::remove_file(&file).unwrap(); // (its page was there)
        assert!(!opening_in(&file));
        std::fs::write(&file, "broken").unwrap();
        assert!(!opening_in(&file));
        std::fs::remove_dir_all(&r).unwrap();
    }
    #[test]
    fn notes_stay_small_and_on_one_line() {
        let r = room("notes");
        let file = r.join("notes.txt");
        note_in(&file, "one\ntwo");
        assert!(std::fs::read_to_string(&file).unwrap().ends_with(" one two\n"));
        for _ in 0..400 { note_in(&file, &"long ".repeat(200)); }
        let size = |f: &Path| std::fs::metadata(f).unwrap().len();
        assert!(size(&file) < MOST + 800 && size(&before(&file)) < MOST + 800);
        std::fs::remove_dir_all(&r).unwrap();
    }
}
