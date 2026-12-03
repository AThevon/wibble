//! Keeps the Mac and its display awake in one click, from the pocket's card,
//! the creature's menu or the Settings page: an IOKit power assertion,
//! held until the user turns it off, or for one or three hours. It always
//! starts off, and lets go when switched off, when its time is up and when
//! Wibble quits. Wibble wakes up with it and yawns when it lets go (not
//! when it quits). While it holds, an ambient glance over the creature's
//! head: a cup, and the time left. No thread, no permission.
//!
//! A chosen length counts on a clock that keeps going while the Mac sleeps
//! ([`Moment`]): an hour from 10:00 ends at 11:00 even if the lid was
//! closed in between (it lets go at the first tick after the wake).

mod power;
mod strings;

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::daytime::Moment;
use crate::i18n::{Strings, Tr};
use crate::module::{
    Block, Card, CardAction, Control, ControlKey, Cup, Drawings, Fact, Gesture, Glance, Host, Icon,
    Input, MenuItem, MenuKind, MenuPlace, Module, Page, Panel, Part, PickStyle, Priority, Section,
    SheetSize, Shelf, Status, Tile, Tone, Value,
};
use crate::ui::creature_menu::Glyph;
use power::{IoKit, Power};

/// "Offer to keep the Mac awake": the card and the menu item.
const ON: ControlKey = ControlKey::new("on");
/// Awake now: the card's action and the menu item (a switch).
const AWAKE: ControlKey = ControlKey::new("awake");
/// For how long.
const LENGTH: ControlKey = ControlKey::new("length");
/// Let go when the battery runs low.
const LOW: ControlKey = ControlKey::new("low_battery");
/// How often the battery is looked at while it holds.
const BATTERY_EVERY: Duration = Duration::from_secs(60);
/// The pocket's card.
const CARD: ControlKey = ControlKey::new("keep_awake");

/// Its sheet's width, as drawn for it: the cup's ring and the lengths
/// under it.
const SHEET_WIDTH: f64 = 296.0;

/// The lengths offered, in hours, in pick order; 0 is "until I turn it off".
const HOURS: [u32; 3] = [0, 1, 3];

/// The keep awake module's settings. Whether it is awake is not saved:
/// it always starts off.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct KeepAwakePrefs {
    pub(crate) on: bool,
    /// One of `HOURS`; anything else reads as "until I turn it off".
    pub(crate) hours: u32,
    /// Lets go when the Mac runs on a battery getting low, so a Mac left
    /// awake does not run itself flat.
    pub(crate) low_battery: bool,
}

impl Default for KeepAwakePrefs {
    fn default() -> Self {
        Self {
            on: true,
            hours: 0,
            low_battery: true,
        }
    }
}

impl KeepAwakePrefs {
    fn length(&self) -> Option<Duration> {
        (self.hours > 0 && HOURS.contains(&self.hours))
            .then(|| Duration::from_secs(u64::from(self.hours) * 3600))
    }

    fn chosen(&self) -> usize {
        HOURS.iter().position(|&h| h == self.hours).unwrap_or(0)
    }
}

/// The moment an `Instant` of this tick names: [`Moment::of`], or a made-up
/// clock in tests (one that sleeps).
type Wall = Box<dyn Fn(Instant) -> Moment>;

pub struct KeepAwake {
    prefs: KeepAwakePrefs,
    power: Box<dyn Power>,
    /// The assertion held while awake.
    held: Option<u32>,
    /// When it lets go by itself, for a chosen length.
    until: Option<Moment>,
    wall: Wall,
    /// Whole minutes left (rounded up), as last shown.
    left: Option<u64>,
    /// When the battery was last looked at.
    battery_seen: Option<Instant>,
    /// What the core was last told, to say only what changed.
    shown_cards: Vec<Card>,
    shown_panel: Option<Panel>,
    shown_settings: Vec<Section>,
    shown_glance: Option<Glance>,
}

impl KeepAwake {
    pub fn new() -> Self {
        Self::with_power(Box::new(IoKit))
    }

    fn with_power(power: Box<dyn Power>) -> Self {
        Self::with(power, Box::new(Moment::of))
    }

    fn with(power: Box<dyn Power>, wall: Wall) -> Self {
        Self {
            wall,
            prefs: KeepAwakePrefs::default(),
            power,
            held: None,
            until: None,
            left: None,
            battery_seen: None,
            shown_cards: Vec::new(),
            shown_panel: None,
            shown_settings: Vec::new(),
            shown_glance: None,
        }
    }

