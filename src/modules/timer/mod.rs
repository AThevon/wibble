//! A focus timer, from the pocket's card (and the panel it opens) or the
//! creature's menu: 5 to 120 minutes counted down on the card, the
//! creature calm while it runs (if the user wants), and a joyful `Done`
//! when it is over, the card then asking for the pocket's free place for a
//! few minutes. Over the creature's head, a glance at the time left while
//! it runs, then that it is done; and the creature may say so. A run is
//! never saved: quitting Wibble ends it. No thread, no permission.
//!
//! A run counts on a clock that keeps going while the Mac sleeps
//! ([`Moment`]): started at 10:00 for 25 minutes, the lid closed from 10:10
//! to 11:00, it is over at the first tick after the wake, with its `Done`.

mod clock;
mod strings;

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::daytime::Moment;
use crate::i18n::{Strings, Tr};
use crate::module::{
    Art, Band, Block, Bubble, Card, CardAction, Control, ControlKey, Drawings, Fact, Gauge,
    Gesture, Glance, Host, Icon, Input, MenuItem, MenuKind, MenuPlace, Module, Page, Panel, Part,
    PickStyle, Priority, Remark, Row, Section, Shelf, Stance, Status, Tile, Tone, Value,
};
use crate::ui::creature_menu::Glyph;
use clock::{Clock, Step};

/// "Offer a focus timer": the card, the menu item and the rest of the page.
const ON: ControlKey = ControlKey::new("on");
/// Starts a run: the card's button, the panel's, the menu item.
const START: ControlKey = ControlKey::new("start");
/// Stops the run: the same three places.
const STOP: ControlKey = ControlKey::new("stop");
/// Five minutes less, and more: of the next run, or of the one going.
const LESS: ControlKey = ControlKey::new("less");
const MORE: ControlKey = ControlKey::new("more");
/// How long a run lasts unless changed on the card (Settings).
const LENGTH: ControlKey = ControlKey::new("length");
/// The creature stays calm while it runs.
const CALM: ControlKey = ControlKey::new("calm");
/// The pocket's card.
const CARD: ControlKey = ControlKey::new("timer");
/// The glance once it is over.
const DONE: ControlKey = ControlKey::new("timer_done");

/// The lengths offered, in minutes, in pick order.
const MINUTES: [u32; 4] = [15, 25, 45, 60];
/// The length when none (or an unknown one) is saved.
const DEFAULT_MINUTES: u32 = 25;
/// What − and + move, in minutes, and between which lengths.
const STEP_MINUTES: u32 = 5;
const SHORTEST: u32 = 5;
const LONGEST: u32 = 120;
/// A run that goes on keeps at least this much: − never ends it.
const LEAST_LEFT: Duration = Duration::from_secs(60);
/// How long the "done" card asks for the pocket's free place.
const DONE_FOR: Duration = Duration::from_secs(3 * 60);
/// The "done" card's urgency: the run is over, the user may want to know now.
const DONE_URGENCY: u8 = 3;
/// A start or a stop this soon after the last one is the rest of a double
/// click on the card (whose Start turns into Stop at once): dropped.
const PRESS_AGAIN: Duration = Duration::from_millis(800);

/// The timer's settings. A run is not saved: it never resumes after a quit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct TimerPrefs {
    pub(crate) on: bool,
    /// One of `MINUTES`; anything else reads as `DEFAULT_MINUTES`.
    pub(crate) minutes: u32,
    /// Hold `Stance::Calm` while a run is on.
    pub(crate) calm: bool,
}

impl Default for TimerPrefs {
    fn default() -> Self {
        Self {
            on: true,
            minutes: DEFAULT_MINUTES,
            calm: true,
        }
    }
}

impl TimerPrefs {
    fn minutes(&self) -> u32 {
        if MINUTES.contains(&self.minutes) {
            self.minutes
        } else {
            DEFAULT_MINUTES
        }
    }

    fn chosen(&self) -> usize {
        MINUTES
            .iter()
            .position(|&m| m == self.minutes())
            .unwrap_or(1)
    }
}

