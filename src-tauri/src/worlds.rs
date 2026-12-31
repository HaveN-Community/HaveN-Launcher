//! The player's own worlds, as Minecraft keeps them: a folder each, with its name, its picture and when it was played last.
use serde::Serialize;
use std::path::Path;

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
}

/// a number out of level.dat: the kind of value, how long its name is, the name, then the number, its smallest part first
fn number<const N: usize>(all: &[u8], kind: u8, name: &str) -> Option<[u8; N]> {
    let mut key = vec![kind, name.len() as u8, 0];
    key.extend(name.as_bytes());
    let at = all.windows(key.len()).position(|w| w == key)? + key.len();
    all.get(at..at + N)?.try_into().ok()
}

/// its folder's name is also the world's: letters, numbers and = + - _ only. Anything else is not from Minecraft, and never goes into a link
pub fn fine(id: &str) -> bool {
    !id.is_empty() && id.len() <= 80 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"=+-_".contains(&b))
}
/// the link that opens it, as Microsoft describes it for makers (minecraft://?load=...). A plus sign would be read as
/// a space there
pub fn link(id: &str) -> Option<String> {
    fine(id).then(|| format!("minecraft://?load={}", id.replace('+', "%2B")))
}

fn read(folder: &Path) -> Option<World> {
    let id = folder.file_name()?.to_str()?.to_string();
    let level = std::fs::read(folder.join("level.dat")).ok().filter(|_| fine(&id))?;
    let when = number::<8>(&level, 4, "LastPlayed").map(i64::from_le_bytes).filter(|t| *t > 0);
    let changed = || std::fs::metadata(folder.join("level.dat")).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs());
    let face = std::fs::read(folder.join("world_icon.jpeg")).ok().filter(|b| b.len() < 600_000);
    Some(World {
        name: std::fs::read_to_string(folder.join("levelname.txt")).ok().map(|n| n.trim().chars().take(60).collect::<String>()).filter(|n| !n.is_empty()).unwrap_or("My World".into()),
        played: when.map(|t| t as u64).or_else(changed).unwrap_or(0) * 1000,
        mode: number::<4>(&level, 3, "GameType").map_or(0, i32::from_le_bytes),
        face: face.map(|b| format!("data:image/jpeg;base64,{}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b))),
        id,
    })
}

/// the worlds of the account that played last ("Shared" belongs to nobody), the last played first
pub fn all(users: &Path) -> Vec<World> {
    let inside = |p: &Path| std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let mut every: Vec<Vec<World>> = inside(users).iter().filter(|u| !u.ends_with("Shared")).map(|u| inside(&u.join("games/com.mojang/minecraftWorlds")).iter().filter_map(|w| read(w)).collect()).collect();
    for w in &mut every {
        w.sort_by_key(|w| std::cmp::Reverse(w.played));
    }
    every.into_iter().max_by_key(|w| w.first().map_or(0, |w| w.played)).unwrap_or_default()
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
        make("1", "bad name;rm", "Bad", 999, 0);
        let all = all(&p);
        let _ = std::fs::remove_dir_all(&p);
        assert_eq!(all.iter().map(|w| (w.name.as_str(), w.mode, w.played)).collect::<Vec<_>>(), [("New", 1, 200_000), ("Old", 0, 100_000)]);
        assert_eq!(link("aB+c=").as_deref(), Some("minecraft://?load=aB%2Bc="));
        assert_eq!(link("../x"), None);
        assert_eq!(link("a b"), None);
    }
    /// the worlds on this Mac: cargo test real_worlds -- --ignored --nocapture
    #[test]
    #[ignore = "needs worlds"]
    fn real_worlds() {
        let since = std::time::Instant::now();
        let all = all(&crate::engine::Engine::place().unwrap().ancestors().nth(3).unwrap().to_path_buf());
        println!("{} worlds in {:?}", all.len(), since.elapsed());
        for w in &all {
            println!("mode {} played {} picture {} link {}", w.mode, w.played, w.face.is_some(), link(&w.id).is_some());
        }
        assert!(!all.is_empty());
    }
}
