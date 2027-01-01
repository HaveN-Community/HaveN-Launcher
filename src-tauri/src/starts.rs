//! How long the last starts took, step by step: only so can anybody say whether a change made them faster. A few numbers in a
//! file on this Mac; they are sent nowhere.

use serde_json::{json, Value};
use std::path::Path;
use std::time::Instant;

/// the steps, and the words in the engine's lines that say each of them
const STEPS: [(&str, &str); 5] = [("program", "BOM_GAME_HOST_STARTED"), ("picture", "BOM_INPUT_FRAMES"), ("menu", "Signing into signaling service"), ("world", "Opening level"), ("inside", "Player Spawned")];
const KEPT: usize = 10;

pub struct Start {
    pressed: Instant,
    seen: [Option<f64>; STEPS.len()],
}
impl Start {
    pub fn now() -> Start {
        Start { pressed: Instant::now(), seen: [None; STEPS.len()] }
    }
    /// true: a step that is worth remembering is done
    pub fn line(&mut self, l: &str) -> bool {
        self.at(l, self.pressed.elapsed().as_secs_f64())
    }
    fn at(&mut self, l: &str, seconds: f64) -> bool {
        let Some(k) = STEPS.iter().position(|(_, words)| l.contains(words)) else { return false };
        // (a second world of the same game says nothing about the start)
        if self.seen[k].is_some() || self.seen[k + 1..].iter().any(Option::is_some) {
            return false;
        }
        self.seen[k] = Some((seconds * 10.0).round() / 10.0);
        k >= 2
    }
    /// it got as far as this step, or further
    pub fn reached(&self, name: &str) -> bool {
        STEPS.iter().position(|(n, _)| *n == name).is_some_and(|k| self.seen[k..].iter().any(Option::is_some))
    }
    /// the newest is the last one; the same start takes its own place again
    pub fn keep(&self, file: &Path) {
        let mut all = list(file);
        let steps: Value = STEPS.iter().zip(self.seen).filter_map(|((name, _), s)| Some((name.to_string(), json!(s?)))).collect::<serde_json::Map<_, _>>().into();
        let same = |old: &Value| old["program"] == steps["program"] && old["menu"] == steps["menu"];
        if all.last().is_some_and(same) {
            all.pop();
        }
        all.push(steps);
        let from = all.len().saturating_sub(KEPT);
        let _ = crate::safe::keep(file, &json!(all[from..]));
    }
}
fn list(file: &Path) -> Vec<Value> {
    crate::safe::read(file).unwrap_or_default()
}
/// for the report
pub fn told(file: &Path) -> Value {
    json!(list(file))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_is_timed_and_remembered() {
        let file = std::env::temp_dir().join(format!("haven-starts-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let mut s = Start::now();
        assert!(!s.at("BOM_GAME_HOST_STARTED pid=1", 6.04));
        assert!(!s.at("BOM_INPUT_FRAMES layer=0x1", 11.0) && !s.at("BOM_INPUT_FRAMES layer=0x1", 12.0));
        assert!(!s.at("something else", 13.0));
        assert!(s.at("NO LOG FILE! - Signing into signaling service using JsonRpc", 17.26));
        s.keep(&file);
        assert!(s.at("Opening level 'x'", 21.0) && s.at("Player Spawned: me", 32.0));
        s.keep(&file);
        assert!(!s.at("Opening level 'y'", 400.0), "a later world is no start");
        assert_eq!(told(&file), json!([{ "program": 6.0, "picture": 11.0, "menu": 17.3, "world": 21.0, "inside": 32.0 }]));
        for k in 0..20 {
            let mut s = Start::now();
            s.at("BOM_GAME_HOST_STARTED", f64::from(k));
            s.at("Signing into signaling service", f64::from(k) + 9.0);
            s.keep(&file);
        }
        assert_eq!(list(&file).len(), KEPT);
        std::fs::write(&file, "broken").unwrap();
        assert_eq!(list(&file).len(), KEPT, "what it held before");
        std::fs::write(crate::safe::before(&file), "broken").unwrap();
        assert_eq!(told(&file), json!([]));
        crate::safe::forget(&file);
    }
}
