//! The launcher's own engine: a copy of the part of Blockintosh that runs Minecraft, without its window and its program.
//! Blockintosh is open source (AGPL-3.0) and may be copied and changed as long as the source is open too: this launcher's is,
//! CHANGES below are all the changes, and they are written into the copy as well. Somebody who has Blockintosh gets a copy of
//! theirs (it takes no room on the disk); somebody who has not gets its official release, checked before it is used.
//! The worlds, the packs and the sign-in stay where they are: both use the same ones.

use crate::engine::Engine;
use serde_json::{json, Value};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// goes up when CHANGES or the cures (cures.rs) change: then the copy is made anew
const ROUND: u64 = 5;
/// a copy without this change is not used
const NEEDED: &str = "no extra backups";
/// what it can do then, the file, the words there now, and ours
const CHANGES: [(&str, &str, &str, &str); 11] = [
    // it keeps a backup of its settings whenever another version starts, and throws the oldest away. The same version from
    // another folder is no other version: without this the copy and Blockintosh would push the player's real backups out
    (
        NEEDED,
        "launcher_transition.py",
        "    previous = recorded.get('identity') if isinstance(recorded, dict) else None\n",
        "    previous = recorded.get('identity') if isinstance(recorded, dict) else None\n    # added by HaveN Launcher, 2026-12-30: this same version in another folder needs no backup\n    if isinstance(previous, dict) and all(previous.get(k) == current.get(k) for k in ('version', 'build')):\n        return None\n",
    ),
    // Wine asks a helper program for every wait between two threads. Its own faster way is built in; the switch for it was fixed to off
    (
        "quick",
        "launch-experiment.py",
        "    if args.engine == ENGINE and args.wine is None:\n        env['WINEMSYNC'] = '0'\n",
        "    if args.engine == ENGINE and args.wine is None:\n        # changed by HaveN Launcher, 2026-12-30: the player may choose the faster way\n        env['WINEMSYNC'] = '1' if env.get('HAVEN_MSYNC') == '1' else '0'\n",
    ),
    // the game takes a link at its start, as from a web page; only the one for the Editor was let through
    (
        "realm",
        "wine-handoff.py",
        "        raise SystemExit('Invalid Editor activation URI.')\n    command.append(editor_uri)\n",
        "        raise SystemExit('Invalid Editor activation URI.')\n    command.append(editor_uri)\n# added by HaveN Launcher, 2026-12-30: straight into the player's realm\nhaven_realm = env.get('HAVEN_REALM', '')\nif not editor_uri and haven_realm.isascii() and haven_realm.isdigit() and len(haven_realm) <= 20:\n    command.append('minecraft://connectToRealm/?realmId=' + haven_realm)\n",
    ),
    // the same for a friend's world. It stands behind the change above, and needs it
    (
        "join",
        "wine-handoff.py",
        "    command.append('minecraft://connectToRealm/?realmId=' + haven_realm)\n",
        "    command.append('minecraft://connectToRealm/?realmId=' + haven_realm)\n# added by HaveN Launcher, 2026-12-30: straight into a friend's world. The form is Microsoft's own for games\nimport re as haven_re\nhaven_join = env.get('HAVEN_JOIN', '')\nif not editor_uri and not haven_realm and haven_re.fullmatch(r'ms-xbl-multiplayer://activityHandleJoin\\?[A-Za-z0-9=&-]{1,300}', haven_join):\n    command.append(haven_join)\n",
    ),
    // and for one of the player's own worlds. It stands behind the change above, and needs it
    (
        "load",
        "wine-handoff.py",
        "haven_join):\n    command.append(haven_join)\n",
        "haven_join):\n    command.append(haven_join)\n# added by HaveN Launcher, 2026-12-30: straight into one of the player's own worlds, with the link Microsoft describes for makers\nhaven_load = env.get('HAVEN_LOAD', '')\nif not editor_uri and not haven_realm and not haven_join and haven_re.fullmatch(r'minecraft://\\?load=[A-Za-z0-9=%_-]{1,300}', haven_load):\n    command.append(haven_load)\n",
    ),
    // the guard for the game's window (window.rs) goes into the game beside Blockintosh's own helper, if its file is there
    (
        "window",
        "wine-handoff.py",
        "    wine_env = launcher_video.wine_environment(picker_env)\n",
        "    wine_env = launcher_video.wine_environment(picker_env)\n    # added by HaveN Launcher, 2026-12-31: mends the window's size after full screen\n    haven_window = wine_env.pop('HAVEN_WINDOW', '')\n    if haven_window and ':' not in haven_window and Path(haven_window).is_file():\n        wine_env['DYLD_INSERT_LIBRARIES'] = ':'.join(filter(None, [wine_env.get('DYLD_INSERT_LIBRARIES'), haven_window]))\n",
    ),
    // a realm's number comes too early for the game (realms.py, way_in); with the realm's invite it asks first and then goes in.
    // The form is Microsoft's own, from its page for makers. It stands behind the change above, and needs it
    (
        INVITE,
        "wine-handoff.py",
        "haven_load):\n    command.append(haven_load)\n",
        "haven_load):\n    command.append(haven_load)\n# added by HaveN Launcher, 2026-12-31: into a realm with its invite, which the game can take at its start\nhaven_invite = env.get('HAVEN_INVITE', '')\nif not editor_uri and not haven_realm and not haven_join and not haven_load and haven_re.fullmatch(r'[A-Za-z0-9_-]{6,32}', haven_invite):\n    command.append('minecraft://acceptRealmInvite?inviteID=' + haven_invite)\n",
    ),
    // one of the servers the player wrote down (servers.rs), with the link Microsoft describes. It stands behind the change above, and needs it
    (
        SERVER,
        "wine-handoff.py",
        "    command.append('minecraft://acceptRealmInvite?inviteID=' + haven_invite)\n",
        "    command.append('minecraft://acceptRealmInvite?inviteID=' + haven_invite)\n# added by HaveN Launcher, 2026-12-31: to a server the player wrote down\nhaven_server = env.get('HAVEN_SERVER', '')\nif not editor_uri and not haven_realm and not haven_join and not haven_load and not haven_invite and haven_re.fullmatch(r'minecraft://connect\\?serverUrl=[a-z0-9.-]{1,253}&serverPort=[0-9]{1,5}', haven_server):\n    command.append(haven_server)\n",
    ),
    // straight to its Play page, for one of the player's own worlds (menus.rs, world.js): Minecraft 26.71 takes no link to a world any more. It stands
    // behind the change above, and needs it
    (
        PLAY,
        "wine-handoff.py",
        "haven_server):\n    command.append(haven_server)\n",
        "haven_server):\n    command.append(haven_server)\n# added by HaveN Launcher, 2027-01-01: to the page with the worlds\nif env.get('HAVEN_PLAY') == '1' and not any([editor_uri, haven_realm, haven_join, haven_load, haven_invite, haven_server]):\n    command.append('minecraft://openServersTab')\n",
    ),
    // the newer menus in HaveN's look (menus.rs): our copies of a few files lie beside the game's own ones for this one start
    (
        MENUS,
        "wine-handoff.py",
        "link_assets(game, stage)\n",
        "# added by HaveN Launcher, 2027-01-01: the newer menus in HaveN's look. They lie beside the game's own files for this one start; the game's folder stays as it is\nhaven_menus = Path(os.environ.get('HAVEN_MENUS') or '/var/empty')\nif haven_menus.is_dir() and haven_menus.name == game.name:\n    for haven_file in sorted(haven_menus.rglob('*')):\n        haven_place = stage / haven_file.relative_to(haven_menus)\n        if haven_file.is_file() and not haven_place.exists():\n            haven_place.parent.mkdir(parents=True, exist_ok=True)\n            haven_place.symlink_to(haven_file)\nlink_assets(game, stage)\n",
    ),
    // it put every game into macOS's full screen when its window first showed. The player asked for a window, always: the green button still leads there
    (
        WINDOW_FIRST,
        "launcher_video.py",
        "            env['BOM_METAL_FULLSCREEN'] = '1'\n",
        "            # changed by HaveN Launcher, 2027-01-01: the game starts in a window, never in full screen\n            env.pop('BOM_METAL_FULLSCREEN', None)\n",
    ),
];
const WINDOW_FIRST: &str = "window first";

