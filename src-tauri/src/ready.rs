//! What makes Minecraft slow before it even starts, said while there is still time to do something about it. It only looks.

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::process::Command;

fn read(program: &str, args: &[&str]) -> String {
    Command::new(program).args(args).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default()
}
const GB: u64 = 1 << 30;

/// the biggest other apps, each with all its helpers together
fn biggest(list: &str, held: impl Fn(i32) -> Option<u64>) -> Vec<(String, u64)> {
    let mut all: BTreeMap<String, u64> = BTreeMap::new();
    for line in list.lines() {
        let Some((pid, path)) = line.trim().split_once(' ') else { continue };
        // (only what sits in an Applications folder: nobody can close a part of macOS)
        let Some(name) = path.split_once("/Applications/").and_then(|(_, rest)| rest.split_once(".app/")).map(|(app, _)| app.rsplit('/').next().unwrap_or(app)) else { continue };
        if ["Blockintosh", "HaveN Launcher"].contains(&name) {
            continue;
        }
        *all.entry(name.into()).or_default() += pid.parse().ok().and_then(&held).unwrap_or(0);
    }
    let mut all: Vec<_> = all.into_iter().filter(|(_, m)| *m > GB / 2).collect();
    all.sort_by_key(|(_, m)| std::cmp::Reverse(*m));
    all
}

