use super::*;

fn ada() -> Who {
    Who {
        home: "/Users/ada".to_string(),
        user: "ada".to_string(),
    }
}

/// A folder of this test's own, empty.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wibble-log-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_home_folder_and_any_other_users_become_a_tilde() {
    let who = ada();
    assert_eq!(
        scrub(
            "could not read /Users/ada/Library/Application Support/Wibble/settings.json",
            &who
        ),
        "could not read ~/Library/Application Support/Wibble/settings.json"
    );
    assert_eq!(
        scrub("at /Users/builder/src/wibble/src/app/tick.rs:12", &who),
        "at ~/src/wibble/src/app/tick.rs:12"
    );
    // A home that is not under /Users.
    let elsewhere = Who {
        home: "/Volumes/Work/homes/ada".to_string(),
        user: "ada".to_string(),
    };
    assert_eq!(
        scrub("/Volumes/Work/homes/ada/Library: denied", &elsewhere),
        "~/Library: denied"
    );
}

#[test]
fn a_volumes_name_goes_even_with_spaces_in_it() {
    let who = ada();
    assert_eq!(
        scrub("the copy from /Volumes/Ada's Disk/Wibble.app failed", &who),
        "the copy from /Volumes/…/Wibble.app failed"
    );
    assert_eq!(
        scrub("ejecting /Volumes/Wibble", &who),
        "ejecting /Volumes/…"
    );
}

#[test]
fn the_accounts_name_goes_only_where_it_stands_alone() {
    let who = ada();
    assert_eq!(
        scrub("owner ada, group staff (ada)", &who),
        "owner <user>, group staff (<user>)"
    );
    // Part of another word: left alone.
    assert_eq!(
        scrub("adapter not ready, armada", &who),
        "adapter not ready, armada"
    );
    // A name too short to tell from a word is left alone.
    let short = Who {
        home: "/Users/me".to_string(),
        user: "me".to_string(),
    };
    assert_eq!(scrub("tell me more", &short), "tell me more");
    assert_eq!(scrub("/Users/me/x", &short), "~/x");
}

#[test]
fn an_email_address_goes() {
    let who = ada();
    assert_eq!(
        scrub(
            "the calendar of ada.lovelace+work@example.co.uk is denied",
            &who
        ),
        "the calendar of <email> is denied"
    );
    assert_eq!(
        scrub("two: a@b.fr, c_d@e.org.", &who),
        "two: <email>, <email>"
    );
    // Not addresses.
    assert_eq!(
        scrub("retry @ 3 s, user@host", &who),
        "retry @ 3 s, user@host"
    );
}

#[test]
fn nothing_else_changes_and_an_empty_who_scrubs_the_paths_still() {
    let nobody = Who::default();
    assert_eq!(scrub("masks: no file", &nobody), "masks: no file");
    assert_eq!(scrub("/Users/zoe/a", &nobody), "~/a");
}

#[test]
fn a_panics_message_loses_the_text_it_quotes() {
    assert_eq!(
        hush(
            "byte index 3 is not a char boundary; it is inside 'é' (bytes 2..4) of `Dîner chez Zoé`"
        ),
        "byte index 3 is not a char boundary; it is inside 'é' (bytes 2..4) (text left out)"
    );
    assert_eq!(
        hush("begin <= end (4 <= 2) when slicing `call the bank`"),
        "begin <= end (4 <= 2) when (text left out)"
    );
    // Short runs between backticks are code (a type, a variant): kept.
    assert_eq!(
        hush("called `Option::unwrap()` on a `None` value"),
        "called `Option::unwrap()` on a `None` value"
    );
    // Between double quotes, short or not, it may be the user's: an
    // error that cites the value it could not read.
    assert_eq!(
        hush("invalid type: string \"call Zoé\", expected a map at line 3"),
        "invalid type: string \"…\", expected a map at line 3"
    );
    // A path stays (scrubbed as the rest is).
    assert_eq!(
        unquote("could not open \"/Users/ada/Library/x.json\": denied"),
        "could not open \"/Users/ada/Library/x.json\": denied"
    );
    assert_eq!(
        unquote("an empty one \"\" stays"),
        "an empty one \"\" stays"
    );
    // A long one may be anything: cut out.
    assert_eq!(
        hush("bad line \"Lunch with Zoé at the place near the station\" in notes"),
        "bad line \"…\" in notes"
    );
    // On one line, and never long.
    assert_eq!(
        hush("assertion failed\n  left: 1\n right: 2"),
        "assertion failed left: 1 right: 2"
    );
    let long = hush(&"x".repeat(1_000));
    assert_eq!(long.chars().count(), MESSAGE_MOST + 1);
    // A quote left open hides what follows it.
    assert_eq!(hush("unexpected `Zoé's birthday"), "unexpected `…");
}

