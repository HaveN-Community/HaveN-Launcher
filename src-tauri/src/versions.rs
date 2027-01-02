//! Every Minecraft there was, and the previews of the one that comes next: only to look at. The page gets numbers, names and days, never an address to
//! load one from: old versions stay locked, for the realm works with the newest one only. Asked anew each time, and the last answer is kept for a day without internet.
use crate::{off_main, safe, Answer};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

/// every version with its packages (the list the engine gets Minecraft from), and Mojang's own notes: what a version is called, and its day
const LIST: &str = "https://raw.githubusercontent.com/MinecraftBedrockArchiver/GdkLinks/master/urls.json";
const NOTES: &str = "https://launchercontent.mojang.com/v2/bedrockPatchNotes.json";

fn file() -> PathBuf {
    safe::folder().join("versions.json")
}
fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
fn get(from: &str) -> Option<Value> {
    let out = safe::output(crate::tools::program("curl").args(["-q", "-fsSL", "-m", "12", "--max-filesize", "4000000", "--proto", "=https", "--proto-redir", "=https", "--", from]), Duration::from_secs(15)).ok()?;
    out.status.success().then(|| serde_json::from_slice(&out.stdout).ok()).flatten()
}

/// 1.26.71.1 as four numbers. None: that is no version
fn parts(version: &str) -> Option<[u32; 4]> {
    let all: Vec<u32> = version.split('.').map(|p| p.parse().ok().filter(|_| p.len() < 6 && p.bytes().all(|b| b.is_ascii_digit()))).collect::<Option<_>>()?;
    (2..=4).contains(&all.len()).then(|| [0, 1, 2, 3].map(|k| all.get(k).copied().unwrap_or(0)))
}
fn text(p: [u32; 4]) -> String {
    format!("{}.{}.{}", p[0], p[1], p[2])
}

/// the versions of one kind, the newest first, each with an address of its package (only Microsoft's own ones)
fn kind(list: &Value, which: &str) -> Vec<(String, Option<String>)> {
    let good = |u: &&str| {
        let host = u.strip_prefix("http://").or_else(|| u.strip_prefix("https://")).and_then(|r| r.split('/').next()).unwrap_or("");
        host.ends_with(".xboxlive.com") && u.len() < 600 && u.bytes().all(|b| b.is_ascii_alphanumeric() || b"/:._-".contains(&b))
    };
    let mut all: Vec<_> = list[which].as_object().into_iter().flatten().filter_map(|(v, urls)| Some((parts(v)?, v.clone(), urls.as_array()?.iter().filter_map(Value::as_str).find(good).map(String::from)))).collect();
    all.sort_by_key(|(p, ..)| std::cmp::Reverse(*p));
    all.into_iter().take(400).map(|(_, v, u)| (v, u)).collect()
}

/// what Mojang wrote about a version: its name, if it has one ("The Deep Freeze"), and its day
struct Note {
    name: Option<String>,
    day: String,
}
fn notes(told: &Value) -> BTreeMap<[u32; 4], Note> {
    let one = |e: &Value| {
        if e["patchNoteType"].as_str().is_some_and(|t| t != "retail") {
            return None;
        }
        // (since 2026 Mojang writes 26.70 where the game itself says 1.26.70)
        let v = e["version"].as_str()?;
        let p = parts(v).map(|p| if p[0] > 1 { [1, p[0], p[1], p[2]] } else { p })?;
        let day = e["date"].as_str()?.get(..10).filter(|d| d.bytes().all(|b| b.is_ascii_digit() || b == b'-'))?.to_string();
        let name = e["title"].as_str().and_then(|t| t.split_once(" - ")).map(|(_, n)| n.trim().chars().take(50).collect::<String>()).filter(|n| !n.is_empty());
        Some(([p[0], p[1], p[2], 0], Note { name, day }))
    };
    told["entries"].as_array().into_iter().flatten().filter_map(one).collect()
}

