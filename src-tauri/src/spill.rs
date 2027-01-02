//! What a game can leave behind in the Mac's memory. The engine starts Minecraft from a disk that exists only in memory (717 MB), and puts it away when
//! the game ends. When something goes wrong then, it stays until the Mac is restarted: on 1 January 2027 one had been there for 17 hours, and a Mac with
//! 8 GB stuttered for the lack of it. So the launcher looks for such disks and puts them away. Only those: in memory, with the engine's own kind of name,
//! no program running from them, and older than ten minutes (another launcher could be starting a game at this very moment).

use std::process::Command;
use std::time::{Duration, SystemTime};

const OLD: Duration = Duration::from_secs(600);

/// the engine names them Xodus- and a long number of its own
fn ours(volume: &str) -> bool {
    volume.strip_prefix("/Volumes/Xodus-").is_some_and(|n| n.len() == 36 && n.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-'))
}
/// from hdiutil's list: the disks in memory with such a name that no program runs from: (the disk, where it is)
fn left(list: &str, programs: &str) -> Vec<(String, String)> {
    let mut found = vec![];
    for image in list.split("================================================") {
        if !image.lines().any(|l| l.split_once(':').is_some_and(|(k, v)| k.trim() == "image-path" && v.trim().starts_with("ram://"))) {
            continue;
        }
        let disks: Vec<Vec<&str>> = image.lines().filter(|l| l.starts_with("/dev/disk")).map(|l| l.split('\t').map(str::trim).collect()).collect();
        let (Some(disk), Some(at)) = (disks.first().and_then(|d| d.first()), disks.iter().filter_map(|d| d.last()).find(|v| v.starts_with("/Volumes/"))) else { continue };
        if ours(at) && !programs.contains(&format!("{at}/")) {
            found.push((disk.to_string(), at.to_string()));
        }
    }
    found
}
/// puts them away. How many there were
pub fn clean() -> usize {
    older(OLD)
}
fn older(than: Duration) -> usize {
    let run = |args: &[&str]| crate::safe::output(Command::new("/usr/bin/hdiutil").args(args), Duration::from_secs(20)).ok().filter(|o| o.status.success());
    let Some(list) = run(&["info"]) else { return 0 };
    let all = left(&String::from_utf8_lossy(&list.stdout), &crate::meter::programs());
    let old = |at: &str| std::fs::metadata(at).and_then(|m| m.created()).ok().and_then(|t| SystemTime::now().duration_since(t).ok()).is_some_and(|d| d > than);
    // (never by force: if something is still open there, macOS says no, and it stays)
    all.iter().filter(|(disk, at)| old(at) && run(&["detach", disk]).is_some()).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    const LINE: &str = "================================================\n";

    #[test]
    fn only_what_a_game_left_behind() {
        let id = "05f77325-0802-4fe1-b586-cbd6be25f749";
        let image = |path: &str, volume: &str| format!("{LINE}image-path      : {path}\nimage-type      : read/write\n/dev/disk4\tGUID\t\n/dev/disk4s1\tApple_HFS\t{volume}\n");
        let (mine, a) = (format!("/Volumes/Xodus-{id}"), |l: &str, p: &str| left(l, p));
        assert_eq!(a(&image("ram://1467704", &mine), " 7 /sbin/launchd\n"), vec![("/dev/disk4".to_string(), mine.clone())]);
        assert_eq!(a(&format!("{LINE}image-path : ram://9\n/dev/disk7\t\t{mine}\n"), ""), vec![("/dev/disk7".to_string(), mine.clone())], "a disk without parts");
        assert!(a(&image("ram://1467704", &mine), &format!(" 9 {mine}/BedrockOnMacOS/Minecraft.Windows.exe\n")).is_empty(), "a game runs from it");
        for (path, volume) in [("/Users/x/some.dmg", mine.as_str()), ("ram://9", "/Volumes/My Disk"), ("ram://9", "/Volumes/Xodus-"), ("ram://9", "/Volumes/Xodus-../../../../../../../etc/passwd/xxx"), ("ram://9", "")] {
            assert!(a(&image(path, volume), "").is_empty(), "{path} {volume}");
        }
        assert!(a("", "").is_empty());
    }
    /// cargo test real_spill -- --ignored --nocapture
    #[test]
    #[ignore = "looks at this Mac, and puts away what a game left"]
    fn real_spill() {
        println!("put away of the old ones: {}, of all: {}", clean(), older(Duration::ZERO));
    }
}