/// The moment an `Instant` of this tick names: [`Moment::of`], or a made-up
/// clock in tests (one that sleeps).
type Wall = Box<dyn Fn(Instant) -> Moment>;

pub struct Timer {
    prefs: TimerPrefs,
    /// The next run's length, in minutes: the usual one until − or +
    /// change it (not saved).
    next: u32,
    clock: Clock,
    wall: Wall,
    /// Seconds left, as last shown.
    left: Option<u64>,
    /// Whether `Stance::Calm` is held now.
    calm: bool,
    /// When a run was last started or stopped by hand.
    pressed_at: Option<Moment>,
    /// What the core was last told, to say only what changed.
    shown_cards: Vec<Card>,
    shown_panel: Option<Panel>,
    shown_settings: Vec<Section>,
    shown_menu: Vec<MenuItem>,
    shown_glance: Option<Glance>,
    /// The runs that came to their end, as long as Wibble runs: when each
    /// ended (seconds since the epoch) and its length in minutes. A card
    /// placed big shows today's.
    finished: Vec<(u64, u64)>,
}

/// The most runs kept: today's, and some.
const KEPT_RUNS: usize = 24;

impl Timer {
    pub fn new() -> Self {
        Self::with_wall(Box::new(Moment::of))
    }

    fn with_wall(wall: Wall) -> Self {
        Self {
            prefs: TimerPrefs::default(),
            next: DEFAULT_MINUTES,
            clock: Clock::Idle,
            wall,
            left: None,
            calm: false,
            pressed_at: None,
            shown_cards: Vec::new(),
            shown_panel: None,
            shown_settings: Vec::new(),
            shown_menu: Vec::new(),
            shown_glance: None,
            finished: Vec::new(),
        }
    }

