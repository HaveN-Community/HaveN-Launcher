//! Cinnabar (https://github.com/cinnabar-mc/cinnabar), a Bedrock game written from scratch in Rust that runs on the Mac by itself:
//! no Windows, no Wine. Its owner allowed HaveN Launcher to use it (2026-12-30). The launcher takes its official release, unchanged;
//! it signs in, sets itself up and updates itself.

use crate::own::{load, Release};
use std::path::{Path, PathBuf};
use std::process::Command;

const RELEASE: &str = "https://github.com/cinnabar-mc/cinnabar/releases/latest/download";
const FILE: &str = "Cinnabar-arm64.dmg";
/// only for the bar of the download
const ABOUT: u64 = 102_500_000;

fn mine() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Applications/Cinnabar.app")
}
pub fn find() -> Option<PathBuf> {
    [PathBuf::from("/Applications/Cinnabar.app"), mine()].into_iter().find(|p| p.join("Contents/MacOS/cinnabar").is_file())
}
pub fn play() -> Result<(), String> {
    let app = find().ok_or("Cinnabar is not on your Mac yet.")?;
    let went = Command::new("/usr/bin/open").arg(&app).output().is_ok_and(|o| o.status.success());
    if went { Ok(()) } else { Err("Your Mac did not open Cinnabar. Try to open it once from your Applications folder.".into()) }
}

/// the checksum its makers wrote for this file
fn sum(told: &str) -> Option<String> {
    told.lines().filter_map(|l| l.split_once(char::is_whitespace)).find(|(s, name)| name.trim_start_matches([' ', '*']) == FILE && s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())).map(|(s, _)| s.to_ascii_lowercase())
}
pub fn get(tell: impl FnMut(u64, u64)) -> Result<(), String> {
    from(RELEASE, &mine(), tell)
}
fn from(release: &str, to: &Path, mut tell: impl FnMut(u64, u64)) -> Result<(), String> {
    let told = Command::new("/usr/bin/curl").args(["-fsSLm", "20"]).arg(format!("{release}/SHA256SUMS.txt")).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    let sum = sum(&told).ok_or("I can't reach Cinnabar's download. Check your internet and try again.")?;
    let room = std::env::temp_dir().join("haven-cinnabar");
    std::fs::create_dir_all(&room).map_err(|_| "I couldn't save that.".to_string())?;
    let (image, disk) = (room.join(FILE), room.join("disk"));
    load(&Release { link: format!("{release}/{FILE}"), sum, size: ABOUT }, &image, &mut |done| tell(done, ABOUT))?;
    let run = |c: &mut Command| c.output().is_ok_and(|o| o.status.success());
    let put = (|| {
        std::fs::create_dir_all(&disk).ok()?;
        run(Command::new("/usr/bin/hdiutil").args(["attach", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint"]).arg(&disk).arg(&image)).then_some(())?;
        // (first beside its place: half an app is never found)
        let (new, from) = (to.with_extension("new"), disk.join("Cinnabar.app"));
        let _ = std::fs::remove_dir_all(&new);
        std::fs::create_dir_all(to.parent()?).ok()?;
        let fine = run(Command::new("/usr/bin/ditto").arg(&from).arg(&new)) && new.join("Contents/MacOS/cinnabar").is_file() && !to.exists() && std::fs::rename(&new, to).is_ok();
        let _ = std::fs::remove_dir_all(&new);
        fine.then_some(())
    })();
    let _ = run(Command::new("/usr/bin/hdiutil").args(["detach", "-force"]).arg(&disk));
    if put.is_some() {
        let _ = std::fs::remove_dir_all(&room);
    }
    put.ok_or("I couldn't put Cinnabar into your Applications folder.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_right_checksum() {
        let a = "A".repeat(64);
        assert_eq!(sum(&format!("{}  Cinnabar-x64.msi\n{a}  Cinnabar-arm64.dmg\n", "b".repeat(64))), Some(a.to_lowercase()));
        assert!(sum("").is_none() && sum("<html>").is_none() && sum("abc  Cinnabar-arm64.dmg").is_none());
    }

    #[test]
    fn puts_it_into_applications() {
        let r = std::env::temp_dir().join(format!("haven-cinnabar-test-{}", std::process::id()));
        std::fs::create_dir_all(r.join("disk/Cinnabar.app/Contents/MacOS")).unwrap();
        std::fs::write(r.join("disk/Cinnabar.app/Contents/MacOS/cinnabar"), "x").unwrap();
        assert!(Command::new("/usr/bin/hdiutil").args(["create", "-quiet", "-volname", "Test", "-srcfolder"]).arg(r.join("disk")).arg(r.join(FILE)).status().unwrap().success());
        let sum = Command::new("/usr/bin/shasum").args(["-a", "256", FILE]).current_dir(&r).output().unwrap().stdout;
        std::fs::write(r.join("SHA256SUMS.txt"), sum).unwrap();
        let (release, to) = (format!("file://{}", r.display()), r.join("Applications/Cinnabar.app"));
        from(&release, &to, |_, _| ()).unwrap();
        assert!(to.join("Contents/MacOS/cinnabar").is_file());
        // (one that is there is never written over: it updates itself)
        assert!(from(&release, &to, |_, _| ()).is_err());
        std::fs::remove_dir_all(&r).unwrap();
    }
}
