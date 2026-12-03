use std::sync::mpsc::Sender;
use std::time::Instant;

use super::read::Space;
use super::{CARD, Disk, DiskPrefs, ON, WARN};
use crate::module::{Card, Gesture, Icon, Module, Part, Priority, Tone, Value};
use crate::modules::sensing::{Stamped, Watcher};
use crate::modules::testing::{TestHost, outline, press};

const GB: u64 = 1_000_000_000;
const TOTAL: u64 = 494_380_000_000;

fn space(free: u64) -> Space {
    Space { free, total: TOTAL }
}

struct Rig {
    disk: Disk,
    tx: Sender<Stamped<Space>>,
    host: TestHost,
}

impl Rig {
    /// Started and switched on, as the user would.
    fn new() -> Self {
        Self::with_host(TestHost::new("disk"))
    }

    fn with_host(mut host: TestHost) -> Self {
        let (watcher, tx) = Watcher::fed();
        let mut disk = Disk::with_watcher(watcher);
        disk.start(&mut host);
        press(&mut disk, &mut host, ON, Value::Set(true));
        Self { disk, tx, host }
    }

    fn feed(&mut self, free: u64) {
        self.tx.send(Stamped::new(1000, space(free))).unwrap();
        self.disk.poll(&mut self.host, Instant::now());
    }

    fn card(&self) -> Option<Card> {
        self.disk.cards(&self.host.tr).into_iter().next()
    }

    fn page(&self) -> String {
        outline(&self.disk.settings(&self.host.tr))
    }
}

#[test]
fn it_starts_off_and_reads_nothing() {
    let (watcher, tx) = Watcher::fed();
    let mut host = TestHost::new("disk");
    let mut disk = Disk::with_watcher(watcher);
    disk.start(&mut host);
    tx.send(Stamped::new(1000, space(GB))).unwrap();
    disk.poll(&mut host, Instant::now());
    assert!(disk.cards(&host.tr).is_empty());
    assert!(host.gestures.is_empty() && host.changed.is_empty());
    assert_eq!(
        outline(&disk.settings(&host.tr)),
        "== Services: Disk space (main: on)\n\
         Tile Disk Advanced Off: none\n\
         Switch on=false on: Keep an eye on the free space | Nothing leaves your Mac.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n"
    );
}

#[test]
fn plenty_of_room_reads_in_words_with_the_figures_under() {
    let mut rig = Rig::new();
    assert!(rig.card().is_none(), "nothing read yet");
    rig.feed(212_400_000_000);
    // A bar as full as the disk.
    let mut card = rig.card().expect("a card");
    let art = std::mem::take(&mut card.art);
    assert!(
        matches!(art.gauge, Some(crate::module::Gauge::Bar { fill }) if (fill - 0.57).abs() < 0.01),
        "{art:?}"
    );
    assert_eq!(
        Some(card),
        Some(Card {
            art: Default::default(),
            key: CARD,
            title: "Disk space".to_string(),
            reading: "Plenty of room".to_string(),
            detail: Some("212\u{a0}GB free of 494\u{a0}GB".to_string()),
            tone: Tone::Calm,
            urgency: 0,
            actions: Vec::new(),
        })
    );
    assert_eq!(
        rig.page(),
        "== Services: Disk space (main: on)\n\
         Tile Disk Advanced On: none\n\
         Switch on=true on: Keep an eye on the free space | Nothing leaves your Mac.\n\
         Pick chosen=1 warn: Warn me below [5%, 10%, 20%] (row) | Below this, Wibble gives you a sign, once.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n"
    );
    // The sheet: the words big, the figures, the bar and its two lines
    // (at 10%: filling up under 20% free, almost full under 10%).
    let panel = rig.disk.panel(&rig.host.tr).expect("a sheet");
    assert_eq!(
        crate::modules::testing::panel_outline(&panel),
        "== Disk space\n\
         Capacity: Plenty of room | 212\u{a0}GB free of 494\u{a0}GB [0.57] marks [0.8, 0.9] \
         | Used 282\u{a0}GB | Getting full · Almost full\n"
    );
    assert_eq!(panel.size, crate::module::SheetSize::wide(402.0));
    assert!(rig.host.gestures.is_empty());
}

#[test]
fn almost_full_nudges_once_and_asks_for_the_free_place() {
    let mut rig = Rig::new();
    rig.feed(80 * GB);
    assert_eq!(rig.card().unwrap().reading, "Getting full");
    assert_eq!(rig.card().unwrap().urgency, 0);
    rig.feed(40 * GB);
    let card = rig.card().unwrap();
    assert_eq!(card.reading, "Almost full");
    assert_eq!(card.tone, Tone::Notice);
    assert!(card.urgency > 0);
    assert_eq!(rig.host.gestures, [Gesture::Nudge]);
    // Still low, a little more or a little less: no second nudge.
    rig.feed(45 * GB);
    rig.feed(30 * GB);
    rig.feed(50 * GB);
    assert_eq!(rig.host.gestures, [Gesture::Nudge]);
    // A little room made, then low again: still none...
    rig.feed(54 * GB);
    rig.feed(40 * GB);
    assert_eq!(rig.host.gestures, [Gesture::Nudge]);
    // ...but after real room was made, once more.
    rig.feed(100 * GB);
    rig.feed(40 * GB);
    assert_eq!(rig.host.gestures, [Gesture::Nudge, Gesture::Nudge]);
}

