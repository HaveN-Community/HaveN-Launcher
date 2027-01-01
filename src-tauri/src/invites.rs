//! The invites of the realms a player joined with this launcher: number and code, in a file only this player can read.

use serde_json::{json, Map, Value};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

fn all(file: &Path) -> Map<String, Value> {
    std::fs::read(file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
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
    if let Ok(mut f) = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(file) {
        let _ = f.write_all(json!(now).to_string().as_bytes());
    }
}

#[cfg(test)]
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
        std::fs::write(&file, "broken").unwrap();
        assert_eq!(of(&file, "77"), "");
        let _ = std::fs::remove_file(&file);
    }
}
