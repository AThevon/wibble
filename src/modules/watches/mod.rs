//! Watches: "tell me when X happens". The user sets a rule from a fixed
//! catalog (`module::watch`): a coding agent's quota at 98 %, the battery
//! charged to 80 %, less than 10 GB on the disk, a meeting in five
//! minutes, 5 pm with a few words. It is checked in code on what the
//! other modules read already (their readings, gathered with the survey),
//! never by an engine: no AI cost, no permission, nothing sent. A watch
//! tells once and ends, or every time its condition comes back after it
//! went away.
//!
//! One card for the pocket ("watches"): how many are set, the last one
//! that fired; it opens into the list (each watch removable, what was
//! told kept until cleared) and the form that sets one without the AI:
//! a condition, its parameters, once or every time. Another module sets
//! one with [`watch::ADD`] and the rule's JSON, read again strictly.
//!
//! A watch that fires holds an alert (`Host::alert`): the creature calls
//! for attention and says what happened in a bubble that stays until the
//! user clicks it, whatever "How it tells you" says: they asked for this
//! one. Several at once make one bubble ("and 2 more, in the Watches
//! card"), one click sees them all. An alert that fires while the user
//! is away (`away.rs`: the session locked, the display asleep, the input
//! still for long) waits, and plays whole at their return; once its
//! bubble is out, only a locked session or a display asleep takes it
//! back in, never a still keyboard (someone reading is there). Told
//! late, it says so, and a meeting is said as it stands then. While a
//! watch is set or an alert waits, one small thread asks the window
//! server those three things every few seconds.
//!
//! The watches and what they told are kept in its settings. A launch
//! makes nothing up: an event (the network back, a call over) needs its
//! first half seen while Wibble runs, a clock time missed by more than an
//! hour is only kept in the trace (`engine.rs`).

mod away;
pub mod engine;
mod form;
mod strings;
pub mod words;

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::i18n::{Strings, Tr};
use crate::module::watch::{self, Condition, Kind, Repeat, Rule, Window};
use crate::module::{
    Alert, Block, Call, Card, CardAction, Control, ControlKey, Host, Icon, Input, Module, Page,
    Panel, Part, Piece, Row, Section, Sentence, SheetSize, Shelf, Status, Tile, Tone, Value,
};
use crate::modules::sensing::{self, Sampler, Watcher};
use away::{Away, Look};
use engine::{Fire, Now, Seen, Watch};
use form::{Choice, Form};

/// "Watch what you ask for".
const ON: ControlKey = ControlKey::new("on");
/// "A small sign now and then until you have seen it".
const NUDGE: ControlKey = ControlKey::new("nudge");
/// The alert was seen: a click on the creature or on its bubble.
const SEEN: ControlKey = ControlKey::new("seen");
/// The pocket's card.
const CARD: ControlKey = ControlKey::new("watches");
/// "+ Tell me when…": on to the choice of a condition.
const NEW: ControlKey = ControlKey::new("new");
/// Back to the list from the choice.
const CANCEL: ControlKey = ControlKey::new("cancel");
/// A condition chosen: its place in `Kind::ALL`.
const CHOOSE: ControlKey = ControlKey::new("choose");
/// The rule's main number, a step down and up.
const LESS: ControlKey = ControlKey::new("less");
const MORE: ControlKey = ControlKey::new("more");
/// A clock watch, an hour earlier and later.
const HOUR_LESS: ControlKey = ControlKey::new("hour_less");
const HOUR_MORE: ControlKey = ControlKey::new("hour_more");
/// One option of one of the rule's choices: [`option_key`].
const OPTION: ControlKey = ControlKey::new("option");
/// A clock watch's message.
const TEXT: ControlKey = ControlKey::new("text");
/// Once (item 0) or every time (item 1).
const REPEAT: ControlKey = ControlKey::new("repeat");
/// Sets the rule being made.
const SET: ControlKey = ControlKey::new("set");
/// Back to the choice from a rule being made.
const BACK: ControlKey = ControlKey::new("back");
/// Removes a watch: its id.
const REMOVE: ControlKey = ControlKey::new("remove");
/// Clears what was told.
const CLEAR: ControlKey = ControlKey::new("clear");
/// A line of what was told (nothing to press).
const TOLD: ControlKey = ControlKey::new("told");
/// A set watch opened to change it: its id.
const EDIT: ControlKey = ControlKey::new("edit");

/// Its sheet's width, as drawn for it: a sentence a watch.
const SHEET_WIDTH: f64 = 340.0;

/// The most watches kept.
const MOST: usize = watch::MOST;
/// The most lines of what was told.
const TRACE: usize = 20;
/// A survey this often while a watch reads a module: the readings are
/// what the modules hold already, nothing is read from the Mac for it.
const EVERY: Duration = Duration::from_secs(5);
/// And this often while its panel shows what reads now.
const LIVE: Duration = Duration::from_secs(1);
/// Two checks further apart than this: the Mac slept in between.
const GAP: u64 = 90;
/// What fired and was not seen is still news this long after, in seconds.
const NEWS_FOR: u64 = 24 * 3600;
/// How often the user's presence is looked at while it matters: three
/// cheap questions to the window server.
const LOOK_EVERY: Duration = Duration::from_secs(3);
/// Input still this long is the user away, in minutes, unless
/// `WIBBLE_AWAY_MINUTES` says otherwise (0: only the lock and the sleep).
const AWAY_MINUTES: u64 = 5;
/// An alert said this long after its watch fired says when that was, in
/// seconds: "it is" would no longer be true.
const LATE: u64 = 5 * 60;
/// The options of a choice are numbered within sixteen.
const OPTIONS: u32 = 16;

