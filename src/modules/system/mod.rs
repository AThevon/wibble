//! How the Mac is doing, in words: how busy the processor is, how full the
//! memory, how warm the Mac, and which of the user's apps keep it busy.
//! Every few seconds, on its own thread, it reads Mach's counters, two
//! `sysctl`s, `NSProcessInfo` and the processor time of the user's own
//! processes (libproc), each against the sample before. Nothing needs a
//! permission and nothing is run or sent anywhere.
//!
//! One card for the pocket ("cpu"), its last two minutes as a small chart
//! in its corner, which asks for the free place while the Mac is hot or
//! has worked hard for a couple of minutes, and opens into a live
//! monitor: the processor over the last two minutes (each kind of core
//! on a Mac that has two), the memory and its pressure, the heat, the
//! battery if there is one, the busiest apps with their icons, and what
//! the disks and the network carry (each can be turned off). While that
//! panel shows it reads every second; closed, every five seconds, as
//! always. A gentle nudge from the creature when the Mac turns hot (at
//! most every half hour).
//! A glance over the creature's head: how busy the processor is (ambient),
//! worth a look while the card asks for its place. After ten minutes of
//! hard work the creature may say so.

mod probe;
pub(crate) mod read;
mod strings;

#[cfg(test)]
mod tests;

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::sensing::{self, Sampler, Watcher};
use crate::i18n::{Lang, Strings, Tr};
use crate::module::pocket::Tint;
use crate::module::watch::Reading;
use crate::module::{
    Art, Block, Card, Control, ControlKey, Gauge, Gesture, Glance, Host, Icon, Input, Module, Page,
    Panel, Part, Priority, Remark, Section, Shelf, Status, Tile, Tone, Value,
};
use crate::module::{FlatBar, Graph, Meter, Pulse, Share, SheetSize, Trace};
use probe::{Asked, Probe};
use read::{Flow, Load, Power, Pressure, Sample, Thermal};

/// The first reading primes the counters this long after the switch is on;
/// the next one, the first sample, comes `FIRST_GAP` later.
const PRIME_AFTER: Duration = Duration::from_secs(3);
const FIRST_GAP: Duration = Duration::from_secs(2);
/// Then a sample this often: a few hundred cheap system calls each.
const EVERY: Duration = Duration::from_secs(5);
/// While its panel shows, a sample a second.
const LIVE: Duration = Duration::from_secs(1);
/// How many readings are kept for the charts.
const KEPT: usize = 120;
/// The panel's charts: the last minute, a reading a second; the card's,
/// the last two minutes, a reading every five seconds.
const PANEL_POINTS: usize = 60;
/// The sheet's width, in points: the pulse needs the room of two cards.
const SHEET_WIDTH: f64 = 402.0;
const CARD_POINTS: usize = 24;
/// The least top of the disk's and the network's charts, bytes a second:
/// a quiet disk or network stays a flat line.
const DISK_FLOOR: f64 = 2e6;
const NETWORK_FLOOR: f64 = 2e5;
/// Under this, bytes a second, the disk or the network is quiet.
const DISK_QUIET: f64 = 5e5;
const NETWORK_QUIET: f64 = 2e4;
/// Past this the disk is very busy.
const DISK_VERY_BUSY: f64 = 1e8;
/// The processor counts as very busy from this share...
const VERY_BUSY: f32 = 0.80;
/// ...and asks for the pocket's free place once it has been for this long.
const BUSY_FOR: u64 = 120;
/// The creature nudges at most this often about the heat.
const NUDGE_EVERY: u64 = 30 * 60;
/// After this long very busy, the creature may say the Mac is sprinting.
const SPRINT: u64 = 10 * 60;

/// The switch.
const ON: ControlKey = ControlKey::new("on");
/// "Tell me who is using the processor".
const TOP: ControlKey = ControlKey::new("top_apps");
/// "Show what the disks read and write".
const DISK: ControlKey = ControlKey::new("disk");
/// "Show what the network carries".
const NETWORK: ControlKey = ControlKey::new("network");
/// The pocket's card.
const CPU: ControlKey = ControlKey::new("cpu");

/// The system module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct SystemPrefs {
    pub(crate) on: bool,
    /// Name the busiest apps.
    pub(crate) top_apps: bool,
    /// The disks' activity in the panel.
    pub(crate) disk: bool,
    /// The network's traffic in the panel.
    pub(crate) network: bool,
}

impl Default for SystemPrefs {
    fn default() -> Self {
        Self {
            on: true,
            top_apps: true,
            disk: true,
            network: true,
        }
    }
}

/// The last readings, for the charts, oldest first: the newest
/// [`KEPT`], at whatever pace they came (every five seconds, or every
/// second while the panel shows), so each new one moves a chart on by
/// one step.
#[derive(Clone, Debug, Default)]
struct History {
    cpu: VecDeque<f32>,
    disk: VecDeque<Flow>,
    network: VecDeque<Flow>,
}

