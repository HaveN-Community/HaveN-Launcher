//! The HaveN Resource Pack: Minecraft's own menus in our look. It is a resource pack like any other, on or off, as the player likes. From here it can be got (from our
//! page on GitHub, by its checksum), switched on and off, and renewed. What the launcher adds to it (menus.rs) comes and goes with it: there is no second switch.

use crate::own::Release;
use crate::{copies, dev, menus, safe, shaders};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

type Answer<T> = Result<T, String>;
pub const PAGE: &str = "https://github.com/HaveN-Community/HaveN-Resource-Pack/releases/latest";
/// asked again after so many seconds
const OFTEN: u64 = 20 * 3600;
const MOST: u64 = 60 << 20;

/// latest.json beside each release of the pack (its own tools write it)
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct News {
    pub version: String,
    pub sum: String,
    pub size: u64,
}
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Kept {
    asked: u64,
    news: Option<News>,
}
fn number(v: &str) -> Option<[u64; 3]> {
    crate::raise::number(v)
}
impl News {
    fn fits(&self) -> bool {
        number(&self.version).is_some() && self.version.bytes().all(|b| b.is_ascii_digit() || b == b'.') && self.sum.len() == 64 && self.sum.bytes().all(|b| b.is_ascii_hexdigit()) && (1000..MOST).contains(&self.size)
    }
    fn release(&self) -> Release {
        Release { link: format!("https://github.com/HaveN-Community/HaveN-Resource-Pack/releases/download/v{0}/HaveN-Resource-Pack-{0}.mcpack", self.version), sum: self.sum.to_lowercase(), size: self.size }
    }
}
fn file() -> PathBuf {
    safe::folder().join("vanilla.json")
}
/// what our page says is the newest. `now`: also when it was asked a moment ago
fn newest(now: bool) -> Option<News> {
    let (mut k, time): (Kept, u64) = (safe::read(&file()).unwrap_or_default(), copies::now());
    if now || time.abs_diff(k.asked) > OFTEN {
        let out = crate::tools::program("curl").args(["-q", "-fsSL", "-m", "15", "--proto", "=https", "--proto-redir", "=https", "--max-filesize", "20000", &format!("{PAGE}/download/latest.json")]).output().ok()?;
        if let Ok(news) = serde_json::from_slice::<News>(&out.stdout) {
            k = Kept { asked: time, news: Some(news) };
            let _ = safe::keep(&file(), &json!(k));
        }
    }
    k.news.filter(News::fits)
}

