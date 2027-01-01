//! Copies of the player's worlds. Each time Minecraft was closed, every world that changed is copied: on a Mac's disk that takes a
//! moment and no room, until one of the two changes. A copy never goes over a world: it comes back as a new one beside it, so nothing
//! can be lost by it. Copies the player made themselves stay until they throw them away.

use crate::{engine, meter, off_main, worlds};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

type Answer<T> = Result<T, String>;

/// of each world the newest ones, and one for each of the weeks before
const NEWEST: usize = 5;
const WEEKS: usize = 4;
const WEEK: u64 = 7 * 24 * 3600;
/// what all copies made by themselves may take together
const MOST: u64 = 6 << 30;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Copy {
    /// its folder's name: when it was made, in seconds since 1970, and "-hand" when the player made it
    pub id: String,
    pub at: u64,
    pub hand: bool,
    pub size: u64,
}

pub fn folder() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Library/Application Support/HaveN Launcher/world copies")
}
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// a world the game can open: its table of contents names a file that is there. (After a power cut one may be half written)
fn whole(world: &Path) -> bool {
    let names = std::fs::read_to_string(world.join("db/CURRENT")).unwrap_or_default();
    let name = names.trim();
    std::fs::metadata(world.join("level.dat")).is_ok_and(|m| m.len() > 8) && name.starts_with("MANIFEST-") && !name.contains('/') && world.join("db").join(name).is_file()
}
/// when anything in it changed last, and how big it is: a copy has the same two as long as the world was not played
fn stamp(world: &Path) -> (u128, u64) {
    let (mut last, mut size) = (0, 0);
    let mut left = vec![world.to_path_buf()];
    while let Some(at) = left.pop() {
        for e in std::fs::read_dir(at).into_iter().flatten().flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                left.push(e.path());
            } else {
                last = last.max(m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_micros()));
                size += m.len();
            }
        }
    }
    (last, size)
}

/// the copies of one world, the newest first
pub fn all(of: &Path) -> Vec<Copy> {
    let mut all: Vec<Copy> = std::fs::read_dir(of).into_iter().flatten().flatten().filter_map(|e| {
        let id = e.file_name().into_string().ok()?;
        let (at, hand) = id.strip_suffix("-hand").map_or((id.as_str(), false), |t| (t, true));
        Some(Copy { at: at.parse().ok()?, hand, size: 0, id })
    }).collect();
    all.sort_by_key(|c| std::cmp::Reverse(c.at));
    all
}
pub fn told(of: &Path) -> Vec<Copy> {
    all(of).into_iter().map(|c| Copy { size: stamp(&of.join(&c.id)).1, ..c }).collect()
}

/// copies a world, if it changed since its last copy. True: there is a new one
pub fn take(world: &Path, of: &Path, hand: bool, now: u64) -> Answer<bool> {
    if !whole(world) {
        return Err("This world is not whole, so I left its copies alone.".into());
    }
    let last = all(of);
    if last.first().is_some_and(|c| stamp(&of.join(&c.id)) == stamp(world) && (c.hand || !hand)) {
        return Ok(false);
    }
    std::fs::create_dir_all(of).map_err(|_| "I couldn't make a copy. Is your disk full?".to_string())?;
    // (made under another name first: what is there under its own name is always finished)
    let (half, to) = (of.join(".half"), of.join(format!("{now}{}", if hand { "-hand" } else { "" })));
    let _ = std::fs::remove_dir_all(&half);
    crate::own::copy(world, &half).and_then(|_| if whole(&half) { std::fs::rename(&half, &to).map_err(|_| String::new()) } else { Err(String::new()) }).map_err(|_| {
        let _ = std::fs::remove_dir_all(&half);
        "I couldn't make a copy. Is your disk full?".to_string()
    })?;
    Ok(true)
}

/// which of the copies made by themselves are too many
fn many(all: &[Copy], now: u64) -> Vec<String> {
    let own: Vec<&Copy> = all.iter().filter(|c| !c.hand).collect();
    let mut weeks = vec![];
    own.iter().skip(NEWEST).filter(|c| {
        let week = now.saturating_sub(c.at) / WEEK;
        let stays = week <= WEEKS as u64 && !weeks.contains(&week);
        weeks.push(week);
        !stays
    }).map(|c| c.id.clone()).collect()
}