impl History {
    fn add(&mut self, sample: &Sample) {
        if let Some(cpu) = sample.cpu {
            keep(&mut self.cpu, cpu.clamp(0.0, 1.0));
        }
        if let Some(disk) = sample.disk {
            keep(&mut self.disk, disk);
        }
        if let Some(network) = sample.network {
            keep(&mut self.network, network);
        }
    }

    fn clear(&mut self) {
        *self = History::default();
    }

    /// The processor's last `count` readings.
    fn cpu(&self, count: usize) -> Vec<f32> {
        let values: Vec<f32> = self.cpu.iter().copied().collect();
        read::steady(read::last(&values, count), 200.0)
    }

    /// One way of a flow's last `count` readings, as a share of `top`.
    fn flow(flows: &VecDeque<Flow>, count: usize, top: f64, way: fn(Flow) -> f64) -> Vec<f32> {
        let values: Vec<f32> = flows.iter().map(|flow| (way(*flow) / top) as f32).collect();
        read::steady(read::last(&values, count), 200.0)
    }

    /// The top of a flow's chart: its highest of the last `count`, with a
    /// little room, at least `floor`.
    fn top(flows: &VecDeque<Flow>, count: usize, floor: f64, way: fn(Flow) -> f64) -> f64 {
        let most = flows
            .iter()
            .rev()
            .take(count)
            .map(|flow| way(*flow))
            .fold(0.0, f64::max);
        read::chart_top(most, floor)
    }
}

/// Adds `value` to `kept`, letting the oldest go past [`KEPT`].
fn keep<T>(kept: &mut VecDeque<T>, value: T) {
    kept.push_back(value);
    while kept.len() > KEPT {
        kept.pop_front();
    }
}

pub struct System {
    prefs: SystemPrefs,
    watcher: Watcher<Sample>,
    /// What the probe reads besides, shared with its thread.
    asked: Arc<Asked>,
    history: History,
    /// Its panel was open at the last poll.
    live: bool,
    /// The last sample, and when it was taken.
    sample: Option<(Sample, u64)>,
    /// Since when the processor has been very busy.
    busy_since: Option<u64>,
    /// When the creature last nudged about the heat.
    nudged_at: Option<u64>,
    /// The sprint was remarked on during this busy spell.
    sprint_told: bool,
    /// What the core was last told, to say only what changed.
    /// The cards and the panel they open, as the core last asked.
    shown_cards: (Vec<Card>, Option<Panel>),
    shown_settings: Vec<Section>,
    shown_glance: Option<Glance>,
}

impl System {
    /// The module; nothing is read before `poll` finds its switch on.
    pub fn new() -> Self {
        let asked = Arc::new(Asked::default());
        let shared = Arc::clone(&asked);
        let watcher = Watcher::new(move || {
            let asked = Arc::clone(&shared);
            sensing::may_watch().then(|| {
                let mut probe: Option<Probe> = None;
                Sampler::spawn("system", PRIME_AFTER, move || {
                    let probe = probe.get_or_insert_with(|| Probe::new(Arc::clone(&asked)));
                    let pace = if asked.live.load(Ordering::Relaxed) {
                        LIVE
                    } else {
                        EVERY
                    };
                    match probe.sample() {
                        Some(sample) => (Some(sample), pace),
                        None => (None, FIRST_GAP.min(pace)),
                    }
                })
            })
        });
        Self::with_watcher(watcher, asked)
    }

    fn with_watcher(watcher: Watcher<Sample>, asked: Arc<Asked>) -> Self {
        let module = Self {
            prefs: SystemPrefs::default(),
            watcher,
            asked,
            history: History::default(),
            live: false,
            sample: None,
            busy_since: None,
            nudged_at: None,
            sprint_told: false,
            shown_cards: (Vec::new(), None),
            shown_settings: Vec::new(),
            shown_glance: None,
        };
        module.tell_probe();
        module
    }

    /// Tells the probe's thread what the settings ask it to read.
    fn tell_probe(&self) {
        let asked = &self.asked;
        asked.top.store(self.prefs.top_apps, Ordering::Relaxed);
        asked.disk.store(self.prefs.disk, Ordering::Relaxed);
        asked.network.store(self.prefs.network, Ordering::Relaxed);
    }

