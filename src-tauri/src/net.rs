//! Where packets get lost: between this Mac and the player's own router, or behind it. Lost packets make other players jump and
//! blocks come back, and no launcher can bring them back; but it can say which half of the way is the bad one, and what helps
//! there. It runs only when the player asks for it: fifty small pings to the router and fifty to Cloudflare's public 1.1.1.1.

use serde_json::{json, Value};
use std::process::Command;

const MANY: u32 = 50;

/// one half of the way
#[derive(Clone, Copy, Debug, PartialEq)]
struct Way {
    /// of a hundred packets
    lost: f64,
    /// how long one takes there and back, and how much that changes (ms)
    time: f64,
    wobble: f64,
}
/// how this Mac hears the router
#[derive(Clone, Copy, Debug, PartialEq)]
struct Air {
    /// dBm: about -40 beside the router, -70 is far away
    strong: i64,
    /// the old, crowded kind of Wi-Fi
    slow_band: bool,
}

fn read(text: &str) -> Option<Way> {
    let before = |words: &str| text.split_once(words)?.0.rsplit([' ', '\n']).next()?.parse::<f64>().ok();
    let lost = before("% packet loss")?;
    let times: Vec<f64> = text.split_once("stddev = ").and_then(|(_, t)| t.split_whitespace().next()).map(|t| t.split('/').filter_map(|n| n.parse().ok()).collect()).unwrap_or_default();
    Some(Way { lost, time: times.get(1).copied().unwrap_or(0.0), wobble: times.get(3).copied().unwrap_or(0.0) })
}
fn ping(to: &str) -> Option<Way> {
    let out = Command::new("/sbin/ping").args(["-n", "-q", "-c", &MANY.to_string(), "-i", "0.1", "-t", "9", to]).output().ok()?;
    read(&String::from_utf8_lossy(&out.stdout))
}
/// the router's address, and what this Mac reaches it with
fn router(told: &str) -> (Option<&str>, Option<&str>) {
    let of = |name: &str| told.lines().find_map(|l| l.trim().strip_prefix(name)).map(str::trim);
    (of("gateway:").filter(|g| g.parse::<std::net::IpAddr>().is_ok()), of("interface:"))
}
/// nothing: it is a cable, or macOS does not say
fn air(by: &str) -> Option<Air> {
    use objc2::{class, msg_send, runtime::AnyObject};
    #[link(name = "CoreWLAN", kind = "framework")]
    extern "C" {}
    // SAFETY: plain questions to Apple's own class, each answer is checked for nothing before it is asked again
    objc2::rc::autoreleasepool(|_| unsafe {
        let all: *mut AnyObject = msg_send![class!(CWWiFiClient), sharedWiFiClient];
        let one: *mut AnyObject = msg_send![all.as_ref()?, interface];
        let one = one.as_ref()?;
        let name: *mut AnyObject = msg_send![one, interfaceName];
        let name: *const std::ffi::c_char = msg_send![name.as_ref()?, UTF8String];
        if name.is_null() || std::ffi::CStr::from_ptr(name).to_str() != Ok(by) {
            return None;
        }
        let strong: isize = msg_send![one, rssiValue];
        let channel: *mut AnyObject = msg_send![one, wlanChannel];
        let band: isize = channel.as_ref().map_or(0, |c| msg_send![c, channelBand]);
        (strong < 0).then_some(Air { strong: strong as i64, slow_band: band == 1 })
    })
}

/// good, a short word for the row, and what helps
fn say(home: Option<Way>, far: Option<Way>, air: Option<Air>) -> (bool, String, String) {
    // (some routers never answer a ping: that says nothing about them)
    let home = home.filter(|h| h.lost < 100.0);
    let bad = |w: &Way, wobble: f64| w.lost >= 2.0 || w.wobble > wobble;
    let what = |w: &Way| if w.lost >= 2.0 { format!("loses {} of 100", w.lost.round()) } else { "is uneven".into() };
    let Some(far) = far.filter(|f| f.lost < 100.0) else {
        return match home {
            Some(_) => (false, "no internet".into(), "Your router answers, but nothing behind it does. Turn your router off and on again.".into()),
            None => (false, "no internet".into(), "Nothing answers. Is your internet on?".into()),
        };
    };
    if let Some(h) = home.filter(|h| bad(h, 15.0)) {
        let word = if air.is_some() { "wifi" } else { "cable" };
        let help = match air {
            Some(a) if a.slow_band => "Use the 5 GHz Wi-Fi of your router if it has one, or a cable.",
            Some(a) if a.strong < -67 => "Go closer to your router, or use a cable.",
            Some(_) => "Stop big downloads at home, turn AirDrop off while you play, or use a cable.",
            None => "Try another cable, or stop big downloads at home.",
        };
        return (false, format!("{word} {}", what(&h)), format!("The way from your Mac to your router is the bad part: it {}. {help}", what(&h)));
    }
    if bad(&far, 30.0) {
        return (false, format!("internet {}", what(&far)), format!("At home all is fine. Your internet {}. Stop big downloads, or turn your router off and on again. If it stays, ask your internet company.", what(&far)));
    }
    if let Some(a) = air.filter(|a| a.strong < -72) {
        return (true, "good, wifi is weak".into(), format!("Nothing is lost right now, but your Wi-Fi is weak ({}). Closer to the router is safer.", a.strong));
    }
    (true, "good".into(), format!("Your internet is good for playing: {} ms, and {}.", far.time.round(), if far.lost > 0.0 { "nearly nothing lost" } else { "nothing lost" }))
}