/// The key of option `index` of `choice`.
fn option_key(choice: Choice, index: usize) -> ControlKey {
    let place = Choice::ALL.iter().position(|c| *c == choice).unwrap_or(0);
    OPTION.item(place as u32 * OPTIONS + index as u32)
}

/// The watches' settings: the watches and what they told are kept as
/// JSON values, each read on its own, so one that cannot be read does not
/// take the others with it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct WatchesPrefs {
    pub(crate) on: bool,
    /// A small sign now and then while an alert is not seen.
    pub(crate) nudge: bool,
    /// The id the next watch takes.
    pub(crate) next_id: u32,
    pub(crate) watches: Vec<serde_json::Value>,
    /// What was told, the newest first.
    pub(crate) fired: Vec<serde_json::Value>,
}

impl Default for WatchesPrefs {
    fn default() -> Self {
        Self {
            on: true,
            nudge: true,
            next_id: 1,
            watches: Vec::new(),
            fired: Vec::new(),
        }
    }
}

/// How the creature calls for attention for a kind of watch: good news
/// cheered, a time or a meeting rung, the rest knocked on the glass.
pub(crate) fn call_of(kind: Kind) -> Call {
    match kind {
        Kind::MeetingIn | Kind::Clock => Call::Ring,
        Kind::BatteryCharged
        | Kind::NetworkBack
        | Kind::QuotaReset
        | Kind::AgentQuiet
        | Kind::FocusEnds
        | Kind::CallEnds => Call::Cheer,
        Kind::Quota
        | Kind::BatteryLow
        | Kind::DiskFree
        | Kind::CpuBusy
        | Kind::MacHot
        | Kind::NetworkLost => Call::Knock,
    }
}

/// A watch that fired, kept until cleared.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Fired {
    /// When, seconds since the epoch.
    at: u64,
    rule: Rule,
    /// What was read then ([`Fire::value`]).
    value: Option<String>,
    /// The user saw it.
    seen: bool,
    /// A clock time that passed while Wibble was closed.
    missed: bool,
    /// A meeting's start ([`Fire::due`]): what is said of it follows the
    /// time it is said at.
    due: Option<u64>,
}

impl Fired {
    fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "at": self.at,
            "rule": self.rule.to_value(),
            "value": self.value,
            "seen": self.seen,
            "missed": self.missed,
            "due": self.due,
        })
    }

    fn from_value(value: &serde_json::Value) -> Option<Fired> {
        let flag = |key: &str| value.get(key).and_then(|flag| flag.as_bool());
        Some(Fired {
            at: value.get("at")?.as_u64()?,
            rule: Rule::from_json(value.get("rule")?, 0)?,
            value: value
                .get("value")
                .and_then(|read| read.as_str())
                .map(str::to_string),
            seen: flag("seen").unwrap_or(true),
            missed: flag("missed").unwrap_or(false),
            due: value.get("due").and_then(|due| due.as_u64()),
        })
    }
}

/// What the list says once after a rule was set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Note {
    /// Its condition holds already.
    Already,
    /// The same condition is watched already.
    Same,
    /// No room for one more.
    Full,
}

/// What setting a rule came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Set,
    Noted(Note),
}

/// The time, seconds since the epoch: the system's, or a test's.
type Wall = Box<dyn Fn() -> u64>;

pub struct Watches {
    on: bool,
    nudge: bool,
    /// The number of the alert held: a new one for each new thing told.
    serial: u32,
    /// Whether the user is there to see an alert.
    away: Away,
    /// The alert was handed out while the user was there: its bubble is
    /// out, a still keyboard no longer takes it back.
    out: bool,
    looks: Watcher<Look>,
    /// The alert the core was last handed.
    held: Option<Alert>,
    watches: Vec<Watch>,
    /// What was told, the newest first.
    fired: Vec<Fired>,
    next_id: u32,
    /// Where the panel stands.
    form: Form,
    note: Option<Note>,
    /// The clock watch just set: its message may still come (the box
    /// saves as it loses the keyboard, after the button's press).
    just_set: Option<u32>,
    /// The watch the rule being made changes, when one was opened.
    editing: Option<u32>,
    /// What the modules read at the last survey; `None` before the first.
    seen: Option<Seen>,
    /// The modules' names at the last survey, by id.
    names: Vec<(&'static str, String)>,
    /// A survey was asked for and not read yet.
    asked: bool,
    asked_at: Option<Instant>,
    wall: Wall,
    /// The time of the last check.
    now: u64,
    /// Its panel was open at the last poll.
    open: bool,
    /// What the core was last told, to say only what changed.
    shown_cards: (Vec<Card>, Option<Panel>),
    shown_settings: Vec<Section>,
}

impl Watches {
    /// The module, with `WIBBLE_AWAY_MINUTES` (default 5; 0: only a
    /// locked session or a display asleep count the user away).
    pub fn new() -> Self {
        let looks = Watcher::new(|| {
            sensing::may_watch()
                .then(|| Sampler::every("watches", Duration::ZERO, LOOK_EVERY, away::look))
        });
        let after = sensing::minutes_from_env("AWAY_MINUTES", AWAY_MINUTES) * 60;
        Self::with(crate::daytime::now_secs, looks, after)
    }

