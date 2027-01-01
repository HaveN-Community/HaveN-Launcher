//! Blockintosh, the open source engine that runs the player's own copy of Minecraft for Windows on a Mac.
//! HaveN Launcher asks it for everything about the account and the game, the same way Blockintosh's own window does:
//! one command, answered in JSON. Sign-in happens in Microsoft's window, and the sign-in itself stays in the Mac's
//! Keychain with Blockintosh. This launcher never sees a password or a token.

use serde::Serialize;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::collections::VecDeque;
use std::process::{Command, Stdio};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::Mutex;
use std::time::Duration;
use crate::safe::{output, Held};

/// the version this launcher was written against; older ones do not have the one sign-in for Store and Xbox
const OLDEST: (u32, u32) = (0, 7);
const MINUTE: Duration = Duration::from_secs(60);
/// no answer may take longer. (Most come in half a second; macOS may ask the player for the password of their keychain in between)
const LONG: Duration = Duration::from_secs(600);
const PLACES: [&str; 2] = ["/Applications", "Applications"];

pub struct Engine {
    app: PathBuf,
    pub version: String,
    one_sign_in: bool,
    /// the launcher's own copy (own.rs), not Blockintosh's program
    pub own: bool,
}

#[derive(Serialize)]
pub struct Found {
    pub found: bool,
    pub version: String,
    pub supported: bool,
    /// whether this version can slow the game down on a hot Mac (0.7.1 can not yet)
    pub cools: bool,
    pub own: bool,
    /// Blockintosh itself is there too, to go back to
    pub other: bool,
    /// what only the own copy can: Wine's faster way to wait, and starting right in a realm
    pub quick: bool,
    pub realm: bool,
    pub join: bool,
    pub load: bool,
    /// no sound while another app is in front (native/window.m)
    pub hush: bool,
    /// Minecraft's newer menus in HaveN's look (menus.rs)
    pub menus: bool,
}

fn number(text: &str) -> (u32, u32) {
    let mut parts = text.split('.').map(|p| p.parse().unwrap_or(0));
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0))
}

/// the game always runs with Apple's Rosetta, whatever Blockintosh's own window has chosen
const ROSETTA: &str = "mcsoda-x64";

/// one of Blockintosh's own choices (the player makes them in its window), or nothing
fn choice(key: &str) -> Option<String> {
    let out = Command::new("/usr/bin/defaults").args(["read", "dev.bedrockonmacos.launcher", key]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !text.is_empty()).then_some(text)
}

impl Engine {
    pub fn find() -> Option<Engine> {
        let other = Engine::installed();
        crate::own::mine(other.as_ref()).map(|e| Engine { own: true, ..e }).or(other)
    }

    /// Blockintosh's own program
    pub fn installed() -> Option<Engine> {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        PLACES.iter().map(|p| if p.starts_with('/') { PathBuf::from(p) } else { home.join(p) }).find_map(|p| Engine::at(&p.join("Blockintosh.app")))
    }

    pub fn app(&self) -> &Path {
        &self.app
    }
    pub fn supported(&self) -> bool {
        number(&self.version) >= OLDEST
    }

    pub fn at(app: &Path) -> Option<Engine> {
        let told: Value = serde_json::from_str(&std::fs::read_to_string(app.join("Contents/Resources/backend/bundle.json")).ok()?).ok()?;
        Some(Engine {
            app: app.to_path_buf(),
            version: told["version"].as_str().unwrap_or("0").to_string(),
            one_sign_in: told["unifiedAuth"].as_bool().unwrap_or(false),
            own: false,
        })
    }

    pub fn told() -> Found {
        match Engine::find() {
            Some(e) => Found { found: true, supported: e.supported(), cools: e.knows("BOM_METAL_THERMAL_FPS"), own: e.own, other: Engine::installed().is_some(), quick: e.can("quick"), realm: e.can("realm"), join: e.can("join"), load: e.can("load"), hush: e.can("window"), menus: e.own && crate::own::takes_menus(&e.app), version: e.version },
            None => Found { found: false, supported: false, cools: false, own: false, other: false, quick: false, realm: false, join: false, load: false, hush: false, menus: false, version: String::new() },
        }
    }

    pub fn can(&self, what: &str) -> bool {
        self.own && crate::own::can(&self.app, what)
    }

    /// whether its part inside the game understands an option
    fn knows(&self, option: &str) -> bool {
        std::fs::read(self.app.join("Contents/Resources/backend/artifacts/libBlockintoshMetal.dylib")).is_ok_and(|b| b.windows(option.len()).any(|w| w == option.as_bytes()))
    }

    pub fn or_say() -> Result<Engine, String> {
        let engine = Engine::find().ok_or("Blockintosh is not installed yet.")?;
        if !engine.supported() {
            return Err("Your Blockintosh is too old. Please update it first.".into());
        }
        Ok(engine)
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut c = self.python();
        c.arg(self.app.join("Contents/Resources/backend/scripts/launcher_service.py"));
        c.args(["--profile", &self.profile(), "--runtime", ROSETTA]).args(args);
        c
    }

