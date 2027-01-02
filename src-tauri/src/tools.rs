//! The small programs that come with the system and that the launcher asks: curl and tar, and on a Mac unzip and zip. The launcher for Windows is built
//! from the same files (src-windows), so each of them is found here and nowhere else.

use std::process::Command;

#[cfg(not(windows))]
pub fn program(name: &str) -> Command {
    Command::new(format!("/usr/bin/{}", if name == "tar" { "bsdtar" } else { name }))
}
/// (Windows opens a black window for a moment for each program of this kind, if it is not told not to)
#[cfg(windows)]
pub fn program(name: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let system = std::env::var_os("SystemRoot").map_or_else(|| "C:\\Windows".into(), std::path::PathBuf::from).join("System32");
    let mut c = Command::new(system.join(format!("{name}.exe")));
    c.creation_flags(0x0800_0000);
    c
}
