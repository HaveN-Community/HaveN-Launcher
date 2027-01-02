//! The page "Packs" (the user, 1 January 2027: "below play in the sidebar is Packs ... importing or uploading addon packs, texture packs"): every pack that lies in Minecraft's own folders, what it is, whether it is on,
//! and the ways in and out. Texture packs are switched on here, in the game's list of packs that count everywhere. An add-on can't be: Minecraft only takes it inside of a world, so the page says that.
//! What a shader pack is and how heavy it is: shaders.rs. HaveN Resource Pack has the place at the top of the page for itself: vanilla.rs. Java's texture packs: java.rs.

use crate::{dev, java, menus, shaders};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

type Answer<T> = Result<T, String>;
/// lies in a pack that the player made fit for vibrant visuals: what stood in its manifest before
pub const FITS: &str = "haven_fits.json";

fn id(m: &Value) -> String {
    m["header"]["uuid"].as_str().unwrap_or("").to_lowercase()
}
fn needs(m: &Value) -> Vec<String> {
    m["dependencies"].as_array().into_iter().flatten().filter_map(|d| d["uuid"].as_str()).map(str::to_lowercase).collect()
}
fn all(place: &Path, folder: &str) -> Vec<(PathBuf, Value)> {
    shaders::inner(&place.join(folder)).into_iter().filter_map(|p| dev::manifest(&p).map(|m| (p, m))).collect()
}
/// two packs that belong together: one of them asks for the other
fn mates(a: &Value, b: &Value) -> bool {
    let (x, y) = (id(a), id(b));
    (!y.is_empty() && needs(a).contains(&y)) || (!x.is_empty() && needs(b).contains(&x))
}
fn folder(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// for the page. `memory`: of this Mac, in GB
pub fn look(place: &Path, list: &Path, memory: u64) -> Value {
    let on = shaders::told(list);
    let (looks, minds) = (all(place, "resource_packs"), all(place, "behavior_packs"));
    let mut rows: Vec<(usize, Value)> = Vec::new();
    for (p, m) in &looks {
        if dev::kind(m) != Some("rp") || id(m) == menus::PACK.to_lowercase() {
            continue;
        }
        let at = on.iter().position(|e| shaders::same(e, m));
        // (half of an add-on: it comes with the row of the other half)
        if at.is_none() && minds.iter().any(|(_, b)| mates(m, b)) {
            continue;
        }
        let (is, w) = (shaders::what(p, m), shaders::weighed(p, None));
        let world = m["header"]["pack_scope"] == "world";
        rows.push((at.unwrap_or(usize::MAX), json!({ "folder": folder(p), "where": "rp", "name": shaders::name_of(p, m), "version": dev::version(&m["header"]["version"]), "icon": shaders::face(p), "on": at.is_some(),
            "kind": if world { "world" } else { match is { "plain" | "java" => "textures", "vibrant" => "shader", other => other } }, "light": shaders::lets_light(m), "fitted": p.join(FITS).is_file(),
            "java": java::note(p).map(|(t, a)| json!([t, a])), "memory": w.memory, "strong": shaders::strength(&w, memory) })));
    }
    for (p, m) in &minds {
        rows.push((usize::MAX, json!({ "folder": folder(p), "where": "bp", "name": shaders::name_of(p, m), "version": dev::version(&m["header"]["version"]), "icon": shaders::face(p), "on": false, "kind": "addon", "looks": looks.iter().any(|(_, r)| mates(m, r)) })));
    }
    // (what is on stands first, in the order the game lays it over each other)
    rows.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1["name"].as_str().unwrap_or("").to_lowercase().cmp(&b.1["name"].as_str().unwrap_or("").to_lowercase())));
    json!({ "packs": rows.into_iter().map(|r| r.1).collect::<Vec<_>>() })
}
fn one(place: &Path, kind: &str, name: &str) -> Answer<(PathBuf, Value)> {
    let home = match kind { "rp" => "resource_packs", "bp" => "behavior_packs", _ => return Err("There is no such folder.".into()) };
    let p = place.join(home).join(name);
    if name.is_empty() || name.contains('/') || name.starts_with('.') || !p.is_dir() {
        return Err("This pack is not there any more.".into());
    }
    let m = dev::manifest(&p).ok_or("This pack's manifest.json can't be read.")?;
    Ok((p, m))
}
/// switches a texture pack on or off. It lies over the others, but never over the menus of HaveN Resource Pack
pub fn turn(place: &Path, list: &Path, name: &str, on: bool) -> Answer<()> {
    let (p, m) = one(place, "rp", name)?;
    let is = shaders::what(&p, &m);
    if is == "vibrant" {
        return shaders::turn(place, list, name, on, None);
    }
    if on && (!["plain", "java"].contains(&is) || m["header"]["pack_scope"] == "world" || dev::kind(&m) != Some("rp")) {
        return Err("This pack can't be switched on from here.".into());
    }
    let mut all: Vec<Value> = shaders::told(list).into_iter().filter(|e| !shaders::same(e, &m)).collect();
    if on {
        let menus = all.iter().take_while(|e| e["pack_id"].as_str().is_some_and(|i| i.eq_ignore_ascii_case(menus::PACK))).count();
        all.insert(menus, json!({ "pack_id": m["header"]["uuid"], "version": shaders::number(&m) }));
    }
    shaders::write(list, &all)
}
/// one line more in its manifest, and Minecraft keeps vibrant visuals with it. What stood there before is kept beside it
pub fn fit(place: &Path, name: &str) -> Answer<()> {
    let (p, mut m) = one(place, "rp", name)?;
    if shaders::lets_light(&m) {
        return Ok(());
    }
    let bad = |_| "I couldn't change this pack.".to_string();
    std::fs::write(p.join(FITS), json!({ "capabilities": m["capabilities"] }).to_string()).map_err(bad)?;
    let mut can = m["capabilities"].as_array().cloned().unwrap_or_default();
    can.push(json!("pbr"));
    m["capabilities"] = Value::Array(can);
    let fresh = p.join(".manifest-haven.tmp");
    std::fs::write(&fresh, serde_json::to_string_pretty(&m).unwrap_or_default()).and_then(|_| std::fs::rename(&fresh, p.join("manifest.json"))).map_err(bad)
}
/// a pack and, if it is an add-on, its other halves
fn whole(place: &Path, kind: &str, name: &str) -> Answer<Vec<(PathBuf, Value)>> {
    let first = one(place, kind, name)?;
    let others: Vec<_> = if kind == "bp" { all(place, "resource_packs").into_iter().filter(|(_, r)| mates(&first.1, r)).collect() } else { vec![] };
    Ok(std::iter::once(first).chain(others).collect())
}
/// out of the game's folders; it is kept with the replaced packs
pub fn throw(place: &Path, list: &Path, kind: &str, name: &str, kept: &Path) -> Answer<()> {
    for (p, m) in whole(place, kind, name)? {
        if let Some(i) = m["header"]["uuid"].as_str() {
            shaders::take_out(list, i)?;
        }
        dev::away(&p, kept)?;
    }
    Ok(())
}
/// as one file, for a phone or a friend: .mcpack, and .mcaddon for both halves of an add-on
pub fn file(place: &Path, kind: &str, name: &str, into: &Path) -> Answer<PathBuf> {
    dev::export(&whole(place, kind, name)?.into_iter().map(|x| x.0).collect::<Vec<_>>(), into)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    struct Room(PathBuf);
    impl Room {
        fn new(name: &str) -> Room {
            let p = std::env::temp_dir().join(format!("haven-packs-{name}-{}", std::process::id()));
            std::fs::create_dir_all(p.join("kept")).unwrap();
            Room(p)
        }
        fn list(&self) -> PathBuf { self.0.join("global_resource_packs.json") }
        fn pack(&self, at: &str, id: &str, kind: &str, more: Value) -> PathBuf {
            let p = self.0.join(at);
            std::fs::create_dir_all(&p).unwrap();
            let mut m = json!({ "format_version": 2, "header": { "name": p.file_name().unwrap().to_string_lossy(), "uuid": id, "version": [1, 2, 0] }, "modules": [{ "type": kind, "uuid": format!("{id}-m"), "version": [1, 0, 0] }] });
            for (k, v) in more.as_object().into_iter().flatten() { m[k] = v.clone(); }
            std::fs::write(p.join("manifest.json"), m.to_string()).unwrap();
            p
        }
        fn ids(&self) -> Vec<String> { shaders::told(&self.list()).iter().map(|e| e["pack_id"].as_str().unwrap().to_string()).collect() }
        fn rows(&self) -> Vec<(String, String, bool)> { look(&self.0, &self.list(), 16)["packs"].as_array().unwrap().iter().map(|r| (r["name"].as_str().unwrap().into(), r["kind"].as_str().unwrap().into(), r["on"] == true)).collect() }
    }
    impl Drop for Room { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

    #[test]
    fn every_pack_has_its_row_and_an_add_on_only_one() {
        let r = Room::new("rows");
        r.pack("resource_packs/Stones", "s1", "resources", json!({}));
        r.pack("resource_packs/Menus", menus::PACK, "resources", json!({ "capabilities": ["pbr"] }));
        r.pack("resource_packs/Sun", "l1", "resources", json!({ "capabilities": ["pbr"] }));
        r.pack("resource_packs/Pets looks", "a2", "resources", json!({}));
        r.pack("behavior_packs/Pets", "a1", "data", json!({ "dependencies": [{ "uuid": "A2", "version": [1, 0, 0] }] }));
        r.pack("resource_packs/Broken", "b", "nothing", json!({}));
        let now = r.rows();
        assert_eq!(now, [("Pets".into(), "addon".into(), false), ("Stones".into(), "textures".into(), false), ("Sun".into(), "shader".into(), false)]);
        turn(&r.0, &r.list(), "Stones", true).unwrap();
        assert_eq!(r.rows()[0], ("Stones".into(), "textures".into(), true), "what is on stands first");
        assert!(turn(&r.0, &r.list(), "../x", true).is_err() && turn(&r.0, &r.list(), "Gone", true).is_err() && turn(&r.0, &r.list(), "Broken", true).is_err());
    }
    #[test]
    fn a_texture_pack_goes_on_under_the_menus_and_over_the_rest() {
        let r = Room::new("turn");
        r.pack("resource_packs/Stones", "s1", "resources", json!({}));
        r.pack("resource_packs/Wood", "w1", "resources", json!({}));
        r.pack("resource_packs/Sun", "l1", "resources", json!({ "capabilities": ["pbr"] }));
        std::fs::write(r.list(), json!([{ "pack_id": menus::PACK, "version": [0, 2, 0] }, { "pack_id": "l1", "version": [1, 2, 0] }, { "pack_id": "elsewhere", "version": [1, 0, 0] }]).to_string()).unwrap();
        turn(&r.0, &r.list(), "Stones", true).unwrap();
        turn(&r.0, &r.list(), "Wood", true).unwrap();
        assert_eq!(r.ids(), [menus::PACK, "w1", "s1", "l1", "elsewhere"], "the newest on top, the menus over all, and the shader stays");
        turn(&r.0, &r.list(), "Wood", true).unwrap();
        turn(&r.0, &r.list(), "Stones", false).unwrap();
        assert_eq!(r.ids(), [menus::PACK, "w1", "l1", "elsewhere"], "never twice, and off is off");
        assert_eq!(shaders::told(&r.list())[1]["version"], json!([1, 2, 0]));
    }
    #[test]
    fn a_pack_is_made_fit_for_vibrant_visuals_once() {
        let r = Room::new("fit");
        let p = r.pack("resource_packs/Stones", "s1", "resources", json!({ "capabilities": ["chemistry"] }));
        turn(&r.0, &r.list(), "Stones", true).unwrap();
        assert!(shaders::look(&r.0, &r.list(), 16)["holds"].is_object(), "it keeps them off");
        fit(&r.0, "Stones").unwrap();
        fit(&r.0, "Stones").unwrap();
        let m = dev::manifest(&p).unwrap();
        assert_eq!(m["capabilities"], json!(["chemistry", "pbr"]));
        assert_eq!(dev::json_of(&p.join(FITS)).unwrap()["capabilities"], json!(["chemistry"]), "what was there is kept");
        let (now, light) = (look(&r.0, &r.list(), 16), shaders::look(&r.0, &r.list(), 16));
        assert_eq!((now["packs"][0]["kind"].as_str(), now["packs"][0]["fitted"].as_bool()), (Some("textures"), Some(true)), "it is still a texture pack");
        assert!(light["holds"].is_null() && light["packs"].as_array().unwrap().is_empty(), "and no shader pack");
    }
    #[test]
    fn out_it_goes_with_its_other_half_and_as_a_file_too() {
        let r = Room::new("out");
        r.pack("resource_packs/Pets looks", "a2", "resources", json!({}));
        r.pack("behavior_packs/Pets", "a1", "data", json!({ "dependencies": [{ "uuid": "a2", "version": [1, 0, 0] }] }));
        r.pack("resource_packs/Stones", "s1", "resources", json!({}));
        turn(&r.0, &r.list(), "Stones", true).unwrap();
        let f = file(&r.0, "bp", "Pets", &r.0).unwrap();
        assert!(f.extension().unwrap() == "mcaddon" && dev::names(&f).unwrap().contains("Pets looks/manifest.json"));
        assert!(file(&r.0, "rp", "Stones", &r.0).unwrap().extension().unwrap() == "mcpack");
        throw(&r.0, &r.list(), "bp", "Pets", &r.0.join("kept")).unwrap();
        throw(&r.0, &r.list(), "rp", "Stones", &r.0.join("kept")).unwrap();
        assert!(r.rows().is_empty() && r.ids().is_empty());
        assert_eq!(std::fs::read_dir(r.0.join("kept")).unwrap().count(), 3, "nothing is lost");
    }
}
