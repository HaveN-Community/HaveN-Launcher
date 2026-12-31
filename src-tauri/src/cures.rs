//! Two faults in Wine, the program that lets Minecraft run on a Mac, and their cures. Wine is open source (LGPL-2.1 or later). Building it anew for two lines
//! would mean 900 MB more for every player, so the launcher changes the finished programs in its own copy of the engine (own.rs): a few bytes at known
//! places, and only where every byte is the one that is expected. Another version of Wine stays as it is. The same two changes as source code, with
//! their authors: docs/wine/.
//!
//! Measured on a MacBook Neo with small test programs, not with the game (31 Dec 2026):
//! - timers: a program that has a timer which is not set used 2.7 s of work in 5 s, and 0 s after it; Wine's helper program 1.9 s and 0.2 s.
//! - memory: small pieces of memory, taken and given back by four threads while the memory is well used: 1041 ms and 47 ms.

use std::path::Path;
use std::process::Command;

pub struct Cure {
    /// what the engine can do with it (own.rs: can)
    pub what: &'static str,
    pub file: &'static str,
    /// the place in the file, what stands there, and what will
    at: &'static [(usize, &'static str, &'static str)],
    /// a program for macOS has a signature, and it has to be made anew
    signed: bool,
}

pub const CURES: [Cure; 2] = [
    // Wine's helper program takes the time since the Mac's start from a waiting time that means "never" (the smallest number there is): the result falls
    // over the edge and becomes a time that is long over. So the timer rings at once, is set again, rings at once, and so on, without an end.
    // Now such a time gets shorter by half (14,600 years are left) before it is taken from. In req_set_timer():
    //   mov rax,r15 / sub rax,[monotonic_time] / jo there      there (free space behind the function): bts r15,62 / jmp back
    Cure {
        what: "timers",
        file: "runtime/wine/Blockintosh Wine x86_64.app/Contents/MacOS/wineserver",
        at: &[(0x4c0d9, "488d0da04808004c89f8482b01", "4c89f8482b059d480800706d90"), (0x4c152, "66666666662e0f1f840000000000", "490fbaef3eeb800f1f8000000000")],
        signed: true,
    },
    // Minecraft takes and gives back small pieces of memory all the time, many at once. Wine keeps 33 empty boxes of them for the next time and takes the
    // others apart, and builds them again a moment later, with a long search through all of the memory. Now it keeps up to 4,096 boxes of the one size that
    // Minecraft uses so much (48 bytes), only in the program's main memory: 6 MB at most. In heap_release_bin_group():
    //   jmp there      there (free space at the end): cmp esi,48 / jne as before / cmp [process_heap],r10 / jne as before / cmp ax,4095 / jbe keep it ...
    Cure {
        what: "memory",
        file: "runtime/wine/Blockintosh Wine x86_64.app/Contents/lib/wine/x86_64-windows/ntdll.dll",
        at: &[
            (0x6045d, "6683f820448b4c24580f8634010000", "e99e5f02000f1f8400000000006690"),
            (
                0x86400,
                "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
                "448b4c245883fe3075184c391517cc0200750f663dff0f0f8683a1fdffe94aa0fdff6683f8200f8674a1fdffe93ba0fdff00",
            ),
        ],
        signed: false,
    },
];

fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len() / 2).filter_map(|k| u8::from_str_radix(&hex[2 * k..2 * k + 2], 16).ok()).collect()
}
/// the file with the cure in it; None: this is another version
fn cured(mut all: Vec<u8>, cure: &Cure) -> Option<Vec<u8>> {
    for (at, now, ours) in cure.at {
        let (now, ours) = (bytes(now), bytes(ours));
        let there = all.get_mut(*at..at + now.len()).filter(|t| **t == now[..] && now.len() == ours.len())?;
        there.copy_from_slice(&ours);
    }
    Some(all)
}
/// changes one file of the copy. False: nothing is changed, the file is as it was
pub fn apply(backend: &Path, cure: &Cure) -> bool {
    let file = backend.join(cure.file);
    let Ok(before) = std::fs::read(&file) else { return false };
    let Some(after) = cured(before.clone(), cure) else { return false };
    let fine = std::fs::write(&file, after).is_ok() && (!cure.signed || sign(&file));
    if !fine {
        let _ = std::fs::write(&file, before);
    }
    fine
}
fn ok(c: &mut Command) -> bool {
    c.output().is_ok_and(|o| o.status.success())
}
/// signs it for this Mac, with the same rights as before
fn sign(file: &Path) -> bool {
    ok(Command::new("/usr/bin/codesign").args(["--force", "--sign", "-", "--preserve-metadata=identifier,entitlements,flags"]).arg(file))
}
/// whether a changed program still starts. (The first time takes about 6 seconds: Rosetta translates it. The game's own start then has that behind it)
pub fn runs(backend: &Path, cure: &Cure) -> bool {
    !cure.signed || ok(Command::new(backend.join(cure.file)).arg("--version"))
}
/// the file as Blockintosh has it
pub fn undo(backend: &Path, from: &Path, cure: &Cure) {
    let _ = std::fs::remove_file(backend.join(cure.file));
    let _ = std::fs::copy(from.join(cure.file), backend.join(cure.file));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_version_it_is_made_for_is_changed() {
        for cure in &CURES {
            let mut file = vec![7u8; 0x90000];
            assert!(cured(file.clone(), cure).is_none() && cured(vec![0; 100], cure).is_none());
            for (at, now, _) in cure.at {
                file[*at..at + now.len() / 2].copy_from_slice(&bytes(now));
            }
            let after = cured(file.clone(), cure).unwrap();
            let other = (0..file.len()).filter(|k| file[*k] != after[*k]).all(|k| cure.at.iter().any(|(at, now, _)| (*at..at + now.len() / 2).contains(&k)));
            assert!(other && after != file && after.len() == file.len());
            assert!(cured(after, cure).is_none(), "never twice");
            // (one wrong byte is enough)
            file[cure.at[1].0] ^= 1;
            assert!(cured(file, cure).is_none());
        }
    }

    #[test]
    fn what_does_not_run_goes_back_to_what_it_was() {
        let r = std::env::temp_dir().join(format!("haven-cure-{}", std::process::id()));
        let (own, theirs) = (r.join("own"), r.join("theirs"));
        let file = own.join(CURES[0].file);
        for b in [&own, &theirs] {
            std::fs::create_dir_all(b.join(CURES[0].file).parent().unwrap()).unwrap();
        }
        let mut old = vec![7u8; 0x90000];
        for (at, now, _) in CURES[0].at {
            old[*at..at + now.len() / 2].copy_from_slice(&bytes(now));
        }
        std::fs::write(&file, &old).unwrap();
        std::fs::write(theirs.join(CURES[0].file), &old).unwrap();
        assert!(apply(&own, &CURES[0]) || std::fs::read(&file).unwrap() == old, "not signed: nothing is changed");
        assert!(!runs(&own, &CURES[0]), "it is no program: so it does not start");
        undo(&own, &theirs, &CURES[0]);
        assert_eq!(std::fs::read(&file).unwrap(), old);
        assert!(!apply(&own, &CURES[1]), "there is no such file");
        assert!(runs(&own, &CURES[1]), "only programs are tried");
        let _ = std::fs::remove_dir_all(&r);
    }
}
