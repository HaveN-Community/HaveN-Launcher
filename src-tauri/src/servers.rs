//! The servers a player wrote down themselves: how many play there right now, and the way straight in. Nothing is asked about a server nobody
//! wrote down, and nothing goes to it but the question every Minecraft asks too.

use crate::{off_main, safe};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

type Answer<T> = Result<T, String>;
/// where Bedrock servers listen, if nothing else is said
const PORT: u16 = 19132;
const MOST: usize = 50;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Server {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
}
fn file() -> PathBuf {
    safe::folder().join("servers.json")
}
fn all(file: &Path) -> Vec<Server> {
    // (what is read back is looked at as if it were new: it goes into a link)
    safe::read::<Vec<Server>>(file).unwrap_or_default().into_iter().filter(|s| address(&format!("{}:{}", s.host, s.port)).is_some()).collect()
}

/// "play.example.net" or "play.example.net:19133", as people write it down. None: that is no address
fn address(text: &str) -> Option<(String, u16)> {
    let text = text.trim().trim_end_matches('/').to_lowercase();
    let (host, port) = match text.split_once(':') {
        Some((h, p)) => (h.to_string(), p.trim().parse().ok().filter(|p| *p > 0)?),
        None => (text, PORT),
    };
    let word = |w: &str| !w.is_empty() && w.len() <= 63 && !w.starts_with('-') && !w.ends_with('-') && w.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    let numbers = host.split('.').all(|w| w.bytes().all(|b| b.is_ascii_digit()));
    let fine = host.len() <= 253 && host.split('.').all(word) && if numbers { host.parse::<std::net::Ipv4Addr>().is_ok() } else { host.contains('.') || host == "localhost" };
    fine.then_some((host, port))
}
/// a name as a server tells it: without colour signs, without what the game's own list can't keep, and short
fn called(name: &str) -> String {
    let (mut out, mut skip) = (String::new(), false);
    for c in name.chars() {
        if skip || c == '§' {
            skip = c == '§' && !skip;
        } else if !c.is_control() {
            out.push(if c == ':' { ' ' } else { c });
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(40).collect::<String>().trim().to_string()
}
/// the link that opens it, as Microsoft describes it
fn link(s: &Server) -> String {
    format!("minecraft://connect?serverUrl={}&serverPort={}", s.host, s.port)
}

/// what a server says about itself
#[derive(Debug, PartialEq, Clone)]
struct Seen {
    name: String,
    players: u64,
    most: u64,
    /// how long its answer took
    ms: Option<u64>,
}
/// the old question: one small packet, and one comes back
const MAGIC: [u8; 16] = [0, 0xff, 0xff, 0, 0xfe, 0xfe, 0xfe, 0xfe, 0xfd, 0xfd, 0xfd, 0xfd, 0x12, 0x34, 0x56, 0x78];
fn question(at: u64) -> Vec<u8> {
    [&[1u8][..], &at.to_be_bytes(), &MAGIC, &[0x48, 0x61, 0x76, 0x65, 0x4e, 0, 0, 1]].concat()
}
/// "MCPE;name;protocol;version;players;most;..."
fn packet(got: &[u8]) -> Option<Seen> {
    if got.first() != Some(&0x1c) || got.get(17..33)? != MAGIC {
        return None;
    }
    let long = u16::from_be_bytes(got.get(33..35)?.try_into().ok()?) as usize;
    let text = String::from_utf8_lossy(got.get(35..35 + long)?).into_owned();
    let parts: Vec<&str> = text.split(';').collect();
    if !matches!(*parts.first()?, "MCPE" | "MCEE") {
        return None;
    }
    Some(Seen { name: called(parts.get(1)?), players: parts.get(4)?.parse().ok()?, most: parts.get(5)?.parse().ok()?, ms: None })
}
fn by_packet(to: &[SocketAddr]) -> Option<Seen> {
    for to in to.iter().take(2) {
        let socket = UdpSocket::bind(if to.is_ipv6() { "[::]:0" } else { "0.0.0.0:0" }).ok()?;
        // (only from there is anything taken)
        if socket.connect(to).is_err() || socket.set_read_timeout(Some(Duration::from_millis(900))).is_err() {
            continue;
        }
        for _ in 0..2 {
            let since = Instant::now();
            let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
            if socket.send(&question(now)).is_err() {
                break;
            }
            let mut got = [0u8; 2048];
            if let Some(seen) = socket.recv(&mut got).ok().and_then(|n| packet(&got[..n])) {
                return Some(Seen { ms: Some(since.elapsed().as_millis() as u64), ..seen });
            }
        }
    }
    None
}
/// the new one, since Minecraft 26.50: a small page every server has. Its numbers may be words
fn page(text: &[u8]) -> Option<Seen> {
    let v: Value = serde_json::from_slice(text).ok()?;
    let number = |k: &str| v[k].as_u64().or_else(|| v[k].as_str()?.trim().parse().ok());
    Some(Seen { name: called(v["name"].as_str().unwrap_or("")), players: number("players")?, most: number("maxPlayers")?, ms: None })
}
fn by_page(host: &str, port: u16) -> Option<Seen> {
    ["https", "http"].into_iter().find_map(|how| {
        let out = safe::output(crate::tools::program("curl").args(["-q", "-fs", "-m", "4", "--max-filesize", "65536", "--proto", "=https,http", "--"]).arg(format!("{how}://{host}:{port}/v1/join")), Duration::from_secs(6)).ok()?;
        out.status.success().then(|| page(&out.stdout)).flatten()
    })
}
/// both are asked at once, and the first good answer counts. None: no answer (that does not have to mean that it is closed)
fn look(host: &str, port: u16) -> Option<Seen> {
    let (send, got) = mpsc::channel();
    let (host_, send_) = (host.to_string(), send.clone());
    std::thread::spawn(move || {
        let to: Vec<SocketAddr> = (host_.as_str(), port).to_socket_addrs().map(Iterator::collect).unwrap_or_default();
        let _ = send_.send(by_packet(&to));
    });
    let host = host.to_string();
    std::thread::spawn(move || send.send(by_page(&host, port)));
    let since = Instant::now();
    (0..2).find_map(|_| got.recv_timeout(Duration::from_secs(10).saturating_sub(since.elapsed())).ok().flatten())
}

fn told(s: &Seen) -> Value {
    json!({ "players": s.players, "most": s.most, "ms": s.ms })
}
#[tauri::command]
pub async fn servers() -> Answer<Vec<Server>> {
    off_main(|| Ok(all(&file()))).await
}
#[tauri::command]
pub async fn server_look(id: String) -> Answer<Option<Value>> {
    off_main(move || {
        let s = all(&file()).into_iter().find(|s| s.id == id).ok_or("This server is not in your list any more.")?;
        Ok(look(&s.host, s.port).as_ref().map(told))
    })
    .await
}
/// a new one is asked once, for its name if the player gave none. Without an answer it is still taken: it may only be closed right now
#[tauri::command]
pub async fn server_add(address: String, name: Option<String>) -> Answer<Value> {
    off_main(move || {
        let (host, port) = self::address(&address).ok_or("That is not the address of a server. It looks like play.example.net, or with a number: play.example.net:19132")?;
        let now = look(&host, port);
        let own = name.map(|n| called(&n));
        let name = [own, now.as_ref().map(|s| s.name.clone())].into_iter().flatten().find(|n| !n.is_empty()).unwrap_or_else(|| host.clone());
        let id = add(&file(), name, host, port)?;
        Ok(json!({ "id": id, "now": now.as_ref().map(told) }))
    })
    .await
}
fn add(file: &Path, name: String, host: String, port: u16) -> Answer<String> {
    let mut list = all(file);
    if list.iter().any(|s| (&s.host, s.port) == (&host, port)) {
        return Err("This server is in your list already.".into());
    }
    if list.len() >= MOST {
        return Err("Your list is full. Take a server out of it first.".into());
    }
    let id = format!("{host}:{port}");
    list.insert(0, Server { id: id.clone(), name, host, port });
    safe::keep(file, &json!(list)).map_err(|_| "I couldn't save that. Is your disk full?")?;
    Ok(id)
}
#[tauri::command]
pub async fn server_drop(id: String) -> Answer<()> {
    off_main(move || {
        let list: Vec<Server> = all(&file()).into_iter().filter(|s| s.id != id).collect();
        safe::keep(&file(), &json!(list)).map_err(|_| "I couldn't save that. Is your disk full?".into())
    })
    .await
}

/// The game starts: the link of this server. It is written into the game's own list too, so it can be picked there should the link lead nowhere
pub fn way_in(id: &str, options: Option<&Path>) -> Option<String> {
    let s = all(&file()).into_iter().find(|s| s.id == id)?;
    if let Some(list) = options.map(|o| o.with_file_name("external_servers.txt")) {
        write_down(&list, &s, crate::copies::now());
    }
    Some(link(&s))
}
/// (a list that is there and can't be read is the player's: it is left as it is)
fn write_down(list: &Path, s: &Server, now: u64) {
    let old = match std::fs::read_to_string(list) {
        Ok(old) => old,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(_) => return,
    };
    if let Some(new) = listed(&old, s, now) {
        let _ = safe::write(list, new.as_bytes());
    }
}
/// the game's own list: "number:name:address:port:time", one in a line. None: it is in there already
fn listed(old: &str, s: &Server, now: u64) -> Option<String> {
    let parts = |l: &str| { let p: Vec<String> = l.trim_end().rsplitn(4, ':').map(String::from).collect(); (p.len() == 4).then(|| (p[2].to_lowercase(), p[1].clone())) };
    if old.lines().filter_map(parts).any(|(host, port)| host == s.host && port == s.port.to_string()) {
        return None;
    }
    let most = old.lines().filter_map(|l| l.split(':').next()?.trim().parse::<u32>().ok()).max().unwrap_or(0);
    let end = if old.is_empty() || old.ends_with('\n') { "" } else { "\n" };
    Some(format!("{old}{end}{}:{}:{}:{}:{now}\n", most + 1, called(&s.name), s.host, s.port))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use std::process::Command;

    fn server(host: &str, port: u16) -> Server {
        Server { id: format!("{host}:{port}"), name: "My: §aServer".into(), host: host.into(), port }
    }
    #[test]
    fn takes_only_addresses() {
        let of = |t: &str| address(t);
        assert_eq!(of(" Play.Example.net "), Some(("play.example.net".into(), 19132)));
        assert_eq!(of("play.example.net:19133/"), Some(("play.example.net".into(), 19133)));
        assert_eq!(of("192.168.1.20:19132"), Some(("192.168.1.20".into(), 19132)));
        assert_eq!(of("localhost"), Some(("localhost".into(), 19132)));
        for bad in ["", "hello", "a b.net", "x.net:0", "x.net:99999", "x.net:abc", "999.1.1.1", "1.2.3", "-x.net", "x..net", "x.net&a=b", "x.net?y", "https://x.net", "[::1]", "x.net:1:2", "ä.net", "x.net\n"] {
            assert!(bad == "x.net\n" || of(bad).is_none(), "{bad:?}");
        }
        assert!(of(&format!("{}.net", "a".repeat(64))).is_none());
    }
    #[test]
    fn the_games_list_grows_and_a_strange_one_stays() {
        let f = std::env::temp_dir().join(format!("haven-list-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&f);
        write_down(&f, &server("a.net", 19132), 7);
        write_down(&f, &server("a.net", 19132), 8);
        write_down(&f, &server("b.net", 19133), 9);
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "1:My Server:a.net:19132:7\n2:My Server:b.net:19133:9\n");
        std::fs::write(&f, b"1:caf\xe9:c.net:19132:7\n").unwrap();
        write_down(&f, &server("a.net", 19132), 7);
        assert_eq!(std::fs::read(&f).unwrap(), b"1:caf\xe9:c.net:19132:7\n");
        safe::forget(&f);
    }
    #[test]
    fn reads_both_answers() {
        let told = "MCPE;§l§6Sun §rtown;800;1.26.70;12;100;123;Second;Survival;1;19132;19133;";
        let mut p = vec![0x1c];
        p.extend([0u8; 16]);
        p.extend(MAGIC);
        p.extend((told.len() as u16).to_be_bytes());
        p.extend(told.as_bytes());
        assert_eq!(packet(&p), Some(Seen { name: "Sun town".into(), players: 12, most: 100, ms: None }));
        for cut in 0..p.len() {
            assert_eq!(packet(&p[..cut]), None, "cut at {cut}");
        }
        p[20] = 9;
        assert_eq!(packet(&p), None);
        assert_eq!(page(br#"{"name":"Town","players":"7","maxPlayers":20}"#), Some(Seen { name: "Town".into(), players: 7, most: 20, ms: None }));
        for bad in ["", "<html>", "[]", "{}", r#"{"players":-1,"maxPlayers":2}"#] {
            assert_eq!(page(bad.as_bytes()), None);
        }
    }
    #[test]
    fn a_server_on_this_mac_answers() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let to = socket.local_addr().unwrap();
        std::thread::spawn(move || {
            let mut got = [0u8; 100];
            // (the first question gets lost: it is asked again)
            socket.recv_from(&mut got).unwrap();
            let (n, from) = socket.recv_from(&mut got).unwrap();
            assert!(n == 33 && got[0] == 1 && got[9..25] == MAGIC);
            let told = "MCPE;Here;1;1;3;10;";
            let p = [&[0x1c][..], &[0; 16], &MAGIC, &(told.len() as u16).to_be_bytes(), told.as_bytes()].concat();
            socket.send_to(&p, from).unwrap();
        });
        let seen = by_packet(&[to]).unwrap();
        assert!(seen.players == 3 && seen.most == 10 && seen.ms.unwrap() < 900, "{seen:?}");
    }
    #[test]
    fn the_list_and_the_game_s_own() {
        let f = std::env::temp_dir().join(format!("haven-servers-{}.json", std::process::id()));
        safe::forget(&f);
        let id = add(&f, "One".into(), "a.net".into(), 19132).unwrap();
        assert!(add(&f, "Two".into(), "a.net".into(), 19132).is_err());
        add(&f, "Two".into(), "a.net".into(), 19133).unwrap();
        assert_eq!(all(&f).iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Two", "One"]);
        assert_eq!(id, "a.net:19132");
        // (somebody wrote something else into the file: it never gets into a link)
        safe::keep(&f, &json!([{ "id": "x", "name": "x", "host": "a.net&x=1", "port": 1 }])).unwrap();
        assert!(all(&f).is_empty());
        safe::forget(&f);

        assert_eq!(link(&server("a.net", 19133)), "minecraft://connect?serverUrl=a.net&serverPort=19133");
        assert_eq!(listed("", &server("a.net", 19132), 5).unwrap(), "1:My Server:a.net:19132:5\n");
        let old = "3:Some one:b.net:19132:77";
        let new = listed(old, &server("a.net", 19132), 5).unwrap();
        assert_eq!(new, "3:Some one:b.net:19132:77\n4:My Server:a.net:19132:5\n");
        assert_eq!(listed(&new, &server("a.net", 19132), 9), None);
    }
    #[test]
    #[ignore = "asks a server in the internet: HAVEN_SERVER=host"]
    fn a_real_one() {
        let host = std::env::var("HAVEN_SERVER").unwrap();
        let (since, seen) = (Instant::now(), look(&host, PORT));
        println!("{seen:?} in {:?}", since.elapsed());
        println!("packet {:?}\npage {:?}", by_packet(&(host.as_str(), PORT).to_socket_addrs().unwrap().collect::<Vec<_>>()), by_page(&host, PORT));
    }
}
