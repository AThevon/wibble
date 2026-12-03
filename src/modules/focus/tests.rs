use std::sync::mpsc::Sender;
use std::time::Instant;

use super::state::{self, Reading, Seen, Watch};
use super::{FOCUS_NOW, FOLLOW, Focus, FocusPrefs};
use crate::i18n;
use crate::module::{MenuItem, MenuKind, MenuPlace, Module, Part, Stance, Value};
use crate::modules::sensing::{Stamped, Watcher};
use crate::modules::testing::{TestHost, outline, press};
use crate::ui::creature_menu::Glyph;

const FOCUSED: &str = r#"{"data":[{"storeAssertionRecords":[{"assertionDetails":
{"assertionDetailsModeIdentifier":"com.apple.donotdisturb.mode.default"}}]}],"header":{}}"#;
const UNFOCUSED: &str = r#"{"data":[{"storeAssertionRecords":[]}],"header":{}}"#;

#[test]
fn the_signal_file_says_on_or_off() {
    assert_eq!(state::parse_signal("on\n"), Some(true));
    assert_eq!(state::parse_signal(" OFF "), Some(false));
    assert_eq!(state::parse_signal(""), Some(false));
    assert_eq!(state::parse_signal("maybe"), None);
}

#[test]
fn the_focus_database_is_on_with_a_record() {
    assert_eq!(state::parse_assertions(FOCUSED), Some(true));
    assert_eq!(state::parse_assertions(UNFOCUSED), Some(false));
    assert_eq!(state::parse_assertions(r#"{"data":[]}"#), Some(false));
    assert_eq!(state::parse_assertions(r#"{"other":1}"#), None);
    assert_eq!(state::parse_assertions("not json"), None);
}

#[test]
fn a_focus_is_on_when_either_place_says_so() {
    assert_eq!(
        state::reading(Some("off"), Some(FOCUSED)),
        Reading {
            on: Some(true),
            seen: Seen::Both
        },
        "the file's off does not hide a Focus turned on by hand"
    );
    assert_eq!(
        state::reading(Some("on"), Some(UNFOCUSED)),
        Reading {
            on: Some(true),
            seen: Seen::Both
        },
        "a scheduled Focus the database does not show"
    );
    assert_eq!(state::reading(Some("off"), Some(UNFOCUSED)).on, Some(false));
    assert_eq!(
        state::reading(Some("off"), None),
        Reading {
            on: Some(false),
            seen: Seen::Signal
        }
    );
    assert_eq!(
        state::reading(Some("garbage"), Some(FOCUSED)),
        Reading {
            on: Some(true),
            seen: Seen::Database
        }
    );
    assert_eq!(
        state::reading(None, None),
        Reading {
            on: None,
            seen: Seen::Nothing
        }
    );
}

#[test]
fn the_watch_tells_each_turn_once() {
    let mut watch = Watch::default();
    assert_eq!(watch.read(Some(false)), None);
    assert_eq!(watch.read(Some(true)), Some(true));
    assert_eq!(watch.read(Some(true)), None, "a long Focus is told once");
    assert_eq!(watch.read(None), None, "unknown changes nothing");
    assert!(watch.is_on());
    assert_eq!(watch.read(Some(false)), Some(false));
    assert_eq!(watch.read(Some(false)), None);
}

#[test]
fn a_stopped_watch_forgets_the_focus() {
    let mut watch = Watch::default();
    watch.read(Some(true));
    watch.stop();
    assert!(!watch.is_on());
    assert_eq!(watch.read(Some(true)), Some(true));
}

/// A started module fed by the test, and its host.
fn fed(prefs: FocusPrefs) -> (Focus, Sender<Stamped<Reading>>, TestHost) {
    let (watcher, tx) = Watcher::fed();
    let mut focus = Focus::with_watcher(watcher);
    let mut host = TestHost::new("focus");
    host.prefs.write("focus", &prefs).unwrap();
    focus.start(&mut host);
    (focus, tx, host)
}

fn poll(focus: &mut Focus, host: &mut TestHost) {
    focus.poll(host, Instant::now());
}

#[test]
fn a_focus_holds_the_calm_stance_and_the_page_says_what_is_seen() {
    let (mut focus, tx, mut host) = fed(FocusPrefs::default());
    tx.send(Stamped::new(0, state::reading(None, None)))
        .unwrap();
    poll(&mut focus, &mut host);
    assert!(host.stances.is_empty());
    assert_eq!(host.changed, [Part::Settings]);
    let text = outline(&focus.settings(&host.tr));
    assert!(
        text.starts_with(
            "== Reactions: Focus\n\
             Switch on=true follow_system: Quiet during a Focus | While any macOS \
             Focus is on (Do Not Disturb, Work…), Wibble keeps calm.\n\
             Say: Wibble can’t see Focus:"
        ),
        "{text}"
    );
    tx.send(Stamped::new(10, state::reading(Some("on"), None)))
        .unwrap();
    poll(&mut focus, &mut host);
    assert_eq!(host.stances, [Some(Stance::Calm)]);
    let text = outline(&focus.settings(&host.tr)[..1]);
    assert!(
        text.ends_with("Say: Wibble follows the Focus through your Shortcuts automations.\n"),
        "{text}"
    );
    press(&mut focus, &mut host, FOLLOW, Value::Set(false));
    assert_eq!(host.stances, [Some(Stance::Calm), None]);
    let (saved, _) = host.prefs.read::<FocusPrefs>("focus");
    assert!(!saved.follow_system);
    // What it sees of macOS's Focus goes; Focus mode by hand stays.
    let text = outline(&focus.settings(&host.tr)[..1]);
    assert!(!text.contains("Shortcuts"), "{text}");
    assert!(
        text.ends_with("Switch on=false follow_system: Quiet during a Focus | While any macOS Focus is on (Do Not Disturb, Work…), Wibble keeps calm.\n"),
        "{text}"
    );
}

#[test]
fn focus_mode_by_hand_holds_whatever_macos_says() {
    let (mut focus, tx, mut host) = fed(FocusPrefs::default());
    let menu = |focus: &Focus, host: &TestHost| focus.menu(&host.tr);
    assert_eq!(
        menu(&focus, &host),
        [MenuItem {
            key: FOCUS_NOW,
            title: "Stay calm".to_string(),
            glyph: Some(Glyph::Focus),
            kind: MenuKind::Switch(false),
            place: MenuPlace::Itself,
        }]
    );
    press(&mut focus, &mut host, FOCUS_NOW, Value::Set(true));
    assert_eq!(host.stances, [Some(Stance::Calm)]);
    assert!(host.changed.contains(&Part::Menu));
    assert_eq!(menu(&focus, &host)[0].kind, MenuKind::Switch(true));
    let (saved, _) = host.prefs.read::<FocusPrefs>("focus");
    assert!(saved.manual);
    // macOS's Focus comes and goes: the one by hand holds.
    tx.send(Stamped::new(10, state::reading(Some("on"), None)))
        .unwrap();
    tx.send(Stamped::new(20, state::reading(Some("off"), None)))
        .unwrap();
    poll(&mut focus, &mut host);
    assert_eq!(host.stances, [Some(Stance::Calm)]);
    press(&mut focus, &mut host, FOCUS_NOW, Value::Set(false));
    assert_eq!(host.stances, [Some(Stance::Calm), None]);
    press(&mut focus, &mut host, FOCUS_NOW, Value::Set(false));
    assert_eq!(host.stances.len(), 2, "a repeated delivery changes nothing");
}

#[test]
fn focus_mode_by_hand_is_in_the_menu_not_on_the_page() {
    let (mut focus, _tx, mut host) = fed(FocusPrefs::default());
    press(&mut focus, &mut host, FOLLOW, Value::Set(false));
    press(&mut focus, &mut host, FOCUS_NOW, Value::Set(true));
    assert_eq!(host.stances, [Some(Stance::Calm)]);
    let sections = focus.settings(&host.tr);
    // No main switch: the page never hides it, the list never says Off.
    assert_eq!(sections[0].main, None);
    let text = outline(&sections);
    assert!(!text.contains("Press"), "{text}");
    assert!(!text.contains("Stay calm now"), "{text}");
    press(&mut focus, &mut host, FOCUS_NOW, Value::Set(false));
    assert_eq!(host.stances, [Some(Stance::Calm), None]);
}

#[test]
fn full_disk_access_is_listed_with_the_permissions() {
    let (focus, _tx, host) = fed(FocusPrefs::default());
    let sections = focus.settings(&host.tr);
    assert_eq!(sections[1].page, crate::module::Page::Permissions);
    assert_eq!(sections[1].title, "Full Disk Access");
}

#[test]
fn letting_go_of_one_of_two_keeps_it_calm() {
    let (mut focus, tx, mut host) = fed(FocusPrefs::default());
    tx.send(Stamped::new(0, state::reading(Some("on"), None)))
        .unwrap();
    poll(&mut focus, &mut host);
    press(&mut focus, &mut host, FOCUS_NOW, Value::Set(true));
    press(&mut focus, &mut host, FOCUS_NOW, Value::Set(false));
    assert_eq!(host.stances, [Some(Stance::Calm)], "macOS's Focus is on");
}

#[test]
fn a_saved_focus_mode_is_calm_from_the_start() {
    let manual = FocusPrefs {
        manual: true,
        ..FocusPrefs::default()
    };
    let (_focus, _tx, host) = fed(manual);
    assert_eq!(host.stances, [Some(Stance::Calm)]);
}

#[test]
fn a_refused_database_is_left_alone_for_a_while() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("wibble-focus-db-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("an old scratch folder removed");
    }
    std::fs::create_dir_all(&dir).expect("a scratch folder");
    let path = dir.join("Assertions.json");
    std::fs::write(&path, FOCUSED).unwrap();
    let mut database = super::Database::new(path.clone());
    assert_eq!(database.read().as_deref(), Some(FOCUSED));
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
    assert_eq!(database.read(), None);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(database.read(), None, "not tried again yet");
    let mut missing = super::Database::new(dir.join("missing.json"));
    assert_eq!(missing.read(), None);
    assert!(
        missing.retry_at.is_none(),
        "a missing file is not a refusal"
    );
    std::fs::remove_dir_all(&dir).expect("the scratch folder removed");
}

#[test]
fn the_page_and_the_menu_read_in_french() {
    let focus = Focus::with_watcher(Watcher::fed().0);
    let host = TestHost::new("focus").french();
    let text = outline(&focus.settings(&host.tr));
    assert!(
        text.starts_with(
            "== Reactions: Concentration\n\
             Switch on=true follow_system: Calme pendant"
        ),
        "{text}"
    );
    assert!(!text.contains("focus."), "a key without its text: {text}");
    assert_eq!(focus.menu(&host.tr)[0].title, "Rester calme");
}

#[test]
fn unreadable_settings_fall_back_and_say_so() {
    let mut host = TestHost::new("focus");
    host.prefs.write("focus", &false).unwrap();
    let mut focus = Focus::with_watcher(Watcher::fed().0);
    focus.start(&mut host);
    assert!(focus.prefs.follow_system && !focus.prefs.manual);
    let problem = host.problems.last().cloned().flatten().unwrap();
    assert!(
        problem.starts_with("The Focus settings could not be read"),
        "{problem}"
    );
}

#[test]
fn the_texts_are_whole_in_both_languages() {
    assert_eq!(
        i18n::check(&[("focus", &super::strings::STRINGS)]),
        Vec::<String>::new()
    );
    assert_eq!(Focus::new().id(), "focus");
}

#[test]
fn its_reading_is_whether_a_focus_keeps_it_calm() {
    use crate::module::watch::Reading;
    let mut host = TestHost::new("focus");
    let mut focus = Focus::with_watcher(Watcher::new(|| None));
    focus.start(&mut host);
    assert_eq!(focus.readings(), [Reading::Focus(false)]);
    press(&mut focus, &mut host, FOCUS_NOW, Value::Set(true));
    assert_eq!(focus.readings(), [Reading::Focus(true)]);
}
