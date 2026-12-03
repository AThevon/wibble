//! The log as the app starts it, in a folder of this test's own: what a
//! crash of the run before left is taken once, a launch writes its line,
//! a warning is kept scrubbed, a panic writes its trace before it
//! unwinds, and a signal is noted by the handler itself (on a signal that
//! kills nothing here). One test, since the log is one per process.

use std::fs;
use std::path::PathBuf;

use wibble::log;

#[test]
fn a_launch_a_warning_a_panic_and_a_signal_leave_their_trace() {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("wibble-crash-log-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    // The run before this one crashed.
    fs::write(dir.join(log::CRASH), "t crash  Wibble\n  message: before\n").unwrap();

    log::start_in(&dir).unwrap();
    assert_eq!(log::started_in(), Some(dir.as_path()));
    assert_eq!(
        log::last_crash(),
        Some("t crash  Wibble\n  message: before")
    );
    assert!(log::crashed_last_run());
    assert!(!dir.join(log::CRASH).exists(), "taken once");
    assert!(dir.join(log::KEPT).exists(), "kept for a later report");
    let lines = log::tail(&dir, 10);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("== ") && lines[0].contains(&format!("Wibble {}", log::VERSION)),
        "{lines:?}"
    );
    assert!(lines[0].contains("macOS "), "{lines:?}");

    // A warning, with a path of someone's.
    log::warned(format_args!(
        "the note was not saved: /Users/zoe/Library/x (denied)"
    ));
    log::warned(format_args!(
        "the note was not saved: /Users/zoe/Library/x (denied)"
    ));
    let lines = log::tail(&dir, 10);
    assert_eq!(lines.len(), 2, "said twice, written once: {lines:?}");
    assert!(
        lines[1].ends_with("warn   the note was not saved: ~/Library/x (denied)"),
        "{lines:?}"
    );

    // A panic: its trace is written before it unwinds.
    let caught = std::panic::catch_unwind(|| {
        panic!("no room for the card of `Lunch with Zoé`");
    });
    assert!(caught.is_err());
    let crash = fs::read_to_string(dir.join(log::CRASH)).unwrap();
    assert!(crash.contains(" crash  Wibble "), "{crash}");
    assert!(crash.contains("  at: tests/crash_log.rs:"), "{crash}");
    assert!(
        crash.contains("  message: no room for the card (text left out)\n"),
        "{crash}"
    );
    assert!(!crash.contains("Zoé"), "{crash}");
    assert!(crash.contains("  thread: "), "{crash}");
    // The backtrace names this test.
    assert!(
        crash.contains("a_launch_a_warning_a_panic_and_a_signal"),
        "{crash}"
    );
    let home = std::env::var("HOME").unwrap_or_default();
    if home.len() > 1 {
        assert!(!crash.contains(&home), "{crash}");
    }
    assert!(
        log::tail(&dir, 200)
            .iter()
            .any(|line| line.contains("message: no room for the card")),
        "the log keeps it too"
    );

    // A signal: the handler itself, on one whose own effect is none (an
    // urgent condition on a socket is ignored by default), since the
    // handler raises it again once noted.
    log::signals::watch(&dir, &[libc::SIGURG]);
    // SAFETY: the handler is in place for this signal; it notes it, puts
    // the default action back (ignore) and raises it again.
    unsafe { libc::raise(libc::SIGURG) };
    let crash = fs::read_to_string(dir.join(log::CRASH)).unwrap();
    let noted = format!("-- stopped on signal {}\n", libc::SIGURG);
    assert!(crash.ends_with(&noted), "{crash}");
    assert!(
        log::tail(&dir, 3)
            .last()
            .is_some_and(|line| *line == noted.trim_end()),
        "{:?}",
        log::tail(&dir, 3)
    );

    // Started once: a second start changes nothing.
    log::start_in(&dir.join("other")).unwrap();
    assert_eq!(log::started_in(), Some(dir.as_path()));
    assert!(!dir.join("other").exists());

    // The next launch would take what the crash left.
    assert!(
        log::take_crash(&dir)
            .is_some_and(|crash| crash.fresh && crash.text.contains("stopped on signal"))
    );
    let _ = fs::remove_dir_all(&dir);
}
