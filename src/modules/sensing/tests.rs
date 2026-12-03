use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use super::{Debounce, MAX_ENV_MINUTES, Sampler, Stamped, parse_minutes, run, switch_section};
use crate::module::{Control, ControlKey, Page};

#[test]
fn a_sampler_reads_on_its_own_thread_and_stops_when_dropped() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&calls);
    let sampler = Sampler::every(
        "test",
        Duration::ZERO,
        Duration::from_millis(5),
        move || Some(counted.fetch_add(1, Ordering::SeqCst)),
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut seen = Vec::new();
    while seen.len() < 3 && Instant::now() < deadline {
        seen.extend(sampler.drain().into_iter().map(|r| r.value));
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(seen[..3], [0, 1, 2]);
    drop(sampler);
    thread::sleep(Duration::from_millis(30));
    let after_drop = calls.load(Ordering::SeqCst);
    thread::sleep(Duration::from_millis(50));
    assert_eq!(calls.load(Ordering::SeqCst), after_drop, "still reading");
}

#[test]
fn a_dropped_sampler_does_not_wait_out_its_interval() {
    let sampler: Sampler<u8> =
        Sampler::every("slow", Duration::from_secs(3600), Duration::ZERO, || {
            Some(1)
        });
    // Nothing to assert on the thread itself: dropping must simply not block.
    let started = Instant::now();
    drop(sampler);
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[test]
fn a_reading_of_none_sends_nothing() {
    let sampler: Sampler<u8> =
        Sampler::every("none", Duration::ZERO, Duration::from_millis(1), || None);
    thread::sleep(Duration::from_millis(20));
    assert!(sampler.drain().is_empty());
}

#[test]
fn manual_samplers_hand_over_what_tests_send() {
    let (sampler, tx) = Sampler::manual();
    tx.send(Stamped::new(10, "a")).unwrap();
    tx.send(Stamped::new(11, "b")).unwrap();
    assert_eq!(
        sampler.drain(),
        [Stamped::new(10, "a"), Stamped::new(11, "b")]
    );
    assert!(sampler.drain().is_empty());
}

#[test]
fn commands_return_their_output_or_why_they_failed() {
    let timeout = Duration::from_secs(5);
    assert_eq!(run("/bin/echo", &["hi"], None, timeout).unwrap(), "hi\n");
    let failed = run("/bin/sh", &["-c", "echo nope >&2; exit 3"], None, timeout).unwrap_err();
    assert!(failed.contains("nope"), "{failed}");
    let missing = run("/nonexistent/tool", &[], None, timeout).unwrap_err();
    assert!(missing.contains("could not run"), "{missing}");
}

#[test]
fn a_command_past_its_time_is_killed() {
    let started = Instant::now();
    let error = run("/bin/sleep", &["10"], None, Duration::from_millis(100)).unwrap_err();
    assert!(error.contains("took more than"), "{error}");
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_timeout_kills_what_the_command_started_too() {
    let started = Instant::now();
    let error = run(
        "/bin/sh",
        &["-c", "sleep 30 & sleep 30"],
        None,
        Duration::from_millis(200),
    )
    .unwrap_err();
    assert!(error.contains("took more than"), "{error}");
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "the pipes closed"
    );
}

#[test]
fn a_grandchild_holding_a_pipe_does_not_hang_the_caller() {
    let started = Instant::now();
    let out = run(
        "/bin/sh",
        &["-c", "sleep 30 & echo done"],
        None,
        Duration::from_secs(5),
    );
    assert!(out.is_ok(), "{out:?}");
    assert!(started.elapsed() < Duration::from_secs(4));
}

#[test]
fn minutes_from_the_environment_are_bounded() {
    assert_eq!(parse_minutes(None, 5), 5);
    assert_eq!(parse_minutes(Some(" 12 "), 5), 12);
    assert_eq!(parse_minutes(Some("0"), 5), 0);
    assert_eq!(parse_minutes(Some("soon"), 5), 5);
    assert_eq!(
        parse_minutes(Some("100000000000000000"), 5),
        MAX_ENV_MINUTES
    );
}

#[test]
fn the_path_given_is_the_one_the_command_sees() {
    let out = run(
        "/bin/sh",
        &["-c", "echo $PATH"],
        Some("/opt/x:/usr/bin"),
        Duration::from_secs(5),
    )
    .unwrap();
    assert_eq!(out.trim(), "/opt/x:/usr/bin");
}

#[test]
fn a_value_counts_once_it_has_held_long_enough() {
    let mut mic = Debounce::new(false);
    assert_eq!(mic.settle(true, 100, 5), None);
    assert_eq!(mic.settle(true, 103, 5), None);
    assert_eq!(mic.settle(true, 105, 5), Some(true));
    assert!(*mic.shown());
    assert_eq!(mic.settle(true, 200, 5), None, "already shown");
}

#[test]
fn a_flicker_back_starts_the_wait_again() {
    let mut mic = Debounce::new(false);
    assert_eq!(mic.settle(true, 100, 5), None);
    assert_eq!(mic.settle(false, 102, 5), None);
    assert_eq!(mic.settle(true, 104, 5), None);
    assert_eq!(mic.settle(true, 108, 5), None);
    assert_eq!(mic.settle(true, 109, 5), Some(true));
}

#[test]
fn the_switch_section_holds_its_main_switch_then_a_line_per_note() {
    let key = ControlKey::new("on");
    let section = switch_section(
        "Music".to_string(),
        key,
        "Dance to the music".to_string(),
        false,
        Some("Heard from Music and Spotify.".to_string()),
        vec![
            "Nothing plays.".to_string(),
            "Spotify is closed.".to_string(),
        ],
    );
    assert_eq!(section.page, Page::Reactions);
    assert_eq!(section.title, "Music");
    assert_eq!(
        section.main,
        Some(key),
        "the switch turns the whole section on"
    );
    let [first, notes @ ..] = section.controls.as_slice() else {
        panic!("no control");
    };
    assert_eq!(
        *first,
        Control::Switch {
            key,
            title: "Dance to the music".to_string(),
            on: false,
            about: Some("Heard from Music and Spotify.".to_string()),
        }
    );
    assert_eq!(
        notes,
        [
            Control::Say("Nothing plays.".to_string()),
            Control::Say("Spotify is closed.".to_string()),
        ]
    );
}

#[test]
fn running_apps_are_told_from_missing_ones() {
    assert!(!super::app_running("com.example.not-installed"));
    // Asked from another thread, as the watchers do.
    let answer = thread::spawn(|| super::app_running("com.example.not-installed"))
        .join()
        .unwrap();
    assert!(!answer);
}
