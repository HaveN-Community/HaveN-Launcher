//! Which Mac this is, and the launch settings that suit it. The three choices are starting points by chip and memory,
//! not measurements: change the numbers here once they were tried on real Macs.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::process::Command;

/// what of Blockintosh's settings the launcher changes; what is not named stays as it is
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Wish {
    /// 0: no limit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vsync: Option<bool>,
    /// draw at the screen's full Retina size: four times the pixels
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sharp: Option<bool>,
    /// Apple's MetalFX: the game draws smaller and the Mac makes it big again
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<String>,
    /// how much MetalFX sharpens
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edge: Option<String>,
    /// Metal 3 instead of 4, for a Mac on which the picture breaks
    #[serde(skip_serializing_if = "Option::is_none")]
    pub older: Option<bool>,
    /// clears what Minecraft saved about its tests, for a game that hangs while it loads
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fresh: Option<bool>,
    /// who turns Windows' drawing into the Mac's: Apple, or Mullion (open source, needs less memory)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draw: Option<String>,
}
impl Wish {
    pub fn fine(&self) -> bool {
        let one_of = |v: &Option<String>, list: &[&str]| v.as_deref().is_none_or(|v| list.contains(&v));
        self.fps.is_none_or(|f| f == 0 || (15..=240).contains(&f)) && self.fps.is_some() == self.vsync.is_some() && one_of(&self.scale, &["off", "1.5", "1.75", "2"]) && one_of(&self.edge, &["auto", "0", "10", "15", "25"]) && one_of(&self.draw, &["apple", "mullion"])
    }
}

#[derive(Serialize)]
pub struct Plan {
    pub id: &'static str,
    pub wish: Wish,
    /// Minecraft's own settings that go with it (inside.rs)
    pub inside: Value,
}
/// (frames: 0 is as many as the screen shows; the page picks the nearest number the screen can show evenly)
/// low, medium and high, as the realm's own settings have them, and "vibrant": vibrant visuals for a small Mac. There the size of
/// the drawing decides most (Retina draws four times the pixels), then what the game's own lightest tables leave out: fog and
/// mirrors off and light at half size, as on a Switch in the hand. How big the picture is drawn is only the first try: ran.rs
/// looks at the real games and goes on from there.
/// Medium draws one pixel for each point of the screen, the way
/// this Mac's quick starts did. (Until 2026-12-30 medium and high drew at the full Retina size: that was slow)
pub fn plans() -> Vec<Plan> {
    let plan = |id, fps, sharp, scale: &str, inside| Plan { id, wish: Wish { fps: Some(fps), vsync: Some(true), sharp: Some(sharp), scale: Some(scale.into()), edge: Some("auto".into()), ..Default::default() }, inside };
    vec![
        plan("low", 60, false, "1.5", json!({ "graphics": 0, "distance": 96, "edges": 1, "light": 1, "leaves": 0, "sky": 0, "clouds": 0 })),
        plan("medium", 0, false, "off", json!({ "graphics": 1, "distance": 160, "edges": 2, "light": 1, "leaves": 1, "sky": 1, "clouds": 1 })),
        plan("vibrant", 60, false, "off", json!({ "graphics": 2, "preset": 2, "vsize": 66, "vsoft": 1, "vfar": 8, "shadows": 0, "fog": 0, "mirror": 0, "lamps": 0, "vclouds": 0, "half": 1 })),
        plan("high", 0, true, "1.5", json!({ "graphics": 1, "distance": 256, "edges": 4, "light": 1, "leaves": 1, "sky": 1, "clouds": 1 })),
    ]
}

#[derive(Serialize)]
pub struct Mac {
    pub chip: String,
    pub memory: u64,
    pub system: String,
    pub best: &'static str,
    /// how many pictures a second the screen can show: more can be drawn, but not seen
    pub hz: u32,
}

/// the main screen's. Some screens don't say it: then what nearly all have
pub fn hz() -> u32 {
    use std::ffi::c_void;
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGMainDisplayID() -> u32;
        fn CGDisplayCopyDisplayMode(display: u32) -> *mut c_void;
        fn CGDisplayModeGetRefreshRate(mode: *mut c_void) -> f64;
        fn CGDisplayModeRelease(mode: *mut c_void);
    }
    // SAFETY: plain calls; the mode may be null (no screen), and is given back
    let told = unsafe {
        let mode = CGDisplayCopyDisplayMode(CGMainDisplayID());
        if mode.is_null() {
            return 60;
        }
        let told = CGDisplayModeGetRefreshRate(mode);
        CGDisplayModeRelease(mode);
        told.round() as u32
    };
    if (24..=500).contains(&told) { told } else { 60 }
}

fn read(program: &str, args: &[&str]) -> String {
    Command::new(program).args(args).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

pub fn this_mac() -> Mac {
    let chip = read("/usr/sbin/sysctl", &["-n", "machdep.cpu.brand_string"]);
    let memory = read("/usr/sbin/sysctl", &["-n", "hw.memsize"]).parse::<u64>().unwrap_or(0) >> 30;
    let best = best_for(&chip, memory);
    Mac { chip, memory, system: read("/usr/bin/sw_vers", &["-productVersion"]), best, hz: hz() }
}

pub fn best_for(chip: &str, memory: u64) -> &'static str {
    let big = ["Pro", "Max", "Ultra"].iter().any(|w| chip.split_whitespace().any(|p| p == *w));
    // (the A chips of the small MacBooks also have a "Pro": they are phone chips, with a small graphics part)
    let phone = chip.split_whitespace().any(|p| p.len() > 1 && p.starts_with('A') && p[1..].chars().all(|c| c.is_ascii_digit()));
    if big && !phone && memory >= 16 { "high" } else { "medium" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_by_mac() {
        assert_eq!(best_for("Apple A18 Pro", 8), "medium");
        assert_eq!(best_for("Apple A18 Pro", 16), "medium");
        assert_eq!(best_for("Apple M1", 8), "medium");
        assert_eq!(best_for("Apple M4 Pro", 8), "medium");
        assert_eq!(best_for("Apple M4", 16), "medium");
        assert_eq!(best_for("Apple M3 Max", 36), "high");
    }

    #[test]
    fn only_what_the_engine_knows() {
        assert!(plans().iter().all(|p| p.wish.fine()));
        assert!(!Wish { fps: Some(9999), ..plans().remove(0).wish }.fine());
        assert!(!Wish { vsync: None, ..plans().remove(0).wish }.fine());
        assert!(Wish { sharp: Some(true), ..Default::default() }.fine());
        let options = "graphics_mode:1\ngfx_viewdistance:80\n"; // (a line that is missing stays missing)
        assert!(plans().iter().all(|p| crate::inside::change(options, p.inside.as_object().unwrap()).is_ok()));
        assert!(!Wish { scale: Some("; rm".into()), ..plans().remove(0).wish }.fine());
    }

    #[test]
    fn every_best_is_a_plan() {
        for (chip, memory) in [("Apple M1", 8), ("Apple M4", 16), ("Apple M3 Max", 36)] {
            assert!(plans().iter().any(|p| p.id == best_for(chip, memory)));
        }
    }
}
