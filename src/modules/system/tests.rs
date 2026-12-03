use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use super::probe::{Asked, Probe};
use super::read::{AppLoad, Cores, Flow, Memory, Pressure, Sample, Thermal};
use super::{CPU, DISK, NETWORK, ON, System, SystemPrefs, TOP};
use crate::module::{Card, Gesture, Icon, Module, Part, Priority, Tone, Value};
use crate::modules::sensing::{Stamped, Watcher};
use crate::modules::testing::{TestHost, outline, panel_outline, press};

const GB: u64 = 1 << 30;

fn app(name: &str, share: f32) -> AppLoad {
    AppLoad {
        name: name.to_string(),
        share,
        bundle: None,
    }
}

fn sample(cpu: f32, thermal: Thermal) -> Sample {
    Sample {
        cpu: Some(cpu),
        memory: Some(Memory {
            used: GB * 112 / 10,
            total: 16 * GB,
            pressure: Some(Pressure::Normal),
        }),
        thermal: Some(thermal),
        top: vec![
            app("Google Chrome", 0.24),
            app("Code", 0.08),
            app("Slack", 0.03),
        ],
        ..Sample::default()
    }
}

struct Rig {
    system: System,
    tx: Sender<Stamped<Sample>>,
    host: TestHost,
    asked: Arc<Asked>,
}

impl Rig {
    fn new() -> Self {
        Self::with_host(TestHost::new("system"))
    }

    fn with_host(mut host: TestHost) -> Self {
        let (watcher, tx) = Watcher::fed();
        let asked = Arc::new(Asked::default());
        let mut system = System::with_watcher(watcher, Arc::clone(&asked));
        system.start(&mut host);
        Self {
            system,
            tx,
            host,
            asked,
        }
    }

    fn feed(&mut self, at: u64, sample: Sample) {
        self.tx.send(Stamped::new(at, sample)).unwrap();
        self.system.poll(&mut self.host, Instant::now());
    }

    fn card(&self) -> Option<Card> {
        self.system.cards(&self.host.tr).into_iter().next()
    }

    fn page(&self) -> String {
        outline(&self.system.settings(&self.host.tr))
    }

    fn panel(&self) -> String {
        panel_outline(&self.system.panel(&self.host.tr).expect("a panel"))
    }

    fn count(&self, part: Part) -> usize {
        self.host.changed.iter().filter(|p| **p == part).count()
    }
}

#[test]
fn before_any_sample_there_is_a_section_and_no_card() {
    let rig = Rig::new();
    assert_eq!(
        rig.page(),
        "== Services: Your Mac (main: on)\n\
         Tile Chip Mac On: none\n\
         Switch on=true on: Keep an eye on your Mac | Nothing leaves your Mac.\n\
         Switch on=true top_apps: Say who is using the processor | The three busiest of your \
         apps, by name. Never what they do.\n\
         Switch on=true disk: Show what the disks read and write | In the panel, as a chart of \
         the last minute. Counted on this Mac.\n\
         Switch on=true network: Show what the network carries | This Mac’s counters only.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n"
    );
    assert!(rig.card().is_none());
    assert!(rig.host.problems.is_empty());
}

#[test]
fn a_sample_reads_in_words_with_a_few_figures() {
    let mut rig = Rig::new();
    rig.feed(1000, sample(0.62, Thermal::Cool));
    assert_eq!(
        rig.card(),
        Some(Card {
            art: Default::default(),
            key: CPU,
            title: "Your Mac".to_string(),
            reading: "Busy, 62%".to_string(),
            detail: Some("Google Chrome is the busiest".to_string()),
            tone: Tone::Calm,
            urgency: 0,
            actions: Vec::new(),
        })
    );
    assert_eq!(
        rig.page().lines().count(),
        7,
        "the switches alone, its tile and its link"
    );
    assert_eq!(
        rig.panel(),
        "== Your Mac\n\
         Pulse: 62% Busy | Processor · the last minute (60 readings)\n\
         Bars:\n\
         - Memory = 11.2 of 16 GB [0.70]\n\
         Label: What keeps it busy\n\
         Busiest:\n\
         - Google Chrome = 24%\n\
         - Code = 8%\n\
         - Slack = 3%\n"
    );
    assert!(rig.host.gestures.is_empty(), "nothing to express");
}

