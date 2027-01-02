//! A new version of packs: their numbers go up by one, in the manifests, wherever one pack names the other, and in the lists of the
//! worlds that use them. Only the numbers change: comments, order and everything else in the files stay. Of each file a copy is kept.
//! (Other devices take a pack anew only when its number is higher.)

use serde_json::{json, Value};
use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
type Answer<T> = Result<T, String>;
type Number = [u64; 3];

/// 1.2.3, also out of "1.2.3-beta"
pub fn number(text: &str) -> Option<Number> {
    let mut parts = text.split(['-', '+']).next()?.split('.').map(|p| p.trim().parse::<u64>().ok());
    let all = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(all)
}
fn dots(n: Number) -> String {
    n.map(|p| p.to_string()).join(".")
}

/// where each value of a JSON text stands, by its way there: "header/version/0". Comments are stepped over
fn places(text: &str) -> Option<Vec<(String, Range<usize>)>> {
    struct Look<'a>(&'a [u8], usize, Vec<(String, Range<usize>)>);
    impl Look<'_> {
        fn skip(&mut self) {
            while let Some(c) = self.0.get(self.1) {
                match (c, self.0.get(self.1 + 1)) {
                    (b' ' | b'\n' | b'\r' | b'\t' | 0xEF | 0xBB | 0xBF, _) => self.1 += 1,
                    (b'/', Some(b'/')) => while self.0.get(self.1).is_some_and(|c| *c != b'\n') { self.1 += 1 },
                    (b'/', Some(b'*')) => {
                        self.1 += 2;
                        while self.0.get(self.1).is_some() && !self.0[self.1..].starts_with(b"*/") { self.1 += 1 }
                        self.1 += 2;
                    }
                    _ => return,
                }
            }
        }
        fn next(&mut self) -> Option<u8> {
            self.skip();
            self.0.get(self.1).copied()
        }
        fn word(&mut self) -> Option<Range<usize>> {
            let from = self.1;
            self.1 += 1;
            while *self.0.get(self.1)? != b'"' { self.1 += if self.0[self.1] == b'\\' { 2 } else { 1 } }
            self.1 += 1;
            Some(from + 1..self.1 - 1)
        }
        fn value(&mut self, way: &str, deep: u8) -> Option<()> {
            let open = self.next()?;
            let from = self.1;
            match open {
                _ if deep > 30 => return None,
                b'"' => { self.word()?; }
                b'{' | b'[' => {
                    let (end, mut n) = (if open == b'{' { b'}' } else { b']' }, 0);
                    self.1 += 1;
                    while self.next()? != end {
                        let name = if open == b'{' {
                            let w = self.word()?;
                            if self.next()? != b':' { return None }
                            self.1 += 1;
                            String::from_utf8_lossy(&self.0[w]).into_owned()
                        } else { n.to_string() };
                        self.value(&if way.is_empty() { name } else { format!("{way}/{name}") }, deep + 1)?;
                        n += 1;
                        if self.next()? == b',' { self.1 += 1 }
                    }
                    self.1 += 1;
                }
                _ => {
                    while self.0.get(self.1).is_some_and(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c)) { self.1 += 1 }
                    if self.1 == from { return None }
                }
            }
            self.2.push((way.to_string(), from..self.1));
            Some(())
        }
    }
    let mut look = Look(text.as_bytes(), 0, vec![]);
    look.value("", 0)?;
    Some(look.2)
}

/// the text with other versions at these ways ("header/version"), written the way they were: [1, 2, 3] or "1.2.3"
fn with(text: &str, ways: &[(String, Number)]) -> Option<String> {
    let all = places(text)?;
    let mut new: Vec<(Range<usize>, String)> = vec![];
    for (way, n) in ways {
        let at = &all.iter().find(|(w, _)| w == way)?.1;
        if text[at.clone()].starts_with('[') {
            for (k, part) in n.iter().enumerate() {
                new.push((all.iter().find(|(w, _)| *w == format!("{way}/{k}"))?.1.clone(), part.to_string()));
            }
        } else {
            new.push((at.clone(), format!("\"{}\"", dots(*n))));
        }
    }
    new.sort_by_key(|(at, _)| std::cmp::Reverse(at.start));
    let mut out = text.to_string();
    for (at, t) in new { out.replace_range(at, &t); }
    Some(out)
}

