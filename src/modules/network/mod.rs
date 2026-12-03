//! Whether the Mac is online, and how fast data comes and goes. Every two
//! seconds, on its own thread, it asks SystemConfiguration whether the
//! internet can be reached (from the routes it knows: nothing is sent) and
//! reads the Wi-Fi and Ethernet byte counters. No network request, no
//! network name, no permission.
//!
//! One card for the pocket ("network"): "Online" with the rates, or
//! "Offline" as a notice that asks for the free place. The creature is
//! surprised when the connection drops and delighted when it comes back
//! after more than a minute away, unless the user turns that off. Over its
//! head, a glance while the Mac is offline (worth a look), and it may say
//! so when the connection comes back after a minute away.

pub(crate) mod probe;
pub(crate) mod read;
mod strings;

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::sensing::{self, Debounce, Sampler, Watcher};
use crate::i18n::{Lang, Strings, Tr};
use crate::module::pocket::Tint;
use crate::module::watch::Reading;
use crate::module::{
    Art, Block, Card, Control, ControlKey, Fact, Gauge, Gesture, Glance, Graph, Host, Icon, Input,
    Module, Page, Part, Priority, Remark, Section, Shelf, Status, Tile, Tone, Value,
};
use crate::module::{Flows, Panel, SheetSize};
use read::{Rates, Sample, Unit};

/// The first reading comes this long after the switch is on (it primes
/// the counters)...
const FIRST: Duration = Duration::from_secs(1);
/// ...then one this often: a few system calls each.
const EVERY: Duration = Duration::from_secs(2);
/// The card's chart: this many readings (a minute), against at least
/// this many bytes a second.
const LATELY: usize = 30;
const CHART_FLOOR: f64 = 2e5;
/// A change of online or offline counts once it has held this many
/// seconds, so a Wi-Fi hopping between access points says nothing.
const HOLD: u64 = 3;
/// Back online after this many seconds offline, the creature is delighted.
const BACK_AFTER: u64 = 60;
/// The sheet's width, in points.
const SHEET_WIDTH: f64 = 402.0;
/// How much an offline card wants the pocket's free place.
const OFFLINE_URGENCY: u8 = 2;

/// The switch.
const ON: ControlKey = ControlKey::new("on");
/// "React when the connection drops".
const REACT: ControlKey = ControlKey::new("react");
/// The pocket's card.
const CARD: ControlKey = ControlKey::new("network");

/// The network module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct NetworkPrefs {
    pub(crate) on: bool,
    /// Surprised when it drops, delighted when it is back.
    pub(crate) react: bool,
}

impl Default for NetworkPrefs {
    fn default() -> Self {
        Self {
            on: false,
            react: true,
        }
    }
}

pub struct Network {
    prefs: NetworkPrefs,
    watcher: Watcher<Sample>,
    /// Online or offline as shown, `None` before the first reading.
    online: Debounce<Option<bool>>,
    /// When it went offline, while it is.
    offline_since: Option<u64>,
    /// The last rates, while online.
    rates: Option<Rates>,
    /// What came down lately, bytes a second, oldest first: the card's
    /// small chart.
    lately: std::collections::VecDeque<f64>,
    /// What went up lately, the same way: the sheet's other half.
    lately_up: std::collections::VecDeque<f64>,
    /// What the core was last told, to say only what changed.
    shown_cards: Vec<Card>,
    shown_settings: Vec<Section>,
    shown_glance: Option<Glance>,
}

impl Network {
    /// The module; nothing is read before `poll` finds its switch on.
    pub fn new() -> Self {
        let watcher = Watcher::new(|| {
            sensing::may_watch().then(|| {
                let mut probe: Option<probe::Probe> = None;
                Sampler::every("network", FIRST, EVERY, move || {
                    Some(probe.get_or_insert_with(probe::Probe::new).sample())
                })
            })
        });
        Self::with_watcher(watcher)
    }