const INVITE: &str = "invite";

const SERVER: &str = "server";

const MENUS: &str = "menus";

const PLAY: &str = "play";

/// A copy made by an older launcher gets a new change where it is: a whole new copy would be a download of 900 MB for players without Blockintosh
fn takes(place: &Path, what: &str) -> bool {
    if can(place, what) {
        return true;
    }
    let Some((_, file, now, ours)) = CHANGES.into_iter().find(|c| c.0 == what) else { return false };
    let file = place.join("Contents/Resources/backend/scripts").join(file);
    let Ok(text) = std::fs::read_to_string(&file) else { return false };
    if !text.contains(ours) && (text.matches(now).count() != 1 || crate::safe::write(&file, text.replace(now, ours).as_bytes()).is_err()) {
        return false;
    }
    let mut all = told(place);
    let Some(list) = all["can"].as_array_mut() else { return false };
    list.push(what.into());
    crate::safe::keep(&place.join("engine.json"), &all).is_ok()
}
pub fn takes_invites(place: &Path) -> bool {
    takes(place, INVITE)
}
pub fn takes_servers(place: &Path) -> bool {
    takes(place, INVITE) && takes(place, SERVER)
}
pub fn takes_play(place: &Path) -> bool {
    takes_servers(place) && takes(place, PLAY)
}
pub fn takes_menus(place: &Path) -> bool {
    takes(place, MENUS)
}
pub fn starts_in_a_window(place: &Path) -> bool {
    takes(place, WINDOW_FIRST)
}

