use std::sync::mpsc::Sender;
use std::time::Instant;

use super::read::{Rates, Sample};
use super::{CARD, Network, NetworkPrefs, ON, REACT};
use crate::module::{Card, Gesture, Icon, Module, Priority, Tone, Value};
use crate::modules::sensing::{Stamped, Watcher};
use crate::modules::testing::{TestHost, outline, press};

fn online(down: f64, up: f64) -> Sample {
    Sample {
        online: true,
        rates: Some(Rates { down, up }),
    }
}

const OFFLINE: Sample = Sample {
    online: false,
    rates: None,
};

struct Rig {
    network: Network,
    tx: Sender<Stamped<Sample>>,
    host: TestHost,
}

impl Rig {
    /// Started and switched on, as the user would.
    fn new() -> Self {
        Self::with_host(TestHost::new("network"))
    }

    fn with_host(mut host: TestHost) -> Self {
        let (watcher, tx) = Watcher::fed();
        let mut network = Network::with_watcher(watcher);
        network.start(&mut host);
        press(&mut network, &mut host, ON, Value::Set(true));
        Self { network, tx, host }
    }

    fn feed(&mut self, at: u64, sample: Sample) {
        self.tx.send(Stamped::new(at, sample)).unwrap();
        self.network.poll(&mut self.host, Instant::now());
    }

    /// The same sample every two seconds from `from` to `to`.
    fn feed_from(&mut self, from: u64, to: u64, sample: Sample) {
        for at in (from..=to).step_by(2) {
            self.feed(at, sample);
        }
    }

    fn card(&self) -> Option<Card> {
        self.network.cards(&self.host.tr).into_iter().next()
    }

    fn page(&self) -> String {
        outline(&self.network.settings(&self.host.tr))
    }
}

#[test]
fn it_starts_off_and_reads_nothing() {
    let (watcher, tx) = Watcher::fed();
    let mut host = TestHost::new("network");
    let mut network = Network::with_watcher(watcher);
    network.start(&mut host);
    tx.send(Stamped::new(1000, OFFLINE)).unwrap();
    network.poll(&mut host, Instant::now());
    assert!(network.cards(&host.tr).is_empty());
    assert!(host.gestures.is_empty() && host.changed.is_empty());
    assert_eq!(
        outline(&network.settings(&host.tr)),
        "== Services: Network (main: on)\n\
         Tile Globe Advanced Off: none\n\
         Switch on=false on: Keep an eye on the connection | Wibble connects nowhere to find out.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n"
    );
}

#[test]
fn online_reads_with_the_rates_in_words() {
    let mut rig = Rig::new();
    assert!(rig.card().is_none(), "nothing read yet");
    rig.feed(
        1000,
        Sample {
            online: true,
            rates: None,
        },
    );
    assert_eq!(rig.card().unwrap().detail, None, "the first reading primes");
    rig.feed(1002, online(1_234_000.0, 80_400.0));
    assert_eq!(
        rig.card(),
        Some(Card {
            art: Default::default(),
            key: CARD,
            title: "Network".to_string(),
            reading: "Online".to_string(),
            detail: Some("↓\u{a0}1.2\u{a0}MB/s\u{2002} ↑\u{a0}80\u{a0}KB/s".to_string()),
            tone: Tone::Calm,
            urgency: 0,
            actions: Vec::new(),
        })
    );
    rig.feed(1004, online(500.0, 120.0));
    assert_eq!(rig.card().unwrap().detail.as_deref(), Some("All quiet"));
    assert_eq!(
        rig.page(),
        "== Services: Network (main: on)\n\
         Tile Globe Advanced On: none\n\
         Switch on=true on: Keep an eye on the connection | Wibble connects nowhere to find out.\n\
         Switch on=true react: React when the connection drops | When the network drops, and when it comes back.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n"
    );
    // The sheet: the rates big, figure and unit apart, and a minute of
    // each way, the first reading held while it fills.
    let panel = rig.network.panel(&rig.host.tr).expect("a sheet");
    let Some(crate::module::Block::Flows(flows)) = panel.blocks.first() else {
        panic!("the flows: {panel:?}");
    };
    assert_eq!(
        (flows.down.figure.as_str(), flows.down.unit.as_str()),
        ("1", "KB/s")
    );
    assert_eq!(
        (flows.up.figure.as_str(), flows.up.unit.as_str()),
        ("0", "KB/s")
    );
    assert_eq!(flows.down.values.len(), 30);
    assert_eq!(flows.up.values.len(), 30);
    assert!(flows.down.values.iter().all(|v| (0.0..=1.0).contains(v)));
    assert_eq!(flows.caption, "Online");
    assert!(rig.host.gestures.is_empty());
}