    fn with_watcher(watcher: Watcher<Sample>) -> Self {
        Self {
            prefs: NetworkPrefs::default(),
            watcher,
            online: Debounce::new(None),
            offline_since: None,
            rates: None,
            lately: std::collections::VecDeque::new(),
            lately_up: std::collections::VecDeque::new(),
            shown_cards: Vec::new(),
            shown_settings: Vec::new(),
            shown_glance: None,
        }
    }

    fn read(&mut self, sample: Sample, at: u64, host: &mut dyn Host) {
        let value = Some(sample.online);
        let changed = if self.online.shown().is_none() {
            // The first reading is how things are, not a change.
            self.online.reset(value);
            if !sample.online {
                self.offline_since = Some(at);
            }
            None
        } else {
            self.online.settle(value, at, HOLD)
        };
        match changed {
            Some(Some(false)) => {
                self.offline_since = Some(at);
                if self.prefs.react {
                    host.gesture(Gesture::Surprised);
                }
            }
            Some(Some(true)) => {
                let away = self
                    .offline_since
                    .take()
                    .map(|since| at.saturating_sub(since));
                let long = away.is_some_and(|away| away > BACK_AFTER);
                if self.prefs.react && long {
                    host.gesture(Gesture::Delighted);
                }
                if long {
                    let text = host.tr().get("network.remark_back").to_string();
                    host.remark(Remark::new(text));
                }
            }
            _ => {}
        }
        self.rates = match self.online.shown() {
            Some(true) if sample.online => sample.rates,
            _ => None,
        };
        match self.rates {
            Some(rates) => {
                self.lately.push_back(rates.down.max(0.0));
                self.lately_up.push_back(rates.up.max(0.0));
                for lately in [&mut self.lately, &mut self.lately_up] {
                    while lately.len() > LATELY {
                        lately.pop_front();
                    }
                }
            }
            None => {
                self.lately.clear();
                self.lately_up.clear();
            }
        }
    }

    /// What came down lately as a small chart, against the most of it
    /// (and never less than a quiet line's worth), once there are two.
    fn chart(&self) -> Option<Gauge> {
        if self.lately.len() < 2 {
            return None;
        }
        let top = self.lately.iter().copied().fold(CHART_FLOOR, f64::max) * 1.15;
        let first = self.lately.front().copied().unwrap_or(0.0);
        let values = std::iter::repeat_n(first, LATELY - self.lately.len())
            .chain(self.lately.iter().copied())
            .map(|down| ((down / top) as f32 * 50.0).round() / 50.0)
            .collect();
        Some(Gauge::Spark(values))
    }

    fn forget(&mut self) {
        self.online = Debounce::new(None);
        self.offline_since = None;
        self.rates = None;
        self.lately.clear();
        self.lately_up.clear();
    }

