//! The dressing room: the skins and capes a player has on this Mac, and the ones they add. The ones they add stand in a folder of the
//! launcher and, for Minecraft, in one skin pack of our own, "HaveN wardrobe" (com.mojang/skin_packs), the way anybody can import one.
//! Which skin is worn stands in Minecraft's own settings (game_skintypefull: the pack's id, "_", the skin's name). What the player wore before
//! is remembered and can be put back. Nothing of Mojang's is copied into the launcher: their nine skins are shown from the player's own
//! Minecraft, and bought ones, which are locked, are only named.

use crate::{dev, inside, points, shaders};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

type Answer<T> = Result<T, String>;
/// our skin pack, and the module in it: always the same, so Minecraft knows it again
const OURS: &str = "076e8e4e-e336-4afe-8530-ae696f66c226";
const MODULE: &str = "e1a3dfa0-46f8-4344-a5d4-53afc2b36cfb";
/// a picture the player imported inside of Minecraft, and a look made in its Character Creator
const IMPORTED: &str = "aaaaaaaa-7b21-4637-9b63-8ad63622ef01";
const CREATOR: &str = "5eb65f73-af11-448e-82aa-1b7b165316ad";
/// a pack may have no more than this (Mojang's own checker), and no picture of a skin is bigger
const MOST: usize = 80;
const BIGGEST: usize = 400_000;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Look {
    id: String,
    name: String,
    slim: bool,
    /// what the page calls its cape, or none. The cape's picture lies beside the skin's
    #[serde(default)]
    cape: Option<String>,
}
#[derive(Serialize, Deserialize, Default, Debug)]
struct Kept {
    #[serde(default)]
    looks: Vec<Look>,
    /// capes the player made: their number and their name
    #[serde(default)]
    capes: Vec<(String, String)>,
    /// what was worn before the first of ours
    #[serde(default)]
    before: Option<String>,
}

/// where everything is: the launcher's own folder, com.mojang, the player's settings of Minecraft, and Minecraft itself
pub struct Room {
    pub home: PathBuf,
    pub place: PathBuf,
    pub options: Option<PathBuf>,
    pub game: Option<PathBuf>,
}

