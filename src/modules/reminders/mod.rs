//! What is due in the Reminders app, on a card of the pocket: the most
//! pressing reminder ("Call the bakery, due 4 pm"), how many more are due
//! today, and a "Done" button that ticks it off in Reminders. The card
//! opens into the list of today's and late ones, each with its "Done",
//! and a line for the rest. Wibble gives
//! a nudge when one comes due, and is pleased when one is done. Over the
//! creature's head, a glance at the most pressing one: needed soon when it
//! comes due within 15 minutes or did in the last 30, worth a look when
//! later than that, ambient for the rest of today's.
//!
//! Off by default. Turning it on asks macOS for full access to the
//! reminders (the only time macOS asks); refused, the switch stays on, the
//! card says it cannot see them and the Settings page says how to allow
//! it. The incomplete reminders are read on a thread of its own (the
//! agenda's `kit`), when they change and every few minutes. The only thing
//! ever written is a reminder marked done, when the user asks.

mod read;
mod strings;

#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::access::{self, Permission};
use super::agenda::kit::{self, Access, ClockKeys, Entity, Feed, Kit, News};
use super::sensing;
use crate::i18n::{Strings, Tr};
use crate::module::ui::Check;
use crate::module::{
    Block, Card, CardAction, Control, ControlKey, Gesture, Glance, Host, Icon, Input, Link, Module,
    Page, Panel, Part, Priority, Row, Section, Shelf, Status, Tile, Tone, Value,
};

/// "Show what is due": the main switch.
const ON: ControlKey = ControlKey::new("on");
/// "Nudge me when one is due".
const NUDGE: ControlKey = ControlKey::new("nudge");
/// "Open Privacy & Security", while access is refused.
const OPEN_PRIVACY: ControlKey = ControlKey::new("open_privacy");
/// The "Done" of the card and of the panel's rows, its item naming the
/// reminder it ticks off ([`done_key`]).
const DONE: ControlKey = ControlKey::new("done");
/// A second "Done" this soon after one is the rest of a double click, not
/// a wish to tick off the next reminder too.
const DONE_AGAIN: Duration = Duration::from_millis(800);
/// The pocket's card.
const CARD: ControlKey = ControlKey::new("reminders");

/// A reminder due this soon (seconds) wants the pocket's free place.
const SOON: u64 = 15 * 60;
/// A reminder that came due this long ago (seconds) or less is still
/// news, needed soon; after that it is only late, worth a look.
const JUST_DUE: u64 = 30 * 60;
/// The longest reminder title on the card, in characters...
const TITLE_MAX: usize = 24;
/// ...and in the panel's list.
const ROW_TITLE_MAX: usize = 60;
/// How often the thread reads again without a change notice.
const EVERY: Duration = Duration::from_secs(3 * 60);

const CLOCK: ClockKeys = ClockKeys {
    am: "reminders.am",
    am_minutes: "reminders.am_minutes",
    pm: "reminders.pm",
    pm_minutes: "reminders.pm_minutes",
};

/// When a reminder is due.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Due {
    /// Seconds since the epoch; local midnight of its day when not timed.
    pub(crate) at: u64,
    /// It has a time of day, not only a day.
    pub(crate) timed: bool,
}

/// One incomplete reminder, as the thread read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Reminder {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) due: Option<Due>,
}

/// The "Done" of the reminder `id`, on its card or its row: its item is a
/// hash of the id, so a press ticks off the reminder it was shown for,
/// never the one that took its place (the list read again, a double
/// click). Pure.
pub(crate) fn done_key(id: &str) -> ControlKey {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    id.hash(&mut hasher);
    DONE.item(hasher.finish() as u32)
}

/// How a due reminder stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Standing {
    /// Its day is over (yesterday or before).
    Late,
    /// Its time today has passed.
    WasDue,
    /// Due later today, at a time.
    DueAt,
    /// Due today, no time.
    Today,
}

/// The card's matter: the most pressing reminder, and how many others.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Pressing<'a> {
    pub(crate) first: Option<(&'a Reminder, Standing)>,
    /// The others due today or late.
    pub(crate) more_today: usize,
    /// The rest: due after today, or never.
    pub(crate) later: usize,
}

