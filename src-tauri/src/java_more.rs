//! The rest of a Java pack (java.rs has its pictures): "not just pictures, all content in the pack, a true bedrock converter" (the user, 1 January 2027). Each part does what it can and never stops the others.
//!   very old packs       two big sheets until 1.4, other names until 1.5 (java_old.txt)
//!   models               a model that gives a block or an item another picture, also out of a folder of its own
//!   random looks         several models for one block, or OptiFine's "random": Bedrock calls them variations
//!   sky                  OptiFine's sheet of six sides becomes Bedrock's six pictures
//!   menus                window, slots, buttons and arrows, cut out of Java's big pictures; the title and the picture behind it
//!   particles            Java has one picture each, Bedrock one sheet: they are laid into the player's own
//!   sounds and words     by the names both know (java_facts.txt), and events a pack has changed
//!   items with a shape   a model of boxes becomes a Bedrock model that one holds, and its own little picture for the slot
//! What Bedrock has no place for: shaders, shapes of blocks and creatures, connected glass, letters beyond the first sheet.

use crate::dev;
use crate::java::Pic;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

const FACTS: &str = include_str!("java_facts.txt");
const OLD: &str = include_str!("java_old.txt");
type Files = HashMap<String, PathBuf>;

/// one kind of facts: the first word of a line, and the rest
pub(crate) fn facts(kind: &str) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
    FACTS.lines().filter_map(move |l| l.strip_prefix(kind)?.strip_prefix(' ')?.split_once(' '))
}
fn safe_part(p: &str) -> bool {
    !p.is_empty() && !p.starts_with('/') && !p.contains(['\\', ':', '\0']) && !p.split('/').any(|x| x == ".." || x == "." || x.is_empty())
}
/// every file of one ending below a folder, by its path in there without the ending
fn below(at: &Path, end: &str) -> BTreeMap<String, PathBuf> {
    fn go(p: &Path, base: &Path, end: &str, all: &mut BTreeMap<String, PathBuf>, deep: u8) {
        for e in std::fs::read_dir(p).into_iter().flatten().flatten() {
            let (p, Ok(t)) = (e.path(), e.file_type()) else { continue };
            if t.is_dir() && deep < 12 { go(&p, base, end, all, deep + 1); }
            else if t.is_file() { if let Some(n) = p.strip_prefix(base).unwrap_or(&p).to_string_lossy().to_lowercase().strip_suffix(end) { all.insert(n.to_string(), p.clone()); } }
        }
    }
    let mut all = BTreeMap::new();
    go(at, at, end, &mut all, 0);
    all
}

// ------------------------------------------------------------------------------------------------ very old packs
/// a pack from before 1.6: its pictures under the names of 1.6, the two big sheets cut up. `cut`: an empty folder for the pieces
pub fn old(at: &Path, files: &mut Files, cut: &Path) {
    let root = below(at, ".png");
    let sheet = |n: &str| root.get(n).and_then(|p| Pic::read(p)).filter(|p| p.w == p.h && p.w % 16 == 0);
    let (blocks, items) = (sheet("terrain"), sheet("gui/items"));
    for l in OLD.lines() {
        let w: Vec<&str> = l.split(' ').collect();
        let [kind, spot, was, now] = w[..] else { continue };
        let name = match kind { "b" => format!("blocks/{now}"), "i" => format!("items/{now}"), _ => now.to_string() };
        let found = match kind { "b" => root.get(&format!("textures/blocks/{}", was.to_lowercase())), "i" => root.get(&format!("textures/items/{}", was.to_lowercase())), _ => root.get(was).or_else(|| root.get(&format!("textures/{was}"))) };
        if let Some(f) = found { files.entry(name).or_insert_with(|| f.clone()); continue; }
        let (Some(s), Ok(k)) = (match kind { "b" => &blocks, "i" => &items, _ => &None }, spot.parse::<usize>()) else { continue };
        let n = s.w / 16;
        let p = s.part(k % 16 * n, k / 16 * n, n, n);
        let to = cut.join(format!("{kind}_{now}.png"));
        if p.px.iter().any(|q| q[3] > 0) && p.write(&to).is_ok() { files.entry(name).or_insert(to); }
    }
}

