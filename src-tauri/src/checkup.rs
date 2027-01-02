//! The check-up: everything Minecraft needs, looked at one after the other. What is wrong is said in plain words, with the one button that puts it
//! right. It changes nothing by itself.

use crate::{copies, engine, engine::Engine, games, inside, net, off_main, own, ready, safe, shaders};
use serde_json::{json, Value};
use std::process::Command;
use std::time::Duration;

type Answer<T> = Result<T, String>;

fn fine(says: impl Into<String>) -> Value {
    json!({ "fine": true, "says": says.into(), "fix": null })
}
/// act: what the page does then (app.js, ACTS)
fn wrong(says: impl Into<String>, fix: Option<(&str, &str)>) -> Value {
    json!({ "fine": false, "says": says.into(), "fix": fix })
}

/// Minecraft is a program for other chips: Apple's Rosetta translates it. (The same question as the engine asks)
fn rosetta() -> bool {
    cfg!(target_arch = "x86_64") || safe::output(Command::new("/usr/bin/arch").args(["-x86_64", "/usr/bin/true"]), Duration::from_secs(15)).is_ok_and(|o| o.status.success())
}
fn mac() -> Value {
    if !rosetta() {
        return wrong("Your Mac needs Rosetta from Apple to run Minecraft. It is free. Getting it means you agree to Apple's license for it.", Some(("Get Rosetta", "rosetta")));
    }
    match ready::look().into_iter().next() {
        Some(w) => wrong(w["text"].as_str().unwrap_or_default(), match w["fix"].as_str() {
            Some("battery") => Some(("Open battery settings", "open:battery")),
            Some("storage") => Some(("See what takes room", "room")),
            Some("memory") => Some(("Make room", "memory")),
            _ => None,
        }),
        None => fine("There is enough memory, room and power."),
    }
}
fn the_engine() -> Value {
    // (from the Blockintosh on this Mac, or from the internet where there is none that could be used)
    let fix = Some(if Engine::installed().is_some_and(|e| e.supported()) { ("Make it anew", "engine") } else { ("Get it again", "get engine") });
    match Engine::or_say() {
        Err(e) => wrong(e, fix),
        Ok(e) if !e.supported() => wrong("The part that runs Minecraft is too old.", fix),
        Ok(e) => match e.ask(&["status"]) {
            Ok(_) => fine("The part that runs Minecraft answers."),
            Err(why) => wrong(format!("The part that runs Minecraft does not answer. {why}"), fix),
        },
    }
}
fn game() -> Answer<Value> {
    let e = Engine::or_say()?;
    let now = e.ask(&["status"])?;
    let Some(version) = engine::newest(&now["installed"]).and_then(|b| b["version"].as_str().map(String::from)) else {
        return Ok(wrong("Minecraft is not installed yet.", Some(("Go to the play page", "home"))));
    };
    Ok(match e.whole()? {
        Some(false) => wrong("Some of Minecraft's files are broken or missing. Your worlds are not.", Some(("Repair Minecraft", "mend"))),
        _ => fine(format!("All files of Minecraft {version} are there.")),
    })
}
fn sign() -> Answer<Value> {
    let e = Engine::or_say()?;
    let now = e.ask(&["status"])?;
    let again = Some(("Sign in again", "sign"));
    if !now["xbox"]["linked"].as_bool().unwrap_or(false) {
        return Ok(wrong("You are not signed in.", Some(("Sign in", "sign"))));
    }
    let (Some(game), Some(backend)) = (engine::newest(&now["installed"]).and_then(|b| b["path"].as_str()), now["graphicsBackend"].as_str()) else { return Ok(fine("You are signed in.")) };
    Ok(match e.ask(&["launch-check", "--game-dir", game, "--graphics-backend", backend]) {
        Ok(v) if v["ready"].as_bool().unwrap_or(false) => fine("Microsoft knows you, and that you own Minecraft."),
        Ok(_) => wrong("Microsoft did not accept your saved sign-in.", again),
        Err(why) if why == safe::SLOW => wrong("Microsoft is slow to answer right now. Please try again later.", None),
        Err(why) => wrong(crate::explain(why), again),
    })
}
fn internet() -> Value {
    let told = net::look();
    json!({ "fine": told["good"], "says": told["says"], "fix": null })
}
fn options() -> Answer<Value> {
    let Some(file) = Engine::place_yet()?.and_then(|p| inside::file(&p)) else { return Ok(fine("They come with your first game.")) };
    Ok(if inside::healthy(&std::fs::read(&file).unwrap_or_default()) {
        fine("Minecraft's own settings can be read.")
    } else if inside::before(&file).is_some() {
        wrong("The file with Minecraft's settings is broken. I have a good one from before.", Some(("Bring it back", "options")))
    } else {
        wrong("The file with Minecraft's settings is broken. Minecraft makes a new one when you start it.", None)
    })
}
fn worlds() -> Answer<Value> {
    if Engine::place_yet()?.is_none() {
        return Ok(fine("You have no worlds yet."));
    }
    let (all, broken) = copies::checked(&engine::users()?, &copies::folder());
    Ok(match broken.as_slice() {
        [] if all == 0 => fine("You have no worlds yet."),
        [] => fine(if all == 1 { "Your world is whole.".into() } else { format!("All {all} worlds are whole.") }),
        [(name, n), more @ ..] => {
            let and = if more.is_empty() { String::new() } else { format!(" And {} more.", more.len()) };
            let has = if *n > 0 { " There is a copy of it." } else { "" };
            wrong(format!("The world {name} can't be opened any more.{has}{and}"), Some(("Show my worlds", "worlds")))
        }
    })
}
fn packs() -> Answer<Value> {
    let Ok((place, list)) = crate::shader_place() else { return Ok(fine("No shader pack is on.")) };
    let all = shaders::look(&place, &list, crate::memory());
    let on: Vec<&Value> = all["packs"].as_array().into_iter().flatten().filter(|p| p["on"] == true).collect();
    Ok(match on.iter().find(|p| p["faults"].as_u64().unwrap_or(0) > 0) {
        Some(p) => wrong(format!("Pictures are missing in the shader pack {}. They would be black and pink in your world.", p["name"].as_str().unwrap_or("")), Some(("Show my shader packs", "shaders"))),
        None if on.is_empty() => fine("No shader pack is on."),
        None => fine("Your shader pack is whole."),
    })
}
fn last() -> Value {
    match games::fell(&games::file()) {
        n if n >= games::MANY => wrong(format!("Minecraft closed by itself {n} times in the last hours. Calm settings help most often."), Some(("Use safe settings", "safe"))),
        0 => fine("Your last games ended well."),
        1 => fine("One closed by itself. That happens now and then."),
        _ => fine("Two closed by themselves. Should it happen again, I have an idea."),
    }
}