    fn read(&mut self, sample: Sample, at: u64, host: &mut dyn Host) {
        self.history.add(&sample);
        let was_hot = self.thermal().is_some_and(Thermal::is_hot);
        let hot = sample.thermal.is_some_and(Thermal::is_hot);
        if sample.cpu.is_some_and(|cpu| cpu >= VERY_BUSY) {
            let since = *self.busy_since.get_or_insert(at);
            if at.saturating_sub(since) >= SPRINT && !self.sprint_told {
                self.sprint_told = true;
                let text = host.tr().get("system.remark_sprint").to_string();
                host.remark(Remark::new(text));
            }
        } else {
            self.busy_since = None;
            self.sprint_told = false;
        }
        let rested = self
            .nudged_at
            .is_none_or(|last| at.saturating_sub(last) >= NUDGE_EVERY);
        if hot && !was_hot && rested {
            self.nudged_at = Some(at);
            host.gesture(Gesture::Nudge);
        }
        self.sample = Some((sample, at));
    }

    fn thermal(&self) -> Option<Thermal> {
        self.sample.as_ref().and_then(|(s, _)| s.thermal)
    }

    /// Tells the core what changed since it last asked.
    fn refresh(&mut self, host: &mut dyn Host) {
        let cards = (self.cards(host.tr()), self.panel(host.tr()));
        if cards != self.shown_cards {
            self.shown_cards = cards;
            host.changed(Part::Cards);
        }
        let settings = self.settings(host.tr());
        if settings != self.shown_settings {
            self.shown_settings = settings;
            host.changed(Part::Settings);
        }
        let glance = self.glance(host.tr());
        if glance != self.shown_glance {
            self.shown_glance = glance;
            host.changed(Part::Glance);
        }
    }

    /// 0, or how much the card wants the pocket's free place.
    fn urgency(&self) -> u8 {
        let Some((_, at)) = &self.sample else {
            return 0;
        };
        if self.thermal().is_some_and(Thermal::is_hot) {
            2
        } else if self
            .busy_since
            .is_some_and(|since| at.saturating_sub(since) >= BUSY_FOR)
        {
            1
        } else {
            0
        }
    }