    /// Holds or lets go of the calm stance as the run and the setting say.
    fn express(&mut self, host: &mut dyn Host) {
        let calm = self.prefs.on && self.prefs.calm && self.clock.running();
        if calm != self.calm {
            self.calm = calm;
            host.stance(calm.then_some(Stance::Calm));
        }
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
        let menu = self.menu(host.tr());
        if menu != self.shown_menu {
            self.shown_menu = menu;
            host.changed(Part::Menu);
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
                crate::log::warning!("the timer settings were not saved: {why}");
                let text = host.tr().with("timer.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
    }

    /// The length of the run on the card: the one going, else the next one.
    fn run_minutes(&self) -> u64 {
        match self.clock {
            Clock::Running { length, .. } | Clock::Done { length, .. } => length.as_secs() / 60,
            Clock::Idle => u64::from(self.next),
        }
    }

    /// The main button: Start, Stop or Start again.
    fn main_action(&self, tr: &Tr) -> CardAction {
        let (key, title) = match self.clock {
            Clock::Running { .. } => (STOP, "timer.stop"),
            Clock::Done { .. } => (START, "timer.again"),
            Clock::Idle => (START, "timer.start"),
        };
        CardAction::press(key, tr.get(title))
    }

    /// − and +: five minutes off or onto the run going (a minute left at
    /// least, two hours at most), else the next run's length.
    fn steppers(&self, tr: &Tr) -> [CardAction; 2] {
        let (less, more) = match (self.clock, self.left) {
            (Clock::Running { .. }, Some(left)) => {
                (left > LEAST_LEFT.as_secs(), left < u64::from(LONGEST) * 60)
            }
            _ => (self.next > SHORTEST, self.next < LONGEST),
        };
        let minutes = STEP_MINUTES.to_string();
        [
            CardAction::press(LESS, tr.with("timer.less", &[("m", &minutes)]))
                .icon(Icon::Minus)
                .enabled(less),
            CardAction::press(MORE, tr.with("timer.more", &[("m", &minutes)]))
                .icon(Icon::Plus)
                .enabled(more),
        ]
    }

    /// Five minutes off (`by` < 0) or onto the run going, or the next one.
    fn step(&mut self, now: Moment, by: i32) {
        if self.clock.running() {
            let seconds = i64::from(by) * i64::from(STEP_MINUTES) * 60;
            let ceiling = Duration::from_secs(u64::from(LONGEST) * 60);
            self.clock.adjust(now, seconds, LEAST_LEFT, ceiling);
            return;
        }
        let next = self.next.saturating_add_signed(by * STEP_MINUTES as i32);
        self.next = next.clamp(SHORTEST, LONGEST);
        // A change after a run is for the next one: the "done" rests.
        self.clock.stop();
    }
}

impl Timer {
    /// Whether a start or stop pressed at `at` comes too soon after the
    /// last one; if not, it becomes the last one.
    fn too_soon(&mut self, at: Moment) -> bool {
        if self
            .pressed_at
            .is_some_and(|last| at.saturating_duration_since(last) < PRESS_AGAIN)
        {
            return true;
        }
        self.pressed_at = Some(at);
        false
    }
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}

/// "25 min".
fn minutes(m: u64, tr: &Tr) -> String {
    tr.with("timer.minutes", &[("m", &m.to_string())])
}

/// The width its opened card opens at: the ring and its buttons.
const PANEL_WIDTH: f64 = 300.0;

impl Module for Timer {
    fn id(&self) -> &'static str {
        "timer"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("timer.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<TimerPrefs>();
        self.prefs = prefs;
        self.next = self.prefs.minutes();
        if let Some(why) = why {
            let text = host.tr().with("timer.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
        self.shown_cards = self.cards(host.tr());
        self.shown_panel = self.panel(host.tr());
        self.shown_settings = self.settings(host.tr());
        self.shown_menu = self.menu(host.tr());
    }

    fn poll(&mut self, host: &mut dyn Host, now: Instant) {
        if self.clock == Clock::Idle {
            return;
        }
        let now = (self.wall)(now);
        let step = self.clock.step(now, DONE_FOR);
        if step == Step::Ended {
            self.finished
                .push((crate::daytime::now_secs(), self.run_minutes()));
            if self.finished.len() > KEPT_RUNS {
                self.finished.remove(0);
            }
            host.gesture(Gesture::Done);
            let text = host.tr().get("timer.remark_done").to_string();
            // The user set it up and waits for it: said through the
            // remarks' spacing and a Focus.
            host.remark(Remark::asked(text));
        }
        let left = self.clock.left(now);
        if step == Step::Nothing && left == self.left {
            return;
        }
        self.left = left;
        self.express(host);
        self.refresh(host);
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        let now = (self.wall)(Instant::now());
        match (input.key, input.value) {
            (ON, Value::Set(on)) => {
                if on == self.prefs.on {
                    return;
                }
                self.prefs.on = on;
                if !on {
                    self.clock.stop();
                }
                self.save(host);
            }
            (START, Value::Press) => {
                if !self.prefs.on || self.clock.running() || self.too_soon(now) {
                    return;
                }
                self.clock
                    .start(now, Duration::from_secs(u64::from(self.next) * 60));
            }
            (LESS, Value::Press) if self.prefs.on => self.step(now, -1),
            (MORE, Value::Press) if self.prefs.on => self.step(now, 1),
            (STOP, Value::Press) => {
                if !self.clock.running() || self.too_soon(now) {
                    return;
                }
                self.clock.stop();
            }
            (LENGTH, Value::Pick(i)) => {
                let Some(&minutes) = MINUTES.get(i) else {
                    return;
                };
                self.prefs.minutes = minutes;
                self.next = self.prefs.minutes();
                self.save(host);
            }
            (CALM, Value::Set(on)) => {
                self.prefs.calm = on;
                self.save(host);
            }
            _ => return,
        }
        self.left = self.clock.left(now);
        self.express(host);
        self.refresh(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut controls = vec![Control::Switch {
            key: ON,
            title: tr.get("timer.on").to_string(),
            on: self.prefs.on,
            about: None,
        }];
        if self.prefs.on {
            controls.push(Control::Pick {
                key: LENGTH,
                title: tr.get("timer.length").to_string(),
                options: MINUTES.iter().map(|&m| minutes(u64::from(m), tr)).collect(),
                chosen: Some(self.prefs.chosen()),
                about: Some(tr.get("timer.length_about").to_string()),
                style: PickStyle::Row(Drawings::None),
            });
        }
        controls.push(Control::reaction_link(tr, tr.with("timer.calm", &[])));
        controls.push(Control::card_link(tr));
        let tile = Tile {
            icon: Icon::Timer,
            shelf: Shelf::Tools,
            status: Status::of(self.prefs.on, true),
            permission: None,
        };
        vec![
            Section::new(Page::Services, tr.get("timer.title"), controls)
                .with_main(ON)
                .with_tile(tile),
            // Its calm, a line of Wibble's reactions.
            Section::new(
                Page::Reactions,
                tr.get("timer.title"),
                vec![Control::Switch {
                    key: CALM,
                    title: tr.with("timer.calm", &[]),
                    on: self.prefs.calm,
                    about: Some(tr.get("timer.calm_about").to_string()),
                }],
            )
            .with_bubble(CALM, Bubble::Hush)
            .in_band(Band::Quiet),
        ]
    }

    fn menu(&self, tr: &Tr) -> Vec<MenuItem> {
        if !self.prefs.on {
            return Vec::new();
        }
        let (key, title) = if self.clock.running() {
            (STOP, "timer.menu_stop")
        } else {
            (START, "timer.menu_start")
        };
        vec![MenuItem {
            key,
            title: tr.get(title).to_string(),
            glyph: Some(Glyph::Icon(Icon::Timer)),
            kind: MenuKind::Do,
            place: MenuPlace::Tools,
        }]
    }

    fn glance(&self, tr: &Tr) -> Option<Glance> {
        if !self.prefs.on {
            return None;
        }
        match self.clock {
            Clock::Running { .. } => {
                let left = self.left.unwrap_or(0);
                let words = if left < 60 {
                    tr.get("timer.glance_last_minute").to_string()
                } else {
                    let time = minutes(clock::minutes_up(left), tr);
                    tr.with("timer.glance_running", &[("time", &time)])
                };
                Some(Glance {
                    key: CARD,
                    icon: Icon::Timer,
                    figure: clock::face(left),
                    words,
                    // The user started it: nothing to tell until it ends.
                    priority: Priority::Ambient,
                    fresh: false,
                    stage: 0,
                })
            }
            Clock::Done { .. } => Some(Glance {
                key: DONE,
                icon: Icon::Check,
                figure: minutes(self.run_minutes(), tr),
                words: tr.get("timer.say_done").to_string(),
                priority: Priority::Notice,
                fresh: true,
                stage: 0,
            }),
            Clock::Idle => None,
        }
    }

    fn catalogue(&self, tr: &Tr) -> Vec<crate::module::CardInfo> {
        vec![crate::module::CardInfo {
            key: CARD,
            title: tr.get("timer.title").to_string(),
            about: tr.get("timer.card_about").to_string(),
            size: crate::module::pocket::Size::ONE,
        }]
    }

    fn cards(&self, tr: &Tr) -> Vec<Card> {
        if !self.prefs.on {
            return Vec::new();
        }
        let length = minutes(self.run_minutes(), tr);
        let (reading, detail, tone, urgency) = match self.clock {
            Clock::Running { .. } => (
                clock::face(self.left.unwrap_or(0)),
                tr.get("timer.running").to_string(),
                Tone::Active,
                0,
            ),
            Clock::Done { .. } => (
                tr.get("timer.reading_done").to_string(),
                tr.with("timer.done", &[("time", &length)]),
                Tone::Notice,
                DONE_URGENCY,
            ),
            Clock::Idle => (length, tr.get("timer.ready").to_string(), Tone::Calm, 0),
        };
        // − and + beside the length, or the time left; once it is over,
        // only the way to start again.
        let mut actions = vec![self.main_action(tr)];
        if !matches!(self.clock, Clock::Done { .. }) {
            actions.extend(self.steppers(tr));
        }
        // A ring filling as the time goes: empty while it waits, whole
        // once it rang.
        let gone = match (self.clock, self.left) {
            (Clock::Running { length, .. }, Some(left)) if length.as_secs() > 0 => {
                1.0 - left as f32 / length.as_secs() as f32
            }
            (Clock::Running { .. }, _) => 0.0,
            (Clock::Done { .. }, _) => 1.0,
            (Clock::Idle, _) => 0.0,
        };
        vec![Card {
            art: Art::gauge(Gauge::Ring {
                fill: gone.clamp(0.0, 1.0),
                label: String::new(),
            }),
            key: CARD,
            title: tr.get("timer.title").to_string(),
            reading,
            detail: Some(detail),
            tone,
            urgency,
            actions,
        }]
    }

    /// A card placed big: today's runs that came to their end, how much
    /// focus they made, the newest first, and the next run's length.
    fn card_more(&self, _key: ControlKey, tr: &Tr) -> Vec<Block> {
        if !self.prefs.on {
            return Vec::new();
        }
        let now = crate::daytime::now_secs();
        let today = crate::daytime::date_of(now);
        let runs: Vec<&(u64, u64)> = self
            .finished
            .iter()
            .rev()
            .filter(|(at, _)| crate::daytime::date_of(*at) == today)
            .collect();
        let total: u64 = runs.iter().map(|(_, m)| m).sum();
        let summary = match runs.len() {
            0 => tr.get("timer.more_none").to_string(),
            1 => tr.with("timer.more_one_run", &[("time", &minutes(total, tr))]),
            n => tr.with(
                "timer.more_runs",
                &[("n", &n.to_string()), ("time", &minutes(total, tr))],
            ),
        };
        let mut blocks = vec![Block::Facts(vec![
            Fact::new(tr.get("timer.more_today"), summary),
            Fact::new(tr.get("timer.more_next"), minutes(u64::from(self.next), tr)),
        ])];
        let rows: Vec<Row> = runs
            .iter()
            .enumerate()
            .map(|(i, (at, length))| Row {
                key: CARD.item(i as u32),
                title: tr.with("timer.more_run", &[("time", &minutes(*length, tr))]),
                detail: crate::daytime::of(*at).map(|time| {
                    let at = format!("{}:{:02}", time.hour, time.minute);
                    tr.with("timer.more_ended", &[("at", &at)])
                }),
                buttons: Vec::new(),
            })
            .collect();
        if !rows.is_empty() {
            blocks.push(Block::Rows(rows));
        }
        blocks
    }

    fn panel(&self, tr: &Tr) -> Option<Panel> {
        if !self.prefs.on {
            return None;
        }
        let mut blocks = Vec::new();
        let (figure, words, caption, left, running) = match (self.clock, self.left) {
            (Clock::Running { length, .. }, Some(left)) => {
                let words = if left < 60 {
                    tr.get("timer.say_last_minute").to_string()
                } else {
                    let time = minutes(clock::minutes_up(left), tr);
                    tr.with("timer.say_running", &[("time", &time)])
                };
                // Five minutes more can outrun the length it started with.
                let whole = length.as_secs().max(left).max(1);
                let share = left as f32 / whole as f32;
                (
                    clock::face(left),
                    words,
                    tr.get("timer.running"),
                    share,
                    true,
                )
            }
            (clock, _) => {
                let done = matches!(clock, Clock::Done { .. });
                if done {
                    blocks.push(Block::Say(tr.get("timer.say_done").to_string()));
                }
                let time = minutes(u64::from(self.next), tr);
                (
                    clock::face(u64::from(self.next) * 60),
                    tr.with("timer.say_idle", &[("time", &time)]),
                    tr.get("timer.ready"),
                    if done { 0.0 } else { 1.0 },
                    false,
                )
            }
        };
        let [less, more] = self.steppers(tr);
        blocks.push(Block::Dial(crate::module::ui::Dial {
            figure,
            words,
            caption: caption.to_string(),
            left,
            running,
            less: Some(less),
            more: Some(more),
            main: Some(self.main_action(tr)),
        }));
        Some(Panel {
            size: crate::module::SheetSize::wide(PANEL_WIDTH),
            title: tr.get("timer.title").to_string(),
            blocks,
            per_card: Vec::new(),
        })
    }

    fn quit(&mut self, host: &mut dyn Host) {
        self.clock.stop();
        self.express(host);
    }
}