/// How `reminder` stands at `now`, `None` when it is not due today or
/// late. `today` and `tomorrow` are the local midnights around now.
pub(crate) fn standing(
    reminder: &Reminder,
    now: u64,
    today: u64,
    tomorrow: u64,
) -> Option<Standing> {
    let due = reminder.due?;
    if due.at >= tomorrow {
        return None;
    }
    Some(match (due.timed, due.at < today, due.at <= now) {
        (_, true, _) => Standing::Late,
        (true, false, true) => Standing::WasDue,
        (true, false, false) => Standing::DueAt,
        (false, false, _) => Standing::Today,
    })
}

/// The most pressing of `list` at `now`: the first of [`due`]. Pure.
pub(crate) fn pressing(list: &[Reminder], now: u64, today: u64, tomorrow: u64) -> Pressing<'_> {
    let due = due(list, now, today, tomorrow);
    Pressing {
        first: due.first().copied(),
        more_today: due.len().saturating_sub(1),
        later: list.len() - due.len(),
    }
}

/// The ones of `list` due today or late at `now`, the most pressing
/// first: the late ones (the oldest first), then today's by time, then
/// today's without a time. Pure.
pub(crate) fn due(
    list: &[Reminder],
    now: u64,
    today: u64,
    tomorrow: u64,
) -> Vec<(&Reminder, Standing)> {
    let mut due: Vec<(&Reminder, Standing)> = list
        .iter()
        .filter_map(|r| standing(r, now, today, tomorrow).map(|s| (r, s)))
        .collect();
    due.sort_by_key(|(r, s)| {
        let late = matches!(s, Standing::Late | Standing::WasDue);
        (
            !late,
            *s == Standing::Today,
            r.due.map_or(0, |d| d.at),
            r.id.clone(),
        )
    });
    due
}

/// The reminders module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct RemindersPrefs {
    pub(crate) on: bool,
    /// A nudge when a reminder's time comes.
    pub(crate) nudge: bool,
}

impl Default for RemindersPrefs {
    fn default() -> Self {
        Self {
            on: false,
            nudge: true,
        }
    }
}

/// Opens a feed of reminders; `None` when the Mac must not be read.
type Open = Box<dyn Fn() -> Option<Box<dyn Feed<Vec<Reminder>>>>>;

pub struct Reminders {
    prefs: RemindersPrefs,
    /// What went wrong with the settings file, in the user's words.
    trouble: Option<String>,
    /// Why the last reminder could not be marked done.
    refused_done: Option<String>,
    open: Open,
    feed: Option<Box<dyn Feed<Vec<Reminder>>>>,
    access: Option<Access>,
    /// The reminders last read, less the ones being marked done.
    list: Option<Vec<Reminder>>,
    /// Reminders asked to be marked done, oldest first, until the thread answers.
    completing: Vec<String>,
    /// Timed reminders seen before their time, for the nudge.
    waiting: HashSet<String>,
    /// When "Done" last ticked one off.
    done_at: Option<Instant>,
    /// The time of the last tick, seconds since the epoch.
    now: u64,
    /// The cards and the panel they open, as the core last asked.
    shown_cards: (Vec<Card>, Option<Panel>),
    shown_glance: Option<Glance>,
}

impl Reminders {
    /// The module; nothing is read before it is turned on.
    pub fn new() -> Self {
        Self::with(Box::new(|| {
            sensing::may_watch().then(|| {
                Box::new(Kit::open(
                    "reminders",
                    Entity::Reminders,
                    EVERY,
                    read::reminders,
                    Some(read::complete),
                )) as Box<dyn Feed<Vec<Reminder>>>
            })
        }))
    }

    fn with(open: Open) -> Self {
        Self {
            prefs: RemindersPrefs::default(),
            trouble: None,
            refused_done: None,
            open,
            feed: None,
            access: None,
            list: None,
            completing: Vec::new(),
            waiting: HashSet::new(),
            done_at: None,
            now: 0,
            shown_cards: (Vec::new(), None),
            shown_glance: None,
        }
    }

