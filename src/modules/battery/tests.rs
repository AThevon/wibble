use std::sync::mpsc::Sender;
use std::time::Instant;

use super::probe::Probe;
use super::read::{self, Level, Wear};
use super::{Battery, BatteryPrefs, CARD, ON, REACT};
use crate::module::{Card, Gesture, Icon, Module, Part, Priority, Tone, Value};
use crate::modules::sensing::{Stamped, Watcher};
use crate::modules::testing::{TestHost, outline, panel_outline, press};

fn on_battery(percent: u8, minutes: Option<u32>) -> Option<read::Battery> {
    Some(read::Battery {
        level: Level {
            percent,
            plugged: false,
            charging: false,
            charged: false,
            minutes,
        },
        wear: Wear {
            cycles: Some(513),
            health: Some(85),
        },
    })
}

fn charging(percent: u8, minutes: Option<u32>) -> Option<read::Battery> {
    let mut battery = on_battery(percent, minutes)?;
    battery.level.plugged = true;
    battery.level.charging = true;
    Some(battery)
}

struct Rig {
    battery: Battery,
    tx: Sender<Stamped<Option<read::Battery>>>,
    host: TestHost,
}

impl Rig {
    fn new() -> Self {
        Self::with_host(TestHost::new("battery"))
    }

    fn with_host(mut host: TestHost) -> Self {
        let (watcher, tx) = Watcher::fed();
        let mut battery = Battery::with_watcher(watcher);
        battery.start(&mut host);
        Self { battery, tx, host }
    }

    fn feed(&mut self, reading: Option<read::Battery>) {
        self.tx.send(Stamped::new(0, reading)).unwrap();
        self.battery.poll(&mut self.host, Instant::now());
    }

    fn card(&self) -> Option<Card> {
        self.battery.cards(&self.host.tr).into_iter().next()
    }

    fn page(&self) -> String {
        outline(&self.battery.settings(&self.host.tr))
    }

    fn panel(&self) -> Option<String> {
        self.battery
            .panel(&self.host.tr)
            .map(|panel| panel_outline(&panel))
    }
}

#[test]
fn on_battery_the_card_says_the_level_and_the_time_left() {
    let mut rig = Rig::new();
    rig.feed(on_battery(82, Some(190)));
    assert_eq!(
        rig.card(),
        Some(Card {
            art: crate::module::Art::gauge(crate::module::Gauge::Battery {
                level: 0.82,
                charging: false,
            })
            .with_icon(crate::module::Icon::BatteryFull),
            key: CARD,
            title: "Battery".to_string(),
            reading: "82%".to_string(),
            detail: Some("On battery, about 3\u{a0}h\u{a0}10\u{a0}min left".to_string()),
            tone: Tone::Calm,
            urgency: 0,
            actions: Vec::new(),
        })
    );
    assert_eq!(
        rig.page(),
        "== Services: Battery (main: on)\n\
         Tile Battery Mac On: none\n\
         Switch on=true on: Show the battery | Nothing leaves your Mac.\n\
         Switch on=true react: Wibble reacts to the charger | When you plug it in, and below 20%.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n"
    );
    // The card opens into the battery drawn as full as it is, then what
    // the card does not say: how worn it is.
    assert_eq!(
        rig.panel().as_deref(),
        Some(
            "== Battery\n\
             Charge: 82% On battery, about 3\u{a0}h\u{a0}10\u{a0}min left [0.82]\n\
             Chips:\n\
             - Maximum capacity = 85%\n\
             - Charge cycles = 513\n"
        )
    );
    assert!(
        rig.host.gestures.is_empty(),
        "the first reading is no change"
    );
}

#[test]
fn every_state_reads_in_words() {
    let mut rig = Rig::new();
    let cases = [
        (charging(55, Some(40)), "Charging, full in 40\u{a0}min"),
        (charging(55, None), "Charging"),
        (on_battery(60, None), "On battery"),
        (on_battery(60, Some(120)), "On battery, about 2\u{a0}h left"),
        (
            on_battery(15, Some(25)),
            "A little hungry, about 25\u{a0}min left",
        ),
        (on_battery(15, None), "A little hungry: a charger soon?"),
    ];
    for (reading, detail) in cases {
        rig.feed(reading);
        assert_eq!(rig.card().unwrap().detail.as_deref(), Some(detail));
    }
    let mut full = charging(100, None).unwrap();
    full.level.charging = false;
    full.level.charged = true;
    rig.feed(Some(full));
    assert_eq!(
        rig.card().unwrap().detail.as_deref(),
        Some("Plugged in and full")
    );
    full.level.charged = false;
    full.level.percent = 80;
    rig.feed(Some(full));
    assert_eq!(
        rig.card().unwrap().detail.as_deref(),
        Some("Plugged in, the charge is taking a break")
    );
}