/// takes about six seconds
pub fn look() -> Value {
    let told = Command::new("/sbin/route").args(["-n", "get", "default"]).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    let (to, by) = router(&told);
    let near = to.map(str::to_string).map(|to| std::thread::spawn(move || ping(&to)));
    let far = ping("1.1.1.1");
    let near = near.and_then(|h| h.join().ok()).flatten();
    let (good, word, says) = say(near, far, by.and_then(air));
    json!({ "good": good, "word": word, "says": says })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: Way = Way { lost: 0.0, time: 12.4, wobble: 1.0 };
    const NEAR: Way = Way { lost: 0.0, time: 2.0, wobble: 0.5 };
    fn lost(n: f64) -> Way {
        Way { lost: n, ..GOOD }
    }
    fn word(home: Option<Way>, far: Option<Way>, air: Option<Air>) -> String {
        say(home, far, air).1
    }

    #[test]
    fn reads_what_ping_says() {
        let text = "PING 1.1.1.1 (1.1.1.1): 56 data bytes\n\n--- 1.1.1.1 ping statistics ---\n50 packets transmitted, 48 packets received, 4.0% packet loss\nround-trip min/avg/max/stddev = 1.427/2.090/3.653/0.446 ms\n";
        assert_eq!(read(text), Some(Way { lost: 4.0, time: 2.09, wobble: 0.446 }));
        assert_eq!(read("--- x ping statistics ---\n50 packets transmitted, 0 packets received, 100.0% packet loss\n"), Some(Way { lost: 100.0, time: 0.0, wobble: 0.0 }));
        assert_eq!(read("ping: cannot resolve"), None);
        assert_eq!(router("   route to: default\n    gateway: 192.168.1.1\n  interface: en0\n"), (Some("192.168.1.1"), Some("en0")));
        assert_eq!(router("  gateway: -t; rm\n"), (None, None), "only an address is ever asked");
    }

    #[test]
    fn names_the_bad_half() {
        let near = Air { strong: -45, slow_band: false };
        assert_eq!(word(Some(NEAR), Some(GOOD), Some(near)), "good");
        assert_eq!(word(Some(lost(6.0)), Some(lost(8.0)), Some(near)), "wifi loses 6 of 100", "what is lost at home is lost behind it, too");
        assert_eq!(word(Some(lost(6.0)), Some(lost(8.0)), None), "cable loses 6 of 100");
        assert_eq!(word(Some(NEAR), Some(lost(8.0)), Some(near)), "internet loses 8 of 100");
        assert_eq!(word(Some(Way { wobble: 40.0, ..NEAR }), Some(GOOD), Some(near)), "wifi is uneven");
        assert_eq!(word(Some(lost(100.0)), Some(GOOD), Some(near)), "good", "a router that keeps quiet");
        assert_eq!(word(Some(NEAR), None, Some(near)), "no internet");
        assert_eq!(word(None, Some(lost(100.0)), None), "no internet");
        assert_eq!(word(Some(NEAR), Some(GOOD), Some(Air { strong: -80, slow_band: false })), "good, wifi is weak");
        assert!(say(Some(lost(6.0)), Some(GOOD), Some(Air { strong: -50, slow_band: true })).2.contains("5 GHz"));
        assert!(say(Some(lost(6.0)), Some(GOOD), Some(Air { strong: -75, slow_band: false })).2.contains("closer"));
    }

    /// this Mac's own way out: cargo test my_way_out -- --ignored --nocapture
    #[test]
    #[ignore = "needs the internet"]
    fn my_way_out() {
        println!("{} {:?}", look(), air("en0"));
    }
}