/// all of them in one list: the previews that are newer than the newest version, and every version there was. made: the day a preview's package was made
fn told(list: &Value, notes_: &Value, made: &BTreeMap<String, String>) -> Value {
    let (release, notes) = (kind(list, "release"), notes(notes_));
    let three = |p: [u32; 4]| [p[0], p[1], p[2], 0];
    let newest = release.first().and_then(|(v, _)| parts(v)).map(three).unwrap_or([0; 4]);
    let next: Vec<Value> = kind(list, "preview").iter().filter(|(v, _)| parts(v).is_some_and(|p| three(p) > newest)).take(MOST).map(|(v, _)| json!({ "version": v, "made": made.get(v) })).collect();
    let mut all: BTreeMap<[u32; 4], String> = release.iter().filter_map(|(v, _)| Some((parts(v)?, v.clone()))).collect();
    let there: BTreeSet<[u32; 4]> = all.keys().map(|p| three(*p)).collect();
    // (older than the list of packages goes: Mojang's notes still know them)
    all.extend(notes.keys().filter(|p| !there.contains(*p)).map(|p| (*p, text(*p))));
    let all: Vec<Value> = all.iter().rev().map(|(p, v)| {
        let own = notes.get(&three(*p));
        // (a small one in between has no note of its own: then it is told which big one it repairs)
        let of = own.is_none().then(|| notes.range([p[0], p[1], p[2] / 10 * 10, 0]..three(*p)).next_back()).flatten();
        json!({ "version": v, "name": own.and_then(|n| n.name.clone()), "day": own.map(|n| n.day.clone()), "small": own.is_none() || p[2] % 10 > 0 && own.is_some_and(|n| n.name.is_none()),
            "of": of.map(|(p, n)| n.name.clone().unwrap_or(text(*p))), "year": own.or(of.map(|(_, n)| n)).map(|n| n.day[..4].to_string()) })
    }).collect();
    json!({ "next": next, "all": all })
}

const MOST: usize = 12;
/// the day the packages of these were made: only their heads are asked, never the packages (1.7 GB each)
fn days(of: &[(String, String)]) -> BTreeMap<String, String> {
    let ask = || {
        let mut c = crate::tools::program("curl").args(["-q", "-sI", "-Z", "--parallel-max", "6", "-m", "8", "--proto", "=http,https", "-w", "%{http_code}|%header{last-modified}|%{url}\n", "-K", "-"])
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
        let lines: String = of.iter().map(|(_, u)| format!("url = \"{u}\"\noutput = \"/dev/null\"\n")).collect();
        c.stdin.take()?.write_all(lines.as_bytes()).ok()?;
        Some(String::from_utf8_lossy(&c.wait_with_output().ok()?.stdout).into_owned())
    };
    if of.is_empty() {
        return BTreeMap::new();
    }
    let said = ask().unwrap_or_default();
    said.lines().filter_map(|l| {
        let mut l = l.splitn(3, '|');
        let (code, day, url) = (l.next()?, l.next()?.trim(), l.next()?);
        let version = of.iter().find(|(_, u)| u == url)?.0.clone();
        (code == "200" && (20..40).contains(&day.len())).then(|| (version, day.to_string()))
    }).collect()
}

fn look(file: &Path) -> Answer<Value> {
    let kept: Value = safe::read(file).unwrap_or_default();
    let (list, notes) = std::thread::scope(|s| {
        let notes = s.spawn(|| get(NOTES));
        (get(LIST), notes.join().ok().flatten())
    });
    let live = list.as_ref().is_some_and(|l| !kind(l, "release").is_empty());
    if !live && kept["told"]["all"].as_array().is_none_or(Vec::is_empty) {
        return Err("I can't get the list right now. Please look at your internet.".into());
    }
    if !live {
        return Ok(json!({ "live": false, "at": kept["at"], "next": kept["told"]["next"], "all": kept["told"]["all"] }));
    }
    let list = list.unwrap_or_default();
    // (names and days don't change: those from last time do when Mojang's page is away)
    let notes = notes.filter(|n| n["entries"].is_array()).unwrap_or_else(|| kept["notes"].clone());
    let mut made: BTreeMap<String, String> = serde_json::from_value(kept["made"].clone()).unwrap_or_default();
    let new: Vec<(String, String)> = kind(&list, "preview").into_iter().take(MOST).filter(|(v, _)| !made.contains_key(v)).filter_map(|(v, u)| Some((v, u?))).collect();
    made.extend(days(&new));
    let told = told(&list, &notes, &made);
    // (only what is used of the notes: the rest is long texts)
    let few: Vec<Value> = notes["entries"].as_array().into_iter().flatten().map(|e| json!({ "version": e["version"], "title": e["title"], "date": e["date"], "patchNoteType": e["patchNoteType"] })).collect();
    let at = now();
    let _ = safe::keep(file, &json!({ "at": at, "told": told, "notes": { "entries": few }, "made": made }));
    Ok(json!({ "live": true, "at": at, "next": told["next"], "all": told["all"] }))
}