// ------------------------------------------------------------------------------------------------ models
/// the pack with the folders that go over it, the uppermost last
pub struct Src { pub bases: Vec<PathBuf>, pub used: std::sync::Mutex<HashSet<PathBuf>> }
pub struct Model { textures: HashMap<String, String>, boxes: Vec<Value>, display: Map<String, Value>, own: bool }
impl Src {
    fn find(&self, name: &str, kind: &str, end: &str) -> Option<PathBuf> {
        let (ns, p) = name.split_once(':').unwrap_or(("minecraft", name));
        if !safe_part(ns) || !safe_part(p) { return None; }
        self.bases.iter().rev().map(|b| b.join("assets").join(ns).join(kind).join(format!("{p}{end}"))).find(|f| f.symlink_metadata().is_ok_and(|m| m.is_file()))
    }
    pub fn picture(&self, name: &str) -> Option<PathBuf> { let p = self.find(name, "textures", ".png")?; if let Ok(mut u) = self.used.lock() { u.insert(p.clone()); } Some(p) }
    /// a model with what it has from its parents, as far as they are in the pack
    fn model(&self, name: &str, deep: u8) -> Option<Model> {
        let v = dev::json_of(&self.find(name, "models", ".json")?)?;
        let mut m = v["parent"].as_str().filter(|_| deep < 10).and_then(|p| self.model(p, deep + 1)).unwrap_or(Model { textures: HashMap::new(), boxes: vec![], display: Map::new(), own: false });
        for (k, t) in v["textures"].as_object().into_iter().flatten() { if let Some(t) = t.as_str().or_else(|| t["sprite"].as_str()) { m.textures.insert(k.clone(), t.trim_start_matches("minecraft:").to_string()); } }
        if let Some(b) = v["elements"].as_array() { m.boxes = b.clone(); m.own = true; }
        for (k, d) in v["display"].as_object().into_iter().flatten() { m.display.insert(k.clone(), d.clone()); }
        Some(m)
    }
    /// what an item looks like when nothing special happens: since 1.21.4 a file of its own says which model that is
    fn item(&self, name: &str) -> Option<Model> {
        fn first(v: &Value, deep: u8) -> Option<String> {
            if deep > 12 { return None; }
            if let Some(m) = v["model"].as_str() { return Some(m.to_string()); }
            ["fallback", "on_false", "model"].iter().find_map(|k| first(v.get(*k)?, deep + 1)).or_else(|| ["entries", "cases", "models"].iter().find_map(|k| { let e = v[*k].get(0)?; first(e.get("model").filter(|m| m.is_object()).unwrap_or(e), deep + 1) }))
        }
        let told = self.find(name, "items", ".json").and_then(|f| dev::json_of(&f)).and_then(|v| first(&v["model"], 0));
        told.and_then(|m| self.model(&m, 0)).or_else(|| self.model(&format!("item/{name}"), 0))
    }
}
impl Model {
    fn slot(&self, name: &str) -> Option<String> {
        let mut t = self.textures.get(name)?;
        for _ in 0..8 { match t.strip_prefix('#') { Some(n) => t = self.textures.get(n)?, None => return Some(t.clone()) } }
        None
    }
}
/// blocks and items whose model names another picture than Java does: that one takes its place
pub fn models(s: &Src, files: &mut Files) {
    let mut set: HashMap<String, PathBuf> = HashMap::new();
    for (name, slots) in facts("m") {
        let Some(m) = s.model(&format!("block/{name}"), 0) else { continue };
        for (slot, was) in slots.split(' ').filter_map(|x| x.split_once('=')) {
            let full = format!("block/{was}");
            let Some(now) = m.slot(slot).filter(|n| *n != full) else { continue };
            // (a shape of its own may have its picture folded in its own way: then the plain one is better, if there is one)
            if m.own && files.contains_key(&full) { continue; }
            if let Some(f) = s.picture(&now) { if name == was { set.insert(full, f); } else { set.entry(full).or_insert(f); } }
        }
    }
    let names: HashSet<String> = s.bases.iter().flat_map(|b| ["models/item", "items"].map(|d| below(&b.join("assets/minecraft").join(d), ".json"))).flat_map(|m| m.into_keys()).filter(|n| !n.contains('/')).collect();
    for n in names {
        let Some(m) = s.item(&n).filter(|m| m.boxes.is_empty()) else { continue };
        let full = format!("item/{n}");
        if let Some(f) = m.slot("layer0").filter(|t| *t != full).and_then(|t| s.picture(&t)) { set.insert(full, f); }
    }
    files.extend(set);
}

// ------------------------------------------------------------------------------------------------ one block, several looks
/// the other pictures of a block, by the name of its first one
fn looks(s: &Src, files: &Files) -> BTreeMap<String, Vec<PathBuf>> {
    let mut all: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    let own: HashMap<&str, &str> = facts("m").collect();
    for b in &s.bases {
        for (block, f) in below(&b.join("assets/minecraft/blockstates"), ".json") {
            let (Some(v), Some(slots)) = (dev::json_of(&f), own.get(block.as_str())) else { continue };
            let lists = v["variants"].as_object().into_iter().flatten().map(|(_, l)| l).chain(v["multipart"].as_array().into_iter().flatten().map(|p| &p["apply"]));
            for list in lists.filter_map(Value::as_array).filter(|l| l.len() > 1) {
                let models: Vec<Model> = list.iter().take(32).filter_map(|m| s.model(m["model"].as_str()?, 0)).collect();
                for (slot, was) in slots.split(' ').filter_map(|x| x.split_once('=')) {
                    let mut pics: Vec<PathBuf> = Vec::new();
                    for p in models.iter().filter_map(|m| m.slot(slot).or_else(|| m.slot("all"))).filter_map(|t| s.picture(&t)) { if !pics.contains(&p) { pics.push(p); } }
                    if pics.len() > 1 { all.entry(was.to_string()).or_insert(pics); }
                }
            }
        }
        for home in ["assets/minecraft/optifine/ctm", "assets/minecraft/mcpatcher/ctm", "optifine/ctm"] {
            for (name, f) in below(&b.join(home), ".properties") {
                let Ok(text) = std::fs::read_to_string(&f) else { continue };
                let told: HashMap<&str, &str> = text.lines().filter_map(|l| l.trim().split_once('=')).map(|(a, b)| (a.trim(), b.trim())).collect();
                if told.get("method") != Some(&"random") || told.contains_key("biomes") || told.contains_key("heights") { continue; }
                let short = name.rsplit('/').next().unwrap_or(&name);
                let of = told.get("matchTiles").or_else(|| told.get("matchBlocks")).copied().unwrap_or(short.trim_start_matches("block_"));
                let Some(folder) = f.parent() else { continue };
                let tiles: Vec<PathBuf> = told.get("tiles").unwrap_or(&"").split_whitespace().flat_map(|t| match t.split_once('-').and_then(|(a, b)| Some((a.parse::<u16>().ok()?, b.parse::<u16>().ok()?))) {
                    Some((a, b)) => (a..=b.min(a.saturating_add(63))).map(|n| n.to_string()).collect(),
                    None => vec![t.trim_end_matches(".png").to_string()],
                }).filter(|t| safe_part(t)).map(|t| folder.join(format!("{t}.png"))).filter(|p| p.symlink_metadata().is_ok_and(|m| m.is_file())).collect();
                for one in of.split_whitespace() {
                    let one = one.trim_start_matches("minecraft:").split(':').next().unwrap_or("").trim_start_matches("textures/").trim_start_matches("blocks/").trim_start_matches("block/").trim_end_matches(".png");
                    if tiles.len() > 1 && (files.contains_key(&format!("block/{one}")) || own.contains_key(one)) { all.entry(one.to_string()).or_insert_with(|| tiles.clone()); }
                }
            }
        }
    }
    all
}
/// Bedrock's list of tiles, with every look of the blocks above. bed: where a block's picture lies there
pub fn variations(s: &Src, files: &Files, out: &Path, bed: &dyn Fn(&str) -> Vec<String>) -> usize {
    let mut now: HashMap<String, Value> = HashMap::new();
    let mut n = 0;
    for (was, pics) in looks(s, files) {
        let mut list = Vec::new();
        for (k, p) in pics.iter().take(24).enumerate() {
            // (one that moves, or a strip, would stand there as a whole)
            if !crate::shaders::size_of(p).is_some_and(|(w, h)| w == h) { continue; }
            let name = format!("blocks/haven_looks/{}_{k}", was.replace('/', "_"));
            let to = out.join("textures").join(format!("{name}.png"));
            if std::fs::create_dir_all(to.parent().unwrap_or(&to)).and_then(|_| std::fs::copy(p, &to)).is_ok() { list.push(json!({ "path": format!("textures/{name}"), "weight": 1 })); }
        }
        if list.len() < 2 { continue; }
        n += 1;
        for b in bed(&was) { now.insert(b, json!({ "variations": list })); }
    }
    let mut tiles = Map::new();
    for (tile, rest) in facts("t") {
        let (paths, one) = rest.split_once(' ').map_or((rest, false), |(p, _)| (p, true));
        if !paths.split(',').any(|p| now.contains_key(p)) { continue; }
        let list: Vec<Value> = paths.split(',').map(|p| now.get(p).cloned().unwrap_or_else(|| json!(format!("textures/{p}")))).collect();
        // (one picture with several looks is a list of one: the game takes the looks only inside of a list)
        tiles.insert(tile.into(), json!({ "textures": if one && !list[0].is_object() { list[0].clone() } else { Value::Array(list) } }));
    }
    if tiles.is_empty() { return 0; }
    let v = json!({ "resource_pack_name": "haven_java", "texture_name": "atlas.terrain", "padding": 8, "num_mip_levels": 4, "texture_data": tiles });
    if std::fs::write(out.join("textures/terrain_texture.json"), v.to_string()).is_err() { return 0; }
    n
}

