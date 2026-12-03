//! The user's next event, from the Calendar app (which also carries the
//! Google, Exchange and other accounts added to macOS), on a card of the
//! pocket: "Design review in 12 min", "Free until 3 pm", "Nothing else
//! today". The card opens into the rest of today's events and the first
//! of tomorrow's, to read only. Wibble looks up (`Curious`) a few minutes before an event, once;
//! the calls module keeps it quiet during the meeting itself. Over the
//! creature's head, a glance at the next event within the hour (needed soon
//! in its last five minutes), else at the one going on or the free time
//! left (ambient).
//!
//! Off by default. Turning it on asks macOS for full access to the events
//! (the only time macOS asks); refused, the switch stays on, the card says
//! it cannot see the calendar and the Settings page says how to allow it.
//! Today's and tomorrow's events are read on a thread of its own
//! (`kit`), when the calendar changes and every few minutes. All-day events
//! only show as a detail; declined and cancelled ones never show. Nothing
//! is written, nothing leaves the Mac.

pub(crate) mod kit;
mod read;
mod strings;

#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::access::{self, Permission};
use super::sensing;
use crate::i18n::{Strings, Tr};
use crate::module::ui::{Day, DayEvent};
use crate::module::watch::Reading;
use crate::module::{
    Art, Block, Card, CardAction, Control, ControlKey, Drawings, Gauge, Gesture, Glance, Host,
    Icon, Input, Link, Module, Page, Panel, Part, PickStyle, Priority, Row, Section, Shelf, Status,
    Tile, Tone, Value,
};
use kit::{Access, ClockKeys, Entity, Feed, Kit, News};

/// How far ahead the card's track of hours reaches, in seconds.
const AHEAD: u64 = 4 * 3600;
/// "Show my next event": the main switch.
const ON: ControlKey = ControlKey::new("on");
/// "Remind me before an event".
const REMIND: ControlKey = ControlKey::new("remind");
/// "Open Privacy & Security", while access is refused.
const OPEN_PRIVACY: ControlKey = ControlKey::new("open_privacy");
/// The pocket's card.
const CARD: ControlKey = ControlKey::new("agenda");
/// A row of the panel's lists, its item its place.
const ROW: ControlKey = ControlKey::new("event");

/// The reminder leads offered, in minutes, in pick order; 0 is off.
const LEADS: [u32; 3] = [0, 5, 10];
/// An event this close (seconds) wants the pocket's free place.
const URGENT: u64 = 5 * 60;
/// An event this close (seconds) is told in minutes.
const SOON: u64 = 60 * 60;
/// The longest event title on the card, in characters...
const TITLE_MAX: usize = 24;
/// ...and in the panel's list.
const ROW_TITLE_MAX: usize = 60;
/// How many of tomorrow's events the panel shows.
const TOMORROW_ROWS: usize = 3;
/// The rows the panel lists at most, both days together, so it holds
/// whole without scrolling; today keeps one of them for tomorrow.
const PANEL_ROWS: usize = 5;
/// The meetings to come it gives as readings.
const MEETINGS_READ: usize = 5;
/// How often the thread reads again without a change notice.
const EVERY: Duration = Duration::from_secs(3 * 60);

const CLOCK: ClockKeys = ClockKeys {
    am: "agenda.am",
    am_minutes: "agenda.am_minutes",
    pm: "agenda.pm",
    pm_minutes: "agenda.pm_minutes",
};

/// The width its opened card opens at, and the hours it shows at least
/// and at most.
const PANEL_WIDTH: f64 = 360.0;
const DAY_LEAST_HOURS: u32 = 5;
const DAY_MOST_HOURS: u32 = 10;

/// The weekdays' names, Monday first.
const WEEKDAYS: [&str; 7] = [
    "agenda.weekday.0",
    "agenda.weekday.1",
    "agenda.weekday.2",
    "agenda.weekday.3",
    "agenda.weekday.4",
    "agenda.weekday.5",
    "agenda.weekday.6",
];

/// The day of the week of `date`, 0 for Monday (Sakamoto's method). Pure.
pub(crate) fn weekday(date: crate::daytime::Date) -> usize {
    const SHIFT: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut year = date.year;
    if date.month < 3 {
        year -= 1;
    }
    let month = date.month.clamp(1, 12) as usize;
    let sunday_first =
        (year + year / 4 - year / 100 + year / 400 + SHIFT[month - 1] + date.day as i32)
            .rem_euclid(7);
    ((sunday_first + 6) % 7) as usize
}

