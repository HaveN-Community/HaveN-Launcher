//! The launcher renews itself. Once a day it asks its own page on GitHub for the newest version, gets it, and looks at it closely. When the
//! player says so, the two change places in one step: so there is a whole launcher at every moment. The one from before is kept, and comes
//! back by itself if the new one does not open. Asked is a plain file on GitHub; nothing about the player goes with it.

use crate::own::Release;
use crate::{copies, mac, meter, off_main, Turn};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::ffi::CString;
use std::os::unix::{ffi::OsStrExt, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter};

type Answer<T> = Result<T, String>;

pub const PAGE: &str = "https://github.com/HaveN-Community/HaveN-Launcher-Mac/releases/latest";
const MINE: &str = env!("CARGO_PKG_VERSION");
const NAME: &str = "HaveN Launcher.app";
const ID: &str = "gg.havenclash.launcher";
/// asked again after so many seconds
const OFTEN: u64 = 3 * 3600;
const MOVE: &str = "Move HaveN Launcher into your Applications folder first. Then it can renew itself.";
const WRONG: &str = "The new version is not whole, so I threw it away. Please try again later.";

/// latest.json, which lies beside each release (docs/make/latest.sh writes it)
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct News {
    pub version: String,
    /// the zip's checksum and how big it is. Its address is not told: it follows from the version
    pub sum: String,
    pub size: u64,
    /// the oldest macOS it runs on
    pub macos: String,
    /// what is new, in a few short lines
    #[serde(default)]
    pub new: Vec<String>,
}
fn numbers(v: &str) -> Option<Vec<u64>> {
    v.split('.').map(|p| p.parse().ok().filter(|_| p.len() < 6 && p.bytes().all(|b| b.is_ascii_digit()))).collect()
}
impl News {
    /// only something newer that runs here and is written as it should be is worth a word
    fn fits(&self, mine: &str, macos: &str) -> bool {
        let newer = numbers(&self.version).filter(|n| n.len() == 3) > numbers(mine);
        let runs = numbers(&self.macos).is_some_and(|least| numbers(macos).is_some_and(|has| has >= least));
        newer && runs && self.sum.len() == 64 && self.sum.bytes().all(|b| b.is_ascii_hexdigit()) && (1 << 20..300 << 20).contains(&self.size)
    }
    fn release(&self) -> Release {
        Release { link: format!("https://github.com/HaveN-Community/HaveN-Launcher-Mac/releases/download/v{0}/HaveN-Launcher-{0}.zip", self.version), sum: self.sum.to_lowercase(), size: self.size }
    }
}

/// what is remembered: when it asked, what it heard, and a version the player went back from
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Kept {
    asked: u64,
    news: Option<News>,
    left: Option<String>,
    /// the version that was put in place by itself: it gets this chance once, so that one which does not open can't come again and again
    tried: Option<String>,
}
fn folder() -> PathBuf {
    crate::home().join("Library/Application Support/HaveN Launcher")
}
fn kept() -> Kept {
    crate::safe::read(&folder().join("update.json")).unwrap_or_default()
}
fn keep(k: &Kept) {
    let _ = crate::safe::keep(&folder().join("update.json"), &json!(k));
}
fn ask() -> Option<News> {
    let list = format!("{PAGE}/download/latest.json");
    let out = Command::new("/usr/bin/curl").args(["-q", "-fsSL", "-m", "15", "--proto", "=https", "--proto-redir", "=https", "--max-filesize", "20000", &list]).output().ok()?;
    serde_json::from_slice(&out.stdout).ok()
}

/// this program's own folder, when it may be changed. Not where macOS put a copy because it was opened right out of the Downloads
fn place() -> Answer<PathBuf> {
    let app = std::env::current_exe().ok().and_then(|p| p.ancestors().nth(3).map(Path::to_path_buf)).filter(|p| p.extension().is_some_and(|x| x == "app"));
    app.filter(|p| !p.to_string_lossy().contains("/AppTranslocation/")).ok_or(MOVE.into())
}
/// where the new one waits: beside this one, so that both are on the same disk
fn beside(app: &Path) -> PathBuf {
    app.with_file_name(".HaveN Launcher new")
}
fn before() -> PathBuf {
    folder().join("before").join(NAME)
}
fn says(app: &Path, key: &str) -> String {
    let out = Command::new("/usr/bin/plutil").args(["-extract", key, "raw", "-o", "-"]).arg(app.join("Contents/Info.plist")).output();
    out.ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}