    fn profile(&self) -> String {
        choice("profile").unwrap_or("default".into())
    }

    /// Blockintosh's own Python, set up as its window sets it up
    fn python(&self) -> Command {
        let backend = self.app.join("Contents/Resources/backend");
        let python = backend.join("python/Python.framework/Versions/Current");
        let mut c = Command::new(python.join("bin/python3"));
        c.arg("-u").current_dir(&backend)
            .env("PATH", format!("{}/bin:/usr/bin:/bin:/usr/sbin:/sbin", python.display()))
            .env("PYTHONHOME", &python)
            .env("PYTHONNOUSERSITE", "1")
            .env("SSL_CERT_FILE", backend.join("python/cert.pem"))
            .env("BOM_CREDENTIAL_HELPER", self.app.join("Contents/MacOS/BedrockCredentials"))
            .env("BOM_SIGN_IN_MODE", if self.one_sign_in && choice("unifiedSignInEnabled.v1").as_deref() != Some("0") { "unified" } else { "separate" })
            .env_remove("PYTHONPATH")
            .env_remove("VIRTUAL_ENV")
            .stdin(Stdio::null());
        if self.one_sign_in {
            c.env("BOM_UNIFIED_AUTH", "1");
        }
        // (Python turns its scripts into code before it runs them. A start needs six Pythons, and each did that anew: 0.46 seconds for
        // a question instead of 0.18. Only for the own engine: Blockintosh's program stays as its makers want it)
        match crate::own::compiled(&self.app).filter(|_| self.own) {
            Some(place) => c.env("PYTHONPYCACHEPREFIX", place).env_remove("PYTHONDONTWRITEBYTECODE"),
            None => c.env("PYTHONDONTWRITEBYTECODE", "1"),
        };
        c
    }

    /// turns all the engine's scripts into code once, so that the first start after an update is as quick as the next ones
    pub fn warm(&self) {
        if self.own {
            let _ = output(self.python().args(["-m", "compileall", "-q"]).arg(self.app.join("Contents/Resources/backend/scripts")), MINUTE * 5);
        }
    }

    /// a question with one answer
    pub fn ask(&self, args: &[&str]) -> Result<Value, String> {
        // (only this one works something out for the graphics, and that once for each Minecraft)
        let most = if args.first() == Some(&"arke-prepare") { MINUTE * 15 } else { LONG };
        let out = output(&mut self.command(args), most)?;
        let text = String::from_utf8_lossy(&out.stdout);
        if !out.status.success() {
            return Err(last_error(&text).or_else(|| plain(&String::from_utf8_lossy(&out.stderr))).map(|w| kind(&w)).unwrap_or("Blockintosh could not do that.".into()));
        }
        serde_json::from_str(text.trim()).or_else(|_| text.lines().rev().find_map(|l| serde_json::from_str(l).ok()).ok_or(())).map_err(|_| "Blockintosh gave an answer I can't read.".into())
    }

    /// something to change; its words do not matter, only whether it worked
    pub fn set(&self, args: &[&str]) -> Result<(), String> {
        // (a big world that comes in, or an old Minecraft of 2 GB that goes, is allowed to take its time)
        let most = if ["import-content", "delete-build"].iter().any(|w| args.first() == Some(w)) { MINUTE * 60 } else { LONG };
        let out = output(&mut self.command(args), most)?;
        if out.status.success() {
            return Ok(());
        }
        Err(plain(&String::from_utf8_lossy(&out.stderr)).map(|w| kind(&w)).unwrap_or("Blockintosh could not change that.".into()))
    }

    /// something that takes long: every line it says goes to `tell`, and `tell` hears Null twice a second meanwhile
    pub fn follow(&self, args: &[&str], extra: &[(&str, String)], tell: impl FnMut(Value)) -> Result<(), String> {
        let mut c = self.command(args);
        c.envs(extra.iter().map(|(k, v)| (*k, v.as_str())));
        listen(c, false, tell)
    }

    /// Minecraft from the Microsoft Store, with the player's own sign-in: the newest one, or one from the list. The version from
    /// before stays, in case the new one does not start; what this launcher got before that is thrown away (2.3 GB each)
    pub fn get_game(&self, version: Option<&str>, mut tell: impl FnMut(Value)) -> Result<(), String> {
        let before = self.ask(&["status"])?["installed"].clone();
        let has = |all: &Value, path: &str| all.as_array().into_iter().flatten().any(|b| b["path"] == path);
        let mut new = None;
        let c = self.command(&["download", "--edition", "release", "--version", version.unwrap_or("latest"), "--side-by-side"]);
        listen(c, true, |e| {
            if e["type"] == "installed-build" {
                new = e["build"]["path"].as_str().map(String::from);
            }
            tell(e)
        })?;
        let mut got: Vec<String> = crate::safe::read(&got()).unwrap_or_default();
        got.extend(new.filter(|n| !has(&before, n)));
        if let Ok(now) = self.ask(&["status"]) {
            got.retain(|g| has(&now["installed"], g));
            for path in old(&now["installed"], &got) {
                if self.set(&["delete-build", "--game-dir", &path]).is_ok() {
                    got.retain(|g| *g != path);
                }
            }
        }
        let _ = crate::safe::keep(&self::got(), &json!(got));
        Ok(())
    }

