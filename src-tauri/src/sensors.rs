//! What the Mac itself tells: how busy its cores and its graphics chip are, memory, battery, heat, and the packets of the network. All of it
//! is asked inside this program, in well under a thousandth of a second. (Until 0.7.0 another program was started for the graphics chip every two seconds and one for the
//! game every five: each took a fast core for about 20 ms, and a small Mac has only two of those, both busy with the game)

use objc2::{class, msg_send, runtime::AnyObject};
use std::ffi::{c_char, c_void, CStr};
use std::time::Instant;

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOServiceMatching(name: *const c_char) -> *mut c_void;
    fn IOServiceGetMatchingService(port: u32, matching: *mut c_void) -> u32;
    fn IORegistryEntryCreateCFProperty(entry: u32, key: *const AnyObject, by: *const c_void, options: u32) -> *mut AnyObject;
    fn IOObjectRelease(it: u32) -> i32;
}
extern "C" {
    fn sysctlbyname(name: *const c_char, into: *mut c_void, size: *mut usize, new: *mut c_void, new_size: usize) -> i32;
    fn mach_host_self() -> u32;
    static mach_task_self_: u32;
    fn host_processor_info(host: u32, flavor: i32, cores: *mut u32, info: *mut *mut i32, count: *mut u32) -> i32;
    fn vm_deallocate(task: u32, at: usize, size: usize) -> i32;
    fn mach_port_deallocate(task: u32, name: u32) -> i32;
}