/// The hours a day shows for `events` (start and end, minutes of the
/// day) and `now`: from the hour of the first to the hour after the last,
/// `least` hours at least, within the day. Pure.
pub(crate) fn day_span(events: &[(u32, u32)], now: Option<u32>, least: u32) -> (u32, u32) {
    let mut first = now.unwrap_or(u32::MAX);
    let mut last = now.unwrap_or(0);
    for &(start, end) in events {
        first = first.min(start);
        last = last.max(end);
    }
    if first == u32::MAX {
        first = 9 * 60;
        last = 18 * 60;
    }
    let from = (first / 60) * 60;
    let mut to = last.div_ceil(60) * 60;
    if to < from + least * 60 {
        to = from + least * 60;
    }
    let to = to.min(24 * 60);
    let from = from.min(to.saturating_sub(least * 60));
    (from, to)
}

/// One event, as the thread read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Event {
    /// The item and its start: a repeated event has one per day.
    pub(crate) id: String,
    pub(crate) title: String,
    /// The calendar's name ("Work", "Home"); may be empty.
    pub(crate) calendar: String,
    /// The calendar's colour, as the user set it (red, green, blue).
    pub(crate) color: Option<[u8; 3]>,
    /// Seconds since the epoch.
    pub(crate) start: u64,
    pub(crate) end: u64,
    pub(crate) all_day: bool,
    /// Declined by the user, or cancelled.
    pub(crate) declined: bool,
}

/// What the card tells, before it is put in words.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Next<'a> {
    /// The next event starts within the hour, in `minutes` (0: now).
    Starts { event: &'a Event, minutes: u64 },
    /// An event is under way, and none starts within the hour.
    During(&'a Event),
    /// The next event today starts in more than an hour.
    FreeUntil(&'a Event),
    /// Nothing else today: tomorrow's first event, and today's all-day ones.
    DayDone {
        tomorrow: Option<&'a Event>,
        all_day: Vec<&'a Event>,
    },
}

/// What the card tells at `now`, from `events`; `tomorrow` is the local
/// midnight that ends today. Pure.
pub(crate) fn next(events: &[Event], now: u64, tomorrow: u64) -> Next<'_> {
    let mut timed: Vec<&Event> = events
        .iter()
        .filter(|e| !e.all_day && !e.declined)
        .collect();
    timed.sort_by(|a, b| (a.start, a.end, &a.id).cmp(&(b.start, b.end, &b.id)));
    let today: Vec<&Event> = timed
        .iter()
        .copied()
        .filter(|e| e.start < tomorrow && e.end > now)
        .collect();
    let upcoming = today.iter().copied().find(|e| e.start >= now);
    if let Some(event) = upcoming.filter(|e| e.start - now <= SOON) {
        let minutes = (event.start - now).div_ceil(60);
        return Next::Starts { event, minutes };
    }
    let during = today
        .iter()
        .copied()
        .filter(|e| e.start < now)
        .min_by_key(|e| e.end);
    if let Some(event) = during {
        return Next::During(event);
    }
    if let Some(event) = upcoming {
        return Next::FreeUntil(event);
    }
    let tomorrow_ends = tomorrow + 24 * 3600;
    let first_tomorrow = timed
        .iter()
        .copied()
        .find(|e| e.start >= tomorrow && e.start < tomorrow_ends);
    let all_day = events
        .iter()
        .filter(|e| e.all_day && !e.declined && e.start < tomorrow && e.end > now)
        .collect();
    Next::DayDone {
        tomorrow: first_tomorrow,
        all_day,
    }
}

/// The panel's two lists at `now`: what is left of today (all-day events
/// first, then the timed ones under way or to come, by start), and the
/// first [`TOMORROW_ROWS`] of tomorrow, all-day ones first. Declined
/// ones never show. `tomorrow` is the local midnight that ends today.
/// Pure.
pub(crate) fn days(events: &[Event], now: u64, tomorrow: u64) -> (Vec<&Event>, Vec<&Event>) {
    let tomorrow_ends = tomorrow + 24 * 3600;
    let mut shown: Vec<&Event> = events.iter().filter(|e| !e.declined).collect();
    shown.sort_by(|a, b| {
        (!a.all_day, a.start, a.end, &a.id).cmp(&(!b.all_day, b.start, b.end, &b.id))
    });
    let today = shown
        .iter()
        .copied()
        .filter(|e| e.start < tomorrow && e.end > now)
        .collect();
    let next = shown
        .iter()
        .copied()
        .filter(|e| e.start >= tomorrow && e.start < tomorrow_ends)
        .take(TOMORROW_ROWS)
        .collect();
    (today, next)
}

/// The agenda module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct AgendaPrefs {
    pub(crate) on: bool,
    /// Minutes before an event Wibble looks up: one of `LEADS`, 0 is off.
    pub(crate) remind: u32,
}

