//! What takes room on the player's disk, and what of it can go. Counted is what would really be free afterwards: the engine and the
//! copies of worlds share their blocks with what they were made from, so most of them take no room of their own.

use crate::engine::{self, Engine};
use crate::{copies, meter, off_main, Turn};
use serde_json::{json, Value};
use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// how macOS answers: how long the answer is, and the bytes that belong to this file alone
#[repr(C, packed(4))]
struct Told {
    long: u32,
    own: i64,
}
fn own(file: &Path) -> Option<u64> {
    let name = CString::new(file.as_os_str().as_bytes()).ok()?;
    let mut ask = libc::attrlist { bitmapcount: libc::ATTR_BIT_MAP_COUNT, reserved: 0, commonattr: 0, volattr: 0, dirattr: 0, fileattr: 0, forkattr: libc::ATTR_CMNEXT_PRIVATESIZE };
    let mut told = Told { long: 0, own: 0 };
    // SAFETY: at most as much as `told` can hold is written into it
    let went = unsafe { libc::getattrlist(name.as_ptr(), (&raw mut ask).cast(), (&raw mut told).cast(), size_of::<Told>(), libc::FSOPT_ATTR_CMN_EXTENDED) };
    (went == 0 && told.long as usize == size_of::<Told>()).then_some(told.own.max(0) as u64)
}
/// a folder with all that is in it. (A disk that can't tell it: as long as the files are)
pub fn size(at: &Path) -> u64 {
    let (mut left, mut sum) = (vec![at.to_path_buf()], 0);
    while let Some(folder) = left.pop() {
        for e in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            match e.file_type() {
                Ok(t) if t.is_dir() => left.push(e.path()),
                Ok(t) if t.is_file() => sum += own(&e.path()).unwrap_or_else(|| e.metadata().map_or(0, |m| m.len())),
                _ => {}
            }
        }
    }
    sum
}
/// what is free, and all there is
pub fn room() -> Option<(u64, u64)> {
    let mut told = std::mem::MaybeUninit::<libc::statfs>::zeroed();
    // SAFETY: macOS fills the struct when it answers 0
    let told = unsafe {
        if libc::statfs(c"/System/Volumes/Data".as_ptr(), told.as_mut_ptr()) != 0 {
            return None;
        }
        told.assume_init()
    };
    let block = u64::from(told.f_bsize);
    Some((told.f_bavail * block, told.f_blocks * block))
}

/// every Minecraft here that Play does not start any more: only the newest is played
pub fn old(installed: &Value) -> Vec<&Value> {
    let now = crate::engine::newest(installed).map(|b| &b["path"]);
    installed.as_array().into_iter().flatten().filter(|b| b["edition"] == "release" && Some(&b["path"]) != now).collect()
}
/// for the page: the parts of it, the biggest things first
pub fn look(installed: &Value, users: &Path, copies: &Path, engine: Option<&Path>) -> Value {
    let of = |b: &Value| b["path"].as_str().map_or(0, |p| size(Path::new(p)));
    let names = |all: &[&Value]| all.iter().map(|b| b["version"].clone()).collect::<Vec<_>>();
    let (now, old) = (crate::engine::newest(installed), old(installed));
    let worlds: u64 = std::fs::read_dir(users).into_iter().flatten().flatten().map(|u| size(&u.path())).sum();
    let part = |id: &str, size: u64, versions: Vec<Value>| json!({ "id": id, "size": size, "versions": versions });
    let mut parts = vec![part("game", now.map_or(0, of), names(&now.into_iter().collect::<Vec<_>>())), part("old", old.iter().map(|b| of(b)).sum(), names(&old)), part("worlds", worlds, vec![]), part("copies", size(copies), vec![]), part("engine", engine.map_or(0, size), vec![])];
    parts.retain(|p| p["size"].as_u64() > Some(1 << 20));
    let (free, all) = room().unwrap_or_default();
    json!({ "free": free, "all": all, "parts": parts })
}

#[tauri::command]
pub async fn disk() -> Result<Value, String> {
    off_main(|| {
        let e = Engine::or_say()?;
        Ok(look(&e.ask(&["status"])?["installed"], &engine::users().unwrap_or_default(), &copies::folder(), Some(e.app())))
    })
    .await
}
/// throws away every Minecraft that Play does not start any more: the engine's own way, which leaves worlds and packs alone. They can be
/// loaded again. Gives back how much room that made
#[tauri::command]
pub async fn disk_clear() -> Result<u64, String> {
    let turn = Turn::take()?;
    off_main(move || {
        let _turn = turn;
        if meter::running() {
            return Err("Close Minecraft first.".into());
        }
        let e = Engine::or_say()?;
        let before = room().map_or(0, |r| r.0);
        for b in old(&e.ask(&["status"])?["installed"]) {
            e.set(&["delete-build", "--game-dir", b["path"].as_str().unwrap_or_default()])?;
        }
        Ok(room().map_or(0, |r| r.0).saturating_sub(before))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_takes_no_room_of_its_own() {
        let r = std::env::temp_dir().join(format!("haven-disk-{}", std::process::id()));
        std::fs::create_dir_all(r.join("one/in")).unwrap();
        std::fs::write(r.join("one/in/a"), vec![7u8; 3_000_000]).unwrap();
        // (a busy Mac writes it a moment later, and until then it has no room on the disk)
        std::fs::File::open(r.join("one/in/a")).unwrap().sync_all().unwrap();
        let alone = size(&r.join("one"));
        crate::own::copy(&r.join("one"), &r.join("two")).unwrap();
        let (one, two) = (size(&r.join("one")), size(&r.join("two")));
        std::fs::remove_dir_all(&r).unwrap();
        assert!((3_000_000..3_200_000).contains(&alone), "{alone}");
        assert_eq!((one, two), (0, 0), "while both are there, throwing one away frees nothing");
    }
    #[test]
    fn knows_how_much_is_free() {
        let (free, all) = room().unwrap();
        assert!(free > 0 && free < all && all > 30 << 30);
    }
    #[test]
    fn only_the_newest_is_played() {
        let b = |v: &str, e: &str| json!({ "version": v, "edition": e, "path": v });
        let all = json!([b("1.26.9.0", "release"), b("1.26.71.1", "release"), b("1.27.0.0", "preview"), b("1.26.70.3", "release")]);
        assert_eq!(old(&all).iter().map(|b| b["version"].as_str().unwrap()).collect::<Vec<_>>(), ["1.26.9.0", "1.26.70.3"]);
        assert!(old(&json!([])).is_empty());
    }
    /// what takes room on this Mac: bash t.sh real_disk --ignored --nocapture
    #[test]
    #[ignore = "looks at this Mac"]
    fn real_disk() {
        let e = crate::engine::Engine::find().unwrap();
        let all = e.ask(&["status"]).unwrap()["installed"].take();
        let users = crate::engine::Engine::place().unwrap().ancestors().nth(3).unwrap().to_path_buf();
        let since = std::time::Instant::now();
        println!("{:#} in {:?}", look(&all, &users, &crate::copies::folder(), Some(e.app())), since.elapsed());
    }
}
