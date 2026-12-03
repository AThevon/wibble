use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::power::{IoKit, Power};
use super::{AWAKE, CARD, KeepAwake, KeepAwakePrefs, LENGTH, LOW, ON};
use crate::module::{
    Block, Card, Gesture, Icon, MenuItem, MenuKind, MenuPlace, Module, Part, Priority, Tone, Value,
};
use crate::modules::testing::{TestHost, outline, panel_outline, press};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Call {
    Hold(u32),
    Release(u32),
}

/// A power assertion that is never real: it records what was asked.
#[derive(Clone, Default)]
struct Fake {
    calls: Rc<RefCell<Vec<Call>>>,
    refuse: bool,
    low: Rc<std::cell::Cell<bool>>,
}

impl Fake {
    fn calls(&self) -> Vec<Call> {
        self.calls.borrow().clone()
    }

    /// Whether an assertion is held now.
    fn held(&self) -> bool {
        let calls = self.calls.borrow();
        let holds = calls.iter().filter(|c| matches!(c, Call::Hold(_))).count();
        let releases = calls
            .iter()
            .filter(|c| matches!(c, Call::Release(_)))
            .count();
        holds > releases
    }
}

impl Power for Fake {
    fn hold(&mut self) -> Result<u32, String> {
        if self.refuse {
            return Err("IOKit error 0xe00002c2".to_string());
        }
        let id = self.calls.borrow().len() as u32 + 7;
        self.calls.borrow_mut().push(Call::Hold(id));
        Ok(id)
    }

    fn release(&mut self, id: u32) {
        self.calls.borrow_mut().push(Call::Release(id));
    }

    fn battery_low(&self) -> bool {
        self.low.get()
    }
}

fn started(fake: &Fake, host: &mut TestHost) -> KeepAwake {
    let mut keep = KeepAwake::with_power(Box::new(fake.clone()));
    keep.start(host);
    keep
}

fn card(keep: &KeepAwake, host: &TestHost) -> Card {
    keep.cards(&host.tr).into_iter().next().expect("a card")
}

fn count(host: &TestHost, part: Part) -> usize {
    host.changed.iter().filter(|p| **p == part).count()
}

#[test]
fn it_starts_off_with_a_card_that_opens_its_sheet_and_a_menu_switch() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake");
    let keep = started(&fake, &mut host);
    assert_eq!(
        card(&keep, &host),
        Card {
            art: Default::default(),
            key: CARD,
            title: "Keep awake".to_string(),
            reading: "Sleeps as usual".to_string(),
            detail: None,
            tone: Tone::Calm,
            urgency: 0,
            actions: Vec::new(),
        }
    );
    // The card opens its sheet, which turns it.
    assert_eq!(
        panel_outline(&keep.panel(&host.tr).expect("a sheet")),
        "== Keep awake\n\
         Cup:  At rest [0.00] [Keep awake]\n\
         Segments: (No limit) 1\u{a0}h 3\u{a0}h\n\
         Switch: On a low battery = on\n"
    );
    assert_eq!(
        keep.menu(&host.tr),
        [MenuItem {
            key: AWAKE,
            title: "Keep awake".to_string(),
            glyph: Some(crate::ui::creature_menu::Glyph::Icon(
                crate::module::Icon::Cup
            )),
            kind: MenuKind::Switch(false),
            place: MenuPlace::Tools,
        }]
    );
    assert_eq!(
        outline(&keep.settings(&host.tr)),
        "== Services: Keep awake (main: on)\n\
         Tile Cup Tools On: none\n\
         Switch on=true on: Offer to keep the Mac awake\n\
         Pick chosen=0 length: For how long [Until I turn it off, 1 hour, 3 hours] (row) | Off again at each Wibble launch.\n\
         Switch on=true low_battery: Let go when the battery runs low | On battery with about \
         a fifth left, the Mac may sleep again, so it never runs itself flat.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n"
    );
    assert!(fake.calls().is_empty(), "nothing held at start");
}

