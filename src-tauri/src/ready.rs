//! What makes Minecraft slow before it even starts, said while there is still time to do something about it. It only looks.

use crate::sensors;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::process::Command;

fn read(program: &str, args: &[&str]) -> String {
    crate::safe::output(Command::new(program).args(args), std::time::Duration::from_secs(20)).map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default()
}
const GB: u64 = 1 << 30;

/// what Minecraft takes: 2.4 GB for itself in a quiet world, and 0.7 GB for the disk in memory that it starts from (measured 1 January 2027). With less than that
/// the Mac moves memory to its disk and back while one plays, and then the game stands still: with 1.5 GB less, 6 stands a minute instead of 2
const NEEDS: u64 = 7 * GB / 2;

/// the other apps that hold more than `least`, each with all its helpers together, the biggest first
fn biggest(list: &str, least: u64, held: impl Fn(i32) -> Option<u64>) -> Vec<(String, u64)> {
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
    let mut all: Vec<_> = all.into_iter().filter(|(_, m)| *m > least).collect();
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
    /// how much of it macOS could give to a game
    spare: u64,
    apps: Vec<(String, u64)>,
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
    if s.memory >= 2 || s.spare < NEEDS {
        let names: Vec<&str> = s.apps.iter().take(2).map(|(n, _)| n.as_str()).collect();
        let help = if names.is_empty() { "Close what you don't need.".into() } else { format!("Closing {} helps most.", names.join(" and ")) };
        say.push(json!({ "text": format!("Your Mac's memory is nearly full. {help}"), "fix": "memory" }));
    }
    say
}

/// what is free on the disk (if macOS doesn't say: enough)
fn free() -> u64 {
    crate::disk::room().map_or(u64::MAX, |r| r.0)
}
/// said before a big download, and not after it
pub fn room_for(gb: u64) -> Result<(), String> {
    enough(free(), gb)
}
fn enough(free: u64, gb: u64) -> Result<(), String> {
    if free >= gb * GB { Ok(()) } else { Err(format!("Your disk is nearly full: {} GB are free, and I need {gb} GB. Make some room and try again.", free / GB)) }
}

pub fn look() -> Vec<Value> {
    let memory = sensors::system::<u32>(c"kern.memorystatus_vm_pressure_level").max(1);
    let spare = spare();
    words(&Seen {
        low_power: sensors::heat().1,
        battery: sensors::battery().filter(|b| !b.plugged).map(|b| b.percent as u32),
        free: free(),
        memory,
        spare,
        // (which apps are the biggest is only worth asking when memory is short)
        apps: if memory >= 2 || spare < NEEDS { biggest(&crate::meter::programs(), GB / 2, crate::meter::held) } else { vec![] },
    })
}

/// how much memory macOS could give to a game: its own count, in hundredths. (If it doesn't say: enough)
fn spare() -> u64 {
    match sensors::system::<u32>(c"kern.memorystatus_level") {
        0 => u64::MAX,
        n => sensors::system::<u64>(c"hw.memsize") / 100 * n as u64,
    }
}

