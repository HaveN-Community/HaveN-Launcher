//! Minecraft's own settings (options.txt), the few that decide how fast it runs. The game writes the whole file when it
//! closes, so they are changed only while it is closed; every other line stays as it is, and the file before the change is kept.

use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// name in the launcher, name in the file, what it may be. (1.26.71: graphics 0 simple, 1 fancy, 2 vibrant visuals; how far
/// one sees is counted in blocks, 16 to a chunk)
const KEYS: [(&str, &str, &[i64]); 18] = [
    ("graphics", "graphics_mode", &[0, 1, 2]),
    ("distance", "gfx_viewdistance", &[80, 96, 128, 160, 192, 256, 352, 512]),
    ("edges", "gfx_msaa", &[1, 2, 4]),
    ("light", "gfx_smoothlighting", &[0, 1]),
    ("leaves", "gfx_transparentleaves", &[0, 1]),
    ("sky", "gfx_fancyskies", &[0, 1]),
    ("clouds", "gfx_toggleclouds", &[0, 1]),
    ("sway", "gfx_viewbobbing", &[0, 1]),
    // vibrant visuals. Read from the game's own level tables (renderer/platform_config/pc) and from the file it wrote: with
    // "favor performance" (preset 0) it has shadows and clouds "low" as 0, fog and mirrors "low" as 1, so those two have "off"
    // before it. Its own choices count only with preset 2, "custom"; a drawing size of 0 is "automatic", for the presets only
    ("preset", "graphics_quality_preset_mode", &[0, 1, 2]),
    ("vsize", "upscaling_percentage", &[0, 50, 66, 75, 100]),
    ("vsoft", "upscaling_mode", &[0, 1]),
    ("vfar", "deferred_viewdistance", &[8, 10, 12, 16, 20, 24]),
    ("shadows", "shadow_quality", &[0, 1, 2, 3]),
    ("fog", "volumetric_fog_quality", &[0, 1, 2, 3, 4]),
    ("mirror", "reflections_quality", &[0, 1, 2, 3, 4]),
    ("lamps", "block_light_quality", &[0, 1, 2, 3]),
    ("vclouds", "cloud_quality", &[0, 1, 2, 3]),
    ("half", "lighting_mixed_res_enabled", &[0, 1]),
];
/// for Developer mode's reload button: Minecraft may talk to a program on this Mac
const LINK: [(&str, i64); 2] = [("websockets_enabled", 1), ("websocket_encryption", 0)];

/// the options of whoever played last; `place` is Blockintosh's com.mojang folder (…/Users/Shared/games/com.mojang)
pub fn file(place: &Path) -> Option<PathBuf> {
    let users = place.ancestors().nth(3)?;
    let mut all: Vec<_> = std::fs::read_dir(users).ok()?.flatten().map(|u| u.path().join("games/com.mojang/minecraftpe/options.txt")).filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f))).collect();
    all.sort();
    all.pop().map(|(_, f)| f)
}

fn value(text: &str, key: &str) -> Option<i64> {
    text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(':')?.trim().parse().ok())
}

/// what is set now; a setting this Minecraft does not have is left out
pub fn read(text: &str) -> Map<String, Value> {
    let mut all: Map<String, Value> = KEYS.iter().filter_map(|(name, key, _)| Some((name.to_string(), value(text, key)?.into()))).collect();
    if LINK.iter().all(|(key, _)| value(text, key).is_some()) {
        all.insert("link".into(), LINK.iter().all(|(key, on)| value(text, key) == Some(*on)).into());
    }
    all
}

/// the same text with the wished values; an unknown name or value changes nothing at all
pub fn change(text: &str, wish: &Map<String, Value>) -> Result<String, String> {
    let mut lines = Vec::new();
    for (name, v) in wish {
        if name == "link" {
            let on = v.as_bool().ok_or("There is no such choice.")?;
            lines.extend(LINK.iter().map(|(key, yes)| (*key, if on { *yes } else { 1 - *yes })));
            continue;
        }
        let (_, key, may) = KEYS.iter().find(|(n, _, _)| n == name).ok_or("There is no such choice.")?;
        lines.push((*key, v.as_i64().filter(|v| may.contains(v)).ok_or("There is no such choice.")?));
    }
    Ok(text
        .split_inclusive('\n')
        .map(|line| match lines.iter().find(|(key, _)| line.strip_prefix(key).is_some_and(|rest| rest.starts_with(':'))) {
            Some((key, v)) => format!("{key}:{v}{}", &line[line.trim_end_matches(['\r', '\n']).len()..]),
            None => line.to_string(),
        })
        .collect())
}

pub fn write(file: &Path, wish: &Map<String, Value>) -> Result<(), String> {
    let wrong = |_| "I couldn't change Minecraft's settings.".to_string();
    let before = std::fs::read_to_string(file).map_err(wrong)?;
    let after = change(&before, wish)?;
    if after == before {
        return Ok(());
    }
    // (one copy of how it was, and never a half written file)
    std::fs::write(file.with_file_name("options.before-haven-launcher.txt"), &before).map_err(wrong)?;
    let fresh = file.with_file_name(".options-haven-launcher.tmp");
    std::fs::write(&fresh, after).and_then(|_| std::fs::rename(&fresh, file)).map_err(wrong)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const FILE: &str = "mp_username:Player\r\ngfx_viewdistance:80\r\ngfx_viewdistance_other:7\r\ngraphics_mode:1\r\ngfx_msaa:2\r\nwebsockets_enabled:0\r\nwebsocket_encryption:1\r\nlast:x";
    fn wish(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn reads_what_is_there() {
        assert_eq!(Value::from(read(FILE)), json!({ "distance": 80, "graphics": 1, "edges": 2, "link": false }));
    }

    #[test]
    fn changes_only_its_own_lines() {
        let after = change(FILE, &wish(json!({ "distance": 160, "graphics": 0, "clouds": 1 }))).unwrap();
        assert_eq!(after, FILE.replace("gfx_viewdistance:80", "gfx_viewdistance:160").replace("graphics_mode:1", "graphics_mode:0"));
        let linked = change(FILE, &wish(json!({ "link": true }))).unwrap();
        assert_eq!(read(&linked)["link"], true);
        assert_eq!(change(&linked, &wish(json!({ "link": false }))).unwrap(), FILE);
    }

    #[test]
    fn refuses_what_it_does_not_know() {
        for bad in [json!({ "distance": 81 }), json!({ "graphics": "1\nx:1" }), json!({ "mp_username": 1 }), json!({ "link": 1 })] {
            assert!(change(FILE, &wish(bad)).is_err());
        }
    }

    #[test]
    fn keeps_a_copy() {
        let place = std::env::temp_dir().join(format!("haven-inside-{}", std::process::id()));
        let file_ = place.join("Users/123/games/com.mojang/minecraftpe/options.txt");
        std::fs::create_dir_all(file_.parent().unwrap()).unwrap();
        std::fs::write(&file_, FILE).unwrap();
        let shared = place.join("Users/Shared/games/com.mojang");
        std::fs::create_dir_all(&shared).unwrap();
        assert_eq!(file(&shared).as_deref(), Some(file_.as_path()));
        write(&file_, &wish(json!({ "edges": 1 }))).unwrap();
        assert_eq!(read(&std::fs::read_to_string(&file_).unwrap())["edges"], 1);
        assert_eq!(std::fs::read_to_string(file_.with_file_name("options.before-haven-launcher.txt")).unwrap(), FILE);
        std::fs::remove_dir_all(place).unwrap();
    }
}