const BROKEN: &str = "A manifest.json can't be read, so I changed nothing.";
/// `least`: what the realm has (pack id, version): the new number is higher than that, too. `users`: the folder all players' worlds are in
pub fn raise(packs: &[PathBuf], least: &[(String, String)], users: &Path, kept: &Path) -> Answer<Vec<Value>> {
    let id = |v: &Value| v.as_str().unwrap_or("").to_lowercase();
    let mut all = vec![];
    for p in packs {
        let m = super::dev::manifest(p).ok_or(BROKEN)?;
        let is = number(&super::dev::version(&m["header"]["version"])).ok_or("A pack's version is not three numbers, like 1.0.0. I changed nothing.")?;
        all.push((p, id(&m["header"]["uuid"]), is, m));
    }
    if all.is_empty() {
        return Err("Pick the packs of your realm first.".into());
    }
    // (packs with the same number keep the same number)
    let mut top: HashMap<Number, Number> = HashMap::new();
    for (_, i, is, _) in &all {
        let realm = least.iter().find(|(l, _)| l.to_lowercase() == *i).and_then(|(_, v)| number(v)).unwrap_or_default();
        let t = top.entry(*is).or_insert(*is);
        *t = (*t).max(realm);
    }
    let new: HashMap<&str, Number> = all.iter().map(|(_, i, is, _)| { let t = top[is]; (i.as_str(), [t[0], t[1], t[2] + 1]) }).collect();

    let mut files: Vec<(PathBuf, String, String)> = vec![];
    for (p, i, _, m) in &all {
        let mut ways = vec![("header/version".to_string(), new[i.as_str()])];
        for (k, x) in m["modules"].as_array().into_iter().flatten().enumerate() {
            if !x["version"].is_null() { ways.push((format!("modules/{k}/version"), new[i.as_str()])); }
        }
        for (k, x) in m["dependencies"].as_array().into_iter().flatten().enumerate() {
            if let Some(n) = new.get(id(&x["uuid"]).as_str()) { ways.push((format!("dependencies/{k}/version"), *n)); }
        }
        let file = p.join("manifest.json");
        let text = std::fs::read_to_string(&file).map_err(|_| BROKEN)?;
        let after = with(&text, &ways).ok_or(BROKEN)?;
        files.push((file, text, after));
    }
    let mut worlds = 0;
    for w in std::fs::read_dir(users).into_iter().flatten().flatten().flat_map(|u| std::fs::read_dir(u.path().join("games/com.mojang/minecraftWorlds")).into_iter().flatten().flatten()) {
        for name in ["world_behavior_packs.json", "world_resource_packs.json"] {
            let file = w.path().join(name);
            let Some((text, list)) = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok().map(|v| (t, v))) else { continue };
            let ways: Vec<_> = list.as_array().into_iter().flatten().enumerate().filter_map(|(k, x)| new.get(id(&x["pack_id"]).as_str()).map(|n| (format!("{k}/version"), *n))).collect();
            if let Some(after) = (!ways.is_empty()).then(|| with(&text, &ways)).flatten() {
                files.push((file, text, after));
                worlds += 1;
            }
        }
    }
    // first a copy of all of them, then the new ones; what can't be written puts the others back
    let when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let safe = (0..).map(|n| kept.join(format!("{when} versions{}", if n == 0 { String::new() } else { format!(" {n}") }))).find(|p| !p.exists()).unwrap();
    std::fs::create_dir_all(&safe).map_err(|_| "I couldn't keep a copy, so I changed nothing.")?;
    for (k, (file, text, _)) in files.iter().enumerate() {
        let from = file.parent().and_then(Path::file_name).unwrap_or_default().to_string_lossy();
        std::fs::write(safe.join(format!("{} {from} {}", k + 1, file.file_name().unwrap_or_default().to_string_lossy())), text).map_err(|_| "I couldn't keep a copy, so I changed nothing.")?;
    }
    for (k, (file, _, after)) in files.iter().enumerate() {
        let near = file.with_extension("json.new");
        if std::fs::write(&near, after).and_then(|_| std::fs::rename(&near, file)).is_err() {
            let _ = std::fs::remove_file(&near);
            for (file, text, _) in &files[..k] { let _ = std::fs::write(file, text); }
            return Err("I couldn't write the new version, so everything is as it was.".into());
        }
    }
    Ok(all.iter().map(|(p, i, is, _)| json!({ "folder": p.file_name().unwrap_or_default().to_string_lossy(), "was": dots(*is), "now": dots(new[i.as_str()]), "worlds": worlds })).collect())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    const BP: &str = "\u{feff}{\n  // the \"version\" of it\n  \"header\": { \"version\": [\n    0,\n    1, 18 /* now */ ], \"uuid\": \"AA-1\", \"name\": \"a \\\"b\\\" {[\" },\n  \"modules\": [{ \"type\": \"script\", \"version\": [0, 1, 18] }],\n  \"dependencies\": [{ \"uuid\": \"bb-2\", \"version\": [0, 1, 18] }, { \"module_name\": \"@minecraft/server\", \"version\": \"2.11.0\" }]\n}\n";
    const RP: &str = "{\"header\":{\"uuid\":\"bb-2\",\"version\":\"0.1.18\"},\"modules\":[{\"type\":\"resources\",\"version\":\"0.1.18\"}]}";
    fn home(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("haven-raise-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        for f in ["bp", "rp", "kept", "users/1/games/com.mojang/minecraftWorlds/w="] { std::fs::create_dir_all(p.join(f)).unwrap(); }
        std::fs::write(p.join("bp/manifest.json"), BP).unwrap();
        std::fs::write(p.join("rp/manifest.json"), RP).unwrap();
        std::fs::write(p.join("users/1/games/com.mojang/minecraftWorlds/w=/world_behavior_packs.json"), "[{\"pack_id\":\"other\",\"version\":[1,0,0]},{\"pack_id\":\"aa-1\",\"version\":[0,1,17]}]").unwrap();
        p
    }
    fn read(p: &Path, f: &str) -> String { std::fs::read_to_string(p.join(f)).unwrap() }

    #[test]
    fn only_the_numbers_change() {
        let p = home("both");
        let told = raise(&[p.join("bp"), p.join("rp")], &[], &p.join("users"), &p.join("kept")).unwrap();
        assert_eq!((&told[0]["was"], &told[0]["now"], &told[1]["now"], &told[0]["worlds"]), (&json!("0.1.18"), &json!("0.1.19"), &json!("0.1.19"), &json!(1)));
        assert_eq!(read(&p, "bp/manifest.json"), BP.replace("18", "19"));
        assert_eq!(read(&p, "rp/manifest.json"), RP.replace("18", "19"));
        assert_eq!(read(&p, "users/1/games/com.mojang/minecraftWorlds/w=/world_behavior_packs.json"), "[{\"pack_id\":\"other\",\"version\":[1,0,0]},{\"pack_id\":\"aa-1\",\"version\":[0,1,19]}]");
        let kept: Vec<_> = std::fs::read_dir(std::fs::read_dir(p.join("kept")).unwrap().next().unwrap().unwrap().path()).unwrap().flatten().map(|f| std::fs::read_to_string(f.path()).unwrap()).collect();
        assert!(kept.len() == 3 && kept.contains(&BP.to_string()) && kept.contains(&RP.to_string()));
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn higher_than_the_realm() {
        let p = home("realm");
        let told = raise(&[p.join("bp"), p.join("rp")], &[("BB-2".into(), "0.2.4".into())], &p.join("users"), &p.join("kept")).unwrap();
        assert_eq!((&told[0]["now"], &told[1]["now"]), (&json!("0.2.5"), &json!("0.2.5")), "both keep one number");
        // one alone: the other pack's number, which it names, stays
        raise(&[p.join("bp")], &[], &p.join("users"), &p.join("kept")).unwrap();
        assert!(read(&p, "bp/manifest.json").contains("\"bb-2\", \"version\": [0, 2, 5]") && read(&p, "rp/manifest.json").contains("0.2.5"));
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn a_broken_one_stops_everything() {
        let p = home("broken");
        for bad in ["{ \"header\": { \"version\": [1, 0", "{\"header\":{\"uuid\":\"x\",\"version\":[1,0]}}", ""] {
            std::fs::write(p.join("rp/manifest.json"), bad).unwrap();
            assert!(raise(&[p.join("bp"), p.join("rp")], &[], &p.join("users"), &p.join("kept")).is_err());
        }
        assert!(raise(&[], &[], &p.join("users"), &p.join("kept")).is_err());
        assert_eq!(read(&p, "bp/manifest.json"), BP);
        assert_eq!(std::fs::read_dir(p.join("kept")).unwrap().count(), 0);
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn reads_versions() {
        assert_eq!((number("1.2.3"), number("1.2.3-beta.1"), number("1.2"), number("a.b.c"), number("1.2.3.4")), (Some([1, 2, 3]), Some([1, 2, 3]), None, None, None));
    }

    /// HAVEN_COPY: a folder with copies of real packs' manifests (bp, rp) and of a users folder. Never the real ones
    #[test]
    #[ignore]
    fn a_copy_of_real_packs() {
        let p = PathBuf::from(std::env::var("HAVEN_COPY").unwrap());
        let told = raise(&[p.join("bp"), p.join("rp")], &[], &p.join("users"), &p.join("kept")).unwrap();
        println!("{told:?}");
    }
}
