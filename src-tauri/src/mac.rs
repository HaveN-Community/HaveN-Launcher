//! Which Mac this is, and the settings that suit it. How fast its graphics are is reckoned from the chip's generation and its cores (they
//! follow 3DMark's "Steel Nomad", which was run on every one of them), and how much there is to draw from its screen. That is a good first
//! guess and no measurement of Minecraft: how vibrant visuals really run is measured in the player's own games, and corrected (ran.rs).

use crate::sensors;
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

/// how much a Mac's graphics can do for long, and what its screen asks of them
#[derive(Clone, Copy, Debug, Default)]
pub struct Power {
    /// about 380 for the smallest one, 850 for an M4, 3500 for an M4 Max
    pub score: f64,
    pub memory: u64,
    /// the screen in millions of points, and how many of its dots lie on the edge of one
    pub points: f64,
    pub dots: f64,
    pub hz: u32,
}
impl Power {
    /// what fancy graphics cost for 60 frames a second, with room to spare: `size` is how much of the whole Retina picture is drawn
    fn fancy(&self, size: f64) -> f64 {
        150.0 * 1.5 * self.points * size
    }
    /// at the full Retina size, drawn smaller and made big by the Mac: the sharpest there is
    fn sharp(&self) -> f64 {
        self.fancy(self.dots * self.dots / (1.5 * 1.5))
    }
    /// as many frames as the screen shows, or an even half of them: a number the Mac can't keep up with looks worse than fewer
    fn frames(&self, cost: f64) -> u32 {
        if self.hz <= 75 || self.score >= cost * f64::from(self.hz) / 60.0 { 0 } else { 60 }
    }
    /// how big vibrant visuals are drawn at the first try. Their shadows and light cost the same at every size, the rest goes with it.
    /// (The smallest Mac drew 53 frames a second at half size when vsync and a limit both set the pace. The steady way, 1 January 2027: 60 at 75, as even as at 50.
    /// So nobody begins under 75 any more, as in 0.6.0. Should it be too much somewhere, the next game is smaller: ran.rs)
    fn vibrant(&self) -> i64 {
        let rest = ((self.score - 220.0) / (250.0 * self.points.max(0.5))).max(0.0).sqrt();
        if rest >= 1.0 { 100 } else { 75 }
    }
    fn best(&self) -> &'static str {
        if self.score == 0.0 { return "medium" }
        if self.score >= self.sharp() && self.memory >= 16 { "high" } else if self.score >= self.fancy(1.0) * 0.6 { "medium" } else { "low" }
    }
    /// for the page: 1 small, 2 good, 3 quick, 4 fast
    fn good(&self) -> u8 {
        match self.score { s if s >= 1100.0 => 4, s if s >= 600.0 => 3, s if s >= 380.0 => 2, _ => 1 }
    }
}
/// what one graphics core of each generation does. The small MacBooks have the chip of a phone
fn score(chip: &str, cores: u32, model: &str) -> f64 {
    let words: Vec<&str> = chip.split_whitespace().collect();
    let number = |of: char| words.iter().find_map(|w| w.strip_prefix(of)?.parse::<u32>().ok());
    let one = match (number('M'), number('A')) {
        (Some(1), _) => 56.0,
        (Some(2), _) => 62.0,
        (Some(3), _) => 76.0,
        (Some(4), _) => 92.0,
        (Some(5), _) => 112.0,
        (Some(_), _) => 126.0,
        (_, Some(a)) if a <= 18 => 76.0,
        (_, Some(_)) => 90.0,
        _ => return 0.0,
    };
    // (two chips side by side do a little less than twice as much. A Mac without a fan gets slower after some minutes)
    let long = if model.contains("Air") { 0.75 } else if model.contains("Neo") { 0.9 } else { 0.95 };
    one * f64::from(cores) * long * if words.contains(&"Ultra") { 0.9 } else { 1.0 }
}
/// how many graphics cores a chip has at least, for a system that does not say it
fn at_least(chip: &str) -> u32 {
    let has = |w: &str| chip.split_whitespace().any(|p| p == w);
    if has("Ultra") { 48 } else if has("Max") { 24 } else if chip.contains(" A") { 5 } else if has("Pro") { 14 } else { 7 }
}