#[test]
fn a_drop_surprises_once_it_holds_and_shows_as_a_notice() {
    let mut rig = Rig::new();
    rig.feed(1000, online(0.0, 0.0));
    rig.feed(1002, OFFLINE);
    assert_eq!(
        rig.card().unwrap().reading,
        "Online",
        "a blip is not a drop"
    );
    rig.feed(1004, online(0.0, 0.0));
    rig.feed(1006, OFFLINE);
    rig.feed(1008, OFFLINE);
    assert!(rig.host.gestures.is_empty());
    rig.feed(1010, OFFLINE);
    assert_eq!(rig.host.gestures, [Gesture::Surprised]);
    let card = rig.card().unwrap();
    assert_eq!(card.reading, "Offline");
    assert_eq!(card.detail.as_deref(), Some("Watching for it to come back"));
    assert_eq!(card.tone, Tone::Notice);
    assert!(card.urgency > 0);
    rig.feed_from(1012, 1030, OFFLINE);
    assert_eq!(rig.host.gestures, [Gesture::Surprised], "once");
    // Back after half a minute: glad, but no fuss.
    rig.feed_from(1032, 1036, online(0.0, 0.0));
    assert_eq!(rig.card().unwrap().reading, "Online");
    assert_eq!(rig.host.gestures, [Gesture::Surprised]);
}

#[test]
fn back_after_more_than_a_minute_is_delightful() {
    let mut rig = Rig::new();
    rig.feed(1000, online(0.0, 0.0));
    rig.feed_from(1002, 1006, OFFLINE);
    rig.feed_from(1008, 1100, OFFLINE);
    rig.feed_from(1102, 1106, online(3_000.0, 0.0));
    assert_eq!(rig.host.gestures, [Gesture::Surprised, Gesture::Delighted]);
    assert_eq!(
        rig.card().unwrap().detail.as_deref(),
        Some("↓\u{a0}3\u{a0}KB/s\u{2002} ↑\u{a0}0\u{a0}KB/s")
    );
}

#[test]
fn offline_at_the_first_reading_is_no_surprise() {
    let mut rig = Rig::new();
    rig.feed(1000, OFFLINE);
    assert_eq!(rig.card().unwrap().reading, "Offline");
    assert!(rig.host.gestures.is_empty());
    rig.feed_from(1100, 1104, online(0.0, 0.0));
    assert_eq!(rig.host.gestures, [Gesture::Delighted]);
}

#[test]
fn reacting_can_be_turned_off() {
    let mut rig = Rig::new();
    press(&mut rig.network, &mut rig.host, REACT, Value::Set(false));
    rig.feed(1000, online(0.0, 0.0));
    rig.feed_from(1002, 1100, OFFLINE);
    rig.feed_from(1102, 1106, online(0.0, 0.0));
    assert!(rig.host.gestures.is_empty());
    assert!(!rig.host.prefs.read::<NetworkPrefs>("network").0.react);
}

#[test]
fn off_forgets_and_stops_reading() {
    let mut rig = Rig::new();
    rig.feed(1000, online(0.0, 0.0));
    press(&mut rig.network, &mut rig.host, ON, Value::Set(false));
    assert!(rig.card().is_none());
    rig.feed_from(1002, 1010, OFFLINE);
    assert!(rig.host.gestures.is_empty(), "nothing read while off");
    assert_eq!(
        rig.page().lines().count(),
        4,
        "the switch alone, its tile and its link"
    );
    press(&mut rig.network, &mut rig.host, ON, Value::Set(true));
    assert!(rig.card().is_none(), "starts afresh");
    rig.feed(1012, OFFLINE);
    assert!(rig.host.gestures.is_empty(), "a first reading again");
}

#[test]
fn it_speaks_french() {
    let mut rig = Rig::with_host(TestHost::new("network").french());
    rig.feed(1000, online(1_234_000.0, 80_400.0));
    let card = rig.card().unwrap();
    assert_eq!(card.title, "Réseau");
    assert_eq!(card.reading, "En ligne");
    assert_eq!(
        card.detail.as_deref(),
        Some("↓\u{a0}1,2\u{a0}Mo/s\u{2002} ↑\u{a0}80\u{a0}Ko/s")
    );
    rig.feed_from(1002, 1008, OFFLINE);
    assert_eq!(rig.card().unwrap().reading, "Hors ligne");
}