#[test]
fn a_low_battery_is_a_gentle_notice() {
    let mut rig = Rig::new();
    rig.feed(on_battery(19, None));
    let card = rig.card().unwrap();
    assert_eq!((card.tone, card.urgency), (Tone::Notice, 1));
    rig.feed(on_battery(8, None));
    assert_eq!(rig.card().unwrap().urgency, 2);
    rig.feed(charging(8, None));
    let card = rig.card().unwrap();
    assert_eq!((card.tone, card.urgency), (Tone::Calm, 0), "fed: all fine");
}

#[test]
fn plugging_in_delights_and_dropping_under_twenty_nudges_once() {
    let mut rig = Rig::new();
    rig.feed(on_battery(22, None));
    rig.feed(on_battery(20, None));
    assert!(rig.host.gestures.is_empty());
    rig.feed(on_battery(19, None));
    assert_eq!(rig.host.gestures, [Gesture::Nudge]);
    rig.feed(on_battery(18, None));
    rig.feed(on_battery(21, None));
    rig.feed(on_battery(19, None));
    assert_eq!(rig.host.gestures, [Gesture::Nudge], "once per discharge");
    rig.feed(charging(19, None));
    assert_eq!(rig.host.gestures, [Gesture::Nudge, Gesture::Delighted]);
    rig.feed(charging(30, None));
    assert_eq!(rig.host.gestures.len(), 2, "still plugged: nothing new");
    rig.feed(on_battery(30, None));
    rig.feed(on_battery(19, None));
    assert_eq!(
        rig.host.gestures,
        [Gesture::Nudge, Gesture::Delighted, Gesture::Nudge],
        "a new discharge"
    );
}

#[test]
fn reactions_can_be_turned_off() {
    let mut rig = Rig::new();
    press(&mut rig.battery, &mut rig.host, REACT, Value::Set(false));
    rig.feed(on_battery(25, None));
    rig.feed(charging(25, None));
    rig.feed(on_battery(20, None));
    rig.feed(on_battery(19, None));
    assert!(rig.host.gestures.is_empty());
    let (saved, _) = rig.host.prefs.read::<BatteryPrefs>("battery");
    assert_eq!(
        saved,
        BatteryPrefs {
            on: true,
            react: false
        }
    );
}

#[test]
fn a_mac_without_a_battery_gets_no_card_and_is_told_so() {
    let mut rig = Rig::new();
    rig.feed(None);
    assert!(rig.card().is_none());
    assert_eq!(
        rig.page(),
        "== Services: Battery (main: on)\n\
         Tile Battery Mac On: none\n\
         Switch on=true on: Show the battery | Nothing leaves your Mac.\n\
         Say: This Mac has no battery: it lives on the wall socket, so there is nothing to \
         show.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n"
    );
}

#[test]
fn the_pocket_is_told_only_when_the_card_reads_differently() {
    let mut rig = Rig::new();
    rig.feed(on_battery(82, Some(190)));
    rig.feed(on_battery(82, Some(190)));
    rig.feed(on_battery(82, Some(190)));
    let cards = rig.host.changed.iter().filter(|p| **p == Part::Cards);
    assert_eq!(cards.count(), 1);
    rig.feed(on_battery(81, Some(185)));
    let cards = rig.host.changed.iter().filter(|p| **p == Part::Cards);
    assert_eq!(cards.count(), 2);
}

#[test]
fn switched_off_it_shows_nothing_and_forgets_the_reading() {
    let mut rig = Rig::new();
    rig.feed(on_battery(82, None));
    press(&mut rig.battery, &mut rig.host, ON, Value::Set(false));
    assert!(rig.card().is_none());
    assert_eq!(
        rig.page().lines().count(),
        4,
        "the switch alone, its tile and its link"
    );
    rig.feed(charging(82, None));
    assert!(rig.host.gestures.is_empty(), "nothing read while off");
    assert!(rig.host.changed.contains(&Part::Cards));
}

#[test]
fn french_reads_the_battery_in_french() {
    let mut rig = Rig::with_host(TestHost::new("battery").french());
    rig.feed(on_battery(15, Some(70)));
    let card = rig.card().unwrap();
    assert_eq!(card.title, "Batterie");
    assert_eq!(card.reading, "15\u{a0}%");
    assert_eq!(
        card.detail.as_deref(),
        Some("Un petit creux, encore 1\u{a0}h\u{a0}10 environ")
    );
    let panel = rig.panel().unwrap();
    assert!(
        panel.contains("- Capacité maximale = 85\u{a0}%\n"),
        "{panel}"
    );
    assert!(panel.contains("- Cycles de charge = 513\n"), "{panel}");
}

#[test]
fn without_its_wear_the_sheet_is_the_battery_alone() {
    let mut rig = Rig::new();
    let mut reading = on_battery(82, Some(190)).unwrap();
    reading.wear = Wear::default();
    rig.feed(Some(reading));
    assert!(rig.card().is_some());
    assert_eq!(
        rig.panel().as_deref(),
        Some(
            "== Battery\n\
             Charge: 82% On battery, about 3\u{a0}h\u{a0}10\u{a0}min left [0.82]\n"
        ),
        "no tiles to show"
    );
}