/// (frames: 0 is as many as the screen shows; the page picks the nearest number the screen can show evenly)
/// low, medium and high, as the realm's own settings have them, and "vibrant". Medium draws one pixel for each point of the screen, high
/// the full Retina size by way of MetalFX. Vibrant visuals begin with what the game's own lightest tables leave out on a small Mac: fog and
/// mirrors off and light at half size, as on a Switch in the hand; a stronger Mac gets more of them. How far one sees goes by the memory
pub fn plans(p: &Power) -> Vec<Plan> {
    let plan = |id, fps, sharp, scale: &str, inside| Plan { id, wish: Wish { fps: Some(fps), vsync: Some(true), sharp: Some(sharp), scale: Some(scale.into()), edge: Some("auto".into()), ..Default::default() }, inside };
    let far = |small: i64, normal: i64, big: i64| if p.memory < 16 { small } else if p.memory < 24 { normal } else { big };
    let vibrant = match p.good() {
        4 => json!({ "graphics": 2, "preset": 2, "vsize": p.vibrant(), "vsoft": 0, "vfar": 16, "shadows": 2, "fog": 2, "mirror": 2, "lamps": 1, "vclouds": 1, "half": 0 }),
        3 => json!({ "graphics": 2, "preset": 2, "vsize": p.vibrant(), "vsoft": 0, "vfar": 10, "shadows": 0, "fog": 1, "mirror": 1, "lamps": 0, "vclouds": 0, "half": 0 }),
        _ => json!({ "graphics": 2, "preset": 2, "vsize": p.vibrant(), "vsoft": 1, "vfar": 8, "shadows": 0, "fog": 0, "mirror": 0, "lamps": 0, "vclouds": 0, "half": 1 }),
    };
    vec![
        plan("low", 60, false, "1.5", json!({ "graphics": 0, "distance": 96, "edges": 1, "light": 1, "leaves": 0, "sky": 0, "clouds": 0 })),
        plan("medium", p.frames(p.fancy(1.0)), false, "off", json!({ "graphics": 1, "distance": far(160, 192, 192), "edges": 2, "light": 1, "leaves": 1, "sky": 1, "clouds": 1 })),
        plan("vibrant", 60, false, "off", vibrant),
        plan("high", p.frames(p.sharp()), true, "1.5", json!({ "graphics": 1, "distance": far(192, 256, 352), "edges": 4, "light": 1, "leaves": 1, "sky": 1, "clouds": 1 })),
    ]
}

#[derive(Serialize)]
pub struct Mac {
    /// "MacBook Air"
    pub name: String,
    pub chip: String,
    pub cores: Option<u32>,
    pub memory: u64,
    pub system: String,
    pub best: &'static str,
    /// 1 small to 4 fast
    pub good: u8,
    /// how many pictures a second the screen can show: more can be drawn, but not seen
    pub hz: u32,
}