struct Seen {
    low_power: bool,
    /// how full it is, when the Mac is not plugged in
    battery: Option<u32>,
    free: u64,
    /// macOS's own word for it: 1 enough, 2 little, 4 very little
    memory: u32,
    apps: Vec<(String, u64)>,
}
fn battery(told: &str) -> Option<u32> {
    if !told.contains("Battery Power") {
        return None;
    }
    let (before, _) = told.split_once('%')?;
    before.rsplit(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

fn words(s: &Seen) -> Vec<Value> {
    let mut say = vec![];
    if s.low_power {
        say.push(json!({ "text": "Low power mode is on, so Minecraft gets fewer frames.", "fix": "battery" }));
    }
    if let Some(b) = s.battery.filter(|b| *b <= 20) {
        say.push(json!({ "text": format!("Your battery is at {b}%. Plug your Mac in before you play."), "fix": null }));
    }
    if s.free < 5 * GB {
        say.push(json!({ "text": format!("Your disk is nearly full: {} GB are free. Minecraft needs some room.", s.free / GB), "fix": "storage" }));
    }
    if s.memory >= 2 {
        let names: Vec<&str> = s.apps.iter().take(2).map(|(n, _)| n.as_str()).collect();
        say.push(json!({ "text": if names.is_empty() { "Your Mac's memory is nearly full. Close what you don't need.".into() } else { format!("Your Mac's memory is nearly full. Closing {} helps most.", names.join(" and ")) }, "fix": null }));
    }
    say
}

/// what is free on the disk (if macOS doesn't say: enough)
fn free() -> u64 {
    read("/bin/df", &["-k", "/System/Volumes/Data"]).lines().nth(1).and_then(|l| l.split_whitespace().nth(3)).and_then(|k| k.parse::<u64>().ok()).map_or(u64::MAX, |k| k * 1024)
}
/// said before a big download, and not after it
pub fn room_for(gb: u64) -> Result<(), String> {
    enough(free(), gb)
}
fn enough(free: u64, gb: u64) -> Result<(), String> {
    if free >= gb * GB { Ok(()) } else { Err(format!("Your disk is nearly full: {} GB are free, and I need {gb} GB. Make some room and try again.", free / GB)) }
}

pub fn look() -> Vec<Value> {
    words(&Seen {
        low_power: read("/usr/bin/pmset", &["-g"]).lines().any(|l| l.contains("lowpowermode") && l.trim().ends_with('1')),
        battery: battery(&read("/usr/bin/pmset", &["-g", "batt"])),
        free: free(),
        memory: read("/usr/sbin/sysctl", &["-n", "kern.memorystatus_vm_pressure_level"]).trim().parse().unwrap_or(1),
        apps: biggest(&read("/bin/ps", &["-axo", "pid=,comm="]), crate::meter::held),
    })
}

/// after a sign-in that failed: does Microsoft itself say that something is broken? Only then is it asked, and nothing about the player
pub fn xbox_down() -> bool {
    broken(&read("/usr/bin/curl", &["-fsm", "6", "https://xnotify.xboxlive.com/servicestatusv6/US/en-US"]))
}
fn broken(told: &str) -> bool {
    told.split("<Category>").skip(1).any(|c| {
        let inside = |from: &str, tag: &str| from.split_once(&format!("<{tag}>")).and_then(|(_, r)| r.split_once(&format!("</{tag}>"))).map(|(v, _)| v.to_string()).unwrap_or_default();
        let state = inside(&inside(c, "Status"), "Name");
        ["Account &amp; profile", "Store &amp; subscriptions"].contains(&inside(c, "Name").as_str()) && !["", "None", "Information"].contains(&state.as_str())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_only_what_is_wrong() {
        let fine = Seen { low_power: false, battery: Some(80), free: 60 * GB, memory: 1, apps: vec![("Brave Browser".into(), 3 * GB)] };
        assert!(words(&fine).is_empty());
        let bad = words(&Seen { low_power: true, battery: Some(9), free: 2 * GB, memory: 2, apps: vec![("Brave Browser".into(), 3 * GB), ("Discord".into(), GB), ("Notes".into(), GB)] });
        assert_eq!(bad.len(), 4);
        assert_eq!(bad[3]["text"], "Your Mac's memory is nearly full. Closing Brave Browser and Discord helps most.");
        assert!(bad[1]["text"].as_str().unwrap().contains("9%"));
    }

    #[test]
    fn a_full_disk_is_said_before_the_download() {
        assert!(enough(6 * GB, 6).is_ok());
        assert_eq!(enough(4 * GB + 5, 6).unwrap_err(), "Your disk is nearly full: 4 GB are free, and I need 6 GB. Make some room and try again.");
    }

    #[test]
    fn reads_what_macos_says() {
        assert_eq!(battery("Now drawing from 'Battery Power'\n -InternalBattery-0 (id=22544483)\t29%; discharging; 1:07 remaining"), Some(29));
        assert_eq!(battery("Now drawing from 'AC Power'\n -InternalBattery-0 (id=1)\t29%; charging;"), None);
        let list = "  1 /sbin/launchd\n 20 /Applications/Brave Browser.app/Contents/MacOS/Brave Browser\n 21 /Applications/Brave Browser.app/Contents/Frameworks/x.app/Contents/MacOS/Helper\n 30 /Applications/Blockintosh.app/Contents/x\n 40 /Applications/Utilities/Terminal.app/Contents/MacOS/Terminal\n 50 /Users/a/Applications/Small.app/Contents/MacOS/Small";
        let held = |pid| Some(if pid == 50 { 5 } else { GB * pid as u64 });
        assert_eq!(biggest(list, held), vec![("Brave Browser".to_string(), 41 * GB), ("Terminal".into(), 40 * GB)].into_iter().collect::<Vec<_>>());
    }

    #[test]
    fn knows_when_it_is_xbox() {
        let one = |name: &str, state: &str| format!("<ServiceStatus><CoreServices><Category><Id>23</Id><Name>{name}</Name><Status><Name>{state}</Name><Id>1</Id></Status><Scenarios></Scenarios></Category></CoreServices></ServiceStatus>");
        assert!(!broken(&one("Account &amp; profile", "None")) && !broken(&one("Cloud gaming", "Impacted")) && !broken("") && !broken("<html>"));
        assert!(broken(&one("Account &amp; profile", "Impacted")));
    }

    /// cargo test real_ready -- --ignored --nocapture
    #[test]
    #[ignore = "looks at this Mac"]
    fn real_ready() {
        println!("{:#?} | xbox down: {}", look(), xbox_down());
    }
}
