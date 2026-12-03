//! The music module hears the players' notices while Wibble is not the
//! active app, which is nearly always: the user plays music in Music, not
//! in Wibble.
//!
//! Once an app has been active (its Settings window, its pocket's chat),
//! AppKit suspends the delivery of distributed notices each time it is not
//! active any more, and an observer added without a suspension behavior
//! of its own gets its notices only when the app is active again. The
//! dance then never started while the music played.
//!
//! On the main thread, whose run loop the notices arrive on, without the
//! test harness. The center is suspended here as AppKit suspends it; the
//! notices are shaped like those of macOS 27's Music (no `PersistentID`,
//! no `Track ID`) and posted under names of this test's own, which no
//! player's other listener hears.

use std::time::{Duration, Instant};

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_foundation::{
    NSDate, NSDefaultRunLoopMode, NSDictionary, NSDistributedNotificationCenter, NSRunLoop,
    NSString,
};

use wibble::creature::reaction::DEFAULT_BPM;
use wibble::module::{Module, Stance};
use wibble::modules::music::Music;
use wibble::modules::testing::TestHost;

/// How long a notice may take to arrive.
const WAIT: Duration = Duration::from_secs(3);

/// What macOS 27's Music says when it starts playing a song.
fn posted(name: &str, state: &str) {
    let pairs = [
        ("Album", "An Album"),
        ("Artist", "A Band"),
        ("Composer", "Someone"),
        ("Genre", "Pop"),
        ("Name", "A Song"),
        ("Player State", state),
        ("Total Time", "215000"),
    ];
    let keys: Vec<Retained<NSString>> = pairs.iter().map(|(k, _)| NSString::from_str(k)).collect();
    let values: Vec<Retained<NSString>> =
        pairs.iter().map(|(_, v)| NSString::from_str(v)).collect();
    let keys: Vec<&NSString> = keys.iter().map(|k| &**k).collect();
    let values: Vec<&NSString> = values.iter().map(|v| &**v).collect();
    let info = NSDictionary::from_slices(&keys, &values);
    // SAFETY: a dictionary of strings is a dictionary of objects.
    let info: Retained<NSDictionary> = unsafe { Retained::cast_unchecked(info) };
    let center = NSDistributedNotificationCenter::defaultCenter();
    // SAFETY: a plain post, its user info a dictionary of property-list
    // values, as a player's.
    unsafe {
        center.postNotificationName_object_userInfo_deliverImmediately(
            &NSString::from_str(name),
            None,
            Some(&info),
            false,
        );
    }
}

/// Runs the main run loop and polls `module` until it holds a stance, at
/// most `WAIT`.
fn polled_until_a_stance(module: &mut Music, host: &mut TestHost) {
    let start = Instant::now();
    while start.elapsed() < WAIT && host.stances.is_empty() {
        // SAFETY: the main thread's run loop, run from the main thread.
        unsafe {
            NSRunLoop::mainRunLoop().runMode_beforeDate(
                NSDefaultRunLoopMode,
                &NSDate::dateWithTimeIntervalSinceNow(0.05),
            );
        }
        module.poll(host, Instant::now());
    }
}

fn main() {
    if MainThreadMarker::new().is_none() {
        panic!("music_notices runs on the main thread");
    }
    let id = std::process::id();
    let names: [&'static str; 2] = [
        Box::leak(format!("pet.wibble.test.{id}.music").into_boxed_str()),
        Box::leak(format!("pet.wibble.test.{id}.spotify").into_boxed_str()),
    ];
    let mut module = Music::hearing(names);
    let mut host = TestHost::new("music");
    // The owner's settings: it dances, and asks Music each song's tempo.
    host.prefs
        .write(
            "music",
            &serde_json::json!({ "on": true, "ask_tempo": true }),
        )
        .expect("in memory");
    module.start(&mut host);
    module.poll(&mut host, Instant::now());

    // Wibble was active once, and the user went to Music.
    let center = NSDistributedNotificationCenter::defaultCenter();
    center.setSuspended(true);
    posted(names[0], "Playing");
    polled_until_a_stance(&mut module, &mut host);
    let heard = host.stances.clone();
    center.setSuspended(false);
    assert_eq!(
        heard,
        vec![Some(Stance::Dance { bpm: DEFAULT_BPM })],
        "Music plays while Wibble is not the active app: it dances"
    );
    println!("music_notices: heard while Wibble is not active");
}
