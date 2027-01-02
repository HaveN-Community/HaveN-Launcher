//! Minecraft's newer menus (Play, Friends, the first page of Settings ...) in the look of HaveN. They are web pages inside the game, and no
//! resource pack can change them. So the launcher makes its own copies of the player's own files, with other colours and our font, and a
//! small script that lets Settings open straight at the pages the HaveN Resource Pack draws. The engine lays them beside the game's files for
//! one start (own.rs, "menus"). The game's folder stays as it is, and nothing of Mojang's comes with this launcher.
//!
//! It goes by the colours' values and not by the names in those files, so it still fits after most updates. Where it does not fit, or a game
//! did not start with it, this Minecraft version keeps its own menus.
//!
//! On the same way goes "Jump back in" (world.js): one more script in those pages, for everybody, also without the pack.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// the HaveN Resource Pack: the menus go with it
pub const PACK: &str = "b7a2c5d0-3e1f-4c68-9a54-0d6e8f21c7b3";
/// goes up when what is made here changes
const ROUND: u64 = 7;
const PAGES: &str = "data/gui/dist/hbui";
const OURS: [(&str, &[u8]); 14] = [
    ("haven.css", include_bytes!("../menus/haven.css")), ("haven.js", include_bytes!("../menus/haven.js")), ("haven.ttf", include_bytes!("../menus/haven.ttf")),
    // the slots of the side: the launcher's own pictures, small
    ("art/h.png", include_bytes!("../menus/art/h.png")), ("art/sky_ship.png", include_bytes!("../menus/art/sky_ship.png")), ("art/portal.png", include_bytes!("../menus/art/portal.png")),
    ("art/global.png", include_bytes!("../menus/art/global.png")), ("art/friends.png", include_bytes!("../menus/art/friends.png")), ("art/chat.png", include_bytes!("../menus/art/chat.png")),
    ("art/clover.png", include_bytes!("../menus/art/clover.png")), ("art/book.png", include_bytes!("../menus/art/book.png")), ("art/gear.png", include_bytes!("../menus/art/gear.png")),
    ("art/bramble.png", include_bytes!("../menus/art/bramble.png")), ("art/clash.png", include_bytes!("../menus/art/clash.png")),
];
/// the launcher's frame round those pages: the side, the window, the pane. It stands in the same file, behind the name of the bar it takes the place of
const FRAME: &str = include_str!("../menus/frame.js");
const LINES: &str = r#"<link href="/hbui/haven/haven.css" rel="stylesheet"><script defer src="/hbui/haven/haven.js"></script>"#;
/// the script that opens the player's world, and the page it stands in. It is written for each start, and says nothing when no world is wanted
const WORLD: &str = "haven/world.js";
const OPENS: &str = r#"<script defer src="/hbui/haven/world.js"></script>"#;
const ONCE: &str = "window.haven_world=";
const FIRST: &str = "index.html";
/// so long after the start a world is still opened by itself
const WHILE: std::time::Duration = std::time::Duration::from_secs(300);
/// the game's letters, and ours before them: signs that ours has not still come from the game's
const LETTERS: [&str; 4] = ["Minecraft Seven v2", "Minecraft Ten v2", "Minecraft Five v2", "Minecraft Five v3"];
/// the game's colours and the launcher's (ui/style.css), from dark to light
const COLOURS: [(u32, u32); 54] = [
    // lines, panels, buttons, the light bar
    (0x1b1b1b, 0x131418), (0x1e1e1f, 0x131418), (0x222324, 0x131418), (0x242425, 0x17181c), (0x262423, 0x17181c), (0x313233, 0x1c1d21), (0x323334, 0x17181c),
    (0x3e3e3f, 0x24262b), (0x464747, 0x24262b), (0x454545, 0x2b2d34), (0x48494a, 0x2b2d34), (0x58585a, 0x3a3e48), (0x5a5b5c, 0x33353c), (0x69696b, 0x454852),
    (0x6d6d6e, 0x454852), (0x6e6f70, 0x5d6070), (0x79797b, 0x565a66), (0x8a8a8b, 0x5d6070), (0x8c8d90, 0x7d818c), (0x9b9b9c, 0x686e7a), (0xb1b2b5, 0xa8acb8),
    (0xc8c9cb, 0xb8b8b8), (0xd0d1d4, 0xc6c6c6), (0xd5d6d8, 0xd8d8d8), (0xd9dadd, 0xdcdcdc), (0xe3e3e5, 0xdcdcdc), (0xe6e8eb, 0xc6c6c6),
    // green, as on the launcher's Play
    (0x112f0b, 0x26361f), (0x1d4d13, 0x335632), (0x2a641c, 0x628f50), (0x345f2b, 0x557f45), (0x3c8527, 0x557f45), (0x4a7142, 0x7fa374), (0x50913d, 0x6f9a5c),
    (0x639d52, 0x97b983), (0x6a9260, 0x86ad72), (0x6cc349, 0x86d858), (0x7fa277, 0xb0cf9d),
    // red, and the realms' violet
    (0xad1d1d, 0x5a2832), (0xb53434, 0x8f4340), (0xbb1313, 0x8f4340), (0xbd4a4a, 0xa8574f), (0xc02d2d, 0xa34e49), (0xca3636, 0x8f4340), (0xcf4a4a, 0xa8574f),
    (0xd36c6c, 0xb86a60), (0xd55e5e, 0xc98070), (0xd98181, 0xd99484), (0x7345e5, 0x664890), (0x5d2cc6, 0x543a78), (0x4a1cac, 0x3c2a66), (0xb62525, 0x8f4340), (0x47a036, 0x6f9a5c),
    (0xf4f6f9, 0xd8d8d8),
];
/// the dark signs that only the bar at the top of the pages has: they become white
const SIGNS: [&str; 1] = ["/navbar-friends-icon-"];
/// the pictures in the game's big one that are frames and buttons. The others are icons and stay
const FRAMES: [&str; 16] = ["pressable", "TextField", "listItem", "tabBar", "detailed-card", "bubble", "callout", "filterBar", "switch", "slider", "scroll", "checkbox", "radio", "toggle", "Pressable", "dropdown"];

