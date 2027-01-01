//! The guard for the game's window (native/window.m, with the reasons there): it mends a window that stays as big as the screen after
//! full screen. build.rs makes it, it lies inside this program, and it is written out before a start. The launcher's own engine puts it
//! beside Blockintosh's helper (own.rs, "window"). Without it the game runs as before.

use std::path::{Path, PathBuf};

const GUARD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/libHaveNWindow.dylib"));

/// the guard's file in this folder, whole. None: it can't be written, then the game starts without it
pub fn ready(folder: &Path) -> Option<PathBuf> {
    let file = folder.join("window-guard.dylib");
    if std::fs::read(&file).is_ok_and(|there| there == GUARD) {
        return Some(file);
    }
    // (in one step: a game that is open keeps the file it has)
    let half = folder.join("window-guard.new");
    std::fs::create_dir_all(folder).ok()?;
    std::fs::write(&half, GUARD).ok()?;
    std::fs::rename(&half, &file).ok()?;
    Some(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn room(name: &str) -> PathBuf {
        let r = std::env::temp_dir().join(format!("haven-window-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&r);
        r
    }

    #[test]
    fn it_is_written_out_whole_and_programs_start_with_it() {
        let r = room("file");
        let file = ready(&r).unwrap();
        std::fs::write(&file, "half of it").unwrap();
        assert_eq!(ready(&r).unwrap(), file);
        assert!(std::fs::read(&file).unwrap() == GUARD && !r.join("window-guard.new").exists());
        assert!(Command::new("/usr/bin/codesign").args(["--verify", "--strict"]).arg(&file).status().unwrap().success());
        // (a small program of our own: macOS takes such files out of its own ones)
        std::fs::write(r.join("a.c"), "#include <stdio.h>\nint main(void){puts(\"runs\");return 0;}").unwrap();
        let (source, program) = (r.join("a.c"), r.join("MinecraftGameHost"));
        assert!(Command::new("/usr/bin/clang").arg("-o").arg(&program).arg(&source).status().unwrap().success());
        let out = Command::new(&program).env("DYLD_INSERT_LIBRARIES", &file).env("DYLD_PRINT_LIBRARIES", "1").output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), "runs\n");
        let loaded = String::from_utf8_lossy(&out.stderr);
        assert!(loaded.contains("window-guard.dylib") && !loaded.contains("AppKit"), "it is there, and brings nothing big along");
        let _ = std::fs::remove_dir_all(&r);
    }

    /// full screen and back, with a window that is never shown and behaves like Wine's
    #[test]
    fn a_window_gets_its_size_back() {
        let r = room("play");
        std::fs::create_dir_all(&r).unwrap();
        let (program, source) = (r.join("play"), Path::new(env!("CARGO_MANIFEST_DIR")).join("native/window_test.m"));
        assert!(Command::new("/usr/bin/clang").args(["-fno-objc-arc", "-Wall", "-Werror", "-framework", "AppKit", "-framework", "CoreAudio", "-o"]).arg(&program).arg(&source).status().unwrap().success());
        let out = Command::new(&program).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
        let _ = std::fs::remove_dir_all(&r);
    }
}