    /// One tick at `now` (seconds since the epoch).
    fn tick(&mut self, now: u64, host: &mut dyn Host) {
        if !self.prefs.on {
            return;
        }
        if self.feed.is_none() {
            self.feed = (self.open)();
        }
        let news = self.feed.as_mut().map(|f| f.drain()).unwrap_or_default();
        let heard = !news.is_empty();
        for news in news {
            match news {
                News::Access(access) => {
                    if self.access != Some(access) {
                        self.access = Some(access);
                        if access != Access::Granted {
                            self.list = None;
                        }
                        self.tell_problem(host);
                        host.changed(Part::Settings);
                    }
                }
                News::Read(list) => self.read(list, now),
                News::Did(done) => self.did(done, host),
            }
        }
        if now == self.now && !heard {
            return;
        }
        self.now = now;
        self.nudge(host);
        self.refresh(host);
    }

    /// A new reading: the ones being marked done stay hidden.
    fn read(&mut self, mut list: Vec<Reminder>, now: u64) {
        list.retain(|r| !self.completing.contains(&r.id));
        let ids: HashSet<&str> = list.iter().map(|r| r.id.as_str()).collect();
        self.waiting.retain(|id| ids.contains(id.as_str()));
        for reminder in &list {
            if reminder.due.is_some_and(|d| d.timed && d.at > now) {
                self.waiting.insert(reminder.id.clone());
            }
        }
        self.list = Some(list);
    }

    /// The thread marked the oldest asked reminder done, or could not.
    fn did(&mut self, done: Result<(), String>, host: &mut dyn Host) {
        if !self.completing.is_empty() {
            self.completing.remove(0);
        }
        match done {
            Ok(()) => {
                host.gesture(Gesture::Done);
                if self.refused_done.take().is_some() {
                    self.tell_problem(host);
                }
            }
            Err(why) => {
                crate::log::warning!("a reminder could not be marked done: {why}");
                self.refused_done = Some(host.tr().with("reminders.not_done", &[("why", &why)]));
                self.tell_problem(host);
            }
        }
    }

    /// A nudge once when a reminder seen before its time comes due.
    fn nudge(&mut self, host: &mut dyn Host) {
        let now = self.now;
        let Some(list) = &self.list else {
            return;
        };
        let come: Vec<String> = list
            .iter()
            .filter(|r| r.due.is_some_and(|d| d.timed && d.at <= now))
            .filter(|r| self.waiting.contains(&r.id))
            .map(|r| r.id.clone())
            .collect();
        for id in &come {
            self.waiting.remove(id);
        }
        if !come.is_empty() && self.prefs.nudge {
            host.gesture(Gesture::Nudge);
        }
    }

    fn refresh(&mut self, host: &mut dyn Host) {
        let cards = (self.cards(host.tr()), self.panel(host.tr()));
        if cards != self.shown_cards {
            self.shown_cards = cards;
            host.changed(Part::Cards);
        }
        let glance = self.glance(host.tr());
        if glance != self.shown_glance {
            self.shown_glance = glance;
            host.changed(Part::Glance);
        }
    }

    /// Stops reading and forgets what was read.
    fn stop(&mut self) {
        self.feed = None;
        self.access = None;
        self.list = None;
        self.completing.clear();
        self.waiting.clear();
        self.refused_done = None;
    }

    /// The refusal first, then a reminder that could not be marked done,
    /// else what went wrong with the settings file.
    fn tell_problem(&self, host: &mut dyn Host) {
        let text = match (self.prefs.on, self.access) {
            (true, Some(Access::Refused)) => Some(host.tr().get("reminders.refused").to_string()),
            (true, Some(Access::NoApp)) => Some(host.tr().get("reminders.no_app").to_string()),
            _ => self.refused_done.clone().or_else(|| self.trouble.clone()),
        };
        host.problem(text);
    }

    fn save(&mut self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        self.trouble = saved.err().map(|why| {
            crate::log::warning!("the reminders settings were not saved: {why}");
            host.tr().with("reminders.unsaved", &[("why", &why)])
        });
        self.tell_problem(host);
        host.changed(Part::Settings);
    }

