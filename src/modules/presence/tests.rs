use std::sync::mpsc::Sender;
use std::time::Instant;

use super::watch::Watch;
use super::{AWAY, LATE, Presence, PresencePrefs};
use crate::daytime;
use crate::i18n;
use crate::module::{Gesture, Module, Stance, Value};
use crate::modules::sensing::{Stamped, Watcher};
use crate::modules::testing::{TestHost, outline, press};

const AWAY_AFTER: u64 = 300;

/// A day at `hour:minute` on the Mac's clock.
fn at(hour: u32, minute: u32) -> u64 {
    daytime::timestamp(2026, 10, 27, hour, minute).unwrap()
}

fn both() -> PresencePrefs {
    PresencePrefs::default()
}

#[test]
fn away_a_while_then_back_changes_only_the_state() {
    let mut watch = Watch::new(AWAY_AFTER);
    let noon = at(12, 0);
    assert!(watch.read(30.0, noon, &both()).is_empty());
    assert!(watch.read(300.0, noon + 270, &both()).is_empty());
    assert!(watch.is_away(), "the stance says it, not a gesture");
    assert!(watch.read(900.0, noon + 870, &both()).is_empty());
    assert!(watch.read(20.0, noon + 900, &both()).is_empty());
    assert!(watch.is_away(), "not back yet");
    assert!(watch.read(1.0, noon + 903, &both()).is_empty());
    assert!(!watch.is_away());
}

#[test]
fn a_short_pause_is_not_being_away() {
    let mut watch = Watch::new(AWAY_AFTER);
    let noon = at(12, 0);
    for idle in [10.0, 120.0, 299.0, 1.0] {
        assert!(watch.read(idle, noon, &both()).is_empty());
        assert!(!watch.is_away(), "idle {idle}");
    }
}

#[test]
fn zero_minutes_never_counts_the_user_away() {
    let mut watch = Watch::new(0);
    watch.read(100_000.0, at(12, 0), &both());
    assert!(!watch.is_away());
}

#[test]
fn working_late_yawns_now_and_then() {
    let mut watch = Watch::new(AWAY_AFTER);
    let late = at(23, 30);
    assert_eq!(watch.read(2.0, late, &both()), [Gesture::Sleepy]);
    assert_eq!(watch.read(2.0, late + 600, &both()), [Gesture::Wake]);
    assert!(watch.read(2.0, late + 700, &both()).is_empty());
    assert_eq!(watch.read(2.0, late + 45 * 60, &both()), [Gesture::Sleepy]);
}

#[test]
fn the_next_touch_after_a_late_yawn_shakes_it_off() {
    let mut watch = Watch::new(AWAY_AFTER);
    let late = at(23, 30);
    assert_eq!(watch.read(2.0, late, &both()), [Gesture::Sleepy]);
    assert!(watch.read(1.0, late + 3, &both()).is_empty(), "let it yawn");
    assert!(
        watch.read(15.0, late + 21, &both()).is_empty(),
        "no touch yet"
    );
    assert_eq!(watch.read(1.0, late + 24, &both()), [Gesture::Wake]);
    assert!(watch.read(1.0, late + 27, &both()).is_empty(), "once");
}

#[test]
fn stepping_away_after_a_late_yawn_leaves_the_waking_to_the_core() {
    let mut watch = Watch::new(AWAY_AFTER);
    let late = at(23, 30);
    watch.read(2.0, late, &both());
    assert!(
        watch
            .read(AWAY_AFTER as f64, late + AWAY_AFTER, &both())
            .is_empty()
    );
    assert!(watch.is_away());
    assert!(
        watch.read(1.0, late + AWAY_AFTER + 60, &both()).is_empty(),
        "back: the core wakes it, a second Wake would be one too many"
    );
    assert!(!watch.is_away());
    assert!(watch.read(1.0, late + AWAY_AFTER + 63, &both()).is_empty());
}

#[test]
fn early_morning_counts_as_late_but_the_day_does_not() {
    let mut watch = Watch::new(AWAY_AFTER);
    assert_eq!(watch.read(2.0, at(3, 0), &both()), [Gesture::Sleepy]);
    let mut day = Watch::new(AWAY_AFTER);
    for hour in [5, 9, 14, 22] {
        assert!(day.read(2.0, at(hour, 0), &both()).is_empty(), "{hour}h");
    }
}

#[test]
fn late_yawns_need_someone_at_the_mac() {
    let mut watch = Watch::new(AWAY_AFTER);
    assert!(watch.read(120.0, at(0, 30), &both()).is_empty());
}

#[test]
fn the_late_switch_turns_its_yawns_off() {
    let no_late = PresencePrefs {
        late: false,
        ..both()
    };
    let mut watch = Watch::new(AWAY_AFTER);
    assert!(watch.read(1.0, at(23, 50), &no_late).is_empty());
}

/// A started module fed by the test, and its host.
fn fed() -> (Presence, Sender<Stamped<f64>>, TestHost) {
    let (watcher, tx) = Watcher::fed();
    let mut presence = Presence::with(watcher, AWAY_AFTER);
    let mut host = TestHost::new("presence");
    presence.start(&mut host);
    (presence, tx, host)
}

fn poll(presence: &mut Presence, host: &mut TestHost) {
    presence.poll(host, Instant::now());
}

