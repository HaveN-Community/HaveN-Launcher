//! A texture pack of Minecraft Java becomes one of Bedrock (the user, 1 January 2027: "uploading Java texture packs is possible ... creates a new mcpack resource from that java texture pack with the
//! correct bedrock pathing and controllers"). Nothing of the pack is changed or given to anybody: a new pack is written beside it, on this Mac.
//!
//! java_names.txt says which picture is which (docs/make/java_names.py made it: names only). Most pictures are copied as they are. What Bedrock builds another way is put together here:
//!   grass and leaves   their tint is a mask in the picture, and what one holds in the hand is a second picture, already green
//!   things that move   Java has a note beside each picture (.mcmeta), Bedrock one list for all (flipbook_textures.json)
//!   creatures          the same unfolded shape, but sometimes on a sheet of another size; eyes that glow, collars and dyed leather are told by the transparency
//!   chests             Java turned them upside down in 2019, Bedrock did not; a double chest is one picture here and two there
//!   clock and compass  one long strip here, a picture for each hour there; the moon the same way
//!   hearts, hunger, hotbar   from the single pictures of today, or cut out of the big sheets of old packs
//!   shiny and glowing  pictures for shaders (_s, "LabPBR") become what Vibrant Visuals understands
//! What only Java has (its windows, models of its own, connected glass) stays out, and the page says how many pictures came along.

use crate::{dev, java_more as more, safe};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

type Answer<T> = Result<T, String>;
const NAMES: &str = include_str!("java_names.txt");
/// lies in every pack that came from here
pub const NOTE: &str = "haven_java.json";
/// what bring() says when a file had no Java pack in it after all
pub const NONE: &str = "There is no Java texture pack in this file.";

// ------------------------------------------------------------------------------------------------ one picture in memory
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Pic {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u8; 4]>,
}
impl Pic {
    pub fn new(w: usize, h: usize) -> Pic {
        Pic { w, h, px: vec![[0; 4]; w * h] }
    }
    pub fn read(file: &Path) -> Option<Pic> {
        Pic::from(std::io::BufReader::new(std::fs::File::open(file).ok()?))
    }
    pub fn from(file: impl std::io::BufRead + std::io::Seek) -> Option<Pic> {
        let mut d = png::Decoder::new_with_limits(file, png::Limits { bytes: 200 << 20 });
        d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut r = d.read_info().ok()?;
        // (several pictures are in memory at the same time. The largest honest ones are long strips of 32 steps)
        if r.info().width as u64 * r.info().height as u64 > 48_000_000 {
            return None;
        }
        let mut b = vec![0; r.output_buffer_size()?];
        let i = r.next_frame(&mut b).ok()?;
        let (w, h) = (i.width as usize, i.height as usize);
        let px: Vec<[u8; 4]> = match i.color_type {
            png::ColorType::Rgba => b.chunks_exact(4).take(w * h).map(|p| [p[0], p[1], p[2], p[3]]).collect(),
            png::ColorType::GrayscaleAlpha => b.chunks_exact(2).take(w * h).map(|p| [p[0], p[0], p[0], p[1]]).collect(),
            png::ColorType::Rgb => b.chunks_exact(3).take(w * h).map(|p| [p[0], p[1], p[2], 255]).collect(),
            png::ColorType::Grayscale => b.iter().take(w * h).map(|p| [*p, *p, *p, 255]).collect(),
            png::ColorType::Indexed => return None,
        };
        (px.len() == w * h && w > 0 && h > 0).then_some(Pic { w, h, px })
    }
    pub fn write(&self, file: &Path) -> Answer<()> {
        let bad = |_| "I couldn't write the new pack.".to_string();
        std::fs::create_dir_all(file.parent().unwrap_or(file)).map_err(bad)?;
        let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(file).map_err(bad)?), self.w as u32, self.h as u32);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().map_err(|_| bad(std::io::Error::other("")))?;
        w.write_image_data(self.px.as_flattened()).map_err(|_| bad(std::io::Error::other("")))
    }
    /// one dot. Beside the picture there is nothing (packs have the strangest sizes)
    pub fn at(&self, x: usize, y: usize) -> [u8; 4] {
        if x < self.w { self.px.get(y * self.w + x).copied().unwrap_or_default() } else { [0; 4] }
    }
    /// a part of it. What lies outside is empty
    pub fn part(&self, x: usize, y: usize, w: usize, h: usize) -> Pic {
        let mut o = Pic::new(w, h);
        for b in 0..h {
            for a in 0..w {
                if x + a < self.w && y + b < self.h {
                    o.px[b * w + a] = self.at(x + a, y + b);
                }
            }
        }
        o
    }
    /// another one is laid into it, in place of what was there
    pub fn lay(&mut self, p: &Pic, x: usize, y: usize) {
        for b in 0..p.h {
            for a in 0..p.w {
                if x + a < self.w && y + b < self.h {
                    self.px[(y + b) * self.w + x + a] = p.at(a, b);
                }
            }
        }
    }
    /// every dot anew, told where it is
    fn each(mut self, f: impl Fn(usize, usize, [u8; 4]) -> [u8; 4]) -> Pic {
        for y in 0..self.h {
            for x in 0..self.w {
                let k = y * self.w + x;
                self.px[k] = f(x, y, self.px[k]);
            }
        }
        self
    }
    fn turned(&self) -> Pic {
        Pic { px: self.px.iter().rev().copied().collect(), ..*self }
    }
    fn upside(&self) -> Pic {
        Pic { px: self.px.chunks(self.w).rev().flatten().copied().collect(), ..*self }
    }
    /// a quarter turn
    fn quarter(&self) -> Pic {
        let mut o = Pic::new(self.h, self.w);
        for y in 0..self.h {
            for x in 0..self.w {
                o.px[x * self.h + (self.h - 1 - y)] = self.at(x, y);
            }
        }
        o
    }
    /// larger or smaller, dot by dot
    pub fn sized(&self, w: usize, h: usize) -> Pic {
        if (w, h) == (self.w, self.h) {
            return self.clone();
        }
        Pic { w, h, px: (0..w * h).map(|k| self.at(k % w * self.w / w, k / w * self.h / h)).collect() }
    }
    /// the first picture of a strip
    fn first(&self, n: usize) -> Pic {
        self.part(0, 0, self.w, self.h / n.max(1))
    }
    fn tinted(self, c: [u8; 3]) -> Pic {
        self.each(|_, _, p| [mix(p[0], c[0]), mix(p[1], c[1]), mix(p[2], c[2]), p[3]])
    }
}
fn mix(a: u8, b: u8) -> u8 {
    (u16::from(a) * u16::from(b) / 255) as u8
}

// ------------------------------------------------------------------------------------------------ the pack
/// how a picture moves: how many steps, which of them in what order, for how many ticks each
#[derive(Debug, PartialEq, Clone)]
struct Moves {
    steps: usize,
    order: Vec<usize>,
    ticks: u32,
    soft: bool,
}
struct Pack {
    files: HashMap<String, PathBuf>,
    out: PathBuf,
    format: u64,
    used: Mutex<HashSet<PathBuf>>,
    books: Mutex<Vec<(String, Value)>>,
}
/// the top of a Java pack in an opened file: where pack.mcmeta and assets are. (Some are zipped with a folder round them)
pub fn top(at: &Path, deep: u8) -> Option<PathBuf> {
    // (packs from before 1.6 have no "assets": their pictures, or the two big sheets, lie right at the top)
    if at.join("assets").is_dir() || at.join("terrain.png").is_file() || at.join("gui/items.png").is_file() || (at.join("textures/blocks").is_dir() && !at.join("manifest.json").is_file()) {
        return Some(at.to_path_buf());
    }
    if deep == 0 {
        return None;
    }
    std::fs::read_dir(at).ok()?.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).find_map(|e| top(&e.path(), deep - 1))
}
/// names of files: what is this? Ok(true): a Java pack, Ok(false): something else, Err: from Java too, but nothing that can work here, in words for the player
fn kind(n: &[&str]) -> Answer<bool> {
    let has = |f: &dyn Fn(&str) -> bool| n.iter().any(|x| f(x));
    let top = |x: &str, deep: usize| x.matches('/').count() <= deep;
    if has(&|x| (x.ends_with("manifest.json") || x.ends_with("pack_manifest.json")) && top(x, 2)) || has(&|x| x.ends_with(".mcpack") || x.ends_with("level.dat")) { return Ok(false); }
    let usable = |x: &str| x.split_once("assets/").is_some_and(|(a, b)| top(a, 2) && b.split('/').nth(1).is_some_and(|k| ["textures", "sounds", "models", "lang", "blockstates", "items", "texts", "optifine", "mcpatcher", "sounds.json"].contains(&k)));
    let mod_ = has(&|x| ["mods.toml", "fabric.mod.json", "mcmod.info", "neoforge.mods.toml", "quilt.mod.json"].iter().any(|m| x.ends_with(m)));
    if mod_ { return Err("This is a mod. Mods are programs for Java, and Bedrock can't run them. Look for an add-on that does the same.".into()); }
    if has(&usable) || has(&|x| (x.ends_with("terrain.png") || x.ends_with("gui/items.png") || x.contains("textures/blocks/")) && top(x, 4)) { return Ok(true); }
    if has(&|x| x.contains("shaders/") && [".fsh", ".vsh", ".glsl", ".csh"].iter().any(|e| x.ends_with(e))) { return Err("This is a shader for Java. Bedrock makes its light in another way and can't run it. Look for a shader made for Vibrant Visuals.".into()); }
    if has(&|x| x.ends_with("pack.mcmeta")) && has(&|x| x.contains("data/")) { return Err("This is a data pack. It changes the rules of a Java world, and Bedrock can't read it. Look for an add-on instead.".into()); }
    // (a zip in a zip: it has to be opened to know)
    Ok(has(&|x| x.ends_with(".zip")) && n.len() < 200)
}
/// only the names in it are read: is it one? A folder may be one too
pub fn is_it(file: &Path) -> Answer<bool> {
    let n = if file.is_dir() { let mut all = vec![]; list(file, file, &mut all, 0); all.join("\n") } else { match dev::names(file) { Ok(n) => n, Err(_) => return Ok(false) } };
    kind(&n.lines().collect::<Vec<_>>())
}
fn list(at: &Path, base: &Path, all: &mut Vec<String>, deep: u8) {
    for e in std::fs::read_dir(at).into_iter().flatten().flatten() {
        if all.len() > 60_000 { return; }
        let p = e.path();
        if e.file_type().is_ok_and(|t| t.is_dir()) && deep < 9 { list(&p, base, all, deep + 1); } else { all.push(p.strip_prefix(base).unwrap_or(&p).to_string_lossy().into_owned()); }
    }
}
fn walk(at: &Path, base: &Path, all: &mut HashMap<String, PathBuf>, deep: u8) {
    for e in std::fs::read_dir(at).into_iter().flatten().flatten() {
        let (p, Ok(t)) = (e.path(), e.file_type()) else { continue };
        if t.is_dir() && deep < 12 {
            walk(&p, base, all, deep + 1);
        } else if t.is_file() {
            let name = p.strip_prefix(base).unwrap_or(&p).to_string_lossy().to_lowercase();
            if let Some(n) = name.strip_suffix(".png") {
                all.insert(n.to_string(), p);
            } else if name.ends_with(".png.mcmeta") {
                all.insert(name, p);
            }
        }
    }
}
/// its number (newer packs say from where to where), its own words, and the folders that go over it for new versions of Java
fn about(at: &Path) -> (u64, String, Vec<String>) {
    let m = dev::json_of(&at.join("pack.mcmeta")).unwrap_or(Value::Null);
    let p = &m["pack"];
    let big = |v: &Value| v.as_u64().or_else(|| v[0].as_u64());
    let format = [&p["max_format"], &p["supported_formats"]["max_inclusive"], &p["supported_formats"][1], &p["pack_format"]].iter().filter_map(|v| big(v)).max().unwrap_or(34);
    fn words(v: &Value) -> String {
        match v {
            Value::String(s) => s.clone(),
            Value::Array(a) => a.iter().map(words).collect(),
            Value::Object(o) => o.get("text").map(words).unwrap_or_default() + &o.get("extra").map(words).unwrap_or_default(),
            _ => String::new(),
        }
    }
    let over: Vec<(u64, u64, String)> = m["overlays"]["entries"].as_array().into_iter().flatten().filter_map(|e| {
        let f = &e["formats"];
        let from = big(&e["min_format"]).or_else(|| f["min_inclusive"].as_u64()).or_else(|| big(f))?;
        let to = big(&e["max_format"]).or_else(|| f["max_inclusive"].as_u64()).or_else(|| f[1].as_u64()).or_else(|| f.as_u64())?;
        e["directory"].as_str().filter(|d| !d.is_empty() && !d.contains(['/', '\\', '.'])).map(|d| (from, to, d.to_string()))
    }).collect();
    let want = over.iter().map(|o| o.1).max().unwrap_or(0);
    (format, dev::clean(&words(&p["description"])).chars().take(120).collect(), over.into_iter().filter(|o| o.0 <= want && want <= o.1).map(|o| o.2).collect())
}
/// Bedrock's ways to move a picture, out of Java's note. None: it stands still
fn moves(note: Option<&Value>, w: usize, h: usize) -> Option<Moves> {
    let a = note.map(|n| &n["animation"]).filter(|a| a.is_object());
    let (fw, fh) = (a.and_then(|a| a["width"].as_u64()).map_or(0, |v| v as usize), a.and_then(|a| a["height"].as_u64()).map_or(0, |v| v as usize));
    let high = if fh > 0 && fw > 0 { w * fh / fw } else if fh > 0 { fh } else { w };
    if high == 0 || high >= h || h % high != 0 {
        return None;
    }
    let steps = h / high;
    let base = a.and_then(|a| a["frametime"].as_u64()).unwrap_or(1).clamp(1, 1200) as u32;
    let list: Vec<(usize, u32)> = a.and_then(|a| a["frames"].as_array()).into_iter().flatten().filter_map(|f| {
        let k = f.as_u64().or_else(|| f["index"].as_u64())? as usize;
        (k < steps).then(|| (k, f["time"].as_u64().map_or(base, |t| t.clamp(1, 1200) as u32)))
    }).collect();
    // (Bedrock has one time for all steps: a step that stays longer is written down more often)
    let ticks = list.iter().fold(0, |g, x| gcd(g, x.1)).max(u32::from(list.is_empty()) * base).max(1);
    let order: Vec<usize> = list.iter().flat_map(|(k, t)| std::iter::repeat_n(*k, (t / ticks) as usize)).collect();
    let order = if order.len() > 512 { list.iter().map(|x| x.0).collect() } else { order };
    Some(Moves { steps, order, ticks, soft: a.is_some_and(|a| a["interpolate"] == true) })
}
fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}
impl Pack {
    fn find(&self, names: &[&str]) -> Option<PathBuf> {
        names.iter().find_map(|n| self.files.get(*n)).cloned()
    }
    fn pic(&self, names: &[&str]) -> Option<Pic> {
        let f = self.find(names)?;
        let p = Pic::read(&f)?;
        self.used.lock().ok()?.insert(f);
        Some(p)
    }
    fn to(&self, bed: &str) -> PathBuf {
        self.out.join("textures").join(format!("{bed}.png"))
    }
    fn write(&self, p: &Pic, bed: &str) -> usize {
        usize::from(p.write(&self.to(bed)).is_ok())
    }
    fn copy(&self, file: &Path, bed: &str) -> usize {
        let to = self.to(bed);
        let done = std::fs::create_dir_all(to.parent().unwrap_or(&to)).and_then(|_| std::fs::copy(file, &to)).is_ok();
        if done {
            if let Ok(mut u) = self.used.lock() { u.insert(file.to_path_buf()); }
        }
        usize::from(done)
    }
    fn note(&self, java: &str) -> Option<Value> {
        dev::json_of(self.files.get(&format!("{java}.png.mcmeta"))?)
    }
}