#[test]
fn french_says_it_with_french_figures() {
    let mut rig = Rig::with_host(TestHost::new("system").french());
    rig.feed(1000, sample(0.05, Thermal::Warm));
    let card = rig.card().unwrap();
    assert_eq!(card.title, "Votre Mac");
    assert_eq!(card.reading, "Un peu chaud, 5\u{a0}%");
    assert_eq!(
        card.detail.as_deref(),
        Some("Google Chrome s’active le plus")
    );
    let panel = rig.panel();
    assert!(
        panel.contains("- Mémoire = 11,2 sur 16\u{a0}Go [0.70]\n"),
        "{panel}"
    );
    assert!(
        panel
            .contains("Pulse: 5\u{a0}% Au repos | Processeur · la dernière minute (60 readings)\n"),
        "{panel}"
    );
    assert!(panel.contains("Label: Ce qui l’occupe\n"), "{panel}");
}

#[test]
fn the_pocket_is_told_only_when_the_card_or_its_panel_reads_differently() {
    let mut rig = Rig::new();
    rig.feed(1000, sample(0.62, Thermal::Cool));
    assert_eq!(rig.count(Part::Cards), 1);
    // The same reading again: a flat chart stays the same.
    rig.feed(1005, sample(0.62, Thermal::Cool));
    rig.feed(1010, sample(0.621, Thermal::Cool));
    assert_eq!(
        rig.count(Part::Cards),
        2,
        "the chart drawn once there are two"
    );
    rig.feed(1015, sample(0.621, Thermal::Cool));
    assert_eq!(rig.count(Part::Cards), 2, "a hair different draws the same");
    rig.feed(1020, sample(0.30, Thermal::Cool));
    assert_eq!(rig.count(Part::Cards), 3);
    // Polls without a reading say nothing.
    let told = rig.host.changed.len();
    for _ in 0..10 {
        rig.system.poll(&mut rig.host, Instant::now());
    }
    assert_eq!(rig.host.changed.len(), told, "{:?}", rig.host.changed);
    assert_eq!(rig.count(Part::Glance), 2, "62%, then 30%");
}

#[test]
fn a_hot_mac_wants_the_free_place_and_gets_one_nudge() {
    let mut rig = Rig::new();
    rig.feed(1000, sample(0.3, Thermal::Cool));
    rig.feed(1005, sample(0.3, Thermal::Hot));
    let card = rig.card().unwrap();
    assert_eq!(card.reading, "Hot, 30%");
    assert_eq!((card.tone, card.urgency), (Tone::Notice, 2));
    assert_eq!(rig.host.gestures, [Gesture::Nudge]);
    rig.feed(1010, sample(0.3, Thermal::VeryHot));
    rig.feed(1015, sample(0.3, Thermal::Cool));
    rig.feed(1020, sample(0.3, Thermal::Hot));
    assert_eq!(rig.host.gestures.len(), 1, "once per half hour at most");
    rig.feed(3000, sample(0.3, Thermal::Cool));
    rig.feed(3005, sample(0.3, Thermal::Hot));
    assert_eq!(rig.host.gestures, [Gesture::Nudge, Gesture::Nudge]);
    let panel = rig.panel();
    assert!(
        panel.contains("\nSay: It is hot: it may slow down a little to cool off.\n"),
        "{panel}"
    );
    // The memory moving changes no card, but the panel: the pocket is told.
    let before = rig.count(Part::Cards);
    let mut fuller = sample(0.3, Thermal::Hot);
    fuller.memory.as_mut().unwrap().used = 14 * GB;
    rig.feed(3010, fuller);
    assert_eq!(rig.count(Part::Cards), before + 1);
}

