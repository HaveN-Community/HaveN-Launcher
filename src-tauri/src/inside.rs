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
/// how the game looks, sounds and feels: nothing here decides how fast it runs. From, to, and how many steps there are in one (20: 0.05, 0.1 ...).
/// (1.26.71. The menu's size counts down from the biggest one; names of the values: https://minecraft.wiki/w/Options.txt)
const TASTE: [(&str, &str, f64, f64, f64); 31] = [
    ("glow", "bloom_strength", 0.0, 1.0, 20.0),
    ("fov", "gfx_field_of_view", 30.0, 110.0, 1.0),
    ("bright", "gfx_gamma", 0.0, 1.0, 20.0),
    ("gui", "gfx_guiscale_offset", -2.0, 0.0, 1.0),
    ("hud", "gfx_interface_opacity", 0.0, 1.0, 20.0),
    ("nodoll", "gfx_hidepaperdoll", 0.0, 1.0, 1.0),
    ("nohand", "gfx_hidehand", 0.0, 1.0, 1.0),
    ("loud", "audio_main", 0.0, 1.0, 20.0),
    ("music", "audio_music", 0.0, 1.0, 20.0),
    ("caves", "audio_ambient", 0.0, 1.0, 20.0),
    ("blocks", "audio_block", 0.0, 1.0, 20.0),
    ("monsters", "audio_hostile", 0.0, 1.0, 20.0),
    ("animals", "audio_neutral", 0.0, 1.0, 20.0),
    ("jukebox", "audio_record", 0.0, 1.0, 20.0),
    ("players", "audio_player", 0.0, 1.0, 20.0),
    ("weather", "audio_weather", 0.0, 1.0, 20.0),
    ("mouse", "ctrl_sensitivity2_mouse", 0.0, 1.0, 20.0),
    ("invert", "ctrl_invertmouse_mouse", 0.0, 1.0, 1.0),
    ("jump", "ctrl_autojump_mouse", 0.0, 1.0, 1.0),
    ("sneak", "ctrl_togglecrouch_mouse", 0.0, 1.0, 1.0),
    ("leave", "pause_menu_on_focus_lost", 0.0, 1.0, 1.0),
    ("hurt", "gfx_damagebobbing", 0.0, 1.0, 20.0),
    ("shake", "camera_shake", 0.0, 1.0, 1.0),
    ("wobble", "screen_distortion", 0.0, 1.0, 20.0),
    ("dark", "darkness_effect_modifier", 0.0, 1.0, 20.0),
    ("noflash", "hide_endflash", 0.0, 1.0, 1.0),
    ("glint", "glint_strength", 0.0, 1.0, 20.0),
    ("chatback", "gfx_chat_background_opacity", 0.0, 1.0, 20.0),
    ("captions", "enable_gameplay_subtitles", 0.0, 1.0, 1.0),
    ("aloud", "chat_text_to_speech", 0.0, 1.0, 1.0),
    ("trusted", "only_show_trusted_skins", 0.0, 1.0, 1.0),
];
/// for Developer mode's reload button: Minecraft may talk to a program on this Mac
const LINK: [(&str, i64); 2] = [("websockets_enabled", 1), ("websocket_encryption", 0)];

/// the options of whoever played last. "Shared" belongs to nobody: the game uses it only until somebody is signed in, and the engine writes it right after
/// the player's own, so it is often the newest. It counts only when there is no other; `place` is Blockintosh's com.mojang folder (…/Users/Shared/games/com.mojang)
pub fn file(place: &Path) -> Option<PathBuf> {
    let users = place.ancestors().nth(3)?;
    let mut all: Vec<_> = std::fs::read_dir(users).ok()?.flatten().map(|u| u.path().join("games/com.mojang/minecraftpe/options.txt")).filter_map(|f| Some((!f.starts_with(users.join("Shared")), f.metadata().ok()?.modified().ok()?, f))).collect();
    all.sort();
    all.pop().map(|(.., f)| f)
}

fn value(text: &str, key: &str) -> Option<i64> {
    text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(':')?.trim().parse().ok())
}

/// a whole number as one: 1, not 1.0
fn plain(v: f64) -> Value {
    if v.fract() == 0.0 && v.abs() < 1e6 { (v as i64).into() } else { v.into() }
}

