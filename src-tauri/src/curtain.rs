//! What HaveN's own loading screen over Minecraft has to know: when the game's window comes, where it stands, how far it is, and when
//! the world is ready. All of it is read from the lines the game and its helper write while they start; nothing is asked of the game.
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum To {
    /// one of the player's own worlds
    World,
    /// a realm or a friend's world
    Far,
    /// Minecraft's own menu
    Menu,
    /// nowhere: only where the game is drawn is of interest, as long as it runs
    Place,
}
#[derive(PartialEq, Debug)]
pub enum Step {
    /// the game's program is there: its window comes any moment
    Cover,
    /// where the game is drawn: left, bottom, wide, high (as macOS counts, from below)
    At([f64; 4]),
    /// how far it is, of a hundred, and what happens now
    Far(u8, &'static str),
    /// the way is free: the player sees the game
    Lift,
}

pub struct Curtain {
    to: To,
    up: Option<Instant>,
    /// a moment at which it goes away, whatever else happens
    end: Option<Instant>,
    /// a place outside full screen only counts when it stays: on its way into full screen the window has one, too
    at: Option<(Instant, [f64; 4])>,
    opened: bool,
    /// it was in the world, or as near as can be told
    pub arrived: bool,
    /// how far it was told to be: it never goes back
    told: u8,
    done: bool,
}
/// nobody waits longer than this for a sign
const LONGEST: Duration = Duration::from_secs(100);
/// after the menu could be there: this long for the link to do something. If it does nothing, the player gets the menu
const PATIENCE: Duration = Duration::from_secs(25);
/// a realm or a friend's world: from the first answer to the first picture of it
const ARRIVE: Duration = Duration::from_secs(7);

impl Curtain {
    pub fn new(to: To) -> Curtain {
        Curtain { to, up: None, end: None, at: None, opened: false, arrived: false, told: 0, done: false }
    }
    fn sooner(&mut self, end: Instant) {
        self.end = Some(self.end.map_or(end, |e| e.min(end)));
    }
    pub fn line(&mut self, l: &str, now: Instant) -> Vec<Step> {
        if self.done {
            return vec![];
        }
        let mut steps = self.read(l, now);
        steps.retain(|s| match s {
            Step::Far(n, _) if *n <= self.told => false,
            Step::Far(n, _) => {
                self.told = *n;
                true
            }
            _ => true,
        });
        steps
    }
    fn read(&mut self, l: &str, now: Instant) -> Vec<Step> {
        if self.up.is_none() {
            if !l.contains("BOM_GAME_HOST_STARTED") {
                return vec![];
            }
            self.up = Some(now);
            self.end = (self.to != To::Place).then_some(now + LONGEST);
            return vec![Step::Cover, Step::Far(35, "Opening Minecraft...")];
        }
        if l.contains("BOM_METAL_WINDOW") {
            let full = l.contains("nativeFullscreen=1") || l.contains("coversScreen=1");
            self.at = if full { None } else { place(l).map(|p| (now + Duration::from_millis(1500), p)) };
            return if full { screen(l).map(Step::At).into_iter().collect() } else { vec![] };
        }
        if l.contains("BOM_XBOX_SIGN_IN_RESULT") {
            return vec![Step::Far(50, "Signing you in...")];
        }
        if l.contains("Signing into signaling service") && !self.opened && self.to != To::Place {
            let wait = if self.to == To::Menu { Duration::from_millis(600) } else { PATIENCE };
            self.sooner(now + wait);
            return vec![Step::Far(65, if self.to == To::Menu { "Here we go!" } else { "Looking for your world..." })];
        }
        let world = l.contains("Opening level") && l.contains("minecraftWorlds");
        if self.to == To::World && world || self.to == To::Far && l.contains("Opening level") && l.contains("blob_cache") {
            self.opened = true;
            self.end = Some(self.up.unwrap_or(now) + LONGEST);
            if self.to == To::Far {
                self.arrived = true;
                self.sooner(now + ARRIVE);
            }
            return vec![Step::Far(80, "Building the world...")];
        }
        if self.to == To::World && self.opened {
            if l.contains("Player connected:") {
                return vec![Step::Far(90, "Almost there...")];
            }
            if l.contains("Player Spawned:") {
                self.arrived = true;
                self.sooner(now + Duration::from_millis(500));
                return vec![Step::Far(100, "Here we go!")];
            }
        }
        vec![]
    }
    /// asked a few times a second
    pub fn tick(&mut self, now: Instant) -> Option<Step> {
        if self.done || self.up.is_none() {
            return None;
        }
        if self.end.is_some_and(|e| now >= e) {
            return Some(self.lift());
        }
        self.at.take_if(|(when, _)| now >= *when).map(|(_, p)| Step::At(p))
    }
    /// at once: the game was closed, or the player wants to see it
    pub fn lift(&mut self) -> Step {
        self.done = true;
        Step::Lift
    }
}

/// {{left, bottom}, {wide, high}} behind a name
fn four(l: &str, name: &str) -> Option<[f64; 4]> {
    let rest = l.split_once(name)?.1;
    let n: Vec<f64> = rest[..rest.find("}}")?].split(['{', '}', ',', ' ']).filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect();
    <[f64; 4]>::try_from(n).ok().filter(|n| n[2] > 200.0 && n[3] > 150.0)
}
fn place(l: &str) -> Option<[f64; 4]> {
    four(l, "viewOnScreen=")
}
fn screen(l: &str) -> Option<[f64; 4]> {
    four(l, " screen=")
}

#[cfg(test)]
mod tests {
    use super::*;
    const FULL: &str = "BOM_METAL_WINDOW nativeFullscreen=1 coversScreen=1 windowOpaque=1 layerOpaque=1 drawable=1637,1024 screen={{0, 0}, {1637, 1024}} viewOnScreen={{0, 0}, {1637, 1024}} viewBounds={{0, 0}, {1637, 1024}}";
    const SMALL: &str = "BOM_METAL_WINDOW nativeFullscreen=0 coversScreen=0 windowOpaque=1 layerOpaque=1 drawable=1637,874 screen={{0, 0}, {1637, 1024}} viewOnScreen={{0, 88}, {1637, 874}} viewBounds={{0, 0}, {1637, 874}}";
    const MENU: &str = "0160:warn:seh:OutputDebugStringA \"NO LOG FILE! - Signing into signaling service using JsonRpc signaling, and sign-in ID: 1\\n\"";
    fn started(to: To) -> (Curtain, Instant) {
        let (mut c, t) = (Curtain::new(to), Instant::now());
        assert!(c.line(MENU, t).is_empty() && c.tick(t + LONGEST * 2).is_none(), "nothing before the game is there");
        assert_eq!(c.line("BOM_GAME_HOST_STARTED pid=1", t)[0], Step::Cover);
        (c, t)
    }
    const S: fn(u64) -> Duration = Duration::from_secs;
    #[test]
    fn a_world_of_ones_own() {
        let (mut c, t) = started(To::World);
        c.line(MENU, t + S(9));
        assert_eq!(c.line("\"NO LOG FILE! - Opening level 'C:/users/x/minecraftWorlds/Xul=/db'", t + S(12)), [Step::Far(80, "Building the world...")]);
        assert!(c.line(MENU, t + S(13)).is_empty(), "it signs in more than once");
        assert!(c.tick(t + S(60)).is_none(), "a big world may take its time");
        c.line("\"NO LOG FILE! - Player Spawned: a xuid: 1", t + S(61));
        assert!(c.tick(t + S(61)).is_none());
        assert_eq!(c.tick(t + S(62)), Some(Step::Lift));
        assert!(c.arrived);
        assert!(c.tick(t + S(63)).is_none() && c.line("BOM_GAME_HOST_STARTED", t + S(63)).is_empty(), "once only");
    }
    #[test]
    fn a_link_that_does_nothing_leads_to_the_menu() {
        for to in [To::World, To::Far] {
            let (mut c, t) = started(to);
            assert_eq!(c.line(MENU, t + S(9)).len(), 1);
            assert!(c.line(MENU, t + S(20)).is_empty(), "told once, and it does not wait anew");
            assert!(c.tick(t + S(33)).is_none());
            assert_eq!(c.tick(t + S(34)), Some(Step::Lift));
            assert!(!c.arrived);
        }
        let (mut c, t) = started(To::World); // (words that changed: never longer than this)
        assert_eq!(c.tick(t + LONGEST), Some(Step::Lift));
    }
    #[test]
    fn a_realm_and_the_menu() {
        let (mut c, t) = started(To::Far);
        c.line(MENU, t + S(9));
        c.line("Opening level 'C:/x/minecraftpe/blob_cache'", t + S(12));
        assert!(c.tick(t + S(18)).is_none());
        assert_eq!(c.tick(t + S(19)), Some(Step::Lift));
        let (mut c, t) = started(To::Menu);
        c.line(MENU, t + S(9));
        assert_eq!(c.tick(t + S(10)), Some(Step::Lift));
    }
    #[test]
    fn only_the_place() {
        let (mut c, t) = started(To::Place);
        c.line(MENU, t + S(9));
        c.line("Opening level 'C:/x/minecraftWorlds/a=/db'", t + S(12));
        assert!(c.tick(t + S(9000)).is_none(), "it never ends by itself");
        assert_eq!(c.line(FULL, t + S(9001)), [Step::At([0.0, 0.0, 1637.0, 1024.0])]);
    }
    #[test]
    fn it_stands_where_the_game_is() {
        let (mut c, t) = started(To::World);
        assert!(c.line(SMALL, t + S(1)).is_empty());
        assert!(c.tick(t + S(2)).is_none(), "on its way into full screen it is small for a moment");
        assert_eq!(c.line(FULL, t + S(2)), [Step::At([0.0, 0.0, 1637.0, 1024.0])]);
        assert!(c.tick(t + S(8)).is_none());
        c.line(SMALL, t + S(9));
        assert_eq!(c.tick(t + S(11)), Some(Step::At([0.0, 88.0, 1637.0, 874.0])));
        assert!(c.tick(t + S(12)).is_none());
    }
}
