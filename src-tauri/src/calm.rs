//! Room for the other apps: while nobody can see Minecraft, it gets the Mac's full speed for only a part of the time.
//! What counts is whether the game's window can be seen, not whether it is in front: until 0.4.2 it was slowed as soon as another
//! app was in front, also when the player watched it beside that app, and then it stood at about 20 frames a second.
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

/// this thread only watches: macOS gives it the slow cores, so the fast ones stay with the game
pub fn aside() {
    extern "C" {
        fn pthread_set_qos_class_self_np(class: u32, priority: i32) -> i32;
    }
    // SAFETY: a plain call about the thread that makes it (0x11: QOS_CLASS_UTILITY)
    unsafe { pthread_set_qos_class_self_np(0x11, 0) };
}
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

/// decides from whether the game can be seen. It slows nothing before it saw the game's window once: if the Mac names it
/// in a way this does not know, the game simply stays quick
#[derive(Default)]
struct Rule {
    seen: bool,
    left: Option<Instant>,
}
impl Rule {
    fn slows(&mut self, seen: Option<bool>, now: Instant) -> bool {
        match seen {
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

/// a window on the screen: its program, its layer (0: a plain window), left, top, right, bottom
type Window = (i32, i32, [f64; 4]);
/// can any part of the game be seen? The windows come from the front to the back; one that covers the game whole hides it
fn visible(all: &[Window], game: i32) -> bool {
    all.iter().enumerate().any(|(k, (pid, layer, me))| {
        *pid == game && me[2] - me[0] > 200.0 && !all[..k].iter().any(|(other, l, it)| other != pid && l == layer && it[0] <= me[0] && it[1] <= me[1] && it[2] >= me[2] && it[3] >= me[3])
    })
}
/// the windows that are on the screen now, from the front to the back (macOS tells this without asking the player: no names, no
/// pictures). None: it did not say
fn windows() -> Option<Vec<Window>> {
    use objc2::{class, msg_send, runtime::AnyObject};
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGWindowListCopyWindowInfo(option: u32, relative: u32) -> *mut AnyObject;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(it: *const AnyObject);
    }
    objc2::rc::autoreleasepool(|_| {
        // SAFETY: the list is an array of dictionaries with these keys, and is given back at the end. A key that is not there is
        // null, and is not asked
        unsafe {
            let list = CGWindowListCopyWindowInfo(1 | 16, 0); // (on the screen, without the desktop)
            let all = list.as_ref()?;
            let of = |d: &AnyObject, key: &std::ffi::CStr| -> *mut AnyObject {
                let key: *mut AnyObject = msg_send![class!(NSString), stringWithUTF8String: key.as_ptr()];
                msg_send![d, objectForKey: key]
            };
            let number = |d: &AnyObject, key| -> Option<f64> { Some(msg_send![of(d, key).as_ref()?, doubleValue]) };
            let count: usize = msg_send![all, count];
            let mut told = Vec::with_capacity(count);
            for k in 0..count {
                let one: *mut AnyObject = msg_send![all, objectAtIndex: k];
                let read = || {
                    let d = one.as_ref()?;
                    let at = of(d, c"kCGWindowBounds").as_ref()?;
                    let (x, y, w, h) = (number(at, c"X")?, number(at, c"Y")?, number(at, c"Width")?, number(at, c"Height")?);
                    // (a window one can look through covers nothing)
                    let solid = number(d, c"kCGWindowAlpha")? > 0.99;
                    Some((number(d, c"kCGWindowOwnerPID")? as i32, number(d, c"kCGWindowLayer")? as i32, if solid { [x, y, x + w, y + h] } else { [x, y, x, y] }))
                };
                told.extend(read());
            }
            CFRelease(list);
            Some(told)
        }
    })
}

/// can the player see the game now? None: the Mac did not say
pub fn seen(pid: i32) -> Option<bool> {
    windows().map(|all| visible(&all, pid))
}

/// the same for a plain window of a program: what it draws over a game does not count
pub fn stands_open(pid: i32) -> Option<bool> {
    windows().map(|all| visible(&all.into_iter().filter(|w| w.1 == 0).collect::<Vec<_>>(), pid))
}

/// watches until the game is closed
pub fn watch() {
    let me = LAST.fetch_add(1, Ordering::SeqCst) + 1;
    if WATCH.compare_exchange(0, me, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return;
    }
    std::thread::spawn(move || {
        aside();
        let (mut rule, mut game, mut looked) = (Rule::default(), None, None::<Instant>);
        while WATCH.load(Ordering::SeqCst) == me {
            if looked.is_none_or(|t| t.elapsed() > Duration::from_secs(3)) {
                // (looking for a program by its name starts another one each time: a known one is only asked whether it lives)
                game = game.filter(|pid| crate::meter::held(*pid).is_some()).or_else(crate::meter::game);
                looked = Some(Instant::now());
            }
            let Some(pid) = game else {
                rule = Rule::default();
                CALM.store(false, Ordering::SeqCst);
                std::thread::sleep(Duration::from_secs(1));
                continue;
            };
            let calm = rule.slows(seen(pid), Instant::now());
            CALM.store(calm, Ordering::SeqCst);
            if !calm {
                slow(pid, false);
                std::thread::sleep(Duration::from_millis(300));
                continue;
            }
            // (looks four times a second whether it can be seen again)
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
    fn a_game_that_can_be_seen_is_never_slowed() {
        let (game, other) = ((7, 0, [100.0, 100.0, 900.0, 700.0]), |r| (8, 0, r));
        let (beside, half, whole) = (other([900.0, 0.0, 1500.0, 700.0]), other([0.0, 0.0, 500.0, 900.0]), other([0.0, 0.0, 1500.0, 900.0]));
        assert!(visible(&[game], 7) && visible(&[beside, game], 7) && visible(&[half, game], 7), "another app in front, but the game can be seen");
        assert!(visible(&[(8, 25, whole.2), game], 7), "the menu bar's layer covers nothing");
        assert!(visible(&[game, whole], 7), "the game is in front");
        assert!(!visible(&[whole, game], 7), "covered whole");
        assert!(!visible(&[half, beside], 7), "in the Dock, or on another desktop");
        assert!(!visible(&[(7, 0, [0.0, 0.0, 40.0, 40.0])], 7), "a helper window is no game");
    }

    #[test]
    fn the_mac_tells_its_windows() {
        // (it may have none, on a Mac without a screen; it must not fall over)
        assert!(windows().is_none_or(|all| all.iter().all(|(pid, _, _)| *pid > 0)));
    }

    #[test]
    fn slows_only_a_game_that_was_left() {
        let (mut r, t) = (Rule::default(), Instant::now());
        let at = |s| t + Duration::from_secs(s);
        assert!(!r.slows(Some(false), at(0)) && !r.slows(Some(false), at(60)), "never seen: left alone");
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