    /// A module kept awake for an hour with `minutes` left (or asleep,
    /// with `None`), holding nothing, for the window snapshots: it never
    /// keeps this Mac up.
    #[doc(hidden)]
    pub fn sample(minutes: Option<u64>) -> Self {
        let mut module = Self::with_power(Box::new(power::Pretend));
        if let Some(minutes) = minutes {
            module.prefs.hours = 1;
            module.held = Some(1);
            module.left = Some(minutes);
        }
        module
    }

    fn awake(&self) -> bool {
        self.held.is_some()
    }

    /// Takes the assertion (once) and starts the chosen length from `now`.
    fn wake(&mut self, now: Moment, host: &mut dyn Host) {
        if self.held.is_none() {
            match self.power.hold() {
                Ok(id) => {
                    self.held = Some(id);
                    host.problem(None);
                    host.gesture(Gesture::Wake);
                }
                Err(why) => {
                    crate::log::warning!("could not keep the Mac awake: {why}");
                    let text = host.tr().with("keep_awake.refused", &[("why", &why)]);
                    host.problem(Some(text));
                    return;
                }
            }
        }
        self.until = self.prefs.length().map(|length| now + length);
        self.left = self.minutes_left(now);
    }

    /// Lets the Mac sleep when the user turns it off, and Wibble yawns.
    fn let_sleep(&mut self, host: &mut dyn Host) {
        if self.awake() {
            self.rest();
            host.gesture(Gesture::Sleepy);
        }
    }

    /// Lets the Mac sleep as usual.
    fn rest(&mut self) {
        if let Some(id) = self.held.take() {
            self.power.release(id);
        }
        self.until = None;
        self.left = None;
    }

    fn minutes_left(&self, now: Moment) -> Option<u64> {
        let left = self.until?.saturating_duration_since(now);
        Some(left.as_secs().div_ceil(60))
    }

