//! Also builds native/window.m, the guard for the game's window, for both kinds of Mac program. It lies inside the launcher and is
//! written out when the game starts (src/window.rs).

use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=native/window.m");
    println!("cargo:rerun-if-changed=build.rs");
    let to = format!("{}/libHaveNWindow.dylib", std::env::var("OUT_DIR").unwrap());
    let run = |program: &str, args: &[&str]| assert!(Command::new(program).args(args).status().is_ok_and(|s| s.success()), "{program} could not make the window guard");
    // (it needs only what every program has: nothing of AppKit is loaded for it)
    run("/usr/bin/clang", &["-dynamiclib", "-arch", "x86_64", "-arch", "arm64", "-mmacosx-version-min=11.0", "-Os", "-Wall", "-Werror", "-fno-objc-arc", "-fvisibility=hidden",
        "-lobjc", "-install_name", "@rpath/libHaveNWindow.dylib", "-o", &to, "native/window.m"]);
    run("/usr/bin/codesign", &["--force", "--sign", "-", "--identifier", "community.haven.window", &to]);
    tauri_build::build()
}
