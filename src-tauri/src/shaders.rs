//! Shader packs, the way Minecraft itself has them: resource packs made for vibrant visuals. They stand in com.mojang/resource_packs and are
//! switched on in the game's own list of packs that count everywhere (global_resource_packs.json). Nothing of Minecraft is changed, so packs
//! that need a changed Minecraft (compiled *.material.bin files) are told apart and left alone.
//!
//! Before one is switched on it is weighed. A pack's weight is its pictures: Microsoft counts width x height x 4 bytes for each of them
//! (learn.microsoft.com, "Texture budgets") and says how much a device of each size should get. What a Mac shares with macOS and the engine is
//! taken into account by staying one step lower. The game puts all pictures of blocks on one sheet of 16384 x 16384; what does not fit there
//! makes every block blurry, however strong the Mac is. How shadows, fog and mirrors are drawn is up to the player's own settings, not to the pack.

use crate::dev;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;
use crate::safe::Held;

type Answer<T> = Result<T, String>;
const SHEET: u64 = 16384 * 16384;

/// how many pixels a picture has, from the first bytes of its file
pub(crate) fn size_of(file: &Path) -> Option<(u64, u64)> {
    let mut b = Vec::new();
    let end = file.extension()?.to_string_lossy().to_lowercase();
    // (a .jpg can have a small picture of itself and other notes before its size)
    std::fs::File::open(file).ok()?.take(if end.starts_with('j') { 64 * 1024 } else { 32 }).read_to_end(&mut b).ok()?;
    let big = |at: usize, n: usize| b.get(at..at + n).map(|x| x.iter().fold(0u64, |a, v| a << 8 | u64::from(*v)));
    let small = |at: usize| b.get(at..at + 2).map(|x| u64::from(x[0]) | u64::from(x[1]) << 8);
    let size = match end.as_str() {
        "png" if b.starts_with(b"\x89PNG\r\n\x1a\n") => (big(16, 4)?, big(20, 4)?),
        "tga" if matches!(b.get(2), Some(1 | 2 | 3 | 9 | 10 | 11)) => (small(12)?, small(14)?),
        "jpg" | "jpeg" if b.starts_with(&[0xff, 0xd8]) => {
            // (from one mark to the next, until the one that tells the size)
            let mut at = 2;
            loop {
                let mark = *b.get(at + 1)?;
                if b[at] != 0xff {
                    return None;
                }
                if matches!(mark, 0xc0..=0xcf) && !matches!(mark, 0xc4 | 0xc8 | 0xcc) {
                    break (big(at + 7, 2)?, big(at + 5, 2)?);
                }
                at += 2 + big(at + 2, 2)?.max(2) as usize;
            }
        }
        _ => return None,
    };
    (size.0 > 0 && size.1 > 0 && size.0 <= 65536 && size.1 <= 65536).then_some(size)
}