/// the main screen: how wide and high it is in points, how many dots lie on a point's edge, and how many pictures it shows a second.
/// Some screens don't say the last one: then what nearly all have
fn screen() -> (f64, f64, u32) {
    use std::ffi::c_void;
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGMainDisplayID() -> u32;
        fn CGDisplayCopyDisplayMode(display: u32) -> *mut c_void;
        fn CGDisplayModeGetRefreshRate(mode: *mut c_void) -> f64;
        fn CGDisplayModeGetWidth(mode: *mut c_void) -> usize;
        fn CGDisplayModeGetHeight(mode: *mut c_void) -> usize;
        fn CGDisplayModeGetPixelWidth(mode: *mut c_void) -> usize;
        fn CGDisplayModeRelease(mode: *mut c_void);
    }
    // SAFETY: plain calls; the mode may be null (no screen), and is given back
    let (wide, high, dots, told) = unsafe {
        let mode = CGDisplayCopyDisplayMode(CGMainDisplayID());
        if mode.is_null() {
            return (1.5, 2.0, 60);
        }
        let told = (CGDisplayModeGetWidth(mode), CGDisplayModeGetHeight(mode), CGDisplayModeGetPixelWidth(mode), CGDisplayModeGetRefreshRate(mode).round() as u32);
        CGDisplayModeRelease(mode);
        told
    };
    let of = |n: usize| n.max(1) as f64;
    (of(wide) * of(high) / 1e6, (of(dots) / of(wide)).clamp(1.0, 3.0), if (24..=500).contains(&told) { told } else { 60 })
}
pub fn hz() -> u32 {
    screen().2
}
/// "26.6.2"
pub fn system() -> String {
    sensors::system_word(c"kern.osproductversion")
}
/// what Apple calls this Mac. Only a program of the system tells it, and it never changes: so that is asked once and kept
fn name() -> String {
    let (model, file) = (sensors::system_word(c"hw.model"), crate::home().join("Library/Application Support/HaveN Launcher/mac.json"));
    let kept: Value = crate::safe::read(&file).unwrap_or_default();
    if let Some(n) = kept["name"].as_str().filter(|_| kept["model"] == model.as_str()) {
        return n.into();
    }
    let told = Command::new("/usr/sbin/system_profiler").args(["-json", "SPHardwareDataType"]).output().ok().and_then(|o| serde_json::from_slice::<Value>(&o.stdout).ok()).unwrap_or_default();
    let name = told["SPHardwareDataType"][0]["machine_name"].as_str().unwrap_or("Mac").to_string();
    let _ = crate::safe::keep(&file, &json!({ "model": model, "name": name }));
    name
}

