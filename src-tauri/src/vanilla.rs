//! HaveN Vanilla (../pack): the pack that gives the screens Minecraft still lets packs change our look. It is put in like any pack a player
//! puts in by hand, into resource_packs, and switched on as a "global resource", for every world of one's own. A realm that brings its own
//! packs, as HaveN Clash does, is not changed by it. What the player switched on themself stays, and stands over ours.
//! Only while Minecraft is closed: it reads the list when it starts, and writes it when it ends.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;

static PACK: &[u8] = include_bytes!("../pack/HaveN Vanilla.mcpack");
/// the same as in pack/make.py (a test looks)
const ID: &str = "6f0c2f4e-9b3d-4f7e-a1c6-2d58e07b9a14";
const VERSION: [u64; 3] = [1, 0, 1];
const NAME: &str = "HaveN Vanilla";

fn is_ours(folder: &Path) -> Option<Value> {
    let m: Value = serde_json::from_slice(&std::fs::read(folder.join("manifest.json")).ok()?).ok()?;
    (m["header"]["uuid"] == ID).then(|| m["header"]["version"].clone())
}

/// the same list with our pack in it, at the end (the first of the list stands over the others), or without it. None: nothing changes
fn list(text: Option<&str>, on: bool) -> Result<Option<String>, ()> {
    let mut all: Vec<Value> = match text.map(|t| t.trim_start_matches('\u{feff}').trim()) {
        None | Some("") => vec![],
        // (a list we cannot read is the player's, and stays as it is)
        Some(t) => serde_json::from_str(t).map_err(|_| ())?,
    };
    let before = all.clone();
    let ours = |p: &Value| p["pack_id"].as_str().is_some_and(|id| id.eq_ignore_ascii_case(ID));
    let now = json!({ "pack_id": ID, "version": VERSION });
    match all.iter().position(ours) {
        Some(k) if on => all[k]["version"] = now["version"].clone(),
        Some(_) => all.retain(|p| !ours(p)),
        None if on => all.push(now),
        None => {}
    }
    Ok((all != before).then(|| serde_json::to_string_pretty(&all).unwrap_or_default() + "\n"))
}

fn write(file: &Path, text: &str) -> std::io::Result<()> {
    let new = file.with_extension("json.haven");
    std::fs::write(&new, text)?;
    std::fs::rename(new, file)
}

fn unpack(packs: &Path) -> Result<(), String> {
    let wrong = |_| "I couldn't put HaveN's pack into Minecraft.".to_string();
    let home = packs.join(NAME);
    if home.exists() && is_ours(&home).is_none() {
        return Err("There is another pack with the name HaveN Vanilla.".into());
    }
    if is_ours(&home).is_some_and(|v| v == json!(VERSION)) {
        return Ok(());
    }
    std::fs::create_dir_all(packs).map_err(wrong)?;
    // (beside the packs and not in them: Minecraft must never find it half unpacked)
    let work = packs.with_file_name(".haven-vanilla");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(work.join("new")).map_err(wrong)?;
    let done = (|| {
        std::fs::write(work.join("pack.zip"), PACK)?;
        let ok = Command::new("/usr/bin/ditto").args(["-xk"]).arg(work.join("pack.zip")).arg(work.join("new")).status()?.success();
        if !ok || is_ours(&work.join("new")).is_none() {
            return Err(std::io::Error::other("not unpacked"));
        }
        if home.exists() {
            std::fs::rename(&home, work.join("old"))?;
        }
        std::fs::rename(work.join("new"), &home)
    })();
    let _ = std::fs::remove_dir_all(&work);
    done.map_err(wrong)
}

