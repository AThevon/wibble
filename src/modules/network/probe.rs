//! Reads the network without using it: whether the internet can be
//! reached, as SystemConfiguration judges it from the routes it knows
//! (`SCNetworkReachability` for the address 0.0.0.0: no packet is sent,
//! no name looked up), and the byte counters of Wi-Fi and Ethernet
//! (`getifaddrs`). Never the network's name, which needs Location. Call it
//! from the watcher's thread, never from `poll`.

use std::ffi::{CStr, c_void};
use std::time::Instant;

use super::read::{self, Counter, Sample};

#[link(name = "SystemConfiguration", kind = "framework")]
unsafe extern "C" {
    fn SCNetworkReachabilityCreateWithAddress(
        allocator: *const c_void,
        address: *const libc::sockaddr,
    ) -> *const c_void;
    fn SCNetworkReachabilityGetFlags(target: *const c_void, flags: *mut u32) -> u8;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(cf: *const c_void);
}

/// `kSCNetworkReachabilityFlagsReachable`.
const REACHABLE: u32 = 1 << 1;
/// `kSCNetworkReachabilityFlagsConnectionRequired`: a link must come up first.
const CONNECTION_REQUIRED: u32 = 1 << 2;

/// A reachability target for "the internet", released when dropped.
struct Reach(*const c_void);

// SAFETY: a SystemConfiguration object, used only by the thread that owns
// the probe (it is moved there once, before any use).
unsafe impl Send for Reach {}

impl Reach {
    fn new() -> Option<Reach> {
        // SAFETY: a zeroed sockaddr_in is valid; its length and family set.
        let mut address: libc::sockaddr_in = unsafe { std::mem::zeroed() };
        address.sin_len = std::mem::size_of::<libc::sockaddr_in>() as u8;
        address.sin_family = libc::AF_INET as u8;
        // SAFETY: the address lives across the call, which copies it.
        let target = unsafe {
            SCNetworkReachabilityCreateWithAddress(
                std::ptr::null(),
                (&raw const address).cast::<libc::sockaddr>(),
            )
        };
        (!target.is_null()).then_some(Reach(target))
    }

    /// Whether the internet can be reached now, without a link to bring
    /// up first; `None` when SystemConfiguration does not answer.
    fn online(&self) -> Option<bool> {
        let mut flags = 0u32;
        // SAFETY: `self.0` is a live target and `flags` is ours to fill.
        let answered = unsafe { SCNetworkReachabilityGetFlags(self.0, &mut flags) } != 0;
        answered.then_some(flags & REACHABLE != 0 && flags & CONNECTION_REQUIRED == 0)
    }
}

impl Drop for Reach {
    fn drop(&mut self) {
        // SAFETY: created by us and released once.
        unsafe { CFRelease(self.0) }
    }
}

/// The interfaces' counters, and whether one of them that counts is up
/// with an IPv4 or IPv6 address (the fallback when reachability says
/// nothing).
pub(crate) fn interfaces() -> (Vec<Counter>, bool) {
    let mut first: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: `first` is ours to fill; freed below.
    if unsafe { libc::getifaddrs(&mut first) } != 0 {
        return (Vec::new(), false);
    }
    let mut counters = Vec::new();
    let mut linked = false;
    let mut at = first;
    while !at.is_null() {
        // SAFETY: a node of the list getifaddrs made, alive until freed.
        let node = unsafe { &*at };
        at = node.ifa_next;
        if node.ifa_name.is_null() || node.ifa_addr.is_null() {
            continue;
        }
        // SAFETY: a NUL-terminated name from the system.
        let name = unsafe { CStr::from_ptr(node.ifa_name) }.to_string_lossy();
        let flags = node.ifa_flags as i32;
        let up = flags & libc::IFF_UP != 0 && flags & libc::IFF_RUNNING != 0;
        if !up || !read::counted(&name) {
            continue;
        }
        // SAFETY: `ifa_addr` is non-null and starts with a sockaddr.
        let family = i32::from(unsafe { (*node.ifa_addr).sa_family });
        if family == libc::AF_INET || family == libc::AF_INET6 {
            linked = true;
        } else if family == libc::AF_LINK && !node.ifa_data.is_null() {
            // SAFETY: for AF_LINK entries, `ifa_data` points at an if_data.
            let data = unsafe { &*node.ifa_data.cast::<libc::if_data>() };
            counters.push(Counter {
                name: name.to_string(),
                down: data.ifi_ibytes,
                up: data.ifi_obytes,
            });
        }
    }
    // SAFETY: the list getifaddrs made, freed once.
    unsafe { libc::freeifaddrs(first) };
    (counters, linked)
}

/// Readings of the network, each against the one before.
pub(crate) struct Probe {
    reach: Option<Reach>,
    last: Option<(Instant, Vec<Counter>)>,
}

impl Probe {
    pub(crate) fn new() -> Self {
        Self {
            reach: Reach::new(),
            last: None,
        }
    }

    pub(crate) fn sample(&mut self) -> Sample {
        let now = Instant::now();
        let (counters, linked) = interfaces();
        let online = self
            .reach
            .as_ref()
            .and_then(Reach::online)
            .unwrap_or(linked);
        let rates = self.last.as_ref().and_then(|(then, before)| {
            read::rates(before, &counters, now.duration_since(*then).as_secs_f64())
        });
        self.last = Some((now, counters));
        Sample { online, rates }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads this Mac for real: `cargo test network_reads_this_mac -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn network_reads_this_mac() {
        let mut probe = Probe::new();
        assert!(probe.reach.is_some(), "SystemConfiguration answers");
        let (counters, linked) = interfaces();
        println!("{counters:?} linked={linked}");
        let first = probe.sample();
        assert_eq!(first.rates, None, "the first reading primes");
        std::thread::sleep(std::time::Duration::from_secs(2));
        let second = probe.sample();
        println!("{first:?}\n{second:?}");
        assert!(second.rates.is_some());
    }
}