#[test]
fn a_time_reads_as_a_date() {
    assert_eq!(stamp(0), "1970-01-01 00:00:00Z");
    assert_eq!(stamp(951_782_400), "2000-02-29 00:00:00Z");
    assert_eq!(stamp(1_794_651_723), "2026-11-14 10:22:03Z");
    assert_eq!(stamp(4_102_444_799), "2099-12-31 23:59:59Z");
}

#[test]
fn the_log_lives_in_the_library_under_the_apps_name() {
    assert_eq!(
        dir_in(Path::new("/Users/ada")),
        Path::new("/Users/ada/Library/Logs/Wibble")
    );
}

#[test]
fn a_full_log_becomes_the_old_one_and_two_files_are_all_there_is() {
    let dir = folder("rotation");
    let line = format!("{}\n", "a".repeat(99));
    // 100 bytes a line, 1 000 bytes a file.
    for _ in 0..10 {
        append(&dir, &line, 1_000).unwrap();
    }
    assert_eq!(fs::metadata(dir.join(FILE)).unwrap().len(), 1_000);
    assert!(!dir.join(OLD).exists(), "not full yet");
    append(&dir, "b\n", 1_000).unwrap();
    assert_eq!(fs::read_to_string(dir.join(FILE)).unwrap(), "b\n");
    assert_eq!(fs::metadata(dir.join(OLD)).unwrap().len(), 1_000);
    // Filled again: the old one is replaced, never a third file.
    for _ in 0..25 {
        append(&dir, &line, 1_000).unwrap();
    }
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, [OLD, FILE]);
    let total: u64 = names
        .iter()
        .map(|name| fs::metadata(dir.join(name)).unwrap().len())
        .sum();
    assert!(total <= 2_000, "{total}");
    assert!(!fs::read_to_string(dir.join(OLD)).unwrap().contains('b'));
    // One text larger than the limit still goes in, alone in its file.
    append(&dir, &"c".repeat(3_000), 1_000).unwrap();
    assert_eq!(fs::metadata(dir.join(FILE)).unwrap().len(), 3_000);
    let _ = fs::remove_dir_all(&dir);
}

/// The real limit keeps the two files under a megabyte in all.
const _: () = assert!(2 * MAX_BYTES <= 1024 * 1024);

#[test]
fn the_last_lines_are_read_across_both_files() {
    let dir = folder("tail");
    assert!(tail(&dir, 10).is_empty(), "no log yet");
    for n in 0..8 {
        append(&dir, &format!("line {n}\n"), 40).unwrap();
    }
    // 7 bytes a line, 40 a file: the last five lines are split in two.
    assert!(dir.join(OLD).exists());
    assert_eq!(tail(&dir, 3), ["line 5", "line 6", "line 7"]);
    let six = tail(&dir, 6);
    assert_eq!(six.first().map(String::as_str), Some("line 2"));
    assert_eq!(six.last().map(String::as_str), Some("line 7"));
    let _ = fs::remove_dir_all(&dir);
}

fn sink() -> Sink {
    Sink {
        dir: PathBuf::new(),
        who: ada(),
        last: String::new(),
        again: 0,
        written: 0,
    }
}

#[test]
fn a_line_said_again_is_written_once_with_its_count() {
    let mut sink = sink();
    let when = "2026-11-14 10:22:03Z";
    assert_eq!(
        sink.take("renderer: no device", when).as_deref(),
        Some("2026-11-14 10:22:03Z warn   renderer: no device\n")
    );
    for _ in 0..40 {
        assert_eq!(sink.take("renderer: no device", when), None);
    }
    assert_eq!(
        sink.take("masks: /Users/ada/x missing", when).as_deref(),
        Some(
            "2026-11-14 10:22:03Z warn   (said 40 more times)\n\
             2026-11-14 10:22:03Z warn   masks: ~/x missing\n"
        )
    );
}

#[test]
fn a_launch_keeps_so_many_warnings_and_says_when_it_stops() {
    let mut sink = sink();
    let mut texts = Vec::new();
    for n in 0..SESSION_LINES + 50 {
        texts.extend(sink.take(&format!("warning {n}"), "t"));
    }
    assert_eq!(texts.len(), SESSION_LINES + 1);
    assert!(texts[SESSION_LINES - 1].ends_with(&format!("warning {}\n", SESSION_LINES - 1)));
    assert!(texts[SESSION_LINES].contains("no more warnings"));
}