/// ours, of this version, and nothing in it was changed after it was made
fn whole(app: &Path, version: &str) -> bool {
    says(app, "CFBundleIdentifier") == ID && says(app, "CFBundleShortVersionString") == version && Command::new("/usr/bin/codesign").args(["--verify", "--deep", "--strict"]).arg(app).output().is_ok_and(|o| o.status.success())
}

/// for the page: a newer version (or null), whether it is here already, and the one from before
#[tauri::command]
pub async fn update_look(now: bool) -> Answer<Value> {
    off_main(move || Ok(look(now))).await
}
fn look(now: bool) -> Value {
    let (mut k, time) = (kept(), copies::now());
    // (a version that is only being made asks nobody)
    if !cfg!(debug_assertions) && (now || time.abs_diff(k.asked) > OFTEN) {
        if let Some(news) = ask() {
            (k.asked, k.news) = (time, Some(news));
            keep(&k);
        }
    }
    let old = Some(before()).filter(|b| b.is_dir()).map(|b| says(&b, "CFBundleShortVersionString"));
    let new = k.news.filter(|n| n.fits(MINE, &mac::system()) && (now || k.left.as_ref() != Some(&n.version)));
    let here = new.as_ref().is_some_and(|n| place().is_ok_and(|p| says(&beside(&p).join(NAME), "CFBundleShortVersionString") == n.version));
    json!({ "version": new.as_ref().map(|n| &n.version), "new": new.as_ref().map(|n| n.new.iter().take(6).map(|l| l.chars().take(160).collect::<String>()).collect::<Vec<_>>()), "ready": here, "before": old })
}

/// gets it. The page hears "update" with the percent
#[tauri::command]
pub async fn update_get(app: AppHandle) -> Answer<()> {
    static ONE: Mutex<()> = Mutex::new(());
    off_main(move || {
        let Ok(_one) = ONE.try_lock() else { return Err("One moment, I'm getting it already.".into()) };
        let news = kept().news.filter(|n| n.fits(MINE, &mac::system())).ok_or("There is nothing newer.")?;
        crate::ready::room_for(1)?;
        get(&news, &place()?, |done| {
            let _ = app.emit("update", (100 * done / news.size).min(100));
        })
    })
    .await
}
fn get(news: &News, app: &Path, mut tell: impl FnMut(u64)) -> Answer<()> {
    let (room, load) = (beside(app), folder().join("update"));
    std::fs::create_dir_all(&room).map_err(|_| MOVE.to_string())?;
    std::fs::create_dir_all(&load).map_err(|_| "I couldn't save that.".to_string())?;
    let done = (|| {
        let zip = load.join("launcher.zip");
        crate::own::load(&news.release(), &zip, &mut tell)?;
        let new = room.join(NAME);
        let _ = std::fs::remove_dir_all(&new);
        let out = Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(&zip).arg(&room).output().is_ok_and(|o| o.status.success());
        let _ = std::fs::remove_file(&zip);
        if out && whole(&new, &news.version) { Ok(()) } else { Err(WRONG.to_string()) }
    })();
    if done.is_err() {
        let _ = std::fs::remove_dir_all(&room);
    }
    done
}