fn table() -> HashMap<u32, u32> {
    COLOURS.into_iter().collect()
}
/// how the bar at the top of every page and what is in it are called in the styles. mark: the small red one of the party's messages
#[derive(Debug, PartialEq)]
struct Bar {
    top: String,
    line: String,
    icon: String,
    arrow: Option<String>,
    mark: Option<String>,
}
impl Bar {
    /// for the frame: which bar it takes the place of
    fn names(&self) -> String {
        format!("\nwindow.haven_bar={};\n{FRAME}", json!({ "top": self.top }))
    }
    /// In the launcher's window there is no bar: only the title, dark on its light ground, and whatever else a page has up there. On a page the frame does not fit
    /// it is as over the pack's own pages: black, white signs and words, and a line in the brand's light blue
    fn style(&self) -> String {
        let Bar { top, line, icon, .. } = self;
        let mut all = format!(".{top}{{background-color:#0b0c12!important}}\n.{top} *{{color:#ffffff!important;background-color:transparent!important;filter:none!important}}\n.{top} .{icon}{{background-color:#ffffff!important}}\n.{top} .{line}{{background-color:#8fcdf5!important;height:0.2rem!important}}\n");
        if let Some(arrow) = &self.arrow {
            all.push_str(&format!(".{top} .{arrow}{{filter:invert(1)!important}}\n")); // (it is dark, and elsewhere it stands on light buttons)
        }
        if let Some(mark) = &self.mark {
            all.push_str(&format!(".{top} .{mark}{{background-color:#ff8080!important;border-color:#131418!important}}\n"));
        }
        let w = format!(".haven-window .{top}");
        all.push_str(&format!("{w}{{background-color:transparent!important;position:relative!important;flex:0 0 5.6rem;height:5.6rem!important}}\n{w} *{{color:#404040!important}}\n{w} .{icon}{{background-color:#404040!important}}\n{w} img{{filter:brightness(0.27)!important}}\n"));
        all
    }
}
/// The pages' own program holds the same colours once more, in quotes, in one list. Nothing else of it is touched.
/// It also says how the bar at the top is called
fn code(text: &str, table: &HashMap<u32, u32>) -> (String, usize, Option<Bar>) {
    let (mut out, mut rest, mut n) = (String::with_capacity(text.len() + 64), text, 0);
    while let Some(at) = rest.find("\"#") {
        let (before, after) = rest.split_at(at + 2);
        out.push_str(before);
        let ours = after.get(..7).and_then(|c| c.strip_suffix('"')).filter(|c| c.bytes().all(|b| b.is_ascii_hexdigit())).and_then(|c| table.get(&u32::from_str_radix(c, 16).ok()?));
        rest = match ours {
            Some(ours) => { out.push_str(&format!("{ours:06x}")); n += 1; &after[6..] }
            None => after,
        };
    }
    out.push_str(rest);
    const BAR: &str = "=\"neutral20\",showDropShadow:";
    let names = out.find(BAR).filter(|_| out.matches(BAR).count() == 1).and_then(|at| {
        let is = |s: &str, i: usize| { let n = s.get(i..i + 20)?; (n.bytes().all(|b| b.is_ascii_hexdigit()) && s[i + 20..].starts_with('"')).then(|| (n.to_string(), i + 21)) };
        let name = |s: &str| s.find("()(\"").and_then(|i| is(s, i + 4));
        let (bar, i) = name(&out[at..])?;
        let icon = &out[..out.find(",WebkitMaskImage:")?];
        // (these two are only a sign each: without them the rest is right all the same)
        let after = |s: &str| (0..s.len().min(4000)).find_map(|i| s.get(i..i + 1).filter(|c| *c == "\"").and_then(|_| is(s, i + 1)));
        let arrow = out.find("/arrowBack-").and_then(|at| after(&out[at..])).map(|(n, _)| n);
        let mark = out.find("=\"destructiveTint\"").and_then(|at| out[..at].rfind("\";function ").filter(|end| at - end < 60)).and_then(|end| is(&out, end.checked_sub(20)?)).map(|(n, _)| n);
        Some(Bar { top: bar, line: name(&out[at + i..])?.0, icon: is(icon, icon.rfind("(\"")? + 2)?.0, arrow, mark })
    });
    (out, n, names)
}
/// The newer pages work out their size in one place. There it becomes three quarters, as the pack draws its own menus (own.py, SMALL): else a page is a third bigger than the main menu
/// it was opened from, and our wide letters run out of its boxes. In whole dots, so the letters stay sharp. Where that place is written in another way the pages keep their size
fn smaller(text: &str) -> Option<String> {
    let about = text.find("{children:e,guiScaleBase:").or_else(|| text.find(",guiScaleBase:"))?;
    let (rest, mut found) = (&text[about..], None);
    for (end, _) in rest.match_indices("?1:0),[],[") {
        let start = rest[..end].rfind("=>(null!=")? + 2;
        if end - start < 60 { found = Some((about + start, about + end + 5)); break }
    }
    let (from, to) = found?;
    let size = &text[from..to];
    let fine = size.len() < 60 && size.bytes().all(|b| b.is_ascii_alphanumeric() || b"(!=?:+)_$".contains(&b));
    fine.then(|| format!("{}Math.max(1,Math.round(({size})*.75)){}", &text[..from], &text[to..]))
}
/// a style file in our colours and letters, and how many places changed
fn style(text: &str, table: &HashMap<u32, u32>) -> (String, usize) {
    let (mut out, mut rest, mut n) = (String::with_capacity(text.len() + 4096), text, 0);
    while let Some(at) = rest.find('#') {
        let (before, after) = rest.split_at(at + 1);
        out.push_str(before);
        let long = after.bytes().take_while(u8::is_ascii_alphanumeric).count();
        match u32::from_str_radix(&after[..long], 16).ok().filter(|_| long == 6).and_then(|c| table.get(&c)) {
            Some(ours) => { out.push_str(&format!("{ours:06x}")); n += 1 }
            None => out.push_str(&after[..long]),
        }
        rest = &after[long..];
    }
    out.push_str(rest);
    // (a rule that names its letters. Where the game says which file the letters are in, nothing may change)
    for name in LETTERS {
        let (mut new, mut rest) = (String::with_capacity(out.len() + 4096), out.as_str());
        while let Some(at) = rest.find(name) {
            let (before, after) = rest.split_at(at);
            let quoted = before.ends_with('"');
            let key = before.trim_end_matches('"');
            let word = key.strip_suffix(':').map(|k| &k[k.rfind(|c: char| !c.is_ascii_alphanumeric() && c != '-').map_or(0, |i| i + 1)..]).unwrap_or_default();
            let within = key.rfind('{').map_or("", |i| &key[..i]);
            if (word == "font-family" || word.starts_with("--fonts") || word.ends_with("FontFamily")) && !within.ends_with("@font-face") {
                new.push_str(key);
                new.push_str(if quoted { "HaveN,\"" } else { "HaveN," });
                n += 1;
            } else {
                new.push_str(before);
            }
            new.push_str(name);
            rest = &after[name.len()..];
        }
        new.push_str(rest);
        out = new;
    }
    (out, n)
}
/// the big picture with all the buttons in it, in our colours: only its frames
fn sheet(file: &[u8], frames: &[[usize; 4]], signs: &[[usize; 4]], table: &HashMap<u32, u32>) -> Option<(Vec<u8>, usize)> {
    let mut from = png::Decoder::new(std::io::Cursor::new(file));
    from.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut from = from.read_info().ok()?;
    let mut all = vec![0; from.output_buffer_size()?];
    let is = from.next_frame(&mut all).ok()?;
    if is.color_type != png::ColorType::Rgba || is.width as usize * is.height as usize > 64_000_000 {
        return None;
    }
    let (wide, high, mut n) = (is.width as usize, is.height as usize, 0);
    for [x, y, w, h] in frames {
        for row in *y..(y + h).min(high) {
            for at in *x..(x + w).min(wide) {
                let p = &mut all[(row * wide + at) * 4..][..3];
                if let Some(c) = table.get(&u32::from_be_bytes([0, p[0], p[1], p[2]])) {
                    p.copy_from_slice(&c.to_be_bytes()[1..]);
                    n += 1;
                }
            }
        }
    }
    for [x, y, w, h] in signs {
        for row in *y..(y + h).min(high) {
            for at in *x..(x + w).min(wide) {
                let p = &mut all[(row * wide + at) * 4..][..3];
                if p.iter().all(|c| *c < 0x50) {
                    p.fill(0xff);
                }
            }
        }
    }
    let mut out = Vec::new();
    let mut to = png::Encoder::new(&mut out, is.width, is.height);
    to.set_color(png::ColorType::Rgba);
    to.set_depth(png::BitDepth::Eight);
    let mut to = to.write_header().ok()?;
    to.write_image_data(&all).ok()?;
    to.finish().ok()?;
    Some((out, n))
}