    /// a Minecraft that is newer than the installed one, if there is one
    pub fn newer(&self) -> Result<Option<String>, String> {
        let known = self.ask(&["catalogue", "--edition", "release"])?;
        let now = self.ask(&["status"])?;
        Ok(ahead(&known, &now["installed"]))
    }
    /// One sign-in for Xbox and the Store, the way Blockintosh's own first setup does it: it saves the account AND makes the
    /// profile use it. (`xbox-add` only saves it: the profile went on looking for the Store sign-in in its old place, found
    /// nothing, and asked for a sign-in again and again. 2026-12-30)
    pub fn sign_in(&self, tell: impl FnMut(Value) + Copy) -> Result<(), String> {
        let seen = self.ask(&["onboarding-status"])?;
        let place = seen["storeScope"].as_str().ok_or("Blockintosh could not say who is signed in.")?;
        self.follow(&["onboarding-login", "--expected-store-scope", place], &[], tell)?;
        // (with "one sign-in" switched off in Blockintosh, that was the Store alone)
        if !self.ask(&["status"])?["xbox"]["linked"].as_bool().unwrap_or(false) {
            self.follow(&["xbox-add"], &[], tell)?;
        }
        Ok(())
    }

    pub fn sign_out(&self) -> Result<(), String> {
        let all = self.ask(&["status"])?;
        match all["effectiveAccount"].as_str() {
            Some(id) => self.set(&["xbox-logout", "--account", id]),
            None => Ok(()),
        }
    }

    /// points the profile at the Store sign-in the player's own account already has: Blockintosh's own function, under its
    /// own lock, and only when the place the profile looks in is empty
    fn mend(&self) -> Result<(), String> {
        const MEND: &str = "import fcntl, sys
sys.path.insert(0, 'scripts')
import launcher_accounts as a
from launcher_profiles import DATA
profile = sys.argv[sys.argv.index('--profile') + 1]
with (DATA / 'operation.lock').open('a') as lock:
    fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    mine = a.find_account(a.resolve(profile))
    if a.store_status(mine['storeScope'])['saved'] and not a.store_status(a.store_scope(profile))['saved']:
        a.assign_store_scope(profile, mine['storeScope'])
";
        let mut c = self.python();
        let out = output(c.args(["-c", MEND, "--profile", &self.profile()]), LONG)?;
        out.status.success().then_some(()).ok_or("Blockintosh could not change that.".into())
    }

    /// what the launcher shows about the player: a name, whether both sign-ins are there, the game, whether it runs
    pub fn session(&self) -> Result<Value, String> {
        let mut all = self.ask(&["status"])?;
        if lost(&all) && self.mend().is_ok() {
            all = self.ask(&["status"])?;
        }
        let mut told = short(&all);
        *GAME.held() = told["game"].as_str().unwrap_or("").into();
        *WHO.held() = player(&all);
        told["face"] = json!(all["xbox"]["avatarPath"].as_str().and_then(face));
        if let Some(place) = all["contentPath"].as_str().map(shared) {
            told["inside"] = crate::inside::file(&place).and_then(|f| std::fs::read_to_string(f).ok()).map(|t| crate::inside::read(&t)).into();
            *PLACE.held() = Some(place);
        }
        Ok(told)
    }

    /// the player's own Xbox picture, fetched anew when the kept one is older than a day (the engine asks Xbox for it, as its own window does)
    pub fn face(&self) -> Option<String> {
        let account = self.ask(&["status"]).ok()?["effectiveAccount"].as_str()?.to_string();
        self.ask(&["account-picture", "--account", &account]).ok()?;
        self.ask(&["status"]).ok()?["xbox"]["avatarPath"].as_str().and_then(face)
    }

    /// the realm page's questions (realms.py). Only an answer comes back, never the pass it was asked with
    pub fn realms(&self, what: &str, args: &[String]) -> Result<Value, String> {
        let mut version = GAME.held().clone();
        if version.is_empty() {
            version = self.ask(&["status"]).ok().and_then(|all| newest(&all["installed"]).and_then(|b| b["version"].as_str()).map(String::from)).unwrap_or("0.0.0".into());
        }
        let out = output(self.python().args(["-c", include_str!("realms.py"), &self.profile(), &version, what]).args(args), LONG)?;
        let mut said: Value = serde_json::from_slice(&out.stdout).map_err(|_| "I can't see your realms right now.".to_string())?;
        match said["wrong"].as_str() {
            Some(w) => Err(w.to_string()),
            None => Ok(said["told"].take()),
        }
    }