#[derive(Default, Clone, Debug, PartialEq, Serialize)]
pub struct Weight {
    /// megabytes in memory
    pub memory: u64,
    /// how much of the game's sheet of blocks it fills (pixels), and its biggest picture of one block (pixels at its edge)
    #[serde(skip)]
    pub sheet: u64,
    pub block: u64,
    /// waves, soft shadows, its own sky pictures: how many of them
    #[serde(skip)]
    pub more: u8,
    /// the files that name a picture which is not in the pack: those blocks look broken in the game
    #[serde(skip)]
    pub faults: Vec<PathBuf>,
}
/// every *.texture_set.json, a subpack's in place of the pack's own
fn sets(at: &Path, base: &Path, all: &mut HashMap<String, PathBuf>, deep: u8) {
    for e in std::fs::read_dir(at).into_iter().flatten().flatten() {
        let (p, Ok(t)) = (e.path(), e.file_type()) else { continue };
        if t.is_dir() && deep < 16 {
            sets(&p, base, all, deep + 1);
        } else if t.is_file() && e.file_name().to_string_lossy().to_lowercase().ends_with(".texture_set.json") {
            all.insert(p.strip_prefix(base).unwrap_or(&p).to_string_lossy().to_lowercase(), p);
        }
    }
}
/// a set may only name pictures of its own pack (Microsoft, "Texture Sets"): Minecraft does not take its own ones instead
fn faults(places: &[PathBuf], there: &HashMap<String, (u8, PathBuf)>) -> Vec<PathBuf> {
    let mut all = HashMap::new();
    for p in places {
        sets(&p.join("textures"), p, &mut all, 0);
    }
    let gone = |folder: &str, set: &Value| ["color", "metalness_emissive_roughness", "metalness_emissive_roughness_subsurface", "normal", "heightmap"].iter().filter_map(|k| set[*k].as_str()).any(|name| {
        let name = name.to_lowercase();
        let plain = ["png", "tga", "jpg", "jpeg"].iter().find_map(|x| name.strip_suffix(&format!(".{x}"))).unwrap_or(&name);
        !name.starts_with('#') && !name.contains('/') && !there.contains_key(&format!("{folder}/{plain}"))
    });
    let mut bad: Vec<_> = all.into_iter().filter(|(at, file)| dev::json_of(file).is_some_and(|v| gone(at.rsplit_once('/').map_or("", |x| x.0), &v["minecraft:texture_set"]))).map(|x| x.1).collect();
    bad.sort();
    bad
}
/// every picture once, as the game takes it: a .tga goes before a .png of the same name, and a subpack's before the pack's own
fn pictures(at: &Path, base: &Path, all: &mut HashMap<String, (u8, PathBuf)>, turn: u8, deep: u8) {
    for e in std::fs::read_dir(at).into_iter().flatten().flatten() {
        let (p, Ok(t)) = (e.path(), e.file_type()) else { continue };
        if t.is_dir() && deep < 16 {
            pictures(&p, base, all, turn, deep + 1);
        } else if t.is_file() {
            let Some(rank) = p.extension().and_then(|x| ["jpeg", "jpg", "png", "tga"].iter().position(|n| x.eq_ignore_ascii_case(n))) else { continue };
            let (name, rank) = (p.with_extension("").strip_prefix(base).unwrap_or(&p).to_string_lossy().to_lowercase(), turn * 4 + rank as u8);
            if all.get(&name).is_none_or(|(r, _)| *r < rank) {
                all.insert(name, (rank, p));
            }
        }
    }
}
fn any(at: &Path, deep: u8, fits: &dyn Fn(&str) -> bool) -> bool {
    std::fs::read_dir(at).into_iter().flatten().flatten().any(|e| match e.file_type() {
        Ok(t) if t.is_dir() => deep < 16 && any(&e.path(), deep + 1, fits),
        Ok(t) => t.is_file() && fits(&e.file_name().to_string_lossy().to_lowercase()),
        _ => false,
    })
}
/// something in one of a folder's settings files
fn says(folder: &Path, fits: &dyn Fn(&Value) -> bool) -> bool {
    std::fs::read_dir(folder).into_iter().flatten().flatten().any(|e| e.path().extension().is_some_and(|x| x == "json") && dev::json_of(&e.path()).is_some_and(|v| fits(&v)))
}
fn weigh(pack: &Path, sub: Option<&str>) -> Weight {
    let places: Vec<PathBuf> = [Some(pack.to_path_buf()), sub.map(|s| pack.join("subpacks").join(s))].into_iter().flatten().collect();
    let mut all = HashMap::new();
    for (turn, p) in places.iter().enumerate() {
        pictures(&p.join("textures"), p, &mut all, turn as u8, 0);
    }
    let (mut w, mut bytes) = (Weight::default(), 0);
    for (name, (_, file)) in &all {
        let Some((x, y)) = size_of(file) else { continue };
        bytes += x * y * 4;
        // (a picture that moves has its frames below each other. On the sheet of blocks is one of them)
        let one = if y > x && y % x == 0 { x } else { y };
        if name.starts_with("textures/blocks/") {
            w.sheet += x * one;
            w.block = w.block.max(x.max(one));
        }
    }
    w.memory = bytes.div_ceil(1 << 20);
    w.faults = faults(&places, &all);
    let of = |v: &Value, group: &str, what: &str| v[format!("minecraft:{group}")][what].clone();
    w.more = [
        places.iter().any(|p| says(&p.join("water"), &|v| of(v, "water_settings", "waves")["enabled"] == true)),
        places.iter().any(|p| says(&p.join("shadows"), &|v| of(v, "shadow_settings", "shadow_style") == "soft_shadows")),
        places.iter().any(|p| p.join("cubemaps").is_dir()),
    ].iter().filter(|x| **x).count() as u8;
    w
}
/// up to how many megabytes a pack is light, medium and heavy
fn steps(memory: u64) -> [u64; 3] {
    if memory < 12 { [150, 450, 600] } else if memory < 20 { [300, 600, 1200] } else { [450, 1200, 1600] }
}
/// 0 light, 1 medium, 2 heavy, 3 too much for a Mac with so much memory (GB)
pub(crate) fn strength(w: &Weight, memory: u64) -> u8 {
    let (small, steps) = (memory < 12, steps(memory));
    let by_memory = steps.iter().filter(|s| w.memory > **s).count() as u8;
    let by_sheet = if w.sheet > SHEET { 3 } else if w.sheet > SHEET / 4 { if small { 2 } else { 1 } } else if w.sheet > SHEET / 16 && small { 1 } else { 0 };
    by_memory.max(by_sheet).max(u8::from(w.block > 256)).max(u8::from(w.more >= 2))
}