#[test]
fn a_crash_says_when_what_where_and_is_scrubbed() {
    let mac = Mac {
        os: "15.1".to_string(),
        build: "24B83".to_string(),
        model: "Mac14,2".to_string(),
        arch: "aarch64".to_string(),
    };
    let trace: String = (0..100)
        .map(|n| {
            format!("  {n}: wibble::app::tick\n      at /Users/ada/wibble/src/app/tick.rs:{n}\n")
        })
        .collect();
    let text = crash_text(
        "2026-11-14 10:22:03Z",
        &mac,
        "main",
        "/Users/ada/wibble/src/app/tick.rs:42",
        "index out of bounds of `Dentist with ada@example.com`",
        &trace,
        &ada(),
    );
    assert!(
        text.starts_with(&format!(
            "2026-11-14 10:22:03Z crash  Wibble {VERSION}, macOS 15.1 (24B83), Mac14,2, aarch64\n"
        )),
        "{text}"
    );
    assert!(text.contains("  thread: main\n"), "{text}");
    assert!(
        text.contains("  at: ~/wibble/src/app/tick.rs:42\n"),
        "{text}"
    );
    assert!(
        text.contains("  message: index out of bounds (text left out)\n"),
        "{text}"
    );
    assert!(!text.contains("ada"), "{text}");
    assert!(!text.contains("Dentist"), "{text}");
    assert!(text.contains("(140 more lines)"), "{text}");
    assert_eq!(text.lines().count(), 4 + TRACE_LINES + 1);
    assert_eq!(Mac::default().line(), "macOS ? (?), ?, ?");
}

#[test]
fn a_warning_loses_what_it_quotes_before_it_is_written() {
    let mut sink = sink();
    let text = sink
        .take(
            "the conversations could not be read: invalid type: string \"dinner with Zoé\", \
             expected a sequence at line 4 column 9",
            "t",
        )
        .unwrap();
    assert_eq!(
        text,
        "t warn   the conversations could not be read: invalid type: string \"…\", expected a \
         sequence at line 4 column 9\n"
    );
}

#[test]
fn a_crash_is_fresh_once_and_kept_until_the_next_one() {
    let dir = folder("crash");
    assert_eq!(take_crash(&dir), None);
    record_crash(&dir, "t crash  Wibble\n  message: boom\n").unwrap();
    assert!(fs::read_to_string(dir.join(FILE)).unwrap().contains("boom"));
    let fresh = take_crash(&dir).unwrap();
    assert_eq!(fresh.text, "t crash  Wibble\n  message: boom");
    assert!(fresh.fresh);
    assert!(!dir.join(CRASH).exists(), "taken once");
    // The launches after still know it, whole, no longer as news.
    for _ in 0..2 {
        let kept = take_crash(&dir).unwrap();
        assert_eq!(kept.text, fresh.text);
        assert!(!kept.fresh);
    }
    // Another crash replaces it.
    record_crash(&dir, "u crash  Wibble\n  message: again\n").unwrap();
    let next = take_crash(&dir).unwrap();
    assert!(next.fresh && next.text.contains("again") && !next.text.contains("boom"));
    assert!(!take_crash(&dir).unwrap().text.contains("boom"));
    // The log keeps them.
    assert!(tail(&dir, 9).iter().any(|line| line.contains("boom")));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_signal_alone_is_kept_under_a_line_that_says_when() {
    let dir = folder("signal");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(CRASH), "-- stopped on signal 11\n").unwrap();
    let crash = take_crash(&dir).unwrap();
    let mut lines = crash.text.lines();
    let first = lines.next().unwrap();
    assert!(
        first.starts_with("20") && first.ends_with("Z crash  no panic, the signal alone"),
        "{first}"
    );
    assert_eq!(lines.next(), Some("-- stopped on signal 11"));
    assert_eq!(take_crash(&dir).unwrap().text, crash.text);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_crash_is_left_for_the_next_launch_even_when_the_log_cannot_be_written() {
    let dir = folder("no-log");
    fs::create_dir_all(dir.join(FILE)).unwrap();
    // The log's name is taken by a folder: nothing can be added to it.
    assert!(record_crash(&dir, "t crash  Wibble\n  message: boom\n").is_err());
    assert!(take_crash(&dir).is_some_and(|crash| crash.fresh));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn this_mac_says_its_system_and_model_and_nothing_of_its_owner() {
    let mac = Mac::here();
    assert!(
        mac.os
            .split('.')
            .next()
            .is_some_and(|major| major.parse::<u32>().is_ok()),
        "{mac:?}"
    );
    assert!(!mac.model.is_empty() && !mac.build.is_empty(), "{mac:?}");
    let who = Who::here();
    assert_eq!(scrub(&mac.line(), &who), mac.line());
}

#[test]
fn a_test_writes_no_log() {
    // Nothing started it: a warning is only printed.
    assert_eq!(started_in(), None);
    assert_eq!(last_crash(), None);
    warning!("a test's warning, on stderr only");
    note("nothing");
}
