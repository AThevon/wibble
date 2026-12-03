//! The battery, in words: its level, whether it charges, how long macOS
//! thinks it lasts, and how worn it is. Read every few seconds on its own
//! thread from IOKit's power sources (and now and then from the IORegistry
//! for cycles and health); no permission, nothing run, nothing sent.
//!
//! One card for the pocket ("battery"), a gentle notice under 20 % on
//! battery, which opens into its health and charge cycles when macOS
//! tells them. A glance over the creature's head: the level while it charges
//! or runs on battery (ambient), worth a look under 20 %, needed soon under
//! 10 %. The creature is delighted when the charger is plugged in, nudges
//! once when the battery drops under 20 %, and may say so when it is full. On a Mac without a
//! battery there is no card, and the Settings page says so.

pub(crate) mod probe;
pub(crate) mod read;
mod strings;

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::sensing::{self, Sampler, Watcher};
use crate::i18n::{Strings, Tr};
use crate::module::pocket::Tint;
use crate::module::watch::Reading;
use crate::module::{
    Art, Block, Card, Control, ControlKey, Fact, Gauge, Gesture, Glance, Host, Icon, Input, Module,
    Page, Panel, Part, Priority, Remark, Section, Shelf, Status, Tile, Tone, Value,
};
use crate::module::{Charge, SheetSize};
use probe::Probe;
use read::{LOW, Level, State, VERY_LOW};

/// The sheet's width, in points.
const SHEET_WIDTH: f64 = 320.0;
/// The first reading comes this long after the switch is on.
const FIRST: Duration = Duration::from_secs(3);
/// A reading this often: one call to the power daemon.
const EVERY: Duration = Duration::from_secs(5);
/// Without a battery, looked at again this rarely.
const NO_BATTERY_EVERY: Duration = Duration::from_secs(60);
/// Back above this (or plugged in), the low nudge may come again.
const LOW_AGAIN: u8 = LOW + 5;

/// The switch.
const ON: ControlKey = ControlKey::new("on");
/// "Reacts to the charger".
const REACT: ControlKey = ControlKey::new("react");
/// The pocket's card.
const CARD: ControlKey = ControlKey::new("battery");

/// The battery module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct BatteryPrefs {
    pub(crate) on: bool,
    /// Delighted on the charger, a nudge when low.
    pub(crate) react: bool,
}

impl Default for BatteryPrefs {
    fn default() -> Self {
        Self {
            on: true,
            react: true,
        }
    }
}

pub struct Battery {
    prefs: BatteryPrefs,
    /// `None` on a Mac without a battery.
    watcher: Watcher<Option<read::Battery>>,
    /// The last reading; `None` before the first.
    reading: Option<Option<read::Battery>>,
    /// The low nudge was given during this discharge.
    nudged_low: bool,
    /// What the core was last told, to say only what changed.
    /// The cards and the panel they open, as the core last asked.
    shown_cards: (Vec<Card>, Option<Panel>),
    shown_settings: Vec<Section>,
    shown_glance: Option<Glance>,
}

impl Battery {
    /// The module; nothing is read before `poll` finds its switch on.
    pub fn new() -> Self {
        Self::with_watcher(Watcher::new(|| {
            sensing::may_watch().then(|| {
                let mut probe = Probe::default();
                Sampler::spawn("battery", FIRST, move || match probe.read() {
                    Some(None) => (Some(None), NO_BATTERY_EVERY),
                    reading => (reading, EVERY),
                })
            })
        }))
    }

    fn with_watcher(watcher: Watcher<Option<read::Battery>>) -> Self {
        Self {
            prefs: BatteryPrefs::default(),
            watcher,
            reading: None,
            nudged_low: false,
            shown_cards: (Vec::new(), None),
            shown_settings: Vec::new(),
            shown_glance: None,
        }
    }