/// `place`: Minecraft's com.mojang folder for everybody (…/Users/Shared/games/com.mojang)
pub fn put(place: &Path, on: bool) -> Result<(), String> {
    let users = place.ancestors().nth(3).ok_or("I couldn't find Minecraft's folder.")?;
    let packs = place.join("resource_packs");
    if on {
        unpack(&packs)?;
    }
    let lists: Vec<PathBuf> = std::fs::read_dir(users).into_iter().flatten().flatten().map(|u| u.path().join("games/com.mojang/minecraftpe")).filter(|d| d.is_dir()).map(|d| d.join("global_resource_packs.json")).collect();
    for file in lists {
        let text = std::fs::read_to_string(&file).ok();
        if text.is_none() && file.exists() {
            continue;
        }
        if let Ok(Some(new)) = list(text.as_deref(), on) {
            write(&file, &new).map_err(|_| "I couldn't change Minecraft's list of packs.")?;
        }
    }
    // (taken out only when no list names it any more, and only if it is really ours)
    if !on && is_ours(&packs.join(NAME)).is_some() {
        std::fs::remove_dir_all(packs.join(NAME)).map_err(|_| "I couldn't take HaveN's pack out.")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(p: &Path) -> Value {
        serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap()
    }
    #[test]
    fn in_and_out_again() {
        let users = std::env::temp_dir().join(format!("haven-vanilla-{}/Users", std::process::id()));
        let of = |who: &str| users.join(who).join("games/com.mojang");
        for who in ["Shared", "123", "456"] {
            std::fs::create_dir_all(of(who).join("minecraftpe")).unwrap();
        }
        std::fs::create_dir_all(users.join("789/games/com.mojang")).unwrap();
        let mine = "[\n\t{\n\t\t\"pack_id\" : \"aaaa\",\n\t\t\"subpack\" : \"x\",\n\t\t\"version\" : [ 1, 2, 3 ]\n\t}\n]\n";
        let file = |who: &str| of(who).join("minecraftpe/global_resource_packs.json");
        std::fs::write(file("123"), mine).unwrap();
        std::fs::write(file("456"), "[ broken").unwrap();
        let place = of("Shared");
        for _ in 0..2 {
            put(&place, true).unwrap();
            let l = read(&file("123"));
            assert_eq!(l.as_array().unwrap().len(), 2, "once, however often");
            assert_eq!((l[0]["pack_id"].as_str(), l[0]["subpack"].as_str(), l[1]["pack_id"].as_str()), (Some("aaaa"), Some("x"), Some(ID)));
            assert_eq!(read(&file("Shared")).as_array().unwrap().len(), 1);
        }
        assert_eq!(std::fs::read_to_string(file("456")).unwrap(), "[ broken", "what we cannot read stays");
        assert!(!users.join("789/games/com.mojang/minecraftpe").exists());
        let home = place.join("resource_packs/HaveN Vanilla");
        for f in ["manifest.json", "pack_icon.png", "font/default8.png", "ui/progress_screen.json", "ui/haven_vanilla.json", "textures/ui/panorama_5.png", "textures/ui/haven_vanilla/view_friends.png"] {
            assert!(home.join(f).is_file(), "{f}");
        }
        assert!(!place.join(".haven-vanilla").exists());
        // an older one is exchanged, a newer copy of the same is left alone
        std::fs::write(home.join("manifest.json"), format!("{{\"header\":{{\"uuid\":\"{ID}\",\"version\":[0,9,0]}}}}")).unwrap();
        std::fs::write(home.join("left over"), "x").unwrap();
        put(&place, true).unwrap();
        assert_eq!((is_ours(&home), home.join("left over").exists()), (Some(json!(VERSION)), false));
        put(&place, false).unwrap();
        assert!(!home.exists());
        assert_eq!(read(&file("123")), json!([{ "pack_id": "aaaa", "subpack": "x", "version": [1, 2, 3] }]));
        // somebody else's pack with the same name is never touched
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(home.join("manifest.json"), "{\"header\":{\"uuid\":\"other\"}}").unwrap();
        assert!(put(&place, true).is_err());
        put(&place, false).unwrap();
        assert!(home.exists());
        std::fs::remove_dir_all(users.parent().unwrap()).unwrap();
    }
}