/// one of them: fine or not, in words, and what puts it right
#[tauri::command]
pub async fn check(what: String) -> Answer<Value> {
    off_main(move || match what.as_str() {
        "mac" => Ok(mac()),
        "engine" => Ok(the_engine()),
        "game" => game(),
        "sign" => sign(),
        "net" => Ok(internet()),
        "options" => options(),
        "worlds" => worlds(),
        "packs" => packs(),
        "last" => Ok(last()),
        _ => Err("There is no such check.".into()),
    })
    .await
}
/// what the buttons do that nothing else did yet
#[tauri::command]
pub async fn check_fix(what: String) -> Answer<()> {
    off_main(move || {
        if crate::meter::running() {
            return Err("Close Minecraft first.".into());
        }
        // (nothing else may begin meanwhile, least of all the game)
        let _turn = crate::Turn::take()?;
        match what.as_str() {
            // (the button says what it means to press it)
            "rosetta" => {
                let out = safe::output(Command::new("/usr/sbin/softwareupdate").args(["--install-rosetta", "--agree-to-license"]), Duration::from_secs(900))?;
                if out.status.success() && rosetta() { Ok(()) } else { Err("Apple did not send Rosetta. Check your internet and try again.".into()) }
            }
            "options" => inside::bring_back(&inside::file(&Engine::place()?).ok_or("Start Minecraft once first.")?),
            "engine" => own::anew(),
            _ => Err("There is no such repair.".into()),
        }
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_has_words_and_maybe_one_button() {
        assert_eq!(fine("Good."), json!({ "fine": true, "says": "Good.", "fix": null }));
        assert_eq!(wrong("Bad.", Some(("Mend", "mend"))), json!({ "fine": false, "says": "Bad.", "fix": ["Mend", "mend"] }));
    }
    #[test]
    #[ignore = "looks at this Mac"]
    fn on_this_mac() {
        for (name, run) in [("mac", (|| Ok(mac())) as fn() -> Answer<Value>), ("engine", || Ok(the_engine())), ("game", game), ("sign", sign), ("net", || Ok(internet())), ("options", options), ("worlds", worlds), ("packs", packs), ("last", || Ok(last()))] {
            let since = std::time::Instant::now();
            println!("{name}: {} in {:?}", run().unwrap_or_else(|e| json!(e)), since.elapsed());
        }
    }
}