fn inside(p: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir() && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))).collect()
}
/// every player's own worlds on this Mac ("Shared" belongs to nobody)
fn every(users: &Path) -> Vec<PathBuf> {
    inside(users).iter().filter(|u| !u.ends_with("Shared")).flat_map(|u| inside(&u.join("games/com.mojang/minecraftWorlds"))).collect()
}
/// after a game, and before a new Minecraft: every world that changed. Gives back how many
pub fn after_game(users: &Path, to: &Path, now: u64) -> usize {
    let mut made = 0;
    for world in every(users) {
        let Some(id) = world.file_name().and_then(|n| n.to_str()).filter(|n| worlds::fine(n)) else { continue };
        let of = to.join(id);
        if take(&world, &of, false, now) == Ok(true) {
            made += 1;
            for id in many(&all(&of), now) {
                let _ = std::fs::remove_dir_all(of.join(id));
            }
        }
    }
    if made > 0 {
        thin(to);
    }
    made
}
/// all of them together must not fill the disk: the oldest ones go first, but each world keeps its newest
fn thin(to: &Path) {
    let mut own: Vec<(PathBuf, Copy)> = inside(to).iter().flat_map(|of| told(of).into_iter().filter(|c| !c.hand).enumerate().map(|(k, c)| (k, of.join(&c.id), c)).collect::<Vec<_>>()).filter_map(|(k, p, c)| (k > 0).then_some((p, c))).collect();
    own.sort_by_key(|(_, c)| c.at);
    let mut sum: u64 = inside(to).iter().flat_map(|of| told(of)).map(|c| c.size).sum();
    for (path, c) in own {
        if sum <= MOST {
            break;
        }
        if std::fs::remove_dir_all(path).is_ok() {
            sum -= c.size;
        }
    }
}

/// a name as Minecraft gives its worlds' folders
fn new_id() -> Answer<String> {
    let mut b = [0u8; 8];
    std::fs::File::open("/dev/urandom").and_then(|mut f| std::io::Read::read_exact(&mut f, &mut b)).map_err(|_| "Something went wrong. Please try again.".to_string())?;
    Ok(base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE, b))
}
/// a word and a number in level.dat: its head says how long the rest is, and each word how long it is itself
fn renamed(level: &[u8], name: &str, now: u64) -> Option<Vec<u8>> {
    const NAME: &[u8] = b"\x08\x09\x00LevelName";
    const PLAYED: &[u8] = b"\x04\x0a\x00LastPlayed";
    let find = |all: &[u8], key: &[u8]| all.windows(key.len()).position(|w| w == key).map(|at| at + key.len());
    let long = u32::from_le_bytes(level.get(4..8)?.try_into().ok()?) as usize;
    if long + 8 != level.len() {
        return None;
    }
    let mut new = level.to_vec();
    if let Some(at) = find(&new, NAME) {
        let old = u16::from_le_bytes(new.get(at..at + 2)?.try_into().ok()?) as usize;
        new.get(at + 2..at + 2 + old)?;
        new.splice(at..at + 2 + old, (name.len() as u16).to_le_bytes().into_iter().chain(name.bytes()));
    }
    if let Some(at) = find(&new, PLAYED) {
        new.get_mut(at..at + 8)?.copy_from_slice(&now.to_le_bytes());
    }
    let long = (new.len() - 8) as u32;
    new[4..8].copy_from_slice(&long.to_le_bytes());
    Some(new)
}
/// a copy becomes a world again, beside the one it was made of. Gives back the new world's name
pub fn back(copy: &Path, worlds: &Path, now: u64, day: &str) -> Answer<(String, String)> {
    let wrong = |_| "I couldn't bring it back. Is your disk full?".to_string();
    if !whole(copy) {
        return Err("This copy is not whole. Please take another one.".into());
    }
    let id = new_id()?;
    let (half, to) = (worlds.join(format!(".{id}")), worlds.join(&id));
    std::fs::create_dir_all(worlds).map_err(wrong)?;
    let done = (|| {
        crate::own::copy(copy, &half)?;
        let old = std::fs::read_to_string(half.join("levelname.txt")).unwrap_or_default();
        let old: String = old.trim().chars().take(40).collect();
        let name = format!("{} ({day})", if old.is_empty() { "My World" } else { &old });
        std::fs::write(half.join("levelname.txt"), &name).map_err(wrong)?;
        // (what the game reads: a level.dat this doesn't understand stays as it is, only the list shows the new name then)
        if let Some(new) = std::fs::read(half.join("level.dat")).ok().and_then(|b| renamed(&b, &name, now)) {
            std::fs::write(half.join("level.dat"), new).map_err(wrong)?;
        }
        std::fs::rename(&half, &to).map_err(wrong)?;
        Ok(name)
    })();
    if done.is_err() {
        let _ = std::fs::remove_dir_all(&half);
    }
    done.map(|name| (id, name))
}