/// for the page: is it there, is it on, which one it is, and whether there is a newer one. One that lies in the makers' folder is somebody's own work and is not renewed
pub fn look(place: &Path, list: &Path, ask: bool) -> Value {
    told(place, list, if ask { newest(false) } else { safe::read::<Kept>(&file()).and_then(|k| k.news).filter(News::fits) })
}
fn told(place: &Path, list: &Path, news: Option<News>) -> Value {
    let there = shaders::lies(place, menus::PACK);
    let version = there.as_ref().map(|(_, m)| dev::version(&m["header"]["version"]));
    let makers = there.as_ref().is_some_and(|(p, _)| p.parent().is_some_and(|f| f.ends_with("development_resource_packs")));
    let newer = news.map(|n| n.version).filter(|n| !makers && version.as_deref().and_then(number).is_none_or(|v| number(n) > Some(v)));
    json!({ "there": there.is_some(), "on": there.is_some() && menus::fits(list), "version": version, "newer": newer, "light": there.as_ref().is_some_and(|(_, m)| shaders::lets_light(m)) })
}
/// on or off. On is a new chance for the menus too, should they have been left out after a start that failed
pub fn turn(place: &Path, list: &Path, on: bool, menus_at: &Path) -> Answer<()> {
    if !on {
        return shaders::take_out(list, menus::PACK);
    }
    menus::well(menus_at);
    shaders::put_back(place, list, menus::PACK)?.then_some(()).ok_or("The pack is not there any more.".into())
}
/// gets the newest one and puts it in the place of the old one, which is kept with the replaced packs. It is on afterwards
pub fn get(place: &Path, list: &Path, kept: &Path, mut tell: impl FnMut(u64)) -> Answer<String> {
    let news = newest(true).ok_or("I couldn't reach our page. Try again in a moment.")?;
    let load = safe::folder().join("update");
    std::fs::create_dir_all(&load).map_err(|_| "I couldn't save that.".to_string())?;
    let pack = load.join("HaveN Resource Pack.mcpack");
    crate::own::load(&news.release(), &pack, &mut |done| tell((100 * done / news.size.max(1)).min(100)))?;
    let done = put_in(place, &pack, kept);
    let _ = std::fs::remove_file(&pack);
    done?;
    shaders::put_back(place, list, menus::PACK)?;
    Ok(news.version)
}
/// a file the player brings: is it this pack? (only its manifest is read)
pub fn is_it(file: &Path) -> bool {
    let mut c = crate::tools::program(if cfg!(windows) { "tar" } else { "unzip" });
    if cfg!(windows) { c.args(["-xOf"]).arg(file).arg("manifest.json") } else { c.args(["-p", "-qq"]).arg(file).arg("manifest.json") };
    let out = c.output();
    out.is_ok_and(|o| serde_json::from_slice::<Value>(&o.stdout).is_ok_and(|m| m["header"]["uuid"].as_str().is_some_and(|u| u.eq_ignore_ascii_case(menus::PACK))))
}
pub fn put_in(place: &Path, pack: &Path, kept: &Path) -> Answer<()> {
    let stage = dev::stage(kept);
    let done = (|| {
        dev::unpack(pack, &stage)?;
        let mut all = Vec::new();
        dev::found(&stage, 0, &mut all)?;
        let one = all.iter().find_map(|p| Some((p, dev::manifest(p).filter(|m| m["header"]["uuid"].as_str().is_some_and(|u| u.eq_ignore_ascii_case(menus::PACK)))?)));
        let (new, m) = one.ok_or("This file is not the HaveN Resource Pack, so I threw it away.")?;
        let home = place.join("resource_packs");
        std::fs::create_dir_all(&home).map_err(|_| "I couldn't write into com.mojang.".to_string())?;
        dev::settle(&home, new, "HaveN Resource Pack", &m, kept).map(|_| ())
    })();
    let _ = std::fs::remove_dir_all(&stage);
    done
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use std::process::Command;

    struct Room(PathBuf);
    impl Room {
        fn new(name: &str) -> Room {
            let p = std::env::temp_dir().join(format!("haven-vanilla-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(p.join("mojang/resource_packs")).unwrap();
            std::fs::create_dir_all(p.join("kept")).unwrap();
            Room(p)
        }
        fn list(&self) -> PathBuf { self.0.join("global_resource_packs.json") }
        fn place(&self) -> PathBuf { self.0.join("mojang") }
        fn pack(&self, at: &str, version: &str, more: &str) -> PathBuf {
            let p = self.0.join(at);
            std::fs::create_dir_all(&p).unwrap();
            std::fs::write(p.join("manifest.json"), format!(r#"{{"format_version":2,"header":{{"name":"HaveN Resource Pack","uuid":"{}","version":[{version}]}},"modules":[{{"type":"resources","uuid":"5f9d14e6-82b7-4a03-b6c1-7e30a9d4582f","version":[{version}]}}]{more}}}"#, menus::PACK)).unwrap();
            p
        }
        fn zipped(&self, version: &str) -> PathBuf {
            let (from, to) = (self.pack("new", version, r#","capabilities":["pbr"]"#), self.0.join("HaveN Resource Pack.mcpack"));
            assert!(Command::new("/usr/bin/ditto").args(["-c", "-k"]).arg(from).arg(&to).status().unwrap().success());
            to
        }
    }
    impl Drop for Room { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    fn news(v: &str) -> News { News { version: v.into(), sum: "a".repeat(64), size: 8_000_000 } }

    #[test]
    fn it_goes_in_on_and_off_and_leaves_the_others_alone() {
        let r = Room::new("turn");
        let now = |n: Option<News>| told(&r.place(), &r.list(), n);
        assert_eq!(now(Some(news("0.2.0"))), json!({ "there": false, "on": false, "version": null, "newer": "0.2.0", "light": false }));
        assert!(turn(&r.place(), &r.list(), true, &r.0).is_err() && !r.list().exists(), "what is not there can't be switched on");
        std::fs::write(r.list(), r#"[{"pack_id":"light","version":[1,0,0]}]"#).unwrap();
        put_in(&r.place(), &r.zipped("0,2,0"), &r.0.join("kept")).unwrap();
        turn(&r.place(), &r.list(), true, &r.0).unwrap();
        assert_eq!(now(Some(news("0.2.0"))), json!({ "there": true, "on": true, "version": "0.2.0", "newer": null, "light": true }));
        let list: Value = serde_json::from_slice(&std::fs::read(r.list()).unwrap()).unwrap();
        assert_eq!(list, json!([{ "pack_id": menus::PACK, "version": [0, 2, 0] }, { "pack_id": "light", "version": [1, 0, 0] }]));
        turn(&r.place(), &r.list(), false, &r.0).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&std::fs::read(r.list()).unwrap()).unwrap(), json!([{ "pack_id": "light", "version": [1, 0, 0] }]));
        // (a newer one takes its place, and the old one is kept)
        put_in(&r.place(), &r.zipped("0,2,1"), &r.0.join("kept")).unwrap();
        assert_eq!(now(Some(news("0.10.0")))["newer"], "0.10.0");
        assert_eq!((now(None)["version"].as_str(), std::fs::read_dir(r.place().join("resource_packs")).unwrap().count(), std::fs::read_dir(r.0.join("kept")).unwrap().count()), (Some("0.2.1"), 1, 1));
    }
    #[test]
    fn another_file_is_not_taken_and_a_makers_copy_is_left_alone() {
        let r = Room::new("other");
        let wrong = r.0.join("x.mcpack");
        assert!(is_it(&r.zipped("0,2,0")) && !is_it(&wrong));
        std::fs::create_dir_all(r.0.join("o")).unwrap();
        std::fs::write(r.0.join("o/manifest.json"), r#"{"format_version":2,"header":{"name":"o","uuid":"zz","version":[1,0,0]},"modules":[{"type":"resources","uuid":"y","version":[1,0,0]}]}"#).unwrap();
        assert!(Command::new("/usr/bin/ditto").args(["-c", "-k"]).arg(r.0.join("o")).arg(&wrong).status().unwrap().success());
        assert!(put_in(&r.place(), &wrong, &r.0.join("kept")).is_err() && std::fs::read_dir(r.place().join("resource_packs")).unwrap().count() == 0);
        r.pack("mojang/development_resource_packs/HaveN Resource Pack", "0,1,0", "");
        let now = told(&r.place(), &r.list(), Some(news("9.0.0")));
        assert_eq!((now["there"].clone(), now["newer"].clone(), now["light"].clone()), (json!(true), Value::Null, json!(false)));
    }
    #[test]
    fn only_a_whole_word_of_our_page_counts() {
        assert!(news("0.2.0").fits() && news("0.2.0").release().link.ends_with("/v0.2.0/HaveN-Resource-Pack-0.2.0.mcpack"));
        for bad in [News { version: "1.0/../x".into(), ..news("1.0.0") }, News { version: "1.0.0-b".into(), ..news("1.0.0") }, News { sum: "x".into(), ..news("1.0.0") }, News { size: MOST, ..news("1.0.0") }] {
            assert!(!bad.fits(), "{bad:?}");
        }
    }
}