/// the official release for players without Blockintosh, and the checksum its makers published with it
pub struct Release {
    pub link: String,
    pub sum: String,
    pub size: u64,
}
pub fn release() -> Release {
    Release {
        link: "https://github.com/multision/blockintosh-releases/releases/download/v0.7.1-beta.85/Blockintosh-0.7.1-build85.zip".into(),
        sum: "008b1fad1f27a7963ae6e88f353b028c2ec34aa24a83f679dfc201a78c511da6".into(),
        size: 914_248_642,
    }
}

fn folder() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Library/Application Support/HaveN Launcher")
}
pub fn place() -> PathBuf {
    folder().join("engine")
}

/// the player can go back to Blockintosh's own at any time; the launcher does it when a start with the copy fails
pub fn wanted() -> bool {
    std::fs::read_to_string(folder().join("engine-of")).map_or(true, |t| t.trim() != "blockintosh")
}
pub fn want(own: bool) -> Result<(), String> {
    crate::safe::write(&folder().join("engine-of"), if own { b"own" } else { b"blockintosh" }).map_err(|_| "I couldn't save that.".into())
}

fn told(place: &Path) -> Value {
    crate::safe::read(&place.join("engine.json")).unwrap_or_default()
}
/// what this copy can do more than the original
pub fn can(place: &Path, what: &str) -> bool {
    told(place)["can"].as_array().is_some_and(|c| c.iter().any(|w| w == what))
}
fn build(app: &Path) -> Option<u64> {
    let v: Value = serde_json::from_slice(&std::fs::read(app.join("Contents/Resources/backend/bundle.json")).ok()?).ok()?;
    v["build"].as_str()?.parse().ok()
}
/// where the engine's scripts lie ready to run. Each version has its own place, and what an older one left goes away
pub fn compiled(app: &Path) -> Option<PathBuf> {
    ready_code(&folder().join("compiled"), build(app)?)
}
fn ready_code(all: &Path, build: u64) -> Option<PathBuf> {
    let place = all.join(format!("{build}-{ROUND}"));
    if !place.is_dir() {
        let _ = std::fs::remove_dir_all(all);
        std::fs::create_dir_all(&place).ok()?;
    }
    Some(place)
}
/// no copy yet, a newer Blockintosh than the copy, or newer changes
fn due(app: &Path, place: &Path) -> bool {
    match (build(app), build(place)) {
        (Some(new), Some(old)) => new > old || new == old && told(place)["round"].as_u64() != Some(ROUND),
        (Some(_), None) => true,
        _ => false,
    }
}