    /// Tells the core what changed since it last asked.
    fn refresh(&mut self, host: &mut dyn Host) {
        let cards = self.cards(host.tr());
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

    fn save(&self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        match saved {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the network settings were not saved: {why}");
                let text = host.tr().with("network.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
    }
}

impl Network {
    /// A module showing a made-up connection (online, 1.2 MB/s down, 40
    /// KB/s up, a few minutes of it), for the snapshots: it reads nothing
    /// of this Mac.
    #[doc(hidden)]
    pub fn sample() -> Self {
        let mut module = Self::with_watcher(Watcher::new(|| None));
        module.prefs.on = true;
        module.online.reset(Some(true));
        module.rates = Some(Rates {
            down: 1.2e6,
            up: 4.0e4,
        });
        module.lately = (0..LATELY)
            .map(|i| {
                let t = i as f64;
                (0.6 + 0.4 * (t / 3.0).sin() + 0.2 * (t / 1.3).cos()).max(0.05) * 1.0e6
            })
            .collect();
        module.lately_up = (0..LATELY)
            .map(|i| {
                let t = i as f64;
                (0.5 + 0.3 * (t / 2.2).cos() + 0.15 * (t / 0.9).sin()).max(0.05) * 8.0e4
            })
            .collect();
        module
    }
}

impl Default for Network {
    fn default() -> Self {
        Self::new()
    }
}

/// The two halves of the sheet's chart, down then up, as many as a
/// minute holds (the oldest repeated while it fills): each against the
/// most of both, on a log scale ([`Flows::soften`]). Pure.
fn mirrored(down: &[f64], up: &[f64]) -> (Vec<f32>, Vec<f32>) {
    let top = down.iter().chain(up).copied().fold(CHART_FLOOR, f64::max);
    let half = |lately: &[f64]| -> Vec<f32> {
        let first = lately.first().copied().unwrap_or(0.0);
        std::iter::repeat_n(first, LATELY.saturating_sub(lately.len()))
            .chain(lately.iter().copied())
            .map(|bytes| Flows::soften(bytes / top))
            .collect()
    };
    (half(down), half(up))
}

/// "1,2" and "Mo/s": a rate's figure and its unit, apart.
fn rate_parts(bytes: f64, tr: &Tr) -> (String, String) {
    let (n, unit) = read::rate(bytes, tr.lang() == Lang::Fr);
    let key = match unit {
        Unit::Kb => "network.unit_kb",
        Unit::Mb => "network.unit_mb",
        Unit::Gb => "network.unit_gb",
    };
    (n, tr.get(key).to_string())
}

/// "80 KB/s", "1,2 Mo/s".
fn rate(bytes: f64, tr: &Tr) -> String {
    let (n, unit) = read::rate(bytes, tr.lang() == Lang::Fr);
    let key = match unit {
        Unit::Kb => "network.kb",
        Unit::Mb => "network.mb",
        Unit::Gb => "network.gb",
    };
    tr.with(key, &[("n", &n)])
}

impl Module for Network {
    fn id(&self) -> &'static str {
        "network"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("network.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<NetworkPrefs>();
        self.prefs = prefs;
        if let Some(why) = why {
            let text = host.tr().with("network.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
        self.shown_cards = self.cards(host.tr());
        self.shown_settings = self.settings(host.tr());
    }

    fn poll(&mut self, host: &mut dyn Host, _now: Instant) {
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
                if on == self.prefs.on {
                    return;
                }
                self.prefs.on = on;
                if !on {
                    self.forget();
                }
            }
            (REACT, Value::Set(on)) => self.prefs.react = on,
            _ => return,
        }
        self.save(host);
        self.refresh(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut controls = vec![Control::Switch {
            key: ON,
            title: tr.get("network.on").to_string(),
            on: self.prefs.on,
            about: Some(tr.with("network.on_about", &[])),
        }];
        if self.prefs.on {
            controls.push(Control::Switch {
                key: REACT,
                title: tr.get("network.react").to_string(),
                on: self.prefs.react,
                about: Some(tr.with("network.react_about", &[])),
            });
        }
        controls.push(Control::card_link(tr));
        let tile = Tile {
            icon: Icon::Globe,
            shelf: Shelf::Advanced,
            status: Status::of(self.prefs.on, true),
            permission: None,
        };
        vec![
            Section::new(Page::Services, tr.get("network.title"), controls)
                .with_main(ON)
                .with_tile(tile),
        ]
    }

    fn readings(&self) -> Vec<Reading> {
        match *self.online.shown() {
            Some(online) if self.prefs.on => vec![Reading::Online(online)],
            _ => Vec::new(),
        }
    }

    fn glance(&self, tr: &Tr) -> Option<Glance> {
        if !self.prefs.on || *self.online.shown() != Some(false) {
            return None;
        }
        Some(Glance {
            key: CARD,
            icon: Icon::Wifi,
            figure: tr.get("network.glance_figure").to_string(),
            words: tr.get("network.glance_offline").to_string(),
            priority: Priority::Notice,
            fresh: false,
            stage: 0,
        })
    }

    fn catalogue(&self, tr: &Tr) -> Vec<crate::module::CardInfo> {
        vec![crate::module::CardInfo {
            key: CARD,
            title: tr.get("network.title").to_string(),
            about: tr.get("network.card_about").to_string(),
            size: crate::module::pocket::Size::ONE,
        }]
    }

    /// The sheet: what comes down and goes up now, big, then the last
    /// minute of both as a mirrored chart; offline, since when.
    fn panel(&self, tr: &Tr) -> Option<Panel> {
        if !self.prefs.on {
            return None;
        }
        let online = (*self.online.shown())?;
        let title = tr.get("network.title").to_string();
        let size = SheetSize::wide(SHEET_WIDTH);
        if !online {
            return Some(Panel {
                size,
                title,
                blocks: self.card_more(CARD, tr),
                per_card: Vec::new(),
            });
        }
        let rates = self.rates?;
        let (down_values, up_values) = mirrored(
            &self.lately.iter().copied().collect::<Vec<_>>(),
            &self.lately_up.iter().copied().collect::<Vec<_>>(),
        );
        let (down_figure, down_unit) = rate_parts(rates.down, tr);
        let (up_figure, up_unit) = rate_parts(rates.up, tr);
        let spoken = tr.with(
            "network.spoken",
            &[("down", &rate(rates.down, tr)), ("up", &rate(rates.up, tr))],
        );
        Some(Panel {
            size,
            title,
            blocks: vec![Block::Flows(Flows {
                down: crate::module::Flow {
                    figure: down_figure,
                    unit: down_unit,
                    values: down_values,
                },
                up: crate::module::Flow {
                    figure: up_figure,
                    unit: up_unit,
                    values: up_values,
                },
                caption: tr.get("network.online").to_string(),
                span: tr.get("network.last_minute").to_string(),
                spoken,
                every: EVERY.as_secs_f32(),
            })],
            per_card: Vec::new(),
        })
    }

    /// A card placed big: what came down lately as a chart, what comes
    /// down and goes up now; offline, since when.
    fn card_more(&self, _key: ControlKey, tr: &Tr) -> Vec<Block> {
        if !self.prefs.on {
            return Vec::new();
        }
        let Some(online) = *self.online.shown() else {
            return Vec::new();
        };
        if !online {
            let away = self
                .offline_since
                .map(|since| crate::daytime::now_secs().saturating_sub(since) / 60)
                .unwrap_or(0);
            return vec![Block::Facts(vec![Fact::new(
                tr.get("network.more_offline"),
                tr.with("network.more_minutes", &[("m", &away.max(1).to_string())]),
            )])];
        }
        let mut blocks = Vec::new();
        if let Some(Gauge::Spark(values)) = self.chart() {
            let figure = self
                .rates
                .map(|rates| rate(rates.down, tr))
                .unwrap_or_default();
            blocks.push(Block::Graph(Graph {
                label: tr.get("network.more_lately").to_string(),
                words: String::new(),
                spoken: format!("{}: {figure}", tr.get("network.more_lately")),
                figure,
                values,
                line: Vec::new(),
                every: EVERY.as_secs_f32(),
                tint: Tint::Accent,
                icon: None,
            }));
        }
        if let Some(rates) = self.rates {
            blocks.push(Block::Facts(vec![
                Fact::new(tr.get("network.more_down"), rate(rates.down, tr)),
                Fact::new(tr.get("network.more_up"), rate(rates.up, tr)),
            ]));
        }
        blocks
    }

    fn cards(&self, tr: &Tr) -> Vec<Card> {
        if !self.prefs.on {
            return Vec::new();
        }
        let Some(online) = *self.online.shown() else {
            return Vec::new();
        };
        let (reading, detail, tone, urgency) = if online {
            let detail = self.rates.map(|rates| {
                if rates.quiet() {
                    tr.get("network.quiet").to_string()
                } else {
                    tr.with(
                        "network.rates",
                        &[("down", &rate(rates.down, tr)), ("up", &rate(rates.up, tr))],
                    )
                }
            });
            (tr.get("network.online"), detail, Tone::Calm, 0)
        } else {
            (
                tr.get("network.offline"),
                Some(tr.get("network.watching").to_string()),
                Tone::Notice,
                OFFLINE_URGENCY,
            )
        };
        let art = Art {
            icon: None,
            gauge: self.chart(),
        };
        vec![Card {
            art,
            key: CARD,
            title: tr.get("network.title").to_string(),
            reading: reading.to_string(),
            detail,
            tone,
            urgency,
            actions: Vec::new(),
        }]
    }
}