    fn read(&mut self, now: Option<read::Battery>, host: &mut dyn Host) {
        let before = self.reading.flatten().map(|b| b.level);
        if let (Some(before), Some(now)) = (before, now.map(|b| b.level))
            && self.prefs.react
        {
            if now.plugged && !before.plugged {
                host.gesture(Gesture::Delighted);
            }
            let dropped = !now.plugged && now.percent < LOW && before.percent >= LOW;
            if dropped && !self.nudged_low {
                self.nudged_low = true;
                host.gesture(Gesture::Nudge);
            }
        }
        if let Some(now) = now.map(|b| b.level)
            && (now.plugged || now.percent >= LOW_AGAIN)
        {
            self.nudged_low = false;
        }
        let was = self.reading.flatten().map(|b| read::state(&b.level));
        let is = now.map(|b| read::state(&b.level));
        if was == Some(State::Charging) && is == Some(State::Full) {
            let text = host.tr().get("battery.remark_full").to_string();
            host.remark(Remark::new(text));
        }
        self.reading = Some(now);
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

    fn save(&self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        match saved {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the battery settings were not saved: {why}");
                let text = host.tr().with("battery.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
    }

    /// A module showing a made-up battery (82 % on battery, 3 h 10 min left,
    /// 85 % health after 513 cycles), for the window snapshots: it reads
    /// nothing of this Mac.
    #[doc(hidden)]
    pub fn sample() -> Self {
        let mut module = Self::with_watcher(Watcher::new(|| None));
        module.reading = Some(Some(read::Battery {
            level: Level {
                percent: 82,
                plugged: false,
                charging: false,
                charged: false,
                minutes: Some(190),
            },
            wear: read::Wear {
                cycles: Some(513),
                health: Some(85),
            },
        }));
        module
    }
}

impl Default for Battery {
    fn default() -> Self {
        Self::new()
    }
}

/// "82%", "82 %".
fn percent(n: u8, tr: &Tr) -> String {
    tr.with("battery.percent", &[("n", &n.to_string())])
}

/// "40 min", "3 h", "3 h 10 min".
fn duration(minutes: u32, tr: &Tr) -> String {
    let (h, m) = read::hours_minutes(minutes);
    if h == 0 {
        tr.with("battery.minutes", &[("m", &m.to_string())])
    } else if m == 0 {
        tr.with("battery.hours", &[("h", &h.to_string())])
    } else {
        let m = format!("{m:02}");
        tr.with("battery.hours_minutes", &[("h", &h.to_string()), ("m", &m)])
    }
}

/// What the card says under the level: "On battery, about 3 h 10 min left".
fn detail(level: &Level, tr: &Tr) -> String {
    let time = level.minutes.map(|m| duration(m, tr));
    let (plain, timed) = match read::state(level) {
        State::Full => return tr.get("battery.full").to_string(),
        State::Resting => return tr.get("battery.resting").to_string(),
        State::Charging => ("battery.charging", "battery.charging_for"),
        State::OnBattery => ("battery.on_battery", "battery.on_battery_for"),
        State::Low => ("battery.low", "battery.low_for"),
    };
    match time {
        Some(time) => tr.with(timed, &[("time", &time)]),
        None => tr.get(plain).to_string(),
    }
}

/// The glance's words: the level, and how it goes, in a sentence.
fn glance_words(level: &Level, tr: &Tr) -> String {
    let percent = percent(level.percent, tr);
    let time = level.minutes.map(|m| duration(m, tr));
    let (plain, timed) = match read::state(level) {
        State::Full => return tr.get("battery.full").to_string(),
        State::Resting => return tr.get("battery.resting").to_string(),
        State::Charging => ("battery.glance_charging", "battery.glance_charging_for"),
        State::OnBattery => ("battery.glance_on", "battery.glance_on_for"),
        State::Low => ("battery.glance_low", "battery.glance_low_for"),
    };
    match time {
        Some(time) => tr.with(timed, &[("level", &percent), ("time", &time)]),
        None => tr.with(plain, &[("level", &percent)]),
    }
}

impl Module for Battery {
    fn id(&self) -> &'static str {
        "battery"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("battery.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<BatteryPrefs>();
        self.prefs = prefs;
        if let Some(why) = why {
            let text = host.tr().with("battery.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
        self.shown_cards = (self.cards(host.tr()), self.panel(host.tr()));
        self.shown_settings = self.settings(host.tr());
    }

    fn poll(&mut self, host: &mut dyn Host, _now: Instant) {
        let readings = self.watcher.readings(self.prefs.on);
        if readings.is_empty() {
            return;
        }
        for reading in readings {
            self.read(reading.value, host);
        }
        self.refresh(host);
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        match (input.key, input.value) {
            (ON, Value::Set(on)) => {
                self.prefs.on = on;
                if !on {
                    self.reading = None;
                    self.nudged_low = false;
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
            title: tr.get("battery.on").to_string(),
            on: self.prefs.on,
            about: Some(tr.get("battery.on_about").to_string()),
        }];
        if self.prefs.on {
            if self.reading != Some(None) {
                controls.push(Control::Switch {
                    key: REACT,
                    title: tr.with("battery.react", &[]),
                    on: self.prefs.react,
                    about: Some(tr.get("battery.react_about").to_string()),
                });
            }
            if self.reading == Some(None) {
                controls.push(Control::Say(tr.get("battery.none").to_string()));
            }
        }
        controls.push(Control::card_link(tr));
        let tile = Tile {
            icon: Icon::Battery,
            shelf: Shelf::Mac,
            status: Status::of(self.prefs.on, true),
            permission: None,
        };
        vec![
            Section::new(Page::Services, tr.get("battery.title"), controls)
                .with_main(ON)
                .with_tile(tile),
        ]
    }

    fn readings(&self) -> Vec<Reading> {
        let Some(Some(battery)) = self.reading.filter(|_| self.prefs.on) else {
            return Vec::new();
        };
        let level = battery.level;
        vec![Reading::Battery {
            percent: level.percent,
            plugged: level.plugged,
            charging: level.charging,
            charged: level.charged,
        }]
    }

    fn glance(&self, tr: &Tr) -> Option<Glance> {
        let Some(Some(battery)) = self.reading.filter(|_| self.prefs.on) else {
            return None;
        };
        let level = battery.level;
        let state = read::state(&level);
        let priority = match state {
            State::Low if level.percent < VERY_LOW => Priority::Soon,
            State::Low => Priority::Notice,
            _ => Priority::Ambient,
        };
        let icon = match state {
            State::Charging | State::Full | State::Resting => Icon::Bolt,
            State::OnBattery | State::Low => Icon::Battery,
        };
        Some(Glance {
            key: CARD,
            icon,
            figure: percent(level.percent, tr),
            words: glance_words(&level, tr),
            priority,
            fresh: false,
            stage: 0,
        })
    }

    /// Only when macOS tells how worn it is: the level and how it goes
    /// are on the card already.
    /// A card placed big: what its panel reads (the time left, the
    /// health, the cycles...).
    /// A card placed big: its readings as facts (the sheet draws them).
    fn card_more(&self, _key: ControlKey, tr: &Tr) -> Vec<Block> {
        let Some(Some(battery)) = self.reading.filter(|_| self.prefs.on) else {
            return Vec::new();
        };
        let wear = battery.wear;
        if wear.health.is_none() && wear.cycles.is_none() {
            return Vec::new();
        }
        let level = battery.level;
        let mut facts = vec![Fact::new(
            tr.get("battery.fact_level"),
            percent(level.percent, tr),
        )];
        let time = match read::state(&level) {
            State::OnBattery | State::Low => Some("battery.fact_left"),
            State::Charging => Some("battery.fact_full_in"),
            State::Full | State::Resting => None,
        };
        if let (Some(label), Some(minutes)) = (time, level.minutes) {
            facts.push(Fact::new(tr.get(label), duration(minutes, tr)));
        }
        if let Some(health) = wear.health {
            facts.push(Fact::new(
                tr.get("battery.fact_health"),
                percent(health, tr),
            ));
        }
        if let Some(cycles) = wear.cycles {
            facts.push(Fact::new(tr.get("battery.fact_cycles"), cycles.to_string()));
        }
        vec![Block::Facts(facts)]
    }

    fn panel(&self, tr: &Tr) -> Option<Panel> {
        let Some(Some(battery)) = self.reading.filter(|_| self.prefs.on) else {
            return None;
        };
        let level = battery.level;
        let words = detail(&level, tr);
        let figure = percent(level.percent, tr);
        let low = read::state(&level) == State::Low;
        let mut blocks = vec![Block::Charge(Charge {
            level: f32::from(level.percent.min(100)) / 100.0,
            charging: level.charging,
            spoken: format!("{figure}, {words}"),
            figure,
            words,
            tint: if low { Tint::Loop } else { Tint::Moss },
        })];
        let wear = battery.wear;
        let mut chips = Vec::new();
        if let Some(health) = wear.health {
            chips.push(Fact::new(
                tr.get("battery.fact_health"),
                percent(health, tr),
            ));
        }
        if let Some(cycles) = wear.cycles {
            chips.push(Fact::new(tr.get("battery.fact_cycles"), cycles.to_string()));
        }
        if !chips.is_empty() {
            blocks.push(Block::Chips(chips));
        }
        Some(Panel {
            size: SheetSize::wide(SHEET_WIDTH),
            title: tr.get("battery.title").to_string(),
            blocks,
            per_card: Vec::new(),
        })
    }

    fn catalogue(&self, tr: &Tr) -> Vec<crate::module::CardInfo> {
        vec![crate::module::CardInfo {
            key: CARD,
            title: tr.get("battery.title").to_string(),
            about: tr.get("battery.card_about").to_string(),
            size: crate::module::pocket::Size::ONE,
        }]
    }

    fn cards(&self, tr: &Tr) -> Vec<Card> {
        let Some(Some(battery)) = self.reading.filter(|_| self.prefs.on) else {
            return Vec::new();
        };
        let level = battery.level;
        let low = read::state(&level) == State::Low;
        let urgency = match (low, level.percent < VERY_LOW) {
            (false, _) => 0,
            (true, false) => 1,
            (true, true) => 2,
        };
        // The icon as full as the battery, and a gauge of it.
        let icon = if level.percent < LOW {
            Icon::BatteryLow
        } else if level.percent >= 80 {
            Icon::BatteryFull
        } else {
            Icon::Battery
        };
        let art = Art::gauge(Gauge::Battery {
            level: f32::from(level.percent.min(100)) / 100.0,
            charging: level.charging,
        })
        .with_icon(icon);
        vec![Card {
            art,
            key: CARD,
            title: tr.get("battery.title").to_string(),
            reading: percent(level.percent, tr),
            detail: Some(detail(&level, tr)),
            tone: if low { Tone::Notice } else { Tone::Calm },
            urgency,
            actions: Vec::new(),
        }]
    }
}