// ------------------------------------------------------------------------------------------------ sky
/// how different two rows of dots are
fn apart(a: &[[u8; 4]], b: &[[u8; 4]]) -> u64 {
    a.iter().zip(b).map(|(p, q)| (0..3).map(|i| u64::from(p[i].abs_diff(q[i]))).sum::<u64>()).sum()
}
impl Pic {
    fn row(&self, y: usize) -> Vec<[u8; 4]> { (0..self.w).map(|x| self.at(x, y)).collect() }
    fn col(&self, x: usize) -> Vec<[u8; 4]> { (0..self.h).map(|y| self.at(x, y)).collect() }
    fn round(&self) -> Pic { let n = self.h; Pic { w: n, h: self.w, px: (0..n * self.w).map(|k| self.at(k / n, n - 1 - k % n)).collect() } }
    /// the part of it that is not empty
    fn inked(&self) -> Option<Pic> {
        let on = |x: usize, y: usize| self.at(x, y)[3] > 8;
        let ys: Vec<usize> = (0..self.h).filter(|y| (0..self.w).any(|x| on(x, *y))).collect();
        let xs: Vec<usize> = (0..self.w).filter(|x| (0..self.h).any(|y| on(*x, y))).collect();
        let (x, y) = (*xs.first()?, *ys.first()?);
        Some(self.part(x, y, xs.last()? - x + 1, ys.last()? - y + 1))
    }
}
pub fn sky(s: &Src, out: &Path) -> usize {
    let mut all: Vec<(bool, String, PathBuf)> = Vec::new();
    for b in &s.bases {
        for home in ["assets/minecraft/optifine/sky/world0", "assets/minecraft/mcpatcher/sky/world0"] {
            for (n, p) in below(&b.join(home), ".png") {
                let fades = std::fs::read_to_string(p.with_extension("properties")).is_ok_and(|t| t.contains("startFadeIn"));
                if crate::shaders::size_of(&p).is_some_and(|(w, h)| w * 2 == h * 3 && w >= 48) { all.push((fades, n, p)); }
            }
        }
    }
    // (the one that is always there, else the first one)
    all.sort();
    let Some(p) = all.first().and_then(|a| Pic::read(&a.2)) else { return 0 };
    let n = p.w / 3;
    let side = |k: usize| p.part(k % 3 * n, k / 3 * n, n, n);
    // (four sides in a ring: the way round in which their edges fit)
    let ring = [[4, 5, 2, 3], [4, 3, 2, 5]].into_iter().min_by_key(|r| (0..4).map(|k| apart(&side(r[k]).col(n - 1), &side(r[(k + 1) % 4]).col(0))).sum::<u64>()).unwrap_or([4, 5, 2, 3]);
    let first = side(ring[0]);
    let turned = |mut t: Pic, seam: &dyn Fn(&Pic) -> u64| { let mut best = (seam(&t), t.clone()); for _ in 0..3 { t = t.round(); let d = seam(&t); if d < best.0 { best = (d, t.clone()); } } best.1 };
    let top = turned(side(1), &|t| apart(&t.row(n - 1), &first.row(0)));
    let low = turned(side(0), &|t| apart(&t.row(0), &first.row(n - 1)));
    let six = [side(ring[0]), side(ring[1]), side(ring[2]), side(ring[3]), top, low];
    six.iter().enumerate().filter(|(k, p)| p.write(&out.join(format!("textures/environment/overworld_cubemap/cubemap_{k}.png"))).is_ok()).count()
}