#[test]
fn the_cup_keeps_it_awake_until_turned_off() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake");
    let mut keep = started(&fake, &mut host);
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    assert!(fake.held());
    let shown = card(&keep, &host);
    assert_eq!(shown.reading, "Wide awake");
    assert_eq!(shown.detail.as_deref(), Some("Until you turn it off"));
    assert_eq!(shown.tone, Tone::Active);
    let Some(Block::Cup(cup)) = keep
        .panel(&host.tr)
        .and_then(|p| p.blocks.into_iter().next())
    else {
        panic!("the cup first");
    };
    assert!(cup.awake);
    assert_eq!(
        (cup.caption.as_str(), cup.figure.as_str()),
        ("awake", "No end")
    );
    assert_eq!(cup.toggle.kind, MenuKind::Switch(true));
    assert_eq!(keep.menu(&host.tr)[0].kind, MenuKind::Switch(true));
    assert!(
        !outline(&keep.settings(&host.tr)).contains("Say:"),
        "Settings hold settings, the card says what it does"
    );
    assert_eq!(host.gestures, [Gesture::Wake]);
    assert_eq!(
        (
            count(&host, Part::Menu),
            count(&host, Part::Cards),
            count(&host, Part::Settings)
        ),
        (1, 1, 0)
    );
    // A repeated delivery changes nothing.
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    assert_eq!(fake.calls(), [Call::Hold(7)]);
    // Hours later, still awake: no length was chosen.
    keep.poll(&mut host, Instant::now() + Duration::from_secs(10 * 3600));
    assert!(fake.held());
    press(&mut keep, &mut host, AWAKE, Value::Set(false));
    assert_eq!(fake.calls(), [Call::Hold(7), Call::Release(7)]);
    assert_eq!(card(&keep, &host).reading, "Sleeps as usual");
    let after = keep.panel(&host.tr).expect("a sheet");
    assert!(panel_outline(&after).contains("Cup:  At rest [0.00] [Keep awake]"));
    assert_eq!(
        host.gestures,
        [Gesture::Wake, Gesture::Sleepy],
        "Wibble wakes up with it and yawns when it is turned off"
    );
}

#[test]
fn the_cup_empties_over_the_length_chosen() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake");
    let mut keep = started(&fake, &mut host);
    press(&mut keep, &mut host, LENGTH, Value::Pick(1));
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    let cup = keep.cup(&host.tr);
    assert_eq!(
        (cup.caption.as_str(), cup.figure.as_str()),
        ("left", "1\u{a0}h")
    );
    assert!((cup.left - 1.0).abs() < f32::EPSILON);
    keep.left = Some(15);
    assert!(
        (keep.cup(&host.tr).left - 0.25).abs() < 0.001,
        "a quarter left"
    );
    assert_eq!(keep.cup(&host.tr).figure, "15\u{a0}min");
}

#[test]
fn the_switch_carries_its_value_and_never_inverts() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake");
    let mut keep = started(&fake, &mut host);
    press(&mut keep, &mut host, AWAKE, Value::Set(false));
    assert!(fake.calls().is_empty(), "already asleep: nothing to let go");
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    assert_eq!(
        fake.calls(),
        [Call::Hold(7)],
        "a second press keeps it awake"
    );
    assert_eq!(keep.menu(&host.tr)[0].kind, MenuKind::Switch(true));
    assert_eq!(card(&keep, &host).reading, "Wide awake");
    assert_eq!(host.gestures, [Gesture::Wake]);
    press(&mut keep, &mut host, AWAKE, Value::Set(false));
    press(&mut keep, &mut host, AWAKE, Value::Set(false));
    assert_eq!(fake.calls(), [Call::Hold(7), Call::Release(7)]);
    assert_eq!(keep.menu(&host.tr)[0].kind, MenuKind::Switch(false));
    assert_eq!(
        host.gestures,
        [Gesture::Wake, Gesture::Sleepy],
        "one yawn, however many presses"
    );
    // A press is not a switch's value.
    press(&mut keep, &mut host, AWAKE, Value::Press);
    assert!(!fake.held());
    // Not offered, not taken.
    press(&mut keep, &mut host, ON, Value::Set(false));
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    assert!(!fake.held());
}

#[test]
fn an_hour_lets_go_by_itself() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake");
    let mut keep = started(&fake, &mut host);
    press(&mut keep, &mut host, LENGTH, Value::Pick(1));
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    let t = Instant::now();
    assert_eq!(
        card(&keep, &host).detail.as_deref(),
        Some("For 1\u{a0}h more")
    );
    keep.poll(&mut host, t + Duration::from_secs(30 * 60));
    assert_eq!(
        card(&keep, &host).detail.as_deref(),
        Some("For 30\u{a0}min more")
    );
    keep.poll(&mut host, t + Duration::from_secs(3601));
    assert!(!fake.held(), "released");
    assert_eq!(card(&keep, &host).reading, "Sleeps as usual");
    assert_eq!(host.gestures, [Gesture::Wake, Gesture::Sleepy]);
    assert_eq!(keep.menu(&host.tr)[0].kind, MenuKind::Switch(false));
    assert!(
        host.changed
            .ends_with(&[Part::Menu, Part::Cards, Part::Glance])
    );
    assert_eq!(
        keep.glance(&host.tr),
        None,
        "asleep as usual: nothing to show"
    );
    let (saved, _) = host.prefs.read::<KeepAwakePrefs>("keep_awake");
    assert_eq!(
        saved,
        KeepAwakePrefs {
            on: true,
            hours: 1,
            low_battery: true
        }
    );
}