/// Reads this Mac for real: `cargo test battery_reads_this_mac -- --ignored --nocapture`.
#[test]
#[ignore]
fn battery_reads_this_mac() {
    let mut probe = Probe::default();
    let reading = probe.read().expect("macOS answers");
    println!("{reading:#?}");
    let mut host = TestHost::new("battery");
    let (watcher, tx) = Watcher::fed();
    let mut battery = Battery::with_watcher(watcher);
    battery.start(&mut host);
    tx.send(Stamped::new(0, reading)).unwrap();
    battery.poll(&mut host, Instant::now());
    println!("{:#?}", battery.cards(&host.tr));
    println!("{}", outline(&battery.settings(&host.tr)));
}

#[test]
fn the_glance_is_ambient_then_worth_a_look_then_soon() {
    let mut rig = Rig::new();
    assert_eq!(rig.battery.glance(&rig.host.tr), None, "before a reading");
    rig.feed(on_battery(64, Some(190)));
    let glance = rig.battery.glance(&rig.host.tr).unwrap();
    assert_eq!(
        (glance.icon, glance.priority),
        (Icon::Battery, Priority::Ambient)
    );
    assert_eq!(glance.figure, "64%");
    assert_eq!(
        glance.words,
        "Battery at 64%, about 3\u{a0}h\u{a0}10\u{a0}min left"
    );
    rig.feed(on_battery(18, Some(50)));
    let glance = rig.battery.glance(&rig.host.tr).unwrap();
    assert_eq!(glance.priority, Priority::Notice);
    assert_eq!(
        glance.words,
        "Battery at 18%, about 50\u{a0}min left. A charger, before I lose my bounce?"
    );
    rig.feed(on_battery(8, None));
    let glance = rig.battery.glance(&rig.host.tr).unwrap();
    assert_eq!(glance.priority, Priority::Soon);
    assert_eq!(
        glance.words,
        "Battery at 8%. A charger, before I lose my bounce?"
    );
    rig.feed(charging(9, Some(70)));
    let glance = rig.battery.glance(&rig.host.tr).unwrap();
    assert_eq!(
        (glance.icon, glance.priority),
        (Icon::Bolt, Priority::Ambient)
    );
    assert_eq!(
        glance.words,
        "Charging: 9%, full in 1\u{a0}h\u{a0}10\u{a0}min"
    );
    assert!(rig.host.changed.contains(&Part::Glance));
}

/// A remark is said in the voice of the kind speaking, the way it
/// speaks to the user (any module's: its words come from `Tr`).
#[test]
fn full_is_said_by_the_kind_speaking_as_it_speaks() {
    let mut host = TestHost::new("battery").french();
    host.tr.set_kind("sprig");
    host.tr.set_address(crate::i18n::Address::Vous);
    let mut rig = Rig::with_host(host);
    rig.feed(charging(99, None));
    let mut full = charging(100, None).unwrap();
    full.level.charging = false;
    full.level.charged = true;
    rig.feed(Some(full));
    assert_eq!(
        rig.host.remarks[0].text,
        "La batterie est pleine, bien arrosée. On continue quand vous voulez\u{a0}?"
    );
}

#[test]
fn the_glance_speaks_french_and_full_is_said_once() {
    let mut rig = Rig::with_host(TestHost::new("battery").french());
    rig.feed(on_battery(18, Some(50)));
    let glance = rig.battery.glance(&rig.host.tr).unwrap();
    assert_eq!(glance.figure, "18\u{a0}%");
    assert_eq!(
        glance.words,
        "Batterie à 18\u{a0}%, encore 50\u{a0}min environ. Un chargeur, avant que je perde mon rebond\u{a0}?"
    );
    rig.feed(charging(99, None));
    let mut full = charging(100, None).unwrap();
    full.level.charging = false;
    full.level.charged = true;
    rig.feed(Some(full));
    rig.feed(Some(full));
    assert_eq!(rig.host.remarks.len(), 1);
    assert_eq!(
        rig.host.remarks[0].text,
        "Batterie pleine\u{a0}! On repart d’un bond quand tu veux."
    );
}

#[test]
fn a_card_placed_big_shows_what_its_panel_reads() {
    let host = TestHost::new("battery");
    let blocks = Battery::sample().card_more(CARD, &host.tr);
    assert!(!blocks.is_empty());
}

#[test]
fn its_reading_is_the_level_and_the_charger_and_nothing_while_off() {
    use crate::module::watch::Reading;
    let mut host = TestHost::new("battery");
    let mut module = Battery::sample();
    assert_eq!(
        module.readings(),
        [Reading::Battery {
            percent: 82,
            plugged: false,
            charging: false,
            charged: false,
        }]
    );
    press(&mut module, &mut host, ON, Value::Set(false));
    assert_eq!(module.readings(), []);
}