/// Minecraft takes its vibrant visuals away as soon as ONE pack in the list does not say that it gets along with them. (Whatever else its manifest says: "addon"
/// as its kind does not help, seen with HaveN Resource Pack on 1 January 2027)
pub fn lets_light(m: &Value) -> bool {
    m["capabilities"].as_array().is_some_and(|c| c.iter().any(|x| x == "pbr" || x == "raytraced"))
}
/// our own pack for the game's menus is no shader: no switch of a shader may touch it (vanilla.rs)
fn ours(m: &Value) -> bool {
    m["header"]["uuid"].as_str().is_some_and(|u| u.eq_ignore_ascii_case(crate::menus::PACK))
}
/// what a resource pack is. vibrant: made for vibrant visuals (also the ones for ray tracing: they work there too). changed: only for a
/// changed Minecraft. old: from before 2022, no Minecraft takes it any more. plain: new pictures, no light. java: the same, made of a pack of Minecraft Java (java.rs)
pub(crate) fn what(pack: &Path, m: &Value) -> &'static str {
    if ours(m) {
        "menus"
    } else if any(pack, 0, &|n| n.ends_with(".material.bin")) {
        "changed"
    } else if pack.join("shaders/glsl").is_dir() || pack.join("shaders/hlsl").is_dir() {
        "old"
    } else if pack.join(crate::java::NOTE).is_file() {
        "java"
    } else if pack.join(crate::packs::FITS).is_file() {
        // (it only says that it gets along with the light: the player wanted it so)
        "plain"
    } else if lets_light(m) {
        "vibrant"
    } else {
        "plain"
    }
}
pub(crate) fn name_of(pack: &Path, m: &Value) -> String {
    let name = m["header"]["name"].as_str().unwrap_or("pack");
    // (its name can stand in its own texts)
    let text = std::fs::read_to_string(pack.join("texts/en_US.lang")).unwrap_or_default();
    dev::clean(text.lines().find_map(|l| l.trim_start_matches('\u{feff}').strip_prefix(name)?.strip_prefix('=')).map(|l| l.split('\t').next().unwrap_or(l).trim()).filter(|_| name.contains('.')).unwrap_or(name))
}
fn subpacks(m: &Value) -> Vec<(String, String)> {
    let safe = |s: &str| !s.is_empty() && !s.starts_with('.') && !s.contains(['/', '\\']);
    m["subpacks"].as_array().into_iter().flatten().filter_map(|s| { let id = s["folder_name"].as_str().filter(|s| safe(s))?; Some((id.to_string(), s["name"].as_str().map_or_else(|| id.to_string(), dev::clean))) }).collect()
}

/// a pack is weighed once, and again when its folder changed: a big one has thousands of pictures
static KNOWN: Mutex<Vec<(PathBuf, Option<String>, SystemTime, Weight)>> = Mutex::new(Vec::new());
pub(crate) fn weighed(pack: &Path, sub: Option<&str>) -> Weight {
    let when = pack.join("manifest.json").metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
    if let Some(k) = KNOWN.held().iter().find(|k| k.0 == pack && k.1.as_deref() == sub && k.2 == when) {
        return k.3.clone();
    }
    let w = weigh(pack, sub);
    let mut known = KNOWN.held();
    known.retain(|k| !(k.0 == pack && k.1.as_deref() == sub));
    known.push((pack.to_path_buf(), sub.map(String::from), when, w.clone()));
    w
}
fn folder(place: &Path) -> PathBuf {
    place.join("resource_packs")
}
fn dirs(place: &Path) -> Vec<PathBuf> {
    inner(&folder(place))
}
pub(crate) fn inner(at: &Path) -> Vec<PathBuf> {
    let mut all: Vec<_> = std::fs::read_dir(at).into_iter().flatten().flatten().filter(|d| d.path().is_dir() && !d.file_name().to_string_lossy().starts_with('.')).map(|d| d.path()).collect();
    all.sort();
    all
}
/// the behaviour packs on this Mac. A resource pack that needs one of them is half of an add-on and no shader pack, light or not
fn minds(place: &Path) -> Vec<String> {
    let id = |v: &Value| v.as_str().map(str::to_lowercase);
    ["behavior_packs", "development_behavior_packs"].iter().flat_map(|f| std::fs::read_dir(place.join(f)).into_iter().flatten().flatten()).filter_map(|d| id(&dev::manifest(&d.path())?["header"]["uuid"])).collect()
}
fn half(m: &Value, minds: &[String]) -> bool {
    m["dependencies"].as_array().is_some_and(|d| d.iter().filter_map(|x| x["uuid"].as_str()).any(|u| minds.contains(&u.to_lowercase())))
}
pub(crate) fn same(entry: &Value, m: &Value) -> bool {
    let id = |v: &Value| v.as_str().unwrap_or("").to_lowercase();
    !id(&entry["pack_id"]).is_empty() && id(&entry["pack_id"]) == id(&m["header"]["uuid"])
}
pub(crate) fn told(list: &Path) -> Vec<Value> {
    dev::json_of(list).and_then(|v| v.as_array().cloned()).unwrap_or_default()
}