    /// A module showing a made-up list (two late, three due today, two
    /// for later) at 2 pm today, for the window snapshots: it reads
    /// nothing of this Mac.
    #[doc(hidden)]
    pub fn sample(french: bool) -> Self {
        let mut module = Self::with(Box::new(|| None));
        let now = sensing::now_secs();
        let today = kit::day_start(now, 0).unwrap_or(now - now % 86_400);
        let hour = |h: u64, m: u64| today + h * 3600 + m * 60;
        let reminder = |id: &str, en: &str, fr: &str, due: Option<Due>| Reminder {
            id: id.to_string(),
            title: if french { fr } else { en }.to_string(),
            due,
        };
        let timed = |at| Some(Due { at, timed: true });
        let day = |days: i32| kit::day_start(now, days).map(|at| Due { at, timed: false });
        module.prefs.on = true;
        module.access = Some(Access::Granted);
        module.now = hour(14, 0);
        module.list = Some(vec![
            reminder("plants", "Water the plants", "Arroser les plantes", day(-1)),
            reminder(
                "bakery",
                "Call the bakery",
                "Appeler la boulangerie",
                timed(hour(11, 30)),
            ),
            reminder(
                "parcel",
                "Pick up the parcel",
                "Retirer le colis",
                timed(hour(17, 0)),
            ),
            reminder(
                "lea",
                "Text Lea about Sunday",
                "Écrire à Léa pour dimanche",
                day(0),
            ),
            reminder(
                "bins",
                "Take the bins out",
                "Sortir les poubelles",
                timed(hour(19, 30)),
            ),
            reminder("tax", "Tax return", "Déclaration d’impôts", day(9)),
            reminder("book", "Return the library book", "Rendre le livre", None),
        ]);
        module
    }

    /// The card, in words, and the reminder its "Done" ticks off.
    fn card(&self, tr: &Tr) -> (Card, Option<String>) {
        let mut card = Card {
            art: Default::default(),
            key: CARD,
            title: tr.get("reminders.title").to_string(),
            reading: String::new(),
            detail: None,
            tone: Tone::Calm,
            urgency: 0,
            actions: Vec::new(),
        };
        match self.access {
            Some(Access::Refused | Access::NoApp) => {
                card.reading = tr.get("reminders.cannot_see").to_string();
                card.detail = Some(tr.get("reminders.cannot_detail").to_string());
                return (card, None);
            }
            Some(Access::Asking) => {
                card.reading = tr.get("reminders.asking").to_string();
                card.detail = Some(tr.with("reminders.asking_detail", &[]));
                return (card, None);
            }
            Some(Access::Granted) | None => {}
        }
        let Some(list) = &self.list else {
            card.reading = tr.get("reminders.looking").to_string();
            return (card, None);
        };
        let now = self.now;
        let today = kit::day_start(now, 0).unwrap_or(now);
        let tomorrow = kit::day_start(now, 1).unwrap_or(now + 24 * 3600);
        let found = pressing(list, now, today, tomorrow);
        card.detail = if found.more_today > 0 {
            let n = found.more_today.to_string();
            Some(tr.with("reminders.more_today", &[("n", &n)]))
        } else if found.later > 0 {
            let n = found.later.to_string();
            Some(tr.with("reminders.later", &[("n", &n)]))
        } else {
            None
        };
        let Some((first, standing)) = found.first else {
            card.reading = tr.get("reminders.nothing_due").to_string();
            return (card, None);
        };
        let title = kit::short(&first.title, TITLE_MAX);
        let title = if title.is_empty() {
            tr.get("reminders.untitled").to_string()
        } else {
            title
        };
        let at = first.due.map_or(now, |d| d.at);
        let clock = kit::clock(at, tr, &CLOCK);
        let yesterday = kit::day_start(now, -1).unwrap_or(0);
        card.reading = match standing {
            Standing::Late if at >= yesterday => {
                tr.with("reminders.since_yesterday", &[("title", &title)])
            }
            Standing::Late => tr.with("reminders.still_to_do", &[("title", &title)]),
            Standing::WasDue => {
                tr.with("reminders.was_due", &[("title", &title), ("time", &clock)])
            }
            Standing::DueAt => tr.with("reminders.due_at", &[("title", &title), ("time", &clock)]),
            Standing::Today => tr.with("reminders.today", &[("title", &title)]),
        };
        card.urgency = match standing {
            Standing::WasDue if now.saturating_sub(at) <= JUST_DUE => 2,
            Standing::DueAt if at - now <= SOON => 2,
            Standing::WasDue | Standing::Late => 1,
            _ => 0,
        };
        if card.urgency > 0 {
            card.tone = Tone::Notice;
        }
        card.actions = vec![CardAction::press(
            done_key(&first.id),
            tr.get("reminders.done").to_string(),
        )];
        (card, Some(first.id.clone()))
    }
}

