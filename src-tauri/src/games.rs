//! What the launcher remembers about the games played on this Mac: how long each day, and how often one of them ended by itself. It stays on this Mac.

use crate::safe;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const DAYS: usize = 60;
const FALLS: usize = 20;
/// three of them in six hours are no chance any more
pub const MANY: usize = 3;
const SOON: u64 = 6 * 3600;

pub fn file() -> PathBuf {
    safe::folder().join("games.json")
}
#[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq)]
#[serde(default)]
struct Kept {
    /// the day's number, and how many seconds
    days: Vec<(i64, u64)>,
    /// when a game ended by itself (seconds since 1970)
    falls: Vec<u64>,
}
fn kept(file: &Path) -> Kept {
    safe::read(file).unwrap_or_default()
}

/// the number of this day, as the clock on the wall counts it
pub fn today() -> i64 {
    let now = crate::copies::now() as i64;
    #[cfg(unix)]
    let off = {
        // SAFETY: both are ours, and it fills the second
        unsafe {
            let mut t: libc::tm = std::mem::zeroed();
            libc::localtime_r(&(now as libc::time_t), &mut t);
            t.tm_gmtoff
        }
    };
    #[cfg(windows)]
    let off = crate::pc::off_utc();
    (now + off).div_euclid(86400)
}

/// the player closed it with the launcher's own button: then it did not end by itself
static ASKED: AtomicBool = AtomicBool::new(false);
pub fn asked_to_end() {
    ASKED.store(true, Ordering::SeqCst);
}
pub fn asked() -> bool {
    ASKED.load(Ordering::SeqCst)
}
/// (a new game: what was pressed before it does not count for it)
pub fn begins() {
    ASKED.store(false, Ordering::SeqCst);
}
/// a game is over. fell: it ended by itself
pub fn over(file: &Path, seconds: u64, fell: bool) {
    // (the word counts for this game alone, however it ended)
    let asked = ASKED.swap(false, Ordering::SeqCst);
    over_at(file, seconds, fell && !asked, today(), crate::copies::now());
}
fn over_at(file: &Path, seconds: u64, fell: bool, day: i64, now: u64) {
    let mut all = kept(file);
    match all.days.last_mut().filter(|d| d.0 == day) {
        Some(d) => d.1 += seconds,
        None => all.days.push((day, seconds)),
    }
    let old = all.days.len().saturating_sub(DAYS);
    all.days.drain(..old);
    if fell {
        all.falls.push(now);
        let old = all.falls.len().saturating_sub(FALLS);
        all.falls.drain(..old);
    } else if seconds >= 300 {
        all.falls.clear(); // (five minutes that ended well: whatever it was, it is over)
    }
    let _ = safe::keep(file, &json!(all));
}
/// seconds of today and of the last seven days
pub fn played(file: &Path) -> Value {
    played_at(file, today())
}
fn played_at(file: &Path, day: i64) -> Value {
    let all = kept(file).days;
    let sum = |from: i64| all.iter().filter(|d| d.0 >= from && d.0 <= day).map(|d| d.1).sum::<u64>();
    json!({ "today": sum(day), "week": sum(day - 6) })
}
/// how many ended by themselves in the last hours
pub fn fell(file: &Path) -> usize {
    fell_at(file, crate::copies::now())
}
fn fell_at(file: &Path, now: u64) -> usize {
    kept(file).falls.iter().filter(|t| now.saturating_sub(**t) < SOON).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_and_falls_are_counted() {
        let f = std::env::temp_dir().join(format!("haven-games-{}.json", std::process::id()));
        safe::forget(&f);
        assert_eq!((played_at(&f, 100), fell_at(&f, 5)), (json!({ "today": 0, "week": 0 }), 0));
        over_at(&f, 600, false, 93, 1000);
        over_at(&f, 60, false, 94, 1000);
        over_at(&f, 30, true, 100, 2000);
        over_at(&f, 40, true, 100, 2100);
        assert_eq!(played_at(&f, 100), json!({ "today": 70, "week": 130 }));
        assert_eq!(played_at(&f, 101), json!({ "today": 0, "week": 70 }));
        assert_eq!((fell_at(&f, 2200), fell_at(&f, 2050 + SOON), fell_at(&f, 2100 + SOON)), (2, 1, 0));
        // (a short game says nothing, a long one that ended well does)
        over_at(&f, 100, false, 100, 2300);
        assert_eq!(fell_at(&f, 2300), 2);
        over_at(&f, 400, false, 100, 2400);
        assert_eq!(fell_at(&f, 2400), 0);
        for d in 101..300 { over_at(&f, 1, true, d, 3000); }
        let all = kept(&f);
        assert_eq!((all.days.len(), all.falls.len()), (DAYS, FALLS));
        std::fs::write(&f, "broken").unwrap();
        assert_eq!(kept(&f).days.len(), DAYS, "what it held before");
        safe::forget(&f);
        // (closed with the button: no fall, and the word is used up with that game)
        asked_to_end();
        over(&f, 10, true);
        assert_eq!(fell(&f), 0);
        asked_to_end();
        over(&f, 10, false);
        over(&f, 10, true);
        assert_eq!(fell(&f), 1);
        // (pressed when no game was there, or in vain: it does not count for the next one)
        asked_to_end();
        begins();
        over(&f, 10, true);
        assert_eq!(fell(&f), 2);
        safe::forget(&f);
        assert!((20_000..40_000).contains(&today()));
    }
}