#[test]
fn offline_shows_a_glance_and_coming_back_is_said() {
    let mut rig = Rig::new();
    rig.feed(1000, online(0.0, 0.0));
    assert_eq!(
        rig.network.glance(&rig.host.tr),
        None,
        "online: nothing to show"
    );
    rig.feed_from(1002, 1100, OFFLINE);
    let glance = rig.network.glance(&rig.host.tr).unwrap();
    assert_eq!(
        (glance.icon, glance.priority),
        (Icon::Wifi, Priority::Notice)
    );
    assert_eq!(glance.figure, "offline");
    assert_eq!(glance.words, "Offline for now. I’m watching for it.");
    rig.feed_from(1102, 1106, online(0.0, 0.0));
    assert_eq!(rig.network.glance(&rig.host.tr), None);
    assert_eq!(rig.host.remarks.len(), 1);
    assert_eq!(rig.host.remarks[0].text, "And hop, we’re back online!");
    // A blink of a drop is not worth a word.
    rig.feed_from(1108, 1120, OFFLINE);
    rig.feed_from(1122, 1126, online(0.0, 0.0));
    assert_eq!(rig.host.remarks.len(), 1);
    let mut french = Rig::with_host(TestHost::new("network").french());
    french.feed(1000, OFFLINE);
    assert_eq!(
        french.network.glance(&french.host.tr).unwrap().figure,
        "coupé",
        "short enough for the tiny creature"
    );
}

#[test]
fn the_card_draws_what_came_down_lately_and_forgets_it_offline() {
    let mut rig = Rig::new();
    rig.feed(1000, online(100_000.0, 1_000.0));
    assert_eq!(
        rig.card().unwrap().art.gauge,
        None,
        "one reading draws nothing"
    );
    rig.feed(1002, online(2_000_000.0, 1_000.0));
    match rig.card().unwrap().art.gauge {
        Some(crate::module::Gauge::Spark(values)) => {
            assert_eq!(values.len(), super::LATELY, "a steady length");
            assert!(values.iter().all(|v| (0.0..=1.0).contains(v)), "{values:?}");
            let newest = values.last().copied().unwrap();
            assert!(newest > 0.8, "the most of it near the top: {newest}");
        }
        other => panic!("a chart, not {other:?}"),
    }
    rig.feed_from(1004, 1010, OFFLINE);
    assert_eq!(
        rig.card().unwrap().art.gauge,
        None,
        "offline, nothing comes down"
    );
}

#[test]
fn a_card_placed_big_shows_its_chart_and_its_rates() {
    let host = TestHost::new("network");
    let blocks = Network::sample().card_more(CARD, &host.tr);
    assert!(matches!(
        &blocks[..],
        [crate::module::Block::Graph(_), crate::module::Block::Facts(facts)] if facts.len() == 2
    ));
}

#[test]
fn its_reading_is_online_or_not_and_nothing_before_it_read() {
    use crate::module::watch::Reading;
    let mut host = TestHost::new("network");
    let mut module = Network::sample();
    assert_eq!(module.readings(), [Reading::Online(true)]);
    press(&mut module, &mut host, ON, Value::Set(false));
    assert_eq!(module.readings(), []);
    let mut fresh = Network::with_watcher(Watcher::new(|| None));
    fresh.prefs.on = true;
    assert_eq!(fresh.readings(), [], "nothing read yet");
}

#[test]
fn the_sheets_chart_keeps_a_trickle_up_in_sight_and_the_flood_above_it() {
    let (down, up) = super::mirrored(&[1.2e6, 1.2e6], &[4.0e4, 4.0e4]);
    // A minute of each, the first reading held while it fills.
    assert_eq!((down.len(), up.len()), (super::LATELY, super::LATELY));
    assert_eq!(down[0], 1.0, "the most of both is the top");
    assert!(
        up[0] > 0.3,
        "40 KB/s against 1.2 MB/s still shows: {}",
        up[0]
    );
    assert!(up[0] < down[0], "the larger stays the larger");
    let (quiet, _) = super::mirrored(&[0.0], &[0.0]);
    assert!(quiet.iter().all(|v| *v == 0.0));
}

#[test]
fn the_log_scale_keeps_its_ends() {
    use crate::module::Flows;
    assert_eq!(Flows::soften(0.0), 0.0);
    assert_eq!(Flows::soften(1.0), 1.0);
    assert_eq!(Flows::soften(2.0), 1.0);
    assert_eq!(Flows::soften(f64::NAN), 0.0);
    assert!(Flows::soften(0.01) > 0.2 && Flows::soften(0.01) < 0.3);
}