// ------------------------------------------------------------------------------------------------ menus
pub fn menus(files: &Files, out: &Path) -> usize {
    let mut n = 0;
    let pic = |names: &[&str]| names.iter().find_map(|x| files.get(*x)).and_then(|p| Pic::read(p));
    let mut put = |p: &Pic, name: &str, slice: Option<(Value, [usize; 2])>| {
        let to = out.join("textures/ui").join(format!("{name}.png"));
        if p.write(&to).is_ok() { n += 1; if let Some((s, b)) = slice { let _ = std::fs::write(to.with_extension("json"), json!({ "nineslice_size": s, "base_size": b }).to_string()); } }
    };
    // the window of a chest or of the bag: its corners, a little of its edges, and its ground
    if let Some(p) = pic(&["gui/container/inventory", "gui/container/generic_54", "gui/container/crafting_table"]).filter(|p| p.w == p.h && p.w >= 256) {
        let k = p.w / 256;
        let mut o = Pic::new(16 * k, 16 * k);
        let ground = p.at(5 * k, 80 * k);
        o.px.fill(ground);
        for (fx, fy, w, h, tx, ty) in [(0, 0, 4, 4, 0, 0), (172, 0, 4, 4, 12, 0), (0, 162, 4, 4, 0, 12), (172, 162, 4, 4, 12, 12), (60, 0, 8, 4, 4, 0), (60, 162, 8, 4, 4, 12), (0, 60, 4, 8, 0, 4), (172, 60, 4, 8, 12, 4)] {
            o.lay(&p.part(fx * k, fy * k, w * k, h * k), tx * k, ty * k);
        }
        for name in ["dialog_background_opaque", "recipe_back_panel"] { put(&o, name, Some((json!(4), [16, 16]))); }
        // one slot, eighteen dots wide with its rim
        let slot = p.part(7 * k, 83 * k, 18 * k, 18 * k);
        for name in ["cell_image", "cell_image_normal", "item_cell"] { put(&slot, name, Some((json!(1), [18, 18]))); }
        let dark = ground[3] > 0 && (u32::from(ground[0]) * 3 + u32::from(ground[1]) * 6 + u32::from(ground[2])) / 10 < 100;
        // (Java's words in a window are dark gray. On a dark window nobody could read them)
        if dark {
            let light = json!([0.88, 0.88, 0.9]);
            let _ = std::fs::create_dir_all(out.join("ui"));
            let _ = std::fs::write(out.join("ui/_global_variables.json"), json!({ "$title_text_color": light, "$body_text_color": light, "$light_button_default_text_color": light }).to_string());
        }
    }
    // buttons: as they are, under the mouse, pressed
    for (sprite, y, beds) in [("button", 66, ["button_borderless_light", "button_borderless_dark"]), ("button_highlighted", 86, ["button_borderless_lighthover", "button_borderless_darkhover"]), ("button_disabled", 46, ["button_borderless_lightpressed", "button_borderless_darkpressed"])] {
        let whole = pic(&[&format!("gui/sprites/widget/{sprite}")]).or_else(|| pic(&["gui/widgets"]).filter(|p| p.w == p.h && p.w >= 256).map(|p| { let k = p.w / 256; p.part(0, y * k, 200 * k, 20 * k) }));
        let Some(p) = whole.filter(|p| p.w >= 100 && p.w == p.h * 10) else { continue };
        let k = p.h / 20;
        let mut o = Pic::new(40 * k, 20 * k);
        o.lay(&p.part(0, 0, 20 * k, 20 * k), 0, 0);
        o.lay(&p.part(180 * k, 0, 20 * k, 20 * k), 20 * k, 0);
        for b in beds { put(&o, b, Some((json!(3), [40, 20]))); }
    }
    // the arrow and the flame of a furnace
    let furnace = pic(&["gui/container/furnace"]).filter(|p| p.w == p.h && p.w >= 256);
    let cut = |x: usize, y: usize, w: usize, h: usize| furnace.as_ref().map(|p| { let k = p.w / 256; p.part(x * k, y * k, w * k, h * k) });
    for (sprite, place, bed) in [("gui/sprites/container/furnace/burn_progress", (177, 14, 22, 15), "arrow_active"), ("", (80, 35, 22, 15), "arrow_inactive"), ("gui/sprites/container/furnace/lit_progress", (176, 0, 13, 13), "flame_full_image"), ("", (57, 37, 13, 13), "flame_empty_image")] {
        let p = pic(&[sprite]).map(|p| { let k = (p.w / place.2).max(1); p.part(0, 0, place.2 * k, place.3 * k) }).or_else(|| cut(place.0, place.1, place.2, place.3));
        if let Some(p) = p.filter(|p| p.px.iter().any(|q| q[3] > 0)) { put(&p, bed, None); }
    }
    // the title: one wide picture since 1.20, two halves one above the other before
    if let Some(p) = pic(&["gui/title/minecraft"]) {
        let whole = if p.w == p.h && p.w >= 256 {
            let k = p.w / 256;
            let mut o = Pic::new(274 * k, 44 * k);
            o.lay(&p.part(0, 0, 155 * k, 44 * k), 0, 0);
            o.lay(&p.part(0, 45 * k, 119 * k, 44 * k), 155 * k, 0);
            Some(o)
        } else if p.w == 4 * p.h { Some(p.part(0, 0, p.w, p.h * 44 / 64)) } else { Some(p) };
        if let Some(p) = whole.and_then(|p| p.inked()) { put(&p, "title", None); }
    }
    let round: Vec<Pic> = (0..6).filter_map(|k| pic(&[&format!("gui/title/background/panorama_{k}")])).collect();
    if round.len() == 6 { for (k, p) in round.iter().enumerate() { let w = p.w.min(p.h); put(&p.part((p.w - w) / 2, (p.h - w) / 2, w, w), &format!("panorama_{k}"), None); } }
    n
}

