//! The launcher's own engine: a copy of the part of Blockintosh that runs Minecraft, without its window and its program.
//! Blockintosh is open source (AGPL-3.0) and may be copied and changed as long as the source is open too: this launcher's is,
//! CHANGES below are all the changes, and they are written into the copy as well. Somebody who has Blockintosh gets a copy of
//! theirs (it takes no room on the disk); somebody who has not gets its official release, checked before it is used.
//! The worlds, the packs and the sign-in stay where they are: both use the same ones.

use crate::engine::Engine;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// goes up when CHANGES changes: then the copy is made anew
const ROUND: u64 = 4;
/// a copy without this change is not used
const NEEDED: &str = "no extra backups";
/// what it can do then, the file, the words there now, and ours
const CHANGES: [(&str, &str, &str, &str); 6] = [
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
    // our part of the game's menu page (menu.rs) is laid over the game that is put together in memory; the installed one is not touched
    (
        "menu",
        "wine-handoff.py",
        "link_assets(game, stage)\nimport launcher_enhancements\n",
        "link_assets(game, stage)\n# added by HaveN Launcher, 2026-12-31: the realm's look for the menu page. Only here, in this put together copy in memory\ndef haven_lay(ours, there):\n    if there.is_symlink():\n        real = there.resolve()\n        there.unlink()\n        there.mkdir()\n        link_assets(real, there)\n    for one in ours.iterdir():\n        if one.name == 'assets':\n            continue\n        spot = there / one.name\n        if spot.is_symlink():\n            spot.unlink()\n        if not spot.exists():\n            spot.symlink_to(one, target_is_directory=one.is_dir())\nhaven_menu = Path(os.environ.get('HAVEN_MENU') or '/nowhere')\nif (haven_menu / 'index.html').is_file() and (game / 'data/gui/dist/hbui/index.html').is_file():\n    for haven_part in ('data', 'data/gui', 'data/gui/dist'):\n        haven_lay(Path('/var/empty'), stage / haven_part)\n    haven_lay(haven_menu, stage / 'data/gui/dist/hbui')\n    if (haven_menu / 'assets').is_dir():\n        haven_lay(haven_menu / 'assets', stage / 'data/gui/dist/hbui/assets')\n    print('HaveN menu: laid in.', flush=True)\nimport launcher_enhancements\n",
    ),
];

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
    let _ = std::fs::create_dir_all(folder());
    std::fs::write(folder().join("engine-of"), if own { "own" } else { "blockintosh" }).map_err(|_| "I couldn't save that.".into())
}

fn told(place: &Path) -> Value {
    std::fs::read(place.join("engine.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
/// what this copy can do more than the original
pub fn can(place: &Path, what: &str) -> bool {
    told(place)["can"].as_array().is_some_and(|c| c.iter().any(|w| w == what))
}
fn build(app: &Path) -> Option<u64> {
    let v: Value = serde_json::from_slice(&std::fs::read(app.join("Contents/Resources/backend/bundle.json")).ok()?).ok()?;
    v["build"].as_str()?.parse().ok()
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
    make(from.app(), &place()).map(|_| true)
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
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
        std::fs::write(new.join("CHANGED.txt"), "This is a changed copy of a part of Blockintosh (https://github.com/multision/BedrockOnMacOS, AGPL-3.0), made by HaveN Launcher.\nChanged: scripts/launch-experiment.py, scripts/wine-handoff.py and scripts/launcher_transition.py. The changes are marked there. All of them, and their source: src/own.rs of HaveN Launcher.\nIt is not Blockintosh, and its makers have nothing to do with it.\n").map_err(wrong)?;
        std::fs::write(new.join("engine.json"), json!({ "round": ROUND, "can": can }).to_string()).map_err(wrong)?;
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
    let mut load = Command::new("/usr/bin/curl").args(["-fsSL", "--retry", "3", "-C", "-", "-o"]).arg(&part).arg(&r.link).spawn().map_err(|_| "I couldn't start the download.".to_string())?;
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
                if CHANGES[..k].iter().any(|c| c.1 == *file) {
                    continue;
                }
                std::fs::write(scripts.join(file), if words { format!("before\n{now}after\n") } else { "other words\n".into() }).unwrap();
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
        assert!(can(&place, "quick") && can(&place, "realm") && can(&place, "join") && !can(&place, "fly"));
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
        assert!(can(&place, "quick") && can(&place, "realm") && can(&place, NEEDED));
        for (_, file, ..) in CHANGES {
            let file = place.join("Contents/Resources/backend/scripts").join(file);
            assert!(Command::new("/usr/bin/python3").arg("-c").arg("import ast,sys; ast.parse(open(sys.argv[1]).read())").arg(&file).status().unwrap().success(), "{file:?}");
        }
        let me = Engine::at(&place).unwrap().session().unwrap();
        println!("version {} | signed in {} | store {} | game {} | {}", Engine::at(&place).unwrap().version, me["signedIn"], me["store"], me["game"], me["backend"]);
        assert_eq!(me["signedIn"], true);
    }
}