impl Reminders {
    /// The ids of the reminders the card and the panel show now: today's
    /// and the late ones.
    fn shown(&self) -> Vec<String> {
        let Some(list) = &self.list else {
            return Vec::new();
        };
        let now = self.now;
        let today = kit::day_start(now, 0).unwrap_or(now);
        let tomorrow = kit::day_start(now, 1).unwrap_or(now + 24 * 3600);
        due(list, now, today, tomorrow)
            .into_iter()
            .map(|(r, _)| r.id.clone())
            .collect()
    }

    /// The opened card: today's and the late ones, each with its round
    /// check, the late ones tagged, then a line for the rest.
    fn check_blocks(&self, list: &[Reminder], tr: &Tr) -> Vec<Block> {
        let now = self.now;
        let today = kit::day_start(now, 0).unwrap_or(now);
        let tomorrow = kit::day_start(now, 1).unwrap_or(now + 24 * 3600);
        let yesterday = kit::day_start(now, -1).unwrap_or(0);
        let due = due(list, now, today, tomorrow);
        let mut blocks = Vec::new();
        if due.is_empty() {
            blocks.push(Block::Empty(tr.get("reminders.nothing_due").to_string()));
        } else {
            let late = tr.get("reminders.check_late").to_string();
            let checks = due
                .iter()
                .map(|(reminder, standing)| {
                    let title = kit::short(&reminder.title, ROW_TITLE_MAX);
                    let at = reminder.due.map_or(now, |d| d.at);
                    let clock = kit::clock(at, tr, &CLOCK);
                    let (detail, behind) = match standing {
                        Standing::Late if at >= yesterday => {
                            (Some(tr.get("reminders.check_yesterday").to_string()), true)
                        }
                        Standing::Late => (None, true),
                        Standing::WasDue => (
                            Some(tr.with("reminders.row_was_due", &[("time", &clock)])),
                            true,
                        ),
                        Standing::DueAt => (
                            Some(tr.with("reminders.row_due_at", &[("time", &clock)])),
                            false,
                        ),
                        Standing::Today => (Some(tr.get("reminders.row_today").to_string()), false),
                    };
                    Check {
                        key: done_key(&reminder.id),
                        title: if title.is_empty() {
                            tr.get("reminders.untitled").to_string()
                        } else {
                            title
                        },
                        detail,
                        late: behind.then(|| late.clone()),
                        done: Some(CardAction::press(
                            done_key(&reminder.id),
                            tr.get("reminders.done"),
                        )),
                    }
                })
                .collect();
            blocks.push(Block::Checks(checks));
        }
        let later = list.len() - due.len();
        if later > 0 {
            let n = later.to_string();
            blocks.push(Block::Empty(tr.with("reminders.panel_later", &[("n", &n)])));
        }
        blocks
    }

