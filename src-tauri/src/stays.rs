//! The HaveN Resource Pack stays on. When Minecraft is closed while it loads its packs, it takes them out of its list: the next time its own menu stands there, and
//! nobody knows why (seen 1 January 2027). So the launcher remembers that the pack was on, and puts it back into the list before the next start. Whoever switches it
//! off in Minecraft's Settings has a game that was done loading: then it stays off. And a pack that never gets through the loading is not put back for ever.

use crate::{menus, safe, shaders};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The game says early that it signs in, and loads for 12 to 20 seconds after that. Before this nobody has been in its Settings
const LOADS: Duration = Duration::from_secs(30);
/// by then a list that lost the pack lost it through the game itself
const LOOKS: Duration = Duration::from_secs(8);
const TRIES: u8 = 3;

#[derive(Serialize, Deserialize, Default, Clone)]
struct Kept {
    /// how many starts in a row ended while they were loading
    cut: u8,
    /// the game took the pack out of its list because of that
    gone: bool,
}
pub struct Stays {
    file: PathBuf,
    list: PathBuf,
    kept: Kept,
    on: bool,
    menu: Option<Instant>,
    early: Option<bool>,
}
impl Stays {
    /// before a start. true: the pack is back in the list
    pub fn begin(file: PathBuf, place: &Path, list: PathBuf) -> (Stays, bool) {
        let kept: Kept = safe::read(&file).unwrap_or_default();
        let back = kept.gone && kept.cut < TRIES && !menus::fits(&list) && shaders::put_back(place, &list, menus::PACK).is_ok_and(|there| there);
        let on = menus::fits(&list);
        (Stays { file, list, kept, on, menu: None, early: None }, back)
    }
    /// with every line the game writes. menu: it has said that it signs in
    pub fn line(&mut self, menu: bool) {
        if menu && self.menu.is_none() {
            self.menu = Some(Instant::now());
        }
        if self.early.is_none() && self.menu.is_some_and(|m| m.elapsed() >= LOOKS) {
            self.early = Some(!menus::fits(&self.list));
        }
    }
    /// the game is closed
    pub fn end(self) {
        let loaded = self.menu.is_some_and(|m| m.elapsed() >= LOADS);
        self.ends(loaded);
    }
    fn ends(self, loaded: bool) {
        let gone = !menus::fits(&self.list);
        let next = match (self.on, loaded) {
            (false, _) => None,
            (true, false) => Some(Kept { cut: self.kept.cut.saturating_add(1), gone }),
            // (it was cut short the time before, and the list lost the pack before anybody could have been in Settings)
            (true, true) => (gone && self.kept.cut > 0 && self.early == Some(true)).then_some(Kept { cut: self.kept.cut, gone: true }),
        };
        match next {
            Some(k) => { let _ = safe::keep(&self.file, &serde_json::json!(k)); }
            None => safe::forget(&self.file),
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    struct Room(PathBuf);
    impl Room {
        fn new(name: &str) -> Room {
            let p = std::env::temp_dir().join(format!("haven-stays-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            let pack = p.join("mojang/development_resource_packs/HaveN Resource Pack 0.1.0");
            std::fs::create_dir_all(&pack).unwrap();
            std::fs::write(pack.join("manifest.json"), format!(r#"{{"format_version":2,"header":{{"name":"HaveN Resource Pack","uuid":"{}","version":[0,1,7]}},"modules":[{{"type":"resources","uuid":"x","version":[0,1,7]}}]}}"#, menus::PACK)).unwrap();
            let r = Room(p);
            r.switch(true);
            r
        }
        fn list(&self) -> PathBuf { self.0.join("global_resource_packs.json") }
        fn file(&self) -> PathBuf { self.0.join("stays.json") }
        fn switch(&self, on: bool) {
            if on { std::fs::write(self.list(), format!(r#"[{{"pack_id":"other","version":[1,0,0]}},{{"pack_id":"{}","version":[0,1,7]}}]"#, menus::PACK)).unwrap(); } else { let _ = std::fs::remove_file(self.list()); }
        }
        fn begin(&self) -> (Stays, bool) { Stays::begin(self.file(), &self.0.join("mojang"), self.list()) }
        fn on(&self) -> bool { menus::fits(&self.list()) }
    }
    impl Drop for Room { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

    #[test]
    fn closed_while_loading_it_comes_back() {
        let r = Room::new("cut");
        let (s, back) = r.begin();
        assert!(!back);
        r.switch(false); // (the game took it out at once)
        s.ends(false);
        let (s, back) = r.begin();
        assert!(back && r.on());
        let all: serde_json::Value = serde_json::from_slice(&std::fs::read(r.list()).unwrap()).unwrap();
        assert_eq!(all, serde_json::json!([{ "pack_id": menus::PACK, "version": [0, 1, 7] }]), "with the number of the pack that is there");
        s.ends(true);
        assert!(!r.file().exists(), "all is well: nothing is remembered");
    }
    #[test]
    fn or_when_the_game_takes_it_out_at_the_next_start() {
        let r = Room::new("later");
        r.begin().0.ends(false);
        let (mut s, back) = r.begin();
        assert!(!back && r.on());
        r.switch(false);
        s.early = Some(true);
        s.ends(true);
        assert!(r.begin().1 && r.on());
    }
    #[test]
    fn whoever_switches_it_off_has_it_off() {
        let r = Room::new("player");
        let (s, _) = r.begin();
        r.switch(false);
        s.ends(true);
        assert!(!r.begin().1 && !r.on());
        // also when the time before was cut short, but the pack was still there in the menu
        r.switch(true);
        r.begin().0.ends(false);
        let (mut s, _) = r.begin();
        s.early = Some(false);
        r.switch(false);
        s.ends(true);
        assert!(!r.begin().1 && !r.on());
        // and who never had it gets nothing
        r.begin().0.ends(false);
        assert!(!r.begin().1 && !r.file().exists());
    }
    #[test]
    fn a_pack_that_never_gets_through_is_not_put_back_for_ever() {
        let r = Room::new("broken");
        let mut backs = 0;
        for _ in 0..8 {
            let (s, back) = r.begin();
            backs += back as u8;
            r.switch(false);
            s.ends(false);
        }
        assert_eq!(backs, TRIES - 1);
        assert!(!r.on());
    }
    #[test]
    fn a_pack_that_was_deleted_stays_away_and_others_stay_in_the_list() {
        let r = Room::new("deleted");
        r.begin().0.ends(false);
        std::fs::write(r.list(), r#"[{"pack_id":"other","version":[1,0,0]}]"#).unwrap();
        safe::keep(&r.file(), &serde_json::json!({ "cut": 1, "gone": true })).unwrap();
        assert!(r.begin().1);
        assert!(r.on() && std::fs::read_to_string(r.list()).unwrap().contains("other"));
        std::fs::remove_dir_all(r.0.join("mojang")).unwrap();
        r.switch(false);
        assert!(!r.begin().1 && !r.on());
    }
}