// ------------------------------------------------------------------------------------------------ particles
/// one file out of the game's own archives: eight bytes, how many, which kind, a list of names and places, and then the files
pub fn from_archive(file: &Path, name: &str) -> Option<Vec<u8>> {
    let b = std::fs::read(file).ok()?;
    let num = |at: usize| Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize);
    let n = num(8)?.min(100_000);
    (0..n).find_map(|k| {
        let e = 16 + 256 * k;
        let l = *b.get(e)? as usize;
        if b.get(e + 1..e + 1 + l)? != name.as_bytes() { return None; }
        let from = 16 + 256 * n + num(e + 248)?;
        b.get(from..from.checked_add(num(e + 252)?)?).map(<[u8]>::to_vec)
    })
}
/// the newest sheet of particles of the player's own game
fn sheet(game: &Path) -> Option<Pic> {
    let number = |n: &str| n.trim_start_matches("vanilla").trim_start_matches('_').split('.').map(|x| x.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>();
    let mut all: Vec<String> = std::fs::read_dir(game.join("data/resource_packs")).ok()?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with("vanilla") && n[7..].chars().all(|c| c == '_' || c == '.' || c.is_ascii_digit())).collect();
    all.sort_by_key(|n| std::cmp::Reverse(number(n)));
    all.iter().find_map(|n| from_archive(&game.join("data/resource_packs").join(n).join("__brarchive/textures/particle.brarchive"), "particles.png")).and_then(|b| Pic::from(std::io::Cursor::new(b)))
}
pub fn particles(files: &Files, out: &Path, game: Option<&Path>) -> usize {
    const SPOTS: [(&str, usize); 26] = [("splash_0", 19), ("splash_1", 20), ("splash_2", 21), ("splash_3", 22), ("bubble", 32), ("flame", 48), ("lava", 49), ("note", 64), ("critical_hit", 65), ("enchanted_hit", 66), ("heart", 80), ("angry", 81), ("glint", 82),
        ("drip_hang", 112), ("drip_fall", 113), ("drip_land", 114), ("generic_0", 0), ("generic_1", 1), ("generic_2", 2), ("generic_3", 3), ("generic_4", 4), ("generic_5", 5), ("generic_6", 6), ("generic_7", 7), ("splash", 19), ("crit", 65)];
    let rows = [("effect", 128, 8), ("spell", 144, 8), ("spark", 160, 8), ("glitter", 176, 8)];
    let sga = (b'a'..=b'z').enumerate().map(|(k, c)| (format!("sga_{}", c as char), 225 + k));
    let every: Vec<(String, usize)> = SPOTS.iter().map(|(n, k)| (n.to_string(), *k)).chain(rows.iter().flat_map(|(n, at, c)| (0..*c).map(move |k| (format!("{n}_{k}"), at + k)))).chain(sga).collect();
    let one: Vec<(Pic, usize)> = every.iter().filter_map(|(n, k)| { let p = Pic::read(files.get(&format!("particle/{n}"))?)?; let w = p.w.min(p.h); Some((p.part(0, 0, w, w), *k)) }).collect();
    let to = out.join("textures/particle/particles.png");
    let old = files.get("particle/particles").and_then(|p| Pic::read(p)).filter(|p| p.w == p.h && p.w >= 128);
    let Some(base) = game.and_then(sheet) else { return old.map_or(0, |p| usize::from(p.write(&to).is_ok())) };
    let most = one.iter().map(|p| p.0.w).chain(old.iter().map(|p| p.w / 16)).max().unwrap_or(0).min(64);
    if most == 0 { return 0; }
    let cell = most.max(base.w / 16).next_power_of_two();
    let mut o = base.sized(cell * 16, cell * 16);
    let mut n = 0;
    if let Some(p) = old {
        // (the old sheet is smaller than today's: only the spots that were there. Java drew it on 16 x 16 spots too)
        let c = p.w / 16;
        for (_, k) in &every { let q = p.part(k % 16 * c, k / 16 * c, c, c); if q.px.iter().any(|x| x[3] > 0) { o.lay(&q.sized(cell, cell), k % 16 * cell, k / 16 * cell); n += 1; } }
    }
    for (p, k) in &one { o.lay(&p.sized(cell, cell), k % 16 * cell, k / 16 * cell); n += 1; }
    if n > 0 && o.write(&to).is_ok() { n } else { 0 }
}

// ------------------------------------------------------------------------------------------------ sounds
pub fn sounds(s: &Src, out: &Path) -> usize {
    let moved: HashMap<&str, &str> = facts("s").collect();
    let events: HashMap<&str, &str> = facts("v").collect();
    let (mut n, mut tells) = (0, Map::new());
    let copy = |from: &Path, to: &str| { let to = out.join("sounds").join(format!("{to}.ogg")); std::fs::create_dir_all(to.parent().unwrap_or(&to)).and_then(|_| std::fs::copy(from, &to)).is_ok() };
    let real = |p: &Path| { let mut b = [0u8; 4]; std::fs::File::open(p).and_then(|mut f| std::io::Read::read_exact(&mut f, &mut b)).is_ok() && &b == b"OggS" };
    for b in &s.bases {
        let a = b.join("assets/minecraft");
        // (until 1.5 they lay in folders of their own)
        for (home, more) in [(a.join("sounds"), ""), (b.join("sound"), ""), (b.join("newsound"), ""), (b.join("sound3"), ""), (b.join("music"), "music/game/"), (b.join("streaming"), "records/")] {
            for (name, p) in below(&home, ".ogg") {
                let name = format!("{more}{name}");
                if real(&p) && copy(&p, moved.get(name.as_str()).copied().unwrap_or(&name)) { n += 1; }
            }
        }
        for (java, v) in dev::json_of(&a.join("sounds.json")).as_ref().and_then(Value::as_object).into_iter().flatten() {
            let Some(bed) = events.get(java.as_str()) else { continue };
            let list: Vec<Value> = v["sounds"].as_array().into_iter().flatten().filter(|x| x["type"] != "event").filter_map(|x| {
                let name = x.as_str().or_else(|| x["name"].as_str())?;
                let (ns, p) = name.split_once(':').unwrap_or(("minecraft", name));
                let own = s.find(name, "sounds", ".ogg").filter(|f| real(f));
                let to = if ns == "minecraft" { moved.get(p).map_or_else(|| p.to_string(), |m| m.to_string()) } else { format!("haven_java/{ns}/{p}") };
                if ns != "minecraft" { if !own.is_some_and(|f| copy(&f, &to)) { return None; } n += 1; }
                let mut o = json!({ "name": format!("sounds/{to}") });
                for k in ["volume", "pitch", "weight"] { if let Some(q) = x[k].as_f64().filter(|q| (0.0..=100.0).contains(q)) { o[k] = json!(q); } }
                if x["stream"] == true { o["stream"] = json!(true); }
                Some(o)
            }).collect();
            if list.is_empty() { continue; }
            let kind = match java.split('.').next().unwrap_or("") { "music" => "music", "music_disc" => "record", "block" => "block", "ambient" => "ambient", "weather" => "weather", "ui" => "ui", _ => "neutral" };
            tells.insert(bed.to_string(), json!({ "category": kind, "sounds": list }));
        }
    }
    if !tells.is_empty() { let _ = std::fs::create_dir_all(out.join("sounds")); let _ = std::fs::write(out.join("sounds/sound_definitions.json"), json!({ "format_version": "1.14.0", "sound_definitions": tells }).to_string()); }
    n
}