#[test]
fn an_hour_ends_on_time_even_with_the_lid_closed() {
    use std::cell::Cell;
    let fake = Fake::default();
    let slept = Rc::new(Cell::new(Duration::ZERO));
    let asleep = Rc::clone(&slept);
    let mut host = TestHost::new("keep_awake");
    let mut keep = KeepAwake::with(
        Box::new(fake.clone()),
        Box::new(move |at| crate::daytime::Moment::of(at) + asleep.get()),
    );
    keep.start(&mut host);
    press(&mut keep, &mut host, LENGTH, Value::Pick(1));
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    let t = Instant::now();
    keep.poll(&mut host, t + Duration::from_secs(20 * 60));
    assert!(fake.held());
    // The lid closed for 45 minutes: 65 minutes have gone by, though the
    // instants only moved on by a second.
    slept.set(Duration::from_secs(45 * 60));
    keep.poll(&mut host, t + Duration::from_secs(20 * 60 + 1));
    assert!(!fake.held(), "let go at the wake");
    assert_eq!(host.gestures, [Gesture::Wake, Gesture::Sleepy]);
    assert_eq!(card(&keep, &host).reading, "Sleeps as usual");
}

#[test]
fn the_pocket_is_told_only_when_the_minutes_change() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake");
    let mut keep = started(&fake, &mut host);
    press(&mut keep, &mut host, LENGTH, Value::Pick(2));
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    let t = Instant::now();
    let before = count(&host, Part::Cards);
    for secs in [1, 10, 20, 30] {
        keep.poll(&mut host, t + Duration::from_secs(secs));
    }
    assert_eq!(count(&host, Part::Cards), before, "still 3 h");
    keep.poll(&mut host, t + Duration::from_secs(61));
    assert_eq!(count(&host, Part::Cards), before + 1);
    assert_eq!(
        card(&keep, &host).detail.as_deref(),
        Some("For 2\u{a0}h\u{a0}59 more")
    );
}

#[test]
fn a_new_length_while_awake_starts_again_from_now() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake");
    let mut keep = started(&fake, &mut host);
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    press(&mut keep, &mut host, LENGTH, Value::Pick(2));
    assert_eq!(
        card(&keep, &host).detail.as_deref(),
        Some("For 3\u{a0}h more")
    );
    press(&mut keep, &mut host, LENGTH, Value::Pick(0));
    assert_eq!(
        card(&keep, &host).detail.as_deref(),
        Some("Until you turn it off")
    );
    assert_eq!(
        fake.calls(),
        [Call::Hold(7)],
        "the same assertion all along"
    );
    press(&mut keep, &mut host, LENGTH, Value::Pick(9));
    let (saved, _) = host.prefs.read::<KeepAwakePrefs>("keep_awake");
    assert_eq!(saved.hours, 0, "an unknown choice changes nothing");
}

#[test]
fn quitting_and_dropping_let_go() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake");
    let mut keep = started(&fake, &mut host);
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    keep.quit(&mut host);
    assert!(!fake.held());
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    assert!(fake.held());
    drop(keep);
    assert!(!fake.held(), "never left awake behind");
    assert_eq!(fake.calls().len(), 4, "each released once");
}

#[test]
fn turning_the_module_off_lets_go_and_hides_it() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake");
    let mut keep = started(&fake, &mut host);
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    press(&mut keep, &mut host, ON, Value::Set(false));
    assert!(!fake.held());
    assert!(keep.cards(&host.tr).is_empty());
    assert!(keep.menu(&host.tr).is_empty());
    assert_eq!(outline(&keep.settings(&host.tr)).lines().count(), 4);
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    assert!(!fake.held(), "not offered, not taken");
    let (saved, _) = host.prefs.read::<KeepAwakePrefs>("keep_awake");
    assert!(!saved.on);
}

#[test]
fn a_refusal_is_said_and_it_stays_off() {
    let fake = Fake {
        refuse: true,
        ..Fake::default()
    };
    let mut host = TestHost::new("keep_awake");
    let mut keep = started(&fake, &mut host);
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    assert_eq!(
        host.problems.last(),
        Some(&Some(
            "macOS did not let Wibble keep the Mac awake (IOKit error 0xe00002c2).".to_string()
        ))
    );
    assert_eq!(card(&keep, &host).reading, "Sleeps as usual");
    assert!(host.gestures.is_empty());
}

#[test]
fn it_is_never_awake_at_start_whatever_was_saved() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake");
    host.prefs
        .write(
            "keep_awake",
            &serde_json::json!({ "on": true, "hours": 2, "awake": true }),
        )
        .unwrap();
    let keep = started(&fake, &mut host);
    assert!(fake.calls().is_empty());
    assert_eq!(card(&keep, &host).reading, "Sleeps as usual");
    let page = outline(&keep.settings(&host.tr));
    assert!(page.contains("Pick chosen=0 length"), "2 h is not offered");
}