/// one world as a file another Minecraft can take in, on any device
pub fn file(world: &Path, name: &str, into: &Path) -> Answer<PathBuf> {
    if !whole(world) {
        return Err("This world is not whole, so I can't make a file of it.".into());
    }
    let out = crate::dev::free(into, &crate::dev::clean(name), ".mcworld");
    crate::dev::run("/usr/bin/zip", &["-r".as_ref(), "-q".as_ref(), "-X".as_ref(), out.as_os_str(), ".".as_ref(), "-x".as_ref(), "*.DS_Store".as_ref()], Some(world))?;
    if out.exists() { Ok(out) } else { Err("I couldn't write the file. Is your disk full?".into()) }
}

/// every world of everybody on this Mac: how many there are, and which the game can't open (its name, and how many copies there are)
pub fn checked(users: &Path, to: &Path) -> (usize, Vec<(String, usize)>) {
    // (a folder with neither a name nor its main file is what is left of something, and no world)
    let all: Vec<PathBuf> = every(users).into_iter().filter(|w| w.join("level.dat").exists() || w.join("levelname.txt").exists() && w.join("db").is_dir()).collect();
    let broken = all.iter().filter(|w| !whole(w)).map(|w| {
        let id = w.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let name = std::fs::read_to_string(w.join("levelname.txt")).unwrap_or_default();
        (if name.trim().is_empty() { "without a name".into() } else { name.trim().chars().take(40).collect() }, self::all(&to.join(id)).len())
    }).collect();
    (all.len(), broken)
}

const NO_HOME: &str = "Minecraft has no folder for your worlds yet. Start it once, then try again.";

/// worlds that are only there as copies any more: thrown away in the game, perhaps by mistake
pub fn gone(users: &Path, to: &Path) -> Vec<worlds::World> {
    // (one without its main file can't be shown by itself: then its copies are)
    let there: Vec<_> = every(users).iter().filter(|w| w.join("level.dat").is_file()).filter_map(|w| w.file_name().map(|n| n.to_os_string())).collect();
    let mut gone: Vec<_> = inside(to).iter().filter(|of| !there.iter().any(|t| of.file_name() == Some(t))).filter_map(|of| {
        let last = all(of);
        let w = worlds::read_as(&of.join(&last.first()?.id), of.file_name()?.to_str()?)?;
        Some(worlds::World { gone: true, copies: last.len(), ..w })
    }).collect();
    gone.sort_by_key(|w| std::cmp::Reverse(w.played));
    gone
}