// ------------------------------------------------------------------------------------------------ words
pub fn words(s: &Src, out: &Path) -> usize {
    const TONGUES: &str = "bg_BG cs_CZ da_DK de_DE el_GR en_GB en_US es_ES es_MX fi_FI fr_CA fr_FR hu_HU id_ID it_IT ja_JP ko_KR nb_NO nl_NL pl_PL pt_BR pt_PT ru_RU sk_SK sv_SE tr_TR uk_UA zh_CN zh_TW";
    let keys: HashMap<&str, &str> = facts("w").collect();
    let (mut n, mut all) = (0, BTreeMap::<&str, BTreeMap<String, String>>::new());
    for b in &s.bases {
        let home = b.join("assets/minecraft/lang");
        for t in TONGUES.split(' ') {
            let low = t.to_lowercase();
            let mut told: Vec<(String, String)> = Vec::new();
            for (k, v) in dev::json_of(&home.join(format!("{low}.json"))).as_ref().and_then(Value::as_object).into_iter().flatten() {
                if let (Some(beds), Some(v)) = (keys.get(k.as_str()), v.as_str()) { told.extend(beds.split(',').map(|b| (b.to_string(), v.to_string()))); }
            }
            // (until 1.12 both games had nearly the same keys)
            for f in [home.join(format!("{low}.lang")), home.join(format!("{t}.lang"))] {
                told.extend(std::fs::read_to_string(f).unwrap_or_default().lines().filter_map(|l| l.split_once('=')).filter(|(k, _)| ["tile.", "item.", "entity.", "enchantment.", "potion.", "death."].iter().any(|p| k.starts_with(p))).map(|(k, v)| (k.to_string(), v.to_string())));
            }
            for (k, v) in told { let v = v.replace(['\n', '\r', '\t'], " "); if !k.contains(['\n', '=']) && all.entry(t).or_default().insert(k, v).is_none() { n += 1; } }
        }
        let splash = b.join("assets/minecraft/texts/splashes.txt");
        let list: Vec<String> = std::fs::read_to_string(splash).or_else(|_| std::fs::read_to_string(b.join("title/splashes.txt"))).unwrap_or_default().lines().map(str::trim).filter(|l| !l.is_empty()).take(500).map(|l| l.chars().filter(|c| !c.is_control()).collect()).collect();
        if !list.is_empty() && std::fs::write(out.join("splashes.json"), json!({ "canMerge": false, "splashes": list }).to_string()).is_ok() { n += list.len(); }
    }
    if !all.is_empty() {
        let _ = std::fs::create_dir_all(out.join("texts"));
        for (t, words) in &all { let _ = std::fs::write(out.join(format!("texts/{t}.lang")), words.iter().map(|(k, v)| format!("{k}={v}\n")).collect::<String>()); }
        let _ = std::fs::write(out.join("texts/languages.json"), json!(all.keys().collect::<Vec<_>>()).to_string());
    }
    n
}