    /// the friends' open worlds (friends.py). Nothing, when Xbox does not say: the friends themselves are there all the same
    pub fn worlds(&self) -> Vec<Value> {
        let out = output(self.python().args(["-c", include_str!("friends.py"), &self.profile(), "worlds"]), MINUTE);
        let said: Value = out.ok().and_then(|o| serde_json::from_slice(&o.stdout).ok()).unwrap_or_default();
        let all = said["worlds"].as_array().cloned().unwrap_or_default();
        all.iter().for_each(remember);
        all
    }

    /// looks whether all of Minecraft's files are there and as big as they should be (0.8 seconds). None: it could not be told
    fn files(&self, game: &str) -> Result<Option<bool>, String> {
        const LOOK: &str = "import sys
sys.path.insert(0, 'scripts')
import launcher_installation as i
try:
    i.verify(sys.argv[1])
except RuntimeError as e:
    print('broken' if 'missing or incomplete' in str(e) else 'unsure')
else:
    print('whole')
";
        let out = output(self.python().args(["-c", LOOK, game]), LONG)?;
        match String::from_utf8_lossy(&out.stdout).trim() {
            "whole" => Ok(Some(true)),
            "broken" => Ok(Some(false)),
            "unsure" => Ok(None),
            _ => Err("I couldn't look at Minecraft's files.".into()),
        }
    }
    /// the same for the Minecraft that is played, to show it beside its version
    pub fn whole(&self) -> Result<Option<bool>, String> {
        let now = self.ask(&["status"])?;
        newest(&now["installed"]).and_then(|b| b["path"].as_str()).map_or(Ok(None), |path| self.files(path))
    }
    /// gets the same Minecraft again when some of its files are broken, and then throws the broken one away. True: it had to
    pub fn mend_game(&self, tell: impl FnMut(Value), broken: impl FnOnce() -> Result<(), String>) -> Result<bool, String> {
        let of = |all: &Value| newest(all).and_then(|b| Some((b["path"].as_str()?.to_string(), b["version"].as_str()?.to_string())));
        let (path, version) = of(&self.ask(&["status"])?["installed"]).ok_or("Minecraft is not installed yet.")?;
        if self.files(&path)? == Some(true) {
            return Ok(false);
        }
        broken()?;
        self.get_game(Some(&version), tell)?;
        let now = self.ask(&["status"])?["installed"].clone();
        let new = now.as_array().into_iter().flatten().any(|b| b["version"] == version.as_str() && b["edition"] == "release" && b["path"] != path.as_str());
        if !new {
            return Err("Minecraft's files are still broken. Please try again later.".into());
        }
        self.set(&["delete-build", "--game-dir", &path])?;
        Ok(true)
    }

    /// Minecraft's com.mojang folder, as Blockintosh told it
    pub fn place() -> Result<PathBuf, String> {
        if let Some(p) = PLACE.held().clone() {
            return Ok(p);
        }
        Engine::place_yet()?.ok_or("Minecraft has no folder yet. Start it once.".into())
    }
    /// the same. None: the engine is fine, but Minecraft was never started
    pub fn place_yet() -> Result<Option<PathBuf>, String> {
        if let Some(p) = PLACE.held().clone() {
            return Ok(Some(p));
        }
        let place = Engine::or_say()?.ask(&["status"])?["contentPath"].as_str().map(shared);
        *PLACE.held() = place.clone();
        Ok(place)
    }
}
static PLACE: Mutex<Option<PathBuf>> = Mutex::new(None);
/// the folder with one folder for each player (Users/<number>): their worlds and pictures are in there
pub fn users() -> Result<PathBuf, String> {
    Engine::place()?.ancestors().nth(3).map(Path::to_path_buf).ok_or("Minecraft has no folder yet. Start it once.".into())
}
/// the way into each world the page knows, by its key: the page itself never gets the numbers of players
static LINKS: Mutex<std::collections::BTreeMap<String, String>> = Mutex::new(std::collections::BTreeMap::new());
fn remember(world: &Value) {
    if let (Some(key), Some(link)) = (world["key"].as_str(), world["link"].as_str()) {
        LINKS.held().insert(key.into(), link.into());
    }
}
pub fn link_of(key: &str) -> Option<String> {
    LINKS.held().get(key).cloned()
}
/// the version of the player's Minecraft: Realms wants to know it
static GAME: Mutex<String> = Mutex::new(String::new());
/// the Xbox account that is signed in: asked with every look at the session. (The engine's own name for it is a new one after each sign-in, so it is no use here)
fn player(all: &Value) -> Option<String> {
    all["xbox"]["xuid"].as_str().filter(|x| all["xbox"]["linked"] == true && !x.is_empty()).map(String::from)
}
static WHO: Mutex<Option<String>> = Mutex::new(None);
pub fn who() -> Option<String> {
    WHO.held().clone()
}
/// what is on its way right now, as a process group: only a download is ever here, never the game
static LOADING: Mutex<Option<u32>> = Mutex::new(None);
/// ends a running download: its helper programs too, else they would get gigabytes for nobody. What it had is thrown away
pub fn stop_load() -> bool {
    LOADING.held().take().is_some_and(|group| Command::new("/bin/kill").args(["-INT", "--", &format!("-{group}")]).output().is_ok_and(|o| o.status.success()))
}