/// what is set now; a setting this Minecraft does not have is left out
pub fn read(text: &str) -> Map<String, Value> {
    let part = |key| text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(':')?.trim().parse::<f64>().ok()).filter(|v| v.is_finite());
    let mut all: Map<String, Value> = KEYS.iter().filter_map(|(name, key, _)| Some((name.to_string(), value(text, key)?.into()))).collect();
    all.extend(TASTE.iter().filter_map(|(name, key, ..)| Some((name.to_string(), plain(part(key)?)))));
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
            lines.extend(LINK.iter().map(|(key, yes)| (*key, Value::from(if on { *yes } else { 1 - *yes }))));
            continue;
        }
        if let Some((_, key, from, to, steps)) = TASTE.iter().find(|(n, ..)| n == name) {
            lines.push((*key, v.as_f64().filter(|v| (*from..=*to).contains(v) && (v * steps).round() / steps == *v).map(plain).ok_or("There is no such choice.")?));
            continue;
        }
        let (_, key, may) = KEYS.iter().find(|(n, _, _)| n == name).ok_or("There is no such choice.")?;
        lines.push((*key, v.as_i64().filter(|v| may.contains(v)).ok_or("There is no such choice.")?.into()));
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
    over(file, |before| change(before, wish))
}
/// the game's own full screen (F11) is not remembered: it starts in a window
pub fn in_a_window(file: &Path) -> Result<(), String> {
    over(file, |before| Ok(before.split_inclusive('\n').map(|l| if l.trim_end() == "gfx_fullscreen:1" { l.replacen(":1", ":0", 1) } else { l.to_string() }).collect()))
}
/// one line of words, as the skin's name (wardrobe.rs)
pub fn word(file: &Path, key: &str, v: &str) -> Result<(), String> {
    over(file, |before| {
        let mut there = false;
        let mut text: String = before.split_inclusive('\n').map(|line| if line.strip_prefix(key).is_some_and(|r| r.starts_with(':')) { there = true; format!("{key}:{v}{}", &line[line.trim_end_matches(['\r', '\n']).len()..]) } else { line.to_string() }).collect();
        if !there {
            text += &format!("{}{key}:{v}\n", if text.is_empty() || text.ends_with('\n') { "" } else { "\n" });
        }
        Ok(text)
    })
}
/// a file the game wrote whole: many lines, each a name and a value
pub fn healthy(text: &[u8]) -> bool {
    std::str::from_utf8(text).is_ok_and(|t| !t.contains('\0') && t.contains("gfx_viewdistance:") && t.lines().filter(|l| l.split_once(':').is_some_and(|(k, _)| !k.is_empty() && k.bytes().all(|b| b.is_ascii_graphic()))).count() >= 30)
}
fn good() -> PathBuf {
    crate::safe::folder().join("minecraft settings.txt")
}
/// a game ended well: how its settings were is kept, should they ever break
pub fn remember(file: &Path) {
    let now = std::fs::read(file).unwrap_or_default();
    if healthy(&now) && std::fs::read(good()).ok().as_deref() != Some(&now) {
        let _ = crate::safe::write(&good(), &now);
    }
}
/// good settings from before: those of the last game, or of before the launcher's last change
pub fn before(file: &Path) -> Option<Vec<u8>> {
    [good(), file.with_file_name("options.before-haven-launcher.txt")].iter().filter_map(|f| std::fs::read(f).ok()).find(|t| healthy(t))
}
pub fn bring_back(file: &Path) -> Result<(), String> {
    let old = before(file).ok_or("There are no settings from before.")?;
    // (the broken one stays beside it)
    let _ = std::fs::copy(file, file.with_file_name("options.broken.txt"));
    crate::safe::write(file, &old).map_err(|_| "I couldn't change Minecraft's settings.".into())
}
fn over(file: &Path, new: impl FnOnce(&str) -> Result<String, String>) -> Result<(), String> {
    let wrong = |_| "I couldn't change Minecraft's settings.".to_string();
    let before = std::fs::read_to_string(file).map_err(wrong)?;
    let after = new(&before)?;
    if after == before {
        return Ok(());
    }
    // (one copy of how it was, and never a half written file)
    std::fs::write(file.with_file_name("options.before-haven-launcher.txt"), &before).map_err(wrong)?;
    crate::safe::write(file, after.as_bytes()).map_err(wrong)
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
    fn a_broken_file_is_seen_and_comes_back() {
        let whole: String = (0..40).map(|k| format!("word_{k}:{k}\n")).collect::<String>() + FILE;
        assert!(healthy(whole.as_bytes()));
        for bad in [&b""[..], FILE.as_bytes(), &vec![0u8; 5000], whole.replace("gfx_viewdistance:", "x:").as_bytes(), &[whole.as_bytes(), b"\0"].concat(), &[whole.as_bytes(), b"\xff\xfe"].concat()] {
            assert!(!healthy(bad));
        }
        let r = std::env::temp_dir().join(format!("haven-options-{}", std::process::id()));
        std::fs::create_dir_all(&r).unwrap();
        let file = r.join("options.txt");
        std::fs::write(&file, &whole).unwrap();
        over(&file, |t| Ok(t.replace("gfx_msaa:2", "gfx_msaa:4"))).unwrap();
        std::fs::write(&file, "").unwrap();
        if !good().exists() { // (on a Mac with the launcher the kept one of the last game counts first)
            bring_back(&file).unwrap();
            assert_eq!(std::fs::read_to_string(&file).unwrap(), whole);
            assert!(r.join("options.broken.txt").exists());
        }
        std::fs::remove_dir_all(&r).unwrap();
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
    fn takes_parts_of_one() {
        let file = "audio_main:0.5\naudio_music:0.33\ngfx_field_of_view:60\ngfx_guiscale_offset:-1\nhide_endflash:0\nglint_strength:x\n";
        assert_eq!(Value::from(read(file)), json!({ "loud": 0.5, "music": 0.33, "fov": 60, "gui": -1, "noflash": 0 }));
        let after = change(file, &wish(json!({ "loud": 1, "music": 0.15, "fov": 90, "gui": -2 }))).unwrap();
        assert_eq!(after, "audio_main:1\naudio_music:0.15\ngfx_field_of_view:90\ngfx_guiscale_offset:-2\nhide_endflash:0\nglint_strength:x\n");
        // (every step the page's slider can stand on: it sends k / 20)
        assert!((0..=20).all(|k| change(file, &wish(json!({ "loud": k as f64 / 20.0 }))).is_ok()));
        for bad in [json!({ "loud": 0.55001 }), json!({ "loud": 1.05 }), json!({ "invert": 0.5 }), json!({ "loud": "1" }), json!({ "fov": 5 }), json!({ "gui": true })] {
            assert!(change(file, &wish(bad)).is_err());
        }
    }
    #[test]
    fn no_name_and_no_line_stands_twice() {
        let mut names: Vec<_> = KEYS.iter().map(|k| (k.0, k.1)).chain(TASTE.iter().map(|k| (k.0, k.1))).collect();
        let n = names.len();
        names.sort();
        names.dedup_by_key(|k| k.0);
        names.sort_by_key(|k| k.1);
        names.dedup_by_key(|k| k.1);
        assert_eq!(names.len(), n);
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
        // (the shared one is newer now, as after the engine saved something: the player's own is still the one)
        let nobodys = shared.join("minecraftpe/options.txt");
        std::fs::create_dir_all(nobodys.parent().unwrap()).unwrap();
        std::fs::write(&nobodys, FILE).unwrap();
        std::fs::File::options().write(true).open(&nobodys).unwrap().set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(60)).unwrap();
        assert_eq!(file(&shared).as_deref(), Some(file_.as_path()));
        let away = file_.with_file_name("away.txt");
        std::fs::rename(&file_, &away).unwrap();
        assert_eq!(file(&shared).as_deref(), Some(nobodys.as_path()), "before anybody was signed in");
        std::fs::rename(&away, &file_).unwrap();
        assert_eq!(read(&std::fs::read_to_string(&file_).unwrap())["edges"], 1);
        assert_eq!(std::fs::read_to_string(file_.with_file_name("options.before-haven-launcher.txt")).unwrap(), FILE);
        std::fs::remove_dir_all(place).unwrap();
    }
}