    /// The module on a clock of the caller's (seconds since the epoch),
    /// the user always there: for tests and snapshots.
    #[doc(hidden)]
    pub fn with_clock(wall: impl Fn() -> u64 + 'static) -> Self {
        Self::with(wall, Watcher::new(|| None), AWAY_MINUTES * 60)
    }

    fn with(wall: impl Fn() -> u64 + 'static, looks: Watcher<Look>, away_after: u64) -> Self {
        let now = wall();
        Self {
            on: true,
            nudge: true,
            serial: 0,
            away: Away::new(away_after),
            out: false,
            looks,
            held: None,
            watches: Vec::new(),
            fired: Vec::new(),
            next_id: 1,
            form: Form::List,
            note: None,
            just_set: None,
            editing: None,
            seen: None,
            names: Vec::new(),
            asked: false,
            asked_at: None,
            wall: Box::new(wall),
            now,
            open: false,
            shown_cards: (Vec::new(), None),
            shown_settings: Vec::new(),
        }
    }

    fn save(&self, host: &mut dyn Host) {
        let prefs = WatchesPrefs {
            on: self.on,
            nudge: self.nudge,
            next_id: self.next_id,
            watches: self.watches.iter().map(Watch::to_value).collect(),
            fired: self.fired.iter().map(Fired::to_value).collect(),
        };
        let saved = host.prefs().write(&prefs);
        match saved {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the watches were not saved: {why}");
                let text = host.tr().with("watches.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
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
    }

    /// Takes what the survey says the modules read now.
    fn look(&mut self, host: &dyn Host) {
        let Some(survey) = host.survey() else {
            return;
        };
        self.seen = Some(Seen::of(survey));
        self.names = survey
            .modules
            .iter()
            .map(|module| (module.id, module.name.clone()))
            .collect();
    }

    /// Checks the watches that read a module (`sourced`) or the clock's,
    /// at `now`: what fired goes to `fires`, a watch that told once ends.
    /// True when something to keep changed.
    fn check(&mut self, sourced: bool, now: u64, fires: &mut Vec<(Rule, Fire)>) -> bool {
        let had = self.seen.is_some();
        let seen = self.seen.take().unwrap_or_default();
        let mut dirty = false;
        let mut over = Vec::new();
        for watch in &mut self.watches {
            if watch.rule.source().is_some() != sourced {
                continue;
            }
            let before = (watch.armed, watch.kept().cloned());
            match watch.step(&seen, now) {
                Some(fire) => {
                    if watch.rule.repeat == Repeat::Once {
                        over.push(watch.id);
                    }
                    fires.push((watch.rule.clone(), fire));
                    dirty = true;
                }
                None => dirty |= before != (watch.armed, watch.kept().cloned()),
            }
        }
        self.watches.retain(|watch| !over.contains(&watch.id));
        if had {
            self.seen = Some(seen);
        }
        dirty
    }

    /// What fired goes in the trace, the newest first, and makes one new
    /// alert for them all, however many: even with its panel open (the
    /// user may be in the form, or looking elsewhere), the alert comes
    /// once the pocket is shut. A missed clock time is only kept.
    fn tell(&mut self, fires: Vec<(Rule, Fire)>) {
        let mut news = false;
        for (rule, fire) in fires {
            let seen = fire.missed;
            news |= !seen;
            let clock = rule.when.kind() == Kind::Clock;
            self.fired.insert(
                0,
                Fired {
                    // A clock watch found late (the Mac slept) is noted
                    // at its own time.
                    at: fire.due.filter(|_| clock).unwrap_or(self.now),
                    rule,
                    value: fire.value,
                    seen,
                    missed: fire.missed,
                    due: fire.due.filter(|_| !clock),
                },
            );
        }
        trim(&mut self.fired);
        if news {
            self.serial = self.serial.wrapping_add(1).max(1);
        }
    }

    /// Whether the alert is kept back now: the user away as it comes, or,
    /// its bubble out already, the session locked or the display asleep.
    fn kept_back(&self) -> bool {
        if self.out {
            self.away.is_out()
        } else {
            self.away.is_away()
        }
    }

    /// The alert to hold now: the last thing told and not seen, in the
    /// creature's voice, and how many more wait in the card; none while
    /// it is kept back (it waits for the user's return, then plays
    /// whole). Said late, it says when it was, without the voice's "just
    /// now".
    fn alert(&self, tr: &Tr) -> Option<Alert> {
        if !self.on || self.kept_back() {
            return None;
        }
        let mut unseen = self.fired.iter().filter(|fired| !fired.seen);
        let first = unseen.next()?;
        let more = unseen.count();
        let call = call_of(first.rule.when.kind());
        // A whole sentence, whatever the user wrote as a message.
        let mut what = Self::told(first, self.now, tr);
        if !what.ends_with(['.', '!', '?', '…']) {
            what.push('.');
        }
        let late = self.now.saturating_sub(first.at) >= LATE;
        let mut text = match (late, first.due, &first.rule.when) {
            // A meeting says where it stands; a clock, "it was".
            (true, Some(_), _) | (true, _, Condition::Clock { .. }) => what,
            (true, None, _) => {
                let time = words::time(words::minute_at(first.at), tr);
                tr.with("watches.say_late", &[("what", &what), ("time", &time)])
            }
            (false, ..) => {
                let frame = match call {
                    Call::Knock => "watches.say",
                    Call::Cheer => "watches.say_good",
                    Call::Ring => "watches.say_time",
                };
                tr.with(frame, &[("what", &what)])
            }
        };
        match more {
            0 => {}
            1 => text = format!("{text} {}", tr.get("watches.say_more_one")),
            n => {
                let more = tr.with("watches.say_more", &[("n", &n.to_string())]);
                text = format!("{text} {more}");
            }
        }
        Some(Alert {
            serial: self.serial,
            text,
            call,
            renudge: self.nudge,
            seen: SEEN,
        })
    }

    /// Hands the core the alert to hold, when it is not the one it has.
    fn hold(&mut self, host: &mut dyn Host) {
        let alert = self.alert(host.tr());
        self.out = alert.is_some();
        if alert != self.held {
            self.held.clone_from(&alert);
            host.alert(alert);
        }
    }

    /// Sets `rule`, read again as any rule is: not twice the same
    /// condition (the one there takes its "once" or "every time"), not
    /// past [`MOST`].
    fn add(&mut self, rule: Rule, host: &mut dyn Host) -> Outcome {
        if let Some(same) = self.watches.iter_mut().find(|w| w.rule.when == rule.when) {
            if same.rule.repeat != rule.repeat {
                same.rule.repeat = rule.repeat;
                self.save(host);
            }
            return Outcome::Noted(Note::Same);
        }
        if self.watches.len() >= MOST {
            return Outcome::Noted(Note::Full);
        }
        self.look(host);
        let seen = self.seen.clone().unwrap_or_default();
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let clock = rule.when.kind() == Kind::Clock;
        let (watch, already) = Watch::set(id, rule, &seen, self.now);
        self.watches.push(watch);
        self.just_set = clock.then_some(id);
        // Its module is read at the next poll.
        self.asked_at = None;
        self.save(host);
        if already {
            Outcome::Noted(Note::Already)
        } else {
            Outcome::Set
        }
    }

    /// Everything told is seen. True when something was not.
    fn see_all(&mut self) -> bool {
        let unseen = self.fired.iter().any(|fired| !fired.seen);
        for fired in &mut self.fired {
            fired.seen = true;
        }
        unseen
    }

    /// The rule being made, while the form is on it.
    fn draft(&mut self) -> Option<&mut Rule> {
        match &mut self.form {
            Form::Edit(rule) => Some(rule),
            _ => None,
        }
    }

    /// The next full hour: where a new clock watch starts.
    fn next_hour(&self) -> u16 {
        (words::minute_at(self.now) / 60 + 1) % 24 * 60
    }

    /// The name of the module `kind` reads, as the last survey gave it.
    fn source_name(&self, kind: Kind) -> Option<&str> {
        let source = kind.source()?;
        self.names
            .iter()
            .find(|(id, _)| *id == source)
            .map(|(_, name)| name.as_str())
    }

    /// What `when`'s module reads now ("now: 62%"), or that the watch
    /// waits for it ("waiting: Battery is off"); `None` when there is
    /// nothing to say, and before the first survey.
    fn standing(&self, when: &Condition, tr: &Tr) -> Option<String> {
        let seen = self.seen.as_ref()?;
        match engine::now_of(when, seen, self.now) {
            // Its module is off; or on, with nothing to read it on yet.
            Now::Off => Some(match self.source_name(when.kind()) {
                Some(module) if !seen.reads(when.kind()) => {
                    tr.with("watches.waiting", &[("module", module)])
                }
                _ => tr.get("watches.waiting_plain").to_string(),
            }),
            // The next meeting is not "now".
            now @ Now::Meeting { .. } => words::reading(when, &now, tr),
            now => words::reading(when, &now, tr)
                .map(|value| tr.with("watches.now", &[("value", &value)])),
        }
    }

    /// A watch's line under its phrase: "Once · now: 62%".
    fn detail(&self, watch: &Watch, tr: &Tr) -> String {
        let mut parts = vec![words::times(watch.rule.repeat, tr).to_string()];
        parts.extend(self.standing(&watch.rule.when, tr));
        if watch.waits_again() {
            parts.push(tr.get("watches.next").to_string());
        }
        parts.join(" · ")
    }

    /// What a watch that fired says, said at `now`: as it was when it
    /// fired, but for a meeting (how long is left before it starts, or
    /// that it began) and a clock time said late ("it was").
    fn told(fired: &Fired, now: u64, tr: &Tr) -> String {
        let late = now.saturating_sub(fired.at) >= LATE;
        let what = match (&fired.rule.when, fired.due) {
            (Condition::MeetingIn { .. }, Some(start)) => {
                words::meeting(fired.value.as_deref(), start, now, tr)
            }
            (Condition::Clock { at, text }, _) if late && !fired.missed => {
                words::clock_was(*at, text, tr)
            }
            _ => words::fired(&fired.rule, fired.value.as_deref(), tr),
        };
        if fired.missed {
            let what = what.trim_end_matches('.');
            tr.with("watches.missed", &[("what", what)])
        } else {
            what
        }
    }

    /// The watches, each a row; with its Remove button when `buttons`.
    fn watch_rows(&self, tr: &Tr, buttons: bool) -> Vec<Row> {
        self.watches
            .iter()
            .map(|watch| Row {
                key: REMOVE.item(watch.id),
                title: words::title(&watch.rule, tr),
                detail: Some(self.detail(watch, tr)),
                buttons: if buttons {
                    vec![CardAction::press(
                        REMOVE.item(watch.id),
                        tr.get("watches.remove"),
                    )]
                } else {
                    Vec::new()
                },
            })
            .collect()
    }

    /// What was told, each a row, the newest first.
    fn told_rows(&self, tr: &Tr) -> Vec<Row> {
        self.fired
            .iter()
            .enumerate()
            .map(|(i, fired)| Row {
                key: TOLD.item(i as u32),
                // As it was said then: its time is beside it.
                title: Self::told(fired, fired.at, tr),
                detail: Some(words::when(fired.at, self.now, tr)),
                buttons: Vec::new(),
            })
            .collect()
    }

    /// What a set watch's sentence says under it: what its module reads
    /// now, and that it tells next time.
    fn standing_line(&self, watch: &Watch, tr: &Tr) -> Option<String> {
        let mut parts: Vec<String> = self.standing(&watch.rule.when, tr).into_iter().collect();
        if watch.waits_again() {
            parts.push(tr.get("watches.next").to_string());
        }
        (!parts.is_empty()).then(|| parts.join(" · "))
    }

    /// `rule` as a sentence: "Tell when: battery charged to [80%] [once]".
    /// Being made (`live`), each pill changes its setting (a number between
    /// its minus and its plus, a choice to the next option); set, each pill
    /// opens the sentence to change it (`open`).
    fn pieces(&self, rule: &Rule, tr: &Tr, live: bool, open: Option<ControlKey>) -> Vec<Piece> {
        let when = &rule.when;
        let opens = || open.map(|key| CardAction::press(key, tr.get("watches.change")));
        let choices = form::choices(when);
        let next = |choice: Choice| {
            choices
                .iter()
                .find(|(c, ..)| *c == choice)
                .map(|(_, count, chosen)| option_key(choice, (chosen + 1) % (*count).max(1)))
        };
        let cycle = |text: String, choice: Choice, title: &str| Piece::Pill {
            text,
            press: if live {
                next(choice).map(|key| CardAction::press(key, title))
            } else {
                opens()
            },
            less: None,
            more: None,
        };
        let number = |text: String| {
            let stepper = |key: ControlKey, title: &'static str, up: bool| {
                CardAction::press(key, tr.get(title)).enabled(form::can_step(when, up))
            };
            Piece::Pill {
                text,
                press: if live { None } else { opens() },
                less: live.then(|| stepper(LESS, "watches.less", false)),
                more: live.then(|| stepper(MORE, "watches.more", true)),
            }
        };
        let summary = tr.get("watches.summary");
        let (lead, _) = summary.split_once("{what}").unwrap_or((summary, ""));
        let mut pieces = vec![Piece::Words(lead.trim_end().to_string())];
        for part in words::slots(tr.get(words::template(when))) {
            let piece = match part {
                Ok(text) => Piece::Words(text),
                Err(slot) => match (slot.as_str(), when) {
                    (
                        "tool",
                        Condition::Quota { tool, .. }
                        | Condition::QuotaReset { tool, .. }
                        | Condition::AgentQuiet { tool, .. },
                    ) => cycle(
                        tool.name().to_string(),
                        Choice::Tool,
                        tr.get("watches.change"),
                    ),
                    (
                        "pct",
                        Condition::Quota { percent, .. }
                        | Condition::BatteryLow { percent }
                        | Condition::BatteryCharged { percent }
                        | Condition::CpuBusy { percent, .. },
                    ) => number(words::percent(percent, tr)),
                    ("gb", Condition::DiskFree { gb }) => number(words::gb(gb, tr)),
                    ("n", Condition::MeetingIn { minutes }) => number(words::minutes(minutes, tr)),
                    (
                        "n",
                        Condition::AgentQuiet { minutes, .. } | Condition::CpuBusy { minutes, .. },
                    ) => cycle(
                        words::minutes(minutes, tr),
                        Choice::Minutes,
                        tr.get("watches.change"),
                    ),
                    ("time", Condition::Clock { at, .. }) => number(words::time(*at, tr)),
                    ("text", Condition::Clock { text, .. }) => Piece::Words(text.clone()),
                    _ => continue,
                },
            };
            pieces.push(piece);
        }
        if let Condition::Quota { window, .. } | Condition::QuotaReset { window, .. } = when {
            let key = match window {
                Window::Any => "watches.window.any",
                Window::FiveHours => "watches.window.five",
                Window::Week => "watches.window.week",
            };
            pieces.push(cycle(
                words::small(tr.get(key)),
                Choice::Window,
                tr.get("watches.change"),
            ));
        }
        let every = rule.repeat == Repeat::Every;
        pieces.push(Piece::Pill {
            text: words::small(words::times(rule.repeat, tr)),
            press: if live {
                Some(CardAction::press(
                    REPEAT.item(u32::from(!every)),
                    tr.get("watches.change"),
                ))
            } else {
                opens()
            },
            less: None,
            more: None,
        });
        pieces
    }

    /// The whole sentence, for VoiceOver.
    fn spoken(rule: &Rule, tr: &Tr) -> String {
        let what = words::rule(rule, tr);
        let said = tr.with("watches.summary", &[("what", &what)]);
        format!("{said} {}", words::times(rule.repeat, tr))
    }

    /// The sheet: a sentence a watch, the sentence to finish (the way to
    /// a new one), and what was told.
    fn list_blocks(&self, tr: &Tr) -> Vec<Block> {
        let mut blocks = Vec::new();
        if let Some(note) = self.note {
            blocks.push(Block::Say(match note {
                Note::Already => tr.get("watches.already").to_string(),
                Note::Same => tr.get("watches.same").to_string(),
                Note::Full => tr.with("watches.full", &[("n", &MOST.to_string())]),
            }));
        }
        if !self.watches.is_empty() {
            blocks.push(Block::Sentences(
                self.watches
                    .iter()
                    .map(|watch| Sentence {
                        key: REMOVE.item(watch.id),
                        pieces: self.pieces(&watch.rule, tr, false, Some(EDIT.item(watch.id))),
                        detail: self
                            .standing_line(watch, tr)
                            .map(|line| words::capital(&line)),
                        remove: Some(CardAction::press(
                            REMOVE.item(watch.id),
                            tr.get("watches.remove"),
                        )),
                        draft: false,
                        spoken: Self::spoken(&watch.rule, tr),
                    })
                    .collect(),
            ));
        }
        if self.watches.len() < MOST {
            blocks.extend(self.prompt_blocks(tr));
        }
        if !self.fired.is_empty() {
            blocks.push(Block::Label(tr.get("watches.told").to_string()));
            blocks.push(Block::Rows(self.told_rows(tr)));
            blocks.push(Block::Buttons(vec![CardAction::press(
                CLEAR,
                tr.get("watches.clear"),
            )]));
        }
        blocks
    }

    /// The sentence to finish: what can be watched now, a pill each (the
    /// conditions whose module reads, and the clock), and a line about the
    /// modules that are off.
    fn prompt_blocks(&self, tr: &Tr) -> Vec<Block> {
        let live: Vec<&str> = self
            .seen
            .as_ref()
            .map(|seen| seen.live.clone())
            .unwrap_or_default();
        let kinds = watch::available(&live);
        let suggestions = kinds
            .iter()
            .map(|kind| {
                let place = Kind::ALL.iter().position(|k| k == kind).unwrap_or(0);
                CardAction::press(CHOOSE.item(place as u32), words::pick(*kind, tr))
            })
            .collect();
        let mut blocks = vec![Block::Prompt {
            lead: tr.get("watches.when").to_string(),
            suggestions,
        }];
        // The modules that are off, each once, as the survey names them.
        let mut off: Vec<String> = Vec::new();
        for kind in Kind::ALL {
            if kinds.contains(&kind) {
                continue;
            }
            if let Some(name) = self.source_name(kind)
                && !off.iter().any(|known| known == name)
            {
                off.push(name.to_string());
            }
        }
        if !off.is_empty() {
            let modules = words::list(&off, tr);
            blocks.push(Block::Say(
                tr.with("watches.more_off", &[("modules", &modules)]),
            ));
        }
        blocks
    }

    /// The rule being made: its sentence, its pills lit; for a clock, the
    /// hour buttons and its message; then the button that sets it.
    fn edit_blocks(&self, rule: &Rule, tr: &Tr) -> Vec<Block> {
        let what = words::pick(rule.when.kind(), tr);
        let mut blocks = vec![
            Block::Label(what),
            Block::Sentences(vec![Sentence {
                key: SET,
                pieces: self.pieces(rule, tr, true, None),
                detail: self
                    .standing(&rule.when, tr)
                    .filter(|_| !matches!(rule.when, Condition::Clock { .. }))
                    .map(|now| words::capital(&now)),
                remove: None,
                draft: true,
                spoken: Self::spoken(rule, tr),
            }]),
        ];
        if let Condition::Clock { text, .. } = &rule.when {
            blocks.push(Block::Buttons(vec![
                CardAction::press(HOUR_LESS, tr.get("watches.hour_less")),
                CardAction::press(HOUR_MORE, tr.get("watches.hour_more")),
            ]));
            blocks.push(Block::Editor {
                key: TEXT,
                label: tr.get("watches.text").to_string(),
                hint: tr.get("watches.text_hint").to_string(),
                value: text.clone(),
                lines: 1,
                max: watch::TEXT_MAX,
            });
        }
        let already = self
            .seen
            .as_ref()
            .is_some_and(|seen| Watch::set(0, rule.clone(), seen, self.now).1);
        if already {
            blocks.push(Block::Say(tr.get("watches.already").to_string()));
        }
        blocks.push(Block::Buttons(vec![
            CardAction::press(SET, tr.get("watches.set")),
            CardAction::press(BACK, tr.get("watches.back")),
        ]));
        blocks
    }
}

/// Keeps the trace within [`TRACE`] lines: the oldest line seen goes
/// first, so one never seen is not pushed out by a watch that keeps
/// telling; only when none was seen does the oldest go.
fn trim(fired: &mut Vec<Fired>) {
    while fired.len() > TRACE {
        let oldest_seen = fired.iter().rposition(|fired| fired.seen);
        fired.remove(oldest_seen.unwrap_or(fired.len() - 1));
    }
}

impl Default for Watches {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for Watches {
    fn id(&self) -> &'static str {
        watch::MODULE
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("watches.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<WatchesPrefs>();
        self.on = prefs.on;
        self.now = (self.wall)();
        self.watches = prefs
            .watches
            .iter()
            .filter_map(Watch::from_value)
            .take(MOST)
            .collect();
        self.fired = prefs
            .fired
            .iter()
            .filter_map(Fired::from_value)
            .take(TRACE)
            .collect();
        // What fired long ago and was never seen is no news any more: it
        // stays in the trace.
        let now = self.now;
        for fired in &mut self.fired {
            fired.seen |= now.saturating_sub(fired.at) > NEWS_FOR;
        }
        // No two watches under one id, whatever the file says.
        let mut ids = std::collections::HashSet::new();
        self.watches.retain(|watch| ids.insert(watch.id));
        let past = self.watches.iter().map(|watch| watch.id).max().unwrap_or(0);
        self.next_id = prefs.next_id.max(past.wrapping_add(1)).max(1);
        if let Some(why) = why {
            let text = host.tr().with("watches.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
        self.nudge = prefs.nudge;
        // What is still news is told once at the first poll, in one alert.
        self.serial = 1;
        self.shown_cards = (self.cards(host.tr()), self.panel(host.tr()));
        self.shown_settings = self.settings(host.tr());
    }

    fn poll(&mut self, host: &mut dyn Host, now: Instant) {
        // The user's presence, looked at while there is something to
        // tell them or to watch for.
        let unseen = self.fired.iter().any(|fired| !fired.seen);
        let looking = self.on && (unseen || !self.watches.is_empty());
        for look in self.looks.readings(looking) {
            self.away.read(look.value);
        }
        let open = host.panel_open();
        let mut changed = false;
        let mut dirty = false;
        if open != self.open {
            self.open = open;
            if open {
                // Its list is under the user's eyes, and reads live.
                dirty |= self.see_all();
                self.asked_at = None;
            } else {
                self.form = Form::List;
                self.note = None;
                self.just_set = None;
            }
            changed = true;
        }
        if !self.on {
            if changed {
                self.refresh(host);
            }
            self.hold(host);
            return;
        }
        let secs = (self.wall)();
        if secs.saturating_sub(self.now) > GAP {
            for watch in &mut self.watches {
                watch.pause();
            }
        }
        let mut fires = Vec::new();
        if self.asked && host.survey().is_some() {
            self.asked = false;
            self.look(host);
            dirty |= self.check(true, secs, &mut fires);
            changed = true;
        }
        if secs != self.now {
            self.now = secs;
            dirty |= self.check(false, secs, &mut fires);
        }
        let reads = open || self.watches.iter().any(|w| w.rule.source().is_some());
        let every = if open { LIVE } else { EVERY };
        let due = self
            .asked_at
            .is_none_or(|at| now.saturating_duration_since(at) >= every);
        if reads && !self.asked && due {
            host.want_survey();
            self.asked = true;
            self.asked_at = Some(now);
        }
        if !fires.is_empty() {
            self.tell(fires);
            changed = true;
        }
        if dirty {
            self.save(host);
        }
        if changed || dirty {
            self.refresh(host);
        }
        self.hold(host);
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        self.now = (self.wall)();
        let just_set = self.just_set.take();
        match (input.key, input.value) {
            (ON, Value::Set(on)) => {
                if on == self.on {
                    return;
                }
                self.on = on;
                self.form = Form::List;
                self.note = None;
                self.save(host);
            }
            _ if !self.on => return,
            (NUDGE, Value::Set(nudge)) => {
                if nudge == self.nudge {
                    return;
                }
                self.nudge = nudge;
                self.save(host);
            }
            (SEEN, Value::Press) => {
                // One click sees them all.
                if !self.see_all() {
                    return;
                }
                self.save(host);
            }
            (watch::ADD, Value::Text(json)) => {
                let read = serde_json::from_str::<serde_json::Value>(&json)
                    .ok()
                    .and_then(|json| Rule::from_json(&json, words::minute_at(self.now)));
                let Some(rule) = read else {
                    return;
                };
                self.add(rule, host);
            }
            (NEW, Value::Press) => {
                self.form = Form::Pick;
                self.editing = None;
                self.note = None;
            }
            (CANCEL, Value::Press) | (BACK, Value::Press) => {
                self.form = Form::List;
                self.editing = None;
            }
            (key, Value::Press) if key.id == EDIT.id => {
                let Some(watch) = self.watches.iter().find(|watch| watch.id == key.item) else {
                    return;
                };
                self.form = Form::Edit(watch.rule.clone());
                self.editing = Some(watch.id);
                self.note = None;
            }
            (key, Value::Press) if key.id == CHOOSE.id => {
                let Some(kind) = Kind::ALL.get(key.item as usize) else {
                    return;
                };
                self.form = Form::Edit(Rule {
                    when: kind.first(self.next_hour()),
                    repeat: Repeat::Once,
                });
                self.editing = None;
                self.note = None;
            }
            (LESS, Value::Press) | (MORE, Value::Press) => {
                let up = input.key == MORE;
                let Some(rule) = self.draft() else {
                    return;
                };
                rule.when = form::stepped(&rule.when, up);
            }
            (HOUR_LESS, Value::Press) | (HOUR_MORE, Value::Press) => {
                let up = input.key == HOUR_MORE;
                let Some(rule) = self.draft() else {
                    return;
                };
                rule.when = form::hour_moved(&rule.when, up);
            }
            (key, Value::Press) if key.id == OPTION.id => {
                let choice = Choice::ALL.get((key.item / OPTIONS) as usize).copied();
                let (Some(choice), Some(rule)) = (choice, self.draft()) else {
                    return;
                };
                rule.when = form::chosen(&rule.when, choice, (key.item % OPTIONS) as usize);
            }
            (key, Value::Press) if key.id == REPEAT.id => {
                let Some(rule) = self.draft() else {
                    return;
                };
                rule.repeat = if key.item == 0 {
                    Repeat::Once
                } else {
                    Repeat::Every
                };
            }
            (TEXT, Value::Text(written)) => {
                let written = watch::tidy_text(&written);
                if let Some(Rule {
                    when: Condition::Clock { text, .. },
                    ..
                }) = self.draft()
                {
                    *text = written;
                } else if let Some(watch) = self
                    .watches
                    .iter_mut()
                    .find(|watch| Some(watch.id) == just_set)
                    && let Condition::Clock { text, .. } = &mut watch.rule.when
                {
                    // Written as the watch was set: it is that watch's.
                    *text = written;
                    self.save(host);
                } else {
                    return;
                }
            }
            (SET, Value::Press) => {
                let Form::Edit(rule) = std::mem::take(&mut self.form) else {
                    return;
                };
                // A watch opened to change it: the rule takes its place.
                if let Some(id) = self.editing.take() {
                    self.watches.retain(|watch| watch.id != id);
                }
                self.note = match self.add(rule, host) {
                    Outcome::Set => None,
                    Outcome::Noted(note) => Some(note),
                };
            }
            (key, Value::Press) if key.id == REMOVE.id => {
                let before = self.watches.len();
                self.watches.retain(|watch| watch.id != key.item);
                if self.watches.len() == before {
                    return;
                }
                self.note = None;
                self.save(host);
            }
            (CLEAR, Value::Press) => {
                if self.fired.is_empty() {
                    return;
                }
                self.fired.clear();
                self.save(host);
            }
            _ => return,
        }
        self.refresh(host);
        self.hold(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut controls = vec![Control::Switch {
            key: ON,
            title: tr.get("watches.on").to_string(),
            on: self.on,
            about: Some(tr.with("watches.on_about", &[])),
        }];
        if self.on {
            controls.push(Control::Say(tr.with("watches.how", &[])));
            controls.push(Control::Switch {
                key: NUDGE,
                title: tr.get("watches.nudge").to_string(),
                on: self.nudge,
                about: Some(tr.with("watches.nudge_about", &[])),
            });
            controls.push(Control::Say(tr.get("watches.needs").to_string()));
        }
        controls.push(Control::card_link(tr));
        let tile = Tile {
            icon: Icon::Bell,
            shelf: Shelf::Tools,
            status: Status::of(self.on, true),
            permission: None,
        };
        vec![
            Section::new(Page::Services, tr.get("watches.title"), controls)
                .with_main(ON)
                .with_tile(tile),
        ]
    }

    /// The watches set, for who would set one more.
    fn readings(&self) -> Vec<watch::Reading> {
        if !self.on {
            return Vec::new();
        }
        self.watches
            .iter()
            .map(|watch| watch::Reading::Watching(watch.rule.clone()))
            .collect()
    }

    fn catalogue(&self, tr: &Tr) -> Vec<crate::module::CardInfo> {
        vec![crate::module::CardInfo {
            key: CARD,
            title: tr.get("watches.title").to_string(),
            about: tr.get("watches.card_about").to_string(),
            size: crate::module::pocket::Size::ONE,
        }]
    }

    fn cards(&self, tr: &Tr) -> Vec<Card> {
        if !self.on {
            return Vec::new();
        }
        let count = match self.watches.len() {
            0 => tr.get("watches.none").to_string(),
            1 => tr.get("watches.one").to_string(),
            n => tr.with("watches.many", &[("n", &n.to_string())]),
        };
        let unseen = self.fired.iter().find(|fired| !fired.seen);
        let (reading, detail, tone, urgency) = match (unseen, self.fired.first()) {
            // What fired and was not seen yet: the card says it.
            (Some(fired), _) => (
                Self::told(fired, self.now, tr),
                words::when(fired.at, self.now, tr),
                Tone::Notice,
                2,
            ),
            (None, Some(last)) => {
                let time = words::time(words::minute_at(last.at), tr);
                let what = words::rule(&last.rule, tr);
                (
                    count,
                    tr.with("watches.card_last", &[("time", &time), ("what", &what)]),
                    Tone::Calm,
                    0,
                )
            }
            (None, None) => {
                let detail = match self.watches.first() {
                    Some(first) => words::title(&first.rule, tr),
                    None => tr.get("watches.card_hint").to_string(),
                };
                (count, detail, Tone::Calm, 0)
            }
        };
        vec![Card {
            art: Default::default(),
            key: CARD,
            title: tr.get("watches.title").to_string(),
            reading,
            detail: Some(detail),
            tone,
            urgency,
            actions: Vec::new(),
        }]
    }

    /// A card placed big: the watches and what was told, nothing to press.
    fn card_more(&self, _key: ControlKey, tr: &Tr) -> Vec<Block> {
        if !self.on {
            return Vec::new();
        }
        let mut blocks = Vec::new();
        if !self.watches.is_empty() {
            blocks.push(Block::Rows(self.watch_rows(tr, false)));
        }
        if !self.fired.is_empty() {
            blocks.push(Block::Label(tr.get("watches.told").to_string()));
            blocks.push(Block::Rows(self.told_rows(tr)));
        }
        blocks
    }

    fn panel(&self, tr: &Tr) -> Option<Panel> {
        if !self.on {
            return None;
        }
        let blocks = match &self.form {
            Form::Edit(rule) => self.edit_blocks(rule, tr),
            Form::Pick | Form::List => self.list_blocks(tr),
        };
        Some(Panel {
            size: SheetSize::wide(SHEET_WIDTH),
            title: tr.get("watches.title").to_string(),
            blocks,
            per_card: Vec::new(),
        })
    }
}
