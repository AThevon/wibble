use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::watch::Watch;
use super::{Apps, AppsPrefs, ON};
use crate::i18n;
use crate::module::{Gesture, Module, Value};
use crate::modules::testing::{TestHost, outline, press};

const MIN: u64 = 60;

#[test]
fn the_first_app_seen_is_where_it_starts() {
    let mut watch = Watch::default();
    assert!(!watch.read("com.apple.Safari", 0));
    assert!(!watch.read("com.apple.Safari", 2));
}

#[test]
fn an_app_not_used_lately_is_worth_a_look() {
    let mut watch = Watch::default();
    watch.read("com.apple.Safari", 0);
    assert!(watch.read("com.figma.Desktop", 10));
}

#[test]
fn back_and_forth_between_two_apps_is_no_news() {
    let mut watch = Watch::default();
    watch.read("com.apple.Safari", 0);
    watch.read("com.figma.Desktop", 10);
    for (index, app) in ["com.apple.Safari", "com.figma.Desktop"]
        .iter()
        .cycle()
        .take(20)
        .enumerate()
    {
        let at = 20 + index as u64 * 30;
        assert!(!watch.read(app, at), "{app} at {at}");
    }
}

#[test]
fn glances_wait_a_few_minutes_for_each_other() {
    let mut watch = Watch::default();
    watch.read("a", 0);
    assert!(watch.read("b", 10));
    assert!(!watch.read("c", 20), "too soon");
    assert!(watch.read("d", 10 + 3 * MIN));
}

#[test]
fn half_an_hour_away_makes_an_app_new_again() {
    let mut watch = Watch::default();
    watch.read("a", 0);
    watch.read("b", 10);
    watch.read("a", 20);
    assert!(!watch.read("b", 20 + 10 * MIN));
    watch.read("a", 30 + 10 * MIN);
    assert!(
        watch.read("b", 30 + 41 * MIN),
        "b was last in front 31 minutes before"
    );
}

#[test]
fn calls_and_videos_stay_calm_and_the_system_and_wibble_do_not_count() {
    let mut watch = Watch::default();
    watch.read("a", 0);
    assert!(!watch.read("us.zoom.xos", 10));
    assert!(!watch.read("com.apple.loginwindow", 20));
    assert!(!watch.read(crate::paths::BUNDLE_ID, 30));
    assert!(watch.read("b", 40));
    assert!(
        !watch.read("com.apple.Spotlight", 50),
        "and the app in front is still b"
    );
    assert!(!watch.read("b", 60));
}

/// A started module with these apps in front, one per read.
fn scripted(apps: &[&str], every: Duration) -> (Apps, Rc<RefCell<VecDeque<String>>>, TestHost) {
    let queue = Rc::new(RefCell::new(
        apps.iter().map(|a| a.to_string()).collect::<VecDeque<_>>(),
    ));
    let next = Rc::clone(&queue);
    let mut module = Apps::with(Box::new(move || next.borrow_mut().pop_front()), every);
    let mut host = TestHost::new("apps");
    module.start(&mut host);
    (module, queue, host)
}

#[test]
fn a_switch_makes_the_creature_curious() {
    let (mut apps, _, mut host) = scripted(&["a", "b"], Duration::ZERO);
    let moment = Instant::now();
    for _ in 0..3 {
        apps.poll(&mut host, moment);
    }
    assert_eq!(host.gestures, [Gesture::Curious]);
    assert!(host.stances.is_empty(), "a glance, never a lasting state");
}

#[test]
fn the_app_in_front_is_read_every_two_seconds() {
    let (mut apps, queue, mut host) = scripted(&["a", "b", "c"], super::EVERY);
    let start = Instant::now();
    apps.poll(&mut host, start);
    assert_eq!(queue.borrow().len(), 3, "the first read waits");
    apps.poll(&mut host, start + Duration::from_secs(2));
    apps.poll(&mut host, start + Duration::from_secs(3));
    assert_eq!(queue.borrow().len(), 2);
    apps.poll(&mut host, start + Duration::from_secs(4));
    assert_eq!(queue.borrow().len(), 1);
}

#[test]
fn switched_off_it_does_not_even_look() {
    let (mut apps, queue, mut host) = scripted(&["a", "b"], Duration::ZERO);
    assert_eq!(
        outline(&apps.settings(&host.tr)),
        "== Reactions: Apps (main: on)\n\
         Switch on=true on: Look up when I switch apps | Never for calls, slides or videos.\n"
    );
    press(&mut apps, &mut host, ON, Value::Set(false));
    let moment = Instant::now();
    apps.poll(&mut host, moment);
    apps.poll(&mut host, moment);
    assert!(host.gestures.is_empty());
    assert_eq!(queue.borrow().len(), 2, "never asked");
    let (saved, _) = host.prefs.read::<AppsPrefs>("apps");
    assert!(!saved.on);
    assert!(outline(&apps.settings(&host.tr)).contains("Switch on=false on:"));
}

#[test]
fn the_page_reads_in_french() {
    let apps = Apps::new();
    let host = TestHost::new("apps").french();
    let text = outline(&apps.settings(&host.tr));
    assert!(
        text.contains("Lever les yeux quand je change d’app | Jamais pour les appels"),
        "{text}"
    );
    assert!(!text.contains("apps."), "a key without its text: {text}");
}

#[test]
fn unreadable_settings_fall_back_to_on_and_say_so() {
    let mut host = TestHost::new("apps");
    host.prefs.write("apps", &"on").unwrap();
    let mut apps = Apps::with(Box::new(|| None), Duration::ZERO);
    apps.start(&mut host);
    assert!(apps.prefs.on);
    let problem = host.problems.last().cloned().flatten().unwrap();
    assert!(
        problem.starts_with("The apps settings could not be read"),
        "{problem}"
    );
}

#[test]
fn the_texts_are_whole_in_both_languages() {
    assert_eq!(
        i18n::check(&[("apps", &super::strings::STRINGS)]),
        Vec::<String>::new()
    );
    assert_eq!(Apps::new().id(), "apps");
}
