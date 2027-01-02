//! Developer mode: the folders packs are made in (development_behavior_packs and development_resource_packs in com.mojang),
//! opened, exported, and filled from a file. Nothing is ever deleted: what an import replaces moves to a folder of its own.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const KINDS: [(&str, &str); 3] = [("bp", "development_behavior_packs"), ("rp", "development_resource_packs"), ("skin", "development_skin_packs")];
const MOST_FILES: usize = 20_000;
const MOST_BYTES: u64 = 2 << 30;
type Answer<T> = Result<T, String>;

/// JSON as Bedrock takes it: with comments, and with a mark at its beginning
pub(crate) fn manifest(folder: &Path) -> Option<Value> {
    json_of(&folder.join("manifest.json"))
}
pub(crate) fn json_of(file: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(file).ok()?;
    let (mut out, mut rest, mut quoted) = (String::with_capacity(text.len()), text.trim_start_matches('\u{feff}').chars().peekable(), false);
    while let Some(c) = rest.next() {
        match (c, rest.peek()) {
            ('\\', Some(_)) if quoted => out.extend([c, rest.next()?]),
            ('/', Some('/')) if !quoted => while rest.peek().is_some_and(|n| *n != '\n') { rest.next(); },
            ('/', Some('*')) if !quoted => { let mut last = ' '; for n in rest.by_ref().skip(1) { if last == '*' && n == '/' { break; } last = n; } }
            _ => { quoted ^= c == '"'; out.push(c); }
        }
    }
    serde_json::from_str(&out).ok()
}
pub(crate) fn version(v: &Value) -> String {
    match v {
        Value::Array(parts) => parts.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("."),
        other => other.as_str().unwrap_or("?").to_string(),
    }
}
pub(crate) fn kind(m: &Value) -> Option<&'static str> {
    let types: Vec<_> = m["modules"].as_array()?.iter().filter_map(|x| x["type"].as_str()).collect();
    let has = |list: &[&str]| types.iter().any(|t| list.contains(t));
    if has(&["data", "script", "javascript"]) { Some("bp") } else if has(&["resources"]) { Some("rp") } else if has(&["skin_pack"]) { Some("skin") } else { None }
}
/// a name that is safe as a file's name; §-colours go
pub(crate) fn clean(name: &str) -> String {
    let mut out = String::new();
    let mut letters = name.chars();
    while let Some(c) = letters.next() {
        match c {
            '§' => { letters.next(); }
            c if c.is_alphanumeric() || " -_.()+".contains(c) => out.push(c),
            _ => {}
        }
    }
    let out: String = out.trim().trim_start_matches('.').chars().take(60).collect();
    if out.is_empty() { "pack".into() } else { out }
}
pub(crate) fn free(place: &Path, name: &str, end: &str) -> PathBuf {
    (1..).map(|n| place.join(if n == 1 { format!("{name}{end}") } else { format!("{name} {n}{end}") })).find(|p| !p.exists()).unwrap()
}
fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn folder(place: &Path, kind: &str) -> Answer<PathBuf> {
    KINDS.iter().find(|(k, _)| *k == kind).map(|(_, f)| place.join(f)).ok_or("There is no such folder.".into())
}
/// one pack's folder, by the name the page gives back; it can name nothing outside of the three folders
pub fn pack(place: &Path, kind: &str, name: &str) -> Answer<PathBuf> {
    let p = folder(place, kind)?.join(name);
    (!name.is_empty() && !name.contains('/') && !name.starts_with('.') && p.is_dir()).then_some(p).ok_or("This pack is not there any more.".into())
}