    /// The panel's list: today's and the late ones, each with its "Done",
    /// then a line for the rest.
    fn list_blocks(&self, list: &[Reminder], tr: &Tr) -> Vec<Block> {
        let now = self.now;
        let today = kit::day_start(now, 0).unwrap_or(now);
        let tomorrow = kit::day_start(now, 1).unwrap_or(now + 24 * 3600);
        let yesterday = kit::day_start(now, -1).unwrap_or(0);
        let due = due(list, now, today, tomorrow);
        let mut blocks = Vec::new();
        if due.is_empty() {
            blocks.push(Block::Empty(tr.get("reminders.nothing_due").to_string()));
        } else {
            let rows = due
                .iter()
                .map(|(reminder, standing)| {
                    let title = kit::short(&reminder.title, ROW_TITLE_MAX);
                    let at = reminder.due.map_or(now, |d| d.at);
                    let clock = kit::clock(at, tr, &CLOCK);
                    let detail = match standing {
                        Standing::Late if at >= yesterday => {
                            tr.get("reminders.row_yesterday").to_string()
                        }
                        Standing::Late => tr.get("reminders.row_late").to_string(),
                        Standing::WasDue => tr.with("reminders.row_was_due", &[("time", &clock)]),
                        Standing::DueAt => tr.with("reminders.row_due_at", &[("time", &clock)]),
                        Standing::Today => tr.get("reminders.row_today").to_string(),
                    };
                    Row {
                        key: done_key(&reminder.id),
                        title: if title.is_empty() {
                            tr.get("reminders.untitled").to_string()
                        } else {
                            title
                        },
                        detail: Some(detail),
                        buttons: vec![CardAction::press(
                            done_key(&reminder.id),
                            tr.get("reminders.done"),
                        )],
                    }
                })
                .collect();
            blocks.push(Block::Rows(rows));
        }
        let later = list.len() - due.len();
        if later > 0 {
            let n = later.to_string();
            blocks.push(Block::Empty(tr.with("reminders.panel_later", &[("n", &n)])));
        }
        blocks
    }
}

impl Default for Reminders {
    fn default() -> Self {
        Self::new()
    }
}

/// The width its opened card opens at: a check and its words a line.
const PANEL_WIDTH: f64 = 340.0;

impl Module for Reminders {
    fn id(&self) -> &'static str {
        "reminders"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("reminders.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<RemindersPrefs>();
        self.prefs = prefs;
        if let Some(why) = why {
            self.trouble = Some(host.tr().with("reminders.unreadable", &[("why", &why)]));
            self.tell_problem(host);
        }
        self.shown_cards = (self.cards(host.tr()), self.panel(host.tr()));
    }