fn picture(file: &Path) -> Option<String> {
    let b = std::fs::read(file).ok().filter(|b| b.len() <= BIGGEST)?;
    Some(format!("data:image/png;base64,{}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b)))
}
/// a picture as a skin has it: 64 x 64, the old 64 x 32, or twice as fine
fn is_skin(file: &Path) -> bool {
    file.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")) && matches!(shaders::size_of(file), Some((64, 64) | (64, 32) | (128, 128)))
}
/// ids and names from the page are ours: letters and numbers. So they can name nothing outside of the folder
fn safe(id: &str) -> Answer<&str> {
    if !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_alphanumeric()) { Ok(id) } else { Err("There is no such skin.".into()) }
}
fn called(name: &str) -> String {
    // (nothing but signs and spaces is no name)
    if !name.chars().any(char::is_alphanumeric) { return String::new(); }
    let name: String = dev::clean(name).chars().take(24).collect();
    name.trim().to_string()
}

impl Room {
    fn kept(&self) -> Kept {
        std::fs::read_to_string(self.home.join("wardrobe.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }
    fn keep(&self, kept: &Kept) -> Answer<()> {
        let fresh = self.home.join(".wardrobe.tmp");
        std::fs::write(&fresh, serde_json::to_string_pretty(kept).unwrap_or_default()).and_then(|_| std::fs::rename(&fresh, self.home.join("wardrobe.json"))).map_err(|_| "I couldn't save that.".into())
    }
    fn file(&self, id: &str, what: &str) -> PathBuf {
        self.home.join(format!("{id}{what}.png"))
    }
    /// what Minecraft wears now: (the pack's id, the skin's name in it)
    fn worn(&self) -> Option<(String, String)> {
        let text = std::fs::read_to_string(self.options.as_ref()?).ok()?;
        let v = text.lines().find_map(|l| l.strip_prefix("game_skintypefull:"))?.trim().to_string();
        (v.is_char_boundary(36) && v.len() > 37 && v[36..].starts_with('_')).then(|| (v[..36].to_lowercase(), v[37..].to_string()))
    }
    /// the skins of one skin pack
    fn of_pack(&self, at: &Path, from: Option<&str>, all: &mut Vec<Value>) {
        let (Some(m), Some(skins)) = (dev::manifest(at), dev::json_of(&at.join("skins.json"))) else { return };
        let id = m["header"]["uuid"].as_str().unwrap_or("").to_lowercase();
        if id.len() != 36 || id == OURS {
            return;
        }
        let texts = std::fs::read_to_string(at.join("texts/en_US.lang")).unwrap_or_default();
        let text = |key: &str| texts.lines().find_map(|l| l.trim_start_matches('\u{feff}').strip_prefix(key)?.strip_prefix('=')).map(|t| dev::clean(t.split('\t').next().unwrap_or(t)));
        let pack = from.map(String::from).or_else(|| text(&format!("skinpack.{}", skins["localization_name"].as_str()?))).unwrap_or_else(|| dev::clean(m["header"]["name"].as_str().unwrap_or("skins")));
        for s in skins["skins"].as_array().into_iter().flatten() {
            // (Minecraft's own pack also has places for a skin that is not there yet: an empty picture)
            if from.is_some() && s["type"].as_str().is_some_and(|t| t.starts_with("custom")) {
                continue;
            }
            let (Some(name), Some(file)) = (s["localization_name"].as_str(), s["texture"].as_str().filter(|f| !f.contains("..") && !f.starts_with('/'))) else { continue };
            let file = at.join(file);
            if !is_skin(&file) || all.len() > 400 {
                continue;
            }
            let shown = text(&format!("skin.{}.{name}", skins["localization_name"].as_str().unwrap_or(""))).unwrap_or_else(|| dev::clean(name));
            all.push(json!({ "key": format!("{id}_{name}"), "name": shown, "from": pack, "slim": s["geometry"].as_str().is_some_and(|g| g.ends_with("Slim")), "png": picture(&file) }));
        }
    }

    /// everything the page shows
    pub fn look(&self) -> Value {
        let (kept, worn) = (self.kept(), self.worn());
        let mut all: Vec<Value> = kept.looks.iter().filter_map(|l| Some(json!({ "key": format!("{OURS}_Skin{}", l.id), "id": l.id, "name": l.name, "from": "yours", "slim": l.slim, "cape": l.cape, "png": picture(&self.file(&l.id, ""))? }))).collect();
        let account = self.options.as_ref().and_then(|o| Some(o.parent()?.parent()?.to_path_buf()));
        // (the player's own folder and the shared one can be the same)
        let mut places: Vec<PathBuf> = [account, Some(self.place.clone())].into_iter().flatten().collect();
        places.dedup();
        for p in &places {
            for f in std::fs::read_dir(p.join("custom_skins")).into_iter().flatten().flatten().map(|f| f.path()).filter(|f| is_skin(f)) {
                let name = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                all.push(json!({ "key": format!("{IMPORTED}_{name}"), "name": "imported", "from": "imported", "png": picture(&f) }));
            }
        }
        for p in &places {
            let mut packs: Vec<_> = std::fs::read_dir(p.join("skin_packs")).into_iter().flatten().flatten().map(|d| d.path()).filter(|d| d.is_dir()).collect();
            packs.sort();
            packs.iter().for_each(|d| self.of_pack(d, None, &mut all));
        }
        if let Some(g) = &self.game {
            self.of_pack(&g.join("data/skin_packs/vanilla"), Some("minecraft"), &mut all);
        }
        let key = worn.as_ref().map(|(id, name)| format!("{id}_{name}"));
        // (Minecraft writes a pack's id small or big, as it likes)
        let known = key.as_ref().and_then(|k| all.iter().find(|s| s["key"].as_str().is_some_and(|x| x.eq_ignore_ascii_case(k)))).map(|s| s["key"].clone());
        let kind = match (&worn, &known) { (None, _) => "none", (_, Some(_)) => "here", (Some((id, _)), _) if id == CREATOR => "creator", _ => "bought" };
        json!({
            "skins": all, "worn": known, "kind": kind, "ready": self.options.is_some(),
            "capes": kept.capes.iter().filter_map(|(id, name)| Some(json!({ "id": id, "name": name, "png": picture(&self.file(id, "-cape"))? }))).collect::<Vec<_>>(),
            "before": kept.before.is_some() && worn.is_some_and(|(id, _)| id == OURS),
        })
    }

    /// saves what the page made: a picture as base64, already in the size a skin or a cape has
    fn save(&self, png: &str, to: &Path, cape: bool) -> Answer<()> {
        let wrong = || "This picture is no skin.".to_string();
        let b = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, png.split_once("base64,").map_or(png, |(_, b)| b)).ok().filter(|b| b.len() <= BIGGEST).ok_or_else(wrong)?;
        let fresh = self.home.join(".new.png");
        std::fs::create_dir_all(&self.home).and_then(|_| std::fs::write(&fresh, b)).map_err(|_| "I couldn't save that.".to_string())?;
        let fits = if cape { shaders::size_of(&fresh) == Some((64, 32)) } else { matches!(shaders::size_of(&fresh), Some((64, 64) | (128, 128))) };
        if !fits {
            let _ = std::fs::remove_file(&fresh);
            return Err(wrong());
        }
        std::fs::rename(&fresh, to).map_err(|_| "I couldn't save that.".into())
    }
    /// a new skin, or a changed one. Gives back its id
    pub fn skin(&self, wish: &Wish) -> Answer<String> {
        let mut kept = self.kept();
        let id = match &wish.id { Some(id) => safe(id)?.to_string(), None => fresh_id() };
        let at = kept.looks.iter().position(|l| l.id == id);
        if at.is_none() && (wish.id.is_some() || wish.png.is_none()) {
            return Err("There is no such skin.".into());
        }
        if at.is_none() && kept.looks.len() >= MOST {
            return Err(format!("Your dressing room is full: {MOST} skins fit. Remove one first."));
        }
        if let Some(png) = &wish.png { self.save(png, &self.file(&id, ""), false)?; }
        if let Some(png) = &wish.cape_png { self.save(png, &self.file(&id, "-worn"), true)?; }
        let name = Some(called(&wish.name)).filter(|n| !n.is_empty()).unwrap_or_else(|| "my skin".into());
        let look = Look { id: id.clone(), name, slim: wish.slim, cape: wish.cape.clone().filter(|_| self.file(&id, "-worn").is_file()) };
        match at { Some(k) => kept.looks[k] = look, None => kept.looks.insert(0, look) }
        self.keep(&kept)?;
        Ok(id)
    }
    pub fn cape(&self, name: &str, png: &str) -> Answer<String> {
        let (id, mut kept) = (fresh_id(), self.kept());
        if kept.capes.len() >= MOST {
            return Err("You have a lot of capes. Remove one first.".into());
        }
        self.save(png, &self.file(&id, "-cape"), true)?;
        kept.capes.insert(0, (id.clone(), Some(called(name)).filter(|n| !n.is_empty()).unwrap_or_else(|| "my cape".into())));
        self.keep(&kept)?;
        Ok(id)
    }
    /// throws one away: its picture goes into the Trash
    pub fn throw(&self, id: &str, throw: impl Fn(&Path) -> bool) -> Answer<()> {
        let (id, mut kept) = (safe(id)?, self.kept());
        for f in ["", "-cape", "-worn"].map(|w| self.file(id, w)).iter().filter(|f| f.is_file()) {
            if !throw(f) {
                return Err("I couldn't put it into the Trash.".into());
            }
        }
        kept.looks.retain(|l| l.id != id);
        kept.capes.retain(|(c, _)| c != id);
        self.keep(&kept)
    }

    /// our skin pack anew, with everything that is in the dressing room. (Minecraft reads a pack again when its version is a higher one)
    fn pack(&self, kept: &Kept) -> Answer<()> {
        let wrong = |_: std::io::Error| "I couldn't write into com.mojang.".to_string();
        let (at, stage) = (self.place.join("skin_packs").join("HaveN wardrobe"), self.home.join(".pack"));
        let last = dev::manifest(&at).and_then(|m| m["header"]["version"][2].as_u64()).unwrap_or(0);
        let _ = std::fs::remove_dir_all(&stage);
        std::fs::create_dir_all(stage.join("texts")).map_err(wrong)?;
        let version = json!([1, 0, last + 1]);
        let mut skins = Vec::new();
        let mut texts = String::from("skinpack.HavenWardrobe=HaveN wardrobe\n");
        for l in &kept.looks {
            let name = format!("Skin{}", l.id);
            if std::fs::copy(self.file(&l.id, ""), stage.join(format!("{name}.png"))).is_err() {
                continue;
            }
            let mut s = json!({ "localization_name": name, "geometry": if l.slim { "geometry.humanoid.customSlim" } else { "geometry.humanoid.custom" }, "texture": format!("{name}.png"), "type": "free" });
            if l.cape.is_some() && std::fs::copy(self.file(&l.id, "-worn"), stage.join(format!("{name}cape.png"))).is_ok() {
                s["cape"] = format!("{name}cape.png").into();
            }
            texts += &format!("skin.HavenWardrobe.{name}={}\n", l.name);
            skins.push(s);
        }
        let write = |name: &str, what: Value| std::fs::write(stage.join(name), serde_json::to_string_pretty(&what).unwrap_or_default());
        write("manifest.json", json!({ "format_version": 2, "header": { "name": "HaveN wardrobe", "description": "Your skins from the HaveN Launcher", "uuid": OURS, "version": version }, "modules": [{ "type": "skin_pack", "uuid": MODULE, "version": version }] })).map_err(wrong)?;
        write("skins.json", json!({ "serialize_name": "HavenWardrobe", "localization_name": "HavenWardrobe", "skins": skins })).map_err(wrong)?;
        std::fs::write(stage.join("texts/en_US.lang"), texts).map_err(wrong)?;
        std::fs::create_dir_all(self.place.join("skin_packs")).map_err(wrong)?;
        // (the one from before makes room, and is only gone once the new one stands)
        let old = self.home.join(".pack-before");
        let _ = std::fs::remove_dir_all(&old);
        let had = at.exists();
        if had { std::fs::rename(&at, &old).map_err(wrong)?; }
        std::fs::rename(&stage, &at).map_err(|e| { if had { let _ = std::fs::rename(&old, &at); } wrong(e) })?;
        let _ = std::fs::remove_dir_all(&old);
        Ok(())
    }
    /// puts a skin on. Only while Minecraft is closed: it writes its settings when it ends
    pub fn wear(&self, key: &str) -> Answer<()> {
        let options = self.options.as_ref().ok_or("Start Minecraft once, then you can change your skin here.")?;
        if key.len() > 200 || key.contains(['\n', '\r']) || !self.look()["skins"].as_array().is_some_and(|a| a.iter().any(|s| s["key"] == key)) {
            return Err("There is no such skin.".into());
        }
        let (mut kept, worn) = (self.kept(), self.worn());
        if key.starts_with(OURS) {
            self.pack(&kept)?;
        }
        if let Some((id, name)) = worn.filter(|(id, _)| id != OURS) {
            kept.before = Some(format!("{id}_{name}"));
            self.keep(&kept)?;
        }
        inside::word(options, "game_skintypefull", key)
    }
    /// what was worn before the first of ours
    pub fn back(&self) -> Answer<()> {
        let options = self.options.as_ref().ok_or("Start Minecraft once, then you can change your skin here.")?;
        inside::word(options, "game_skintypefull", &self.kept().before.ok_or("I don't know what you wore before.")?)
    }
}
fn fresh_id() -> String {
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    let id = LAST.fetch_max(now, std::sync::atomic::Ordering::SeqCst).max(now);
    LAST.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    format!("{id:x}")
}

#[derive(Deserialize)]
pub struct Wish {
    id: Option<String>,
    #[serde(default)]
    name: String,
    #[serde(default)]
    slim: bool,
    png: Option<String>,
    cape: Option<String>,
    cape_png: Option<String>,
}

/// a picture from the player's Mac for the page, which makes a skin or a cape of it
pub fn read(file: &Path) -> Answer<Value> {
    let kind = match file.extension().unwrap_or_default().to_string_lossy().to_lowercase().as_str() { "png" => "png", "jpg" | "jpeg" => "jpeg", _ => return Err("I need a picture: .png or .jpg.".into()) };
    let b = std::fs::read(file).ok().filter(|b| b.len() <= 20_000_000).ok_or("I couldn't read this picture.")?;
    Ok(json!({ "name": called(&file.file_stem().unwrap_or_default().to_string_lossy()), "png": format!("data:image/{kind};base64,{}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b)) }))
}
pub fn trash(p: &Path) -> bool {
    points::to_trash(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// the first bytes of a picture, and some to follow
    fn png(x: u32, y: u32) -> String {
        let b = [b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".as_slice(), &x.to_be_bytes(), &y.to_be_bytes(), &[8, 6, 0, 0, 0]].concat();
        format!("data:image/png;base64,{}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b))
    }
    fn raw(x: u32, y: u32) -> Vec<u8> {
        base64::Engine::decode(&base64::engine::general_purpose::STANDARD, png(x, y).split_once(',').unwrap().1).unwrap()
    }
    fn write(at: PathBuf, what: impl AsRef<[u8]>) {
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, what).unwrap();
    }
    fn room(name: &str) -> (PathBuf, Room) {
        let p = std::env::temp_dir().join(format!("haven-wardrobe-{name}-{}", std::process::id()));
        write(p.join("Users/7/games/com.mojang/minecraftpe/options.txt"), "gfx_vsync:1\r\ngame_skintypefull:c18e65aa-7b21-4637-9b63-8ad63622ef01_Steve\r\nmusic:1\r\n");
        write(p.join("game/data/skin_packs/vanilla/manifest.json"), r#"{ "header": { "name": "pack.name", "uuid": "c18e65aa-7b21-4637-9b63-8ad63622ef01", "version": [1, 0, 0] } }"#);
        write(p.join("game/data/skin_packs/vanilla/skins.json"), r#"{ "localization_name": "V", "skins": [{ "localization_name": "Steve", "geometry": "geometry.humanoid.custom", "texture": "steve.png" }, { "localization_name": "Alex", "geometry": "geometry.humanoid.customSlim", "texture": "alex.png" }, { "localization_name": "Custom", "texture": "steve.png", "type": "custom_user" }, { "localization_name": "Bad", "texture": "../../steve.png" }] }"#);
        write(p.join("game/data/skin_packs/vanilla/steve.png"), raw(64, 64));
        write(p.join("game/data/skin_packs/vanilla/alex.png"), raw(64, 64));
        write(p.join("Users/7/games/com.mojang/custom_skins/abc.png"), raw(64, 32));
        write(p.join("Users/7/games/com.mojang/custom_skins/photo.png"), raw(640, 480));
        std::fs::create_dir_all(p.join("Users/Shared/games/com.mojang")).unwrap();
        std::fs::create_dir_all(p.join("own")).unwrap();
        let r = Room { home: p.join("own"), place: p.join("Users/Shared/games/com.mojang"), options: Some(p.join("Users/7/games/com.mojang/minecraftpe/options.txt")), game: Some(p.join("game")) };
        (p, r)
    }
    fn wish(id: Option<&str>, name: &str, png: Option<String>, cape: Option<&str>, cape_png: Option<String>) -> Wish {
        Wish { id: id.map(String::from), name: name.into(), slim: true, png, cape: cape.map(String::from), cape_png }
    }

    #[test]
    fn shows_what_is_there() {
        let (p, r) = room("look");
        let seen = r.look();
        let names: Vec<_> = seen["skins"].as_array().unwrap().iter().map(|s| format!("{} {} {}", s["from"].as_str().unwrap(), s["name"].as_str().unwrap(), s["slim"] == true)).collect();
        assert_eq!(names, ["imported imported false", "minecraft Steve false", "minecraft Alex true"]);
        assert_eq!((&seen["worn"], &seen["kind"], &seen["before"]), (&json!("c18e65aa-7b21-4637-9b63-8ad63622ef01_Steve"), &json!("here"), &json!(false)));
        std::fs::write(r.options.as_ref().unwrap(), format!("game_skintypefull:{CREATOR}_persona-1\n")).unwrap();
        assert_eq!((&r.look()["kind"], &r.look()["worn"]), (&json!("creator"), &Value::Null));
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn a_new_skin_is_worn_and_the_old_one_comes_back() {
        let (p, r) = room("wear");
        let id = r.skin(&wish(None, "My §6Knight!!", Some(png(64, 64)), Some("haven3"), Some(png(64, 32)))).unwrap();
        r.wear(&format!("{OURS}_Skin{id}")).unwrap();
        let pack = r.place.join("skin_packs/HaveN wardrobe");
        let skins = dev::json_of(&pack.join("skins.json")).unwrap();
        assert_eq!(skins["skins"][0], json!({ "localization_name": format!("Skin{id}"), "geometry": "geometry.humanoid.customSlim", "texture": format!("Skin{id}.png"), "cape": format!("Skin{id}cape.png"), "type": "free" }));
        assert!(std::fs::read_to_string(pack.join("texts/en_US.lang")).unwrap().contains(&format!("skin.HavenWardrobe.Skin{id}=My Knight\n")));
        assert_eq!(std::fs::read_to_string(r.options.as_ref().unwrap()).unwrap(), format!("gfx_vsync:1\r\ngame_skintypefull:{OURS}_Skin{id}\r\nmusic:1\r\n"));
        // (changed and worn again: a higher version, and what was worn before is still the player's own)
        r.skin(&wish(Some(&id), "Knight", None, None, None)).unwrap();
        r.wear(&format!("{OURS}_Skin{id}")).unwrap();
        assert_eq!(dev::manifest(&pack).unwrap()["header"]["version"], json!([1, 0, 2]));
        assert!(dev::json_of(&pack.join("skins.json")).unwrap()["skins"][0]["cape"].is_null());
        let seen = r.look();
        assert_eq!((&seen["kind"], &seen["before"], seen["skins"].as_array().unwrap().len()), (&json!("here"), &json!(true), 4));
        r.back().unwrap();
        assert_eq!((&r.look()["worn"], &r.look()["before"]), (&json!("c18e65aa-7b21-4637-9b63-8ad63622ef01_Steve"), &json!(false)));
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn takes_nothing_wrong() {
        let (p, r) = room("wrong");
        assert!(r.skin(&wish(None, "a", Some(png(640, 480)), None, None)).is_err() && r.skin(&wish(None, "a", Some("%%".into()), None, None)).is_err());
        assert!(r.skin(&wish(Some("../x"), "a", Some(png(64, 64)), None, None)).is_err() && r.skin(&wish(Some("nobody"), "a", Some(png(64, 64)), None, None)).is_err());
        assert!(r.cape("a", &png(64, 64)).is_err() && r.wear("c18e65aa-7b21-4637-9b63-8ad63622ef01_Nobody").is_err() && r.wear("x\nmusic:0").is_err());
        assert!(r.back().is_err());
        assert_eq!(std::fs::read_dir(&r.home).unwrap().count(), 0);
        let (a, b) = (r.cape("Red", &png(64, 32)).unwrap(), r.skin(&wish(None, "", Some(png(128, 128)), None, None)).unwrap());
        assert_ne!(a, b);
        assert_eq!((&r.look()["capes"][0]["name"], &r.look()["skins"][0]["name"]), (&json!("Red"), &json!("my skin")));
        for id in [&a, &b] { r.throw(id, |f| std::fs::remove_file(f).is_ok()).unwrap(); }
        assert_eq!((r.look()["capes"].as_array().unwrap().len(), r.look()["skins"].as_array().unwrap().len()), (0, 3));
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    #[ignore = "looks at this Mac"]
    fn real_room() {
        let place = crate::engine::Engine::place().unwrap();
        let game = crate::engine::Engine::or_say().unwrap().ask(&["status"]).ok().and_then(|s| crate::engine::newest(&s["installed"]).and_then(|b| b["path"].as_str().map(PathBuf::from)));
        let began = std::time::Instant::now();
        let seen = Room { home: std::env::temp_dir().join("haven-nothing"), options: inside::file(&place), place, game }.look();
        let from = |f: &str| seen["skins"].as_array().unwrap().iter().filter(|s| s["from"] == f).count();
        println!("minecraft {} | imported {} | all {} | what is worn: {} | {} ms", from("minecraft"), from("imported"), seen["skins"].as_array().unwrap().len(), seen["kind"], began.elapsed().as_millis());
    }
}