impl Default for AgendaPrefs {
    fn default() -> Self {
        Self {
            on: false,
            remind: 5,
        }
    }
}

impl AgendaPrefs {
    fn chosen(&self) -> usize {
        LEADS.iter().position(|&m| m == self.remind).unwrap_or(0)
    }

    /// The lead in seconds, `None` when off.
    fn lead(&self) -> Option<u64> {
        (self.remind > 0 && LEADS.contains(&self.remind)).then(|| u64::from(self.remind) * 60)
    }
}

/// Opens a feed of events; `None` when the Mac must not be read.
type Open = Box<dyn Fn() -> Option<Box<dyn Feed<Vec<Event>>>>>;

pub struct Agenda {
    prefs: AgendaPrefs,
    /// What went wrong with the settings file, in the user's words.
    trouble: Option<String>,
    open: Open,
    feed: Option<Box<dyn Feed<Vec<Event>>>>,
    /// What macOS lets Wibble see, once the thread said.
    access: Option<Access>,
    /// The events last read; `None` before the first reading.
    events: Option<Vec<Event>>,
    /// The events Wibble already looked up for.
    reminded: HashSet<String>,
    /// The time of the last tick, seconds since the epoch.
    now: u64,
    /// The cards and the panel they open, as the core last asked.
    shown_cards: (Vec<Card>, Option<Panel>),
    shown_glance: Option<Glance>,
}

impl Agenda {
    /// The module; nothing is read before it is turned on.
    pub fn new() -> Self {
        Self::with(Box::new(|| {
            sensing::may_watch().then(|| {
                Box::new(Kit::open(
                    "agenda",
                    Entity::Events,
                    EVERY,
                    read::events,
                    None,
                )) as Box<dyn Feed<Vec<Event>>>
            })
        }))
    }

