//! The pictures the player took in the game with F2. Minecraft puts them into com.mojang/Screenshots, with a folder for each account.
//! Here they can be looked at, copied, and thrown into the Trash. The page only knows their names, never where they lie.

use crate::points::{to_trash, word};
use crate::{engine, off_main};
use objc2::{class, msg_send, runtime::AnyObject};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

const KINDS: [&str; 4] = ["png", "jpeg", "jpg", "webp"];
/// more than these nobody scrolls through
const MOST: usize = 300;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Photo {
    pub id: String,
    /// when it was taken, in milliseconds since 1970
    pub at: u64,
    #[serde(skip)]
    pub file: PathBuf,
}
fn below(at: &Path, deep: u8, all: &mut Vec<Photo>) {
    for e in std::fs::read_dir(at).into_iter().flatten().flatten() {
        let (Ok(t), Ok(id)) = (e.file_type(), e.file_name().into_string()) else { continue };
        if t.is_dir() && deep > 0 {
            below(&e.path(), deep - 1, all);
        } else if t.is_file() && !id.starts_with('.') && Path::new(&id).extension().is_some_and(|x| KINDS.contains(&x.to_ascii_lowercase().to_string_lossy().as_ref())) {
            let at = e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64);
            all.push(Photo { id, at, file: e.path() });
        }
    }
}
/// all of them, the newest first
pub fn all(users: &Path) -> Vec<Photo> {
    let mut all = vec![];
    for u in std::fs::read_dir(users).into_iter().flatten().flatten() {
        below(&u.path().join("games/com.mojang/Screenshots"), 2, &mut all);
    }
    all.sort_by_key(|p| std::cmp::Reverse(p.at));
    all.truncate(MOST);
    all
}
/// one of them by its name: nothing else can be named with it
pub fn find(users: &Path, id: &str) -> Result<Photo, String> {
    all(users).into_iter().find(|p| p.id == id).ok_or("This picture is not there any more.".into())
}
/// a smaller one for the page. macOS makes it once, and it is kept with the other things that can be made again
pub fn small(p: &Photo, most: u32, kept: &Path) -> Option<Vec<u8>> {
    let to = kept.join(format!("{}-{}-{most}.jpg", p.at, crate::dev::clean(&p.id)));
    if !to.is_file() {
        std::fs::create_dir_all(kept).ok()?;
        let new = to.with_extension("new");
        let went = Command::new("/usr/bin/sips").args(["-s", "format", "jpeg", "-s", "formatOptions", "80", "-Z", &most.to_string()]).arg(&p.file).arg("--out").arg(&new).output().is_ok_and(|o| o.status.success());
        std::fs::rename(&new, &to).ok().filter(|_| went)?;
    }
    std::fs::read(&to).ok().filter(|b| b.starts_with(&[0xff, 0xd8]))
}

/// into the clipboard, to put into a message. (macOS keeps it as a picture, not as a file's name)
fn into_clipboard(board: Option<&AnyObject>, file: &Path) -> bool {
    objc2::rc::autoreleasepool(|_| {
        // SAFETY: plain calls of AppKit with things that live until the end of this block; a picture it can't read is null
        unsafe {
            let new: *mut AnyObject = msg_send![class!(NSImage), alloc];
            let Some(new) = new.as_ref() else { return false };
            let picture: *mut AnyObject = msg_send![new, initWithContentsOfFile: word(&file.to_string_lossy())];
            let (Some(picture), Some(board)) = (picture.as_ref(), board) else { return false };
            let _: isize = msg_send![board, clearContents];
            let list: *mut AnyObject = msg_send![class!(NSArray), arrayWithObject: picture];
            let went: bool = msg_send![board, writeObjects: list];
            let _: () = msg_send![picture, release];
            went
        }
    })
}
fn kept() -> PathBuf {
    crate::home().join("Library/Caches/gg.havenclash.launcher/pictures")
}

#[tauri::command]
pub async fn photos() -> Result<Vec<Photo>, String> {
    off_main(|| Ok(all(&engine::users()?))).await
}
/// one of them as the page can show it
#[tauri::command]
pub async fn photo(id: String, big: bool) -> Result<String, String> {
    off_main(move || {
        let made = small(&find(&engine::users()?, &id)?, if big { 1920 } else { 480 }, &kept()).ok_or("I can't read this picture.")?;
        Ok(format!("data:image/jpeg;base64,{}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, made)))
    })
    .await
}
#[tauri::command]
pub async fn photo_do(id: String, what: String) -> Result<(), String> {
    off_main(move || {
        let p = find(&engine::users()?, &id)?;
        match what.as_str() {
            "show" => crate::show(&["-R".as_ref(), p.file.as_os_str()]),
            "copy" => {
                // SAFETY: the clipboard may be asked for from any thread, and is there as long as the program
                let board: *mut AnyObject = unsafe { msg_send![class!(NSPasteboard), generalPasteboard] };
                into_clipboard(unsafe { board.as_ref() }, &p.file).then_some(()).ok_or("I couldn't copy this picture.".into())
            }
            "trash" => to_trash(&p.file).then_some(()).ok_or("I couldn't put it into the Trash.".into()),
            _ => Err("There is no such choice.".into()),
        }
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_them_and_makes_them_small() {
        let r = std::env::temp_dir().join(format!("haven-photos-{}", std::process::id()));
        let shots = r.join("Users/1/games/com.mojang/Screenshots/22");
        std::fs::create_dir_all(&shots).unwrap();
        let icon = Path::new(env!("CARGO_MANIFEST_DIR")).join("icons/128x128@2x.png");
        std::fs::copy(&icon, shots.join("One.PNG")).unwrap();
        std::fs::write(shots.join("One.json"), "{}").unwrap();
        std::fs::write(shots.join(".hidden.png"), "x").unwrap();
        std::fs::write(shots.join("broken.jpeg"), "no picture").unwrap();
        let users = r.join("Users");
        let mut names: Vec<_> = all(&users).into_iter().map(|p| p.id).collect();
        names.sort();
        let one = small(&find(&users, "One.PNG").unwrap(), 64, &r.join("kept"));
        let again = small(&find(&users, "One.PNG").unwrap(), 64, &r.join("kept"));
        let broken = small(&find(&users, "broken.jpeg").unwrap(), 64, &r.join("kept"));
        let no = (find(&users, "../../1").is_err(), find(&users, "One.json").is_err());
        // (a clipboard of its own, not the player's)
        let board: *mut AnyObject = unsafe { msg_send![class!(NSPasteboard), pasteboardWithUniqueName] };
        let copied = (into_clipboard(unsafe { board.as_ref() }, &shots.join("One.PNG")), into_clipboard(unsafe { board.as_ref() }, &shots.join("broken.jpeg")));
        let _: () = unsafe { msg_send![board.as_ref().unwrap(), releaseGlobally] };
        std::fs::remove_dir_all(&r).unwrap();
        assert_eq!(names, ["One.PNG", "broken.jpeg"]);
        assert_eq!(copied, (true, false));
        assert!(one.as_ref().is_some_and(|b| b.len() < 20_000) && one == again && broken.is_none() && no == (true, true));
    }
}