/// runs it and passes on what it says. `load`: a download, which `stop_load` can end, and for which the Mac stays awake
fn listen(mut c: Command, load: bool, mut tell: impl FnMut(Value)) -> Result<(), String> {
    if load {
        std::os::unix::process::CommandExt::process_group(&mut c, 0);
    }
    let mut child = c.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Blockintosh did not start.".to_string())?;
    if load {
        *LOADING.held() = Some(child.id());
        let _ = Command::new("/usr/bin/caffeinate").args(["-i", "-w", &child.id().to_string()]).spawn();
    }
    // (both are read all the time: a pipe nobody reads fills up, and the game would wait for it)
    let (send, lines) = std::sync::mpsc::channel::<(bool, String)>();
    let read = |pipe: Option<Box<dyn Read + Send>>, wrong: bool| {
        let send = send.clone();
        std::thread::spawn(move || {
            let mut pipe = BufReader::new(match pipe { Some(p) => p, None => return });
            let mut line = Vec::new();
            while matches!(pipe.by_ref().take(65536).read_until(b'\n', &mut line), Ok(n) if n > 0) {
                if send.send((wrong, String::from_utf8_lossy(&line).trim_end().to_string())).is_err() {
                    break;
                }
                line.clear();
            }
        });
    };
    read(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>), false);
    read(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>), true);
    drop(send);
    let (mut said, mut wrong, mut ended) = (VecDeque::new(), None, None);
    loop {
        match lines.recv_timeout(Duration::from_millis(500)) {
            Ok((bad, line)) => match serde_json::from_str::<Value>(&line) {
                Ok(v) if v.is_object() => {
                    if v["type"].as_str().is_some_and(|t| t.ends_with("error")) {
                        wrong = v["message"].as_str().map(String::from);
                    }
                    tell(v);
                }
                _ => {
                    tell(json!({ "line": line }));
                    if bad {
                        said.push_back(line);
                        if said.len() > 60 {
                            said.pop_front();
                        }
                    }
                }
            },
            // (what the game leaves running can hold the pipes open: the end is the end of Blockintosh's own process)
            Err(RecvTimeoutError::Timeout) if ended.is_some() => break,
            Err(RecvTimeoutError::Timeout) => tell(Value::Null),
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if ended.is_none() {
            ended = child.try_wait().map_err(|_| "Blockintosh stopped.".to_string())?;
            if load && ended.is_some() {
                LOADING.held().take(); // (its number may belong to another program from now on)
            }
        }
    }
    let ended = match ended {
        Some(e) => e,
        None => child.wait().map_err(|_| "Blockintosh stopped.".to_string())?,
    };
    if ended.success() {
        return Ok(());
    }
    Err(wrong.or_else(|| plain(&Vec::from(said).join("\n"))).map(|w| kind(&w)).unwrap_or("Blockintosh stopped before it was done.".into()))
}

/// Blockintosh tells the folder of whoever played last (Users/<number>/games/com.mojang). Packs for everybody are beside it, in
/// Users/Shared, and that is the com.mojang a developer means
fn shared(told: &str) -> PathBuf {
    let told = PathBuf::from(told);
    let place = told.ancestors().nth(3).map(|users| users.join("Shared/games/com.mojang")).filter(|p| p.is_dir());
    place.and_then(|p| p.canonicalize().ok()).unwrap_or(told)
}

/// the player's account has its Store sign-in, but the profile looks for it somewhere else
fn lost(all: &Value) -> bool {
    let mine = all["accounts"].as_array().into_iter().flatten().find(|a| a["id"].is_string() && a["id"] == all["effectiveAccount"]);
    all["running"] != true && all["store"]["saved"] == false && mine.is_some_and(|a| a["authProvider"] == "blockintosh-v1" && a["store"]["saved"] == true)
}

/// Blockintosh's technical words, said so that a player knows what is going on. None: nothing worth saying
pub fn friendly(words: &str) -> Option<&'static str> {
    const SAYS: [(&str, &str); 10] = [
        ("network error", "Microsoft is slow to answer. Still trying..."),
        ("Wine prefix init", "Updating the Windows part. This takes about half a minute, and only after a change of Blockintosh..."),
        ("Registry import", "Setting up Windows..."),
        ("Starting licensed", "Checking with Microsoft that you own Minecraft..."),
        ("Licensed main image", "Opening Minecraft..."),
        ("Store and Xbox", "Please sign in, in Microsoft's window..."),
        ("Opening Microsoft", "Please sign in, in Microsoft's window..."),
        ("Verifying the Microsoft", "Checking your account..."),
        ("Preparing Xbox", "Getting your Xbox account ready..."),
        ("Preparing runtime", "Getting it ready to play..."),
    ];
    SAYS.iter().find(|(has, _)| words.contains(has)).map(|(_, say)| *say)
}
/// the same for what went wrong
fn kind(words: &str) -> String {
    let has = |list: &[&str]| list.iter().any(|w| words.contains(w));
    if has(&["xbl_", "network", "could not reach", "timed out"]) {
        "Microsoft's servers did not answer. Check your internet and try again.".into()
    } else if has(&["unified sign-in", "no longer accepts", "Store sign-in is still required", "exchange MS token"]) {
        "Microsoft did not accept the saved sign-in. Sign in once more and Minecraft starts by itself.".into()
    } else if has(&["Too many devices"]) {
        "Too many devices use your Microsoft account. Take an old one off the list, then press Play again.".into()
    } else if has(&["missing or incomplete game files", "installation verification failed"]) {
        "Some of Minecraft's files are broken. Press Repair: your worlds stay as they are.".into()
    } else if has(&["Rosetta 2 is required"]) {
        "Minecraft needs Rosetta from Apple. Open Terminal, type softwareupdate --install-rosetta and press Enter. Then press Play again.".into()
    } else if has(&["not enough free space"]) {
        "Your disk is full. Make some room and try again.".into()
    } else if has(&["Another launcher operation"]) {
        "Blockintosh is busy with something else. Close its window and try again.".into()
    } else {
        words.to_string()
    }
}