pub fn packs(place: &Path) -> Vec<Value> {
    let mut all = Vec::new();
    for (k, f) in KINDS {
        let mut dirs: Vec<_> = std::fs::read_dir(place.join(f)).into_iter().flatten().flatten().filter(|d| d.path().is_dir() && !d.file_name().to_string_lossy().starts_with('.')).collect();
        dirs.sort_by_key(|d| d.file_name());
        for d in dirs {
            let (path, m) = (d.path(), manifest(&d.path()));
            let h = m.as_ref().map(|m| &m["header"]);
            let icon = std::fs::read(path.join("pack_icon.png")).ok().filter(|b| b.len() < 400_000).map(|b| format!("data:image/png;base64,{}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b)));
            // (a name like "pack.name" stands in the pack's own texts: then the folder's name says more)
            let name = h.and_then(|h| h["name"].as_str()).filter(|n| *n != "pack.name").map(clean);
            all.push(json!({ "kind": k, "folder": d.file_name().to_string_lossy(), "name": name, "version": h.map(|h| version(&h["version"])), "id": h.map(|h| h["uuid"].clone()), "icon": icon, "fine": m.is_some() }));
        }
    }
    all
}

pub(crate) fn run(program: &str, args: &[&std::ffi::OsStr], at: Option<&Path>) -> Answer<String> {
    let mut c = crate::tools::program(program.strip_prefix("/usr/bin/").unwrap_or(program));
    c.args(args);
    if let Some(at) = at { c.current_dir(at); }
    let out = c.output().map_err(|_| "I couldn't do that.".to_string())?;
    // (zip and unzip answer 1 for a warning)
    if out.status.code().is_some_and(|code| code < 2) { Ok(String::from_utf8_lossy(&out.stdout).into_owned()) } else { Err("This file is broken or not a pack.".into()) }
}

/// what is in `at` goes into a zip, without what only a Mac or a maker's tools need. An archive that is there gets it too
pub(crate) fn zip(at: &Path, what: &std::ffi::OsStr, out: &Path) -> Answer<()> {
    #[cfg(not(windows))]
    {
        let args: Vec<std::ffi::OsString> = ["-r", "-q", "-X"].iter().map(|a| a.into()).chain([out.as_os_str().to_os_string(), what.to_os_string()]).chain(["-x", "*.DS_Store", "*/.git/*", ".git/*", "*/node_modules/*", "node_modules/*"].iter().map(|a| a.into())).collect();
        run("/usr/bin/zip", &args.iter().map(|a| a.as_os_str()).collect::<Vec<_>>(), Some(at))?;
    }
    // (tar knows zip too, but it can't put more into one that is there: whoever has several gives all of them at once, see export)
    #[cfg(windows)]
    run("tar", &["--format".as_ref(), "zip".as_ref(), "--exclude".as_ref(), ".git".as_ref(), "--exclude".as_ref(), "node_modules".as_ref(), "--exclude".as_ref(), ".DS_Store".as_ref(), "-cf".as_ref(), out.as_os_str(), what], Some(at))?;
    Ok(())
}

/// one pack becomes a .mcpack, several one .mcaddon with a folder for each
pub fn export(packs: &[PathBuf], into: &Path) -> Answer<PathBuf> {
    let first = packs.first().ok_or("There is no pack to export.")?;
    let m = manifest(first).ok_or("This pack's manifest.json can't be read.")?;
    let name = m["header"]["name"].as_str().filter(|n| *n != "pack.name").map(clean).unwrap_or_else(|| clean(&first.file_name().unwrap_or_default().to_string_lossy()));
    let out = free(into, &format!("{name} {}", version(&m["header"]["version"])), if packs.len() > 1 { ".mcaddon" } else { ".mcpack" });
    for p in packs {
        let (at, what) = if packs.len() > 1 { (p.parent(), p.file_name().unwrap_or_default().to_os_string()) } else { (Some(p.as_path()), ".".into()) };
        // ("./": a folder may begin with a dash)
        let what = if what == "." { what } else { Path::new(".").join(what).into_os_string() };
        zip(at.unwrap_or(p), &what, &out)?;
    }
    out.exists().then_some(out).ok_or("I couldn't write the file.".into())
}

/// why a file can't be opened, in words that help. (Only asked once it went wrong)
fn trouble(file: &Path) -> &'static str {
    use std::io::{ErrorKind, Read};
    let mut head = Vec::new();
    match std::fs::File::open(file).and_then(|f| f.take(512).read_to_end(&mut head)) {
        Err(e) if e.kind() == ErrorKind::NotFound => return "This file is not there any more. Download it again.",
        Err(e) if e.kind() == ErrorKind::PermissionDenied => return "Your Mac does not let me read this file. Put it on your Desktop, or allow HaveN Launcher under System Settings, Privacy & Security, Files & Folders.",
        Err(_) => return "I couldn't read this file.",
        Ok(_) => {}
    }
    let text = String::from_utf8_lossy(&head).trim_start_matches('\u{feff}').trim_start().to_lowercase();
    if head.is_empty() {
        "This file is empty. The download did not work, so try it again."
    } else if text.starts_with('<') {
        "This is a web page and not the pack. Go to the page of the pack again and press its real download button."
    } else if locked(&head) {
        "This file is locked with a password. I can't open it."
    } else if head.starts_with(b"PK") {
        "Only a part of this file is here. Download it again and wait until it is done."
    } else {
        "There is no pack in this file. Look for one that ends with .mcpack or .mcaddon."
    }
}
fn locked(head: &[u8]) -> bool {
    head.starts_with(b"PK\x03\x04") && head.get(6).is_some_and(|b| b & 1 == 1)
}

fn head(file: &Path) -> Vec<u8> {
    use std::io::Read;
    let mut head = Vec::new();
    let _ = std::fs::File::open(file).and_then(|f| f.take(8).read_to_end(&mut head));
    head
}
/// what is in an archive: one name a line. Nothing is opened
pub(crate) fn names(file: &Path) -> Answer<String> {
    let head = head(file);
    let (program, how) = if cfg!(windows) || head.starts_with(b"Rar!") || head.starts_with(b"7z\xbc\xaf") { ("tar", "-tf") } else { ("/usr/bin/unzip", "-Z1") };
    run(program, &[how.as_ref(), file.as_os_str()], None)
}
/// everything out of an archive, after a look at what it wants to write and where
pub(crate) fn unpack(file: &Path, into: &Path) -> Answer<()> {
    let (zip, tar) = ("unzip", "tar");
    let head = head(file);
    if locked(&head) {
        return Err(trouble(file).into());
    }
    // (some makers pack with RAR or 7z and only change the end of the name)
    let other = cfg!(windows) || head.starts_with(b"Rar!") || head.starts_with(b"7z\xbc\xaf");
    let why = |_| trouble(file).to_string();
    let names = if other { run(tar, &["-tf".as_ref(), file.as_os_str()], None) } else { run(zip, &["-Z1".as_ref(), file.as_os_str()], None) }.map_err(why)?;
    let bad = |n: &str| n.starts_with('/') || n.split(['/', '\\']).any(|p| p == "..") || n.contains(':');
    if names.lines().count() > MOST_FILES || names.lines().any(bad) {
        return Err("This file wants to write where it may not. I left it alone.".into());
    }
    let size = if other {
        let list = run(tar, &["-tvf".as_ref(), file.as_os_str()], None).map_err(why)?;
        list.lines().map(|l| l.split_whitespace().nth(4)?.parse::<u64>().ok()).try_fold(0u64, |a, n| a.checked_add(n?))
    } else {
        run(zip, &["-Zt".as_ref(), file.as_os_str()], None).map_err(why)?.split_once(" bytes uncompressed").and_then(|(a, _)| a.split(' ').next_back()?.parse().ok())
    };
    if size.is_none_or(|n| n > MOST_BYTES) {
        return Err("This file is too big.".into());
    }
    std::fs::create_dir_all(into).map_err(|_| "I couldn't unpack this file.".to_string())?;
    // (unzip knows only the usual way of packing. The Mac's other program knows the newer ones as well)
    if other || run(zip, &["-qq".as_ref(), "-o".as_ref(), file.as_os_str(), "-d".as_ref(), into.as_os_str()], None).is_err() {
        run(tar, &["-xf".as_ref(), file.as_os_str(), "-C".as_ref(), into.as_os_str()], None).map_err(why)?;
    }
    Ok(())
}
/// the packs in a folder; archives inside of an archive are opened too, once
pub(crate) fn found(at: &Path, deep: u8, all: &mut Vec<PathBuf>) -> Answer<()> {
    if at.join("manifest.json").is_file() {
        all.push(at.to_path_buf());
    }
    for e in std::fs::read_dir(at).into_iter().flatten().flatten() {
        let (p, t) = (e.path(), e.file_type().map_err(|_| "I couldn't read this file.".to_string())?);
        if t.is_symlink() {
            return Err("This file wants to write where it may not. I left it alone.".into());
        }
        let end = p.extension().map(|x| x.to_ascii_lowercase());
        if t.is_dir() {
            found(&p, deep, all)?;
        } else if deep == 0 && end.is_some_and(|x| x == "mcpack" || x == "zip") {
            let into = p.with_extension("unpacked");
            unpack(&p, &into)?;
            found(&into, 1, all)?;
        }
    }
    Ok(())
}

/// where an archive is opened, before anything of it goes into the game's folders
pub(crate) fn stage(kept: &Path) -> PathBuf {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    kept.join(format!(".new-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)))
}
/// one pack goes into its folder, over the one with the same id. What was there before is kept
pub(crate) fn settle(home: &Path, new: &Path, name: &str, m: &Value, kept: &Path) -> Answer<PathBuf> {
    let id = m["header"]["uuid"].as_str().unwrap_or("").to_lowercase();
    let old = std::fs::read_dir(home).into_iter().flatten().flatten().map(|d| d.path()).find(|d| !id.is_empty() && manifest(d).is_some_and(|o| o["header"]["uuid"].as_str().unwrap_or("").to_lowercase() == id));
    let to = old.clone().unwrap_or_else(|| free(home, name, ""));
    let away = old.map(|o| free(kept, &format!("{} {}", now(), o.file_name().unwrap_or_default().to_string_lossy()), ""));
    if away.as_ref().is_some_and(|a| std::fs::rename(&to, a).is_err()) {
        return Err("I couldn't move the old pack away, so I changed nothing.".into());
    }
    if std::fs::rename(new, &to).is_err() {
        if let Some(a) = away { let _ = std::fs::rename(a, &to); }
        return Err("I couldn't write into com.mojang.".into());
    }
    Ok(to)
}
/// a pack leaves the game's folder; it is kept with the replaced ones
pub(crate) fn away(pack: &Path, kept: &Path) -> Answer<()> {
    std::fs::rename(pack, free(kept, &format!("{} {}", now(), pack.file_name().unwrap_or_default().to_string_lossy()), "")).map_err(|_| "I couldn't move this pack away.".into())
}

/// puts a .mcpack, .mcaddon or .zip into the development folders. `kept`: where the launcher keeps what was there before
pub fn import(place: &Path, file: &Path, kept: &Path) -> Answer<Vec<String>> {
    let stage = stage(kept);
    let done = (|| {
        unpack(file, &stage)?;
        let mut all = Vec::new();
        found(&stage, 0, &mut all)?;
        // (a pack inside of a pack belongs to it)
        let tops: Vec<_> = all.iter().filter(|p| !all.iter().any(|q| *p != q && p.starts_with(q))).cloned().collect();
        let mut names = Vec::new();
        for new in tops {
            let Some((m, k)) = manifest(&new).and_then(|m| kind(&m).map(|k| (m, k))) else { continue };
            let home = folder(place, k)?;
            std::fs::create_dir_all(&home).map_err(|_| "I couldn't write into com.mojang.".to_string())?;
            let name = clean(m["header"]["name"].as_str().filter(|n| *n != "pack.name").unwrap_or("pack"));
            let end = if name.to_uppercase().ends_with(&k.to_uppercase()) { String::new() } else { format!(" {}", k.to_uppercase()) };
            let to = settle(&home, &new, &format!("{name}{end}"), &m, kept)?;
            names.push(format!("{} ({k})", to.file_name().unwrap_or_default().to_string_lossy()));
        }
        if names.is_empty() { Err("There is no behavior or resource pack in this file.".into()) } else { Ok(names) }
    })();
    let _ = std::fs::remove_dir_all(&stage);
    done
}

/// the newest change in the development folders: of what /reload reads (scripts, functions), and of everything else
pub fn changed(place: &Path) -> (Option<SystemTime>, Option<SystemTime>) {
    fn walk(at: &Path, code: &mut Option<SystemTime>, rest: &mut Option<SystemTime>) {
        for e in std::fs::read_dir(at).into_iter().flatten().flatten() {
            let (Ok(t), name) = (e.file_type(), e.file_name()) else { continue };
            if name.to_string_lossy().starts_with('.') || name == "node_modules" { continue; }
            if t.is_dir() { walk(&e.path(), code, rest); continue; }
            let when = e.metadata().ok().and_then(|m| m.modified().ok());
            let quick = Path::new(&name).extension().is_some_and(|x| x == "js" || x == "mcfunction");
            let slot = if quick { &mut *code } else { &mut *rest };
            *slot = (*slot).max(when);
        }
    }
    let (mut code, mut rest) = (None, None);
    for (_, f) in KINDS { walk(&place.join(f), &mut code, &mut rest); }
    (code, rest)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use std::process::Command;

    /// a real com.mojang, only read; what is packed and changed goes to OUT
    #[test]
    #[ignore = "needs PLACE and OUT"]
    fn real_packs() {
        let (place, out) = (PathBuf::from(std::env::var("PLACE").unwrap()), PathBuf::from(std::env::var("OUT").unwrap()));
        let all = packs(&place);
        for p in &all {
            println!("{} {} {} {} picture {}", p["kind"], p["name"], p["version"], p["fine"], p["icon"].as_str().map_or(0, str::len));
        }
        let ours: Vec<_> = all.iter().filter(|p| p["folder"].as_str().unwrap().starts_with("HaveN-Clash")).map(|p| pack(&place, p["kind"].as_str().unwrap(), p["folder"].as_str().unwrap()).unwrap()).collect();
        println!("changed {:?}", changed(&place));
        println!("packed {:?}", export(&ours, &out).unwrap());
        let text = std::fs::read_to_string(crate::inside::file(&place).unwrap()).unwrap();
        println!("now {:?}", crate::inside::read(&text));
        let plan = crate::mac::plans(&crate::mac::this_mac().1).into_iter().find(|p| p.id == "vibrant").unwrap();
        std::fs::write(out.join("options.txt"), crate::inside::change(&text, plan.inside.as_object().unwrap()).unwrap()).unwrap();
    }

    const BP: &str = "\u{feff}{ // mine\n \"header\": { \"name\": \"§aMy // Pack\", \"uuid\": \"AAAA\", \"version\": [1, 2, 3] }, /* two */ \"modules\": [{ \"type\": \"script\" }] }";
    const RP: &str = "{ \"header\": { \"name\": \"Looks RP\", \"uuid\": \"bbbb\", \"version\": \"0.0.1\" }, \"modules\": [{ \"type\": \"resources\" }] }";
    fn place(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("haven-dev-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        for f in ["mojang/development_behavior_packs/one", "mojang/development_resource_packs/two/textures", "kept", "out"] { std::fs::create_dir_all(p.join(f)).unwrap(); }
        std::fs::write(p.join("mojang/development_behavior_packs/one/manifest.json"), BP).unwrap();
        std::fs::write(p.join("mojang/development_behavior_packs/one/main.js"), "old").unwrap();
        std::fs::write(p.join("mojang/development_resource_packs/two/manifest.json"), RP).unwrap();
        std::fs::write(p.join("mojang/development_resource_packs/two/.DS_Store"), "x").unwrap();
        p
    }

    #[test]
    fn lists_packs() {
        let p = place("list");
        let all = packs(&p.join("mojang"));
        assert_eq!((all[0]["name"].as_str(), all[0]["version"].as_str(), all[0]["kind"].as_str()), (Some("My  Pack"), Some("1.2.3"), Some("bp")));
        assert_eq!((all[1]["folder"].as_str(), all[1]["version"].as_str(), all[1]["fine"].as_bool()), (Some("two"), Some("0.0.1"), Some(true)));
        assert!(pack(&p.join("mojang"), "bp", "one").is_ok());
        for bad in ["", "..", "../two", ".git", "nothing"] { assert!(pack(&p.join("mojang"), "bp", bad).is_err()); }
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn out_and_in_again() {
        let p = place("round");
        let (m, one, two) = (p.join("mojang"), p.join("mojang/development_behavior_packs/one"), p.join("mojang/development_resource_packs/two"));
        let both = export(&[one.clone(), two.clone()], &p.join("out")).unwrap();
        let single = export(std::slice::from_ref(&two), &p.join("out")).unwrap();
        assert_eq!((both.file_name().unwrap(), single.file_name().unwrap()), ("My  Pack 1.2.3.mcaddon".as_ref(), "Looks RP 0.0.1.mcpack".as_ref()));
        assert!(!run("/usr/bin/unzip", &["-Z1".as_ref(), both.as_os_str()], None).unwrap().contains("DS_Store"));
        // the same pack again takes the old one's folder, and the old one is kept
        std::fs::write(one.join("main.js"), "newer").unwrap();
        assert_eq!(import(&m, &both, &p.join("kept")).unwrap().len(), 2);
        assert_eq!(std::fs::read_to_string(one.join("main.js")).unwrap(), "old");
        let kept: Vec<_> = std::fs::read_dir(p.join("kept")).unwrap().flatten().map(|d| d.path()).collect();
        assert!(kept.len() == 2 && kept.iter().any(|k| std::fs::read_to_string(k.join("main.js")).is_ok_and(|t| t == "newer")), "{kept:?}");
        // a new one gets a folder with its name
        std::fs::remove_dir_all(&two).unwrap();
        assert_eq!(import(&m, &single, &p.join("kept")).unwrap(), ["Looks RP (rp)"]);
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn turns_bad_files_away() {
        let p = place("bad");
        std::fs::write(p.join("out/a.mcpack"), "not a zip").unwrap();
        assert!(import(&p.join("mojang"), &p.join("out/a.mcpack"), &p.join("kept")).is_err());
        // a path that climbs out, and a link to somewhere else
        std::fs::write(p.join("up.txt"), "x").unwrap();
        run("/usr/bin/zip", &["-q".as_ref(), "climb.zip".as_ref(), "../up.txt".as_ref()], Some(&p.join("out"))).unwrap();
        assert!(import(&p.join("mojang"), &p.join("out/climb.zip"), &p.join("kept")).unwrap_err().contains("may not"));
        std::os::unix::fs::symlink("/etc", p.join("mojang/development_resource_packs/two/textures/etc")).unwrap();
        run("/usr/bin/zip", &["-r".as_ref(), "-y".as_ref(), "-q".as_ref(), "../../../out/link.zip".as_ref(), ".".as_ref()], Some(&p.join("mojang/development_resource_packs/two"))).unwrap();
        assert!(import(&p.join("mojang"), &p.join("out/link.zip"), &p.join("kept")).unwrap_err().contains("may not"));
        assert_eq!(std::fs::read_dir(p.join("kept")).unwrap().count(), 0);
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn sees_changes() {
        let p = place("seen");
        let (code, rest) = changed(&p.join("mojang"));
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(p.join("mojang/development_behavior_packs/one/main.js"), "new").unwrap();
        let again = changed(&p.join("mojang"));
        assert!(again.0 > code && again.1 == rest && rest.is_some());
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn says_what_is_wrong_with_a_file() {
        let p = std::env::temp_dir().join(format!("haven-unpack-{}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        let made = Command::new("/usr/bin/python3").current_dir(&p).args(["-I", "-c", r#"
import zipfile
M = '{"header":{"name":"x"},"modules":[{"type":"resources"}]}'
def make(name, how):
    with zipfile.ZipFile(name, "w", how) as z:
        z.writestr("Sun/manifest.json", M); z.writestr("Sun/textures/a.png", "x" * 9000)
make("usual.mcpack", 8); make("newer.mcpack", 14); make("other.mcpack", 12)
d = open("usual.mcpack", "rb").read()
open("part.mcpack", "wb").write(d[:-40])
open("locked.mcpack", "wb").write(d[:6] + bytes([d[6] | 1]) + d[7:])
open("page.mcpack", "w").write("<!DOCTYPE html><html></html>")
open("empty.mcpack", "w").close()
open("words.mcpack", "w").write("hello")
with zipfile.ZipFile("out.mcpack", "w") as z: z.writestr("../evil.txt", "x")
"#]).status().unwrap();
        assert!(made.success());
        assert!(Command::new("/usr/bin/bsdtar").current_dir(&p).args(["--format=7zip", "-cf", "seven.mcpack", "usual.mcpack"]).status().unwrap().success());
        for name in ["usual", "newer", "other"] {
            let (into, mut all) = (p.join(name), Vec::new());
            unpack(&p.join(format!("{name}.mcpack")), &into).unwrap();
            found(&into, 0, &mut all).unwrap();
            assert_eq!((all.len(), std::fs::metadata(into.join("Sun/textures/a.png")).unwrap().len()), (1, 9000), "{name}");
        }
        let mut all = Vec::new();
        unpack(&p.join("seven.mcpack"), &p.join("seven")).unwrap();
        found(&p.join("seven"), 0, &mut all).unwrap();
        assert_eq!(all.len(), 1);
        for (name, word) in [("part", "Only a part"), ("locked", "password"), ("page", "web page"), ("empty", "empty"), ("words", "no pack"), ("gone", "not there"), ("out", "may not")] {
            let said = unpack(&p.join(format!("{name}.mcpack")), &p.join("no")).unwrap_err();
            assert!(said.contains(word), "{name}: {said}");
        }
        assert!(!p.join("evil.txt").exists());
        std::fs::remove_dir_all(p).unwrap();
    }
}