// ------------------------------------------------------------------------------------------------ the table
struct Table {
    lines: Vec<(u8, &'static str, Vec<&'static str>)>,
    tiles: HashMap<&'static str, Vec<&'static str>>,
    lively: HashSet<&'static str>,
}
fn table() -> Table {
    let mut t = Table { lines: vec![], tiles: HashMap::new(), lively: HashSet::new() };
    for l in NAMES.lines() {
        let mut w = l.split(' ');
        let (Some(k), Some(name)) = (w.next(), w.next()) else { continue };
        match k {
            "a" => { t.tiles.insert(name, w.collect()); }
            "f" => { t.lively.insert(name); }
            _ => t.lines.push((k.as_bytes()[0], name, w.collect())),
        }
    }
    t
}

// ------------------------------------------------------------------------------------------------ what Bedrock builds another way
/// a creature's sheet brought to the shape Bedrock wants it in: the upper left corner is the same in both, one is only longer. None: that can't be right
fn fitted(p: &Pic, w: usize, h: usize) -> Option<Pic> {
    if p.w * h == p.h * w {
        return Some(p.clone());
    }
    // (as wide as it should be, and twice or half as high; or as high, and narrower)
    if p.w % w == 0 && (p.h * w == p.w * h * 2 || p.h * w * 2 == p.w * h) {
        return Some(p.part(0, 0, p.w, p.w * h / w));
    }
    (p.h % h == 0 && p.w * h < p.h * w).then(|| p.part(0, 0, p.h * w / h, p.h))
}
/// one box of a model on its sheet: where, how wide, high and deep
type Box_ = (usize, usize, usize, usize, usize);
/// a chest as Java has it since 1.15 (every box stands on its head, its front is where the back was) as Bedrock has it. `half`: of a double one, the right and the left part side by side
fn chest(one: &Pic, other: Option<&Pic>) -> Option<Pic> {
    // (lid, body, knob)
    let (wide, parts): (usize, [(Box_, Box_); 3]) = if other.is_some() { (128, [((0, 0, 15, 5, 14), (0, 0, 30, 5, 14)), ((0, 19, 15, 10, 14), (0, 19, 30, 10, 14)), ((0, 0, 1, 4, 1), (0, 0, 2, 4, 1))]) } else { (64, [((0, 0, 14, 5, 14), (0, 0, 14, 5, 14)), ((0, 19, 14, 10, 14), (0, 19, 14, 10, 14)), ((0, 0, 2, 4, 1), (0, 0, 2, 4, 1))]) };
    let s = one.w / 64;
    if s == 0 || one.w != one.h || one.w % 64 != 0 || other.is_some_and(|o| (o.w, o.h) != (one.w, one.h)) {
        return None;
    }
    let mut out = Pic::new(wide * s, 64 * s);
    for ((u, v, w, h, d), (bu, bv, bw, _, _)) in parts {
        let cut = |p: &Pic, x: usize, y: usize, w: usize, h: usize| p.part((u + x) * s, (v + y) * s, w * s, h * s);
        let mut put = |p: Pic, x: usize, y: usize| out.lay(&p, (bu + x) * s, (bv + y) * s);
        // (the right half stands on the left of who looks at the front; seen from behind it is the other way round)
        let halves: Vec<(&Pic, usize, usize)> = match other { Some(left) => vec![(one, 0, w), (left, w, 0)], None => vec![(one, 0, 0)] };
        for (p, front, back) in &halves {
            put(cut(p, 2 * d + w, d, w, h).turned(), d + front, d);
            put(cut(p, d, d, w, h).turned(), 2 * d + bw + back, d);
            put(cut(p, d + w, 0, w, d).upside(), d + front, 0);
            put(cut(p, d, 0, w, d).upside(), d + bw + front, 0);
        }
        let (west, east) = (halves[0].0, halves[halves.len() - 1].0);
        put(cut(west, 0, d, d, h).turned(), 0, d);
        put(cut(east, d + w, d, d, h).turned(), d + bw, d);
    }
    Some(out)
}
/// boxes of a model that lie somewhere else on the sheet: from, how big, to. In dots of a sheet `w` wide; the new one is `bw` x `bh`
fn moved(p: &Pic, w: usize, (bw, bh): (usize, usize), boxes: &[(usize, usize, usize, usize, usize, usize)]) -> Option<Pic> {
    let s = p.w / w;
    if s == 0 || p.w % w != 0 {
        return None;
    }
    let mut o = Pic::new(bw * s, bh * s);
    for (x, y, a, b, tx, ty) in boxes {
        o.lay(&p.part(x * s, y * s, a * s, b * s), tx * s, ty * s);
    }
    Some(o)
}
fn gray(p: [u8; 4]) -> bool {
    let (a, b) = (p[..3].iter().max().copied().unwrap_or(0), p[..3].iter().min().copied().unwrap_or(0));
    a - b < 26 && a > 120
}
/// the names of the leaves and plants whose picture in the hand is already green, and by how much; true: there is one without holes too
const GREEN: [(&str, &str, &str, [u8; 3], bool); 13] = [
    ("oak_leaves", "leaves_oak", "leaves_oak_carried", [68, 178, 17], true), ("spruce_leaves", "leaves_spruce", "leaves_spruce_carried", [96, 154, 96], true), ("birch_leaves", "leaves_birch", "leaves_birch_carried", [127, 169, 82], true),
    ("jungle_leaves", "leaves_jungle", "leaves_jungle_carried", [99, 189, 26], true), ("acacia_leaves", "leaves_acacia", "leaves_acacia_carried", [77, 198, 20], true), ("dark_oak_leaves", "leaves_big_oak", "leaves_big_oak_carried", [75, 194, 20], true),
    ("mangrove_leaves", "mangrove_leaves", "mangrove_leaves_carried", [149, 197, 75], true), ("short_grass", "tallgrass", "tallgrass_carried", [130, 199, 69], false), ("fern", "fern", "fern_carried", [122, 188, 105], false),
    ("vine", "vine", "vine_carried", [158, 240, 86], false), ("lily_pad", "waterlily", "carried_waterlily", [129, 195, 70], false), ("tall_grass_top", "double_plant_grass_top", "double_plant_grass_carried", [140, 214, 75], false),
    ("large_fern_top", "double_plant_fern_top", "double_plant_fern_carried", [146, 220, 78], false),
];
fn plants(k: &Pack) -> usize {
    let mut n = 0;
    for (java, bed, hand, c, whole) in GREEN {
        let old = if java == "short_grass" { "block/grass" } else { "" };
        let Some(p) = k.pic(&[&format!("block/{java}"), old, &format!("blocks/{bed}")]) else { continue };
        n += k.write(&p.clone().tinted(c), &format!("blocks/{hand}"));
        if whole { n += k.write(&closed(p), &format!("blocks/{bed}_opaque")); }
    }
    for leaves in ["azalea_leaves", "cherry_leaves", "pale_oak_leaves", "flowering_azalea_leaves", "orange_poplar_leaves", "red_poplar_leaves", "yellow_poplar_leaves"] {
        if let Some(p) = k.pic(&[&format!("block/{leaves}")]) { n += k.write(&closed(p), &format!("blocks/{}_opaque", leaves.replace("flowering_azalea_leaves", "azalea_leaves_flowers"))); }
    }
    n
}
/// leaves without holes, for simple graphics
fn closed(p: Pic) -> Pic {
    let seen: Vec<[u8; 4]> = p.px.iter().filter(|q| q[3] > 100).copied().collect();
    let dark = |c: usize| (seen.iter().map(|q| u64::from(q[c])).sum::<u64>() / seen.len().max(1) as u64 * 6 / 10) as u8;
    let d = [dark(0), dark(1), dark(2), 255];
    p.each(|_, _, q| if q[3] > 100 { [q[0], q[1], q[2], 255] } else { d })
}
fn grass(k: &Pack) -> usize {
    let mut n = 0;
    if let Some(top) = k.pic(&["block/grass_block_top", "blocks/grass_top"]) { n += k.write(&top.tinted([135, 205, 73]), "blocks/grass_carried"); }
    if let Some(snow) = k.pic(&["block/grass_block_snow", "blocks/grass_side_snowed"]) { n += k.write(&snow.each(|_, _, p| [p[0], p[1], p[2], 0]), "blocks/grass_side_snowed"); }
    let Some(side) = k.pic(&["block/grass_block_side", "blocks/grass_side"]) else { return n };
    n += k.write(&side, "blocks/grass_side_carried");
    let over = k.pic(&["block/grass_block_side_overlay", "blocks/grass_side_overlay"]).map(|o| o.sized(side.w, side.h));
    // (where the grass is its picture takes the biome's colour, the rest says so by being see-through)
    n + k.write(&side.each(|x, y, p| match over.as_ref().map(|o| o.at(x, y)) { Some(o) if o[3] > 100 => [o[0], o[1], o[2], 255], _ => [p[0], p[1], p[2], 0] }), "blocks/grass_side")
}
fn water(k: &Pack) -> usize {
    let mut n = 0;
    for (java, old, bed, clear) in [("block/water_still", "blocks/water_still", "blocks/water_still_grey", 240u32), ("block/water_flow", "blocks/water_flow", "blocks/water_flow_grey", 255)] {
        let Some(p) = k.pic(&[java, old]) else { continue };
        // (before 1.13 it was blue already. Bedrock tints it, and how clear it is comes from the biome)
        let most = p.px.iter().map(|q| u32::from(q[3])).max().unwrap_or(255).max(1);
        n += k.write(&p.each(|_, _, q| { let g = ((u32::from(q[0]) + u32::from(q[1]) + u32::from(q[2])) / 3) as u8; let g = if k.format < 4 { g.saturating_add(70) } else { g }; [g, g, g, (u32::from(q[3]) * clear / most) as u8] }), bed);
    }
    n
}
fn dust(k: &Pack) -> usize {
    let (Some(a), Some(b)) = (k.pic(&["block/redstone_dust_line0", "blocks/redstone_dust_line0"]), k.pic(&["block/redstone_dust_line1", "blocks/redstone_dust_line1"])) else { return 0 };
    if a.w != a.h { return 0; }
    let (side, mut cross) = (b.sized(a.w, a.h).quarter(), a.clone());
    for q in [Some(side), k.pic(&["block/redstone_dust_dot", "blocks/redstone_dust_dot"]).map(|d| d.sized(a.w, a.h))].into_iter().flatten() {
        cross = cross.each(|x, y, p| { let o = q.at(x, y); if o[3] > p[3] { o } else { p } });
    }
    k.write(&a.quarter(), "blocks/redstone_dust_line") + k.write(&cross, "blocks/redstone_dust_cross")
}
fn chains(k: &Pack) -> usize {
    let mut n = 0;
    for (java, bed) in [("iron_chain", "chain"), ("chain", "chain"), ("copper_chain", "copper_chain"), ("exposed_copper_chain", "exposed_copper_chain"), ("weathered_copper_chain", "weathered_copper_chain"), ("oxidized_copper_chain", "oxidized_copper_chain")] {
        let Some(p) = k.pic(&[&format!("block/{java}")]).filter(|p| p.w == p.h && p.w % 16 == 0) else { continue };
        for (nr, x) in [(1, 0), (2, 3)] {
            let mut o = Pic::new(p.w, p.h);
            o.lay(&p.part(x * p.w / 16, 0, 3 * p.w / 16, p.h), 0, 0);
            n += k.write(&o, &format!("blocks/{bed}{nr}"));
        }
    }
    n
}
/// creatures whose eyes glow: there a second picture, here nearly see-through dots
fn eyes(k: &Pack) -> usize {
    let mut n = 0;
    for (body, eye, bed) in [("entity/enderman/enderman", ["entity/enderman/enderman_eyes", ""], "entity/enderman/enderman"), ("entity/spider/spider", ["entity/spider_eyes", "entity/spider/spider_eyes"], "entity/spider/spider"), ("entity/spider/cave_spider", ["entity/spider_eyes", "entity/spider/spider_eyes"], "entity/spider/cave_spider")] {
        let Some(p) = k.pic(&[body]).and_then(|p| fitted(&p, 64, 32)) else { continue };
        let e = k.pic(&eye).and_then(|e| fitted(&e, 64, 32)).map(|e| e.sized(p.w, p.h));
        n += k.write(&p.each(|x, y, q| match e.as_ref().map(|e| e.at(x, y)) { Some(e) if e[3] > 30 => [e[0], e[1], e[2], 3], _ => q }), bed);
    }
    if let Some(p) = k.pic(&["entity/blaze", "entity/blaze/blaze"]).and_then(|p| fitted(&p, 64, 32)) { n += k.write(&p.each(|_, _, q| [q[0], q[1], q[2], if q[3] > 30 { 90 } else { 0 }]), "entity/blaze"); }
    n
}
fn sheep(k: &Pack) -> usize {
    let (Some(body), Some(wool)) = (k.pic(&["entity/sheep/sheep"]).and_then(|p| fitted(&p, 64, 32)), k.pic(&["entity/sheep/sheep_wool", "entity/sheep/sheep_fur"]).and_then(|p| fitted(&p, 64, 32))) else { return 0 };
    let under = k.pic(&["entity/sheep/sheep_wool_undercoat"]).and_then(|p| fitted(&p, 64, 32)).map(|p| p.sized(body.w, body.h));
    let mut o = Pic::new(body.w, body.w);
    // (the dye goes where the picture is not see-through: on the wool, also on what of it is left on the shorn body)
    o.lay(&body.clone().each(|x, y, q| match under.as_ref().map(|u| u.at(x, y)) { Some(u) if u[3] > 100 => [u[0], u[1], u[2], 255], _ if q[3] < 100 => [0; 4], _ => [q[0], q[1], q[2], if gray(q) { 255 } else { 3 }] }), 0, 0);
    o.lay(&wool.sized(body.w, body.h), 0, body.h);
    k.write(&o, "entity/sheep/sheep")
}
/// pets with a collar: it lies in the picture here, and only it takes a colour
fn pets(k: &Pack) -> usize {
    let mut n = 0;
    let collar = |names: &[&str]| k.pic(names);
    let mut one = |body: Option<Pic>, band: &Option<Pic>, bed: String| {
        let (Some(p), Some(c)) = (body.and_then(|p| fitted(&p, 64, 32)), band.as_ref().and_then(|c| fitted(c, 64, 32))) else { return };
        let c = c.sized(p.w, p.h);
        n += k.write(&p.each(|x, y, q| { let b = c.at(x, y); if b[3] > 100 { [b[0], b[1], b[2], 255] } else if q[3] > 30 { [q[0], q[1], q[2], 4] } else { [0; 4] } }), &bed);
    };
    let band = collar(&["entity/wolf/wolf_collar"]);
    for v in ["", "_ashen", "_black", "_chestnut", "_rusty", "_snowy", "_spotted", "_striped", "_woods"] { one(k.pic(&[&format!("entity/wolf/wolf{v}_tame")]), &band, format!("entity/wolf/wolf{v}_tame")); }
    let band = collar(&["entity/cat/cat_collar"]);
    for (java, bed) in [("all_black", "allblackcat"), ("black", "tuxedo"), ("british_shorthair", "britishshorthair"), ("calico", "calico"), ("jellie", "jellie"), ("persian", "persian"), ("ragdoll", "ragdoll"), ("red", "redtabby"), ("siamese", "siamesecat"), ("tabby", "tabby"), ("white", "white")] {
        one(k.pic(&[&format!("entity/cat/cat_{java}"), &format!("entity/cat/{java}")]), &band, format!("entity/cat/{bed}_tame"));
    }
    n
}
/// leather can be dyed, and what of it can't (buckles, seams) is a second picture there and nearly see-through here
fn leather(k: &Pack) -> usize {
    let mut n = 0;
    let mut one = |base: &[&str], over: &[&str], bed: &str, clear: u8| {
        let Some(p) = k.pic(base) else { return };
        let o = k.pic(over).map(|o| o.sized(p.w, p.h));
        n += k.write(&p.each(|x, y, q| match o.as_ref().map(|o| o.at(x, y)) { Some(o) if o[3] > 100 => [o[0], o[1], o[2], clear], _ => q }), bed);
    };
    for part in ["helmet", "chestplate", "leggings", "boots"] { one(&[&format!("item/leather_{part}"), &format!("items/leather_{part}")], &[&format!("item/leather_{part}_overlay"), &format!("items/leather_{part}_overlay")], &format!("items/leather_{part}"), 3); }
    one(&["item/leather_horse_armor", "items/leather_horse_armor"], &[], "items/leather_horse_armor", 3);
    one(&["entity/equipment/humanoid/leather", "models/armor/leather_layer_1"], &["entity/equipment/humanoid/leather_overlay", "models/armor/leather_layer_1_overlay"], "models/armor/leather_1", 1);
    one(&["entity/equipment/humanoid_leggings/leather", "models/armor/leather_layer_2"], &["entity/equipment/humanoid_leggings/leather_overlay", "models/armor/leather_layer_2_overlay"], "models/armor/leather_2", 1);
    n
}
fn chests(k: &Pack) -> usize {
    let (mut n, old) = (0, k.format < 5); // (before 1.15 they stood as they do here)
    for (java, bed, twin) in [("normal", "normal", "double_normal"), ("trapped", "trapped", "trapped_double"), ("ender", "ender", ""), ("copper", "copper_default", "copper_default_double"), ("copper_exposed", "copper_exposed", "copper_exposed_double"), ("copper_weathered", "copper_weathered", "copper_weathered_double"), ("copper_oxidized", "copper_oxidized", "copper_oxidized_double")] {
        let at = |end: &str| format!("entity/chest/{java}{end}");
        if let Some(p) = k.pic(&[&at("")]) { n += if old { k.write(&p, &format!("entity/chest/{bed}")) } else { chest(&p, None).map_or(0, |c| k.write(&c, &format!("entity/chest/{bed}"))) }; }
        if twin.is_empty() { continue; }
        if old { if let Some(p) = k.pic(&[&at("_double")]) { n += k.write(&p, &format!("entity/chest/{twin}")); } }
        else if let (Some(r), Some(l)) = (k.pic(&[&at("_right")]), k.pic(&[&at("_left")])) { n += chest(&r, Some(&l)).map_or(0, |c| k.write(&c, &format!("entity/chest/{twin}"))); }
    }
    n
}
/// creatures whose boxes lie elsewhere on the sheet, and those that got a new shape at some time
/// the drowned: two sheets in Java, skin and clothes, and one for both in Bedrock. Arms, legs and clothes have other places there
fn drowned(skin: &Pic, clothes: Option<&Pic>) -> Option<Pic> {
    let to = |p: &Pic, places: [(usize, usize); 6]| {
        let from = [(0, 0, 32, 16), (16, 16, 24, 16), (40, 16, 16, 16), (32, 48, 16, 16), (0, 16, 16, 16), (16, 48, 16, 16)];
        moved(p, 64, (64, 64), &from.iter().zip(places).map(|(f, t)| (f.0, f.1, f.2, f.3, t.0, t.1)).collect::<Vec<_>>())
    };
    let p = to(skin, [(0, 0), (16, 16), (0, 16), (40, 16), (16, 48), (32, 48)])?;
    let Some(c) = clothes.map(|c| c.sized(skin.w, skin.h)).and_then(|c| to(&c, [(32, 0), (16, 32), (48, 48), (40, 32), (0, 48), (0, 32)])) else { return Some(p) };
    Some(p.each(|x, y, q| if c.at(x, y)[3] > 0 { c.at(x, y) } else { q }))
}
/// the dolphin: the same body at other places. Its fins stand in Java and lie in Bedrock: what was beside them is above and below now
fn dolphin(p: &Pic) -> Option<Pic> {
    let mut o = moved(p, 64, (64, 64), &[(22, 0, 42, 20, 0, 13), (0, 0, 28, 13, 0, 0), (0, 13, 12, 6, 0, 13), (0, 19, 30, 16, 0, 33), (19, 20, 32, 7, 0, 49)])?;
    let s = p.w / 64;
    for (x, y, a, b, tx, ty, ta, tb) in [(51, 0, 12, 9, 29, 0, 10, 9), (48, 27, 7, 1, 40, 4, 24, 1), (48, 27, 7, 4, 44, 0, 8, 4), (56, 27, 7, 4, 52, 0, 8, 4), (48, 27, 7, 1, 40, 10, 24, 1), (48, 27, 7, 4, 44, 6, 8, 4), (56, 27, 7, 4, 52, 6, 8, 4)] {
        o.lay(&p.part(x * s, y * s, a * s, b * s).sized(ta * s, tb * s), tx * s, ty * s);
    }
    Some(o)
}
/// the magma cube's eight slices. Old Java sheets are half as high and lay them over each other
fn magma(p: &Pic) -> Option<Pic> {
    const OLD: [(usize, usize); 8] = [(0, 0), (0, 1), (24, 10), (24, 19), (0, 4), (0, 5), (0, 6), (0, 7)];
    if p.w == p.h { return Some(p.clone()); }
    let slices = OLD.iter().enumerate().map(|(i, o)| (o.0, o.1, 32, 9, i / 4 * 32, i % 4 * 9));
    (p.w == 2 * p.h).then(|| moved(p, 64, (64, 64), &slices.chain([(0, 16, 16, 8, 24, 40)]).collect::<Vec<_>>())).flatten()
}
fn shapes(k: &Pack) -> usize {
    let mut n = 0;
    let square = |p: &Pic| p.w == p.h;
    if let Some(p) = k.pic(&["entity/zombie/drowned"]).filter(square).and_then(|p| drowned(&p, k.pic(&["entity/zombie/drowned_outer_layer"]).filter(square).as_ref())) { n += k.write(&p, "entity/zombie/drowned"); }
    if let Some(p) = k.pic(&["entity/dolphin", "entity/dolphin/dolphin"]).filter(square).and_then(|p| dolphin(&p)) { n += k.write(&p, "entity/dolphin"); }
    if let Some(p) = k.pic(&["entity/slime/magmacube"]).and_then(|p| magma(&p)) { n += k.write(&p, "entity/slime/magmacube_v2"); }
    const FOX: [(usize, usize, usize, usize, usize, usize); 8] = [(1, 5, 28, 12, 0, 0), (1, 5, 28, 12, 0, 12), (8, 1, 6, 3, 0, 0), (15, 1, 6, 3, 22, 0), (6, 18, 14, 5, 0, 24), (24, 15, 24, 17, 30, 15), (13, 24, 8, 8, 14, 24), (4, 24, 8, 8, 22, 24)];
    for (java, bed) in [(["entity/fox/fox", ""], "entity/fox/fox"), (["entity/fox/snow_fox", "entity/fox/fox_snow"], "entity/fox/arctic_fox")] {
        let boxes: Vec<_> = FOX.iter().copied().chain([(30, 0, 18, 14, 28, 0)]).collect();
        if let Some(p) = k.pic(&java).and_then(|p| moved(&p, 48, (64, 32), &boxes)) { n += k.write(&p, bed); }
    }
    // (the same turtle, one dot further to the left)
    if let Some(p) = k.pic(&["entity/turtle/big_sea_turtle", "entity/turtle/turtle"]).and_then(|p| moved(&p, 128, (128, 64), &[(1, 0, 127, 64, 0, 0)])) { n += k.write(&p, "entity/sea_turtle"); }
    if let Some(p) = k.pic(&["entity/bat", "entity/bat/bat"]) { n += k.write(&p, if k.format >= 22 { "entity/bat_v2" } else { "entity/bat" }); }
    if k.format >= 12 { for (j, b) in [("vex", "vex"), ("vex_charging", "vex_charging")] { if let Some(p) = k.pic(&[&format!("entity/illager/{j}")]) { n += k.write(&p, &format!("entity/vex/{b}")); } } }
    n
}
/// the clock has 64 pictures there and the compass 32: here each is one long strip
fn dials(k: &Pack) -> usize {
    let mut n = 0;
    for (java, many, strip, still, shown) in [("clock", 64usize, "watch_atlas", "clock_item", 0usize), ("compass", 32, "compass_atlas", "compass_item", 19), ("recovery_compass", 32, "recovery_compass_atlas", "recovery_compass_item", 19)] {
        let all: Vec<Pic> = (0..many).map_while(|i| k.pic(&[&format!("item/{java}_{i:02}"), &format!("items/{java}_{i:02}")]).map(|p| { let n = p.h / p.w.max(1); p.first(n) })).collect();
        let long = if all.len() == many {
            let w = all.iter().map(|p| p.w).max().unwrap_or(16);
            let mut o = Pic::new(w, w * many);
            for (i, p) in all.iter().enumerate() { o.lay(&p.sized(w, w), 0, i * w); }
            Some(o)
        } else {
            k.pic(&[&format!("items/{java}")]).filter(|p| p.h == p.w * many)
        };
        if let Some(p) = long { n += k.write(&p, &format!("items/{strip}")) + k.write(&p.part(0, shown * p.w, p.w, p.w), &format!("items/{still}")); }
    }
    n
}
fn sky(k: &Pack) -> usize {
    if k.files.contains_key("environment/moon_phases") { return 0; }
    let all: Vec<Pic> = ["full_moon", "waning_gibbous", "third_quarter", "waning_crescent", "new_moon", "waxing_crescent", "first_quarter", "waxing_gibbous"].iter().map_while(|m| k.pic(&[&format!("environment/celestial/moon/{m}")])).collect();
    if all.len() < 8 { return 0; }
    let w = all.iter().map(|p| p.w).max().unwrap_or(32);
    let mut o = Pic::new(w * 4, w * 2);
    for (i, p) in all.iter().enumerate() { o.lay(&p.sized(w, w), i % 4 * w, i / 4 * w); }
    k.write(&o, "environment/moon_phases")
}
/// the 26 old paintings hang together on one sheet. One that is missing would be a hole in the wall, so all or none
fn paintings(k: &Pack) -> usize {
    const ALL: [(&str, usize, usize, usize, usize); 26] = [("kebab", 0, 0, 1, 1), ("aztec", 1, 0, 1, 1), ("alban", 2, 0, 1, 1), ("aztec2", 3, 0, 1, 1), ("bomb", 4, 0, 1, 1), ("plant", 5, 0, 1, 1), ("wasteland", 6, 0, 1, 1), ("pool", 0, 2, 2, 1), ("courbet", 2, 2, 2, 1), ("sea", 4, 2, 2, 1), ("sunset", 6, 2, 2, 1),
        ("creebet", 8, 2, 2, 1), ("wanderer", 0, 4, 1, 2), ("graham", 1, 4, 1, 2), ("match", 0, 8, 2, 2), ("bust", 2, 8, 2, 2), ("stage", 4, 8, 2, 2), ("void", 6, 8, 2, 2), ("skull_and_roses", 8, 8, 2, 2), ("wither", 10, 8, 2, 2), ("fighters", 0, 6, 4, 2), ("pointer", 0, 12, 4, 4), ("pigscene", 4, 12, 4, 4), ("burning_skull", 8, 12, 4, 4), ("skeleton", 12, 4, 4, 3), ("donkey_kong", 12, 7, 4, 3)];
    if k.files.contains_key("painting/paintings_kristoffer_zetterstrand") { return 0; }
    let all: Vec<Pic> = ALL.iter().map_while(|a| k.pic(&[&format!("painting/{}", a.0)])).collect();
    if all.len() < ALL.len() { return 0; }
    let u = all.iter().zip(ALL).map(|(p, a)| p.w / a.3).max().unwrap_or(16).clamp(16, 256);
    let mut o = Pic::new(16 * u, 16 * u);
    for (p, (_, x, y, w, h)) in all.iter().zip(ALL) { o.lay(&p.sized(w * u, h * u), x * u, y * u); }
    // (their backs and sides)
    if let Some(b) = k.pic(&["painting/back"]) { for i in 0..16 { o.lay(&b.sized(u, u), (12 + i % 4) * u, i / 4 * u); } }
    k.write(&o, "painting/kz")
}
/// the signs over the hotbar. Old packs have them on two big sheets
fn signs(k: &Pack) -> usize {
    let mut n = 0;
    let sheet = |p: Option<Pic>| p.filter(|p| p.w == p.h && p.w % 256 == 0).map(|p| { let s = p.w / 256; (p, s) });
    let bar = k.pic(&["gui/sprites/hud/hotbar"]).filter(|p| p.w % 182 == 0).map(|p| { let s = p.w / 182; (p, s) });
    let tools = sheet(k.pic(&["gui/widgets"]));
    if let Some((p, s)) = bar.or(tools.as_ref().map(|(p, s)| (p.part(0, 0, 182 * s, 22 * s), *s))) {
        n += k.write(&p.part(0, 0, s, p.h), "ui/hotbar_start_cap") + k.write(&p.part(181 * s, 0, s, p.h), "ui/hotbar_end_cap");
        for i in 0..9 { n += k.write(&p.part((1 + 20 * i) * s, 0, 20 * s, p.h), &format!("ui/hotbar_{i}")); }
    }
    if let Some((p, s)) = &tools { n += k.write(&p.part(0, 22 * s, 24 * s, 24 * s).each(|_, y, q| if y >= 23 * s { [0; 4] } else { q }), "ui/selected_hotbar_slot"); }
    if let Some((p, s)) = sheet(k.pic(&["gui/icons"])) {
        let mut cut = |x: usize, y: usize, w: usize, h: usize, bed: &str| n += k.write(&p.part(x * s, y * s, w * s, h * s), &format!("ui/{bed}"));
        for (row, home) in [(0, ""), (45, "hardcore/")] {
            for (x, bed) in [(52, "heart"), (61, "heart_half"), (70, "heart_flash"), (79, "heart_flash_half"), (88, "poison_heart"), (97, "poison_heart_half"), (106, "poison_heart_flash"), (115, "poison_heart_flash_half"), (124, "wither_heart"), (133, "wither_heart_half"), (142, "wither_heart_flash"), (151, "wither_heart_flash_half"), (160, "absorption_heart"), (169, "absorption_heart_half")] { cut(x, row, 9, 9, &format!("{home}{bed}")); }
        }
        for (x, y, bed) in [(16, 0, "heart_background"), (25, 0, "heart_blink"), (16, 9, "armor_empty"), (25, 9, "armor_half"), (34, 9, "armor_full"), (88, 9, "horse_heart"), (97, 9, "horse_heart_half"), (16, 18, "bubble"), (25, 18, "bubble_pop"), (16, 27, "hunger_background"), (52, 27, "hunger_full"), (61, 27, "hunger_half"), (88, 27, "hunger_effect_full"), (97, 27, "hunger_effect_half"), (133, 27, "hunger_effect_background")] { cut(x, y, 9, 9, bed); }
        cut(0, 0, 16, 16, "cross_hair");
    }
    // (the bar of experience: here only its two ends and one dot between them, which is drawn out)
    let xp = [("gui/sprites/hud/experience_bar_background", 64, "ui/experiencebarempty"), ("gui/sprites/hud/experience_bar_progress", 69, "ui/experiencebarfull")];
    let icons = sheet(k.pic(&["gui/icons"]));
    for (java, y, bed) in xp {
        let Some(p) = k.pic(&[java]).or(icons.as_ref().map(|(p, s)| p.part(0, y * s, 182 * s, 5 * s))).filter(|p| p.w % 182 == 0 && p.w > 0) else { continue };
        let s = p.w / 182;
        let mut o = Pic::new(13 * s, p.h);
        o.lay(&p.part(0, 0, 6 * s, p.h), 0, 0);
        o.lay(&p.part(90 * s, 0, s, p.h), 6 * s, 0);
        o.lay(&p.part(176 * s, 0, 6 * s, p.h), 7 * s, 0);
        n += k.write(&o, bed);
    }
    n
}
/// Java colours a potion while it draws it, here every kind has a picture of its own
fn potions(k: &Pack) -> usize {
    const KINDS: [(&str, &str, [u8; 3]); 20] = [("moveSpeed", "swift", [51, 235, 255]), ("moveSlowdown", "slow", [139, 175, 224]), ("damageBoost", "strength", [255, 199, 0]), ("heal", "healing", [248, 36, 35]), ("harm", "harm", [169, 101, 106]), ("jump", "leaping", [253, 255, 132]), ("regeneration", "regen", [205, 92, 171]), ("fireResistance", "fireres", [255, 153, 0]),
        ("waterBreathing", "waterbreathing", [152, 218, 192]), ("invisibility", "invisibility", [246, 246, 246]), ("nightVision", "nightvision", [194, 255, 102]), ("weakness", "weakness", [72, 77, 72]), ("poison", "poison", [135, 163, 99]), ("wither", "wither", [115, 97, 86]), ("slowFall", "slowfalling", [243, 207, 185]), ("turtleMaster", "turtlemaster", [142, 126, 224]),
        ("windCharged", "windCharged", [189, 201, 255]), ("weaving", "weaving", [120, 105, 90]), ("oozing", "oozing", [153, 255, 163]), ("infested", "infested", [140, 155, 140])];
    let mut n = 0;
    let juice = k.pic(&["item/potion_overlay", "items/potion_overlay"]);
    for (names, bed) in [(["item/potion", "items/potion_bottle_drinkable"], "potion_bottle_"), (["item/splash_potion", "items/potion_bottle_splash"], "potion_bottle_splash_"), (["item/lingering_potion", "items/potion_bottle_lingering"], "potion_bottle_lingering_")] {
        let (Some(glass), Some(j)) = (k.pic(&names), &juice) else { continue };
        let j = j.sized(glass.w, glass.h);
        for (kind, _, c) in KINDS { let j = j.clone().tinted(c); n += k.write(&glass.clone().each(|x, y, p| blend(j.at(x, y), p)), &format!("items/{bed}{kind}")); }
    }
    if let (Some(a), Some(head)) = (k.pic(&["item/tipped_arrow_base", "items/tipped_arrow_base"]), k.pic(&["item/tipped_arrow_head", "items/tipped_arrow_head"])) {
        let head = head.sized(a.w, a.h);
        for (_, kind, c) in KINDS { let h = head.clone().tinted(c); n += k.write(&a.clone().each(|x, y, p| blend(p, h.at(x, y))), &format!("items/tipped_arrow_{kind}")); }
    }
    n
}
/// one dot over another
fn blend(under: [u8; 4], over: [u8; 4]) -> [u8; 4] {
    let (a, b) = (u32::from(over[3]), u32::from(under[3]) * (255 - u32::from(over[3])) / 255);
    if a + b == 0 { return [0; 4]; }
    let m = |i: usize| ((u32::from(over[i]) * a + u32::from(under[i]) * b) / (a + b)) as u8;
    [m(0), m(1), m(2), (a + b).min(255) as u8]
}
const SPECIAL: [fn(&Pack) -> usize; 15] = [plants, grass, water, dust, chains, eyes, sheep, pets, leather, chests, shapes, dials, sky, paintings, signs];