/// a small picture as the page can show it: without its place on this Mac
fn face(file: &str) -> Option<String> {
    let all = std::fs::read(file).ok().filter(|b| b.len() < 1_500_000)?;
    let kind = if all.starts_with(b"\x89PNG") { "png" } else if all.starts_with(&[0xff, 0xd8]) { "jpeg" } else { return None };
    Some(format!("data:image/{kind};base64,{}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, all)))
}
/// from Blockintosh's long answer only what this launcher shows; no ids, no paths to accounts
fn short(all: &Value) -> Value {
    let build = newest(&all["installed"]);
    // (each way has its own upscaling; Metal 3 is only for Apple's)
    let backend = all["graphicsBackend"].as_str().unwrap_or("");
    let mullion = backend == "dxmt";
    let lane = if mullion { "mullion" } else { "gptk" };
    json!({
        "name": all["xbox"]["gamertag"],
        "signedIn": all["xbox"]["linked"].as_bool().unwrap_or(false),
        "store": all["store"]["saved"].as_bool().unwrap_or(false),
        "game": build.map(|b| b["version"].clone()),
        "running": all["running"].as_bool().unwrap_or(false),
        "fps": all["graphics"]["fps"], "vsync": all["graphics"]["vsync"], "sharp": all["highDPI"], "scale": all[format!("{lane}MetalFXScale")], "edge": all[format!("{lane}MetalFXSharpness")], "draw": if mullion { "mullion" } else { "apple" }, "older": if mullion { &Value::Null } else { &all["metal3Fallback"] }, "fresh": all["treatmentCacheWorkaround"]["release"].as_bool().unwrap_or(false), "backend": all["graphicsBackend"],
    })
}

fn parts(build: &Value) -> Vec<u32> {
    build["version"].as_str().unwrap_or("").split('.').map(|p| p.parse().unwrap_or(0)).collect()
}
/// the newest normal Minecraft that is installed (not the Preview)
pub fn newest(installed: &Value) -> Option<&Value> {
    installed.as_array()?.iter().filter(|b| b["edition"] == "release").max_by_key(|b| parts(b))
}
/// the newest one of the list, if it is newer than what is installed
fn ahead(known: &Value, installed: &Value) -> Option<String> {
    let new = known.as_array()?.iter().max_by_key(|b| parts(b))?;
    (parts(new) > parts(newest(installed)?)).then(|| new["version"].as_str().map(String::from)).flatten()
}

/// the folders this launcher got itself: only those does it ever throw away
fn got() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Library/Application Support/HaveN Launcher/got.json")
}
/// those of them that are older than the newest two
fn old(installed: &Value, got: &[String]) -> Vec<String> {
    let mut all: Vec<&Value> = installed.as_array().into_iter().flatten().filter(|b| b["edition"] == "release").collect();
    all.sort_by_key(|b| std::cmp::Reverse(parts(b)));
    all.iter().skip(2).filter_map(|b| b["path"].as_str()).filter(|p| got.iter().any(|g| g == p)).map(String::from).collect()
}

fn last_error(text: &str) -> Option<String> {
    text.lines().rev().filter_map(|l| serde_json::from_str::<Value>(l).ok()).find_map(|v| v["message"].as_str().map(String::from))
}

/// the last line of an error a player can read: no traces, no paths, not long
fn plain(text: &str) -> Option<String> {
    let line = text.lines().rev().map(str::trim).find(|l| !l.is_empty())?;
    let line = line.split_once("Error: ").map_or(line, |(_, rest)| rest);
    // (these carry a link or a folder, and are worth telling all the same: `kind` says them without it)
    if ["Too many devices", "not enough free space"].iter().any(|w| line.contains(w)) {
        return Some(line.to_string());
    }
    (!line.contains('/') && !line.starts_with("File ") && line.len() < 240).then(|| line.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_face_is_a_picture_or_nothing() {
        let file = std::env::temp_dir().join(format!("haven-face-{}", std::process::id()));
        let say = |what: &[u8]| { std::fs::write(&file, what).unwrap(); face(file.to_str().unwrap()) };
        assert_eq!(say(b"\x89PNG").as_deref(), Some("data:image/png;base64,iVBORw=="));
        assert_eq!(say(b"<html>"), None);
        std::fs::remove_file(&file).unwrap();
        assert_eq!(face(file.to_str().unwrap()), None);
    }

    #[test]
    fn packs_are_in_the_shared_folder() {
        let p = std::env::temp_dir().join(format!("haven-shared-{}", std::process::id()));
        for who in ["Shared", "123"] {
            std::fs::create_dir_all(p.join("Users").join(who).join("games/com.mojang")).unwrap();
        }
        let of = |who: &str| p.join("Users").join(who).join("games/com.mojang");
        assert_eq!(shared(of("123").to_str().unwrap()), of("Shared").canonicalize().unwrap());
        assert_eq!(shared(of("Shared").to_str().unwrap()), of("Shared").canonicalize().unwrap());
        std::fs::remove_dir_all(of("Shared")).unwrap();
        assert_eq!(shared(of("123").to_str().unwrap()), of("123"));
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn newest_is_by_number_and_never_the_preview() {
        let all = json!([{"version": "1.26.9", "edition": "release", "path": "a"}, {"version": "1.26.70", "edition": "release", "path": "b"}, {"version": "1.27.0", "edition": "preview", "path": "c"}]);
        assert_eq!(newest(&all).unwrap()["path"], "b");
        assert!(newest(&json!([])).is_none());
    }

    #[test]
    fn a_new_version_is_seen_and_only_our_own_old_ones_go() {
        let b = |v: &str, p: &str| json!({ "version": v, "edition": "release", "path": p });
        let known = json!([{ "version": "1.26.71.1" }, { "version": "1.26.100.2" }, { "version": "1.26.9.0" }]);
        assert_eq!(ahead(&known, &json!([b("1.26.71.1", "a")])).as_deref(), Some("1.26.100.2"));
        assert_eq!(ahead(&known, &json!([b("1.26.100.2", "a"), b("1.26.9.0", "b")])), None);
        assert_eq!(ahead(&known, &json!([b("1.27.0.1", "a")])), None, "the list is behind the store");
        assert_eq!(ahead(&known, &json!([])), None);
        assert_eq!(ahead(&json!({}), &json!([b("1.26.71.1", "a")])), None);
        let all = json!([b("1.26.63.1", "mine"), b("1.26.71.1", "new"), b("1.26.65.1", "theirs"), b("1.26.70.3", "before"), { "version": "1.0.0", "edition": "preview", "path": "preview" }]);
        assert_eq!(old(&all, &["mine", "new", "before", "preview"].map(String::from)), ["mine"]);
        assert!(old(&all, &[]).is_empty());
    }

    #[test]
    fn a_download_ends_with_all_its_helpers() {
        let p = std::env::temp_dir().join(format!("haven-stop-{}", std::process::id()));
        let _ = std::fs::remove_file(&p);
        let mut c = Command::new("/bin/sh");
        c.args(["-c", "/bin/sh -c 'echo $$ > \"$0\"; echo {\\\"type\\\":\\\"x\\\"}; exec sleep 300' \"$0\"; echo done"]).arg(&p);
        let (since, mut heard) = (std::time::Instant::now(), 0);
        let end = listen(c, true, |v| if v["type"] == "x" { heard += 1; assert!(stop_load()); });
        assert!(end.is_err() && heard == 1 && since.elapsed().as_secs() < 20);
        let helper = std::fs::read_to_string(&p).unwrap();
        assert!(!Command::new("/bin/kill").args(["-0", helper.trim()]).output().unwrap().status.success(), "the helper still runs");
        assert!(!stop_load(), "nothing is on its way any more");
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn a_lost_store_sign_in_is_seen() {
        let all = |mine: bool, used: bool, who: &str| json!({ "running": false, "effectiveAccount": "a", "store": { "saved": used }, "accounts": [{ "id": "a", "authProvider": who, "store": { "saved": mine } }] });
        assert!(lost(&all(true, false, "blockintosh-v1")));
        assert!(!lost(&all(true, true, "blockintosh-v1")));
        assert!(!lost(&all(false, false, "blockintosh-v1")));
        assert!(!lost(&all(true, false, "old")));
        assert!(!lost(&json!({ "store": { "saved": false }, "accounts": [] })));
    }

    #[test]
    fn players_read_no_technical_words() {
        assert_eq!(friendly("xbl_preauth: sisu-playfab failed (network error)."), Some("Microsoft is slow to answer. Still trying..."));
        assert_eq!(friendly("002c:err:wineboot:process_run_key Error"), None);
        assert!(!kind("xbl_preauth: device.auth POST failed").contains("xbl"));
        assert!(kind("The Microsoft Store operation could not complete. Retry unified sign-in if needed.").contains("once more"));
        assert_eq!(kind("Close Minecraft first."), "Close Minecraft first.");
        assert!(kind("Rosetta 2 is required to run Minecraft on this Apple-silicon Mac.").starts_with("Minecraft needs Rosetta"));
        let said = |text: &str| kind(&plain(text).unwrap());
        assert!(said("Too many devices are linked to this Microsoft account, so Microsoft will not license the game to this Mac. Remove a device you no longer use at https://account.microsoft.com/devices/content, then try again.").starts_with("Too many devices use"));
        assert_eq!(said("RuntimeError: Minecraft download stopped because there is not enough free space in /Users/x/games. Free 3 GB."), "Your disk is full. Make some room and try again.");
        assert!(said("RuntimeError: Minecraft has missing or incomplete game files. Reinstall this same build to repair its assets before launching. Your worlds have not been modified.").contains("Press Repair"));
    }

    #[test]
    fn versions() {
        assert!(number("0.7.1") >= OLDEST && number("0.10.0") >= OLDEST && number("0.6.9") < OLDEST);
    }

    #[test]
    fn an_error_shows_no_paths() {
        assert_eq!(plain("Traceback\n  File \"/Users/x/a.py\"\nRuntimeError: Close Minecraft first.\n").as_deref(), Some("Close Minecraft first."));
        assert_eq!(plain("FileNotFoundError: /Users/x/secret"), None);
    }

    #[test]
    fn a_session_carries_no_ids() {
        // (whose worlds they are goes by the Xbox account, never by the engine's own id of a sign-in)
        assert_eq!(player(&json!({"effectiveAccount": "a", "xbox": {"xuid": "123", "linked": true}})), player(&json!({"effectiveAccount": "b", "xbox": {"xuid": "123", "linked": true}})));
        assert_eq!((player(&json!({"effectiveAccount": "a", "xbox": {"xuid": "123", "linked": false}})), player(&json!({"xbox": {"linked": true}}))), (None, None));
        let s = short(&json!({"xbox": {"gamertag": "Player", "xuid": "123", "linked": true}, "store": {"saved": true}, "installed": [], "running": false})).to_string();
        assert!(s.contains("Player") && !s.contains("123"));
    }

    /// asks the Blockintosh on this Mac, changes nothing, and says only yes, no and how many:
    /// cargo test real -- --ignored --nocapture
    /// the start alone finds out that a sign-in is gone: nobody asks before it any more
    #[test]
    fn a_start_without_a_sign_in_is_explained() {
        let mut c = Command::new("/bin/sh");
        c.args(["-c", "echo '{\"type\":\"launch\"}'; echo 'Microsoft Store sign-in is still required for this profile. Sign in with the account that owns Minecraft, then press Play again.' >&2; exit 1"]);
        assert!(listen(c, false, |_| {}).unwrap_err().starts_with("Microsoft did not accept the saved sign-in."));
    }

    /// how long a question takes, and that a start that can't be ends with words: cargo test quick_answers -- --ignored --nocapture
    #[test]
    #[ignore = "needs the engine"]
    fn quick_answers() {
        assert!(!crate::meter::running(), "not while somebody plays");
        let engine = Engine::or_say().unwrap();
        for _ in 0..4 {
            let t = std::time::Instant::now();
            engine.ask(&["status"]).unwrap();
            println!("own {} status {:.2} s", engine.own, t.elapsed().as_secs_f64());
        }
        let backend = engine.ask(&["status"]).unwrap()["graphicsBackend"].as_str().unwrap().to_string();
        let t = std::time::Instant::now();
        println!("{:?} after {:.2} s", engine.follow(&["play", "--game-dir", "/nowhere", "--graphics-backend", &backend], &[], |_| {}), t.elapsed().as_secs_f64());
    }

    #[test]
    #[ignore = "needs Blockintosh"]
    fn real_answers() {
        let engine = Engine::or_say().unwrap();
        let me = engine.session().unwrap();
        println!("version {} | signed in {} | store {} | name {} | game {} | running {}", engine.version, me["signedIn"], me["store"], me["name"].is_string(), me["game"], me["running"]);
        println!("it is known who plays: {}", who().is_some());
        println!("newer than that: {:?}", engine.newer().unwrap());
        println!("all files there: {:?}", engine.whole().unwrap());
        println!("fps {} | vsync {} | sharp {} | scale {}", me["fps"], me["vsync"], me["sharp"], me["scale"]);
        let all = engine.ask(&["friends"]).unwrap();
        let list = all["friends"].as_array().cloned().unwrap_or_default();
        let faces: std::collections::BTreeSet<String> = list.iter().filter_map(|f| f["avatarURL"].as_str()).map(|u| u.split('/').take(3).collect::<Vec<_>>().join("/")).collect();
        let worlds = engine.worlds();
        println!("open worlds: {} | all have a way in: {}", worlds.len(), worlds.iter().all(|w| w["key"].as_str().and_then(link_of).is_some()));
        println!("friends: {} | {} of them, {} online | pictures from {faces:?}", all["state"], list.len(), list.iter().filter(|f| f["online"] == true).count());
    }
}
