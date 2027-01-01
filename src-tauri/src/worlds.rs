//! The player's own worlds, as Minecraft keeps them: a folder each, with its name, its picture and when it was played last.
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
pub struct World {
    pub id: String,
    pub name: String,
    /// when it was played last, in milliseconds since 1970
    pub played: u64,
    /// 0 survival, 1 creative, 2 adventure
    pub mode: i32,
    /// its picture, as the page can show it
    pub face: Option<String>,
    /// how many copies of it there are (copies.rs), and whether only they are left
    pub copies: usize,
    pub gone: bool,
    /// it belongs to another account on this Mac: the one that plays now does not see it in the game
    pub other: bool,
}

/// a number out of level.dat: the kind of value, how long its name is, the name, then the number, its smallest part first
fn number<const N: usize>(all: &[u8], kind: u8, name: &str) -> Option<[u8; N]> {
    let mut key = vec![kind, name.len() as u8, 0];
    key.extend(name.as_bytes());
    let at = all.windows(key.len()).position(|w| w == key)? + key.len();
    all.get(at..at + N)?.try_into().ok()
}

/// its folder's name is also the world's: 12 letters and signs from Minecraft itself; one that came in as a file has the file's name, with
/// spaces and dots (until 0.7.3 those did not show up here). It can name nothing outside of the folder of worlds
pub fn fine(id: &str) -> bool {
    !id.is_empty() && id.len() <= 160 && !id.starts_with('.') && !id.chars().any(|c| c.is_control() || "/\\:".contains(c))
}
/// the link that opens it, as Microsoft describes it for makers (minecraft://?load=...). Every other sign than letters and numbers is
/// written as its number: a plus would be read as a space there
pub fn link(id: &str) -> Option<String> {
    let safe: String = id.bytes().map(|b| if b.is_ascii_alphanumeric() || b"=-_".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    (fine(id) && safe.len() <= 300).then(|| format!("minecraft://?load={safe}"))
}

fn read(folder: &Path) -> Option<World> {
    read_as(folder, folder.file_name()?.to_str()?)
}
/// a copy of a world lies in a folder of another name
pub fn read_as(folder: &Path, id: &str) -> Option<World> {
    let id = id.to_string();
    let level = std::fs::read(folder.join("level.dat")).ok().filter(|_| fine(&id))?;
    let when = number::<8>(&level, 4, "LastPlayed").map(i64::from_le_bytes).filter(|t| *t > 0);
    let changed = || std::fs::metadata(folder.join("level.dat")).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs());
    let face = std::fs::read(folder.join("world_icon.jpeg")).ok().filter(|b| b.len() < 600_000);
    Some(World {
        name: std::fs::read_to_string(folder.join("levelname.txt")).ok().map(|n| n.trim().chars().take(60).collect::<String>()).filter(|n| !n.is_empty()).unwrap_or("My World".into()),
        played: when.map(|t| t as u64).or_else(changed).unwrap_or(0) * 1000,
        mode: number::<4>(&level, 3, "GameType").map_or(0, i32::from_le_bytes),
        face: face.map(|b| format!("data:image/jpeg;base64,{}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b))),
        copies: 0,
        gone: false,
        other: false,
        id,
    })
}
/// where one of them lies: of the account that has it. None: it is not there (any more)
pub fn find(users: &Path, id: &str) -> Option<PathBuf> {
    let of = |u: std::fs::DirEntry| u.path().join("games/com.mojang/minecraftWorlds").join(id);
    std::fs::read_dir(users).ok().filter(|_| fine(id))?.flatten().filter(|u| u.file_name() != "Shared").map(of).find(|w| w.join("level.dat").is_file())
}
/// The game keeps a folder for each account, and its name does not say whose it is. So the launcher learns it: whose game just ended, and which folder
/// was written then. Both stay on this Mac, and are in no report
#[derive(Default)]
pub struct Known {
    homes: BTreeMap<String, String>,
    who: Option<String>,
}
fn homes_file() -> PathBuf {
    crate::safe::folder().join("homes.json")
}
/// what is known, and who is signed in right now
pub fn known() -> Known {
    Known { homes: crate::safe::read(&homes_file()).unwrap_or_default(), who: crate::engine::who().map(|w| mark(&w)) } // (nobody signed in, or not known: the one that played last)
}
/// (FNV-1a: short, and the same in every version of the launcher)
fn mark(who: &str) -> String {
    format!("{:016x}", who.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)))
}
/// a game ended. options: the settings it just wrote, in the folder of whoever played
pub fn learn(options: &Path) {
    let folder = options.ancestors().nth(4).and_then(|u| u.file_name()).map(|n| n.to_string_lossy().into_owned());
    if let (Some(folder), Some(who)) = (folder.filter(|f| f != "Shared"), crate::engine::who()) {
        let mut homes: BTreeMap<String, String> = crate::safe::read(&homes_file()).unwrap_or_default();
        if learned(&mut homes, folder, mark(&who)) {
            let _ = crate::safe::keep(&homes_file(), &serde_json::json!(homes));
        }
    }
}
/// The first time, before any game: with one folder there, it is taken to be that of whoever is signed in. (If that is wrong, their first game puts it right)
pub fn begin(users: &Path) {
    let folders: Vec<PathBuf> = std::fs::read_dir(users).into_iter().flatten().flatten().filter(|u| u.file_name() != "Shared" && u.path().join("games/com.mojang").is_dir()).map(|u| u.path()).collect();
    if let ([one], false) = (folders.as_slice(), homes_file().exists()) {
        learn(&one.join("games/com.mojang/minecraftpe/options.txt"));
    }
}
fn learned(homes: &mut BTreeMap<String, String>, folder: String, who: String) -> bool {
    if homes.get(&folder) == Some(&who) {
        return false;
    }
    homes.retain(|_, w| *w != who);
    homes.insert(folder, who);
    true
}

