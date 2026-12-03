//! A smoke check of the jelly's reaction sources on this Mac: one reading of
//! each source macOS gives without asking anything, through the modules'
//! own code, printed. No window, no permission prompt: no AppleScript, no
//! calendar or contacts, no keychain, no browser data.
//!
//! `cargo run --example jelly_sources -- [seconds]` (how long to listen to
//! the music players' notices, 5 by default).

use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_foundation::{
    NSDate, NSDistributedNotificationCenter, NSNotification, NSNotificationCenter, NSRunLoop,
    NSString,
};

use wibble::modules::smoke;

/// A notice no app posts but this one: whether distributed notices reach
/// this run loop at all, so "no notice" from the players means something.
const PING: &str = "dev.wibble.sources.ping";

fn line(source: &str, what: &str, started: Instant) {
    println!(
        "{source:<9} {what}  [{:.0} ms]",
        started.elapsed().as_secs_f64() * 1000.0
    );
}

fn timed(source: &str, read: impl FnOnce() -> String) {
    let started = Instant::now();
    let what = read();
    line(source, &what, started);
}

fn main() {
    let seconds: f64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(5.0);
    // Listen first, so the players' notices are heard while the rest reads.
    let listener = smoke::listen();
    let pinged = Arc::new(AtomicBool::new(false));
    let center: Retained<NSNotificationCenter> =
        Retained::into_super(NSDistributedNotificationCenter::defaultCenter());
    let heard_ping = Arc::clone(&pinged);
    let block = RcBlock::new(move |_: NonNull<NSNotification>| {
        heard_ping.store(true, Ordering::SeqCst);
    });
    let name = NSString::from_str(PING);
    // SAFETY: no object filter, no queue; the block only sets a flag.
    let token = unsafe {
        center.addObserverForName_object_queue_usingBlock(Some(&name), None, None, &block)
    };

    timed("presence", smoke::idle);
    timed("calls", smoke::devices);
    timed("focus", smoke::focus);
    timed("apps", smoke::frontmost);
    timed("music", smoke::players);

    let started = Instant::now();
    // SAFETY: no object and no user info: nothing for the center to read.
    unsafe {
        NSDistributedNotificationCenter::defaultCenter()
            .postNotificationName_object_userInfo_deliverImmediately(&name, None, None, true);
    }
    NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(seconds));
    let ping = if pinged.load(Ordering::SeqCst) {
        "this run loop hears distributed notices"
    } else {
        "the test notice never came: notices are not heard here"
    };
    line(
        "music",
        &format!("{seconds} s listening: {}; {ping}", smoke::heard(&listener)),
        started,
    );
    // SAFETY: `token` is what this center returned when adding it.
    unsafe { center.removeObserver(token.as_ref()) };
}