/// a number or a small struct macOS keeps under this name. Nothing there: zeros
pub fn system<T: Copy + Default>(name: &CStr) -> T {
    let (mut into, mut size) = (T::default(), std::mem::size_of::<T>());
    // SAFETY: at most `size` bytes are written into `into`
    unsafe { sysctlbyname(name.as_ptr(), (&mut into as *mut T).cast(), &mut size, std::ptr::null_mut(), 0) };
    into
}
/// a word macOS keeps under this name
pub fn system_word(name: &CStr) -> String {
    let (mut into, mut size) = ([0u8; 128], 128usize);
    // SAFETY: at most `size` bytes are written into `into`
    let went = unsafe { sysctlbyname(name.as_ptr(), into.as_mut_ptr().cast(), &mut size, std::ptr::null_mut(), 0) };
    if went != 0 { return String::new() }
    String::from_utf8_lossy(&into[..size.min(into.len())]).trim_end_matches('\0').to_string()
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Swap {
    total: u64,
    free: u64,
    used: u64,
    page: u32,
    encrypted: u32,
}
/// the first ten numbers of macOS's own list for UDP, the way every Minecraft server and realm talks (netinet/udp_var.h)
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Udp {
    came: u32,
    header: u32,
    sum: u32,
    length: u32,
    nobody: u32,
    broadcast: u32,
    full: u32,
    other: [u32; 2],
    went: u32,
}

/// a part of the Mac, as IOKit names it. It stays the same one as long as the launcher is open
struct Part(u32);
impl Part {
    fn find(name: &CStr) -> Option<Part> {
        // SAFETY: the list that is asked for is used up by the second call; 0 means nothing was found
        let it = unsafe { IOServiceGetMatchingService(0, IOServiceMatching(name.as_ptr())) };
        (it != 0).then_some(Part(it))
    }
    /// reads one of its values
    fn ask<T>(&self, key: &CStr, read: impl FnOnce(&AnyObject) -> Option<T>) -> Option<T> {
        objc2::rc::autoreleasepool(|_| {
            // SAFETY: the value is ours until it is given back, and is only used in between
            unsafe {
                let key: *mut AnyObject = msg_send![class!(NSString), stringWithUTF8String: key.as_ptr()];
                let it = IORegistryEntryCreateCFProperty(self.0, key, std::ptr::null(), 0);
                let told = read(it.as_ref()?);
                let _: () = msg_send![it, release];
                told
            }
        })
    }
    fn number(&self, key: &CStr) -> Option<f64> {
        self.ask(key, number)
    }
}
impl Drop for Part {
    fn drop(&mut self) {
        // SAFETY: it was given to us by find
        unsafe { IOObjectRelease(self.0) };
    }
}
fn number(it: &AnyObject) -> Option<f64> {
    // SAFETY: only a number is asked for its value
    unsafe {
        let yes: bool = msg_send![it, isKindOfClass: class!(NSNumber)];
        yes.then(|| msg_send![it, doubleValue])
    }
}
/// (the list is a dictionary)
fn inside(it: &AnyObject, key: &CStr) -> Option<f64> {
    // SAFETY: only a dictionary is asked for an entry; one that is not there is null
    unsafe {
        let yes: bool = msg_send![it, isKindOfClass: class!(NSDictionary)];
        if !yes {
            return None;
        }
        let key: *mut AnyObject = msg_send![class!(NSString), stringWithUTF8String: key.as_ptr()];
        let one: *mut AnyObject = msg_send![it, objectForKey: key];
        one.as_ref().and_then(number)
    }
}
fn busy(chip: &Part) -> Option<f64> {
    chip.ask(c"PerformanceStatistics", |all| inside(all, c"Device Utilization %"))
}
/// how busy the graphics chip is, in percent
pub fn chip() -> Option<f64> {
    Part::find(c"IOAccelerator").as_ref().and_then(busy)
}

/// how many cores the graphics chip has. Older systems may not say it
pub fn chip_cores() -> Option<u32> {
    Part::find(c"IOAccelerator")?.number(c"gpu-core-count").map(|n| n as u32).filter(|n| (1..=512).contains(n))
}
/// a Mac that can be carried around has one
pub fn battery() -> Option<Battery> {
    Part::find(c"AppleSmartBattery").as_ref().and_then(charge)
}
fn charge(b: &Part) -> Option<Battery> {
    let of = |key| b.number(key);
    // (a full one of the older kind counts in another unit: so the two are divided)
    let percent = 100.0 * of(c"CurrentCapacity")? / of(c"MaxCapacity")?.max(1.0);
    Some(Battery { percent: percent.min(100.0), plugged: of(c"ExternalConnected").is_some_and(|v| v != 0.0), watts: -of(c"InstantAmperage").unwrap_or(0.0) * of(c"Voltage").unwrap_or(0.0) / 1e6 })
}

/// the memory: 1 fine, 2 tight, 4 full
pub fn pressure() -> i32 {
    system::<u32>(c"kern.memorystatus_vm_pressure_level") as i32
}

/// how hot the Mac is (0 to 3), and whether it saves power
pub fn heat() -> (isize, bool) {
    // SAFETY: NSProcessInfo may be asked from any thread
    unsafe {
        let info: *mut AnyObject = msg_send![class!(NSProcessInfo), processInfo];
        info.as_ref().map_or((0, false), |i| (msg_send![i, thermalState], msg_send![i, isLowPowerModeEnabled]))
    }
}

/// since the start, for each core: busy and all of its time
fn cores() -> Vec<(u32, u32)> {
    let (mut n, mut info, mut count) = (0, std::ptr::null_mut(), 0);
    // SAFETY: macOS gives a list of four numbers a core (user, system, idle, nice), and takes it back
    unsafe {
        let host = mach_host_self();
        let went = host_processor_info(host, 2, &mut n, &mut info, &mut count);
        mach_port_deallocate(mach_task_self_, host);
        if went != 0 || info.is_null() {
            return vec![];
        }
        let all = std::slice::from_raw_parts(info.cast::<u32>(), count as usize);
        let told = all.chunks_exact(4).map(|c| (c[0].wrapping_add(c[1]).wrapping_add(c[3]), c.iter().fold(0u32, |a, b| a.wrapping_add(*b)))).collect();
        vm_deallocate(mach_task_self_, info as usize, count as usize * 4);
        told
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Battery {
    pub percent: f64,
    pub plugged: bool,
    /// what the Mac takes out of it (negative: it is being filled)
    pub watts: f64,
}
/// packets in a second: that came, that went, and that this Mac had to throw away because the game did not take them in time
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Net {
    pub came: f64,
    pub went: f64,
    pub lost: f64,
}
#[derive(Clone, Debug, Default)]
pub struct Mac {
    /// percent
    pub chip: Option<f64>,
    pub cores: Vec<f64>,
    pub ram: u64,
    pub swap: u64,
    /// 1 fine, 2 tight, 4 full
    pub pressure: i32,
    pub heat: isize,
    pub saving: bool,
    pub battery: Option<Battery>,
    pub net: Option<Net>,
}

pub struct Sensors {
    chip: Option<Part>,
    battery: Option<Part>,
    cores: Vec<(u32, u32)>,
    udp: Option<(Instant, Udp)>,
    ram: u64,
}
impl Sensors {
    pub fn new() -> Sensors {
        Sensors { chip: Part::find(c"IOAccelerator"), battery: Part::find(c"AppleSmartBattery"), cores: cores(), udp: None, ram: system(c"hw.memsize") }
    }
    pub fn look(&mut self) -> Mac {
        let now = cores();
        let load = now.iter().zip(&self.cores).map(|(n, w)| 100.0 * n.0.wrapping_sub(w.0) as f64 / n.1.wrapping_sub(w.1).max(1) as f64).collect();
        self.cores = now;
        let (udp, when): (Udp, _) = (system(c"net.inet.udp.stats"), Instant::now());
        let net = self.udp.replace((when, udp)).map(|(then, was)| {
            let a_second = |now: u32, was: u32| now.wrapping_sub(was) as f64 / when.duration_since(then).as_secs_f64().max(0.001);
            Net { came: a_second(udp.came, was.came), went: a_second(udp.went, was.went), lost: a_second(udp.full, was.full) }
        });
        let battery = self.battery.as_ref().and_then(charge);
        let (heat, saving) = heat();
        let swap: Swap = system(c"vm.swapusage");
        Mac { chip: self.chip.as_ref().and_then(busy), cores: load, ram: self.ram, swap: swap.used, pressure: system(c"kern.memorystatus_vm_pressure_level"), heat, saving, battery, net }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mac_answers() {
        let mut s = Sensors::new();
        s.look();
        let end = Instant::now() + std::time::Duration::from_millis(300);
        while Instant::now() < end {
            std::hint::black_box(0);
        }
        let m = s.look();
        assert!(m.ram > 1 << 30 && m.pressure > 0, "{m:?}");
        assert_eq!(m.cores.len(), std::thread::available_parallelism().unwrap().get());
        assert!(m.cores.iter().all(|c| (0.0..=100.0).contains(c)) && m.cores.iter().sum::<f64>() > 40.0, "{:?}", m.cores);
        assert!(m.chip.is_none_or(|c| (0.0..=100.0).contains(&c)));
        assert!(m.battery.is_none_or(|b| (0.0..=100.0).contains(&b.percent) && b.watts.abs() < 300.0), "{:?}", m.battery);
    }

    #[test]
    fn counts_packets_that_were_thrown_away() {
        use std::net::UdpSocket;
        let mut s = Sensors::new();
        s.look();
        // (nobody reads what comes to this one: once it is full, the rest is thrown away, as for a game that stands still)
        let (to, from) = (UdpSocket::bind("127.0.0.1:0").unwrap(), UdpSocket::bind("127.0.0.1:0").unwrap());
        for _ in 0..4000 {
            let _ = from.send_to(&[0; 1200], to.local_addr().unwrap());
        }
        let n = s.look().net.unwrap();
        assert!(n.came > 100.0 && n.went > 100.0 && n.lost > 0.0, "{n:?}");
    }

    #[test]
    #[ignore = "a measurement"]
    fn how_long_a_look_takes() {
        let mut s = Sensors::new();
        let t = Instant::now();
        for _ in 0..1000 {
            std::hint::black_box(s.look());
        }
        println!("a look at the Mac: {:.0} us", t.elapsed().as_micros() as f64 / 1000.0);
    }
}