pub fn this_mac() -> (Mac, Power) {
    let (chip, memory, cores) = (sensors::system_word(c"machdep.cpu.brand_string"), sensors::system::<u64>(c"hw.memsize") >> 30, sensors::chip_cores());
    let (name, (points, dots, hz)) = (name(), screen());
    let power = Power { score: score(&chip, cores.unwrap_or_else(|| at_least(&chip)), &name), memory, points, dots, hz };
    (Mac { best: power.best(), good: power.good(), name, chip, cores, memory, system: system(), hz }, power)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (chip, its graphics cores, the Mac, memory, the screen in points, dots on an edge, pictures a second)
    type One = (&'static str, u32, &'static str, u64, (f64, f64), f64, u32);
    fn power((chip, cores, model, memory, (w, h), dots, hz): One) -> Power {
        Power { score: score(chip, cores, model), memory, points: w * h / 1e6, dots, hz }
    }
    const NEO: One = ("Apple A18 Pro", 5, "MacBook Neo", 8, (1408.0, 881.0), 2.0, 60);
    const OLD_AIR: One = ("Apple M1", 7, "MacBook Air", 8, (1440.0, 900.0), 2.0, 60);
    const AIR: One = ("Apple M4", 10, "MacBook Air", 16, (1470.0, 956.0), 2.0, 60);
    const PRO: One = ("Apple M4 Pro", 16, "MacBook Pro", 24, (1512.0, 982.0), 2.0, 120);
    const MAX: One = ("Apple M4 Max", 40, "MacBook Pro", 48, (1728.0, 1117.0), 2.0, 120);
    const MINI: One = ("Apple M2", 10, "Mac mini", 8, (1920.0, 1080.0), 1.0, 60);
    const MINI_4K: One = ("Apple M1", 8, "Mac mini", 16, (1920.0, 1080.0), 2.0, 60);
    const STUDIO: One = ("Apple M2 Ultra", 60, "Mac Studio", 64, (2560.0, 1440.0), 2.0, 60);
    const ALL: [One; 8] = [NEO, OLD_AIR, AIR, PRO, MAX, MINI, MINI_4K, STUDIO];
    fn of<'a>(all: &'a [Plan], id: &str) -> &'a Plan {
        all.iter().find(|p| p.id == id).unwrap()
    }

    #[test]
    fn plans_by_mac() {
        let told = |m| (power(m).best(), power(m).good(), power(m).vibrant());
        assert_eq!(told(NEO), ("medium", 1, 75));
        assert_eq!(told(OLD_AIR), ("medium", 1, 75));
        assert_eq!(told(AIR), ("high", 3, 100));
        assert_eq!(told(PRO), ("high", 4, 100));
        assert_eq!(told(MAX), ("high", 4, 100));
        assert_eq!(told(MINI), ("medium", 2, 75));
        assert_eq!(told(MINI_4K), ("medium", 2, 75));
        assert_eq!(told(STUDIO), ("high", 4, 100));
        assert_eq!(power(("Apple M4", 10, "Mac mini", 8, (1920.0, 1080.0), 2.0, 60)).best(), "medium", "not with little memory");
        assert_eq!(power(("Something else", 3, "", 8, (1920.0, 1080.0), 2.0, 60)).best(), "medium", "a chip nobody knows");
        // (about what 3DMark's list says for each of them)
        for (chip, cores, listed) in [("Apple M1", 8, 418.0), ("Apple M2 Pro", 19, 1168.0), ("Apple M3", 10, 734.0), ("Apple M4 Max", 40, 3624.0), ("Apple M5", 10, 1062.0), ("Apple M3 Ultra", 80, 5521.0), ("Apple A18 Pro", 5, 379.0)] {
            let told = score(chip, cores, "") / 0.95;
            assert!((told / listed - 1.0f64).abs() < 0.12, "{chip}: {told} for {listed}");
        }
    }
    #[test]
    fn a_fast_screen_gets_only_frames_the_mac_can_draw() {
        let fps = |m, id| of(&plans(&power(m)), id).wish.fps.unwrap();
        assert_eq!((fps(MAX, "high"), fps(PRO, "high"), fps(PRO, "medium")), (0, 0, 0));
        assert_eq!((fps(("Apple M1 Pro", 14, "MacBook Pro", 16, (1512.0, 982.0), 2.0, 120), "high"), fps(("Apple M1 Pro", 14, "MacBook Pro", 16, (1512.0, 982.0), 2.0, 120), "medium")), (60, 0));
        assert!(ALL.iter().filter(|m| m.6 == 60).all(|m| fps(*m, "medium") == 0 && fps(*m, "high") == 0), "60 are the screen's own number");
    }

    #[test]
    fn only_what_the_engine_knows() {
        let options = "graphics_mode:1\ngfx_viewdistance:80\n"; // (a line that is missing stays missing)
        for p in ALL.iter().flat_map(|m| plans(&power(*m))) {
            assert!(p.wish.fine());
            assert!(crate::inside::change(options, p.inside.as_object().unwrap()).is_ok(), "{}", p.inside);
        }
        let low = || plans(&power(NEO)).remove(0).wish;
        assert!(!Wish { fps: Some(9999), ..low() }.fine());
        assert!(!Wish { vsync: None, ..low() }.fine());
        assert!(Wish { sharp: Some(true), ..Default::default() }.fine());
        assert!(!Wish { scale: Some("; rm".into()), ..low() }.fine());
    }

    #[test]
    fn every_best_is_a_plan() {
        for m in ALL {
            assert!(plans(&power(m)).iter().any(|p| p.id == power(m).best()));
        }
    }
    /// this Mac: bash t.sh real_mac --ignored --nocapture
    #[test]
    #[ignore = "looks at this Mac"]
    fn real_mac() {
        let since = std::time::Instant::now();
        let (m, p) = this_mac();
        println!("{} | {p:?} | vibrant at {} | in {:?}", json!(m), p.vibrant(), since.elapsed());
        assert!(!m.system.is_empty() && m.memory > 0 && p.score > 0.0);
    }
}