/// the player pressed it: the new one takes this one's place and opens. Not while Minecraft runs
#[tauri::command]
pub async fn update_change(app: AppHandle, back: bool) -> Answer<()> {
    let turn = Turn::take()?;
    off_main(move || {
        let _turn = turn;
        if meter::running() {
            return Err("Close Minecraft first.".into());
        }
        let here = place()?;
        let new = beside(&here).join(NAME);
        if back {
            // (the one from before goes back beside this one first: the two can only change places on the same disk)
            let version = says(&before(), "CFBundleShortVersionString");
            let _ = std::fs::remove_dir_all(beside(&here));
            std::fs::create_dir_all(beside(&here)).map_err(|_| MOVE.to_string())?;
            let went = Command::new("/bin/mv").arg(before()).arg(&new).output().is_ok_and(|o| o.status.success());
            if !went || !whole(&new, &version) {
                return Err("The version from before is not whole any more.".into());
            }
            keep(&Kept { left: Some(MINE.into()), ..kept() });
        } else if !whole(&new, &says(&new, "CFBundleShortVersionString")) {
            let _ = std::fs::remove_dir_all(beside(&here));
            return Err(WRONG.into());
        }
        change(&here, &new, &folder().join("update"), &before(), false)?;
        app.exit(0);
        Ok(())
    })
    .await
}
/// the launcher is being opened, and a new version waits: it takes this one's place before anything is seen. True: then this one ends
pub fn begin() -> bool {
    let wished = crate::safe::read::<Value>(&folder().join("settings.json")).is_none_or(|v| v["updates"] != false);
    let (k, system) = (kept(), mac::system());
    let Some(new) = k.news.as_ref().filter(|n| wished && n.fits(MINE, &system) && k.left.as_ref() != Some(&n.version) && k.tried.as_ref() != Some(&n.version)).map(|n| n.version.clone()) else { return false };
    let Ok(here) = place() else { return false };
    let file = beside(&here).join(NAME);
    if !file.is_dir() || meter::running() || !whole(&file, &new) {
        return false;
    }
    keep(&Kept { tried: Some(new), ..k });
    change(&here, &file, &folder().join("update"), &before(), false).is_ok()
}
/// both change places in one step; then a little helper waits for this program to end, opens the new one, and goes back if it does not come
fn change(app: &Path, new: &Path, marks: &Path, kept: &Path, quiet: bool) -> Answer<()> {
    std::fs::create_dir_all(marks).map_err(|_| "I couldn't save that.".to_string())?;
    let _ = std::fs::remove_file(marks.join("opened"));
    let _ = std::fs::write(marks.join("waits"), "");
    swap(new, app)?;
    let helper = Command::new("/bin/sh").args(["-c", include_str!("update.sh"), "haven-update"]).arg(std::process::id().to_string()).arg(app).arg(new).arg(marks.join("opened")).arg(kept)
        .args([if quiet { "60" } else { "400" }, if quiet { "quiet" } else { "" }])
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0).spawn();
    helper.map(|_| ()).map_err(|_| {
        let _ = swap(new, app);
        "I couldn't change it. Please try again.".to_string()
    })
}
fn swap(one: &Path, other: &Path) -> Answer<()> {
    let [a, b] = [one, other].map(|p| CString::new(p.as_os_str().as_bytes()).unwrap_or_default());
    // SAFETY: two names that end with a zero
    if unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_SWAP) } == 0 {
        return Ok(());
    }
    // (what macOS says when it does not let one program change another's folder, "app management")
    let refused = std::io::Error::last_os_error().kind() == std::io::ErrorKind::PermissionDenied;
    Err(if refused { "macOS did not let me change the app. Get the new version from its page: it takes a minute.".into() } else { MOVE.into() })
}
/// the page is there, so this version opens well: the helper of an update waits for this
pub fn opened() {
    let marks = folder().join("update");
    let _ = std::fs::rename(marks.join("waits"), marks.join("opened"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn news(version: &str) -> News {
        News { version: version.into(), sum: "a".repeat(64), size: 16_000_000, macos: "15.0".into(), new: vec![] }
    }
    #[test]
    fn only_a_newer_one_that_runs_here_counts() {
        let yes = |n: News| n.fits("0.7.3", "26.6.2");
        assert!(yes(news("0.7.4")) && yes(news("0.10.0")) && yes(news("1.0.0")));
        assert!(!yes(news("0.7.3")) && !yes(news("0.6.9")) && !yes(news("0.8")) && !yes(news("")) && !yes(news("0.8.0/../x")) && !yes(news("0.8.+1")));
        assert!(!yes(News { macos: "27.0".into(), ..news("0.8.0") }) && yes(News { macos: "26.6".into(), ..news("0.8.0") }));
        assert!(!yes(News { sum: "x".repeat(64), ..news("0.8.0") }) && !yes(News { size: 5, ..news("0.8.0") }) && !yes(News { size: 1 << 40, ..news("0.8.0") }));
        assert_eq!(news("0.8.0").release().link, "https://github.com/HaveN-Community/HaveN-Launcher-Mac/releases/download/v0.8.0/HaveN-Launcher-0.8.0.zip");
    }

    /// a program that does nothing but say that it is there. LSUIElement: nobody sees it
    fn small(at: &Path, version: &str, mark: Option<&Path>) {
        let run = at.join("Contents/MacOS");
        std::fs::create_dir_all(&run).unwrap();
        std::fs::write(at.join("Contents/Info.plist"), format!("<?xml version=\"1.0\"?><plist version=\"1.0\"><dict><key>CFBundleIdentifier</key><string>{ID}</string><key>CFBundleExecutable</key><string>run</string><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleShortVersionString</key><string>{version}</string><key>LSUIElement</key><true/></dict></plist>")).unwrap();
        std::fs::write(run.join("run"), mark.map_or("#!/bin/sh\nexit 1\n".into(), |m| format!("#!/bin/sh\necho {version} > '{}'\n", m.display()))).unwrap();
        assert!(Command::new("/bin/chmod").arg("+x").arg(run.join("run")).status().unwrap().success());
        assert!(Command::new("/usr/bin/codesign").args(["--force", "--sign", "-"]).arg(at).output().unwrap().status.success());
    }
    #[test]
    fn a_changed_app_is_not_whole() {
        let r = std::env::temp_dir().join(format!("haven-whole-{}", std::process::id()));
        let app = r.join(NAME);
        small(&app, "0.8.0", None);
        let (fine, other) = (whole(&app, "0.8.0"), whole(&app, "0.8.1"));
        std::fs::write(app.join("Contents/MacOS/run"), "#!/bin/sh\necho evil\n").unwrap();
        let evil = whole(&app, "0.8.0");
        std::fs::remove_dir_all(&r).unwrap();
        assert_eq!((fine, other, evil), (true, false, false));
    }
    /// two small programs really change places, and the new one opens: bash t.sh the_whole_change --ignored --nocapture
    #[test]
    #[ignore = "opens two small programs nobody sees"]
    fn the_whole_change() {
        let r = std::env::temp_dir().join(format!("haven-change-{}", std::process::id()));
        let wait = |what: &str, until: &dyn Fn() -> bool| {
            let since = Instant::now();
            while !until() {
                assert!(since.elapsed() < Duration::from_secs(30), "{what}");
                std::thread::sleep(Duration::from_millis(50));
            }
        };
        for (opens, now) in [(true, "0.8.0"), (false, "0.7.3")] {
            let _ = std::fs::remove_dir_all(&r);
            let (app, marks, kept) = (r.join("Programs").join(NAME), r.join("update"), r.join("before").join(NAME));
            let new = beside(&app).join(NAME);
            std::fs::create_dir_all(&marks).unwrap();
            small(&app, "0.7.3", Some(&r.join("old opened")));
            small(&new, "0.8.0", opens.then(|| marks.join("opened")).as_deref());
            // (the helper waits for the end of the program that started it: here for one that is gone already)
            let mut gone = Command::new("/usr/bin/true").spawn().unwrap();
            let id = gone.id();
            gone.wait().unwrap();
            swap(&new, &app).unwrap();
            let mut c = Command::new("/bin/sh");
            c.args(["-c", include_str!("update.sh"), "haven-update"]).arg(id.to_string()).arg(&app).arg(&new).arg(marks.join("opened")).arg(&kept).args(["60", "quiet"]);
            assert!(c.status().unwrap().success());
            assert_eq!(says(&app, "CFBundleShortVersionString"), now);
            assert_eq!(kept.is_dir(), opens, "the one from before is kept only when the new one came");
            if !opens {
                wait("the old one opens again", &|| r.join("old opened").exists());
            }
            assert!(!beside(&app).exists(), "nothing is left beside it");
        }
        std::fs::remove_dir_all(&r).unwrap();
    }
}
