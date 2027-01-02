//! Texture packs to look at and add with one click. They come from Modrinth, a free page for packs that anybody may ask (docs.modrinth.com). They are made for
//! Minecraft Java, and java.rs turns them into Bedrock packs on this computer, as it does with a file the player drops. Only packs whose makers allow others to
//! change them are shown (Modrinth calls it open source). What is typed into the search goes to Modrinth, and nothing else about the player.

use crate::{off_main, safe, Answer};
use serde_json::{json, Value};
use sha2::{Digest, Sha512};
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter};

const DOOR: &str = "https://api.modrinth.com/v2/";
const FILES: &str = "https://cdn.modrinth.com/";
const ME: &str = concat!("HaveN-Community/HaveN-Launcher/", env!("CARGO_PKG_VERSION"));
const MOST: u64 = 200 << 20;
const AWAY: &str = "I can't reach the packs right now. Please try again in a moment.";

/// letters and numbers stay, the rest is written so that it means nothing in an address
fn plain(t: &str) -> String {
    t.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
fn curl(link: &str) -> Option<Vec<u8>> {
    let out = crate::tools::program("curl").args(["-q", "-fsSL", "-m", "20", "--proto", "=https", "--proto-redir", "=https", "--max-filesize", "8000000", "-A", ME, "--", link]).output().ok()?;
    out.status.success().then_some(out.stdout)
}
fn id(t: &str) -> bool {
    (1..=64).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_!.".contains(&b))
}
fn link(what: &str, from: usize) -> String {
    let facets = r#"[["project_type:resourcepack"],["open_source:true"],["categories:blocks"],["categories!=modded"],["categories!=core-shaders"],["categories!=models"]]"#;
    format!("{DOOR}search?limit=20&offset={}&index={}&facets={}&query={}", from.min(2000), if what.trim().is_empty() { "downloads" } else { "relevance" }, plain(facets), plain(what.trim()))
}
/// nothing that lets one see through stone: that is for cheating
fn fair(p: &Value) -> bool {
    let all = ["slug", "title", "description"].map(|k| p[k].as_str().unwrap_or("").to_lowercase().replace(['-', ' ', '_'], "")).join(" ");
    !["xray", "seethrough", "orevisible", "orefinder", "cheat"].iter().any(|w| all.contains(w))
}
/// what the page needs of Modrinth's answer, and only what is written as it should be
fn told(all: &Value) -> Vec<Value> {
    let text = |v: &Value, most: usize| v.as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(most).collect::<String>();
    all["hits"].as_array().into_iter().flatten().filter(|p| p["slug"].as_str().is_some_and(id) && fair(p)).map(|p| {
        let icon = p["icon_url"].as_str().filter(|i| i.starts_with(FILES));
        json!({ "id": p["slug"], "name": text(&p["title"], 60), "by": text(&p["author"], 40), "line": text(&p["description"], 140), "icon": icon, "many": p["downloads"].as_u64() })
    }).collect()
}
#[tauri::command]
pub async fn browse(what: String, from: usize) -> Answer<Vec<Value>> {
    off_main(move || {
        let what: String = what.chars().take(60).collect();
        let all: Value = curl(&link(&what, from)).and_then(|b| serde_json::from_slice(&b).ok()).ok_or(AWAY)?;
        Ok(told(&all))
    })
    .await
}

/// the file of its newest version: its address, its checksum, its name and how big it is
fn newest(all: &Value) -> Option<(String, String, String, u64)> {
    let f = all.as_array()?.iter().find_map(|v| { let f = v["files"].as_array()?; f.iter().find(|f| f["primary"] == true).or(f.first()) })?;
    let (url, sum, name, size) = (f["url"].as_str()?, f["hashes"]["sha512"].as_str()?, f["filename"].as_str()?, f["size"].as_u64()?);
    let name: String = name.chars().filter(|c| c.is_alphanumeric() || " -_.+()".contains(*c)).take(80).collect();
    (url.starts_with(FILES) && sum.len() == 128 && size <= MOST && name.to_lowercase().ends_with(".zip")).then(|| (url.into(), sum.to_lowercase(), name, size))
}
/// gets one. What comes back is the file, which then goes the way of every Java pack. The page hears "browse" with the percent
#[tauri::command]
pub async fn browse_get(app: AppHandle, pack: String) -> Answer<PathBuf> {
    static BUSY: AtomicBool = AtomicBool::new(false);
    struct Free;
    impl Drop for Free { fn drop(&mut self) { BUSY.store(false, Ordering::SeqCst); } }
    off_main(move || {
        if BUSY.swap(true, Ordering::SeqCst) { return Err("One moment, I'm getting another one.".into()); }
        let _free = Free;
        if !id(&pack) { return Err("There is no such pack.".into()); }
        let all: Value = curl(&format!("{DOOR}project/{pack}/version")).and_then(|b| serde_json::from_slice(&b).ok()).ok_or(AWAY)?;
        let (url, sum, name, size) = newest(&all).ok_or("This pack has no file I can use, or it is too big.")?;
        // (one at a time: the one from before is not needed any more)
        let room = safe::folder().join("found pack");
        let _ = std::fs::remove_dir_all(&room);
        std::fs::create_dir_all(&room).map_err(|_| "I couldn't save that.")?;
        let to = room.join(&name);
        let mut load = crate::tools::program("curl").args(["-q", "-fsSL", "--retry", "2", "--connect-timeout", "20", "--speed-limit", "200", "--speed-time", "60", "--proto", "=https", "--proto-redir", "=https", "--max-filesize", &MOST.to_string(), "-A", ME, "-o"]).arg(&to).arg("--").arg(&url).spawn().map_err(|_| AWAY)?;
        let went = loop {
            let _ = app.emit("browse", std::fs::metadata(&to).map_or(0, |m| (100 * m.len() / size.max(1)).min(100)));
            match load.try_wait() {
                Ok(Some(end)) => break end.success(),
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(250)),
                Err(_) => break false,
            }
        };
        let whole = || {
            let (mut f, mut h, mut part) = (std::fs::File::open(&to).ok()?, Sha512::new(), vec![0u8; 1 << 16]);
            loop { match f.read(&mut part).ok()? { 0 => break, n => h.update(&part[..n]) } }
            Some(h.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>())
        };
        if !went || whole().as_deref() != Some(sum.as_str()) {
            let _ = std::fs::remove_dir_all(&room);
            return Err("The download did not work. Please try again.".into());
        }
        Ok(to)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn asks_only_what_it_should() {
        let l = link(" blue & \"old\" ", 20);
        assert!(l.starts_with("https://api.modrinth.com/v2/search?limit=20&offset=20&index=relevance&facets=%5B%5B") && l.ends_with("&query=blue%20%26%20%22old%22"), "{l}");
        assert!(link("", 0).contains("index=downloads") && id("faithful-32x") && !id("../x") && !id(""));
    }
    #[test]
    fn takes_only_what_is_written_right() {
        let all = json!({ "hits": [{ "slug": "a-b", "title": "A\nB", "author": "me", "description": "x".repeat(900), "icon_url": "https://cdn.modrinth.com/data/a/icon.png", "downloads": 5 }, { "slug": "../evil" }, { "slug": "c", "icon_url": "https://elsewhere.com/i.png" }] });
        let t = told(&all);
        assert!(!fair(&json!({ "slug": "x-ray-ultimate" })) && !fair(&json!({ "title": "Ores", "description": "An X Ray pack" })) && fair(&json!({ "title": "Emissive Ores" })));
        assert_eq!((t.len(), &t[0]["name"], t[0]["line"].as_str().unwrap().len(), &t[1]["icon"]), (2, &json!("AB"), 140, &Value::Null));
        let file = |url: &str, name: &str, size: u64| json!([{ "files": [] }, { "files": [{ "url": url, "filename": name, "size": size, "primary": true, "hashes": { "sha512": "a".repeat(128) } }] }]);
        assert_eq!(newest(&file("https://cdn.modrinth.com/a.zip", "My/Pack: 1.zip", 9)).unwrap().2, "MyPack 1.zip");
        assert!(newest(&file("https://x.com/a.zip", "a.zip", 9)).is_none() && newest(&file("https://cdn.modrinth.com/a.jar", "a.jar", 9)).is_none() && newest(&file("https://cdn.modrinth.com/a.zip", "a.zip", 1 << 40)).is_none() && newest(&json!([])).is_none());
    }
}