/// the open apps that take the most memory, for the page "my mac"
#[tauri::command]
pub async fn apps() -> Result<Value, String> {
    crate::off_main(|| {
        let all = biggest(&crate::meter::programs(), 150 << 20, crate::meter::held);
        Ok(json!({ "spare": spare().min(sensors::system::<u64>(c"hw.memsize")), "apps": all.iter().take(6).map(|(name, size)| json!({ "name": name, "size": size })).collect::<Vec<_>>() }))
    })
    .await
}
/// the program of an app itself, not one of its helpers
fn itself(list: &str, name: &str) -> Option<i32> {
    list.lines().find_map(|line| {
        let (pid, path) = line.trim().split_once(' ')?;
        let (_, rest) = path.split_once("/Applications/")?;
        let (app, inside) = rest.split_once(".app/")?;
        (app.rsplit('/').next() == Some(name) && inside.strip_prefix("Contents/MacOS/").is_some_and(|p| !p.contains('/'))).then(|| pid.parse().ok())?
    })
}
/// asks an app to close, as Command + Q does: what is not saved, it asks about itself. Only one from the list above
#[tauri::command]
pub async fn app_close(name: String) -> Result<(), String> {
    crate::off_main(move || {
        let list = crate::meter::programs();
        let pid = biggest(&list, 0, crate::meter::held).iter().any(|(n, _)| *n == name).then(|| itself(&list, &name)).flatten().ok_or(format!("{name} is not open any more."))?;
        use objc2::{class, msg_send, runtime::AnyObject};
        // SAFETY: both are AppKit's own, and may be asked from any thread
        let went = unsafe {
            let app: *mut AnyObject = msg_send![class!(NSRunningApplication), runningApplicationWithProcessIdentifier: pid];
            app.as_ref().is_some_and(|a| msg_send![a, terminate])
        };
        if went { Ok(()) } else { Err(format!("{name} did not want to close. Please close it yourself.")) }
    })
    .await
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
        let fine = Seen { low_power: false, battery: Some(80), free: 60 * GB, memory: 1, spare: 5 * GB, apps: vec![("Brave Browser".into(), 3 * GB)] };
        assert!(words(&fine).is_empty());
        let bad = words(&Seen { low_power: true, battery: Some(9), free: 2 * GB, memory: 2, spare: 5 * GB, apps: vec![("Brave Browser".into(), 3 * GB), ("Discord".into(), GB), ("Notes".into(), GB)] });
        assert_eq!(bad.len(), 4);
        assert_eq!(bad[3]["text"], "Your Mac's memory is nearly full. Closing Brave Browser and Discord helps most.");
        // (macOS says "enough", and yet a game would not fit)
        let short = words(&Seen { spare: 2 * GB, apps: vec![], ..fine });
        assert_eq!((short.len(), &short[0]["fix"]), (1, &json!("memory")));
        assert!(bad[1]["text"].as_str().unwrap().contains("9%"));
    }

    #[test]
    fn a_full_disk_is_said_before_the_download() {
        assert!(enough(6 * GB, 6).is_ok());
        assert_eq!(enough(4 * GB + 5, 6).unwrap_err(), "Your disk is nearly full: 4 GB are free, and I need 6 GB. Make some room and try again.");
    }

    #[test]
    fn reads_what_macos_says() {
        let list = "  1 /sbin/launchd\n 20 /Applications/Brave Browser.app/Contents/MacOS/Brave Browser\n 21 /Applications/Brave Browser.app/Contents/Frameworks/x.app/Contents/MacOS/Helper\n 30 /Applications/Blockintosh.app/Contents/x\n 40 /Applications/Utilities/Terminal.app/Contents/MacOS/Terminal\n 50 /Users/a/Applications/Small.app/Contents/MacOS/Small";
        let held = |pid| Some(if pid == 50 { 5 } else { GB * pid as u64 });
        assert_eq!(biggest(list, GB / 2, held), vec![("Brave Browser".to_string(), 41 * GB), ("Terminal".into(), 40 * GB)].into_iter().collect::<Vec<_>>());
    }

    #[test]
    fn finds_the_app_and_not_its_helper() {
        let list = " 21 /Applications/Brave Browser.app/Contents/Frameworks/x.app/Contents/MacOS/Helper\n 20 /Applications/Brave Browser.app/Contents/MacOS/Brave Browser\n 9 /usr/bin/Discord\n 31 /Applications/Discord.app/Contents/MacOS/sub/Discord\n";
        assert_eq!((itself(list, "Brave Browser"), itself(list, "Discord"), itself(list, "x"), itself("", "")), (Some(20), None, None, None));
    }

    #[test]
    fn knows_when_it_is_xbox() {
        let one = |name: &str, state: &str| format!("<ServiceStatus><CoreServices><Category><Id>23</Id><Name>{name}</Name><Status><Name>{state}</Name><Id>1</Id></Status><Scenarios></Scenarios></Category></CoreServices></ServiceStatus>");
        assert!(!broken(&one("Account &amp; profile", "None")) && !broken(&one("Cloud gaming", "Impacted")) && !broken("") && !broken("<html>"));
        assert!(broken(&one("Account &amp; profile", "Impacted")));
    }

    /// open Chess, then: cargo test real_close -- --ignored --nocapture
    #[test]
    #[ignore = "closes an app on this Mac"]
    fn real_close() {
        let ask = |name: &str| tauri::async_runtime::block_on(app_close(name.into()));
        assert_eq!(ask("Chess"), Ok(()));
        std::thread::sleep(std::time::Duration::from_secs(3));
        assert_eq!(ask("Chess").unwrap_err(), "Chess is not open any more.");
        assert!(ask("launchd").is_err() && ask("Finder").is_err() && ask("HaveN Launcher").is_err());
    }

    /// cargo test real_ready -- --ignored --nocapture
    #[test]
    #[ignore = "looks at this Mac"]
    fn real_ready() {
        println!("{:#?} | xbox down: {}", look(), xbox_down());
    }
}