#[tauri::command]
pub async fn versions() -> Answer<Value> {
    off_main(|| look(&file())).await
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use std::process::Command;

    fn lists() -> (Value, Value) {
        let url = |v: &str| json!([format!("http://assets1.xboxlive.com/Z/a/{v}/Microsoft.x_{v}_x64.msixvc")]);
        (json!({
            "release": { "1.26.71.1": url("a"), "1.26.70.3": url("b"), "1.26.65.1": url("c"), "1.26.60.5": url("d"), "1.26.9.1": url("e"), "1.26.113.1": ["http://evil.example/x.msixvc"], "bad": url("f"), "1.2.x": url("g") },
            "preview": { "1.26.114.20": url("p"), "1.27.0.9": url("q"), "1.27.0.22": url("r"), "1.26.60.20": url("s"), "1.26.113.30": url("t") }
        }), json!({ "entries": [
            { "title": "26.70 - The Deep Freeze", "version": "26.70", "patchNoteType": "retail", "date": "2026-12-08" },
            { "title": "Minecraft: Bedrock Edition 26.60 Changelog", "version": "26.60", "date": "2026-10-27T15:00:00.000Z" },
            { "title": "1.20.51 Update", "version": "1.20.51", "date": "2023-12-14" },
            { "title": "1.20.0 Update - Trails & Tales", "version": "1.20.0", "date": "2023-06-07" },
            { "title": "a test", "version": "99.0", "patchNoteType": "preview", "date": "2026-12-09" },
            { "title": "no day", "version": "1.1.1" }
        ] }))
    }

    #[test]
    fn every_version_has_its_place_and_its_name() {
        let (list, notes) = lists();
        let t = told(&list, &notes, &BTreeMap::from([("1.27.0.22".into(), "Mon, 07 Dec 2026 19:25:25 GMT".into())]));
        let of = |k: &str| t[k].as_array().unwrap().iter().map(|v| v["version"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        // (by number and not by letter, and a preview of a version that is out is no coming one any more)
        assert_eq!(of("next"), ["1.27.0.22", "1.27.0.9", "1.26.114.20"]);
        assert_eq!((t["next"][0]["made"].is_string(), t["next"][1]["made"].is_null()), (true, true));
        assert_eq!(of("all"), ["1.26.113.1", "1.26.71.1", "1.26.70.3", "1.26.65.1", "1.26.60.5", "1.26.9.1", "1.20.51", "1.20.0"]);
        let one = |v: &str| t["all"].as_array().unwrap().iter().find(|x| x["version"] == v).unwrap().clone();
        assert_eq!((one("1.26.70.3")["name"].as_str(), one("1.26.70.3")["day"].as_str(), one("1.26.70.3")["small"].as_bool()), (Some("The Deep Freeze"), Some("2026-12-08"), Some(false)));
        assert_eq!((one("1.26.71.1")["of"].as_str(), one("1.26.71.1")["day"].as_str(), one("1.26.71.1")["year"].as_str()), (Some("The Deep Freeze"), None, Some("2026")));
        assert_eq!((one("1.26.65.1")["of"].as_str(), one("1.26.60.5")["name"].as_str(), one("1.26.60.5")["small"].as_bool()), (Some("1.26.60"), None, Some(false)));
        assert_eq!((one("1.20.51")["small"].as_bool(), one("1.20.0")["name"].as_str(), one("1.26.9.1")["of"].is_null()), (Some(true), Some("Trails & Tales"), true));
        // (nobody gets an address to load an old one from)
        assert!(!t.to_string().contains("http"));
        assert!(kind(&list, "release").iter().all(|(_, u)| u.as_ref().is_none_or(|u| u.contains(".xboxlive.com/"))));
    }

    #[test]
    fn nonsense_is_an_empty_list() {
        for bad in [json!(null), json!([1, 2]), json!({ "release": [1], "preview": { "1.2.3.4": 7 } }), json!({ "release": { "1.99999999999.1": [] } })] {
            assert_eq!(told(&bad, &bad, &BTreeMap::new()), json!({ "next": [], "all": [] }));
        }
        assert_eq!(notes(&json!({ "entries": [{ "title": "é", "version": "1.2.3", "date": "2026-é1-01" }] })).len(), 0);
        assert!(["", "1", "1.2.3.4.5", "1.-2", "1.+2", "v1.2"].iter().all(|v| parts(v).is_none()));
    }

    #[test]
    #[ignore = "asks the real lists"]
    fn the_real_ones() {
        let f = std::env::temp_dir().join(format!("haven-versions-{}.json", std::process::id()));
        for _ in 0..2 {
            let t = std::time::Instant::now();
            let v = look(&f).unwrap();
            println!("live {} after {:.2} s, {} coming, {} in all, {} bytes kept", v["live"], t.elapsed().as_secs_f64(), v["next"].as_array().unwrap().len(), v["all"].as_array().unwrap().len(), f.metadata().unwrap().len());
            for x in v["next"].as_array().unwrap().iter().chain(v["all"].as_array().unwrap().iter().take(40)) {
                println!("{x}");
            }
            assert!(v["live"] == true && v["all"].as_array().unwrap().len() > 60);
            assert!(v["next"].as_array().unwrap().iter().all(|x| x["made"].is_string()));
        }
        safe::forget(&f);
    }
}