/// one world's own page: how big it is, and its copies
#[tauri::command]
pub async fn world(id: String) -> Answer<Value> {
    off_main(move || {
        let of = own(&id)?;
        let size = worlds::find(&engine::users()?, &id).map(|w| stamp(&w).1);
        Ok(json!({ "id": id, "size": size, "copies": told(&of) }))
    })
    .await
}
fn own(id: &str) -> Answer<PathBuf> {
    worlds::fine(id).then(|| folder().join(id)).ok_or("This world is not there any more.".into())
}
/// after the launcher opened: worlds that were played while nobody kept copies. Gives back how many it made
#[tauri::command]
pub async fn keep_worlds() -> Answer<usize> {
    off_main(|| if meter::running() { Ok(0) } else { Ok(after_game(&engine::users()?, &folder(), now())) }).await
}
/// "copy" makes one that stays, "back" makes a new world of a copy, "over" brings one from another account, "file" writes the world as a file, "show" opens its folder, "drop" puts a
/// copy into the Trash. `day`: a word for the new world's name. Gives back a name, when there is one
#[tauri::command]
pub async fn world_do(id: String, what: String, copy: Option<String>, day: Option<String>) -> Answer<String> {
    off_main(move || {
        let (of, users) = (own(&id)?, engine::users()?);
        let gone = || "This world is not there any more.".to_string();
        let one = || copy.as_deref().and_then(|c| all(&of).into_iter().find(|x| x.id == c)).map(|c| of.join(c.id)).ok_or("This copy is not there any more.".to_string());
        if what != "show" && meter::running() {
            return Err("Close Minecraft first. It is writing into your worlds right now.".into());
        }
        match what.as_str() {
            "copy" => take(&worlds::find(&users, &id).ok_or_else(gone)?, &of, true, now()).map(|new| if new { "new".into() } else { String::new() }),
            "back" => {
                let day: String = day.unwrap_or_default().chars().filter(|c| c.is_alphanumeric() || " .".contains(*c)).take(16).collect();
                back(&one()?, &worlds::shelf(&users, &worlds::known()).ok_or(NO_HOME)?, now(), day.trim()).map(|(_, name)| name)
            }
            // (of another account on this Mac: a copy of it goes to the worlds of whoever is signed in, and that one stays where it is)
            "over" => {
                let to = worlds::shelf(&users, &worlds::known()).ok_or(NO_HOME)?;
                back(&worlds::find(&users, &id).ok_or_else(gone)?, &to, now(), "brought over").map(|(_, name)| name)
            }
            "file" => {
                let world = worlds::find(&users, &id).ok_or_else(gone)?;
                let name = worlds::read_as(&world, &id).map_or("World".into(), |w| w.name);
                let made = file(&world, &name, &crate::home().join("Downloads"))?;
                crate::show(&["-R".as_ref(), made.as_os_str()])?;
                Ok(made.file_name().unwrap_or_default().to_string_lossy().into_owned())
            }
            "show" => crate::show(&[worlds::find(&users, &id).unwrap_or(of).as_os_str()]).map(|_| String::new()),
            "drop" => crate::points::to_trash(&one()?).then(String::new).ok_or("I couldn't put it into the Trash.".into()),
            _ => Err("There is no such choice.".into()),
        }
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Room(PathBuf);
    impl Room {
        fn new(name: &str) -> Room {
            let p = std::env::temp_dir().join(format!("haven-copies-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            Room(p)
        }
        fn users(&self) -> PathBuf { self.0.join("Users") }
        fn copies(&self) -> PathBuf { self.0.join("copies") }
        fn world(&self, id: &str, name: &str) -> PathBuf {
            let w = self.users().join("1/games/com.mojang/minecraftWorlds").join(id);
            std::fs::create_dir_all(w.join("db")).unwrap();
            std::fs::write(w.join("db/CURRENT"), "MANIFEST-000003\n").unwrap();
            std::fs::write(w.join("db/MANIFEST-000003"), "x").unwrap();
            std::fs::write(w.join("levelname.txt"), name).unwrap();
            std::fs::write(w.join("level.dat"), level(name, 100)).unwrap();
            w
        }
    }
    impl Drop for Room {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }
    fn level(name: &str, played: u64) -> Vec<u8> {
        let mut rest = b"\x0a\0\0\x03\x08\x00GameType\x01\0\0\0\x08\x09\x00LevelName".to_vec();
        rest.extend((name.len() as u16).to_le_bytes());
        rest.extend(name.bytes());
        rest.extend(b"\x04\x0a\x00LastPlayed");
        rest.extend(played.to_le_bytes());
        rest.push(0);
        [&10u32.to_le_bytes()[..], &(rest.len() as u32).to_le_bytes(), &rest].concat()
    }
    fn play(w: &Path, what: &str) { std::fs::write(w.join("db/000005.ldb"), what).unwrap(); }

    #[test]
    fn only_a_world_that_was_played_is_copied() {
        let r = Room::new("played");
        let w = r.world("abc=", "Home");
        assert_eq!(after_game(&r.users(), &r.copies(), 1000), 1);
        assert_eq!(after_game(&r.users(), &r.copies(), 2000), 0);
        play(&w, "a new house");
        assert_eq!(after_game(&r.users(), &r.copies(), 3000), 1);
        let all = all(&r.copies().join("abc="));
        assert_eq!(all.iter().map(|c| (c.at, c.hand)).collect::<Vec<_>>(), [(3000, false), (1000, false)]);
        // (made by hand, it is there even if nothing changed: the player asked for it, and this one is never thrown away)
        assert_eq!(take(&w, &r.copies().join("abc="), true, 4000), Ok(true));
        assert_eq!(take(&w, &r.copies().join("abc="), true, 4001), Ok(false));
    }
    #[test]
    fn a_broken_world_never_becomes_a_copy() {
        let r = Room::new("broken");
        let w = r.world("abc=", "Home");
        std::fs::remove_file(w.join("db/MANIFEST-000003")).unwrap();
        assert_eq!(after_game(&r.users(), &r.copies(), 1000), 0);
        assert!(all(&r.copies().join("abc=")).is_empty());
    }
    #[test]
    fn keeps_the_newest_and_one_a_week_and_all_that_were_made_by_hand() {
        let now = 100 * WEEK;
        let one = |ago: u64, hand: bool| Copy { id: format!("{}{}", now - ago, if hand { "-hand" } else { "" }), at: now - ago, hand, size: 0 };
        let day = WEEK / 7;
        let all: Vec<Copy> = [0, 1, 2, 3, 4, 5, 6, 8, 9, 15, 16, 23, 40].iter().map(|d| one(d * day + 60, false)).chain([one(50 * day, true)]).collect();
        let gone = many(&all, now);
        let left: Vec<u64> = all.iter().filter(|c| !gone.contains(&c.id)).map(|c| (now - c.at) / day).collect();
        assert_eq!(left, [0, 1, 2, 3, 4, 5, 8, 15, 23, 50]);
    }
    #[test]
    fn comes_back_as_a_new_world_with_the_day_in_its_name() {
        let r = Room::new("back");
        let w = r.world("abc=", "Home");
        after_game(&r.users(), &r.copies(), 1000);
        std::fs::remove_dir_all(&w).unwrap();
        let lost = gone(&r.users(), &r.copies());
        assert_eq!(lost.iter().map(|w| (w.id.as_str(), w.name.as_str(), w.copies)).collect::<Vec<_>>(), [("abc=", "Home", 1)]);
        let worlds = w.parent().unwrap();
        let (id, name) = back(&r.copies().join("abc=/1000"), worlds, 5000, "31 Dec").unwrap();
        assert_eq!(name, "Home (31 Dec)");
        assert!(worlds::fine(&id) && worlds::link(&id).is_some());
        let new = worlds::read_as(&worlds.join(&id), &id).unwrap();
        assert_eq!((new.name.as_str(), new.played, new.mode), ("Home (31 Dec)", 5_000_000, 1));
        // (its level.dat says the same, and is as long as it says)
        assert_eq!(std::fs::read(worlds.join(&id).join("level.dat")).unwrap(), level("Home (31 Dec)", 5000));
        assert!(whole(&worlds.join(&id)));
        // (the copy itself is as it was)
        assert_eq!(std::fs::read(r.copies().join("abc=/1000/level.dat")).unwrap(), level("Home", 100));
        assert_eq!(std::fs::read_dir(worlds).unwrap().count(), 1);
    }
    #[test]
    fn a_world_becomes_a_file() {
        let r = Room::new("file");
        let w = r.world("abc=", "Home/../x");
        let f = file(&w, "Home/../x", &r.0).unwrap();
        assert_eq!(f.extension().unwrap(), "mcworld");
        assert_eq!(f.parent().unwrap(), r.0);
        let names = crate::dev::run("/usr/bin/unzip", &["-Z1".as_ref(), f.as_os_str()], None).unwrap();
        assert!(names.lines().any(|l| l == "level.dat") && names.lines().any(|l| l == "db/CURRENT"), "{names}");
    }
    /// the worlds on this Mac, copied into a folder of the test and thrown away again: cargo test real_copies -- --ignored --nocapture
    #[test]
    #[ignore = "needs worlds"]
    fn real_copies() {
        let users = crate::engine::Engine::place().unwrap().ancestors().nth(3).unwrap().to_path_buf();
        let to = folder().with_file_name(format!("test copies {}", std::process::id()));
        let since = std::time::Instant::now();
        let made = after_game(&users, &to, now());
        println!("{made} worlds copied in {:?}", since.elapsed());
        let since = std::time::Instant::now();
        println!("{} more, looked in {:?}", after_game(&users, &to, now() + 1), since.elapsed());
        for of in inside(&to) {
            let c = &told(&of)[0];
            let level = std::fs::read(of.join(&c.id).join("level.dat")).unwrap();
            let new = renamed(&level, "Another name", 77).expect("its level.dat is read");
            println!("{} MB, level.dat {} -> {} bytes, name there: {}", c.size >> 20, level.len(), new.len(), new.windows(12).any(|w| w == b"Another name"));
        }
        std::fs::remove_dir_all(&to).unwrap();
    }
}