    fn save(&self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        match saved {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the system settings were not saved: {why}");
                let text = host.tr().with("system.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
    }

    /// The panel's blocks, a live monitor: the processor over the last
    /// minutes (and each kind of core), the memory, the heat and the
    /// battery as gauges, the busiest apps, then the disks and the
    /// network as charts. Words first, then figures.
    fn readings(&self, sample: &Sample, tr: &Tr) -> Vec<Block> {
        let mut blocks = Vec::new();
        if let Some(cpu) = sample.cpu {
            let words = load_word(read::load(cpu), tr);
            let figure = percent(cpu, tr);
            blocks.push(Block::Graph(Graph {
                label: tr.get("system.fact_cpu").to_string(),
                words: words.to_string(),
                spoken: spoken(tr, "system.fact_cpu", words, &figure),
                figure,
                values: self.history.cpu(PANEL_POINTS),
                line: Vec::new(),
                every: LIVE.as_secs_f32(),
                tint: Tint::Accent,
                icon: Some(Icon::Chip),
            }));
        }
        if let Some(cores) = sample.cores {
            let meter = |key: &'static str, share: f32, tint: Tint| Meter {
                label: tr.get(key).to_string(),
                words: load_word(read::load(share), tr).to_string(),
                figure: percent(share, tr),
                fill: share,
                steps: 0,
                tint,
                icon: Some(Icon::Chip),
            };
            // One palette for every gauge: the accent at rest, `loop` (a
            // warm attention colour on gauges) only for strain.
            blocks.push(Block::Meters(vec![
                meter("system.cores_performance", cores.performance, Tint::Accent),
                meter("system.cores_efficiency", cores.efficiency, Tint::Accent),
            ]));
        }
        let mut meters = Vec::new();
        if let Some(memory) = sample.memory {
            meters.push(memory_meter(memory, tr));
        }
        if let Some(thermal) = sample.thermal {
            meters.push(heat_meter(thermal, tr));
        }
        if let Some(power) = sample.battery {
            meters.push(battery_meter(power, tr));
        }
        if !meters.is_empty() {
            blocks.push(Block::Meters(meters));
        }
        if let Some(thermal) = sample.thermal.filter(|t| t.is_hot()) {
            let key = match thermal {
                Thermal::VeryHot => "system.say_very_hot",
                _ => "system.say_hot",
            };
            blocks.push(Block::Say(tr.get(key).to_string()));
        }
        if self.prefs.top_apps {
            blocks.push(Block::Label(tr.get("system.panel_top").to_string()));
            if sample.top.is_empty() {
                blocks.push(Block::Empty(tr.get("system.say_nobody").to_string()));
            } else {
                let shares = sample
                    .top
                    .iter()
                    .map(|app| Share {
                        title: app.name.clone(),
                        figure: percent(app.share, tr),
                        fill: app.share,
                        app: app.bundle.clone(),
                    })
                    .collect();
                blocks.push(Block::Shares(shares));
            }
        }
        if self.prefs.disk
            && let Some(disk) = sample.disk
        {
            blocks.push(Block::Graph(self.disk_graph(disk, tr)));
        }
        if self.prefs.network
            && let Some(network) = sample.network
        {
            blocks.push(Block::Graph(self.network_graph(network, tr)));
        }
        blocks
    }

    /// The sheet: the processor's pulse, the memory and the cores as two
    /// flat bars, the disks and the network beside them when asked, each
    /// its last minute drawn small, a word when it runs hot, then the apps
    /// that keep it busiest.
    fn pulse(&self, sample: &Sample, tr: &Tr) -> Vec<Block> {
        let mut blocks = Vec::new();
        if let Some(cpu) = sample.cpu {
            let words = load_word(read::load(cpu), tr);
            let figure = percent(cpu, tr);
            blocks.push(Block::Pulse(Pulse {
                spoken: spoken(tr, "system.fact_cpu", words, &figure),
                figure,
                words: words.to_string(),
                caption: tr.get("system.pulse_caption").to_string(),
                values: self.history.cpu(PANEL_POINTS),
                every: LIVE.as_secs_f32(),
                tint: Tint::Accent,
            }));
        }
        let mut bars = Vec::new();
        if let Some(memory) = sample.memory {
            let meter = memory_meter(memory, tr);
            bars.push(FlatBar {
                label: meter.label,
                fill: meter.fill,
                caption: meter.figure,
                tint: meter.tint,
                trace: None,
            });
        }
        if let Some(cores) = sample.cores {
            bars.push(FlatBar {
                label: tr.get("system.fact_cores").to_string(),
                fill: cores.performance,
                caption: tr.with(
                    "system.cores_both",
                    &[
                        ("fast", &percent(cores.performance, tr)),
                        ("efficient", &percent(cores.efficiency, tr)),
                    ],
                ),
                tint: Tint::Accent,
                trace: None,
            });
        }
        if self.prefs.disk
            && let Some(disk) = sample.disk
        {
            // What the disks read and write, their last minute small.
            let graph = self.disk_graph(disk, tr);
            bars.push(FlatBar {
                label: graph.label,
                fill: 0.0,
                caption: tr.with(
                    "system.flow_caption",
                    &[("figure", &graph.figure), ("words", &graph.words)],
                ),
                tint: graph.tint,
                trace: Some(Trace {
                    above: graph.values,
                    below: Vec::new(),
                    spoken: graph.spoken,
                }),
            });
        }
        if self.prefs.network
            && let Some(network) = sample.network
        {
            // What comes down over the line, what goes up under it.
            let graph = self.network_graph(network, tr);
            bars.push(FlatBar {
                label: graph.label,
                fill: 0.0,
                caption: graph.figure,
                tint: graph.tint,
                trace: Some(Trace {
                    above: soften(&graph.values),
                    below: soften(&graph.line),
                    spoken: graph.spoken,
                }),
            });
        }
        if !bars.is_empty() {
            blocks.push(Block::Bars(bars));
        }
        if let Some(thermal) = sample.thermal.filter(|t| t.is_hot()) {
            let key = match thermal {
                Thermal::VeryHot => "system.say_very_hot",
                _ => "system.say_hot",
            };
            blocks.push(Block::Say(tr.get(key).to_string()));
        }
        if self.prefs.top_apps {
            blocks.push(Block::Label(tr.get("system.pulse_top").to_string()));
            if sample.top.is_empty() {
                blocks.push(Block::Empty(tr.get("system.say_nobody").to_string()));
            } else {
                let shares = sample
                    .top
                    .iter()
                    .map(|app| Share {
                        title: app.name.clone(),
                        figure: percent(app.share, tr),
                        fill: app.share,
                        app: app.bundle.clone(),
                    })
                    .collect();
                blocks.push(Block::Busiest(shares));
            }
        }
        blocks
    }

    /// What the disks read and write: their total over the last minutes.
    fn disk_graph(&self, disk: Flow, tr: &Tr) -> Graph {
        let total = disk.total();
        let words = tr.get(if total < DISK_QUIET {
            "system.flow_quiet"
        } else if total < DISK_VERY_BUSY {
            "system.flow_busy"
        } else {
            "system.flow_very_busy"
        });
        let figure = rate(total, tr);
        let top = History::top(&self.history.disk, PANEL_POINTS, DISK_FLOOR, Flow::total);
        let detail = tr.with(
            "system.disk_spoken",
            &[
                ("read", &rate(disk.one, tr)),
                ("written", &rate(disk.other, tr)),
            ],
        );
        Graph {
            label: tr.get("system.fact_disk").to_string(),
            words: words.to_string(),
            spoken: format!(
                "{}, {detail}",
                spoken(tr, "system.fact_disk", words, &figure)
            ),
            figure,
            values: History::flow(&self.history.disk, PANEL_POINTS, top, Flow::total),
            line: Vec::new(),
            every: LIVE.as_secs_f32(),
            tint: Tint::Accent,
            icon: Some(Icon::Disk),
        }
    }

    /// What comes down (the area) and goes up (the line) the network.
    fn network_graph(&self, network: Flow, tr: &Tr) -> Graph {
        let (down, up) = (network.one, network.other);
        let words = tr.get(if down + up < NETWORK_QUIET {
            "system.flow_quiet"
        } else if down > 2.0 * up {
            "system.flow_down"
        } else if up > 2.0 * down {
            "system.flow_up"
        } else {
            "system.flow_both"
        });
        let figure = tr.with(
            "system.network_figure",
            &[("down", &rate(down, tr)), ("up", &rate(up, tr))],
        );
        let way_down = |flow: Flow| flow.one;
        let way_up = |flow: Flow| flow.other;
        let top = History::top(&self.history.network, PANEL_POINTS, NETWORK_FLOOR, |f| {
            f.one.max(f.other)
        });
        let detail = tr.with(
            "system.network_spoken",
            &[("down", &rate(down, tr)), ("up", &rate(up, tr))],
        );
        Graph {
            label: tr.get("system.fact_network").to_string(),
            words: words.to_string(),
            spoken: format!("{}, {detail}", tr.get("system.fact_network")),
            figure,
            values: History::flow(&self.history.network, PANEL_POINTS, top, way_down),
            line: History::flow(&self.history.network, PANEL_POINTS, top, way_up),
            every: LIVE.as_secs_f32(),
            tint: Tint::Accent,
            icon: Some(Icon::Globe),
        }
    }

    /// A module showing a made-up Mac at work (busy and climbing, memory
    /// filling, a little warm, three busy apps, one of them without an
    /// icon, the disk and the network busy), with two minutes of
    /// readings behind it, for the window snapshots: it reads nothing of
    /// this Mac.
    #[doc(hidden)]
    pub fn sample() -> Self {
        Self::made_up(true)
    }

    /// The same Mac at rest: a quiet processor, plenty of memory, cool,
    /// two apps barely awake, a quiet disk and network.
    #[doc(hidden)]
    pub fn sample_calm() -> Self {
        Self::made_up(false)
    }

    /// A Mac with no battery working as hard as it can: every core flat
    /// out, very hot, its memory full, an app with a long name and none
    /// of its own icon.
    #[doc(hidden)]
    pub fn sample_hot() -> Self {
        const GB: u64 = 1 << 30;
        let mut module = Self::made_up(true);
        for _ in 0..40 {
            keep(&mut module.history.cpu, 0.97);
        }
        if let Some((sample, _)) = &mut module.sample {
            sample.cpu = Some(0.97);
            sample.thermal = Some(Thermal::VeryHot);
            sample.memory = Some(read::Memory {
                used: GB * 155 / 10,
                total: 16 * GB,
                pressure: Some(Pressure::Critical),
            });
            sample.cores = Some(read::Cores {
                performance: 1.0,
                efficiency: 0.93,
            });
            sample.battery = None;
            sample.top = vec![
                read::AppLoad {
                    name: "Microsoft Teams (work or school) Helper".to_string(),
                    share: 0.58,
                    bundle: None,
                },
                read::AppLoad {
                    name: "Terminal".to_string(),
                    share: 0.31,
                    bundle: Some("/System/Applications/Utilities/Terminal.app".to_string()),
                },
            ];
        }
        module.busy_since = Some(0);
        module
    }

    fn made_up(busy: bool) -> Self {
        const GB: u64 = 1 << 30;
        let mut module = Self::with_watcher(Watcher::new(|| None), Arc::new(Asked::default()));
        let app = |name: &str, share, bundle: Option<&str>| read::AppLoad {
            name: name.to_string(),
            share,
            bundle: bundle.map(str::to_string),
        };
        // Two minutes and a half, a reading a second: smooth waves, no dice.
        let wave = |t: f64, a: f64, b: f64| ((t / a).sin() * 0.5 + (t / b).cos() * 0.3) as f32;
        let mut last = Sample::default();
        for i in 0..=150 {
            let t = f64::from(i);
            let cpu = if busy {
                (0.30 + 0.32 * (t / 150.0) as f32 + 0.12 * wave(t, 7.0, 3.1)).clamp(0.05, 0.98)
            } else {
                (0.07 + 0.04 * wave(t, 9.0, 4.3)).clamp(0.01, 0.2)
            };
            let flow = |base: f64, swing: f64, a: f64| {
                (base * (1.0 + swing * f64::from(wave(t, a, a / 2.3)))).max(0.0)
            };
            let disk = if busy {
                Flow {
                    one: flow(2.4e7, 1.4, 6.0),
                    other: flow(6e6, 1.2, 11.0),
                }
            } else {
                Flow {
                    one: flow(1.2e5, 1.0, 8.0),
                    other: flow(6e4, 1.0, 13.0),
                }
            };
            let network = if busy {
                Flow {
                    one: flow(1.6e6, 1.3, 5.0),
                    other: flow(1.4e5, 1.5, 9.0),
                }
            } else {
                Flow {
                    one: flow(9e3, 1.0, 10.0),
                    other: flow(3e3, 1.0, 7.0),
                }
            };
            last = Sample {
                cpu: Some(cpu),
                disk: Some(disk),
                network: Some(network),
                ..Sample::default()
            };
            module.history.add(&last);
        }
        let sample = if busy {
            Sample {
                memory: Some(read::Memory {
                    used: GB * 112 / 10,
                    total: 16 * GB,
                    pressure: Some(Pressure::Warn),
                }),
                thermal: Some(Thermal::Warm),
                top: vec![
                    app("Safari", 0.31, Some("/Applications/Safari.app")),
                    app(
                        "Terminal",
                        0.22,
                        Some("/System/Applications/Utilities/Terminal.app"),
                    ),
                    app("node", 0.09, None),
                ],
                cores: Some(read::Cores {
                    performance: 0.74,
                    efficiency: 0.41,
                }),
                battery: Some(Power {
                    percent: 64,
                    charging: false,
                    plugged: false,
                }),
                ..last
            }
        } else {
            Sample {
                memory: Some(read::Memory {
                    used: GB * 61 / 10,
                    total: 16 * GB,
                    pressure: Some(Pressure::Normal),
                }),
                thermal: Some(Thermal::Cool),
                top: vec![
                    app("Music", 0.02, Some("/System/Applications/Music.app")),
                    app("Mail", 0.01, Some("/System/Applications/Mail.app")),
                ],
                cores: Some(read::Cores {
                    performance: 0.04,
                    efficiency: 0.12,
                }),
                battery: Some(Power {
                    percent: 100,
                    charging: false,
                    plugged: true,
                }),
                ..last
            }
        };
        module.sample = Some((sample, sensing::now_secs()));
        module
    }
}

impl Default for System {
    fn default() -> Self {
        Self::new()
    }
}

/// "42%", "42 %".
fn percent(share: f32, tr: &Tr) -> String {
    tr.with(
        "system.percent",
        &[("n", &read::percent(share).to_string())],
    )
}

/// A flow's readings (shares of their top) on the sheet's log scale.
fn soften(values: &[f32]) -> Vec<f32> {
    values
        .iter()
        .map(|v| crate::module::Flows::soften(f64::from(*v)))
        .collect()
}

/// "1.2 MB/s", "1,2 Mo/s".
fn rate(bytes: f64, tr: &Tr) -> String {
    let (figure, unit) = crate::modules::network::read::rate(bytes, tr.lang() == Lang::Fr);
    let key = match unit {
        crate::modules::network::read::Unit::Kb => "system.kbs",
        crate::modules::network::read::Unit::Mb => "system.mbs",
        crate::modules::network::read::Unit::Gb => "system.gbs",
    };
    tr.with(key, &[("n", &figure)])
}

/// What VoiceOver reads for a reading: "Processor: busy, 62%".
fn spoken(tr: &Tr, label: &'static str, words: &str, figure: &str) -> String {
    tr.with(
        "system.spoken",
        &[
            ("label", tr.get(label)),
            ("words", words),
            ("figure", figure),
        ],
    )
}

/// The memory as a gauge: how much room is left in words (as macOS
/// judges its pressure, else by what is used), then the figures.
fn memory_meter(memory: read::Memory, tr: &Tr) -> Meter {
    let comma = tr.lang() == Lang::Fr;
    let share = if memory.total == 0 {
        0.0
    } else {
        memory.used as f32 / memory.total as f32
    };
    let room = memory.pressure.unwrap_or(if share < 0.75 {
        Pressure::Normal
    } else if share < 0.92 {
        Pressure::Warn
    } else {
        Pressure::Critical
    });
    let (words, tint) = match room {
        Pressure::Normal => ("system.mem_plenty", Tint::Accent),
        Pressure::Warn => ("system.mem_filling", Tint::Accent),
        Pressure::Critical => ("system.mem_full", Tint::Loop),
    };
    Meter {
        label: tr.get("system.fact_memory").to_string(),
        words: tr.get(words).to_string(),
        figure: tr.with(
            "system.mem_figure",
            &[
                ("used", &read::gigabytes(memory.used, comma)),
                (
                    "total",
                    &tr.with("system.gb", &[("n", &read::gigabytes(memory.total, comma))]),
                ),
            ],
        ),
        fill: share,
        steps: 0,
        tint,
        icon: Some(Icon::Memory),
    }
}

/// The heat in four steps: cool, warm, hot, very hot.
fn heat_meter(thermal: Thermal, tr: &Tr) -> Meter {
    let (step, tint) = match thermal {
        Thermal::Cool => (1.0, Tint::Accent),
        Thermal::Warm => (2.0, Tint::Accent),
        Thermal::Hot => (3.0, Tint::Loop),
        Thermal::VeryHot => (4.0, Tint::Loop),
    };
    Meter {
        label: tr.get("system.fact_heat").to_string(),
        words: heat_word(thermal, tr)
            .unwrap_or(tr.get("system.word_cool"))
            .to_string(),
        figure: String::new(),
        fill: step / 4.0,
        steps: 4,
        tint,
        icon: Some(Icon::Thermo),
    }
}

/// The battery: whether it charges, then how full.
fn battery_meter(power: Power, tr: &Tr) -> Meter {
    let words = if power.charging {
        "system.battery_charging"
    } else if power.plugged {
        "system.battery_plugged"
    } else {
        "system.battery_on"
    };
    let icon = if power.percent < 20 {
        Icon::BatteryLow
    } else if power.percent >= 80 {
        Icon::BatteryFull
    } else {
        Icon::Battery
    };
    Meter {
        label: tr.get("system.fact_battery").to_string(),
        words: tr.get(words).to_string(),
        figure: tr.with("system.percent", &[("n", &power.percent.to_string())]),
        fill: f32::from(power.percent) / 100.0,
        steps: 0,
        tint: if power.percent < 20 {
            Tint::Loop
        } else {
            Tint::Accent
        },
        icon: Some(icon),
    }
}

fn load_word(load: Load, tr: &Tr) -> &'static str {
    tr.get(match load {
        Load::Resting => "system.word_resting",
        Load::Light => "system.word_light",
        Load::Busy => "system.word_busy",
        Load::Hard => "system.word_hard",
    })
}