/// the copy, while it is the same version as the Blockintosh beside it: two versions on the same worlds and settings are asking for trouble
pub fn mine(other: Option<&Engine>) -> Option<Engine> {
    let place = place();
    let fits = wanted() && build(&place).is_some() && other.is_none_or(|o| build(o.app()) == build(&place));
    fits.then(|| Engine::at(&place)).flatten()
}

/// makes the copy when it is due: not while the game runs, and never touching what it copies
pub fn renew() -> Result<bool, String> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock();
    let Some(from) = Engine::installed().filter(|e| e.supported() && wanted()) else { return Ok(false) };
    if !due(from.app(), &place()) || crate::meter::running() {
        return Ok(false);
    }
    // (a second launcher, perhaps of another version, does the same right now: then it is made once)
    let Some(_alone) = crate::safe::alone(&folder().join("engine.lock")) else { return Ok(false) };
    make(from.app(), &place())?;
    std::thread::spawn(move || {
        crate::calm::aside();
        prove(from.app(), &place());
        if let Some(e) = Engine::find() {
            e.warm();
        }
    });
    Ok(true)
}

/// the copy is made once more, whatever is the matter with it. Only for players with Blockintosh: the others get it from the internet again
pub fn anew() -> Result<(), String> {
    let from = Engine::installed().filter(|e| e.supported()).ok_or("There is nothing here to make it from.")?;
    let _alone = crate::safe::alone(&folder().join("engine.lock")).ok_or("Another launcher is working on it right now.")?;
    make(from.app(), &place())?;
    prove(from.app(), &place());
    want(true)
}

/// tries what was changed, after the window is there: whatever does not run goes back to what it was
fn prove(app: &Path, place: &Path) {
    let part = "Contents/Resources/backend";
    for cure in crate::cures::CURES.iter().filter(|c| can(place, c.what)) {
        if !crate::cures::runs(&place.join(part), cure) {
            crate::cures::undo(&place.join(part), &app.join(part), cure);
            let left: Vec<String> = told(place)["can"].as_array().into_iter().flatten().filter_map(|c| c.as_str()).filter(|c| *c != cure.what).map(Into::into).collect();
            let _ = crate::safe::keep(&place.join("engine.json"), &json!({ "round": ROUND, "can": left }));
        }
    }
}

/// Time Machine leaves this folder out: all of it can be got again, and it is 2.8 GB. The worlds are never in one of these.
/// (The same mark as `tmutil addexclusion` makes. That program may need 11 seconds for it, and the window would wait)
fn no_backup(folder: &Path) {
    const NAME: &std::ffi::CStr = c"com.apple.metadata:com_apple_backup_excludeItem";
    const MARK: &[u8] = b"bplist00_\x10\x11com.apple.backupd\x08\0\0\0\0\0\0\x01\x01\0\0\0\0\0\0\0\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x1c";
    if let Ok(path) = std::ffi::CString::new(folder.as_os_str().as_bytes()) {
        // SAFETY: two texts with an end, and as many bytes as MARK has
        unsafe { libc::setxattr(path.as_ptr(), NAME.as_ptr(), MARK.as_ptr().cast(), MARK.len(), 0, 0) };
    }
}

pub(crate) fn copy(from: &Path, to: &Path) -> Result<(), String> {
    // (-c: the same blocks on the disk, until one of the two changes. On a disk that can't do it, a real copy. -p keeps the
    // times: Wine sets Windows up again when those are new)
    let ok = |args: &[&str]| Command::new("/bin/cp").args(args).arg(from).arg(to).output().is_ok_and(|o| o.status.success());
    if ok(&["-cRp"]) {
        return Ok(());
    }
    let _ = std::fs::remove_dir_all(to);
    if ok(&["-Rp"]) { Ok(()) } else { Err("I couldn't copy the engine. Is your disk full?".into()) }
}