type Home = (PathBuf, Vec<World>);
/// Every account's folder with its worlds, the last played first. The first of the two: the one that is signed in. None: it has none yet, and all that
/// are there belong to others. (Not learned yet: then it is the one that played last, of those that belong to nobody else)
fn homes(users: &Path, known: &Known) -> (Option<Home>, Vec<Home>) {
    let inside = |p: &Path| std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let mut every: Vec<Home> = inside(users).into_iter().map(|u| u.join("games/com.mojang")).filter(|p| p.is_dir() && !p.starts_with(users.join("Shared"))).map(|p| {
        let mut worlds: Vec<World> = inside(&p.join("minecraftWorlds")).iter().filter_map(|w| read(w)).collect();
        worlds.sort_by_key(|w| std::cmp::Reverse(w.played));
        (p, worlds)
    }).collect();
    every.sort_by_key(|(_, w)| std::cmp::Reverse(w.first().map_or(0, |w| w.played)));
    let of = |p: &Path| p.strip_prefix(users).ok().and_then(|p| p.iter().next()).and_then(|n| known.homes.get(n.to_string_lossy().as_ref()));
    let mine = match &known.who {
        Some(who) => every.iter().position(|(p, _)| of(p) == Some(who)).or_else(|| every.iter().position(|(p, _)| of(p).is_none())),
        None => (!every.is_empty()).then_some(0),
    };
    (mine.map(|k| every.remove(k)), every)
}
/// where a new one goes: beside the worlds of whoever is signed in. None: the game has no folder for them yet
pub fn shelf(users: &Path, known: &Known) -> Option<PathBuf> {
    homes(users, known).0.map(|(p, _)| p.join("minecraftWorlds"))
}
/// the worlds of whoever is signed in ("Shared" belongs to nobody), the last played first
pub fn all(users: &Path, known: &Known) -> Vec<World> {
    homes(users, known).0.map(|(_, w)| w).unwrap_or_default()
}
/// those of the other accounts: whoever signs in with another one thinks their worlds are lost
pub fn others(users: &Path, known: &Known) -> Vec<World> {
    let (mine, others) = homes(users, known);
    let mine = mine.map(|(_, w)| w).unwrap_or_default();
    others.into_iter().flat_map(|(_, w)| w).filter(|w| !mine.iter().any(|m| m.id == w.id)).map(|w| World { other: true, ..w }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_world_is_read_and_linked() {
        let p = std::env::temp_dir().join(format!("haven-worlds-{}", std::process::id()));
        let make = |user: &str, id: &str, name: &str, when: i64, mode: i32| {
            let d = p.join(user).join("games/com.mojang/minecraftWorlds").join(id);
            std::fs::create_dir_all(&d).unwrap();
            let mut level = b"\x0a\0\0\0junk\x03\x08\x00GameType".to_vec();
            level.extend(mode.to_le_bytes());
            level.extend(b"\x04\x0a\x00LastPlayed");
            level.extend(when.to_le_bytes());
            std::fs::write(d.join("level.dat"), level).unwrap();
            std::fs::write(d.join("levelname.txt"), name).unwrap();
        };
        make("1", "aB+c=", "Old", 100, 0);
        make("1", "Xul3hx=", "New", 200, 1);
        make("2", "zz=", "Other account", 50, 0);
        make("Shared", "yy=", "Nobody's", 900, 0);
        make("1", ".import-x", "Half", 999, 0);
        // (one that came in as a file: the engine names its folder after the file)
        make("1", "My World (2).v1-0a1b2c3d4e5f", "From a file", 150, 0);
        let none = Known::default();
        let names = |w: &[World]| w.iter().map(|w| w.name.clone()).collect::<Vec<_>>();
        let (all, other, there, no, shelf) = (all(&p, &none), others(&p, &none), find(&p, "aB+c="), find(&p, "../1"), shelf(&p, &none));
        // (the second account is signed in, though the first one played last)
        let mut homes = BTreeMap::new();
        let as_ = |homes: &BTreeMap<String, String>, who: &str| Known { homes: homes.clone(), who: Some(who.into()) };
        assert_eq!(names(&super::all(&p, &as_(&homes, "b"))).len(), 3, "nothing learned yet: the one that played last");
        assert!(learned(&mut homes, "1".into(), "a".into()) && !learned(&mut homes, "1".into(), "a".into()));
        assert_eq!(names(&super::all(&p, &as_(&homes, "b"))), ["Other account"], "the only one that belongs to nobody else");
        assert_eq!(names(&others(&p, &as_(&homes, "b"))).len(), 3);
        assert_eq!(super::shelf(&p, &as_(&homes, "b")), Some(p.join("2/games/com.mojang/minecraftWorlds")));
        assert!(learned(&mut homes, "2".into(), "b".into()));
        assert_eq!((names(&super::all(&p, &as_(&homes, "a"))).len(), names(&super::all(&p, &as_(&homes, "b"))).len()), (3, 1));
        // (a third one has nothing here yet: all of them belong to others, and nothing goes into their folders)
        assert_eq!((super::all(&p, &as_(&homes, "c")).len(), others(&p, &as_(&homes, "c")).len(), super::shelf(&p, &as_(&homes, "c"))), (0, 4, None));
        // (an account has one folder: should the game make it a new one, the old one is free again)
        assert!(learned(&mut homes, "3".into(), "a".into()));
        assert_eq!(homes.len(), 2);
        let _ = std::fs::remove_dir_all(&p);
        assert_eq!(all.iter().map(|w| (w.name.as_str(), w.mode, w.played)).collect::<Vec<_>>(), [("New", 1, 200_000), ("From a file", 0, 150_000), ("Old", 0, 100_000)]);
        assert_eq!(other.iter().map(|w| (w.name.as_str(), w.other)).collect::<Vec<_>>(), [("Other account", true)]);
        assert!(all.iter().all(|w| !w.other));
        assert_eq!((there, no), (Some(p.join("1/games/com.mojang/minecraftWorlds/aB+c=")), None));
        assert_eq!(shelf, Some(p.join("1/games/com.mojang/minecraftWorlds")));
        assert_eq!(link("aB+c=").as_deref(), Some("minecraft://?load=aB%2Bc="));
        assert_eq!(link("My World (2).v1-0a").as_deref(), Some("minecraft://?load=My%20World%20%282%29%2Ev1-0a"));
        assert_eq!(link("h\u{f6}hle").as_deref(), Some("minecraft://?load=h%C3%B6hle"));
        assert_eq!((link("../x"), link("a/b"), link("")), (None, None, None));
    }
    /// the worlds on this Mac: cargo test real_worlds -- --ignored --nocapture
    #[test]
    #[ignore = "needs worlds"]
    fn real_worlds() {
        let since = std::time::Instant::now();
        let all = all(&crate::engine::Engine::place().unwrap().ancestors().nth(3).unwrap().to_path_buf(), &known());
        println!("{} worlds in {:?}", all.len(), since.elapsed());
        for w in &all {
            println!("mode {} played {} picture {} link {}", w.mode, w.played, w.face.is_some(), link(&w.id).is_some());
        }
        assert!(!all.is_empty());
    }
}