// ------------------------------------------------------------------------------------------------ items with a shape
type V3 = [f64; 3];
fn three(v: &Value, or: V3) -> V3 { let g = |k: usize| v[k].as_f64().filter(|n| n.is_finite() && n.abs() < 1000.0).unwrap_or(or[k]); [g(0), g(1), g(2)] }
/// all pictures of a model under each other, and where each one begins. (A Bedrock model has one picture)
fn atlas(s: &Src, m: &Model) -> Option<(Pic, HashMap<String, (usize, usize, usize, usize)>)> {
    let (mut pics, mut at) = (Vec::<(String, Pic)>::new(), HashMap::new());
    let mut names: Vec<&String> = m.textures.keys().filter(|k| *k != "particle").collect();
    names.sort();
    for k in names.into_iter().take(16) {
        let Some(t) = m.slot(k) else { continue };
        if let Some(p) = pics.iter().position(|p| p.0 == t) { at.insert(k.clone(), p); continue; }
        let Some(p) = s.picture(&t).and_then(|f| Pic::read(&f)) else { continue };
        // (one that moves: its first step)
        let p = if p.h > p.w && p.h % p.w == 0 && s.picture(&t).is_some_and(|f| f.with_extension("png.mcmeta").is_file()) { p.part(0, 0, p.w, p.w) } else { p };
        at.insert(k.clone(), pics.len());
        pics.push((t, p));
    }
    let (w, h) = (pics.iter().map(|p| p.1.w).max()?, pics.iter().map(|p| p.1.h).sum::<usize>());
    if w > 4096 || h > 8192 { return None; }
    let (mut o, mut y, mut tops) = (Pic::new(w, h), 0, Vec::new());
    for (_, p) in &pics { o.lay(p, 0, y); tops.push((0, y, p.w, p.h)); y += p.h; }
    Some((o, at.into_iter().map(|(k, i)| (k, tops[i])).collect()))
}
const SIDES: [&str; 6] = ["north", "south", "east", "west", "up", "down"];
/// where on its picture (in sixteenths) a side is, when the model does not say it
fn plain_uv(side: &str, a: V3, b: V3) -> [f64; 4] {
    match side { "north" => [16. - b[0], 16. - b[1], 16. - a[0], 16. - a[1]], "south" => [a[0], 16. - b[1], b[0], 16. - a[1]], "west" => [a[2], 16. - b[1], b[2], 16. - a[1]], "east" => [16. - b[2], 16. - b[1], 16. - a[2], 16. - a[1]], "up" => [a[0], a[2], b[0], b[2]], _ => [a[0], 16. - b[2], b[0], 16. - a[2]] }
}
struct Face { uv: [f64; 4], turn: i64, pic: (usize, usize, usize, usize) }
fn face(e: &Value, side: &str, a: V3, b: V3, at: &HashMap<String, (usize, usize, usize, usize)>) -> Option<Face> {
    let f = e["faces"].get(side)?;
    let pic = *at.get(f["texture"].as_str()?.trim_start_matches('#'))?;
    let d = plain_uv(side, a, b);
    let uv = if f["uv"].is_array() { [0, 1, 2, 3].map(|k| f["uv"][k].as_f64().unwrap_or(d[k])) } else { d };
    Some(Face { uv: uv.map(|v| v.clamp(-32., 48.)), turn: f["rotation"].as_i64().unwrap_or(0).rem_euclid(360), pic })
}
fn turn_of(e: &Value) -> (V3, V3) {
    let r = &e["rotation"];
    let t = if let Some(a) = r["angle"].as_f64() { match r["axis"].as_str() { Some("x") => [a, 0., 0.], Some("z") => [0., 0., a], _ => [0., a, 0.] } } else { ["x", "y", "z"].map(|k| r[k].as_f64().unwrap_or(0.)) };
    (t, three(&r["origin"], [8.; 3]))
}
fn shape(m: &Model, at: &HashMap<String, (usize, usize, usize, usize)>, size: (usize, usize), id: &str) -> Option<Value> {
    let r = |v: f64| (v * 10000.).round() / 10000.;
    let boxes: Vec<Value> = m.boxes.iter().take(1500).filter_map(|e| {
        let (a, b) = (three(&e["from"], [0.; 3]), three(&e["to"], [16.; 3]));
        let mut uv = Map::new();
        for side in SIDES {
            let Some(f) = face(e, side, a, b, at) else { continue };
            let (x, y) = (f.pic.2 as f64 / 16., f.pic.3 as f64 / 16.);
            let (mut u, mut v, mut w, mut h) = (f.uv[0] * x, f.uv[1] * y + f.pic.1 as f64, (f.uv[2] - f.uv[0]) * x, (f.uv[3] - f.uv[1]) * y);
            if side == "up" || side == "down" { u += w; v += h; w = -w; h = -h; }
            let mut o = json!({ "uv": [r(u), r(v)], "uv_size": [r(w), r(h)] });
            if f.turn != 0 { o["uv_rotation"] = json!(f.turn); }
            uv.insert(side.into(), o);
        }
        if uv.is_empty() { return None; }
        let (t, p) = turn_of(e);
        let mut c = json!({ "origin": [r(8. - b[0]), r(a[1]), r(a[2] - 8.)], "size": [r(b[0] - a[0]), r(b[1] - a[1]), r(b[2] - a[2])], "uv": uv });
        if t != [0.; 3] { c["pivot"] = json!([r(8. - p[0]), r(p[1]), r(p[2] - 8.)]); c["rotation"] = json!([r(-t[0]), r(-t[1]), r(t[2])]); }
        Some(c)
    }).collect();
    if boxes.is_empty() { return None; }
    let bone = |n: &str, up: &str| json!({ "name": n, "parent": up, "pivot": [0, 8, 0] });
    Some(json!({ "format_version": "1.21.0", "minecraft:geometry": [{ "description": { "identifier": id, "texture_width": size.0, "texture_height": size.1, "visible_bounds_width": 4, "visible_bounds_height": 4, "visible_bounds_offset": [0, 0.75, 0] },
        "bones": [{ "name": "hold", "binding": "q.item_slot_to_bone_name(c.item_slot)", "pivot": [0, 8, 0] }, bone("hold_x", "hold"), bone("hold_y", "hold_x"), { "name": "hold_z", "parent": "hold_y", "pivot": [0, 8, 0], "cubes": boxes }] }] }))
}
/// how it is held: the model's own numbers for the right hand, or Java's usual ones for a tool
fn held(m: &Model, near: bool) -> Value {
    let d = m.display.get(if near { "firstperson_righthand" } else { "thirdperson_righthand" }).cloned().unwrap_or_else(|| if near { json!({ "rotation": [0, -90, 25], "translation": [1.13, 3.2, 1.13], "scale": [0.68, 0.68, 0.68] }) } else { json!({ "rotation": [0, -90, 55], "translation": [0, 4, 0.5], "scale": [0.85, 0.85, 0.85] }) });
    let (r, t, s) = (three(&d["rotation"], [0.; 3]), three(&d["translation"], [0.; 3]), three(&d["scale"], [1.; 3]).map(|v| v.clamp(0.01, 4.)));
    let hand = if near { json!({ "rotation": [90, 60, -40], "position": [4, 10, 4], "scale": 1.5 }) } else { json!({ "rotation": [90, 0, 0], "position": [0, 13, -3] }) };
    json!({ "loop": true, "bones": { "hold": hand, "hold_x": { "rotation": [-r[0], 0, 0], "position": [-t[0], t[1], t[2]], "scale": s }, "hold_y": { "rotation": [0, -r[1], 0] }, "hold_z": { "rotation": [0, 0, r[2]] } } })
}
/// a little picture of it for the slot, as Java shows it there
fn portrait(m: &Model, pic: &Pic, at: &HashMap<String, (usize, usize, usize, usize)>) -> Pic {
    const N: usize = 64;
    let d = m.display.get("gui").cloned().unwrap_or(json!({}));
    let (r, t, s) = (three(&d["rotation"], [0.; 3]).map(f64::to_radians), three(&d["translation"], [0.; 3]), three(&d["scale"], [1.; 3]));
    let spin = |p: V3, a: V3| { // (x, then y, then z stands outermost first in Java: z is applied first)
        let (s, c) = a[2].sin_cos(); let p = [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]];
        let (s, c) = a[1].sin_cos(); let p = [p[0] * c + p[2] * s, p[1], -p[0] * s + p[2] * c];
        let (s, c) = a[0].sin_cos(); [p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c]
    };
    let (mut o, mut deep) = (Pic::new(N, N), vec![f64::MIN; N * N]);
    for e in m.boxes.iter().take(1500) {
        let (a, b) = (three(&e["from"], [0.; 3]), three(&e["to"], [16.; 3]));
        let (turn, about) = turn_of(e);
        let place = |p: V3| {
            let q = spin([0, 1, 2].map(|k| p[k] - about[k]), turn.map(f64::to_radians));
            let q = spin([0, 1, 2].map(|k| (q[k] + about[k] - 8.) * s[k]), r);
            let z = N as f64 / 16.;
            [(q[0] + t[0] + 8.) * z, N as f64 - (q[1] + t[1] + 8.) * z, q[2] * z]
        };
        for side in SIDES {
            let Some(f) = face(e, side, a, b, at) else { continue };
            // (the corners upper left, upper right, lower left, as the picture lies on that side)
            let c: [V3; 3] = match side { "north" => [[b[0], b[1], a[2]], [a[0], b[1], a[2]], [b[0], a[1], a[2]]], "south" => [[a[0], b[1], b[2]], [b[0], b[1], b[2]], [a[0], a[1], b[2]]], "west" => [[a[0], b[1], a[2]], [a[0], b[1], b[2]], [a[0], a[1], a[2]]],
                "east" => [[b[0], b[1], b[2]], [b[0], b[1], a[2]], [b[0], a[1], b[2]]], "up" => [[a[0], b[1], a[2]], [b[0], b[1], a[2]], [a[0], b[1], b[2]]], _ => [[a[0], a[1], b[2]], [b[0], a[1], b[2]], [a[0], a[1], a[2]]] };
            let [p, q, l] = c.map(place);
            let (u, v) = ([q[0] - p[0], q[1] - p[1], q[2] - p[2]], [l[0] - p[0], l[1] - p[1], l[2] - p[2]]);
            let det = u[0] * v[1] - u[1] * v[0];
            if det.abs() < 1e-6 { continue; }
            let light = match side { "up" => 1.0, "north" | "south" => 0.8, "down" => 0.5, _ => 0.6 };
            let xs = [p[0], q[0], l[0], q[0] + v[0]]; let ys = [p[1], q[1], l[1], q[1] + v[1]];
            let span = |z: [f64; 4]| (z.iter().copied().fold(f64::MAX, f64::min).floor().clamp(0., N as f64) as usize, z.iter().copied().fold(f64::MIN, f64::max).ceil().clamp(0., N as f64) as usize);
            let ((x0, x1), (y0, y1)) = (span(xs), span(ys));
            for y in y0..y1 { for x in x0..x1 {
                let (dx, dy) = (x as f64 + 0.5 - p[0], y as f64 + 0.5 - p[1]);
                let (g, h) = ((dx * v[1] - dy * v[0]) / det, (dy * u[0] - dx * u[1]) / det);
                if !(0.0..1.0).contains(&g) || !(0.0..1.0).contains(&h) { continue; }
                let z = p[2] + g * u[2] + h * v[2];
                if z <= deep[y * N + x] { continue; }
                let (g, h) = match f.turn { 90 => (h, 1. - g), 180 => (1. - g, 1. - h), 270 => (1. - h, g), _ => (g, h) };
                let (tx, ty) = ((f.uv[0] + (f.uv[2] - f.uv[0]) * g) * f.pic.2 as f64 / 16., (f.uv[1] + (f.uv[3] - f.uv[1]) * h) * f.pic.3 as f64 / 16.);
                let c = pic.at((tx.max(0.) as usize).min(f.pic.2 - 1), f.pic.1 + (ty.max(0.) as usize).min(f.pic.3 - 1));
                if c[3] < 26 { continue; }
                deep[y * N + x] = z;
                o.px[y * N + x] = [(f64::from(c[0]) * light) as u8, (f64::from(c[1]) * light) as u8, (f64::from(c[2]) * light) as u8, 255];
            } }
        }
    }
    o
}
/// every item whose model is made of boxes. icon: where Bedrock has the little picture of an item
pub fn shapes(s: &Src, files: &Files, out: &Path, icon: &dyn Fn(&str) -> Vec<String>) -> usize {
    // (a block in the hand is drawn by Bedrock itself. grass_path and infested_... are blocks under older names)
    let blocks: HashSet<&str> = facts("b").flat_map(|b| b.1.split(',')).chain(facts("m").map(|m| m.0)).chain(["grass_path"]).collect();
    let names: HashSet<String> = s.bases.iter().flat_map(|b| ["models/item", "items"].map(|d| below(&b.join("assets/minecraft").join(d), ".json"))).flat_map(|m| m.into_keys()).filter(|n| !n.contains('/') && !blocks.contains(n.as_str()) && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).collect();
    let mut names: Vec<String> = names.into_iter().collect();
    names.sort();
    let (mut n, mut moves) = (0, Map::new());
    let put = |to: PathBuf, v: &Value| std::fs::create_dir_all(to.parent().unwrap_or(&to)).and_then(|_| std::fs::write(&to, v.to_string())).is_ok();
    for i in names.iter().take(400) {
        let Some(m) = s.item(i).filter(|m| !m.boxes.is_empty()) else { continue };
        let Some((pic, at)) = atlas(s, &m) else { continue };
        let id = format!("geometry.haven_java.{i}");
        let Some(v) = shape(&m, &at, (pic.w, pic.h), &id) else { continue };
        let it = json!({ "format_version": "1.10.0", "minecraft:attachable": { "description": { "identifier": format!("minecraft:{i}"), "materials": { "default": "entity_alphatest", "enchanted": "entity_alphatest_glint" },
            "textures": { "default": format!("textures/haven_shapes/{i}"), "enchanted": "textures/misc/enchanted_item_glint" }, "geometry": { "default": id }, "animations": { "near": format!("animation.haven_java.{i}.near"), "far": format!("animation.haven_java.{i}.far") },
            "scripts": { "animate": [{ "near": "c.is_first_person" }, { "far": "!c.is_first_person" }] }, "render_controllers": ["controller.render.item_default"] } } });
        if pic.write(&out.join(format!("textures/haven_shapes/{i}.png"))).is_err() || !put(out.join(format!("models/entity/haven_java/{i}.geo.json")), &v) || !put(out.join(format!("attachables/haven_java/{i}.json")), &it) { continue; }
        moves.insert(format!("animation.haven_java.{i}.near"), held(&m, true));
        moves.insert(format!("animation.haven_java.{i}.far"), held(&m, false));
        if !files.contains_key(&format!("item/{i}")) { let p = portrait(&m, &pic, &at); for b in icon(i) { let _ = p.write(&out.join("textures").join(format!("{b}.png"))); } }
        n += 1;
    }
    if !moves.is_empty() { put(out.join("animations/haven_java.json"), &json!({ "format_version": "1.8.0", "animations": moves })); }
    n
}