#[test]
fn a_processor_busy_for_a_while_asks_for_the_free_place() {
    let mut rig = Rig::new();
    rig.feed(1000, sample(0.9, Thermal::Cool));
    assert_eq!(rig.card().unwrap().urgency, 0, "busy for a moment only");
    rig.feed(1060, sample(0.95, Thermal::Cool));
    assert_eq!(rig.card().unwrap().urgency, 0);
    rig.feed(1120, sample(0.85, Thermal::Cool));
    let card = rig.card().unwrap();
    assert_eq!(card.reading, "Working hard, 85%");
    assert_eq!((card.tone, card.urgency), (Tone::Notice, 1));
    rig.feed(1125, sample(0.4, Thermal::Cool));
    assert_eq!(rig.card().unwrap().urgency, 0, "calmer");
    rig.feed(1130, sample(0.9, Thermal::Cool));
    assert_eq!(rig.card().unwrap().urgency, 0, "the wait starts again");
    assert!(rig.host.gestures.is_empty(), "busy is no reason to nudge");
}

#[test]
fn naming_apps_can_be_turned_off() {
    let mut rig = Rig::new();
    rig.feed(1000, sample(0.5, Thermal::Cool));
    press(&mut rig.system, &mut rig.host, TOP, Value::Set(false));
    assert!(
        !rig.asked.top.load(Ordering::Relaxed),
        "the probe stops naming"
    );
    let card = rig.card().unwrap();
    assert_eq!(card.detail, None);
    assert!(!rig.panel().contains("Busiest"));
    let (saved, _) = rig.host.prefs.read::<SystemPrefs>("system");
    assert_eq!(
        saved,
        SystemPrefs {
            on: true,
            top_apps: false,
            disk: true,
            network: true,
        }
    );
    assert!(rig.host.changed.contains(&Part::Settings));
}

#[test]
fn no_app_busy_reads_as_a_nap() {
    let mut rig = Rig::new();
    let mut quiet = sample(0.02, Thermal::Cool);
    quiet.top.clear();
    rig.feed(1000, quiet);
    let card = rig.card().unwrap();
    assert_eq!(card.reading, "Resting, 2%");
    assert_eq!(card.detail.as_deref(), Some("Your apps are napping"));
    assert!(
        rig.panel()
            .ends_with("Label: What keeps it busy\nEmpty: None of your apps is busy right now.\n")
    );
}

#[test]
fn switched_off_it_shows_and_reads_nothing() {
    let mut rig = Rig::new();
    rig.feed(1000, sample(0.5, Thermal::Cool));
    press(&mut rig.system, &mut rig.host, ON, Value::Set(false));
    assert!(rig.card().is_none());
    assert_eq!(rig.count(Part::Cards), 2, "shown, then gone");
    rig.feed(1005, sample(0.5, Thermal::Hot));
    assert!(rig.card().is_none());
    assert!(rig.host.gestures.is_empty(), "nothing read while off");
    assert_eq!(
        rig.page().lines().count(),
        4,
        "the switch alone, its tile and its link"
    );
    let (saved, _) = rig.host.prefs.read::<SystemPrefs>("system");
    assert!(!saved.on);
}

#[test]
fn a_sample_without_a_processor_reading_still_says_the_warmth() {
    let mut rig = Rig::new();
    let mut odd = sample(0.5, Thermal::Warm);
    odd.cpu = None;
    rig.feed(1000, odd);
    assert_eq!(rig.card().unwrap().reading, "A little warm");
    let nothing = Sample {
        thermal: Some(Thermal::Cool),
        ..Sample::default()
    };
    rig.feed(1005, nothing);
    assert!(rig.card().is_none(), "nothing worth a card");
}