#[test]
fn away_and_back_hold_and_release_the_away_stance_once() {
    let (mut presence, tx, mut host) = fed();
    let noon = at(12, 0);
    poll(&mut presence, &mut host);
    assert!(host.stances.is_empty(), "not away: nothing to say");
    tx.send(Stamped::new(noon, 400.0)).unwrap();
    poll(&mut presence, &mut host);
    poll(&mut presence, &mut host);
    assert_eq!(host.stances, [Some(Stance::Away)], "said once");
    tx.send(Stamped::new(noon + 60, 0.5)).unwrap();
    poll(&mut presence, &mut host);
    assert_eq!(host.stances, [Some(Stance::Away), None]);
    assert!(host.gestures.is_empty(), "the core yawns and wakes, not us");
}

#[test]
fn switching_away_off_while_away_lets_go() {
    let (mut presence, tx, mut host) = fed();
    tx.send(Stamped::new(at(12, 0), 400.0)).unwrap();
    poll(&mut presence, &mut host);
    assert_eq!(host.stance_now(), Some(Stance::Away));
    press(&mut presence, &mut host, AWAY, Value::Set(false));
    assert_eq!(host.stances, [Some(Stance::Away), None]);
    tx.send(Stamped::new(at(12, 10), 900.0)).unwrap();
    poll(&mut presence, &mut host);
    assert_eq!(host.stances.len(), 2, "off: never away");
}

#[test]
fn the_page_shows_both_switches_and_saves_each() {
    let (mut presence, tx, mut host) = fed();
    assert_eq!(
        outline(&presence.settings(&host.tr)),
        "== Reactions: Away and back (main: away)\n\
         Switch on=true away: Doze off when I step away, wake when I'm back | From how long \
         the keyboard and pointer were still; never what you type.\n\
         Switch on=true late: Yawn late at night | Between 23:00 and 05:00, while you keep \
         working.\n"
    );
    press(&mut presence, &mut host, LATE, Value::Set(false));
    press(&mut presence, &mut host, AWAY, Value::Set(false));
    assert_eq!(host.changed.len(), 2);
    let (saved, _) = host.prefs.read::<PresencePrefs>("presence");
    assert!(!saved.away && !saved.late);
    // Both off: readings are not even looked at.
    tx.send(Stamped::new(at(23, 30), 2.0)).unwrap();
    poll(&mut presence, &mut host);
    assert!(host.gestures.is_empty() && host.stances.is_empty());
}

#[test]
fn the_away_switch_turns_the_late_yawns_off_too() {
    let (mut presence, tx, mut host) = fed();
    let section = &presence.settings(&host.tr)[0];
    assert_eq!(section.main, Some(AWAY));
    press(&mut presence, &mut host, AWAY, Value::Set(false));
    assert!(presence.prefs.late, "the late switch is kept as it was");
    tx.send(Stamped::new(at(23, 30), 2.0)).unwrap();
    poll(&mut presence, &mut host);
    assert!(host.gestures.is_empty(), "no yawn with the module off");
}

#[test]
fn the_page_reads_in_french() {
    let presence = Presence::with(Watcher::fed().0, AWAY_AFTER);
    let host = TestHost::new("presence").french();
    let text = outline(&presence.settings(&host.tr));
    assert!(
        text.starts_with("== Reactions: Absence et retour (main: away)\n"),
        "{text}"
    );
    assert!(
        text.contains("late: Bâiller tard le soir | Entre 23\u{a0}h et 5\u{a0}h"),
        "{text}"
    );
    assert!(
        !text.contains("presence."),
        "a key without its text: {text}"
    );
}

#[test]
fn unreadable_settings_fall_back_to_on_and_say_so() {
    let mut host = TestHost::new("presence");
    host.prefs
        .write("presence", &serde_json::json!({ "away": "yes" }))
        .unwrap();
    let mut presence = Presence::with(Watcher::fed().0, AWAY_AFTER);
    presence.start(&mut host);
    assert!(presence.prefs.away && presence.prefs.late);
    let problem = host.problems.last().cloned().flatten().unwrap();
    assert!(
        problem.starts_with("The away and back settings could not be read"),
        "{problem}"
    );
}

#[test]
fn the_texts_are_whole_in_both_languages() {
    assert_eq!(
        i18n::check(&[("presence", &super::strings::STRINGS)]),
        Vec::<String>::new()
    );
    assert_eq!(Presence::new().id(), "presence");
}

#[test]
#[ignore = "reads this Mac's idle time; run by hand"]
fn print_the_idle_time_now() {
    eprintln!("{:?}", super::idle_seconds());
}

#[test]
fn the_first_late_yawn_of_a_night_is_said() {
    let (mut presence, tx, mut host) = fed();
    let late = at(23, 30);
    for (step, idle) in [(0, 2.0), (45 * 60, 2.0), (90 * 60, 2.0)] {
        tx.send(Stamped::new(late + step, idle)).unwrap();
        poll(&mut presence, &mut host);
    }
    assert_eq!(
        host.gestures
            .iter()
            .filter(|g| **g == Gesture::Sleepy)
            .count(),
        3
    );
    assert_eq!(host.remarks.len(), 1, "the first of the night only");
    assert_eq!(
        host.remarks[0].text,
        "Getting late, isn’t it? My bounces are slowing down."
    );
    // The next night, once more.
    tx.send(Stamped::new(late + 24 * 3600, 2.0)).unwrap();
    poll(&mut presence, &mut host);
    assert_eq!(host.remarks.len(), 2);
}