    /// Tells the core what changed since it last asked.
    fn refresh(&mut self, host: &mut dyn Host) {
        let cards = self.cards(host.tr());
        let panel = self.panel(host.tr());
        if cards != self.shown_cards || panel != self.shown_panel {
            self.shown_cards = cards;
            self.shown_panel = panel;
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
                crate::log::warning!("the keep awake settings were not saved: {why}");
                let text = host.tr().with("keep_awake.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
    }

    /// How much of the length chosen is left, 0 to 1; 1 with no end.
    fn left_share(&self) -> f32 {
        match (self.left, self.prefs.length()) {
            (Some(minutes), Some(length)) => {
                let whole = (length.as_secs() / 60).max(1);
                (minutes as f32 / whole as f32).clamp(0.0, 1.0)
            }
            _ => 1.0,
        }
    }

    /// The cup: the ring, its words, and the switch it is.
    fn cup(&self, tr: &Tr) -> Cup {
        let awake = self.awake();
        let (caption, figure, spoken) = match (awake, self.left) {
            (true, Some(minutes)) => {
                let time = duration(minutes, tr);
                let spoken = tr.with("keep_awake.glance_left", &[("time", &time)]);
                (tr.get("keep_awake.cup_left").to_string(), time, spoken)
            }
            (true, None) => (
                tr.get("keep_awake.cup_awake").to_string(),
                tr.get("keep_awake.cup_no_end").to_string(),
                tr.get("keep_awake.glance_until").to_string(),
            ),
            (false, _) => (
                String::new(),
                tr.get("keep_awake.cup_rest").to_string(),
                tr.get("keep_awake.reading_off").to_string(),
            ),
        };
        Cup {
            awake,
            left: if awake { self.left_share() } else { 0.0 },
            caption,
            figure,
            spoken,
            toggle: CardAction::switch(AWAKE, tr.get("keep_awake.menu"), awake),
        }
    }

    /// "For 42 min more", or "Until you turn it off".
    fn how_long(&self, tr: &Tr) -> String {
        match self.left {
            Some(minutes) => tr.with("keep_awake.left", &[("time", &duration(minutes, tr))]),
            None => tr.get("keep_awake.until_you").to_string(),
        }
    }
}

impl Default for KeepAwake {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for KeepAwake {
    /// Never leaves the Mac awake behind it.
    fn drop(&mut self) {
        self.rest();
    }
}

/// "40 min", "1 h", "2 h 05".
fn duration(minutes: u64, tr: &Tr) -> String {
    let (h, m) = (minutes / 60, minutes % 60);
    if h == 0 {
        tr.with("keep_awake.minutes", &[("m", &m.to_string())])
    } else if m == 0 {
        tr.with("keep_awake.hours", &[("h", &h.to_string())])
    } else {
        let m = format!("{m:02}");
        tr.with(
            "keep_awake.hours_minutes",
            &[("h", &h.to_string()), ("m", &m)],
        )
    }
}

impl Module for KeepAwake {
    fn id(&self) -> &'static str {
        "keep_awake"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("keep_awake.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<KeepAwakePrefs>();
        self.prefs = prefs;
        if let Some(why) = why {
            let text = host.tr().with("keep_awake.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
        self.shown_cards = self.cards(host.tr());
        self.shown_panel = self.panel(host.tr());
        self.shown_settings = self.settings(host.tr());
    }

    fn poll(&mut self, host: &mut dyn Host, now: Instant) {
        // Held on a battery getting low: it lets go, with a yawn and a word.
        if self.awake()
            && self.prefs.low_battery
            && self
                .battery_seen
                .is_none_or(|seen| now.saturating_duration_since(seen) >= BATTERY_EVERY)
        {
            self.battery_seen = Some(now);
            if self.power.battery_low() {
                self.rest();
                host.gesture(Gesture::Sleepy);
                let text = host.tr().get("keep_awake.low_battery_said").to_string();
                host.remark(crate::module::Remark::new(text));
                host.changed(Part::Menu);
                self.refresh(host);
                return;
            }
        }
        let Some(until) = self.until else {
            return;
        };
        let now = (self.wall)(now);
        if now >= until {
            self.rest();
            host.gesture(Gesture::Sleepy);
            host.changed(Part::Menu);
            self.refresh(host);
            return;
        }
        let left = self.minutes_left(now);
        if left != self.left {
            self.left = left;
            self.refresh(host);
        }
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        let now = (self.wall)(Instant::now());
        match (input.key, input.value) {
            (ON, Value::Set(on)) => {
                self.prefs.on = on;
                if !on {
                    self.let_sleep(host);
                }
                self.save(host);
                host.changed(Part::Menu);
            }
            (AWAKE, Value::Set(awake)) => {
                if awake == self.awake() || !self.prefs.on {
                    return;
                }
                if awake {
                    self.wake(now, host);
                } else {
                    self.let_sleep(host);
                }
                host.changed(Part::Menu);
            }
            (LOW, Value::Set(on)) => {
                if on == self.prefs.low_battery {
                    return;
                }
                self.prefs.low_battery = on;
                self.battery_seen = None;
                self.save(host);
            }
            (LENGTH, Value::Pick(i)) => {
                let Some(&hours) = HOURS.get(i) else {
                    return;
                };
                self.prefs.hours = hours;
                self.save(host);
                if self.awake() {
                    self.wake(now, host);
                }
            }
            _ => return,
        }
        self.refresh(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut controls = vec![Control::Switch {
            key: ON,
            title: tr.get("keep_awake.on").to_string(),
            on: self.prefs.on,
            about: None,
        }];
        if self.prefs.on {
            controls.push(Control::Pick {
                key: LENGTH,
                title: tr.get("keep_awake.length").to_string(),
                options: vec![
                    tr.get("keep_awake.until_off").to_string(),
                    tr.get("keep_awake.one_hour").to_string(),
                    tr.get("keep_awake.three_hours").to_string(),
                ],
                chosen: Some(self.prefs.chosen()),
                about: Some(tr.with("keep_awake.length_about", &[])),
                style: PickStyle::Row(Drawings::None),
            });
            controls.push(Control::Switch {
                key: LOW,
                title: tr.get("keep_awake.low_battery").to_string(),
                on: self.prefs.low_battery,
                about: Some(tr.get("keep_awake.low_battery_about").to_string()),
            });
        }
        controls.push(Control::card_link(tr));
        let tile = Tile {
            icon: Icon::Cup,
            shelf: Shelf::Tools,
            status: Status::of(self.prefs.on, true),
            permission: None,
        };
        vec![
            Section::new(Page::Services, tr.get("keep_awake.title"), controls)
                .with_main(ON)
                .with_tile(tile),
        ]
    }

    fn menu(&self, tr: &Tr) -> Vec<MenuItem> {
        if !self.prefs.on {
            return Vec::new();
        }
        vec![MenuItem {
            key: AWAKE,
            title: tr.get("keep_awake.menu").to_string(),
            glyph: Some(Glyph::Icon(Icon::Cup)),
            kind: MenuKind::Switch(self.awake()),
            place: MenuPlace::Tools,
        }]
    }

    fn glance(&self, tr: &Tr) -> Option<Glance> {
        if !self.prefs.on || !self.awake() {
            return None;
        }
        let (figure, words) = match self.left {
            Some(minutes) => {
                let time = duration(minutes, tr);
                let words = tr.with("keep_awake.glance_left", &[("time", &time)]);
                (time, words)
            }
            None => (
                tr.get("keep_awake.glance_on").to_string(),
                tr.get("keep_awake.glance_until").to_string(),
            ),
        };
        Some(Glance {
            key: CARD,
            icon: Icon::Cup,
            figure,
            words,
            priority: Priority::Ambient,
            fresh: false,
            stage: 0,
        })
    }

    fn catalogue(&self, tr: &Tr) -> Vec<crate::module::CardInfo> {
        vec![crate::module::CardInfo {
            key: CARD,
            title: tr.get("keep_awake.title").to_string(),
            about: tr.get("keep_awake.card_about").to_string(),
            size: crate::module::pocket::Size::ONE,
        }]
    }

    fn cards(&self, tr: &Tr) -> Vec<Card> {
        if !self.prefs.on {
            return Vec::new();
        }
        let awake = self.awake();
        // Its sheet turns it: the card opens it.
        let (reading, detail) = if awake {
            (tr.get("keep_awake.reading_on"), Some(self.how_long(tr)))
        } else {
            (tr.get("keep_awake.reading_off"), None)
        };
        vec![Card {
            art: Default::default(),
            key: CARD,
            title: tr.get("keep_awake.title").to_string(),
            reading: reading.to_string(),
            detail,
            tone: if awake { Tone::Active } else { Tone::Calm },
            urgency: 0,
            actions: Vec::new(),
        }]
    }

    /// A card placed big: its state in detail, how long it holds, and
    /// what a low battery does.
    fn card_more(&self, _key: ControlKey, tr: &Tr) -> Vec<Block> {
        if !self.prefs.on {
            return Vec::new();
        }
        let awake = self.awake();
        let now = if awake {
            tr.get("keep_awake.reading_on")
        } else {
            tr.get("keep_awake.reading_off")
        };
        let length = if awake {
            self.how_long(tr)
        } else {
            match self.prefs.length() {
                Some(length) => duration(length.as_secs() / 60, tr),
                None => tr.get("keep_awake.until_off").to_string(),
            }
        };
        let battery = if self.prefs.low_battery {
            tr.get("keep_awake.more_lets_go")
        } else {
            tr.get("keep_awake.more_holds")
        };
        vec![Block::Facts(vec![
            Fact::new(tr.get("keep_awake.more_now"), now),
            Fact::new(tr.get("keep_awake.length"), length),
            Fact::new(tr.get("keep_awake.more_battery"), battery),
        ])]
    }

    /// Its sheet: the cup that turns it, how long it holds, and what a
    /// low battery does.
    fn panel(&self, tr: &Tr) -> Option<Panel> {
        if !self.prefs.on {
            return None;
        }
        let battery = if self.prefs.low_battery {
            tr.get("keep_awake.more_lets_go")
        } else {
            tr.get("keep_awake.more_holds")
        };
        Some(Panel {
            title: tr.get("keep_awake.title").to_string(),
            size: SheetSize::wide(SHEET_WIDTH),
            blocks: vec![
                Block::Cup(self.cup(tr)),
                Block::Segments {
                    key: LENGTH,
                    label: tr.get("keep_awake.length").to_string(),
                    options: vec![
                        tr.get("keep_awake.short_until").to_string(),
                        tr.get("keep_awake.short_one").to_string(),
                        tr.get("keep_awake.short_three").to_string(),
                    ],
                    chosen: self.prefs.chosen(),
                },
                Block::Switch {
                    key: LOW,
                    title: tr.get("keep_awake.more_battery").to_string(),
                    note: Some(battery.to_string()),
                    on: self.prefs.low_battery,
                },
            ],
            per_card: Vec::new(),
        })
    }

    fn quit(&mut self, _host: &mut dyn Host) {
        self.rest();
    }
}