fn make(app: &Path, place: &Path) -> Result<(), String> {
    let wrong = |_| "I couldn't get the engine ready.".to_string();
    let new = place.with_extension("new");
    let _ = std::fs::remove_dir_all(&new);
    let done = (|| {
        std::fs::create_dir_all(new.join("Contents/Resources")).map_err(wrong)?;
        std::fs::create_dir_all(new.join("Contents/MacOS")).map_err(wrong)?;
        copy(&app.join("Contents/Resources/backend"), &new.join("Contents/Resources/backend"))?;
        copy(&app.join("Contents/MacOS/BedrockCredentials"), &new.join("Contents/MacOS/BedrockCredentials"))?;
        let mut can = vec![];
        for (what, file, now, ours) in CHANGES {
            let file = new.join("Contents/Resources/backend/scripts").join(file);
            let text = std::fs::read_to_string(&file).map_err(wrong)?;
            // (another version may have other words there: then the copy is without this one)
            if text.matches(now).count() == 1 {
                std::fs::write(&file, text.replace(now, ours)).map_err(wrong)?;
                can.push(what);
            } else if what == NEEDED {
                return Err("This Blockintosh is newer than this launcher knows.".into());
            }
        }
        // (Wine of another version, or a Mac that does not let it be signed: then the copy is without this one)
        can.extend(crate::cures::CURES.iter().filter(|c| crate::cures::apply(&new.join("Contents/Resources/backend"), c)).map(|c| c.what));
        std::fs::write(new.join("CHANGED.txt"), "This is a changed copy of a part of Blockintosh (https://github.com/multision/BedrockOnMacOS, AGPL-3.0), made by HaveN Launcher.\nChanged: scripts/launch-experiment.py, scripts/wine-handoff.py, scripts/launcher_transition.py and scripts/launcher_video.py. The changes are marked there. All of them, and their source: src/own.rs of HaveN Launcher.\nChanged in Wine 12.0-rc1 (LGPL-2.1 or later): wineserver (timers that never end) and x86_64-windows/ntdll.dll (small pieces of memory are kept). Both changes and their source code: src/cures.rs and docs/wine/ of HaveN Launcher, https://github.com/HaveN-Community/HaveN-Launcher-Mac\nIt is not Blockintosh, and its makers have nothing to do with it.\n").map_err(wrong)?;
        std::fs::write(new.join("engine.json"), json!({ "round": ROUND, "can": can }).to_string()).map_err(wrong)?;
        no_backup(&new);
        let old = place.with_extension("old");
        let _ = std::fs::remove_dir_all(&old);
        let _ = std::fs::rename(place, &old);
        std::fs::rename(&new, place).map_err(wrong)?;
        let _ = std::fs::remove_dir_all(&old);
        Ok(())
    })();
    if done.is_err() {
        let _ = std::fs::remove_dir_all(&new);
    }
    done
}

/// gets a file; what an earlier try has got already is kept, and a finished one is not asked for again
pub fn load(r: &Release, to: &Path, tell: &mut impl FnMut(u64)) -> Result<(), String> {
    let whole = |file: &Path| Command::new("/usr/bin/shasum").args(["-a", "256"]).arg(file).output().is_ok_and(|o| String::from_utf8_lossy(&o.stdout).split_whitespace().next() == Some(r.sum.as_str()));
    if to.exists() && whole(to) {
        return Ok(());
    }
    // (half a file carries its version in its name: what is left of an older one can't be gone on with, and curl would refuse for ever)
    let part = to.with_extension(r.sum.get(..12).unwrap_or(&r.sum));
    let done = || std::fs::rename(&part, to).map_err(|_| "I couldn't save that.".to_string());
    if part.exists() && whole(&part) {
        return done(); // (the launcher was closed in the very moment it had all of it)
    }
    let mut load = Command::new("/usr/bin/curl").args(["-q", "-fsSL", "--retry", "3", "--connect-timeout", "20", "--speed-limit", "200", "--speed-time", "60", "--proto", "=https,file", "--proto-redir", "=https", "-C", "-", "-o"]).arg(&part).arg(&r.link).spawn().map_err(|_| "I couldn't start the download.".to_string())?;
    let went = loop {
        tell(std::fs::metadata(&part).map_or(0, |m| m.len()));
        match load.try_wait() {
            Ok(Some(end)) => break end.success(),
            Ok(None) => std::thread::sleep(Duration::from_millis(400)),
            Err(_) => break false,
        }
    };
    if !went {
        return Err("The download stopped. Check your internet and try again: it goes on where it was.".into());
    }
    if !whole(&part) {
        let _ = std::fs::remove_file(&part);
        return Err("The download was broken, so I threw it away. Please try again.".into());
    }
    done()
}

