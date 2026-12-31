//! Room for the other apps: while another app is in front, Minecraft gets the Mac's full speed for only a part of the time.
//! Fewer frames are started, so the graphics part has less to do too. (macOS slows a whole program with one call, and takes it
//! back with the same call; all the time would be about 14 times slower, too much for a game that is still connected)

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

extern "C" {
    fn setpriority(which: i32, who: u32, value: i32) -> i32;
}
const PROCESS: i32 = 4; // PRIO_DARWIN_PROCESS
const BACKGROUND: i32 = 0x1000; // PRIO_DARWIN_BG
const ROUND: Duration = Duration::from_millis(80);
const FULL: Duration = Duration::from_millis(40);
/// the game is left alone this long after one leaves it: a quick look at another app costs nothing
const PATIENCE: Duration = Duration::from_secs(2);

/// whether the game runs slowed down right now
pub static CALM: AtomicBool = AtomicBool::new(false);
/// each watcher has its number, 0: none. So a switch turned off and on again never leaves two of them
static WATCH: AtomicU32 = AtomicU32::new(0);
static LAST: AtomicU32 = AtomicU32::new(0);

fn slow(pid: i32, yes: bool) -> bool {
    // SAFETY: a plain call without memory; it answers an error for a program that is gone
    unsafe { setpriority(PROCESS, pid as u32, if yes { BACKGROUND } else { 0 }) == 0 }
}
/// the full speed again, however the launcher ended before
pub fn back() {
    if let Some(pid) = crate::meter::game() {
        slow(pid, false);
    }
    CALM.store(false, Ordering::SeqCst);
}
pub fn stop() {
    WATCH.store(0, Ordering::SeqCst);
}

/// decides from what is in front. It slows nothing before it saw the game itself in front once: if the Mac names the game's
/// window in a way this does not know, the game simply stays quick
#[derive(Default)]
struct Rule {
    seen: bool,
    left: Option<Instant>,
}
impl Rule {
    fn slows(&mut self, in_front: Option<bool>, now: Instant) -> bool {
        match in_front {
            Some(true) => {
                self.seen = true;
                self.left = None;
                false
            }
            Some(false) if self.seen => now.duration_since(*self.left.get_or_insert(now)) >= PATIENCE,
            _ => false,
        }
    }
}

/// watches until the game is closed. `front` tells the program in front
pub fn watch(front: impl Fn() -> Option<i32> + Send + 'static) {
    let me = LAST.fetch_add(1, Ordering::SeqCst) + 1;
    if WATCH.compare_exchange(0, me, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return;
    }
    std::thread::spawn(move || {
        let (mut rule, mut game, mut looked) = (Rule::default(), None, None::<Instant>);
        while WATCH.load(Ordering::SeqCst) == me {
            if looked.is_none_or(|t| t.elapsed() > Duration::from_secs(3)) {
                game = crate::meter::game();
                looked = Some(Instant::now());
            }
            let Some(pid) = game else {
                rule = Rule::default();
                CALM.store(false, Ordering::SeqCst);
                std::thread::sleep(Duration::from_secs(1));
                continue;
            };
            let calm = rule.slows(front().map(|p| p == pid), Instant::now());
            CALM.store(calm, Ordering::SeqCst);
            if !calm {
                slow(pid, false);
                std::thread::sleep(Duration::from_millis(300));
                continue;
            }
            // (looks at what is in front four times a second)
            for _ in 0..3 {
                std::thread::sleep(FULL);
                slow(pid, true);
                std::thread::sleep(ROUND - FULL);
                slow(pid, false);
            }
        }
        back();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slows_only_a_game_that_was_left() {
        let (mut r, t) = (Rule::default(), Instant::now());
        let at = |s| t + Duration::from_secs(s);
        assert!(!r.slows(Some(false), at(0)) && !r.slows(Some(false), at(60)), "never seen in front: left alone");
        assert!(!r.slows(Some(true), at(61)));
        assert!(!r.slows(Some(false), at(62)) && !r.slows(Some(false), at(63)));
        assert!(r.slows(Some(false), at(65)));
        assert!(!r.slows(None, at(66)), "not known: quick");
        assert!(!r.slows(Some(true), at(67)));
        assert!(!r.slows(Some(false), at(68)), "patience starts again");
    }

    #[test]
    fn a_program_is_slowed_and_quick_again() {
        // (a program that only calculates: one that mostly calls the system, like `yes`, is measured by how busy the Mac is)
        let mut busy = std::process::Command::new("/bin/sh").args(["-c", "while :; do :; done"]).spawn().unwrap();
        let pid = busy.id() as i32;
        extern "C" {
            fn proc_pid_rusage(pid: i32, flavor: i32, into: *mut std::ffi::c_void) -> i32;
        }
        let done = || {
            let mut all = [0u64; 64];
            // SAFETY: flavor 4 fills fewer than 64 numbers; number 31 counts the instructions
            unsafe { proc_pid_rusage(pid, 4, all.as_mut_ptr().cast()) };
            all[31]
        };
        let work = || {
            std::thread::sleep(Duration::from_millis(100));
            let before = done();
            std::thread::sleep(Duration::from_millis(200));
            done() - before
        };
        // (five rounds, the middle one counts: another program can take the processor away for a moment)
        let (mut quick, mut slowed) = (vec![], vec![]);
        for _ in 0..5 {
            assert!(slow(pid, false));
            quick.push(work());
            assert!(slow(pid, true));
            slowed.push(work());
        }
        let _ = (busy.kill(), busy.wait());
        quick.sort_unstable();
        slowed.sort_unstable();
        assert!(slowed[2] * 2 < quick[2], "{quick:?} {slowed:?}");
        assert!(!slow(pid, true), "a program that is gone");
    }
}