fn names(folder: &Path) -> Vec<String> {
    let mut all: Vec<String> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    all.sort();
    all
}
/// (really on the disk, one after the other: a power cut can't leave an empty page that counts as made)
fn put(file: &Path, what: &[u8]) -> Option<()> {
    crate::safe::write(file, what).ok()
}
/// one of the game's pages with a few lines of ours in its head
fn page(from: &Path, out: &Path, name: &str, lines: &str) -> Option<()> {
    let text = std::fs::read_to_string(from.join(name)).ok()?;
    if text.matches("</head>").count() != 1 || !text.contains("/hbui/") {
        return None;
    }
    put(&out.join(name), text.replace("</head>", &format!("{lines}</head>")).as_bytes())
}
/// The player's own world this start goes to. id: its folder. Minecraft asks before it opens an old world with experiments in it, so the script has to
/// know which version this is: without it every one of those counts as old
fn world(game: &Path, id: Option<&str>, again: Option<&str>) -> Option<String> {
    let fine = |id: &&str| crate::worlds::fine(id);
    let (id, again) = (id.filter(fine), again.filter(fine));
    id.or(again)?;
    let from = game.join(PAGES);
    let program = names(&from).into_iter().find(|n| n.starts_with("index-") && n.ends_with(".js")).and_then(|n| std::fs::read_to_string(from.join(n)).ok()).unwrap_or_default();
    let until = (std::time::SystemTime::now() + WHILE).duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as u64;
    let now = version(&program).unwrap_or([u32::MAX; 4]);
    let (once, again) = (id.map(|id| json!({ "id": id, "until": until, "game": now })), again.map(|id| json!({ "id": id, "game": now })));
    // (a line each: went() takes the first one out)
    Some(format!("{}\nwindow.haven_again={};\n{}", once.map(|o| format!("{ONCE}{o};")).unwrap_or_default(), json!(again), include_str!("../menus/world.js")))
}
fn version(program: &str) -> Option<[u32; 4]> {
    let at = program.find("currentGameVersion:")?;
    let rest = program.get(at..)?.split("(\"").skip(1).take(4).find_map(|s| s.split_once("\")").map(|(v, _)| v).filter(|v| v.len() > 4 && v.bytes().all(|b| b.is_ascii_digit() || b == b'.')))?;
    let all: Vec<u32> = rest.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    Some(std::array::from_fn(|i| all.get(i).copied().unwrap_or(0)))
}
/// The world is open, or the game closed: from now on the pages open none by themselves. Nobody wants back in who just left
pub fn went(place: &Path) {
    let file = place.join(PAGES).join(WORLD);
    if let Some((_, rest)) = std::fs::read_to_string(&file).ok().as_deref().filter(|t| t.starts_with(ONCE)).and_then(|t| t.split_once('\n')) {
        let _ = crate::safe::write(&file, format!("\n{rest}").as_bytes());
    }
}
/// all our copies for this game, in an empty folder. None: this game is another one than we know
fn make(game: &Path, to: &Path) -> Option<()> {
    let (from, out, table) = (game.join(PAGES), to.join(PAGES), table());
    let (mut styles, mut changed, mut bar, mut frame) = (0, 0, String::new(), String::new());
    page(&from, &out, FIRST, &format!("{LINES}{OPENS}"))?;
    page(&from, &out, "gameplay.html", LINES)?;
    put(&out.join(WORLD), b"")?;
    for name in names(&from) {
        if name.ends_with(".css") && !name.starts_with("editor") {
            let (text, n) = style(&std::fs::read_to_string(from.join(&name)).ok()?, &table);
            put(&out.join(&name), text.as_bytes())?;
            (styles, changed) = (styles + 1, changed + n);
        } else if name.ends_with(".js") && !name.starts_with("editor") {
            let (text, _, names) = code(&std::fs::read_to_string(from.join(&name)).ok()?, &table);
            // (only the pages of the menus: what stands over the game keeps its size)
            let text = if name.starts_with("index-") { smaller(&text).unwrap_or(text) } else { text };
            put(&out.join(&name), text.as_bytes())?;
            if let Some(b) = names {
                bar.push_str(&b.style());
                frame = b.names(); // (the pages over the game have their own program without such a bar)
            }
        }
    }
    let atlas: Value = serde_json::from_slice(&std::fs::read(from.join("atlas.json")).ok()?).ok()?;
    let mut dots = 0;
    for one in atlas.as_array()? {
        let name = one["name"].as_str()?.rsplit('/').next()?.to_string();
        let all = one["coordinates"].as_object()?;
        let of = |names: &[&str]| -> Vec<[usize; 4]> {
            all.iter().filter(|(k, _)| names.iter().any(|f| k.contains(f))).filter_map(|(_, c)| { let n = |k: &str| c[k].as_u64().map(|n| n as usize); Some([n("x")?, n("y")?, n("width")?, n("height")?]) }).collect()
        };
        let (file, n) = sheet(&std::fs::read(from.join(&name)).ok()?, &of(&FRAMES), &of(&SIGNS), &table)?;
        put(&out.join(&name), &file)?;
        dots += n;
    }
    // (so few of the colours we know: then it would be half ours and half theirs)
    if styles < 2 || changed < 60 || dots < 200 {
        return None;
    }
    for (name, what) in OURS {
        let more = match name { "haven.css" => bar.as_bytes(), "haven.js" => frame.as_bytes(), _ => b"" };
        put(&out.join("haven").join(name), &[what, more].concat())?;
    }
    told(game, to);
    Some(())
}
/// The pack shows a line that says the newest pages need this launcher. Here they have it, so it is told; and that this is a Mac, for the title. It goes into the newest of the
/// game's own layers that has nothing of that kind itself
fn told(game: &Path, to: &Path) -> Option<()> {
    let packs = game.join("data/resource_packs");
    let number = |n: &str| n.strip_prefix("vanilla_").map(|v| v.split('.').map(|p| p.parse().ok()).collect::<Option<Vec<u32>>>()).unwrap_or_default();
    let name = names(&packs).into_iter().filter(|n| number(n).is_some()).max_by_key(|n| number(n))?;
    let (pack, file) = (packs.join(&name), "ui/_global_variables.json");
    let text = std::fs::read_to_string(pack.join("contents.json")).ok()?;
    let mut list: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    if pack.join("ui").exists() || list["content"].as_array()?.iter().any(|e| e["path"].as_str().is_some_and(|p| p.starts_with("ui/"))) {
        return None;
    }
    list["content"].as_array_mut()?.push(json!({ "path": file }));
    let out = to.join("data/resource_packs").join(name);
    put(&out.join(file), br#"{ "$haven_launcher": true, "$haven_mac": true }"#)?;
    put(&out.join("contents.json"), list.to_string().as_bytes())
}

/// is the pack on, in the game's list of packs that count everywhere
pub fn fits(list: &Path) -> bool {
    std::fs::read(list).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).is_some_and(|l| l.as_array().is_some_and(|l| l.iter().any(|e| e["pack_id"].as_str().is_some_and(|id| id.eq_ignore_ascii_case(PACK)))))
}
fn rests(folder: &Path) -> PathBuf {
    folder.join("not-for.json")
}
/// This Minecraft did not get as far as its menu. The next start goes without what we laid beside it. Then once more with it: most often it was something
/// else. The second time in a row this Minecraft version keeps its own. all: the menus lay there, and not only the words for the title
pub fn rest(folder: &Path, game: &Path, all: bool) {
    let falls = rested(folder, game).map_or(0, |r| r["falls"].as_u64().unwrap_or(0)) + 1;
    let _ = crate::safe::keep(&rests(folder), &json!({ "game": game.file_name().map(|n| n.to_string_lossy()), "round": ROUND, "falls": falls, "skip": true, "all": all }));
}
fn rested(folder: &Path, game: &Path) -> Option<Value> {
    crate::safe::read::<Value>(&rests(folder)).filter(|r| r["round"] == ROUND && r["game"].as_str().is_some_and(|g| game.file_name().is_some_and(|n| n.to_string_lossy() == g)))
}
/// it got to its menu with them: whatever it was before, they were not it
pub fn well(folder: &Path) {
    crate::safe::forget(&rests(folder));
}
/// what a start takes along
#[derive(Default, Clone, Copy)]
pub struct With<'a> {
    /// the HaveN Resource Pack is on: its title is told that this is a Mac, and that the launcher is there
    pub pack: bool,
    /// and this game gets its newer pages in our look too. They go with the pack: there is no switch of their own since 0.11. (In a Minecraft whose pages we don't know a Mac is still a Mac)
    pub menus: bool,
    /// the folder of the player's own world to go to. With or without the pack
    pub world: Option<&'a str>,
    /// what the pack's main menu shows: the world that was played last (its folder, its name), how many there are, and how HaveN's realm is
    pub again: Option<(&'a str, &'a str)>,
    pub worlds: usize,
    pub realm: &'a str,
    /// the game is drawn in all the dots of the screen: then our titles take their larger picture, else one made for half as many
    pub fine: bool,
}
/// A name somebody typed, as a word in the game's menus: small as all of ours, and without the signs that mean something else there
fn plain(name: &str) -> String {
    name.trim_start_matches(|c: char| "#$(%@'".contains(c) || c.is_whitespace()).replace('\u{a7}', "").to_lowercase().chars().filter(|c| !c.is_control()).take(40).collect::<String>().trim().into()
}
/// the words for the main menu. The pack itself can look nothing up, so it is told at each start
fn words(place: &Path, with: &With) -> Option<()> {
    let packs = place.join("data/resource_packs");
    let file = packs.join(names(&packs).into_iter().next()?).join("ui/_global_variables.json");
    let mut all = json!({ "$haven_launcher": true, "$haven_mac": true });
    if with.fine {
        all["$haven_fine"] = true.into();
    }
    if let Some((_, name)) = with.again.filter(|(_, n)| !plain(n).is_empty()) {
        all["$haven_world"] = plain(name).into();
        all["$haven_worlds"] = if with.worlds == 1 { "1 world".into() } else { format!("{} worlds", with.worlds).into() };
    }
    if !with.realm.is_empty() {
        all["$haven_realm"] = with.realm.into();
    }
    put(&file, all.to_string().as_bytes())
}
/// what is laid beside the game for this start, and whether it leads to the world
pub fn start(folder: &Path, game: &Path, with: With) -> Option<(PathBuf, bool)> {
    let all = with.pack && with.menus;
    if let Some(mut r) = rested(folder, game) {
        if r["all"] == true && !all {
            well(folder); // (switched off: when they are switched on again, they get a new chance)
        } else if r["falls"].as_u64().unwrap_or(0) > 1 {
            return None;
        } else if r["skip"] == true {
            r["skip"] = false.into();
            let _ = crate::safe::keep(&rests(folder), &r);
            return None;
        }
    }
    // (only the newer menus have the script in which the main menu's button ends)
    let script = |all: bool| world(game, with.world, with.again.filter(|_| all).map(|(id, _)| id));
    let leads_to = with.world.is_some_and(crate::worlds::fine);
    if let Some(place) = all.then(|| ready(folder, game)).flatten() {
        let leads = put(&place.join(PAGES).join(WORLD), script(true).unwrap_or_default().as_bytes()).is_some();
        words(&place, &with);
        return Some((place, leads && leads_to));
    }
    let place = folder.join("title").join(game.file_name()?);
    let _ = std::fs::remove_dir_all(folder.join("title"));
    let knows = with.pack && told(game, &place).is_some();
    if knows {
        words(&place, &With { again: None, ..with });
    }
    let leads = script(false).is_some_and(|s| page(&game.join(PAGES), &place.join(PAGES), FIRST, OPENS).and_then(|()| put(&place.join(PAGES).join(WORLD), s.as_bytes())).is_some());
    (knows || leads).then_some((place, leads))
}
/// our own pages as one number: another one as soon as anything in them changes, also without a new version
fn own_pages() -> u64 {
    OURS.iter().map(|o| o.1).chain([FRAME.as_bytes(), include_str!("../menus/world.js").as_bytes()]).flatten().fold(0xcbf29ce484222325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100000001b3))
}
/// what the files looked like that the copies were made from
fn mark(game: &Path) -> Value {
    let from = game.join(PAGES);
    let all: Vec<Value> = names(&from).iter().filter_map(|n| { let m = from.join(n).metadata().ok().filter(|m| m.is_file())?; Some(json!([n, m.len()])) }).collect();
    json!({ "round": ROUND, "launcher": env!("CARGO_PKG_VERSION"), "pages": own_pages(), "game": game.file_name().map(|n| n.to_string_lossy()), "files": all })
}
/// the folder for this start, made anew only when the game or this launcher changed
fn ready(folder: &Path, game: &Path) -> Option<PathBuf> {
    let (now, place) = (mark(game), folder.join(game.file_name()?));
    let made = folder.join("made.json");
    if place.is_dir() && crate::safe::read::<Value>(&made).is_some_and(|m| m == now) {
        return Some(place);
    }
    let not: Option<Value> = crate::safe::read(&rests(folder));
    let _ = std::fs::remove_dir_all(folder);
    let half = folder.join("new");
    std::fs::create_dir_all(&half).ok()?;
    if let Some(not) = not {
        let _ = crate::safe::keep(&rests(folder), &not);
    }
    if make(game, &half).is_none() {
        let _ = std::fs::remove_dir_all(&half);
        return None;
    }
    std::fs::rename(&half, &place).ok()?;
    crate::safe::keep(&made, &now).ok()?;
    Some(place)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    const PROGRAM: &str = r##"const I=e=>h(d("df9b05ca2592d37698f0",e),{width:P,WebkitMaskImage:i}),a="#3c8527",b="#3C8527",c="#3c85",d='#3c8527',e="#123456",é="–";function f({left:e,role:o="neutral20",showDropShadow:i=!0}){return g("div",{className:y()("f84586c69ae9456efac8",c)},g("div",{className:"c420dd6a4c7218b94295"}),g("div",{className:y()("c7a26674a6a12a185535",c)}))}const w=n.p+"assets/arrowBack-b77b12d5d12611651a90.png";function O(){return r(d,{className:y("b8ee91cf0876af81612b"),src:w})}const X="bf2496c9887c161aa9a1";function K({role:e="destructiveTint",children:n}){}const M={currentGameVersion:(e=>{const[t=0,n=0]=e.split(".").map(e=>Number.parseInt(e,10)||0);return{major:t,minor:n}})("1.26.71.1"),developmentVersion:void 0}"##;
    const FULL: With = With { pack: true, menus: true, world: None, again: None, worlds: 0, realm: "", fine: false };
    const BARE: With = With { pack: true, menus: false, world: None, again: None, worlds: 0, realm: "", fine: false };
    fn place(folder: &Path, game: &Path, with: With) -> Option<PathBuf> {
        start(folder, game, with).map(|(p, _)| p)
    }
    struct Room(PathBuf);
    impl Room {
        fn new(name: &str) -> Room {
            let r = std::env::temp_dir().join(format!("haven-menus-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&r);
            std::fs::create_dir_all(&r).unwrap();
            Room(r)
        }
        /// a little game with pages like the real ones
        fn game(&self, name: &str) -> PathBuf {
            let (game, mut dots) = (self.0.join(name), Vec::new());
            let pages = game.join(PAGES);
            for page in ["index.html", "gameplay.html"] {
                put(&pages.join(page), br#"<html><head><link href="/hbui/index-1.css"></head><body></body></html>"#).unwrap();
            }
            let many = ".a{color:#3C8527;background:#313233}".repeat(40);
            put(&pages.join("index-1.css"), format!("@font-face{{font-family:Minecraft Seven v2;src:url(a.otf)}}{many}.b{{font-family:Minecraft Seven v2,Noto Sans}}").as_bytes()).unwrap();
            put(&pages.join("menus-theme-1.css"), br#".menus{--fontsHeading:"Minecraft Ten v2";color:#abcdef}#abcdef1{}"#).unwrap();
            put(&pages.join("editor-1.css"), b".c{color:#313233}").unwrap();
            put(&pages.join("index-1.js"), PROGRAM.as_bytes()).unwrap();
            for k in 0..40 * 20 {
                dots.extend_from_slice(if k % 40 < 20 { &[0x3c, 0x85, 0x27, 255] } else { &[0x31, 0x32, 0x33, 128] });
            }
            let mut file = Vec::new();
            let mut to = png::Encoder::new(&mut file, 40, 20);
            to.set_color(png::ColorType::Rgba);
            to.set_depth(png::BitDepth::Eight);
            let mut to = to.write_header().unwrap();
            to.write_image_data(&dots).unwrap();
            to.finish().unwrap();
            put(&pages.join("menus-atlas-1.png"), &file).unwrap();
            put(&pages.join("atlas.json"), br#"[{"name":"hbui/menus-atlas-1.png","coordinates":{"hbui/assets/pressable-1.png":{"x":0,"y":0,"width":20,"height":20},"hbui/assets/apple-1.png":{"x":20,"y":0,"width":20,"height":20}}}]"#).unwrap();
            for (v, list) in [("vanilla_1.26.9", r#"{"content":[]}"#), ("vanilla_1.26.71", r#"{"content":[{"path":"manifest.json"}]}"#), ("vanilla_base", "{}")] {
                put(&game.join("data/resource_packs").join(v).join("contents.json"), list.as_bytes()).unwrap();
            }
            game
        }
    }
    impl Drop for Room {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn text(p: PathBuf) -> String {
        std::fs::read_to_string(p).unwrap()
    }

    #[test]
    fn a_style_gets_our_colours_and_letters_and_nothing_else() {
        let t = table();
        assert_eq!(t.len(), COLOURS.len(), "no colour stands there twice");
        let change = |s: &str| style(s, &t).0;
        assert_eq!(change("a{color:#3C8527;b:#fff;c:#3c852712;d:#3c8527}"), "a{color:#557f45;b:#fff;c:#3c852712;d:#557f45}");
        assert_eq!(change("#abcdefg{}url(#x)"), "#abcdefg{}url(#x)");
        assert_eq!(change("a{font-family:Minecraft Five v2,x}b{font-family:\"Minecraft Ten v2\"}"), "a{font-family:HaveN,Minecraft Five v2,x}b{font-family:HaveN,\"Minecraft Ten v2\"}");
        assert_eq!(change("@font-face{font-family:Minecraft Ten v2;src:url(x)}"), "@font-face{font-family:Minecraft Ten v2;src:url(x)}");
        assert_eq!(change("@font-face{coh-font-sdf:off;font-family:Minecraft Ten v2}"), "@font-face{coh-font-sdf:off;font-family:Minecraft Ten v2}");
        assert_eq!(change("é#3c8527 — Minecraft Ten v2"), "é#557f45 — Minecraft Ten v2");
    }

    #[test]
    fn the_program_keeps_everything_but_the_colours_and_the_bar() {
        let (new, n, names) = code(PROGRAM, &table());
        assert_eq!(new, PROGRAM.replace("\"#3c8527\"", "\"#557f45\"").replace("\"#3C8527\"", "\"#557f45\""));
        let bar = Bar { top: "f84586c69ae9456efac8".into(), line: "c7a26674a6a12a185535".into(), icon: "df9b05ca2592d37698f0".into(), arrow: Some("b8ee91cf0876af81612b".into()), mark: Some("bf2496c9887c161aa9a1".into()) };
        assert_eq!((n, names), (2, Some(bar)));
        // (without the two signs the bar is still ours)
        let less = code(&PROGRAM.replace("arrowBack", "back").replace("destructiveTint", "red"), &table()).2.unwrap();
        assert!(less.arrow.is_none() && less.mark.is_none() && !less.style().contains("invert") && less.style().contains(".f84586c69ae9456efac8 *{color:#ffffff"));
        // (a bar that is written in another way stays as it is)
        let other = PROGRAM.replace("showDropShadow", "shadow");
        assert!(code(&other, &table()).2.is_none());
        assert_eq!(code("\"#", &table()).0, "\"#");
        assert_eq!(code("x=\"#aé\"", &table()).0, "x=\"#aé\"");
    }

    #[test]
    fn the_games_files_stay_and_ours_lie_beside_them() {
        let r = Room::new("make");
        let (game, folder) = (r.game("build-a"), r.0.join("menus"));
        let before = text(game.join(PAGES).join("index-1.css"));
        let made = ready(&folder, &game).unwrap();
        assert_eq!(text(game.join(PAGES).join("index-1.css")), before);
        let pages = made.join(PAGES);
        assert!(text(pages.join("index-1.css")).contains("#557f45") && text(pages.join("index-1.css")).ends_with("{font-family:HaveN,Minecraft Seven v2,Noto Sans}"));
        assert!(text(pages.join("index.html")).contains("haven.js\"></script><script defer src=\"/hbui/haven/world.js\"></script></head>") && text(pages.join("gameplay.html")).contains("haven.js\"></script></head>") && text(pages.join(WORLD)).is_empty() && !pages.join("editor-1.css").exists() && pages.join("haven/haven.ttf").is_file());
        assert!(text(pages.join("index-1.js")).contains("#557f45") && text(pages.join("haven/haven.css")).contains(".f84586c69ae9456efac8{background-color:#0b0c12!important}"));
        // (the button has our green, the apple beside it stays)
        let mut p = png::Decoder::new(std::io::Cursor::new(std::fs::read(pages.join("menus-atlas-1.png")).unwrap())).read_info().unwrap();
        let mut all = vec![0; p.output_buffer_size().unwrap()];
        p.next_frame(&mut all).unwrap();
        assert_eq!((&all[..4], &all[80..84]), (&[0x55, 0x7f, 0x45, 255][..], &[0x31, 0x32, 0x33, 128][..]));
        // (the newest layer, by its number and not by its letters)
        let layer = made.join("data/resource_packs/vanilla_1.26.71");
        assert!(text(layer.join("ui/_global_variables.json")).contains("haven_launcher") && text(layer.join("contents.json")).contains("manifest.json"));
        assert!(text(layer.join("contents.json")).contains("ui/_global_variables.json") && !made.join("data/resource_packs/vanilla_1.26.9").exists());
    }

    #[test]
    fn they_are_kept_and_made_anew_for_another_game() {
        let r = Room::new("keep");
        let (game, folder) = (r.game("build-a"), r.0.join("menus"));
        let made = ready(&folder, &game).unwrap();
        std::fs::write(made.join("seen"), "x").unwrap();
        assert!(ready(&folder, &game).unwrap().join("seen").exists(), "the same ones");
        std::fs::write(game.join(PAGES).join("index-1.css"), ".a{color:#3c8527;background:#313233}".repeat(50)).unwrap();
        assert!(!ready(&folder, &game).unwrap().join("seen").exists(), "the game changed");
        let other = ready(&folder, &r.game("build-b")).unwrap();
        assert!(other.ends_with("build-b") && !folder.join("build-a").exists(), "what an old version left is gone");
    }

    #[test]
    fn a_game_we_do_not_know_keeps_its_own() {
        let r = Room::new("other");
        let folder = r.0.join("menus");
        for (name, spoil) in [("no-pages", "index.html"), ("no-atlas", "atlas.json"), ("no-picture", "menus-atlas-1.png"), ("no-styles", "index-1.css")] {
            let game = r.game(name);
            std::fs::remove_file(game.join(PAGES).join(spoil)).unwrap();
            assert!(ready(&folder, &game).is_none() && !folder.join(name).exists() && !folder.join("new").exists(), "{name}");
        }
        assert!(ready(&folder, &r.0.join("nowhere")).is_none());
    }

    #[test]
    fn a_game_that_falls_with_them_goes_without_them() {
        let r = Room::new("falls");
        let (folder, game) = (r.0.join("menus"), r.game("build-c"));
        let full = |p: Option<PathBuf>| p.map(|p| p.join(PAGES).exists());
        assert_eq!(full(place(&folder, &game, FULL)), Some(true));
        // (once: one start without, then with them again)
        rest(&folder, &game, true);
        assert_eq!((full(place(&folder, &game, FULL)), full(place(&folder, &game, FULL))), (None, Some(true)));
        // (and it went well: the next one counts as the first again)
        well(&folder);
        rest(&folder, &game, true);
        assert_eq!((full(place(&folder, &game, FULL)), full(place(&folder, &game, FULL))), (None, Some(true)));
        // (twice in a row: this version keeps its own, another one does not)
        rest(&folder, &game, true);
        assert!((0..3).all(|_| place(&folder, &game, FULL).is_none()));
        assert_eq!(full(place(&folder, &r.game("build-d"), FULL)), Some(true));
        assert!(place(&folder, &game, FULL).is_none(), "the word is kept while the copies change");
        // (off and on again is a new chance)
        assert_eq!((full(place(&folder, &game, BARE)), full(place(&folder, &game, FULL))), (Some(false), Some(true)));
    }

    #[test]
    fn the_title_knows_the_mac_without_the_menus_too() {
        let r = Room::new("title");
        let (folder, game) = (r.0.join("menus"), r.game("build-e"));
        let there = place(&folder, &game, BARE).unwrap();
        // (the engine takes only a folder with the name of the game's)
        assert!(there.ends_with("build-e") && text(there.join("data/resource_packs/vanilla_1.26.71/ui/_global_variables.json")).contains("haven_mac"));
        assert!(!there.join(PAGES).exists() && place(&folder, &game, BARE).is_some());
        // (pages we don't know)
        std::fs::remove_file(game.join(PAGES).join("atlas.json")).unwrap();
        assert!(!place(&folder, &game, FULL).unwrap().join(PAGES).exists());
        // (should that little ever be too much for a game, it goes without)
        rest(&folder, &game, false);
        rest(&folder, &game, false);
        assert!(place(&folder, &game, BARE).is_none() && place(&folder, &game, FULL).is_none());
    }

    #[test]
    fn a_world_is_opened_once_with_and_without_the_pack() {
        let r = Room::new("world");
        let (folder, game) = (r.0.join("menus"), r.game("build-f"));
        let (id, alone) = ("aB+c=\"'\u{f6}", With { world: Some("aB+c=\"'\u{f6}"), ..With::default() });
        let says = |p: &Path| text(p.join(PAGES).join(WORLD));
        for (with, colours) in [(With { world: Some(id), ..FULL }, true), (With { world: Some(id), ..BARE }, false), (alone, false)] {
            let (place, leads) = start(&folder, &game, with).unwrap();
            assert!(leads && place.ends_with("build-f") && text(place.join(PAGES).join(FIRST)).contains(OPENS));
            assert_eq!((place.join(PAGES).join("index-1.css").exists(), place.join("data/resource_packs").exists()), (colours, with.pack));
            let said = says(&place);
            let go: Value = serde_json::from_str(said.lines().next().unwrap().strip_prefix(ONCE).unwrap().strip_suffix(';').unwrap()).unwrap();
            assert_eq!((go["id"].as_str(), go["game"].clone()), (Some(id), json!([1, 26, 71, 1])));
            assert!(go["until"].as_u64().unwrap() > 1_700_000_000_000 && said.contains("startLocalWorld"));
            went(&place);
            assert!(says(&place).starts_with("\nwindow.haven_again=null;\n"), "nothing opens by itself any more");
        }
        // (the next start goes to the menu, and nothing of the last one is left)
        start(&folder, &game, With { world: Some(id), ..FULL });
        let (place, leads) = start(&folder, &game, FULL).unwrap();
        assert!(!leads && says(&place).is_empty(), "no world wanted, none to offer");
        let (place, leads) = start(&folder, &game, BARE).unwrap();
        assert!(!leads && !place.join(PAGES).exists());
        went(&place);
        assert!(!place.join(PAGES).exists());
        // (no pack and no world: nothing to lay there. A name that is none, or a page we don't know: Minecraft starts as always)
        assert!(start(&folder, &game, With::default()).is_none() && start(&folder, &game, With { world: Some("../x"), ..With::default() }).is_none());
        std::fs::write(game.join(PAGES).join(FIRST), "another page").unwrap();
        assert!(start(&folder, &game, alone).is_none() && !start(&folder, &game, With { world: Some(id), ..FULL }).unwrap().1);
        // (without the version the page asks about every world with experiments)
        assert_eq!((version("x"), version("currentGameVersion:f(\"1.2\")"), version("currentGameVersion:f(\"1.26.80\")")), (None, None, Some([1, 26, 80, 0])));
    }

    #[test]
    fn the_main_menu_is_told_the_worlds_and_the_realm() {
        let r = Room::new("words");
        let (folder, game) = (r.0.join("menus"), r.game("build-g"));
        let told = |p: &Path| serde_json::from_str::<Value>(&text(p.join("data/resource_packs/vanilla_1.26.71/ui/_global_variables.json"))).unwrap();
        let with = With { again: Some(("aB=", " #My \u{a7}cWorld")), worlds: 3, realm: "open now", ..FULL };
        let (place, leads) = start(&folder, &game, with).unwrap();
        assert!(!leads && told(&place) == json!({ "$haven_launcher": true, "$haven_mac": true, "$haven_world": "my cworld", "$haven_worlds": "3 worlds", "$haven_realm": "open now" }));
        let said = text(place.join(PAGES).join(WORLD));
        assert!(said.starts_with("\nwindow.haven_again={") && said.contains("\"aB=\""));
        went(&place);
        assert_eq!(text(place.join(PAGES).join(WORLD)), said, "the button stays good for the whole game");
        // (the next start: the worlds are gone, the realm is not known)
        assert_eq!(told(&start(&folder, &game, FULL).unwrap().0), json!({ "$haven_launcher": true, "$haven_mac": true }));
        assert_eq!(told(&start(&folder, &game, With { fine: true, ..FULL }).unwrap().0), json!({ "$haven_launcher": true, "$haven_mac": true, "$haven_fine": true }));
        // (without the menus nothing would take the press of that button)
        let bare = start(&folder, &game, With { menus: false, ..with }).unwrap().0;
        assert!(told(&bare).get("$haven_world").is_none() && told(&bare)["$haven_realm"] == "open now");
        assert_eq!((plain("$$x"), plain(" # "), plain("1 world").as_str()), ("x".to_string(), String::new(), "1 world"));
    }

    #[test]
    fn the_newer_pages_are_as_small_as_the_packs_own() {
        let real = "function Du({children:e,guiScaleBase:n,guiScaleModifier:a,x:r}){const[l,o]=re(void 0),c=q(e=>(null!=e?e:0),1),d=k((e,t,n,a)=>(null!=n?n:e+t)+(a?1:0),[],[n,a,l,i]);return d}";
        let new = smaller(real).unwrap();
        assert_eq!(new, real.replace("=>(null!=n?n:e+t)+(a?1:0),", "=>Math.max(1,Math.round(((null!=n?n:e+t)+(a?1:0))*.75)),"));
        // (written in another way: nothing changes)
        for other in ["", "guiScaleBase", "{x,guiScaleBase:n}=>(null!=n", "{x,guiScaleBase:n}?1:0),[],[", &real.replace("?1:0", "?2:0"), &real.replace("e+t", "e.é+t"), &real.replace("e+t", "f(\"x\")+t")] {
            assert!(smaller(other).is_none(), "{other}");
        }
    }

    #[test]
    fn they_go_with_the_pack() {
        let r = Room::new("pack");
        let list = r.0.join("global_resource_packs.json");
        assert!(!fits(&list));
        for (what, yes) in [("[]", false), ("broken", false), (r#"[{"pack_id":"00000000-3e1f-4c68-9a54-0d6e8f21c7b3"}]"#, false), (r#"[{"pack_id":"x"},{"pack_id":"B7A2C5D0-3e1f-4c68-9a54-0d6e8f21c7b3","version":[0,1,0]}]"#, true)] {
            std::fs::write(&list, what).unwrap();
            assert_eq!(fits(&list), yes, "{what}");
        }
    }

    /// with the real game on this Mac: HAVEN_GAME=<its folder> HAVEN_OUT=<an empty folder> cargo test real_menus -- --ignored --nocapture
    #[test]
    #[ignore = "needs Minecraft"]
    fn real_menus() {
        let (game, out) = (PathBuf::from(std::env::var("HAVEN_GAME").unwrap()), PathBuf::from(std::env::var("HAVEN_OUT").unwrap()));
        let since = std::time::Instant::now();
        let made = ready(&out, &game).unwrap();
        println!("made in {:.2} s: {}", since.elapsed().as_secs_f32(), made.display());
        let since = std::time::Instant::now();
        assert_eq!(ready(&out, &game).unwrap(), made);
        println!("and found again in {:.4} s", since.elapsed().as_secs_f32());
    }
}