/// The card's word for the warmth, when it is worth saying.
fn heat_word(thermal: Thermal, tr: &Tr) -> Option<&'static str> {
    let key = match thermal {
        Thermal::Cool => return None,
        Thermal::Warm => "system.word_warm",
        Thermal::Hot => "system.word_hot",
        Thermal::VeryHot => "system.word_very_hot",
    };
    Some(tr.get(key))
}

impl Module for System {
    fn id(&self) -> &'static str {
        "system"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("system.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<SystemPrefs>();
        self.prefs = prefs;
        self.tell_probe();
        if let Some(why) = why {
            let text = host.tr().with("system.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
        self.shown_cards = (self.cards(host.tr()), self.panel(host.tr()));
        self.shown_settings = self.settings(host.tr());
    }

    fn poll(&mut self, host: &mut dyn Host, _now: Instant) {
        // Its panel just opened: a sample now, then one a second; closed:
        // back to its usual pace.
        let live = host.panel_open();
        if live != self.live {
            self.live = live;
            self.asked.live.store(live, Ordering::Relaxed);
            if live {
                self.watcher.wake();
            }
        }
        let readings = self.watcher.readings(self.prefs.on);
        if readings.is_empty() {
            return;
        }
        for reading in readings {
            self.read(reading.value, reading.at, host);
        }
        self.refresh(host);
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        match (input.key, input.value) {
            (ON, Value::Set(on)) => {
                self.prefs.on = on;
                if !on {
                    self.sample = None;
                    self.busy_since = None;
                    self.history.clear();
                }
            }
            (TOP, Value::Set(on)) => {
                self.prefs.top_apps = on;
                if let Some((sample, _)) = &mut self.sample {
                    sample.top.clear();
                }
            }
            (DISK, Value::Set(on)) => {
                self.prefs.disk = on;
                if !on {
                    self.history.disk.clear();
                }
            }
            (NETWORK, Value::Set(on)) => {
                self.prefs.network = on;
                if !on {
                    self.history.network.clear();
                }
            }
            _ => return,
        }
        self.tell_probe();
        self.save(host);
        self.refresh(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut controls = vec![Control::Switch {
            key: ON,
            title: tr.get("system.on").to_string(),
            on: self.prefs.on,
            about: Some(tr.get("system.on_about").to_string()),
        }];
        if self.prefs.on {
            controls.push(Control::Switch {
                key: TOP,
                title: tr.get("system.top").to_string(),
                on: self.prefs.top_apps,
                about: Some(tr.get("system.top_about").to_string()),
            });
            controls.push(Control::Switch {
                key: DISK,
                title: tr.get("system.disk").to_string(),
                on: self.prefs.disk,
                about: Some(tr.get("system.disk_about").to_string()),
            });
            controls.push(Control::Switch {
                key: NETWORK,
                title: tr.get("system.network").to_string(),
                on: self.prefs.network,
                about: Some(tr.get("system.network_about").to_string()),
            });
        }
        controls.push(Control::card_link(tr));
        let tile = Tile {
            icon: Icon::Chip,
            shelf: Shelf::Mac,
            status: Status::of(self.prefs.on, true),
            permission: None,
        };
        vec![
            Section::new(Page::Services, tr.get("system.title"), controls)
                .with_main(ON)
                .with_tile(tile),
        ]
    }

    fn readings(&self) -> Vec<Reading> {
        let Some((sample, _)) = self.sample.as_ref().filter(|_| self.prefs.on) else {
            return Vec::new();
        };
        let busy = sample.cpu.map(|busy| Reading::Cpu { busy });
        let heat = sample.thermal.map(|thermal| Reading::Heat {
            hot: thermal.is_hot(),
        });
        busy.into_iter().chain(heat).collect()
    }

    fn glance(&self, tr: &Tr) -> Option<Glance> {
        if !self.prefs.on {
            return None;
        }
        let (sample, _) = self.sample.as_ref()?;
        let cpu = sample.cpu?;
        let busy = percent(cpu, tr);
        let warm = sample.thermal.is_some_and(|t| t != Thermal::Cool);
        let app = self
            .prefs
            .top_apps
            .then(|| sample.top.first().map(|app| app.name.as_str()))
            .flatten();
        let worth = self.urgency() > 0;
        let words = match (worth, warm, app) {
            (true, true, _) => tr.with("system.glance_warm", &[("cpu", &busy)]),
            (true, false, Some(app)) => {
                tr.with("system.glance_busy_app", &[("cpu", &busy), ("app", app)])
            }
            (true, false, None) => tr.with("system.glance_busy", &[("cpu", &busy)]),
            (false, _, _) => tr.with("system.glance_calm", &[("cpu", &busy)]),
        };
        Some(Glance {
            key: CPU,
            icon: Icon::Chip,
            figure: busy,
            words,
            priority: if worth {
                Priority::Notice
            } else {
                Priority::Ambient
            },
            fresh: false,
            stage: 0,
        })
    }

    /// A card placed big: what its panel reads (the processor and the
    /// memory as gauges, what keeps it busy...), what fits.
    fn card_more(&self, _key: ControlKey, tr: &Tr) -> Vec<Block> {
        match self.sample.as_ref().filter(|_| self.prefs.on) {
            Some((sample, _)) => self.readings(sample, tr),
            None => Vec::new(),
        }
    }

    fn panel(&self, tr: &Tr) -> Option<Panel> {
        let (sample, _) = self.sample.as_ref().filter(|_| self.prefs.on)?;
        Some(Panel {
            size: SheetSize::wide(SHEET_WIDTH),
            title: tr.get("system.title").to_string(),
            blocks: self.pulse(sample, tr),
            per_card: Vec::new(),
        })
    }

    fn catalogue(&self, tr: &Tr) -> Vec<crate::module::CardInfo> {
        vec![crate::module::CardInfo {
            key: CPU,
            title: tr.get("system.title").to_string(),
            about: tr.get("system.card_about").to_string(),
            size: crate::module::pocket::Size::ONE,
        }]
    }

    fn cards(&self, tr: &Tr) -> Vec<Card> {
        if !self.prefs.on {
            return Vec::new();
        }
        let Some((sample, _)) = &self.sample else {
            return Vec::new();
        };
        let heat = sample.thermal.and_then(|t| heat_word(t, tr));
        let words = heat.or(sample.cpu.map(|cpu| load_word(read::load(cpu), tr)));
        let Some(words) = words else {
            return Vec::new();
        };
        let reading = match sample.cpu {
            Some(cpu) => tr.with(
                "system.reading",
                &[("words", words), ("cpu", &percent(cpu, tr))],
            ),
            None => words.to_string(),
        };
        let detail = self.prefs.top_apps.then(|| match sample.top.first() {
            Some(app) => tr.with("system.busiest", &[("app", &app.name)]),
            None => tr.get("system.napping").to_string(),
        });
        let urgency = self.urgency();
        // The last two minutes in its corner, once there are a few.
        let spark = read::steady(self.history.cpu(CARD_POINTS), 50.0);
        let art = Art {
            icon: None,
            gauge: (self.history.cpu.len() >= 2).then_some(Gauge::Spark(spark)),
        };
        vec![Card {
            art,
            key: CPU,
            title: tr.get("system.title").to_string(),
            reading,
            detail,
            tone: if urgency > 0 {
                Tone::Notice
            } else {
                Tone::Calm
            },
            urgency,
            actions: Vec::new(),
        }]
    }
}