/// Reads this Mac for real: `cargo test system_reads_this_mac -- --ignored --nocapture`.
#[test]
#[ignore]
fn system_reads_this_mac() {
    let asked = Asked::default();
    for flag in [&asked.top, &asked.disk, &asked.network, &asked.live] {
        flag.store(true, Ordering::Relaxed);
    }
    let mut probe = Probe::new(Arc::new(asked));
    assert!(probe.sample().is_none(), "the first call primes");
    std::thread::sleep(Duration::from_secs(2));
    let sample = probe.sample().expect("a sample");
    println!("{sample:#?}");
    assert!(sample.cpu.is_some() && sample.memory.is_some() && sample.thermal.is_some());
    let mut host = TestHost::new("system");
    let (watcher, tx) = Watcher::fed();
    let mut system = System::with_watcher(watcher, Arc::new(Asked::default()));
    system.start(&mut host);
    tx.send(Stamped::new(0, sample)).unwrap();
    system.poll(&mut host, Instant::now());
    println!("{:#?}", system.cards(&host.tr));
    println!("{}", outline(&system.settings(&host.tr)));
}

#[test]
fn the_glance_is_worth_a_look_after_two_busy_minutes() {
    let mut rig = Rig::new();
    rig.feed(1000, sample(0.12, Thermal::Cool));
    let glance = rig.system.glance(&rig.host.tr).unwrap();
    assert_eq!(
        (glance.icon, glance.priority),
        (Icon::Chip, Priority::Ambient)
    );
    assert_eq!(glance.figure, "12%");
    assert_eq!(glance.words, "Processor: 12% busy");
    rig.feed(1005, sample(0.92, Thermal::Cool));
    assert_eq!(
        rig.system.glance(&rig.host.tr).unwrap().priority,
        Priority::Ambient
    );
    rig.feed(1130, sample(0.92, Thermal::Cool));
    let glance = rig.system.glance(&rig.host.tr).unwrap();
    assert_eq!(glance.priority, Priority::Notice);
    assert!(
        glance
            .words
            .starts_with("Your Mac is working hard, 92% busy"),
        "{}",
        glance.words
    );
}

#[test]
fn ten_busy_minutes_make_one_remark_in_english_and_french() {
    let mut rig = Rig::new();
    for at in (1000..=1700).step_by(5) {
        rig.feed(at, sample(0.95, Thermal::Cool));
    }
    assert_eq!(rig.host.remarks.len(), 1, "once per busy spell");
    assert_eq!(
        rig.host.remarks[0].text,
        "Your Mac has been sprinting for a while. I wobble just watching it: a little break?"
    );
    rig.feed(1705, sample(0.2, Thermal::Cool));
    for at in (1710..=2400).step_by(5) {
        rig.feed(at, sample(0.95, Thermal::Cool));
    }
    assert_eq!(rig.host.remarks.len(), 2, "a new spell");
    let mut french = Rig::with_host(TestHost::new("system").french());
    for at in (1000..=1700).step_by(5) {
        french.feed(at, sample(0.95, Thermal::Cool));
    }
    assert_eq!(
        french.host.remarks[0].text,
        "Ton Mac pique un sprint depuis un moment. J’en tremblote rien qu’à le voir\u{a0}: une \
         petite pause\u{a0}?"
    );
}

#[test]
fn the_card_draws_the_last_minutes_once_there_are_a_few() {
    let mut rig = Rig::new();
    rig.feed(1000, sample(0.2, Thermal::Cool));
    assert_eq!(
        rig.card().unwrap().art.gauge,
        None,
        "one reading draws nothing"
    );
    rig.feed(1005, sample(0.8, Thermal::Cool));
    match rig.card().unwrap().art.gauge {
        Some(crate::module::Gauge::Spark(values)) => {
            assert_eq!(values.len(), 24, "two minutes, every five seconds");
            assert_eq!(values.last().copied(), Some(0.8));
            assert!(values.iter().all(|v| (0.0..=1.0).contains(v)));
        }
        other => panic!("a chart, not {other:?}"),
    }
    // Switched off, the minutes are let go.
    press(&mut rig.system, &mut rig.host, ON, Value::Set(false));
    press(&mut rig.system, &mut rig.host, ON, Value::Set(true));
    rig.feed(1010, sample(0.5, Thermal::Cool));
    assert_eq!(rig.card().unwrap().art.gauge, None);
}

