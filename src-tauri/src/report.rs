//! A file about the last start, for whoever helps when something is wrong. Everything that could say who the player is, or let
//! somebody in, is taken out first; it lies in Downloads, can be read by everybody, and is sent nowhere.

use serde_json::Value;
use std::path::Path;

/// lines that talk about a sign-in are not worth the risk
const SECRET: [&str; 14] = ["token", "authoriz", "password", "secret", "gamertag", "xuid", "cookie", "credential", "refresh", "email", "e-mail", "bearer", "xbl3", "msa"];

pub fn clean(text: &str, names: &[&str]) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let low = line.to_lowercase();
        if SECRET.iter().any(|s| low.contains(s)) {
            continue;
        }
        let mut line = line.to_string();
        for name in names.iter().filter(|n| n.chars().count() > 2) {
            line = swap(&line, name);
        }
        out.push_str(&hide(&line));
        out.push('\n');
    }
    out
}
/// a name, whatever its capitals
fn swap(line: &str, name: &str) -> String {
    let (low, find) = (line.to_ascii_lowercase(), name.to_ascii_lowercase());
    let (mut out, mut at) = (String::new(), 0);
    while let Some(k) = low[at..].find(&find) {
        out.push_str(&line[at..at + k]);
        out.push_str("(player)");
        at += k + find.len();
    }
    out + &line[at..]
}
/// long codes, long numbers and addresses
fn hide(line: &str) -> String {
    let part = |c: char| c.is_ascii_alphanumeric() || "+=_-.@:".contains(c);
    let (mut out, mut word) = (String::new(), String::new());
    for c in line.chars().chain(['\n']) {
        if part(c) {
            word.push(c);
            continue;
        }
        let digits = word.split(|c: char| !c.is_ascii_digit()).map(str::len).max().unwrap_or(0);
        let runs = word.split(|c: char| !c.is_ascii_alphanumeric() && !"+_-".contains(c)).any(|r| r.len() >= 20 && r.chars().any(|c| c.is_ascii_digit()) && r.chars().any(|c| c.is_ascii_alphabetic()) || r.len() >= 40);
        let four = word.split([':', '=']).any(|w| { let p: Vec<_> = w.split('.').collect(); p.len() == 4 && p.iter().all(|n| (1..=3).contains(&n.len()) && n.chars().all(|c| c.is_ascii_digit())) });
        let six = word.matches(':').count() >= 4 && word.chars().all(|c| c.is_ascii_hexdigit() || c == ':');
        let mail = word.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.'));
        out.push_str(if digits >= 9 || runs || four || six || mail { "(hidden)" } else { &word });
        word.clear();
        if c != '\n' {
            out.push(c);
        }
    }
    out
}

/// writes it, and tells its name
pub fn write(downloads: &Path, logs: &Path, about: &Value, names: &[&str]) -> Result<String, String> {
    let last = std::fs::read_dir(logs).ok().into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "log")).max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());
    let log = last.and_then(|p| std::fs::read(p).ok()).map(|b| String::from_utf8_lossy(&b).to_string()).unwrap_or_default();
    let lines: Vec<&str> = log.lines().collect();
    // (how it began and how it ended)
    let told = if lines.len() > 700 { [&lines[..300], &["..."], &lines[lines.len() - 400..]].concat() } else { lines };
    let text = format!("HaveN Launcher report. Names, accounts, addresses and codes were taken out. Read it before you send it to anybody.\n\n{}\n\n---- the last start ----\n{}", clean(&serde_json::to_string_pretty(about).unwrap_or_default(), names), clean(&told.join("\n"), names));
    let name = (1..1000).map(|k| if k == 1 { "HaveN report.txt".to_string() } else { format!("HaveN report {k}.txt") }).find(|n| !downloads.join(n).exists()).ok_or("Your Downloads folder is full of reports.")?;
    std::fs::write(downloads.join(&name), text).map_err(|_| "I couldn't write into your Downloads folder.".to_string())?;
    Ok(name)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn nothing_private_stays() {
        let log = "Prefix /Users/alex/Library/x of Alex\nxuid 2535412345678901 here\nname Steve The 2nd joined\nip 192.168.1.20 and fe80:1:2:3:4:5\nmail someone@example.com\nkey eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9abc\nid 2535412345678901\nAuthorization: XBL3.0 x=1;2\npresentedLatencyMeanMs=12.5 version 1.26.71.1 ran 60 fps at 12:30:15\nfps 59.94 frame 16.7";
        let out = clean(log, &["alex", "Steve The 2nd", ""]);
        for bad in ["alex", "Alex", "Steve", "2535", "192.168", "fe80", "someone", "eyJ", "XBL", "xuid"] {
            assert!(!out.contains(bad), "{bad} in {out}");
        }
        assert!(out.contains("presentedLatencyMeanMs=12.5") && out.contains("/Users/(player)/Library/x") && out.contains("60 fps at 12:30:15") && out.contains("fps 59.94 frame 16.7"), "{out}");
    }

    /// with this Mac's real last start: cargo test real_report -- --ignored --nocapture
    #[test]
    #[ignore = "needs Blockintosh"]
    fn real_report() {
        let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap());
        let room = std::env::temp_dir().join(format!("haven-report-real-{}", std::process::id()));
        std::fs::create_dir_all(&room).unwrap();
        let me = crate::engine::Engine::installed().unwrap().session().unwrap();
        let (who, user) = (me["name"].as_str().unwrap_or("").to_string(), home.file_name().unwrap().to_string_lossy().to_string());
        let name = write(&room, &home.join("Library/Application Support/BedrockOnMacOS/logs/launches"), &serde_json::json!({ "page": me }), &[&user, &who]).unwrap();
        let text = std::fs::read_to_string(room.join(name)).unwrap();
        let low = text.to_lowercase();
        assert!(!who.is_empty() && !low.contains(&who.to_lowercase()) && !low.contains(&user.to_lowercase()));
        assert!(!text.split(|c: char| !c.is_ascii_digit()).any(|n| n.len() >= 9) && !text.contains("@gmail"));
        println!("{} lines, {} hidden, {} (player)\n{}", text.lines().count(), text.matches("(hidden)").count(), text.matches("(player)").count(), text.lines().skip(60).step_by(9).take(45).map(|l| l.chars().take(150).collect::<String>()).collect::<Vec<_>>().join("\n"));
        std::fs::remove_dir_all(&room).unwrap();
    }

    #[test]
    fn is_written_beside_the_older_ones() {
        let room = std::env::temp_dir().join(format!("haven-report-{}", std::process::id()));
        std::fs::create_dir_all(room.join("logs")).unwrap();
        std::fs::write(room.join("logs/a.log"), "Minecraft of alex\n").unwrap();
        let about = serde_json::json!({ "mac": "Apple M4", "game": "1.26.71" });
        assert_eq!(write(&room, &room.join("logs"), &about, &["alex"]).unwrap(), "HaveN report.txt");
        assert_eq!(write(&room, &room.join("logs"), &about, &["alex"]).unwrap(), "HaveN report 2.txt");
        let text = std::fs::read_to_string(room.join("HaveN report.txt")).unwrap();
        assert!(text.contains("Apple M4") && text.contains("Minecraft of (player)"));
        std::fs::remove_dir_all(&room).unwrap();
    }
}