/// every shader pack that is there, and what holds vibrant visuals back. `list`: the game's list of packs that count everywhere
pub fn look(place: &Path, list: &Path, memory: u64) -> Value {
    let (on, minds) = (told(list), minds(place));
    let (mut packs, mut holds) = (Vec::new(), None);
    for p in dirs(place).into_iter().chain(inner(&place.join("development_resource_packs"))) {
        let Some(m) = dev::manifest(&p).filter(|m| dev::kind(m) == Some("rp")) else { continue };
        let (is, entry, name) = (what(&p, &m), on.iter().find(|e| same(e, &m)), name_of(&p, &m));
        if entry.is_some() && !lets_light(&m) {
            holds = Some(json!({ "folder": p.file_name().unwrap_or_default().to_string_lossy(), "name": name, "id": m["header"]["uuid"], "ours": ours(&m) }));
        }
        if ["plain", "menus", "java"].contains(&is) || !p.starts_with(folder(place)) {
            continue;
        }
        if entry.is_none() && half(&m, &minds) {
            continue;
        }
        let subs: Vec<Value> = subpacks(&m).into_iter().map(|(id, name)| { let w = weighed(&p, Some(&id)); json!({ "id": id, "name": name, "memory": w.memory, "strong": strength(&w, memory), "big": w.sheet > SHEET / 4, "faults": w.faults.len() }) }).collect();
        // (the prettiest one this Mac can take, or else its lightest)
        let best = subs.iter().rev().filter(|s| s["strong"].as_u64() < Some(2)).max_by_key(|s| s["memory"].as_u64()).or(subs.iter().min_by_key(|s| s["memory"].as_u64()));
        let sub = entry.and_then(|e| subs.iter().find(|s| s["id"] == e["subpack"])).or(best).cloned();
        let whole = weighed(&p, None);
        let now = sub.clone().unwrap_or_else(|| json!({ "memory": whole.memory, "strong": strength(&whole, memory), "big": whole.sheet > SHEET / 4, "faults": whole.faults.len() }));
        packs.push(json!({ "folder": p.file_name().unwrap_or_default().to_string_lossy(), "name": name, "version": dev::version(&m["header"]["version"]), "kind": is, "only": m["header"]["pack_scope"] == "world",
            "on": entry.is_some(), "icon": face(&p), "subs": subs, "sub": sub.map(|s| s["id"].clone()), "memory": now["memory"], "strong": now["strong"], "big": now["big"], "faults": now["faults"], "id": m["header"]["uuid"].as_str().unwrap_or("").to_lowercase() }));
    }
    json!({ "packs": packs, "holds": holds, "room": steps(memory)[1] })
}
/// the pack's own picture, as its maker drew it
pub(crate) fn face(pack: &Path) -> Option<String> {
    let b = std::fs::read(pack.join("pack_icon.png")).ok().filter(|b| b.starts_with(b"\x89PNG") && b.len() < 2_000_000)?;
    Some(format!("data:image/png;base64,{}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b)))
}
/// the names of the shader packs that are on, for the benchmark. (quick: nothing is weighed)
pub fn on(place: &Path, list: &Path) -> Vec<String> {
    let on = told(list);
    if on.is_empty() {
        return vec![];
    }
    dirs(place).iter().filter_map(|p| { let m = dev::manifest(p)?; (on.iter().any(|e| same(e, &m)) && what(p, &m) == "vibrant").then(|| name_of(p, &m)) }).collect()
}

/// takes a file apart. None: there is no shader pack in it, so it is somebody else's work. The names of the folders that came in
pub fn add(place: &Path, file: &Path, kept: &Path) -> Answer<Option<Vec<String>>> {
    let stage = dev::stage(kept);
    let done = (|| {
        dev::unpack(file, &stage)?;
        let mut all = Vec::new();
        dev::found(&stage, 0, &mut all)?;
        let tops: Vec<_> = all.iter().filter(|p| !all.iter().any(|q| *p != q && p.starts_with(q))).filter_map(|p| Some((p, dev::manifest(p)?))).collect();
        if tops.is_empty() && any(&stage, 0, &|n| [".fsh", ".vsh", ".glsl"].iter().any(|e| n.ends_with(e))) {
            return Err("This shader is for Minecraft Java. Look for one that says vibrant visuals.".into());
        }
        // (an add-on with scripts of its own goes the usual way)
        if tops.is_empty() || tops.iter().any(|(_, m)| dev::kind(m) != Some("rp")) {
            return Ok(None);
        }
        let kinds: Vec<_> = tops.iter().map(|(p, m)| what(p, m)).collect();
        if kinds.contains(&"changed") {
            return Err("This shader only works in a changed Minecraft, and I never change Minecraft's files. Look for one that says vibrant visuals.".into());
        }
        if kinds.contains(&"old") {
            return Err("This shader is too old: no Minecraft of today can use it. Look for one that says vibrant visuals.".into());
        }
        if !kinds.contains(&"vibrant") {
            return Ok(None);
        }
        let home = folder(place);
        std::fs::create_dir_all(&home).map_err(|_| "I couldn't write into com.mojang.".to_string())?;
        let mut names = Vec::new();
        for (new, m) in &tops {
            // (short: Windows counts the letters of a whole path, and the game's own part of it is long)
            let name: String = name_of(new, m).chars().take(28).collect();
            names.push(dev::settle(&home, new, name.trim(), m, kept)?.file_name().unwrap_or_default().to_string_lossy().into_owned());
        }
        Ok(Some(names))
    })();
    let _ = std::fs::remove_dir_all(&stage);
    done
}

/// one of the packs, by the name the page gives back
fn pack(place: &Path, name: &str) -> Answer<PathBuf> {
    let p = folder(place).join(name);
    (!name.is_empty() && !name.contains('/') && !name.starts_with('.') && p.is_dir()).then_some(p).ok_or("This pack is not there any more.".into())
}
/// switches one shader pack on (and the others off: two of them only fight about the light), or off. All other packs in the list stay
pub fn turn(place: &Path, list: &Path, name: &str, on: bool, sub: Option<&str>) -> Answer<()> {
    let p = pack(place, name)?;
    let m = dev::manifest(&p).ok_or("This pack's manifest.json can't be read.")?;
    let version = number(&m);
    if on && (what(&p, &m) != "vibrant" || m["header"]["pack_scope"] == "world") {
        return Err("This pack can't be switched on from here.".into());
    }
    let shaders: Vec<Value> = dirs(place).iter().filter_map(|d| { let o = dev::manifest(d)?; (what(d, &o) == "vibrant").then_some(o) }).collect();
    let mut all: Vec<Value> = told(list).into_iter().filter(|e| !same(e, &m) && !(on && shaders.iter().any(|s| same(e, s)))).collect();
    if on {
        let mut entry = json!({ "pack_id": m["header"]["uuid"], "version": version });
        if let Some((id, _)) = subpacks(&m).into_iter().find(|(id, _)| Some(id.as_str()) == sub) {
            entry["subpack"] = id.into();
        }
        // (the first one lies on top)
        all.insert(0, entry);
    }
    write(list, &all)
}
/// the pack's number as the game's list has it
pub(crate) fn number(m: &Value) -> Value {
    match &m["header"]["version"] {
        Value::String(s) => { let parts: Vec<u64> = s.split(['.', '-', '+']).take(3).filter_map(|x| x.parse().ok()).collect(); if parts.len() == 3 { json!(parts) } else { json!(s) } }
        other => other.clone(),
    }
}
/// where the pack with this number lies, and its manifest. The makers' folder goes first, as in the game
pub fn lies(place: &Path, id: &str) -> Option<(PathBuf, Value)> {
    let all = ["development_resource_packs", "resource_packs"].iter().flat_map(|f| inner(&place.join(f)));
    all.filter_map(|d| dev::manifest(&d).map(|m| (d, m))).find(|(_, m)| m["header"]["uuid"].as_str().is_some_and(|u| u.eq_ignore_ascii_case(id)))
}
/// a pack leaves the list, by its number. The others stay
pub fn take_out(list: &Path, id: &str) -> Answer<()> {
    let all = told(list);
    let left: Vec<Value> = all.iter().filter(|e| !e["pack_id"].as_str().is_some_and(|p| p.eq_ignore_ascii_case(id))).cloned().collect();
    if left.len() == all.len() { Ok(()) } else { write(list, &left) }
}
/// a pack that was on goes back into the list, over the others, with the number of the one that is there (stays.rs). false: the pack itself is gone
pub fn put_back(place: &Path, list: &Path, id: &str) -> Answer<bool> {
    let Some((_, m)) = lies(place, id) else { return Ok(false) };
    let mut packs: Vec<Value> = told(list).into_iter().filter(|e| !same(e, &m)).collect();
    packs.insert(0, json!({ "pack_id": m["header"]["uuid"], "version": number(&m) }));
    write(list, &packs).map(|_| true)
}
/// Minecraft's list of packs, the uppermost first. Our menus always lie on top of it: another pack may bring pictures or pages for menus too, and both together would be a mix
pub(crate) fn write(list: &Path, all: &[Value]) -> Answer<()> {
    let ours = |e: &&Value| e["pack_id"].as_str().is_some_and(|i| i.eq_ignore_ascii_case(crate::menus::PACK));
    let (first, rest): (Vec<&Value>, Vec<&Value>) = all.iter().partition(ours);
    let all: Vec<&Value> = first.into_iter().chain(rest).collect();
    let wrong = |_| "I couldn't change Minecraft's list of packs.".to_string();
    if list.is_file() {
        std::fs::copy(list, list.with_file_name("global_resource_packs.before-haven-launcher.json")).map_err(wrong)?;
    }
    let fresh = list.with_file_name(".global-packs-haven-launcher.tmp");
    std::fs::write(&fresh, serde_json::to_string(&all).unwrap_or_default()).and_then(|_| std::fs::rename(&fresh, list)).map_err(wrong)
}
/// the one shader pack that is on, and which of its versions: a game is remembered under this name (ran.rs). None: there is none, or more than one
pub fn key(place: &Path, list: &Path) -> Option<String> {
    let all: Vec<_> = dirs(place).iter().filter_map(|p| dev::manifest(p).filter(|m| what(p, m) == "vibrant")).collect();
    let on: Vec<_> = told(list).into_iter().filter(|e| all.iter().any(|m| same(e, m))).collect();
    let [one] = on.as_slice() else { return None };
    Some(format!("{}/{}", one["pack_id"].as_str()?.to_lowercase(), one["subpack"].as_str().unwrap_or("")))
}
/// the files with a fault are put out of use, so that Minecraft shows its own pictures there. They only get another name, and nothing is lost
pub fn mend(place: &Path, name: &str, sub: Option<&str>) -> Answer<usize> {
    let p = pack(place, name)?;
    let bad = weigh(&p, sub).faults;
    for f in &bad {
        let mut off = f.clone().into_os_string();
        off.push(".off");
        std::fs::rename(f, off).map_err(|_| "I couldn't mend this pack.".to_string())?;
    }
    KNOWN.held().retain(|k| k.0 != p);
    Ok(bad.len())
}
/// takes one out of the game's folder; it is kept with the replaced packs
pub fn drop_it(place: &Path, list: &Path, name: &str, kept: &Path) -> Answer<()> {
    let p = pack(place, name)?;
    if dev::manifest(&p).is_some_and(|m| told(list).iter().any(|e| same(e, &m))) {
        turn(place, list, name, false, None)?;
    }
    dev::away(&p, kept)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn png(x: u32, y: u32) -> Vec<u8> {
        [b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".as_slice(), &x.to_be_bytes(), &y.to_be_bytes(), &[8, 6, 0, 0, 0]].concat()
    }
    fn write(at: PathBuf, what: impl AsRef<[u8]>) {
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, what).unwrap();
    }
    fn new(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("haven-shaders-{name}-{}", std::process::id()));
        std::fs::create_dir_all(p.join("mojang/resource_packs")).unwrap();
        std::fs::create_dir_all(p.join("kept")).unwrap();
        p
    }
    /// a pack with two sizes: 16 pictures of blocks at 64 and at 256
    fn shader(at: &Path, id: &str) {
        write(at.join("manifest.json"), format!(r#"{{ // a note
            "format_version": 2, "header": {{ "name": "pack.name", "uuid": "{id}", "version": [1, 2, 0], "min_engine_version": [1, 21, 120] }},
            "modules": [{{ "type": "resources", "uuid": "b", "version": [1, 0, 0] }}], "capabilities": ["pbr"],
            "subpacks": [{{ "folder_name": "low", "name": "§aLow", "memory_tier": 0 }}, {{ "folder_name": "high", "name": "High", "memory_tier": 4 }}, {{ "folder_name": "../up", "name": "bad" }}] }}"#));
        write(at.join("texts/en_US.lang"), "\u{feff}pack.name=Sunny §6Light\t## its name\npack.description=x");
        for k in 0..16 {
            write(at.join(format!("textures/blocks/a{k}.png")), png(16, 16));
            write(at.join(format!("subpacks/low/textures/blocks/a{k}.png")), png(64, 64));
            write(at.join(format!("subpacks/high/textures/blocks/a{k}.png")), png(256, 256));
        }
    }

    #[test]
    fn reads_a_picture_s_size() {
        let p = new("sizes");
        let tga = |x: u16, y: u16| { let mut b = vec![0u8; 18]; b[2] = 2; b[12..14].copy_from_slice(&x.to_le_bytes()); b[14..16].copy_from_slice(&y.to_le_bytes()); b };
        write(p.join("a.png"), png(128, 256));
        write(p.join("b.TGA"), tga(512, 64));
        write(p.join("c.jpg"), [0xff, 0xd8, 0xff, 0xe0, 0, 4, 1, 2, 0xff, 0xc0, 0, 11, 8, 0, 32, 0, 48, 1]);
        write(p.join("d.png"), "no picture");
        write(p.join("e.jpg"), [0xff, 0xd8, 0xff]);
        assert_eq!(["a.png", "b.TGA", "c.jpg", "d.png", "e.jpg"].map(|n| size_of(&p.join(n))), [Some((128, 256)), Some((512, 64)), Some((48, 32)), None, None]);
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn weighs_each_picture_once() {
        let p = new("weight");
        shader(&p.join("s"), "aa");
        write(p.join("s/textures/blocks/a0.tga"), [&[0u8, 0, 2][..], &[0; 9], &[0, 4, 0, 32], &[32, 0]].concat()); // (1024 wide, 8192 high: eight frames)
        write(p.join("s/water/w.json"), r#"{ "minecraft:water_settings": { "waves": { "enabled": true } } }"#);
        write(p.join("s/shadows/s.json"), r#"{ "minecraft:shadow_settings": { "shadow_style": "soft_shadows" } }"#);
        let w = weigh(&p.join("s"), None);
        assert_eq!((w.memory, w.sheet, w.block, w.more), (33, 1024 * 1024 + 15 * 256, 1024, 2));
        let high = weigh(&p.join("s"), Some("high"));
        assert_eq!((high.memory, high.sheet, high.block), (4, 16 * 65536, 256));
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn knows_what_is_too_strong() {
        let w = |memory, sheet, block, more| Weight { memory, sheet, block, more, faults: vec![] };
        // (a whole set of blocks at 32, 64, 128 and 256 dots, as counted from the game: three pictures each)
        let sets = [w(46, 4 << 20, 32, 0), w(185, 16 << 20, 64, 0), w(740, 65 << 20, 128, 0), w(2959, 262 << 20, 256, 0)];
        assert_eq!(sets.each_ref().map(|s| strength(s, 8)), [0, 1, 3, 3]);
        assert_eq!(sets.each_ref().map(|s| strength(s, 16)), [0, 0, 2, 3]);
        assert_eq!(sets.each_ref().map(|s| strength(s, 36)), [0, 0, 1, 3]);
        assert_eq!(strength(&w(10, SHEET + 1, 512, 0), 128), 3); // (no Mac is strong enough for a sheet that does not fit)
        assert_eq!([strength(&w(10, 0, 512, 0), 64), strength(&w(10, 0, 16, 2), 64), strength(&w(10, 0, 16, 1), 8)], [1, 1, 0]);
    }

    #[test]
    fn takes_only_what_works_here() {
        let p = new("kinds");
        let file = |name: &str| { dev::run("/usr/bin/zip", &["-r".as_ref(), "-q".as_ref(), format!("../{name}.mcpack").as_ref(), ".".as_ref()], Some(&p.join(name))).unwrap(); p.join(format!("{name}.mcpack")) };
        let (place, kept) = (p.join("mojang"), p.join("kept"));
        for name in ["good", "changed", "old"] {
            shader(&p.join(name), name);
        }
        write(p.join("changed/subpacks/low/renderer/materials/Sky.material.bin"), "x");
        write(p.join("old/shaders/glsl/a.fragment"), "x");
        write(p.join("plain/manifest.json"), r#"{ "header": { "name": "New stones", "uuid": "pp", "version": [1, 0, 0] }, "modules": [{ "type": "resources" }] }"#);
        write(p.join("addon/manifest.json"), r#"{ "header": { "name": "Cars", "uuid": "cc", "version": [1, 0, 0] }, "modules": [{ "type": "data" }] }"#);
        write(p.join("java/shaders/final.fsh"), "x");
        assert_eq!(add(&place, &file("good"), &kept), Ok(Some(vec!["Sunny Light".into()])));
        assert!(add(&place, &file("changed"), &kept).unwrap_err().contains("changed Minecraft"));
        assert!(add(&place, &file("old"), &kept).unwrap_err().contains("too old"));
        assert!(add(&place, &file("java"), &kept).unwrap_err().contains("Java"));
        assert_eq!([add(&place, &file("plain"), &kept), add(&place, &file("addon"), &kept)], [Ok(None), Ok(None)]);
        // (the same one again takes the place of the first, which is kept)
        assert_eq!(add(&place, &file("good"), &kept), Ok(Some(vec!["Sunny Light".into()])));
        assert_eq!((dirs(&place).len(), std::fs::read_dir(&kept).unwrap().count()), (1, 1));
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn finds_pictures_that_are_missing_and_mends_it() {
        let p = new("faults");
        let pack = p.join("resource_packs/one");
        shader(&pack, "one");
        let before = weigh(&pack, Some("low")).faults.len();
        let set = |name: &str, layers: &str| write(pack.join(format!("textures/blocks/{name}.texture_set.json")), &format!(r#"{{ "minecraft:texture_set": {{ {layers} }} }}"#));
        set("gold", r#""color": "gold", "metalness_emissive_roughness": [255, 0, 30]"#);
        set("dirt", r#""color": "Dirt", "normal": "dirt_n.png""#);
        set("plain", r##""color": "#ffffff", "heightmap": "dirt_n""##);
        write(pack.join("textures/blocks/dirt.tga"), "x");
        write(pack.join("subpacks/low/textures/blocks/dirt_n.png"), "x");
        let bad = weigh(&pack, Some("low")).faults;
        assert_eq!(bad.len(), before + 1);
        assert!(bad.iter().any(|f| f.ends_with("gold.texture_set.json")));
        assert_eq!(weigh(&pack, None).faults.len(), 3, "without its subpack two more miss a picture");
        assert_eq!(mend(&p, "one", Some("low")).unwrap(), before + 1);
        assert!(weigh(&pack, Some("low")).faults.is_empty() && pack.join("textures/blocks/gold.texture_set.json.off").is_file());
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn switches_one_on_and_leaves_the_rest() {
        let p = new("on");
        let (place, list) = (p.join("mojang"), p.join("global_resource_packs.json"));
        for id in ["one", "two"] {
            shader(&place.join("resource_packs").join(id), id);
        }
        write(place.join("resource_packs/plain/manifest.json"), r#"{ "header": { "name": "New stones", "uuid": "PP", "version": [1, 0, 0] }, "modules": [{ "type": "resources" }] }"#);
        // (half of an add-on has light pictures too, and is no shader pack)
        write(place.join("resource_packs/game/manifest.json"), r#"{ "header": { "name": "A game", "uuid": "GG", "version": [1, 0, 0] }, "modules": [{ "type": "resources" }], "capabilities": ["pbr"], "dependencies": [{ "uuid": "bb", "version": [1, 0, 0] }] }"#);
        write(place.join("behavior_packs/game/manifest.json"), r#"{ "header": { "name": "A game", "uuid": "BB", "version": [1, 0, 0] }, "modules": [{ "type": "data" }] }"#);
        let other = json!({ "pack_id": "pp", "version": [1, 0, 0] });
        write(list.clone(), format!("\u{feff}[{other}]"));
        turn(&place, &list, "one", true, Some("low")).unwrap();
        assert_eq!(told(&list), [json!({ "pack_id": "one", "subpack": "low", "version": [1, 2, 0] }), other.clone()]);
        turn(&place, &list, "two", true, None).unwrap();
        assert_eq!(told(&list), [json!({ "pack_id": "two", "version": [1, 2, 0] }), other.clone()]);
        let seen = look(&place, &list, 8);
        assert_eq!((&seen["holds"]["name"], seen["packs"].as_array().unwrap().len()), (&json!("New stones"), 2));
        assert_eq!(on(&place, &list), ["Sunny Light"]);
        assert_eq!(key(&place, &list).as_deref(), Some("two/"));
        let two = &seen["packs"][1];
        assert_eq!((&two["name"], &two["on"], &two["sub"], &two["subs"].as_array().unwrap().len()), (&json!("Sunny Light"), &json!(true), &json!("high"), &2));
        assert_eq!(two["subs"][0]["name"], "Low");
        assert!(two["icon"].is_null());
        write(place.join("resource_packs/two/pack_icon.png"), "\u{89}no picture");
        assert!(face(&place.join("resource_packs/two")).is_none());
        std::fs::write(place.join("resource_packs/two/pack_icon.png"), b"\x89PNG").unwrap();
        assert_eq!(face(&place.join("resource_packs/two")).unwrap(), "data:image/png;base64,iVBORw==");
        turn(&place, &list, "two", false, None).unwrap();
        assert_eq!(told(&list), [other.clone()]);
        turn(&place, &list, "one", true, None).unwrap();
        drop_it(&place, &list, "one", &p.join("kept")).unwrap();
        assert_eq!((told(&list), dirs(&place).len()), (vec![other], 3));
        assert!(turn(&place, &list, "../kept", true, None).is_err() && turn(&place, &list, "plain", true, None).is_err());
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    #[ignore = "looks at this Mac"]
    fn real_packs() {
        let place = crate::engine::Engine::place().unwrap();
        let list = crate::inside::file(&place).unwrap().with_file_name("global_resource_packs.json");
        let (began, seen) = (std::time::Instant::now(), look(&place, &list, 8));
        println!("shader packs {} | holds {} | the list is there: {} | {} ms", seen["packs"].as_array().unwrap().len(), !seen["holds"].is_null(), list.is_file(), began.elapsed().as_millis());
        for p in seen["packs"].as_array().unwrap() {
            println!("{} | {} mb, strong {}, faults {}, icon {}, subs {:?}", p["name"], p["memory"], p["strong"], p["faults"], !p["icon"].is_null(), p["subs"].as_array().unwrap().iter().map(|s| (s["strong"].as_u64(), s["faults"].as_u64())).collect::<Vec<_>>());
        }
        // (a big pack of pictures, to see how long weighing takes)
        if let Some(d) = std::env::var_os("PACK") {
            let began = std::time::Instant::now();
            let w = weigh(Path::new(&d), None);
            println!("{w:?} is {} on 8 gb, in {} ms", strength(&w, 8), began.elapsed().as_millis());
        }
    }
}
