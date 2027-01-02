//! The invites of the realms a player joined with this launcher: number and code, in a file only this player can read.

use serde_json::{json, Map, Value};
use std::path::Path;

fn all(file: &Path) -> Map<String, Value> {
    crate::safe::read(file).unwrap_or_default()
}
/// empty: none is known
pub fn of(file: &Path, realm: &str) -> String {
    all(file).get(realm).and_then(|c| c.as_str()).unwrap_or("").to_string()
}
pub fn keep(file: &Path, realm: &str, code: &str) {
    if realm.is_empty() || code.is_empty() {
        return;
    }
    let mut now = all(file);
    now.insert(realm.into(), code.into());
    let _ = crate::safe::keep(file, &json!(now));
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn invites_are_kept_for_this_player_only() {
        let file = std::env::temp_dir().join(format!("haven-invites-{}.json", std::process::id()));
        assert_eq!(of(&file, "77"), "");
        keep(&file, "77", "AbC123xyz");
        keep(&file, "88", "Other1234");
        keep(&file, "77", "NeW12345");
        keep(&file, "77", "");
        assert_eq!((of(&file, "77").as_str(), of(&file, "88").as_str()), ("NeW12345", "Other1234"));
        assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
        // (broken: the one from before is there. It too is for nobody else. Both broken: none is known)
        let before = crate::safe::before(&file);
        assert_eq!(std::fs::metadata(&before).unwrap().permissions().mode() & 0o777, 0o600);
        std::fs::write(&file, "broken").unwrap();
        assert_eq!(of(&file, "88"), "Other1234");
        std::fs::write(&before, "broken").unwrap();
        assert_eq!(of(&file, "77"), "");
        crate::safe::forget(&file);
    }
}