#[test]
fn a_disk_already_full_at_the_first_reading_nudges_once() {
    let mut rig = Rig::new();
    rig.feed(4 * GB);
    assert_eq!(rig.host.gestures, [Gesture::Nudge]);
    assert_eq!(
        rig.card().unwrap().detail.as_deref(),
        Some("4\u{a0}GB free of 494\u{a0}GB")
    );
}

#[test]
fn a_new_line_shows_at_once_without_a_nudge() {
    let mut rig = Rig::new();
    rig.feed(80 * GB);
    press(&mut rig.disk, &mut rig.host, WARN, Value::Pick(2));
    assert_eq!(rig.card().unwrap().reading, "Almost full");
    assert!(rig.host.gestures.is_empty(), "the user chose it");
    rig.feed(78 * GB);
    assert!(rig.host.gestures.is_empty());
    let (saved, _) = rig.host.prefs.read::<DiskPrefs>("disk");
    assert_eq!(saved.warn, 20);
    press(&mut rig.disk, &mut rig.host, WARN, Value::Pick(0));
    assert_eq!(rig.card().unwrap().reading, "Plenty of room");
    press(&mut rig.disk, &mut rig.host, WARN, Value::Pick(7));
    assert_eq!(rig.host.prefs.read::<DiskPrefs>("disk").0.warn, 5);
}

#[test]
fn off_forgets_the_reading_and_stops_reading() {
    let mut rig = Rig::new();
    rig.feed(212 * GB);
    let cards = rig
        .host
        .changed
        .iter()
        .filter(|p| **p == Part::Cards)
        .count();
    press(&mut rig.disk, &mut rig.host, ON, Value::Set(false));
    assert!(rig.card().is_none());
    assert_eq!(
        rig.host
            .changed
            .iter()
            .filter(|p| **p == Part::Cards)
            .count(),
        cards + 1
    );
    rig.feed(GB);
    assert!(rig.card().is_none());
    assert!(rig.host.gestures.is_empty(), "nothing read while off");
    assert_eq!(
        rig.page().lines().count(),
        4,
        "the switch alone, its tile and its link"
    );
    assert!(!rig.host.prefs.read::<DiskPrefs>("disk").0.on);
}

#[test]
fn it_speaks_french() {
    let mut rig = Rig::with_host(TestHost::new("disk").french());
    rig.feed(1_800_000_000_000);
    let card = rig.card().unwrap();
    assert_eq!(card.title, "Espace disque");
    rig.tx
        .send(Stamped::new(
            1000,
            Space {
                free: 4_230_000_000,
                total: 994_660_000_000,
            },
        ))
        .unwrap();
    rig.disk.poll(&mut rig.host, Instant::now());
    let card = rig.card().unwrap();
    assert_eq!(card.reading, "Presque plein");
    assert_eq!(
        card.detail.as_deref(),
        Some("4,2\u{a0}Go libres sur 995\u{a0}Go")
    );
    assert!(rig.page().contains("[5\u{a0}%, 10\u{a0}%, 20\u{a0}%]"));
}

#[test]
fn the_glance_tells_the_free_space_and_asks_for_a_look_when_full() {
    let mut rig = Rig::new();
    rig.feed(200 * GB);
    let glance = rig.disk.glance(&rig.host.tr).unwrap();
    assert_eq!(
        (glance.icon, glance.priority),
        (Icon::Disk, Priority::Ambient)
    );
    assert_eq!(glance.figure, "200\u{a0}GB");
    // Under the 10% it warns at, then under half of that: two stages,
    // and a figure that drifts between them is no new one.
    rig.feed(40 * GB);
    let glance = rig.disk.glance(&rig.host.tr).unwrap();
    assert_eq!((glance.priority, glance.stage), (Priority::Notice, 0));
    rig.feed(30 * GB);
    assert_eq!(rig.disk.glance(&rig.host.tr).unwrap().stage, 0);
    rig.feed(4 * GB);
    let glance = rig.disk.glance(&rig.host.tr).unwrap();
    assert_eq!((glance.priority, glance.stage), (Priority::Notice, 1));
    assert_eq!(
        glance.words,
        "Your disk is nearly full: 4\u{a0}GB left. A little tidy-up, and we’re off again?"
    );
    assert!(rig.host.changed.contains(&Part::Glance));
    let mut french = Rig::with_host(TestHost::new("disk").french());
    french.feed(4 * GB);
    assert_eq!(
        french.disk.glance(&french.host.tr).unwrap().words,
        "Ton disque est presque plein\u{a0}: il reste 4\u{a0}Go. Un petit rangement, et ça repart\u{a0}?"
    );
}

#[test]
fn a_card_placed_big_shows_how_the_space_is_shared() {
    let host = TestHost::new("disk");
    let blocks = Disk::sample().card_more(CARD, &host.tr);
    assert!(matches!(
        &blocks[..],
        [crate::module::Block::Facts(facts)] if facts.len() == 4
    ));
}

#[test]
fn its_reading_is_the_room_in_bytes_and_nothing_while_off() {
    use crate::module::watch::Reading;
    let mut host = TestHost::new("disk");
    let mut module = Disk::sample();
    assert_eq!(
        module.readings(),
        [Reading::Disk {
            free: 212_000_000_000,
            total: 494_000_000_000,
        }]
    );
    press(&mut module, &mut host, ON, Value::Set(false));
    assert_eq!(module.readings(), []);
    assert_eq!(Disk::with_watcher(Watcher::new(|| None)).readings(), []);
}