    fn poll(&mut self, host: &mut dyn Host, _now: Instant) {
        self.tick(sensing::now_secs(), host);
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        match (input.key, input.value) {
            (ON, Value::Set(on)) => {
                if on == self.prefs.on {
                    return;
                }
                self.prefs.on = on;
                if on {
                    // macOS asks right away, while the user is looking.
                    self.feed = (self.open)();
                } else {
                    self.stop();
                }
            }
            (NUDGE, Value::Set(nudge)) => self.prefs.nudge = nudge,
            (OPEN_PRIVACY, Value::Press) => {
                access::open(Permission::Reminders);
                return;
            }
            (access::ALLOW, Value::Press) => {
                // macOS asks again from a new reader, while the user looks.
                if self.prefs.on {
                    self.feed = None;
                    self.feed = (self.open)();
                }
                return;
            }
            (key, Value::Press) if key.id == DONE.id => {
                // Only a reminder the card or the panel shows, the one the
                // press was for, and not twice in one double click.
                let Some(id) = self.shown().into_iter().find(|id| done_key(id) == key) else {
                    return;
                };
                let Some(feed) = self.feed.as_mut() else {
                    return;
                };
                if self.completing.contains(&id) {
                    return;
                }
                let at = Instant::now();
                if self
                    .done_at
                    .is_some_and(|done| at.saturating_duration_since(done) < DONE_AGAIN)
                {
                    return;
                }
                self.done_at = Some(at);
                feed.act(&id);
                self.completing.push(id.clone());
                if let Some(list) = &mut self.list {
                    list.retain(|r| r.id != id);
                }
                self.refresh(host);
                return;
            }
            _ => return,
        }
        self.save(host);
        self.refresh(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut controls = vec![Control::Switch {
            key: ON,
            title: tr.get("reminders.on").to_string(),
            on: self.prefs.on,
            about: Some(tr.with("reminders.on_about", &[])),
        }];
        // On and not heard from macOS yet: waiting, as its tile says.
        let state = self
            .prefs
            .on
            .then(|| self.access.map_or(access::Access::NotYet, access::of_kit));
        if self.prefs.on {
            if let Some(state) = state {
                controls.extend(access::controls(tr, Permission::Reminders, state));
            }
            controls.push(Control::Switch {
                key: NUDGE,
                title: tr.get("reminders.nudge").to_string(),
                on: self.prefs.nudge,
                about: Some(tr.with("reminders.nudge_about", &[])),
            });
        }
        controls.push(Control::card_link(tr));
        let tile = Tile {
            icon: Icon::Checklist,
            shelf: Shelf::Apps,
            status: Status::of(self.prefs.on, state == Some(access::Access::Granted)),
            permission: Some(access::words(tr, Permission::Reminders)),
        };
        vec![
            Section::new(Page::Services, tr.get("reminders.title"), controls)
                .with_main(ON)
                .with_tile(tile),
            access::section(
                tr,
                Permission::Reminders,
                state,
                tr.get("reminders.title"),
                Link::Service("reminders"),
            ),
        ]
    }

    fn glance(&self, tr: &Tr) -> Option<Glance> {
        if !self.prefs.on || self.access.is_some_and(|a| a != Access::Granted) {
            return None;
        }
        let list = self.list.as_ref()?;
        let now = self.now;
        let today = kit::day_start(now, 0).unwrap_or(now);
        let tomorrow = kit::day_start(now, 1).unwrap_or(now + 24 * 3600);
        let found = pressing(list, now, today, tomorrow);
        let (first, standing) = found.first?;
        // The card's reading says it best.
        let (card, _) = self.card(tr);
        let at = first.due.map_or(now, |d| d.at);
        let figure = match standing {
            Standing::DueAt | Standing::WasDue => kit::clock(at, tr, &CLOCK),
            Standing::Late | Standing::Today => (found.more_today + 1).to_string(),
        };
        let priority = match card.urgency {
            0 => Priority::Ambient,
            1 => Priority::Notice,
            _ => Priority::Soon,
        };
        Some(Glance {
            key: CARD,
            icon: Icon::Todo,
            figure,
            words: card.reading,
            priority,
            fresh: standing == Standing::WasDue && now.saturating_sub(at) <= JUST_DUE,
            stage: 0,
        })
    }

    fn catalogue(&self, tr: &Tr) -> Vec<crate::module::CardInfo> {
        vec![crate::module::CardInfo {
            key: CARD,
            title: tr.get("reminders.title").to_string(),
            about: tr.get("reminders.card_about").to_string(),
            size: crate::module::pocket::Size::ONE,
        }]
    }

    fn cards(&self, tr: &Tr) -> Vec<Card> {
        if !self.prefs.on {
            return Vec::new();
        }
        vec![self.card(tr).0]
    }

    /// A card placed big: the reminders due, as its panel lists them.
    fn card_more(&self, _key: ControlKey, tr: &Tr) -> Vec<Block> {
        // A big card lists them: the checks are the opened card's.
        let panel = self.panel(tr).map(|panel| Panel {
            blocks: match &self.list {
                Some(list) if self.access != Some(Access::Refused) => self.list_blocks(list, tr),
                _ => panel.blocks,
            },
            ..panel
        });
        crate::module::more_from_panel(panel, &self.cards(tr))
    }

    fn panel(&self, tr: &Tr) -> Option<Panel> {
        if !self.prefs.on {
            return None;
        }
        let title = tr.get("reminders.title").to_string();
        let blocks = match (self.access, &self.list) {
            (Some(Access::Refused), _) => vec![
                Block::Say(tr.get("reminders.refused").to_string()),
                Block::Buttons(vec![CardAction::press(
                    OPEN_PRIVACY,
                    tr.get("reminders.open_privacy"),
                )]),
            ],
            (Some(Access::NoApp), _) => vec![Block::Say(tr.get("reminders.no_app").to_string())],
            (Some(Access::Asking), _) => {
                vec![Block::Empty(tr.with("reminders.asking_detail", &[]))]
            }
            (_, None) => vec![Block::Empty(tr.get("reminders.looking").to_string())],
            (_, Some(list)) => self.check_blocks(list, tr),
        };
        Some(Panel {
            title,
            blocks,
            size: crate::module::SheetSize::wide(PANEL_WIDTH),
            per_card: Vec::new(),
        })
    }
}