#[test]
fn french_keeps_it_awake_in_french() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake").french();
    let mut keep = started(&fake, &mut host);
    press(&mut keep, &mut host, LENGTH, Value::Pick(1));
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    let shown = card(&keep, &host);
    assert_eq!(shown.title, "Rester éveillé");
    assert_eq!(shown.reading, "Bien réveillé");
    assert_eq!(shown.detail.as_deref(), Some("Encore 1\u{a0}h"));
    assert_eq!(keep.menu(&host.tr)[0].title, "Rester éveillé");
    let page = outline(&keep.settings(&host.tr));
    assert!(page.contains("Pick chosen=1 length"), "{page}");
    assert!(
        !page.contains("keep_awake."),
        "a key without its text: {page}"
    );
}

/// Takes and releases the real assertion once:
/// `cargo test keep_awake_holds_for_real -- --ignored --nocapture`.
#[test]
#[ignore]
fn keep_awake_holds_for_real() {
    let mut power = IoKit;
    let id = power.hold().expect("IOKit keeps the Mac awake");
    let shown = std::process::Command::new("/usr/bin/pmset")
        .args(["-g", "assertions"])
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).to_string())
        .unwrap_or_default();
    power.release(id);
    let ours: Vec<&str> = shown.lines().filter(|l| l.contains("Wibble")).collect();
    println!("held {id}: {ours:#?}");
    assert!(!ours.is_empty(), "pmset shows it");
    let after = std::process::Command::new("/usr/bin/pmset")
        .args(["-g", "assertions"])
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).to_string())
        .unwrap_or_default();
    assert!(!after.contains("Wibble keeps the Mac awake"), "released");
}

#[test]
fn turning_the_offer_off_while_awake_lets_it_sleep_with_a_yawn() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake");
    let mut keep = started(&fake, &mut host);
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    press(&mut keep, &mut host, ON, Value::Set(false));
    assert!(!fake.held());
    assert_eq!(host.gestures, [Gesture::Wake, Gesture::Sleepy]);
    // Offered again and turned off again while asleep: no yawn.
    press(&mut keep, &mut host, ON, Value::Set(true));
    press(&mut keep, &mut host, ON, Value::Set(false));
    assert_eq!(host.gestures, [Gesture::Wake, Gesture::Sleepy]);
}

#[test]
fn awake_it_shows_an_ambient_cup() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake");
    let mut keep = started(&fake, &mut host);
    assert_eq!(keep.glance(&host.tr), None);
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    let glance = keep.glance(&host.tr).unwrap();
    assert_eq!(
        (glance.icon, glance.priority),
        (Icon::Cup, Priority::Ambient)
    );
    assert_eq!(glance.figure, "on");
    assert_eq!(glance.words, "Keeping the Mac awake until you turn it off");
    press(&mut keep, &mut host, AWAKE, Value::Set(false));
    press(&mut keep, &mut host, LENGTH, Value::Pick(1));
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    let glance = keep.glance(&host.tr).unwrap();
    assert_eq!(glance.figure, "1\u{a0}h");
    assert_eq!(glance.words, "Keeping the Mac awake for 1\u{a0}h more");
    let mut french = TestHost::new("keep_awake").french();
    let mut keep = started(&fake, &mut french);
    press(&mut keep, &mut french, AWAKE, Value::Set(true));
    assert_eq!(
        keep.glance(&french.tr).unwrap().words,
        "Le Mac reste éveillé jusqu’à ce que tu l’arrêtes"
    );
}

#[test]
fn a_battery_getting_low_lets_it_go_unless_asked_not_to() {
    let fake = Fake::default();
    let mut host = TestHost::new("keep_awake");
    let mut keep = started(&fake, &mut host);
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    let t = Instant::now();
    keep.poll(&mut host, t);
    assert!(fake.held());
    fake.low.set(true);
    keep.poll(&mut host, t + Duration::from_secs(61));
    assert!(!fake.held(), "let go");
    assert_eq!(host.gestures.last(), Some(&Gesture::Sleepy));
    assert!(host.remarks.last().unwrap().text.contains("battery"));
    // Asked to hold on whatever the battery: it does.
    press(&mut keep, &mut host, LOW, Value::Set(false));
    press(&mut keep, &mut host, AWAKE, Value::Set(true));
    keep.poll(&mut host, t + Duration::from_secs(200));
    assert!(fake.held());
}

#[test]
fn a_card_placed_big_shows_its_state_in_detail() {
    let host = TestHost::new("keep_awake");
    let awake = KeepAwake::new();
    let blocks = awake.card_more(CARD, &host.tr);
    assert!(
        matches!(&blocks[..], [crate::module::Block::Facts(facts)] if facts.len() == 3),
        "{blocks:?}"
    );
}