    fn with(open: Open) -> Self {
        Self {
            prefs: AgendaPrefs::default(),
            trouble: None,
            open,
            feed: None,
            access: None,
            events: None,
            reminded: HashSet::new(),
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
                            self.events = None;
                        }
                        self.tell_problem(host);
                        host.changed(Part::Settings);
                    }
                }
                News::Read(events) => self.events = Some(events),
                News::Did(_) => {}
            }
        }
        if now == self.now && !heard {
            return;
        }
        self.now = now;
        self.look_up(host);
        self.refresh(host);
    }

    /// `Curious` once, `remind` minutes before an event.
    fn look_up(&mut self, host: &mut dyn Host) {
        let Some(lead) = self.prefs.lead() else {
            return;
        };
        let now = self.now;
        let Some(events) = &self.events else {
            return;
        };
        // Forget the events that are over.
        let live: HashSet<&str> = events
            .iter()
            .filter(|e| e.end > now)
            .map(|e| e.id.as_str())
            .collect();
        self.reminded.retain(|id| live.contains(id.as_str()));
        let due = events.iter().find(|e| {
            !e.all_day
                && !e.declined
                && e.start > now
                && e.start - now <= lead
                && !self.reminded.contains(&e.id)
        });
        if let Some(event) = due {
            self.reminded.insert(event.id.clone());
            host.gesture(Gesture::Curious);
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
        self.events = None;
        self.reminded.clear();
    }

    /// The refusal first, else what went wrong with the settings file.
    fn tell_problem(&self, host: &mut dyn Host) {
        let text = match (self.prefs.on, self.access) {
            (true, Some(Access::Refused)) => Some(host.tr().get("agenda.refused").to_string()),
            (true, Some(Access::NoApp)) => Some(host.tr().get("agenda.no_app").to_string()),
            _ => self.trouble.clone(),
        };
        host.problem(text);
    }

    fn save(&mut self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        self.trouble = saved.err().map(|why| {
            crate::log::warning!("the agenda settings were not saved: {why}");
            host.tr().with("agenda.unsaved", &[("why", &why)])
        });
        self.tell_problem(host);
        host.changed(Part::Settings);
    }

    /// A module showing a made-up day at 2 pm (a review under way, two
    /// more events and a birthday, then tomorrow's first three), for the
    /// window snapshots: it reads nothing of this Mac.
    #[doc(hidden)]
    pub fn sample(french: bool) -> Self {
        let mut module = Self::with(Box::new(|| None));
        let now = sensing::now_secs();
        let today = kit::day_start(now, 0).unwrap_or(now - now % 86_400);
        let tomorrow = kit::day_start(now, 1).unwrap_or(today + 86_400);
        let at = |day: u64, h: u64, m: u64| day + h * 3600 + m * 60;
        let (work, home) = if french {
            ("Travail", "Perso")
        } else {
            ("Work", "Home")
        };
        let event = |id: &str, title: (&str, &str), calendar: &str, start: u64, end: u64| Event {
            id: id.to_string(),
            title: if french { title.1 } else { title.0 }.to_string(),
            calendar: calendar.to_string(),
            start,
            end,
            all_day: false,
            declined: false,
            color: Some(if calendar == work {
                [0xB4, 0x8E, 0xF0]
            } else {
                [0x2E, 0xA2, 0x8C]
            }),
        };
        let birthday = Event {
            all_day: true,
            ..event(
                "birthday",
                ("Sam’s birthday", "Anniversaire de Sam"),
                home,
                today,
                tomorrow,
            )
        };
        module.prefs.on = true;
        module.access = Some(Access::Granted);
        module.now = at(today, 14, 0);
        module.events = Some(vec![
            event(
                "review",
                ("Design review", "Revue de design"),
                work,
                at(today, 13, 30),
                at(today, 14, 30),
            ),
            event(
                "sam",
                ("One-to-one with Sam", "Point avec Sam"),
                work,
                at(today, 16, 0),
                at(today, 16, 30),
            ),
            event(
                "climb",
                ("Climbing", "Escalade"),
                home,
                at(today, 18, 30),
                at(today, 20, 0),
            ),
            birthday,
            event(
                "standup",
                ("Team standup", "Point d’équipe"),
                work,
                at(tomorrow, 9, 30),
                at(tomorrow, 9, 45),
            ),
            event(
                "dentist",
                ("Dentist", "Dentiste"),
                home,
                at(tomorrow, 11, 0),
                at(tomorrow, 11, 45),
            ),
            event(
                "lunch",
                ("Lunch with Lea", "Déjeuner avec Léa"),
                home,
                at(tomorrow, 12, 30),
                at(tomorrow, 14, 0),
            ),
            event(
                "planning",
                ("Planning", "Planification"),
                work,
                at(tomorrow, 15, 0),
                at(tomorrow, 16, 0),
            ),
        ]);
        module
    }

    /// The panel's lists: what is left of today, then tomorrow's first.
    fn day_blocks(&self, events: &[Event], tr: &Tr) -> Vec<Block> {
        let now = self.now;
        let tomorrow = kit::day_start(now, 1).unwrap_or(now + 24 * 3600);
        let (today, next) = days(events, now, tomorrow);
        let row = |i: usize, event: &Event| {
            let when = if event.all_day {
                tr.get("agenda.row_all_day").to_string()
            } else if event.start < now {
                tr.with(
                    "agenda.row_until",
                    &[("time", &kit::clock(event.end, tr, &CLOCK))],
                )
            } else {
                kit::clock(event.start, tr, &CLOCK)
            };
            let title = kit::short(&event.title, ROW_TITLE_MAX);
            Row {
                key: ROW.item(i as u32),
                title: if title.is_empty() {
                    tr.get("agenda.untitled").to_string()
                } else {
                    title
                },
                detail: Some(with_calendar(when, event, tr)),
                buttons: Vec::new(),
            }
        };
        // What does not hold is said in a line under its day.
        let more = |hidden: usize, blocks: &mut Vec<Block>| {
            if hidden > 0 {
                let n = hidden.to_string();
                blocks.push(Block::Empty(tr.with("agenda.panel_more", &[("n", &n)])));
            }
        };
        let today_rows = today.len().min(PANEL_ROWS - usize::from(!next.is_empty()));
        let next_rows = next.len().min(PANEL_ROWS - today_rows);
        let mut blocks = vec![Block::Label(tr.get("agenda.panel_today").to_string())];
        if today.is_empty() {
            blocks.push(Block::Empty(tr.get("agenda.day_done").to_string()));
        } else {
            blocks.push(Block::Rows(
                today[..today_rows]
                    .iter()
                    .enumerate()
                    .map(|(i, e)| row(i, e))
                    .collect(),
            ));
            more(today.len() - today_rows, &mut blocks);
        }
        blocks.push(Block::Label(tr.get("agenda.panel_tomorrow").to_string()));
        if next.is_empty() {
            blocks.push(Block::Empty(tr.get("agenda.panel_free").to_string()));
        } else {
            let first = today.len();
            blocks.push(Block::Rows(
                next[..next_rows]
                    .iter()
                    .enumerate()
                    .map(|(i, e)| row(first + i, e))
                    .collect(),
            ));
            more(next.len() - next_rows, &mut blocks);
        }
        blocks
    }

    /// The opened card: today hour by hour, its events at their times
    /// and a line for now, today's all-day ones in a line, then
    /// tomorrow's first events.
    fn day_view(&self, events: &[Event], tr: &Tr) -> Vec<Block> {
        let now = self.now;
        let start = kit::day_start(now, 0).unwrap_or(now - now % 86_400);
        let tomorrow = kit::day_start(now, 1).unwrap_or(start + 86_400);
        let (today, next) = days(events, now, tomorrow);
        let minute = |at: u64| (at.saturating_sub(start) / 60).min(24 * 60) as u32;
        let title_of = |event: &Event| {
            let title = kit::short(&event.title, ROW_TITLE_MAX);
            if title.is_empty() {
                tr.get("agenda.untitled").to_string()
            } else {
                title
            }
        };
        let timed: Vec<&Event> = today.iter().copied().filter(|e| !e.all_day).collect();
        let all_day: Vec<&Event> = today.iter().copied().filter(|e| e.all_day).collect();
        let heading = tr.get("agenda.panel_today").to_string();
        let mut blocks = Vec::new();
        if timed.is_empty() {
            blocks.push(Block::Label(heading));
            blocks.push(Block::Empty(tr.get("agenda.day_done").to_string()));
        } else {
            let spans: Vec<(u32, u32)> = timed
                .iter()
                .map(|e| (minute(e.start.max(start)), minute(e.end)))
                .collect();
            let (from, to) = day_span(&spans, Some(minute(now)), DAY_LEAST_HOURS);
            let to = to.min(from + DAY_MOST_HOURS * 60);
            let hours = (from / 60..=to / 60)
                .map(|h| kit::clock(start + u64::from(h) * 3600, tr, &CLOCK))
                .collect();
            let day_events = timed
                .iter()
                .filter(|e| minute(e.start.max(start)) < to)
                .map(|event| {
                    let title = title_of(event);
                    let detail = (!event.calendar.is_empty())
                        .then(|| kit::short(&event.calendar, TITLE_MAX));
                    let span = tr.with(
                        "agenda.panel_span",
                        &[
                            ("title", &title),
                            ("start", &kit::clock(event.start, tr, &CLOCK)),
                            ("end", &kit::clock(event.end, tr, &CLOCK)),
                        ],
                    );
                    let spoken = match &detail {
                        Some(calendar) => format!("{span}, {calendar}"),
                        None => span,
                    };
                    DayEvent {
                        title,
                        detail,
                        start: minute(event.start.max(start)),
                        end: minute(event.end).max(minute(event.start.max(start)) + 15),
                        color: event.color,
                        spoken,
                    }
                })
                .collect();
            let date = crate::daytime::date_of(now).map_or(String::new(), |date| {
                tr.with(
                    "agenda.panel_date",
                    &[
                        ("weekday", tr.get(WEEKDAYS[weekday(date)])),
                        ("day", &date.day.to_string()),
                    ],
                )
            });
            blocks.push(Block::Day(Day {
                title: heading,
                date,
                from,
                to,
                hours,
                events: day_events,
                now: Some(minute(now)),
            }));
        }
        if !all_day.is_empty() {
            let titles: Vec<String> = all_day.iter().map(|e| title_of(e)).collect();
            blocks.push(Block::Say(tr.with(
                "agenda.panel_all_day",
                &[
                    ("when", tr.get("agenda.row_all_day")),
                    ("titles", &titles.join(", ")),
                ],
            )));
        }
        blocks.push(Block::Label(tr.get("agenda.panel_tomorrow").to_string()));
        if next.is_empty() {
            blocks.push(Block::Empty(tr.get("agenda.panel_free").to_string()));
        } else {
            let lines: Vec<String> = next
                .iter()
                .map(|event| {
                    let time = if event.all_day {
                        tr.get("agenda.row_all_day").to_string()
                    } else {
                        kit::clock(event.start, tr, &CLOCK)
                    };
                    tr.with(
                        "agenda.panel_line",
                        &[("time", &time), ("title", &title_of(event))],
                    )
                })
                .collect();
            blocks.push(Block::Say(lines.join("\n")));
        }
        blocks
    }

    /// The card's reading, detail and tone, and whether it is urgent.
    /// The next few hours as a track, the next meeting's block on it:
    /// how soon and how long, before a word is read. Nothing once the
    /// day is done or while the calendar cannot be read.
    fn hours_ahead(&self) -> Option<Gauge> {
        if matches!(
            self.access,
            Some(Access::Refused | Access::NoApp | Access::Asking)
        ) {
            return None;
        }
        let events = self.events.as_ref()?;
        let now = self.now;
        let tomorrow = kit::day_start(now, 1).unwrap_or(now + 24 * 3600);
        let share = |at: u64| at.saturating_sub(now) as f32 / AHEAD as f32;
        let (start, end) = match next(events, now, tomorrow) {
            Next::Starts { event, .. } | Next::FreeUntil(event) => (event.start, event.end),
            Next::During(event) => (now, event.end),
            Next::DayDone { .. } => return None,
        };
        Some(Gauge::Span {
            from: share(start).min(1.0),
            to: share(end.max(start)).min(1.0),
        })
    }

    fn words(&self, tr: &Tr) -> (String, Option<String>, Tone, u8) {
        match self.access {
            Some(Access::Refused | Access::NoApp) => {
                return (
                    tr.get("agenda.cannot_see").to_string(),
                    Some(tr.get("agenda.cannot_detail").to_string()),
                    Tone::Calm,
                    0,
                );
            }
            Some(Access::Asking) => {
                return (
                    tr.get("agenda.asking").to_string(),
                    Some(tr.with("agenda.asking_detail", &[])),
                    Tone::Calm,
                    0,
                );
            }
            Some(Access::Granted) | None => {}
        }
        let Some(events) = &self.events else {
            return (tr.get("agenda.looking").to_string(), None, Tone::Calm, 0);
        };
        let now = self.now;
        let tomorrow = kit::day_start(now, 1).unwrap_or(now + 24 * 3600);
        let clock = |at: u64| kit::clock(at, tr, &CLOCK);
        match next(events, now, tomorrow) {
            Next::Starts { event, minutes } => {
                let title = title(event, tr);
                let reading = if minutes == 0 {
                    tr.with("agenda.starts_now", &[("title", &title)])
                } else {
                    let time = tr.with("agenda.minutes", &[("m", &minutes.to_string())]);
                    tr.with("agenda.starts_in", &[("title", &title), ("time", &time)])
                };
                let detail = with_calendar(clock(event.start), event, tr);
                let urgent = event.start - now <= URGENT;
                let tone = if urgent { Tone::Notice } else { Tone::Calm };
                (reading, Some(detail), tone, if urgent { 2 } else { 0 })
            }
            Next::During(event) => {
                let title = title(event, tr);
                let reading = tr.with(
                    "agenda.until",
                    &[("title", &title), ("time", &clock(event.end))],
                );
                let detail = (!event.calendar.is_empty()).then(|| event.calendar.clone());
                (reading, detail, Tone::Calm, 0)
            }
            Next::FreeUntil(event) => {
                let reading = tr.with("agenda.free_until", &[("time", &clock(event.start))]);
                let detail = with_calendar(title(event, tr), event, tr);
                (reading, Some(detail), Tone::Calm, 0)
            }
            Next::DayDone { tomorrow, all_day } => {
                let detail = if let Some(first) = all_day.first() {
                    let title = title(first, tr);
                    if all_day.len() == 1 {
                        tr.with("agenda.all_day", &[("title", &title)])
                    } else if all_day.len() == 2 {
                        tr.with("agenda.all_day_one_more", &[("title", &title)])
                    } else {
                        let more = (all_day.len() - 1).to_string();
                        tr.with("agenda.all_day_more", &[("title", &title), ("n", &more)])
                    }
                } else if let Some(event) = tomorrow {
                    tr.with(
                        "agenda.tomorrow",
                        &[("time", &clock(event.start)), ("title", &title(event, tr))],
                    )
                } else {
                    tr.get("agenda.tomorrow_free").to_string()
                };
                (
                    tr.get("agenda.day_done").to_string(),
                    Some(detail),
                    Tone::Calm,
                    0,
                )
            }
        }
    }
}