// ------------------------------------------------------------------------------------------------ the work
/// what stands still or moves of one block, and how shiny it is
fn block(k: &Pack, t: &Table, java: &str, file: &Path, bed: &[&str]) -> usize {
    let (w, h) = crate::shaders::size_of(file).map_or((0, 0), |(w, h)| (w as usize, h as usize));
    let m = moves(k.note(java).as_ref(), w, h);
    let mut n = 0;
    for b in bed {
        let short = b.strip_prefix("blocks/").unwrap_or(b);
        let own = short.rsplit('/').next().unwrap_or(short);
        let tiles = t.tiles.get(short).cloned().unwrap_or_else(|| vec![own]);
        n += k.copy(file, b);
        let book = match &m {
            Some(m) => { let mut v = json!({ "flipbook_texture": format!("textures/{b}"), "ticks_per_frame": m.ticks, "blend_frames": m.soft }); if !m.order.is_empty() { v["frames"] = json!(m.order); } Some(v) }
            None if t.lively.contains(short) => Some(json!({ "flipbook_texture": format!("textures/{b}"), "ticks_per_frame": 40, "frames": [0] })),
            None => None,
        };
        if let (Some(v), Ok(mut books)) = (book, k.books.lock()) { for tile in tiles.iter().take(6) { let mut v = v.clone(); v["atlas_tile"] = json!(tile); books.push((format!("{b} {tile}"), v)); } }
        n += shine(k, java, b, own);
    }
    n
}
/// LabPBR's second picture (smooth, metal, light that lets through, its own light) as Bedrock's (metal, own light, rough, light that lets through)
fn shine(k: &Pack, java: &str, bed: &str, own: &str) -> usize {
    let Some(p) = k.pic(&[&format!("{java}_s")]) else { return 0 };
    let p = p.each(|_, _, q| [if q[1] >= 230 { 255 } else { 0 }, if q[3] == 255 { 0 } else { q[3] }, 255 - q[0], if q[2] > 64 { ((u32::from(q[2]) - 65) * 255 / 190) as u8 } else { 0 }]);
    if k.write(&p, &format!("{bed}_mers")) == 0 { return 0; }
    let set = json!({ "format_version": "1.21.30", "minecraft:texture_set": { "color": own, "metalness_emissive_roughness_subsurface": format!("{own}_mers") } });
    usize::from(std::fs::write(k.out.join("textures").join(format!("{bed}.texture_set.json")), set.to_string()).is_ok())
}
#[derive(Debug, Clone, PartialEq)]
pub struct Done {
    /// pictures of the Java pack that came along, and how many it has for blocks, items and creatures
    pub taken: usize,
    pub all: usize,
    pub name: String,
    /// what else came along: what it is, and how many
    pub more: Vec<(&'static str, usize)>,
}
/// writes the new pack into `out`. tell: how far it is, 0 to 100
pub fn convert(at: &Path, out: &Path, name: &str, game: Option<&Path>, tell: &(dyn Fn(usize) + Sync)) -> Answer<Done> {
    let (format, words, over) = about(at);
    let mut files = HashMap::new();
    for base in std::iter::once(at.to_path_buf()).chain(over.iter().map(|o| at.join(o))) {
        let t = base.join("assets/minecraft/textures");
        walk(&t, &t, &mut files, 0);
    }
    let src = more::Src { bases: std::iter::once(at.to_path_buf()).chain(over.iter().map(|o| at.join(o))).collect(), used: Mutex::default() };
    let cut = out.with_file_name("cut");
    if !at.join("assets/minecraft/textures").is_dir() && ["terrain.png", "gui/items.png", "textures"].iter().any(|n| at.join(n).exists()) { more::old(at, &mut files, &cut); }
    if format > 3 { more::models(&src, &mut files); }
    let mut left: HashMap<PathBuf, String> = files.iter().filter(|(f, _)| ["block/", "item/", "entity/", "blocks/", "items/"].iter().any(|p| f.starts_with(p)) && !f.ends_with(".mcmeta") && !f.ends_with("_s") && !f.ends_with("_n") && !f.ends_with("_e")).map(|(f, p)| (p.clone(), f.clone())).collect();
    let all = left.len();
    let (k, t) = (Pack { files, out: out.to_path_buf(), format, used: Mutex::default(), books: Mutex::default() }, table());
    // (every line whose picture is there, and then what has to be put together; the two long ones in the middle)
    let todo: Vec<(u8, &str, PathBuf, &Vec<&str>)> = t.lines.iter().filter_map(|(kind, java, bed)| {
        if java.ends_with("_tame") || java.starts_with("leather_") { return None; }
        let full = match kind { b'b' => format!("block/{java}"), b'i' => format!("item/{java}"), b'e' => format!("entity/{java}"), _ => java.to_string() };
        k.files.get(&full).map(|f| (*kind, *java, f.clone(), bed))
    }).collect();
    let (next, done, count, steps) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0), todo.len() + SPECIAL.len() * 8 + 8);
    let hands = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 6);
    std::thread::scope(|s| {
        for _ in 0..hands {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let (n, weight) = if let Some((kind, java, file, bed)) = todo.get(i) { (one(&k, &t, *kind, java, file, bed), 1) } else if let Some(f) = SPECIAL.get(i - todo.len()) { (f(&k), 8) } else if i == todo.len() + SPECIAL.len() { (potions(&k), 8) } else { break };
                count.fetch_add(n, Ordering::Relaxed);
                tell((done.fetch_add(weight, Ordering::Relaxed) + weight) * 100 / steps.max(1));
            });
        }
    });
    let bad = |_| "I couldn't write the new pack.".to_string();
    // (everything beyond the pictures with a place of their own)
    let to: HashMap<&str, &Vec<&str>> = t.lines.iter().filter(|l| l.0 == b'b').map(|l| (l.1, &l.2)).collect();
    let things: HashMap<&str, &Vec<&str>> = t.lines.iter().filter(|l| l.0 == b'i').map(|l| (l.1, &l.2)).collect();
    let place = |map: &HashMap<&str, &Vec<&str>>, home: &str, n: &str| -> Vec<String> { map.get(n).map_or_else(Vec::new, |b| if b.is_empty() { vec![format!("{home}/{n}")] } else { b.iter().map(|b| b.strip_prefix('/').map_or_else(|| format!("{home}/{b}"), String::from)).collect() }) };
    let extra: Vec<(&'static str, usize)> = std::thread::scope(|s| {
        let (k, src, to, things, place) = (&k, &src, &to, &things, &place);
        let jobs: Vec<(&'static str, std::thread::ScopedJoinHandle<usize>)> = vec![
            ("sounds", s.spawn(move || more::sounds(src, out))), ("texts", s.spawn(move || more::words(src, out))), ("sky pictures", s.spawn(move || more::sky(src, out))), ("menu pictures", s.spawn(move || more::menus(&k.files, out))), ("particles", s.spawn(move || more::particles(&k.files, out, game))),
            ("blocks with several looks", s.spawn(move || more::variations(src, &k.files, out, &|n| place(to, "blocks", n)))), ("items with a shape", s.spawn(move || more::shapes(src, &k.files, out, &|n| place(things, "items", n)))),
        ];
        // (a part that fails takes nothing else with it)
        jobs.into_iter().map(|(n, j)| (n, j.join().unwrap_or(0))).filter(|x| x.1 > 0).collect()
    });
    let _ = std::fs::remove_dir_all(&cut);
    if count.load(Ordering::Relaxed) == 0 && extra.is_empty() {
        return Err("I found nothing in this Java pack that Bedrock can use.".into());
    }
    let mut books = k.books.into_inner().unwrap_or_default();
    books.sort_by(|a, b| a.0.cmp(&b.0));
    if !books.is_empty() {
        let _ = std::fs::create_dir_all(out.join("textures"));
        std::fs::write(out.join("textures/flipbook_textures.json"), serde_json::to_string_pretty(&books.into_iter().map(|b| b.1).collect::<Vec<_>>()).unwrap_or_default()).map_err(bad)?;
    }
    if let Some(p) = Pic::read(&at.join("pack.png")) { let _ = p.write(&out.join("pack_icon.png")); }
    if let Some(f) = files_font(at).filter(|f| crate::shaders::size_of(f).is_some_and(|(w, h)| w == h && w % 128 == 0)) { let _ = std::fs::create_dir_all(out.join("font")).and_then(|_| std::fs::copy(f, out.join("font/default8.png"))); }
    k.used.into_inner().unwrap_or_default().iter().chain(src.used.lock().map(|u| u.clone()).unwrap_or_default().iter()).for_each(|f| { left.remove(f); });
    // (a picture with a name only this pack knows belongs to a shape or a rule of its own: nobody would miss it, so it is not counted)
    let ours: HashSet<&str> = t.lines.iter().map(|l| l.1).chain(more::facts("p").flat_map(|p| p.1.split(',')).map(|p| p.split_once('/').map_or(p, |x| x.1))).collect();
    let taken = all - left.len();
    left.retain(|_, n| n.split_once('/').is_some_and(|x| ours.contains(x.1)));
    let all = taken + left.len();
    let mut left: Vec<String> = left.into_values().collect();
    left.sort();
    left.truncate(500);
    let (id, module) = (number(name, 1), number(name, 2));
    let about = if words.is_empty() { "A Java texture pack, made ready for Bedrock by HaveN Launcher.".to_string() } else { format!("{words}\nFrom a Java texture pack, made ready for Bedrock by HaveN Launcher.") };
    // (it says that it gets along with vibrant visuals: else Minecraft would take them away, and every shader pack with them)
    let m = json!({ "format_version": 2, "header": { "name": name, "description": about, "uuid": id, "version": [1, 0, 0], "min_engine_version": [1, 21, 0] }, "modules": [{ "type": "resources", "uuid": module, "version": [1, 0, 0] }], "capabilities": ["pbr"], "metadata": { "generated_with": { "haven_launcher": [env!("CARGO_PKG_VERSION")] } } });
    std::fs::write(out.join("manifest.json"), serde_json::to_string_pretty(&m).unwrap_or_default()).map_err(bad)?;
    std::fs::write(out.join(NOTE), json!({ "taken": taken, "all": all, "format": format, "left": left, "more": extra }).to_string()).map_err(bad)?;
    tell(100);
    Ok(Done { taken, all, name: name.to_string(), more: extra })
}
fn files_font(at: &Path) -> Option<PathBuf> {
    Some(at.join("assets/minecraft/textures/font/ascii.png")).filter(|f| f.is_file())
}
/// one line of the table
fn one(k: &Pack, t: &Table, kind: u8, java: &str, file: &Path, bed: &[&str]) -> usize {
    let home = match kind { b'b' => "blocks/", b'i' => "items/", b'e' => "entity/", _ => "" };
    let same = [java];
    let names: Vec<String> = (if bed.is_empty() { &same[..] } else { bed }).iter().map(|b| b.strip_prefix('/').map_or_else(|| format!("{home}{b}"), String::from)).collect();
    if kind == b'b' || java.starts_with("blocks/") {
        let full = if kind == b'b' { format!("block/{java}") } else { java.to_string() };
        return block(k, t, &full, file, &names.iter().map(String::as_str).collect::<Vec<_>>());
    }
    if kind == b'e' {
        return names.iter().map(|b| {
            // ("cow/cow_v2:64x64": how big the sheet is there)
            let Some((b, (w, h))) = b.split_once(':').and_then(|(b, s)| { let (w, h) = s.split_once('x')?; Some((b, (w.parse::<usize>().ok()?, h.parse::<usize>().ok()?))) }) else { return k.copy(file, b) };
            match crate::shaders::size_of(file) { Some((a, c)) if a as usize * h == c as usize * w => k.copy(file, b), _ => Pic::read(file).and_then(|p| fitted(&p, w, h)).map_or(0, |p| { if let Ok(mut u) = k.used.lock() { u.insert(file.to_path_buf()); } k.write(&p, b) }) }
        }).sum();
    }
    // (what one holds does not move in Bedrock: the first picture)
    let full = if kind == b'i' { format!("item/{java}") } else { java.to_string() };
    let m = if kind == b'i' || java.starts_with("items/") { crate::shaders::size_of(file).and_then(|(w, h)| moves(k.note(&full).as_ref(), w as usize, h as usize)) } else { None };
    names.iter().map(|b| match &m { Some(m) => k.pic(&[&full]).map_or(0, |p| k.write(&p.first(m.steps), b)), None => k.copy(file, b) }).sum()
}
/// always the same number for the same name: the pack brought once more goes over its old self
fn number(name: &str, turn: u64) -> String {
    let mut h = [0xcbf29ce484222325u64 ^ turn.wrapping_mul(0x9e3779b97f4a7c15), 0x84222325cbf29ce4 ^ turn];
    for b in format!("haven java {name}").bytes() {
        h[0] = (h[0] ^ u64::from(b)).wrapping_mul(0x100000001b3);
        h[1] = (h[1] ^ h[0].rotate_left(29)).wrapping_mul(0x100000001b3);
    }
    let (a, b) = (h[0], h[1]);
    format!("{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}", a >> 32, a >> 16 & 0xffff, a & 0xfff, 0x8000 | (b >> 48 & 0x3fff), b & 0xffff_ffff_ffff)
}
/// a file with a Java pack in it: opened, made new and put where the game's packs are. The name of its folder
pub fn bring(place: &Path, file: &Path, kept: &Path, game: Option<&Path>, tell: &(dyn Fn(usize) + Sync)) -> Answer<(String, Done)> {
    let stage = dev::stage(kept);
    let done = (|| {
        let (from, to) = (stage.join("java"), stage.join("new"));
        if !file.is_dir() { dev::unpack(file, &from)?; }
        let from = if file.is_dir() { file.to_path_buf() } else { from };
        // (some come as a zip in a zip, with a note how to use them beside it)
        let at = top(&from, 2).or_else(|| {
            let mut all = vec![];
            list(&from, &from, &mut all, 0);
            all.iter().filter(|n| n.to_lowercase().ends_with(".zip")).take(4).enumerate().find_map(|(k, n)| { let to = stage.join(format!("inner{k}")); dev::unpack(&from.join(n), &to).ok()?; top(&to, 2) })
        }).ok_or(NONE)?;
        let name = title(file);
        std::fs::create_dir_all(&to).map_err(|_| "I couldn't make a folder.".to_string())?;
        let done = convert(&at, &to, &name, game, tell)?;
        let home = place.join("resource_packs");
        std::fs::create_dir_all(&home).map_err(|_| "I couldn't write into com.mojang.".to_string())?;
        let m = dev::manifest(&to).ok_or("I couldn't write the new pack.")?;
        let short: String = name.chars().take(28).collect();
        let at = dev::settle(&home, &to, short.trim(), &m, kept)?;
        Ok((at.file_name().unwrap_or_default().to_string_lossy().into_owned(), done))
    })();
    let _ = std::fs::remove_dir_all(&stage);
    done
}
/// what the pack is called: its file, without the signs people put into names of files
fn title(file: &Path) -> String {
    let s = dev::clean(&file.file_stem().unwrap_or_default().to_string_lossy().replace(['_', '+'], " "));
    let s = s.split_whitespace().filter(|w| !w.chars().all(|c| matches!(c, '!' | '-' | '.'))).collect::<Vec<_>>().join(" ");
    if s.is_empty() { "Java pack".into() } else { s.chars().take(48).collect::<String>().trim().to_string() }
}
/// what its note says, for the list of packs: how many pictures came along, of how many
pub fn note(pack: &Path) -> Option<(u64, u64)> {
    let n: Value = safe::read(&pack.join(NOTE))?;
    Some((n["taken"].as_u64()?, n["all"].as_u64()?))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    struct Room(PathBuf);
    impl Room {
        fn new(name: &str) -> Room {
            let p = std::env::temp_dir().join(format!("haven-java-{name}-{}", std::process::id()));
            for f in ["pack/assets/minecraft/textures", "mojang", "kept", "out"] { std::fs::create_dir_all(p.join(f)).unwrap(); }
            std::fs::write(p.join("pack/pack.mcmeta"), "\u{feff}{ \"pack\": { \"pack_format\": 46, \"description\": [\"\", { \"text\": \"§6Sunny \", \"bold\": true }, { \"text\": \"stones\" }] } }").unwrap();
            Room(p)
        }
        /// a picture of ours: every dot knows where it is
        fn draw(&self, name: &str, w: usize, h: usize, f: impl Fn(usize, usize) -> [u8; 4]) -> Pic {
            let p = Pic { w, h, px: (0..w * h).map(|k| f(k % w, k / w)).collect() };
            p.write(&self.0.join("pack/assets/minecraft/textures").join(format!("{name}.png"))).unwrap();
            p
        }
        fn plain(&self, name: &str, w: usize, h: usize) -> Pic { self.draw(name, w, h, |x, y| [(x * 7) as u8, (y * 5) as u8, 90, 255]) }
        fn note(&self, name: &str, text: &str) { std::fs::write(self.0.join("pack/assets/minecraft/textures").join(format!("{name}.png.mcmeta")), text).unwrap(); }
        fn go(&self) -> Done { convert(&self.0.join("pack"), &self.0.join("out"), "Sunny stones", None, &|_| {}).unwrap() }
        fn new_(&self, bed: &str) -> Option<Pic> { Pic::read(&self.0.join("out/textures").join(format!("{bed}.png"))) }
    }
    impl Drop for Room { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

    #[test]
    fn the_table_is_whole() {
        let t = table();
        let mut seen = HashSet::new();
        assert!(t.lines.len() > 3000 && t.tiles.len() > 300 && t.lively.len() > 40);
        for (k, j, bed) in &t.lines {
            assert!(b"bieo".contains(k) && !j.is_empty() && seen.insert((*k, *j)), "{j}");
            assert!(bed.iter().all(|b| !b.contains("..") && !b.ends_with(".png")), "{j}");
        }
        let to = |k: u8, j: &str| t.lines.iter().find(|l| l.0 == k && l.1 == j).map(|l| l.2.clone());
        assert_eq!((to(b'b', "oak_planks"), to(b'b', "light_gray_wool"), to(b'i', "golden_sword"), to(b'i', "cod")), (Some(vec!["planks_oak"]), Some(vec!["wool_colored_silver"]), Some(vec!["gold_sword"]), Some(vec!["fish_raw"])));
        assert_eq!((to(b'b', "stone"), to(b'b', "wheat_stage7"), to(b'o', "gui/sprites/hud/heart/full")), (Some(vec![]), Some(vec!["wheat_stage_7"]), Some(vec!["ui/heart"])));
    }
    #[test]
    fn a_note_beside_a_picture_tells_how_it_moves() {
        let note = |t: &str| serde_json::from_str::<Value>(t).unwrap();
        assert_eq!(moves(None, 16, 16), None);
        assert_eq!(moves(None, 16, 20), None, "not a strip");
        assert_eq!(moves(Some(&note(r#"{"animation":{"frametime":4,"interpolate":true}}"#)), 16, 64), Some(Moves { steps: 4, order: vec![], ticks: 4, soft: true }));
        // (steps of 2, 6 and 2 ticks: the middle one stands three times)
        assert_eq!(moves(Some(&note(r#"{"animation":{"frametime":2,"frames":[0,{"index":2,"time":6},1,9]}}"#)), 32, 96), Some(Moves { steps: 3, order: vec![0, 2, 2, 2, 1], ticks: 2, soft: false }));
        assert_eq!(moves(Some(&note(r#"{"animation":{"width":16,"height":8}}"#)), 32, 64).map(|m| m.steps), Some(4), "one that is wider than high");
    }
    #[test]
    fn a_sheet_is_made_longer_or_shorter_from_its_corner() {
        let p = |w, h| Pic { w, h, px: (0..w * h).map(|k| [(k % w) as u8, (k / w) as u8, 0, 255]).collect() };
        assert_eq!(fitted(&p(64, 64), 64, 32).map(|p| (p.w, p.h, p.at(5, 31))), Some((64, 32, [5, 31, 0, 255])));
        assert_eq!(fitted(&p(128, 64), 64, 64).map(|p| (p.w, p.h, p.at(100, 60), p.at(3, 70))), Some((128, 128, [100, 60, 0, 255], [0; 4])));
        assert_eq!(fitted(&p(48, 32), 64, 32).map(|p| (p.w, p.h, p.at(47, 9), p.at(50, 9))), Some((64, 32, [47, 9, 0, 255], [0; 4])));
        assert_eq!(fitted(&p(50, 40), 64, 32), None);
    }
    #[test]
    fn a_chest_is_turned_round_face_by_face() {
        // (each dot carries its place: so it can be said where it went)
        let p = Pic { w: 64, h: 64, px: (0..4096).map(|k| [(k % 64) as u8, (k / 64) as u8, 1, 255]).collect() };
        let c = chest(&p, None).unwrap();
        // the lid's front: the new one stands at 42, 14 and on its head; its upper left dot comes from that one's lower right
        assert_eq!((c.at(14, 14), c.at(27, 18)), ([55, 18, 1, 255], [42, 14, 1, 255]));
        // the lid seen from above: at 28 there, at 14 here, only upside down
        assert_eq!((c.at(14, 0), c.at(27, 13)), ([28, 13, 1, 255], [41, 0, 1, 255]));
        // the body's left side
        assert_eq!((c.at(0, 33), c.at(13, 42)), ([13, 42, 1, 255], [0, 33, 1, 255]));
        let big = Pic { w: 128, h: 128, px: (0..128 * 128).map(|k| p.at(k % 128 / 2, k / 128 / 2)).collect() };
        assert_eq!(chest(&big, None).unwrap().at(28, 28), c.at(14, 14), "a finer one the same way");
        // a double one: the right half is the left part of the front, and seen from behind the other way round
        let (r, l) = (p.clone().each(|_, _, q| [q[0], q[1], 7, 255]), p.each(|_, _, q| [q[0], q[1], 8, 255]));
        let d = chest(&r, Some(&l)).unwrap();
        assert_eq!((d.w, d.h), (128, 64));
        assert_eq!((d.at(14, 14)[2], d.at(28, 14)[2], d.at(29, 14)[2], d.at(43, 14)[2]), (7, 7, 8, 8), "front");
        assert_eq!((d.at(58, 14)[2], d.at(73, 14)[2]), (8, 7), "behind");
        assert_eq!((d.at(0, 14)[2], d.at(44, 14)[2], d.at(14, 0)[2], d.at(43, 0)[2], d.at(44, 0)[2]), (7, 8, 7, 8, 7), "sides, and from above");
        assert!(chest(&Pic::new(60, 60), None).is_none());
    }
    #[test]
    fn a_whole_pack_becomes_one_of_bedrock() {
        let r = Room::new("whole");
        r.plain("block/oak_log", 16, 16);
        r.plain("block/blue_wool", 32, 32);
        r.plain("block/potatoes_stage3", 16, 16);
        r.plain("block/warped_door_bottom", 16, 16);
        r.draw("block/oak_leaves", 16, 16, |x, _| if x < 4 { [0; 4] } else { [200, 200, 200, 255] });
        r.draw("block/grass_block_side", 16, 16, |_, y| if y < 4 { [90, 180, 60, 255] } else { [120, 80, 50, 255] });
        r.draw("block/grass_block_side_overlay", 16, 16, |_, y| if y < 4 { [150, 150, 150, 255] } else { [0; 4] });
        r.draw("block/grass_block_top", 16, 16, |_, _| [200, 200, 200, 255]);
        r.plain("block/diamond_ore", 16, 48);
        r.note("block/diamond_ore", r#"{"animation":{"frametime":3}}"#);
        r.plain("block/lava_still", 16, 16);
        r.draw("block/gold_block_s", 16, 16, |_, _| [200, 240, 0, 100]);
        r.plain("block/gold_block", 16, 16);
        r.plain("item/golden_apple", 16, 32);
        r.note("item/golden_apple", r#"{"animation":{}}"#);
        r.plain("item/diamond_sword", 16, 16);
        for k in 0..64 { r.draw(&format!("item/clock_{k:02}"), 16, 16, |_, _| [k, 0, 0, 255]); }
        r.draw("item/leather_boots", 16, 16, |_, _| [200, 200, 200, 255]);
        r.draw("item/leather_boots_overlay", 16, 16, |x, _| if x == 0 { [9, 8, 7, 255] } else { [0; 4] });
        r.plain("entity/zombie/zombie", 64, 64);
        r.plain("entity/cow/cow", 64, 32);
        r.draw("entity/wolf/wolf_tame", 64, 32, |_, _| [180, 170, 160, 255]);
        r.draw("entity/wolf/wolf_collar", 64, 32, |x, _| if x == 5 { [220, 220, 220, 255] } else { [0; 4] });
        r.draw("entity/sheep/sheep", 64, 32, |x, _| if x < 9 { [230, 230, 228, 255] } else { [140, 110, 80, 255] });
        r.draw("entity/sheep/sheep_wool", 64, 32, |_, _| [250, 250, 250, 255]);
        r.draw("entity/enderman/enderman", 64, 32, |_, _| [10, 10, 10, 255]);
        r.draw("entity/enderman/enderman_eyes", 64, 32, |x, y| if (x, y) == (9, 12) { [224, 121, 250, 255] } else { [0; 4] });
        r.draw("gui/sprites/hud/hotbar", 182, 22, |x, _| [x as u8, 0, 0, 255]);
        r.plain("gui/sprites/hud/heart/full", 9, 9);
        r.plain("entity/fox/fox", 48, 32);
        for (n, w, h) in [("zombie/drowned", 64, 64), ("zombie/drowned_outer_layer", 64, 64), ("dolphin", 64, 64), ("slime/magmacube", 64, 32), ("iron_golem/iron_golem_crackiness_high", 128, 128), ("enderdragon/dragon_fireball", 16, 16)] { r.plain(&format!("entity/{n}"), w, h); }
        r.plain("something/of/its/own", 16, 16);
        let done = r.go();
        assert_eq!((done.taken, done.all, done.name.as_str()), (94, 94, "Sunny stones"), "every one of them, the glowing one not counted");
        // the same picture under its other name
        for (bed, w) in [("blocks/log_oak", 16), ("blocks/wool_colored_blue", 32), ("blocks/potatoes_stage_3", 16), ("blocks/huge_fungus/warped_door_lower", 16), ("items/diamond_sword", 16), ("ui/heart", 9)] { assert_eq!(r.new_(bed).map(|p| p.w), Some(w), "{bed}"); }
        // leaves: green in the hand, and one without holes
        assert_eq!((r.new_("blocks/leaves_oak").unwrap().at(0, 0)[3], r.new_("blocks/leaves_oak_carried").unwrap().at(9, 9), r.new_("blocks/leaves_oak_opaque").unwrap().at(0, 0)[3]), (0, [53, 139, 13, 255], 255));
        // grass: seen-through where no tint goes
        let g = r.new_("blocks/grass_side").unwrap();
        assert_eq!((g.at(3, 1), g.at(3, 9)), ([150, 150, 150, 255], [120, 80, 50, 0]));
        assert!(r.new_("blocks/grass_side_carried").is_some() && r.new_("blocks/grass_carried").unwrap().at(0, 0)[1] > 150);
        // what moves is in the one list, and lava that stands still says so
        let books: Vec<Value> = serde_json::from_slice(&std::fs::read(r.0.join("out/textures/flipbook_textures.json")).unwrap()).unwrap();
        let of = |tile: &str| books.iter().find(|b| b["atlas_tile"] == tile).cloned().unwrap_or(Value::Null);
        assert_eq!((of("diamond_ore")["flipbook_texture"].as_str(), of("diamond_ore")["ticks_per_frame"].as_u64()), (Some("textures/blocks/diamond_ore"), Some(3)));
        assert!(books.iter().any(|b| b["flipbook_texture"] == "textures/blocks/lava_still" && b["frames"] == json!([0])), "{books:?}");
        // gold shines: metal, glows a little, hardly rough
        assert_eq!(r.new_("blocks/gold_block_mers").unwrap().at(0, 0), [255, 100, 55, 0]);
        assert_eq!(dev::json_of(&r.0.join("out/textures/blocks/gold_block.texture_set.json")).unwrap()["minecraft:texture_set"]["color"], "gold_block");
        // items do not move
        assert_eq!(r.new_("items/apple_golden").map(|p| (p.w, p.h)), Some((16, 16)));
        let c = r.new_("items/watch_atlas").unwrap();
        assert_eq!((c.w, c.h, c.at(0, 63 * 16)[0], r.new_("items/clock_item").unwrap().at(0, 0)[0]), (16, 1024, 63, 0));
        let b = r.new_("items/leather_boots").unwrap();
        assert_eq!((b.at(0, 0), b.at(5, 5)), ([9, 8, 7, 3], [200, 200, 200, 255]));
        // creatures
        assert_eq!(r.new_("entity/zombie/zombie").map(|p| (p.w, p.h)), Some((64, 32)));
        assert_eq!((r.new_("entity/cow/cow").map(|p| p.h), r.new_("entity/cow/cow_v2").map(|p| p.h)), (Some(32), Some(64)));
        let w = r.new_("entity/wolf/wolf_tame").unwrap();
        assert_eq!((w.at(5, 5)[3], w.at(6, 6)[3]), (255, 4));
        let s = r.new_("entity/sheep/sheep").unwrap();
        assert_eq!((s.h, s.at(0, 0)[3], s.at(20, 5)[3], s.at(20, 40)), (64, 255, 3, [250, 250, 250, 255]));
        assert_eq!(r.new_("entity/enderman/enderman").unwrap().at(9, 12), [224, 121, 250, 3]);
        assert_eq!((r.new_("ui/hotbar_start_cap").map(|p| p.w), r.new_("ui/hotbar_3").unwrap().at(0, 0)[0], r.new_("ui/hotbar_end_cap").unwrap().at(0, 0)[0]), (Some(1), 61, 181));
        assert_eq!(r.new_("entity/fox/fox").map(|p| (p.w, p.h, p.at(0, 0))), Some((64, 32, [56, 5, 90, 255])), "an ear");
        assert_eq!(r.new_("entity/fox/fox").unwrap().at(10, 10), [77, 75, 90, 255], "and the head");
        // (each dot tells where it was: x times 7, y times 5)
        let (d, f, m) = (r.new_("entity/zombie/drowned").unwrap(), r.new_("entity/dolphin").unwrap(), r.new_("entity/slime/magmacube_v2").unwrap());
        assert_eq!([d.at(16, 16), d.at(0, 16), d.at(16, 48), d.at(32, 0), d.at(48, 48)].map(|q| [q[0], q[1]]), [[112, 80], [24, 80], [0, 80], [0, 0], [24, 80]], "the drowned: body, arm, leg, hood, sleeve");
        assert_eq!([f.at(20, 20), f.at(5, 40), f.at(44, 0), f.at(3, 3)].map(|q| [q[0], q[1]]), [[38, 35], [35, 130], [80, 135], [21, 15]], "the dolphin: body, tail, fin, head");
        assert_eq!((m.h, [m.at(0, 9), m.at(32, 0), m.at(24, 40)].map(|q| [q[0], q[1]])), (64, [[0, 5], [0, 20], [0, 80]]), "the magma cube: second slice, fifth slice, inside");
        assert_eq!((r.new_("entity/iron_golem/cracked_high").map(|p| p.w), r.new_("items/dragon_fireball").map(|p| p.w)), (Some(128), Some(16)));
        // and the pack itself: ours, whole, and it gets along with vibrant visuals
        let m = dev::manifest(&r.0.join("out")).unwrap();
        assert!(dev::kind(&m) == Some("rp") && crate::shaders::lets_light(&m) && m["header"]["description"].as_str().unwrap().starts_with("Sunny stones"), "{m}");
        assert_eq!((note(&r.0.join("out")), m["header"]["uuid"].as_str().map(str::len)), (Some((done.taken as u64, done.all as u64)), Some(36)));
        assert_eq!(crate::shaders::what(&r.0.join("out"), &m), "java");
    }
    #[test]
    fn old_packs_and_their_big_sheets() {
        let r = Room::new("old");
        std::fs::write(r.0.join("pack/pack.mcmeta"), r#"{"pack":{"pack_format":1,"description":"x"}}"#).unwrap();
        r.plain("blocks/planks_oak", 16, 16);
        r.plain("blocks/wheat_stage_7", 16, 16);
        r.plain("items/apple_golden", 16, 16);
        r.draw("gui/icons", 256, 256, |x, y| [x as u8, y as u8, 0, 255]);
        r.draw("gui/widgets", 512, 512, |x, y| [(x / 2) as u8, (y / 2) as u8, 0, 255]);
        r.plain("entity/chest/normal", 64, 64);
        r.plain("items/clock", 16, 1024);
        let done = r.go();
        assert!(done.taken >= 4, "{done:?}");
        for b in ["blocks/planks_oak", "blocks/wheat_stage_7", "items/apple_golden", "ui/hotbar_8", "ui/selected_hotbar_slot", "ui/experiencebarfull", "items/watch_atlas"] { assert!(r.new_(b).is_some(), "{b}"); }
        assert_eq!((r.new_("ui/heart").unwrap().at(0, 0), r.new_("ui/hunger_full").unwrap().at(0, 0), r.new_("ui/hotbar_0").unwrap().w), ([52, 0, 0, 255], [52, 27, 0, 255], 40));
        assert_eq!(r.new_("entity/chest/normal").unwrap().at(14, 14), [98, 70, 90, 255], "before 2019 a chest stood as it does here");
    }
    #[test]
    fn a_file_goes_in_by_itself_and_over_its_old_self() {
        let r = Room::new("file");
        r.plain("block/stone", 16, 16);
        let zip = r.0.join("!!Sunny_Stones+16x!!.zip");
        // (zipped with the folder round it, as many are)
        dev::run("/usr/bin/zip", &["-r".as_ref(), "-q".as_ref(), zip.as_os_str(), "pack".as_ref()], Some(&r.0)).unwrap();
        assert_eq!(is_it(&zip), Ok(true));
        let (folder, done) = bring(&r.0.join("mojang"), &zip, &r.0.join("kept"), None, &|_| {}).unwrap();
        assert_eq!((done.taken, done.all, folder.contains("Sunny Stones 16x")), (1, 1, true), "{folder}");
        let (again, _) = bring(&r.0.join("mojang"), &zip, &r.0.join("kept"), None, &|_| {}).unwrap();
        assert_eq!((again, std::fs::read_dir(r.0.join("mojang/resource_packs")).unwrap().count(), std::fs::read_dir(r.0.join("kept")).unwrap().count()), (folder, 1, 1), "the old one is kept");
        // a pack of Bedrock is none, and neither is a shader of Java
        std::fs::create_dir_all(r.0.join("bed/textures/blocks")).unwrap();
        std::fs::write(r.0.join("bed/manifest.json"), "{}").unwrap();
        let bed = r.0.join("bed.zip");
        dev::run("/usr/bin/zip", &["-r".as_ref(), "-q".as_ref(), bed.as_os_str(), ".".as_ref()], Some(&r.0.join("bed"))).unwrap();
        assert!(is_it(&bed) == Ok(false) && bring(&r.0.join("mojang"), &bed, &r.0.join("kept"), None, &|_| {}).is_err());
    }
    #[test]
    fn everything_else_in_a_pack_comes_along_too() {
        let r = Room::new("rest");
        std::fs::write(r.0.join("pack/pack.mcmeta"), r#"{"pack":{"pack_format":46,"description":"x"}}"#).unwrap();
        let a = r.0.join("pack/assets");
        let put = |p: &str, t: &str| { let f = a.join(p); std::fs::create_dir_all(f.parent().unwrap()).unwrap(); std::fs::write(f, t).unwrap(); };
        let json_ = |p: &str| -> Value { serde_json::from_slice(&std::fs::read(r.0.join("out").join(p)).unwrap()).unwrap_or_default() };
        // a block with another picture out of the pack's own folder, one with two looks, and an item as well
        for n in ["../../own/textures/rock", "block/bookshelf", "block/bookshelf1", "../../own/textures/gem", "block/dirt", "../optifine/ctm/dirt/0", "../optifine/ctm/dirt/1"] { r.plain(n, 16, 16); }
        put("minecraft/models/block/stone.json", r#"{"parent":"minecraft:block/cube_all","textures":{"all":"own:rock"}}"#);
        put("minecraft/models/block/bookshelf.json", r##"{"parent":"block/cube_column","textures":{"end":"block/oak_planks","side":"block/bookshelf"}}"##);
        put("minecraft/models/block/bookshelf1.json", r#"{"parent":"block/bookshelf","textures":{"side":"block/bookshelf1"}}"#);
        put("minecraft/blockstates/bookshelf.json", r#"{"variants":{"":[{"model":"block/bookshelf"},{"model":"minecraft:block/bookshelf1"}]}}"#);
        put("minecraft/optifine/ctm/dirt/dirt.properties", "method=random\nmatchTiles=dirt\ntiles=0-1\n");
        put("minecraft/items/diamond.json", r#"{"model":{"type":"minecraft:model","model":"own:gem"}}"#);
        put("own/models/gem.json", r#"{"parent":"item/generated","textures":{"layer0":"own:gem"}}"#);
        // a sword made of boxes
        r.plain("item/blade", 32, 32);
        put("minecraft/models/item/iron_sword.json", r##"{"textures":{"0":"item/blade"},"elements":[{"from":[7,0,7],"to":[9,16,9],"rotation":{"angle":45,"axis":"y","origin":[8,8,8]},"faces":{"north":{"uv":[0,0,2,16],"texture":"#0"},"up":{"uv":[0,0,2,2],"texture":"#0"}}}],"display":{"thirdperson_righthand":{"rotation":[10,20,30]}}}"##);
        // sky, menus, title, sounds and words
        r.plain("../optifine/sky/world0/sky1", 48, 32);
        r.draw("gui/container/inventory", 256, 256, |_, _| [30, 30, 34, 255]);
        r.draw("gui/title/minecraft", 1024, 256, |x, y| if (100..900).contains(&x) && (10..170).contains(&y) { [9, 9, 9, 255] } else { [0; 4] });
        put("minecraft/sounds/mob/cow/say1.ogg", "OggSx"); put("minecraft/sounds/ambient/cave/cave1.ogg", "OggSx"); put("minecraft/sounds/random/pop.ogg", "no sound"); put("own/sounds/moo.ogg", "OggSy");
        put("minecraft/sounds.json", r#"{"entity.cow.ambient":{"replace":true,"sounds":["own:moo",{"name":"mob/cow/say1","volume":0.5}]}}"#);
        put("minecraft/lang/en_us.json", r#"{"item.minecraft.diamond_sword":"Shiny Poker","nothing.like.it":"x"}"#); put("minecraft/texts/splashes.txt", "Hello!\n\nMoo!\n");
        let done = r.go();
        let has = |n: &str| done.more.iter().find(|m| m.0 == n).map(|m| m.1);
        assert_eq!(["sounds", "texts", "sky pictures", "blocks with several looks", "items with a shape"].map(has), [Some(3), Some(3), Some(6), Some(2), Some(1)], "{:?}", done.more);
        assert!(has("menu pictures").is_some_and(|n| n >= 6) && has("particles").is_none(), "{:?}", done.more);
        assert!(r.new_("blocks/stone").is_some() && r.new_("items/diamond").is_some(), "pictures out of the pack's own folder");
        let t = json_("textures/terrain_texture.json");
        assert_eq!(t["texture_data"]["bookshelf"]["textures"][0]["variations"].as_array().map(Vec::len), Some(2), "{t}");
        let g = json_("models/entity/haven_java/iron_sword.geo.json");
        assert_eq!(g["minecraft:geometry"][0]["bones"][3]["cubes"][0]["size"], json!([2.0, 16.0, 2.0]));
        assert_eq!(json_("attachables/haven_java/iron_sword.json")["minecraft:attachable"]["description"]["identifier"], "minecraft:iron_sword");
        assert!(json_("animations/haven_java.json")["animations"]["animation.haven_java.iron_sword.far"]["bones"]["hold_x"]["rotation"][0] == -10.0);
        assert_eq!(r.new_("items/iron_sword").map(|p| (p.w, p.px.iter().filter(|q| q[3] > 0).count() > 100)), Some((64, true)), "its little picture");
        assert_eq!(r.new_("ui/dialog_background_opaque").map(|p| (p.w, p.at(8, 8))), Some((16, [30, 30, 34, 255])));
        assert_eq!(json_("ui/_global_variables.json")["$title_text_color"][0], 0.88, "words that can be read on a dark window");
        assert_eq!(r.new_("ui/title").map(|p| (p.w, p.h)), Some((800, 160)));
        let (s, o) = (json_("sounds/sound_definitions.json"), r.0.join("out/sounds"));
        assert_eq!(s["sound_definitions"]["mob.cow.say"]["sounds"][0]["name"], "sounds/haven_java/own/moo", "{s}");
        assert!(o.join("haven_java/own/moo.ogg").is_file() && o.join("cave/cave1.ogg").is_file() && !o.join("random/pop.ogg").exists(), "only what is a sound, and where Bedrock has it");
        assert_eq!((std::fs::read_to_string(r.0.join("out/texts/en_US.lang")).unwrap(), json_("splashes.json")["splashes"][1].clone()), ("item.diamond_sword.name=Shiny Poker\n".to_string(), json!("Moo!")));
    }
    #[test]
    fn a_pack_from_the_first_days_is_cut_out_of_its_two_sheets() {
        let r = Room::new("first");
        let _ = std::fs::remove_dir_all(r.0.join("pack"));
        let sheet = |p: &str| { let mut o = Pic::new(256, 256); for y in 0..256 { for x in 0..256 { o.px[y * 256 + x] = [(y / 16 * 16 + x / 16) as u8, 7, 7, 255]; } } o.write(&r.0.join("pack").join(p)).unwrap(); };
        sheet("terrain.png"); sheet("gui/items.png");
        std::fs::create_dir_all(r.0.join("pack/mob")).unwrap(); Pic { w: 64, h: 32, px: vec![[1, 2, 3, 255]; 2048] }.write(&r.0.join("pack/mob/cow.png")).unwrap();
        assert!(top(&r.0.join("pack"), 2).is_some() && is_it(&r.0.join("pack")) == Ok(true));
        let d = r.go();
        assert!(d.taken > 200, "{d:?}");
        assert_eq!((r.new_("blocks/stone").unwrap().at(3, 3)[0], r.new_("blocks/obsidian").unwrap().at(3, 3)[0], r.new_("items/diamond_sword").unwrap().at(3, 3)[0], r.new_("entity/cow/cow").unwrap().at(0, 0)), (1, 37, 67, [1, 2, 3, 255]));
    }
    #[test]
    fn what_can_not_work_says_why() {
        assert!(kind(&["META-INF/mods.toml", "assets/mymod/textures/a.png"]).is_err_and(|e| e.starts_with("This is a mod")));
        assert!(kind(&["shaders/final.fsh", "shaders/lib/x.glsl"]).is_err_and(|e| e.starts_with("This is a shader")));
        assert!(kind(&["pack.mcmeta", "data/x/recipe/a.json"]).is_err_and(|e| e.starts_with("This is a data pack")));
        assert_eq!([kind(&["manifest.json", "textures/blocks/a.png"]), kind(&["P/pack.mcmeta", "P/assets/minecraft/sounds/a.ogg"]), kind(&["read me.txt", "Pack 16x.zip"]), kind(&["terrain.png"]), kind(&["a.txt"])], [Ok(false), Ok(true), Ok(true), Ok(true), Ok(false)]);
    }
    #[test]
    fn folders_for_new_versions_go_over_the_rest() {
        let r = Room::new("over");
        std::fs::write(r.0.join("pack/pack.mcmeta"), r#"{"pack":{"pack_format":15,"supported_formats":[15,60],"description":"x"},"overlays":{"entries":[{"formats":[15,20],"directory":"old"},{"formats":{"min_inclusive":46,"max_inclusive":60},"directory":"new"},{"min_format":[46,0],"max_format":60,"formats":[46,60],"directory":"newer"},{"formats":60,"directory":"../x"}]}}"#).unwrap();
        r.draw("block/stone", 16, 16, |_, _| [1, 0, 0, 255]);
        for (d, n) in [("old", 2u8), ("new", 3)] { Pic { w: 16, h: 16, px: vec![[n, 0, 0, 255]; 256] }.write(&r.0.join("pack").join(d).join("assets/minecraft/textures/block/stone.png")).unwrap(); }
        assert_eq!(about(&r.0.join("pack")).2, ["new", "newer"]);
        r.go();
        assert_eq!(r.new_("blocks/stone").unwrap().at(0, 0)[0], 3);
    }
    /// by hand: HAVEN_JAVA=<a .zip> HAVEN_OUT=<a folder> cargo test tries_a_pack -- --ignored --nocapture
    #[test]
    #[ignore]
    fn tries_a_pack_of_ones_own() {
        let (zip, out) = (PathBuf::from(std::env::var("HAVEN_JAVA").unwrap()), PathBuf::from(std::env::var("HAVEN_OUT").unwrap()));
        let since = std::time::Instant::now();
        println!("{:?} in {:?}", bring(&out, &zip, &out.join("kept"), std::env::var("HAVEN_GAME").ok().as_deref().map(Path::new), &|_| {}), since.elapsed());
    }
}