#[test]
fn the_panel_shows_cores_battery_disk_and_network_when_read() {
    let mut rig = Rig::new();
    let mut busy = sample(0.7, Thermal::Warm);
    busy.cores = Some(Cores {
        performance: 0.8,
        efficiency: 0.3,
    });
    busy.disk = Some(Flow {
        one: 2.0e7,
        other: 4.0e6,
    });
    busy.network = Some(Flow {
        one: 1.5e6,
        other: 1.2e5,
    });
    busy.battery = Some(super::read::Power {
        percent: 15,
        charging: false,
        plugged: false,
    });
    rig.feed(1000, busy.clone());
    let panel = rig.panel();
    assert!(
        panel.contains("- Cores = Perf. 80% · eff. 30% [0.80]\n"),
        "{panel}"
    );
    // The battery has its own sheet.
    assert!(!panel.contains("Battery"), "{panel}");
    // The disks and the network beside the memory and the cores, their
    // last minute drawn small.
    assert!(
        panel.contains("- Disk = 24\u{a0}MB/s · Busy (60 readings over, 0 under)\n"),
        "{panel}"
    );
    assert!(
        panel.contains(
            "- Network = ↓ 1.5\u{a0}MB/s  ↑ 120\u{a0}KB/s (60 readings over, 60 under)\n"
        ),
        "{panel}"
    );
    // Each can be turned off, and the probe stops reading it.
    press(&mut rig.system, &mut rig.host, DISK, Value::Set(false));
    press(&mut rig.system, &mut rig.host, NETWORK, Value::Set(false));
    assert!(!rig.asked.disk.load(Ordering::Relaxed));
    assert!(!rig.asked.network.load(Ordering::Relaxed));
    rig.feed(1005, busy);
    let panel = rig.panel();
    assert!(
        !panel.contains("Disk") && !panel.contains("Network"),
        "{panel}"
    );
}

#[test]
fn its_panel_open_it_reads_live_and_back_to_its_pace_once_closed() {
    let mut rig = Rig::new();
    assert!(!rig.asked.live.load(Ordering::Relaxed));
    rig.host.panel_open = true;
    rig.system.poll(&mut rig.host, Instant::now());
    assert!(rig.asked.live.load(Ordering::Relaxed), "a reading a second");
    rig.host.panel_open = false;
    rig.system.poll(&mut rig.host, Instant::now());
    assert!(
        !rig.asked.live.load(Ordering::Relaxed),
        "every five seconds again"
    );
}

#[test]
fn the_made_up_macs_draw_whole_panels() {
    let tr = TestHost::new("system").tr;
    for module in [System::sample(), System::sample_calm()] {
        let panel = module.panel(&tr).expect("a panel");
        let text = panel_outline(&panel);
        assert!(text.contains("Pulse: "), "{text}");
        assert!(
            text.contains("- Disk = ") && text.contains("- Network = "),
            "{text}"
        );
        assert!(!text.contains("Flows: "), "{text}");
        assert!(text.contains("Busiest:"), "{text}");
        assert_eq!(panel.size, crate::module::SheetSize::wide(402.0));
        let card = module.cards(&tr).remove(0);
        assert!(matches!(
            card.art.gauge,
            Some(crate::module::Gauge::Spark(_))
        ));
    }
}

#[test]
fn a_card_placed_big_shows_what_its_panel_reads() {
    let host = TestHost::new("system");
    let blocks = System::sample().card_more(CPU, &host.tr);
    assert!(
        blocks
            .iter()
            .any(|block| matches!(block, crate::module::Block::Meters(_)))
    );
}

#[test]
fn its_readings_are_the_processor_and_the_heat_and_nothing_while_off() {
    use crate::module::watch::Reading;
    let mut host = TestHost::new("system");
    let mut module = System::sample_hot();
    assert_eq!(
        Module::readings(&module),
        [Reading::Cpu { busy: 0.97 }, Reading::Heat { hot: true }]
    );
    let calm = Module::readings(&System::sample_calm());
    assert!(
        matches!(calm[0], Reading::Cpu { busy } if busy < 0.5),
        "{calm:?}"
    );
    assert_eq!(calm[1], Reading::Heat { hot: false });
    press(&mut module, &mut host, ON, Value::Set(false));
    assert_eq!(Module::readings(&module), []);
}