impl Default for Agenda {
    fn default() -> Self {
        Self::new()
    }
}

/// An event's title for the card, short, or "An event" without one.
fn title(event: &Event, tr: &Tr) -> String {
    let title = kit::short(&event.title, TITLE_MAX);
    if title.is_empty() {
        tr.get("agenda.untitled").to_string()
    } else {
        title
    }
}

/// "`text`, Work", or `text` alone when the calendar has no name.
fn with_calendar(text: String, event: &Event, tr: &Tr) -> String {
    if event.calendar.is_empty() {
        return text;
    }
    let calendar = kit::short(&event.calendar, TITLE_MAX);
    tr.with(
        "agenda.and_calendar",
        &[("text", &text), ("calendar", &calendar)],
    )
}

impl Module for Agenda {
    fn id(&self) -> &'static str {
        "agenda"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("agenda.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<AgendaPrefs>();
        self.prefs = prefs;
        if let Some(why) = why {
            self.trouble = Some(host.tr().with("agenda.unreadable", &[("why", &why)]));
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
            (REMIND, Value::Pick(i)) => {
                let Some(&minutes) = LEADS.get(i) else {
                    return;
                };
                self.prefs.remind = minutes;
            }
            (OPEN_PRIVACY, Value::Press) => {
                access::open(Permission::Calendars);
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
            _ => return,
        }
        self.save(host);
        self.refresh(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        // On and not heard from macOS yet: waiting, as its tile says.
        let state = self
            .prefs
            .on
            .then(|| self.access.map_or(access::Access::NotYet, access::of_kit));
        let mut controls = vec![Control::Switch {
            key: ON,
            title: tr.get("agenda.on").to_string(),
            on: self.prefs.on,
            about: Some(tr.with("agenda.on_about", &[])),
        }];
        if self.prefs.on {
            if let Some(state) = state {
                controls.extend(access::controls(tr, Permission::Calendars, state));
            }
            controls.push(Control::Pick {
                key: REMIND,
                title: tr.get("agenda.remind").to_string(),
                options: vec![
                    tr.get("agenda.remind_off").to_string(),
                    tr.get("agenda.remind_5").to_string(),
                    tr.get("agenda.remind_10").to_string(),
                ],
                chosen: Some(self.prefs.chosen()),
                about: Some(tr.with("agenda.remind_about", &[])),
                style: PickStyle::Row(Drawings::None),
            });
        }
        controls.push(Control::card_link(tr));
        let title = tr.get("agenda.title").to_string();
        let granted = state == Some(access::Access::Granted);
        let tile = Tile {
            icon: Icon::Calendar,
            shelf: Shelf::Apps,
            status: Status::of(self.prefs.on, granted),
            permission: Some(access::words(tr, Permission::Calendars)),
        };
        let permission = access::section(
            tr,
            Permission::Calendars,
            state,
            &title,
            Link::Service("agenda"),
        );
        vec![
            Section::new(Page::Services, title, controls)
                .with_main(ON)
                .with_tile(tile),
            permission,
        ]
    }

    /// The next meetings, soonest first: not the declined ones, not those
    /// that last all day, not one begun more than a minute ago.
    fn readings(&self) -> Vec<Reading> {
        let Some(events) = self.events.as_ref().filter(|_| self.prefs.on) else {
            return Vec::new();
        };
        let now = self.now;
        let mut next: Vec<&Event> = events
            .iter()
            .filter(|e| !e.all_day && !e.declined && e.start + 60 > now)
            .collect();
        next.sort_by(|a, b| (a.start, &a.id).cmp(&(b.start, &b.id)));
        next.into_iter()
            .take(MEETINGS_READ)
            .map(|e| Reading::Meeting {
                id: e.id.clone(),
                title: e.title.clone(),
                start: e.start,
            })
            .collect()
    }

    fn glance(&self, tr: &Tr) -> Option<Glance> {
        if !self.prefs.on
            || matches!(
                self.access,
                Some(Access::Refused | Access::NoApp | Access::Asking)
            )
        {
            return None;
        }
        let events = self.events.as_ref()?;
        let now = self.now;
        let tomorrow = kit::day_start(now, 1).unwrap_or(now + 24 * 3600);
        let clock = |at: u64| kit::clock(at, tr, &CLOCK);
        let mut key = CARD;
        let mut stage = 0;
        let (figure, words, priority) = match next(events, now, tomorrow) {
            Next::Starts { event, minutes } => {
                // One thing to tell per meeting, and once more in its
                // last minute, as it starts.
                key = CARD.item((event.start % u64::from(u32::MAX)) as u32);
                stage = u8::from(minutes <= 1);
                let title = title(event, tr);
                // In the wibble's own words: the card keeps the plain ones.
                let words = if minutes == 0 {
                    tr.with("agenda.glance_now", &[("title", &title)])
                } else {
                    let time = tr.with("agenda.minutes", &[("m", &minutes.to_string())]);
                    tr.with("agenda.glance_in", &[("title", &title), ("time", &time)])
                };
                let figure = if minutes == 0 {
                    clock(event.start)
                } else {
                    tr.with("agenda.minutes", &[("m", &minutes.to_string())])
                };
                let priority = if event.start.saturating_sub(now) <= URGENT {
                    Priority::Soon
                } else {
                    Priority::Notice
                };
                (figure, words, priority)
            }
            Next::During(event) => {
                let title = title(event, tr);
                let words = tr.with(
                    "agenda.until",
                    &[("title", &title), ("time", &clock(event.end))],
                );
                (clock(event.end), words, Priority::Ambient)
            }
            Next::FreeUntil(event) => {
                let words = tr.with("agenda.free_until", &[("time", &clock(event.start))]);
                (clock(event.start), words, Priority::Ambient)
            }
            Next::DayDone { .. } => return None,
        };
        Some(Glance {
            key,
            icon: Icon::Calendar,
            figure,
            words,
            priority,
            fresh: false,
            stage,
        })
    }

    /// A card placed big: the next events of today and tomorrow, as its
    /// panel lists them.
    fn card_more(&self, _key: ControlKey, tr: &Tr) -> Vec<Block> {
        // A big card lists the day: the hours are the opened card's.
        let blocks = match (self.prefs.on, self.access, &self.events) {
            (true, Some(Access::Granted) | None, Some(events)) => self.day_blocks(events, tr),
            _ => self.panel(tr).map(|p| p.blocks).unwrap_or_default(),
        };
        let panel = Panel {
            title: String::new(),
            blocks,
            size: Default::default(),
            per_card: Vec::new(),
        };
        crate::module::more_from_panel(Some(panel), &self.cards(tr))
    }

    fn panel(&self, tr: &Tr) -> Option<Panel> {
        if !self.prefs.on {
            return None;
        }
        let blocks = match (self.access, &self.events) {
            (Some(Access::Refused), _) => vec![
                Block::Say(tr.get("agenda.refused").to_string()),
                Block::Buttons(vec![CardAction::press(
                    OPEN_PRIVACY,
                    tr.get("agenda.open_privacy"),
                )]),
            ],
            (Some(Access::NoApp), _) => vec![Block::Say(tr.get("agenda.no_app").to_string())],
            (Some(Access::Asking), _) => vec![Block::Empty(tr.with("agenda.asking_detail", &[]))],
            (_, None) => vec![Block::Empty(tr.get("agenda.looking").to_string())],
            (_, Some(events)) => self.day_view(events, tr),
        };
        Some(Panel {
            size: crate::module::SheetSize::wide(PANEL_WIDTH),
            title: tr.get("agenda.title").to_string(),
            blocks,
            per_card: Vec::new(),
        })
    }

    fn catalogue(&self, tr: &Tr) -> Vec<crate::module::CardInfo> {
        vec![crate::module::CardInfo {
            key: CARD,
            title: tr.get("agenda.title").to_string(),
            about: tr.get("agenda.card_about").to_string(),
            size: crate::module::pocket::Size::WIDE,
        }]
    }

    fn cards(&self, tr: &Tr) -> Vec<Card> {
        if !self.prefs.on {
            return Vec::new();
        }
        let (reading, detail, tone, urgency) = self.words(tr);
        let art = Art {
            icon: None,
            gauge: self.hours_ahead(),
        };
        vec![Card {
            art,
            key: CARD,
            title: tr.get("agenda.title").to_string(),
            reading,
            detail,
            tone,
            urgency,
            actions: Vec::new(),
        }]
    }
}