/// for a player without Blockintosh: gets the release, and uses it only if it is exactly the one its makers published
pub fn fetch(r: &Release, place: &Path, mut tell: impl FnMut(u64)) -> Result<(), String> {
    let room = place.with_extension("load");
    std::fs::create_dir_all(&room).map_err(|_| "I couldn't save that.".to_string())?;
    let zip = room.join("engine.zip");
    load(r, &zip, &mut tell)?;
    let out = room.join("out");
    let _ = std::fs::remove_dir_all(&out);
    let fine = Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(&zip).arg(&out).output().is_ok_and(|o| o.status.success());
    let app = std::fs::read_dir(&out).ok().into_iter().flatten().flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "app"));
    let made = match app {
        Some(app) if fine => make(&app, place),
        _ => Err("I couldn't unpack the engine. Is your disk full?".into()),
    };
    if made.is_ok() {
        let _ = std::fs::remove_dir_all(&room);
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Room(PathBuf);
    impl Room {
        fn new(name: &str) -> Room {
            let r = std::env::temp_dir().join(format!("haven-own-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&r);
            std::fs::create_dir_all(&r).unwrap();
            Room(r)
        }
        /// a little Blockintosh with the two files this launcher changes
        fn app(&self, name: &str, build: &str, words: bool) -> PathBuf {
            let app = self.0.join(name);
            let scripts = app.join("Contents/Resources/backend/scripts");
            std::fs::create_dir_all(&scripts).unwrap();
            std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
            std::fs::write(app.join("Contents/MacOS/BedrockCredentials"), "x").unwrap();
            std::fs::write(app.join("Contents/Resources/backend/bundle.json"), format!(r#"{{"version":"0.7.1","build":"{build}"}}"#)).unwrap();
            // (a second change of a file stands behind the first one and finds its words there)
            for (k, (_, file, now, _)) in CHANGES.iter().enumerate() {
                if CHANGES[..k].iter().any(|c| c.1 == *file && c.3.contains(now)) {
                    continue;
                }
                let before = CHANGES[..k].iter().any(|c| c.1 == *file).then(|| std::fs::read_to_string(scripts.join(file)).unwrap()).unwrap_or_default();
                std::fs::write(scripts.join(file), if words { format!("{before}before\n{now}after\n") } else { "other words\n".into() }).unwrap();
            }
            app
        }
    }
    impl Drop for Room {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    const HOST: &str = "Contents/Resources/backend/scripts/launch-experiment.py";

    #[test]
    fn code_that_is_ready_belongs_to_one_version() {
        let r = Room::new("compiled");
        let all = r.0.join("compiled");
        let one = ready_code(&all, 85).unwrap();
        std::fs::write(one.join("a.pyc"), "x").unwrap();
        assert_eq!(ready_code(&all, 85).unwrap(), one);
        assert!(one.join("a.pyc").exists(), "kept for the next time");
        let two = ready_code(&all, 87).unwrap();
        assert!(two.is_dir() && !one.exists(), "another version never runs old code");
    }

    #[test]
    fn a_download_goes_on_and_an_older_one_is_not_in_its_way() {
        let r = Room::new("goes-on");
        let (there, to) = (r.0.join("there.zip"), r.0.join("here.zip"));
        std::fs::write(&there, "the new one, all of it").unwrap();
        let sum = String::from_utf8(Command::new("/usr/bin/shasum").args(["-a", "256"]).arg(&there).output().unwrap().stdout).unwrap()[..64].to_string();
        let (new, part) = (Release { link: format!("file://{}", there.display()), sum: sum.clone(), size: 1 }, to.with_extension(&sum[..12]));
        let get = |left: &[(&Path, &str)]| {
            let _ = std::fs::remove_file(&to);
            for (file, what) in left {
                std::fs::write(file, what).unwrap();
            }
            load(&new, &to, &mut |_| ()).unwrap();
            assert_eq!(std::fs::read_to_string(&to).unwrap(), "the new one, all of it");
            assert!(!part.exists());
        };
        get(&[]);
        get(&[(&part, "the new one, ")]);
        get(&[(&part, "the new one, all of it")]);
        get(&[(&to, "an older one that was longer than the new one is"), (&to.with_extension("0123456789ab"), "half of an older one, longer than the new one")]);
    }

    #[test]
    fn a_copy_is_changed_and_the_original_is_not() {
        let r = Room::new("copy");
        let (app, place) = (r.app("Blockintosh.app", "85", true), r.0.join("engine"));
        let before = std::fs::read_to_string(app.join(HOST)).unwrap();
        assert!(due(&app, &place));
        make(&app, &place).unwrap();
        assert!(can(&place, "quick") && can(&place, "realm") && can(&place, "join") && can(&place, "window") && !can(&place, "fly"));
        assert!(std::fs::read_to_string(place.join(HOST)).unwrap().contains("HAVEN_MSYNC"));
        assert_eq!(std::fs::read_to_string(app.join(HOST)).unwrap(), before);
        assert!(!due(&app, &place), "it is new");
        assert!(due(&r.app("Newer.app", "86", true), &place) && !due(&r.app("Older.app", "84", true), &place));
        // (other words in there: a copy without that change; without the needed one, none at all)
        let other = r.app("Other.app", "87", true);
        std::fs::write(other.join(HOST), "other words\n").unwrap();
        make(&other, &place).unwrap();
        assert!(!can(&place, "quick") && can(&place, "realm") && build(&place) == Some(87));
        assert!(make(&r.app("New.app", "88", false), &place).is_err() && make(&r.0.join("Nothing.app"), &place).is_err());
        assert_eq!(build(&place), Some(87), "a copy that failed leaves the old one");
        assert!(!place.with_extension("new").exists() && !place.with_extension("old").exists());
    }

    #[test]
    fn an_older_copy_learns_to_take_invites() {
        let r = Room::new("invite");
        let (app, place) = (r.app("Blockintosh.app", "85", true), r.0.join("engine"));
        make(&app, &place).unwrap();
        let script = place.join("Contents/Resources/backend/scripts/wine-handoff.py");
        let whole = std::fs::read_to_string(&script).unwrap();
        let of = |what: &str| CHANGES.iter().find(|c| c.0 == what).unwrap();
        let before = whole.replace(of(PLAY).3, of(PLAY).2);
        let middle = before.replace(of(SERVER).3, of(SERVER).2);
        let old = middle.replace(of(INVITE).3, of(INVITE).2);
        assert!(can(&place, INVITE) && can(&place, SERVER) && can(&place, PLAY) && whole != before && before != middle && middle != old);
        std::fs::write(&script, &old).unwrap();
        std::fs::write(place.join("engine.json"), json!({ "round": ROUND, "can": ["realm", "load"] }).to_string()).unwrap();
        assert!(takes_invites(&place) && takes_invites(&place));
        assert_eq!(std::fs::read_to_string(&script).unwrap(), middle);
        assert!(!can(&place, SERVER) && takes_servers(&place) && takes_servers(&place));
        assert_eq!(std::fs::read_to_string(&script).unwrap(), before);
        assert!(!can(&place, PLAY) && takes_play(&place) && takes_play(&place));
        assert_eq!(std::fs::read_to_string(&script).unwrap(), whole);
        // (one that knew neither learns both at once)
        std::fs::write(&script, &old).unwrap();
        std::fs::write(place.join("engine.json"), json!({ "round": ROUND, "can": ["realm", "load"] }).to_string()).unwrap();
        assert!(takes_play(&place) && can(&place, SERVER) && can(&place, INVITE) && can(&place, "realm"));
        assert_eq!(std::fs::read_to_string(&script).unwrap(), whole);
        assert!(can(&place, INVITE) && can(&place, "realm") && !due(&app, &place));
        // (and the menus, which stand in another place of it)
        let bare = whole.replace(of(MENUS).3, of(MENUS).2);
        std::fs::write(&script, &bare).unwrap();
        std::fs::write(place.join("engine.json"), json!({ "round": ROUND, "can": ["realm", "load", INVITE, SERVER, PLAY] }).to_string()).unwrap();
        assert!(bare != whole && !can(&place, MENUS) && takes_menus(&place) && takes_menus(&place) && can(&place, MENUS));
        assert_eq!(std::fs::read_to_string(&script).unwrap(), whole);
        // (an engine with other words in there stays as it is)
        std::fs::write(&script, "other words\n").unwrap();
        std::fs::write(place.join("engine.json"), json!({ "round": ROUND, "can": ["realm"] }).to_string()).unwrap();
        assert!(!takes_invites(&place) && !takes_servers(&place) && !takes_play(&place) && !takes_menus(&place) && !can(&place, INVITE));
        assert_eq!(std::fs::read_to_string(&script).unwrap(), "other words\n");
    }

    #[test]
    fn a_download_counts_only_if_it_is_the_right_one() {
        let r = Room::new("load");
        r.app("Blockintosh.app", "85", true);
        let zip = r.0.join("real.zip");
        assert!(Command::new("/usr/bin/ditto").args(["-c", "-k", "--keepParent"]).arg(r.0.join("Blockintosh.app")).arg(&zip).status().unwrap().success());
        let sum = String::from_utf8(Command::new("/usr/bin/shasum").args(["-a", "256"]).arg(&zip).output().unwrap().stdout).unwrap()[..64].to_string();
        let (place, link) = (r.0.join("engine"), format!("file://{}", zip.display()));
        let wrong = fetch(&Release { link: link.clone(), sum: "0".repeat(64), size: 1 }, &place, |_| ());
        assert!(wrong.unwrap_err().contains("broken") && !place.exists());
        assert!(fetch(&Release { link: "file:///nowhere/x.zip".into(), sum: sum.clone(), size: 1 }, &place, |_| ()).is_err());
        let mut seen = 0;
        fetch(&Release { link, sum, size: 1 }, &place, |n| seen = seen.max(n)).unwrap();
        assert!(can(&place, "realm") && build(&place) == Some(85) && !place.with_extension("load").exists());
    }

    /// against the real Blockintosh on this Mac: cargo test real_copy -- --ignored --nocapture
    #[test]
    #[ignore = "needs Blockintosh"]
    fn real_copy() {
        let r = Room::new("real");
        let from = Engine::installed().unwrap();
        let (place, since) = (r.0.join("engine"), std::time::Instant::now());
        make(from.app(), &place).unwrap();
        println!("copied in {:.1} s, can {}", since.elapsed().as_secs_f32(), told(&place)["can"]);
        assert!(can(&place, "quick") && can(&place, "realm") && can(&place, "window") && can(&place, NEEDED));
        let since = std::time::Instant::now();
        prove(from.app(), &place);
        println!("tried in {:.1} s", since.elapsed().as_secs_f32());
        assert!(can(&place, "timers") && can(&place, "memory"));
        let mark = Command::new("/usr/bin/tmutil").arg("isexcluded").arg(&place).output().unwrap();
        assert!(String::from_utf8_lossy(&mark.stdout).contains("[Excluded]"));
        for (_, file, ..) in CHANGES {
            let file = place.join("Contents/Resources/backend/scripts").join(file);
            assert!(Command::new("/usr/bin/python3").arg("-c").arg("import ast,sys; ast.parse(open(sys.argv[1]).read())").arg(&file).status().unwrap().success(), "{file:?}");
        }
        let me = Engine::at(&place).unwrap().session().unwrap();
        println!("version {} | signed in {} | store {} | game {} | {}", Engine::at(&place).unwrap().version, me["signedIn"], me["store"], me["game"], me["backend"]);
        assert_eq!(me["signedIn"], true);
    }
}
