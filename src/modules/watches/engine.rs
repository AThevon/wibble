//! Checking a watch: each condition of the catalog (`module::watch`) read
//! on what the modules give as readings, with its hysteresis, once or
//! every time. Pure: the readings and the time are handed in, nothing is
//! read here but the local calendar for a clock watch's next day.
//!
//! Two sorts of conditions. A *level* holds or not (a quota at 98 %, a
//! battery under 20 %): it tells when it comes to hold, then, to tell
//! again, it must first go away by a margin (a quota back under 96 %), so
//! a value that hovers at its line tells once. An *event* happens (the
//! network back, a call over): it needs its first half seen (the network
//! lost, a call under way) while Wibble runs. A quota is followed window
//! by window (each account's 5-hour and weekly ones): it tells when one
//! of them comes to its line, so an account already full does not hide
//! the one being used.

use serde::{Deserialize, Serialize};

use crate::daytime;
use crate::module::watch::{Condition, Kind, Reading, Rule, Span, Tool, Window};
use crate::module::{Survey, Surveyed};

/// A quota tells again once it is this far back under its line, in points.
const QUOTA_BACK: f32 = 2.0;
/// A battery tells again once it is this far past its line, in points.
const BATTERY_BACK: u8 = 3;
/// A quota window that was at least this full, then under [`RESET_UNDER`],
/// started afresh.
const RESET_FROM: f32 = 20.0;
const RESET_UNDER: f32 = 5.0;
/// The processor is busy "on end" through a dip shorter than this.
const CPU_DIP: u64 = 20;
/// It tells again once it was this far under its line, in points, for
/// [`CPU_CALM`] seconds.
const CPU_BACK: f32 = 10.0;
const CPU_CALM: u64 = 60;
/// The Mac is hot once it has been for this long, and cool again after
/// [`HEAT_COOL`] seconds of it.
const HEAT_HELD: u64 = 30;
const HEAT_COOL: u64 = 120;
/// The network is lost once it has been for this long: a blip is not.
const OFFLINE_HELD: u64 = 10;
/// A Focus is over once it has been off for this long.
const FOCUS_OFF: u64 = 5;
/// The meetings already told that a watch remembers.
const TOLD_KEPT: usize = 8;
/// A clock watch found this late when Wibble launches was missed: it is
/// kept in the trace, not told.
pub const MISSED_AFTER: u64 = 60 * 60;
/// A decimal gigabyte, as the Finder counts.
const GB: u64 = 1_000_000_000;

/// What the modules read now: every reading of the survey, and the
/// modules that are on (they show a card or give a reading).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub readings: Vec<Reading>,
    pub live: Vec<&'static str>,
}

/// Whether a surveyed module is on: it shows a card or gives a reading.
/// The one place that says so, for the watches, the form and the brain.
pub fn is_live(module: &Surveyed) -> bool {
    !module.cards.is_empty() || !module.readings.is_empty()
}

/// The Watches module in `survey`, when it is on (it shows its card).
pub fn keeper(survey: &Survey) -> Option<&Surveyed> {
    survey
        .modules
        .iter()
        .find(|module| module.id == crate::module::watch::MODULE && !module.cards.is_empty())
}

impl Seen {
    pub fn of(survey: &Survey) -> Seen {
        let mut seen = Seen::default();
        for module in &survey.modules {
            if is_live(module) {
                seen.live.push(module.id);
            }
            seen.readings.extend(module.readings.iter().cloned());
        }
        seen
    }

    /// Whether the module a rule is checked on reads now.
    pub fn reads(&self, kind: Kind) -> bool {
        kind.source()
            .is_none_or(|source| self.live.contains(&source))
    }

    /// The fullest of `tool`'s quota windows `window` is about, in percent.
    fn quota(&self, tool: Tool, window: Window) -> Option<f32> {
        self.readings
            .iter()
            .filter_map(|reading| match reading {
                Reading::Quota {
                    tool: t,
                    span,
                    used,
                    ..
                } if *t == tool && window.holds(*span) => Some(*used),
                _ => None,
            })
            .fold(None, |best: Option<f32>, used| {
                Some(best.map_or(used, |b| b.max(used)))
            })
    }

    /// Each of `tool`'s windows `window` is about: a name that stays its
    /// own, and its share used.
    fn windows(&self, tool: Tool, window: Window) -> Vec<(String, f32)> {
        self.readings
            .iter()
            .filter_map(|reading| match reading {
                Reading::Quota {
                    tool: t,
                    account,
                    span,
                    used,
                    ..
                } if *t == tool && window.holds(*span) => {
                    let span = match span {
                        Span::FiveHours => "5h",
                        Span::Week => "week",
                    };
                    Some((format!("{account}/{span}"), *used))
                }
                _ => None,
            })
            .collect()
    }

    /// When `tool` last replied, on any account: `None` when it is not
    /// read, `Some(None)` when it never replied.
    fn last_reply(&self, tool: Tool) -> Option<Option<u64>> {
        let mut found = None;
        for reading in &self.readings {
            if let Reading::Agent {
                tool: t, last_at, ..
            } = reading
                && *t == tool
            {
                let best: Option<u64> = found.flatten();
                found = Some(best.max(*last_at));
            }
        }
        found
    }

    fn battery(&self) -> Option<(u8, bool, bool)> {
        self.readings.iter().find_map(|reading| match reading {
            Reading::Battery {
                percent,
                plugged,
                charged,
                ..
            } => Some((*percent, *plugged, *charged)),
            _ => None,
        })
    }

    fn disk_free(&self) -> Option<u64> {
        self.readings.iter().find_map(|reading| match reading {
            Reading::Disk { free, .. } => Some(*free),
            _ => None,
        })
    }

    /// How busy the processor is, in percent.
    fn cpu(&self) -> Option<f32> {
        self.readings.iter().find_map(|reading| match reading {
            Reading::Cpu { busy } => Some(busy.clamp(0.0, 1.0) * 100.0),
            _ => None,
        })
    }

    fn hot(&self) -> Option<bool> {
        self.readings.iter().find_map(|reading| match reading {
            Reading::Heat { hot } => Some(*hot),
            _ => None,
        })
    }

    fn online(&self) -> Option<bool> {
        self.readings.iter().find_map(|reading| match reading {
            Reading::Online(online) => Some(*online),
            _ => None,
        })
    }

    fn focus(&self) -> Option<bool> {
        self.readings.iter().find_map(|reading| match reading {
            Reading::Focus(on) => Some(*on),
            _ => None,
        })
    }

    fn call(&self) -> Option<bool> {
        self.readings.iter().find_map(|reading| match reading {
            Reading::Call(on) => Some(*on),
            _ => None,
        })
    }

    /// The meetings to come, as read: id, title, start.
    fn meetings(&self) -> impl Iterator<Item = (&str, &str, u64)> {
        self.readings.iter().filter_map(|reading| match reading {
            Reading::Meeting { id, title, start } => Some((id.as_str(), title.as_str(), *start)),
            _ => None,
        })
    }
}

/// What a watch remembers between two checks.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Memo {
    #[default]
    None,
    /// What it waits for has held since then.
    Since(u64),
    /// It has held since `since`, but for a dip that began at `gap`.
    Held { since: u64, gap: u64 },
    /// An event's first half: seen at `at`, and whether its second half
    /// would now count.
    Half { at: u64, ready: bool },
    /// What was told already (meetings, quota windows at their line),
    /// or is being followed (quota windows that got full), by name.
    Names(Vec<String>),
    /// When a clock watch is next due, seconds since the epoch.
    Due(u64),
}

/// One watch the user set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watch {
    pub id: u32,
    pub rule: Rule,
    /// When it was set, seconds since the epoch.
    pub set_at: u64,
    /// Whether it tells the next time its condition holds: false once it
    /// told (or when it held already as it was set), until the condition
    /// went away.
    pub armed: bool,
    pub memo: Memo,
    /// Read from the settings and not checked yet since: never saved.
    pub fresh: bool,
}

/// A watch tells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fire {
    /// What was read as it fired, bare: a percentage ("98"), gigabytes
    /// left ("9"), a meeting's title.
    pub value: Option<String>,
    /// A clock watch that came due long before this launch: kept in the
    /// trace, not told.
    pub missed: bool,
    /// The moment it is about, when that is not the moment it fired: a
    /// clock watch's time (it may be found late, after the Mac slept), a
    /// meeting's start.
    pub due: Option<u64>,
}

/// What a condition reads now.
enum Sight {
    /// Its module is off or has not read yet: nothing changes.
    Unknown,
    Level {
        /// It holds.
        on: bool,
        /// It went away far enough to tell again.
        away: bool,
        value: Option<String>,
        /// `on` must hold this long, in seconds, dips under `dip` aside.
        held: u64,
        dip: u64,
        /// `away` must hold this long.
        calm: u64,
    },
    /// Whether it happened, with what to say of it.
    Event(Option<Fire>),
}

impl Sight {
    fn level(on: bool, away: bool, value: impl ToString) -> Sight {
        Sight::Level {
            on,
            away,
            value: Some(value.to_string()),
            held: 0,
            dip: 0,
            calm: 0,
        }
    }

    fn event(happened: bool) -> Sight {
        Sight::Event(happened.then_some(Fire {
            value: None,
            missed: false,
            due: None,
        }))
    }
}

/// Whether `on` has held for `need` seconds, kept in `memo`: a break
/// shorter than `dip` does not start the count again (but nothing holds
/// during it).
fn hold(memo: &mut Memo, on: bool, now: u64, need: u64, dip: u64) -> bool {
    match (on, &*memo) {
        (true, Memo::Since(since)) => now.saturating_sub(*since) >= need,
        (true, Memo::Held { since, .. }) => {
            let since = *since;
            *memo = Memo::Since(since);
            now.saturating_sub(since) >= need
        }
        (true, _) => {
            *memo = Memo::Since(now);
            need == 0
        }
        (false, Memo::Since(since)) if dip > 0 => {
            *memo = Memo::Held {
                since: *since,
                gap: now,
            };
            false
        }
        (false, Memo::Held { gap, .. }) if now.saturating_sub(*gap) < dip => false,
        (false, _) => {
            *memo = Memo::None;
            false
        }
    }
}

fn names(memo: &Memo) -> Vec<String> {
    match memo {
        Memo::Names(names) => names.clone(),
        _ => Vec::new(),
    }
}

/// The meetings of `seen` that start within `minutes` of `now` and have
/// not begun: id, title and start.
fn starting(seen: &Seen, minutes: u8, now: u64) -> Vec<(&str, &str, u64)> {
    let lead = u64::from(minutes) * 60;
    let mut soon: Vec<(u64, &str, &str)> = seen
        .meetings()
        .filter(|(_, _, start)| *start > now && start - now <= lead)
        .map(|(id, title, start)| (start, id, title))
        .collect();
    soon.sort_unstable();
    soon.into_iter()
        .map(|(start, id, title)| (id, title, start))
        .collect()
}

/// What `when` reads in `seen` at `now`, its memory in `memo`.
fn sight(when: &Condition, memo: &mut Memo, fresh: bool, seen: &Seen, now: u64) -> Sight {
    if !seen.reads(when.kind()) {
        return Sight::Unknown;
    }
    match when {
        Condition::Quota {
            tool,
            percent,
            window,
        } => {
            // Window by window: one that comes to the line tells, and
            // tells again only once it went back under it by a margin.
            let windows = seen.windows(*tool, *window);
            if windows.is_empty() {
                return Sight::Unknown;
            }
            let line = f32::from(*percent);
            let mut over = names(memo);
            let mut crossed: Option<f32> = None;
            for (name, used) in windows {
                match over.iter().position(|n| *n == name) {
                    None if used >= line => {
                        over.push(name);
                        crossed = Some(crossed.map_or(used, |most| most.max(used)));
                    }
                    Some(at) if used < line - QUOTA_BACK => {
                        over.remove(at);
                    }
                    _ => {}
                }
            }
            *memo = Memo::Names(over);
            Sight::Event(crossed.map(|used| Fire {
                value: Some((used.floor() as u8).to_string()),
                missed: false,
                due: None,
            }))
        }
        Condition::QuotaReset { tool, window } => {
            let windows = seen.windows(*tool, *window);
            if windows.is_empty() {
                return Sight::Unknown;
            }
            let mut full = names(memo);
            let mut afresh = false;
            for (name, used) in windows {
                let followed = full.iter().position(|n| *n == name);
                match followed {
                    None if used >= RESET_FROM => full.push(name),
                    Some(at) if used < RESET_UNDER => {
                        full.remove(at);
                        afresh = true;
                    }
                    _ => {}
                }
            }
            *memo = Memo::Names(full);
            Sight::event(afresh)
        }
        Condition::AgentQuiet { tool, minutes } => {
            let Some(last) = seen.last_reply(*tool) else {
                return Sight::Unknown;
            };
            let Some(last) = last else {
                return Sight::event(false);
            };
            let quiet = now.saturating_sub(last) >= u64::from(*minutes) * 60;
            match *memo {
                Memo::Half { at, ready } if at == last => {
                    let over = ready && quiet;
                    if over {
                        *memo = Memo::Half { at, ready: false };
                    }
                    Sight::event(over)
                }
                // A reply not seen yet: it works, or this is where it stands
                // as the watch begins.
                _ => {
                    *memo = Memo::Half {
                        at: last,
                        ready: !quiet,
                    };
                    Sight::event(false)
                }
            }
        }
        Condition::BatteryLow { percent } => {
            let Some((level, plugged, _)) = seen.battery() else {
                return Sight::Unknown;
            };
            Sight::level(
                !plugged && level <= *percent,
                plugged || level >= percent.saturating_add(BATTERY_BACK),
                level,
            )
        }
        Condition::BatteryCharged { percent } => {
            let Some((level, plugged, charged)) = seen.battery() else {
                return Sight::Unknown;
            };
            let full = *percent >= 100 && charged;
            Sight::level(
                plugged && (level >= *percent || full),
                !plugged || level.saturating_add(BATTERY_BACK) <= *percent,
                level,
            )
        }
        Condition::DiskFree { gb } => {
            let Some(free) = seen.disk_free() else {
                return Sight::Unknown;
            };
            let line = u64::from(*gb);
            let back = line + (line / 10).max(1);
            Sight::level(free < line * GB, free > back * GB, free / GB)
        }
        Condition::CpuBusy { percent, minutes } => {
            let Some(busy) = seen.cpu() else {
                return Sight::Unknown;
            };
            let line = f32::from(*percent);
            Sight::Level {
                on: busy >= line,
                away: busy < line - CPU_BACK,
                value: Some((busy.round() as u8).to_string()),
                held: u64::from(*minutes) * 60,
                dip: CPU_DIP,
                calm: CPU_CALM,
            }
        }
        Condition::MacHot => {
            let Some(hot) = seen.hot() else {
                return Sight::Unknown;
            };
            Sight::Level {
                on: hot,
                away: !hot,
                value: None,
                held: HEAT_HELD,
                dip: 0,
                calm: HEAT_COOL,
            }
        }
        Condition::NetworkLost => {
            let Some(online) = seen.online() else {
                return Sight::Unknown;
            };
            Sight::Level {
                on: !online,
                away: online,
                value: None,
                held: OFFLINE_HELD,
                dip: 0,
                calm: 0,
            }
        }
        Condition::NetworkBack => {
            let Some(online) = seen.online() else {
                return Sight::Unknown;
            };
            match (online, &*memo) {
                (false, Memo::Half { at, .. }) => {
                    let at = *at;
                    *memo = Memo::Half {
                        at,
                        ready: now.saturating_sub(at) >= OFFLINE_HELD,
                    };
                    Sight::event(false)
                }
                (false, _) => {
                    *memo = Memo::Half {
                        at: now,
                        ready: false,
                    };
                    Sight::event(false)
                }
                (true, Memo::Half { ready, .. }) => {
                    let back = *ready;
                    *memo = Memo::None;
                    Sight::event(back)
                }
                (true, _) => Sight::event(false),
            }
        }
        Condition::MeetingIn { minutes } => {
            let mut told = names(memo);
            let next = starting(seen, *minutes, now)
                .into_iter()
                .find(|(id, ..)| !told.iter().any(|t| t == id));
            let Some((id, title, start)) = next else {
                return Sight::event(false);
            };
            told.push(id.to_string());
            if told.len() > TOLD_KEPT {
                told.remove(0);
            }
            *memo = Memo::Names(told);
            Sight::Event(Some(Fire {
                value: Some(title.to_string()),
                missed: false,
                due: Some(start),
            }))
        }
        Condition::FocusEnds => {
            let Some(on) = seen.focus() else {
                return Sight::Unknown;
            };
            match (on, &*memo) {
                // On: `at` 0 until it goes off.
                (true, _) => {
                    *memo = Memo::Half { at: 0, ready: true };
                    Sight::event(false)
                }
                (false, Memo::Half { at: 0, .. }) => {
                    *memo = Memo::Half {
                        at: now.max(1),
                        ready: true,
                    };
                    Sight::event(false)
                }
                (false, Memo::Half { at, .. }) if now.saturating_sub(*at) >= FOCUS_OFF => {
                    *memo = Memo::None;
                    Sight::event(true)
                }
                (false, _) => Sight::event(false),
            }
        }
        Condition::CallEnds => {
            let Some(on) = seen.call() else {
                return Sight::Unknown;
            };
            match (on, &*memo) {
                (true, _) => {
                    *memo = Memo::Half { at: 0, ready: true };
                    Sight::event(false)
                }
                (false, Memo::Half { .. }) => {
                    *memo = Memo::None;
                    Sight::event(true)
                }
                (false, _) => Sight::event(false),
            }
        }
        Condition::Clock { at, .. } => {
            let mut due = match *memo {
                Memo::Due(due) => due,
                _ => next_due(*at, now),
            };
            // The Mac changed time zone since it was set: the hour asked
            // for is the local one, wherever that is now.
            if now < due && minute_of_day(due) != Some(*at) {
                let again = next_due(*at, now);
                if minute_of_day(again) == Some(*at) {
                    due = again;
                }
            }
            if now < due {
                *memo = Memo::Due(due);
                return Sight::event(false);
            }
            *memo = Memo::Due(next_due(*at, now));
            Sight::Event(Some(Fire {
                value: None,
                missed: fresh && now - due > MISSED_AFTER,
                due: Some(due),
            }))
        }
    }
}

/// What the local clock reads at `moment`, in minutes after midnight.
fn minute_of_day(moment: u64) -> Option<u16> {
    daytime::of(moment).map(|time| (time.hour * 60 + time.minute) as u16)
}

/// The next time the local clock reads `at` (minutes after midnight)
/// after `after`: later today, else tomorrow.
pub fn next_due(at: u16, after: u64) -> u64 {
    let (hour, minute) = (u32::from(at / 60) % 24, u32::from(at % 60));
    let on_day_of = |moment: u64, hour: u32, minute: u32| {
        let date = daytime::date_of(moment)?;
        daytime::timestamp(date.year, date.month, date.day, hour, minute)
    };
    let today = on_day_of(after, hour, minute);
    if let Some(today) = today.filter(|due| *due > after) {
        return today;
    }
    // Noon tomorrow is tomorrow whatever the clocks do tonight.
    on_day_of(after, 12, 0)
        .and_then(|noon| on_day_of(noon + 86_400, hour, minute))
        .filter(|due| *due > after)
        .unwrap_or(after + 86_400)
}

impl Watch {
    /// A watch for `rule` set at `now`, and whether its condition holds
    /// already: it then tells the next time, once the condition went away
    /// (a meeting already within its lead is not told).
    pub fn set(id: u32, rule: Rule, seen: &Seen, now: u64) -> (Watch, bool) {
        let mut watch = Watch {
            id,
            rule,
            set_at: now,
            armed: true,
            memo: Memo::None,
            fresh: false,
        };
        let mut already = false;
        match &watch.rule.when {
            Condition::Clock { at, .. } => watch.memo = Memo::Due(next_due(*at, now)),
            Condition::MeetingIn { minutes } => {
                let mut told: Vec<String> = starting(seen, *minutes, now)
                    .into_iter()
                    .map(|(id, ..)| id.to_string())
                    .collect();
                already = !told.is_empty();
                let extra = told.len().saturating_sub(TOLD_KEPT);
                told.drain(..extra);
                watch.memo = Memo::Names(told);
            }
            // The windows at the line already are not told: the others
            // are still watched, each on its own.
            when @ Condition::Quota { .. } => {
                let mut memo = Memo::None;
                already = matches!(
                    sight(when, &mut memo, false, seen, now),
                    Sight::Event(Some(_))
                );
                watch.memo = memo;
            }
            when => {
                let mut memo = Memo::None;
                if let Sight::Level {
                    on: true, held: 0, ..
                } = sight(when, &mut memo, false, seen, now)
                {
                    watch.armed = false;
                    already = true;
                }
            }
        }
        (watch, already)
    }

    /// Checks it on `seen` at `now`: `Some` when it tells. A watch that
    /// told once is for its keeper to end ([`Rule::repeat`]); one that
    /// tells every time is armed again here once its condition went away.
    pub fn step(&mut self, seen: &Seen, now: u64) -> Option<Fire> {
        let fresh = self.fresh;
        let sight = sight(&self.rule.when, &mut self.memo, fresh, seen, now);
        if !matches!(sight, Sight::Unknown) {
            self.fresh = false;
        }
        match sight {
            Sight::Unknown => None,
            Sight::Event(fire) => fire,
            Sight::Level {
                on,
                away,
                value,
                held,
                dip,
                calm,
            } => {
                if self.armed {
                    if !hold(&mut self.memo, on, now, held, dip) {
                        return None;
                    }
                    self.armed = false;
                    self.memo = Memo::None;
                    Some(Fire {
                        value,
                        missed: false,
                        due: None,
                    })
                } else {
                    if hold(&mut self.memo, away, now, calm, 0) {
                        self.armed = true;
                        self.memo = Memo::None;
                    }
                    None
                }
            }
        }
    }

    /// A long gap since the last check (the Mac slept): a spell that was
    /// being timed starts again, since nothing was read through it.
    pub fn pause(&mut self) {
        if matches!(self.memo, Memo::Since(_) | Memo::Held { .. }) {
            self.memo = Memo::None;
        }
    }

    /// As it is kept in the settings.
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "rule": self.rule.to_value(),
            "set_at": self.set_at,
            "armed": self.armed,
            "memo": serde_json::to_value(self.kept().unwrap_or(&Memo::None)).unwrap_or_default(),
        })
    }

    /// What of its memory is kept across launches: the meetings already
    /// told, the quota windows already at their line, and a clock's next
    /// time. The rest is of this run only.
    pub fn kept(&self) -> Option<&Memo> {
        match (self.rule.when.kind(), &self.memo) {
            (Kind::MeetingIn | Kind::Quota, memo @ Memo::Names(_))
            | (Kind::Clock, memo @ Memo::Due(_)) => Some(memo),
            _ => None,
        }
    }

    /// Whether what it watches for is so already, and it waits for it to
    /// go away before it tells: a level that told, a quota with a window
    /// at its line.
    pub fn waits_again(&self) -> bool {
        let over = matches!(
            (&self.rule.when, &self.memo),
            (Condition::Quota { .. }, Memo::Names(names)) if !names.is_empty()
        );
        !self.armed || over
    }

    /// Read from the settings as Wibble launches: `None` unless its rule
    /// is one of the catalog. What happened while Wibble was closed is not
    /// made up: the half of an event seen before, a spell that was being
    /// timed, are forgotten; the meetings already told and a clock's next
    /// time are kept.
    pub fn from_value(value: &serde_json::Value) -> Option<Watch> {
        let id = u32::try_from(value.get("id")?.as_u64()?).ok()?;
        let rule = Rule::from_json(value.get("rule")?, 0)?;
        let memo = value
            .get("memo")
            .and_then(|memo| serde_json::from_value::<Memo>(memo.clone()).ok())
            .unwrap_or_default();
        let mut watch = Watch {
            id,
            rule,
            set_at: value.get("set_at").and_then(|at| at.as_u64()).unwrap_or(0),
            armed: value
                .get("armed")
                .and_then(|armed| armed.as_bool())
                .unwrap_or(true),
            memo,
            fresh: true,
        };
        watch.memo = watch.kept().cloned().unwrap_or_default();
        Some(watch)
    }
}

/// What a condition's module reads now, to show beside a watch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Now {
    /// Its module is off, or has nothing to read it on.
    Off,
    /// It reads, with nothing to show (a clock watch, no meeting ahead).
    Nothing,
    Percent(u8),
    /// Gigabytes free.
    Gb(u64),
    /// The Mac is hot, the network online, a Focus on, a call under way.
    Flag(bool),
    /// The next meeting and its start.
    Meeting {
        title: String,
        start: u64,
    },
    /// Seconds since the agent's last reply.
    Ago(u64),
}

/// What `when` is checked on, as it reads now.
pub fn now_of(when: &Condition, seen: &Seen, now: u64) -> Now {
    if !seen.reads(when.kind()) {
        return Now::Off;
    }
    let percent = |value: Option<f32>| value.map_or(Now::Off, |v| Now::Percent(v.floor() as u8));
    let flag = |value: Option<bool>| value.map_or(Now::Off, Now::Flag);
    match when {
        Condition::Quota { tool, window, .. } | Condition::QuotaReset { tool, window } => {
            percent(seen.quota(*tool, *window))
        }
        Condition::AgentQuiet { tool, .. } => match seen.last_reply(*tool) {
            None => Now::Off,
            Some(None) => Now::Nothing,
            Some(Some(last)) => Now::Ago(now.saturating_sub(last)),
        },
        Condition::BatteryLow { .. } | Condition::BatteryCharged { .. } => seen
            .battery()
            .map_or(Now::Off, |(level, ..)| Now::Percent(level)),
        Condition::DiskFree { .. } => seen.disk_free().map_or(Now::Off, |free| Now::Gb(free / GB)),
        Condition::CpuBusy { .. } => seen
            .cpu()
            .map_or(Now::Off, |busy| Now::Percent(busy.round() as u8)),
        Condition::MacHot => flag(seen.hot()),
        Condition::NetworkLost | Condition::NetworkBack => flag(seen.online()),
        Condition::MeetingIn { .. } => seen
            .meetings()
            .filter(|(_, _, start)| *start > now)
            .min_by_key(|(_, _, start)| *start)
            .map_or(Now::Nothing, |(_, title, start)| Now::Meeting {
                title: title.to_string(),
                start,
            }),
        Condition::FocusEnds => flag(seen.focus()),
        Condition::CallEnds => flag(seen.call()),
        Condition::Clock { .. } => Now::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::watch::Repeat;

    /// A moment far from midnight, to count from.
    const T: u64 = 1_800_000_000;

    fn seen(live: &[&'static str], readings: Vec<Reading>) -> Seen {
        Seen {
            readings,
            live: live.to_vec(),
        }
    }

    fn quota_of(tool: Tool, span: Span, used: f32) -> Reading {
        Reading::Quota {
            tool,
            account: 0,
            span,
            used,
            resets_at: None,
        }
    }

    fn claude(used: f32) -> Seen {
        seen(
            &["agents"],
            vec![
                quota_of(Tool::Claude, Span::FiveHours, used),
                quota_of(Tool::Claude, Span::Week, 12.0),
                quota_of(Tool::Codex, Span::FiveHours, 3.0),
            ],
        )
    }

    fn battery(percent: u8, plugged: bool) -> Seen {
        seen(
            &["battery"],
            vec![Reading::Battery {
                percent,
                plugged,
                charging: plugged && percent < 100,
                charged: plugged && percent >= 100,
            }],
        )
    }

    fn disk(gb: u64) -> Seen {
        seen(
            &["disk"],
            vec![Reading::Disk {
                free: gb * GB + GB / 2,
                total: 500 * GB,
            }],
        )
    }

    fn cpu(busy: f32) -> Seen {
        seen(&["system"], vec![Reading::Cpu { busy }])
    }

    fn heat(hot: bool) -> Seen {
        seen(&["system"], vec![Reading::Heat { hot }])
    }

    fn online(online: bool) -> Seen {
        seen(&["network"], vec![Reading::Online(online)])
    }

    fn rule(when: Condition, repeat: Repeat) -> Rule {
        Rule { when, repeat }
    }

    /// A watch set while nothing is read yet.
    fn watch(when: Condition) -> Watch {
        Watch::set(1, rule(when, Repeat::Every), &Seen::default(), T).0
    }

    fn quota(percent: u8) -> Condition {
        Condition::Quota {
            tool: Tool::Claude,
            percent,
            window: Window::Any,
        }
    }

    fn fired(value: &str) -> Option<Fire> {
        Some(Fire {
            value: Some(value.to_string()),
            missed: false,
            due: None,
        })
    }

    const HAPPENED: Option<Fire> = Some(Fire {
        value: None,
        missed: false,
        due: None,
    });

    /// A fire without the moment it is about, to compare the rest.
    fn bare(fire: Option<Fire>) -> Option<Fire> {
        fire.map(|fire| Fire { due: None, ..fire })
    }

    /// A second account's window.
    fn second(span: Span, used: f32) -> Reading {
        Reading::Quota {
            tool: Tool::Claude,
            account: 1,
            span,
            used,
            resets_at: None,
        }
    }

    #[test]
    fn a_quota_tells_at_its_line_and_again_only_after_it_went_back_under() {
        let mut w = watch(quota(98));
        assert_eq!(w.step(&claude(97.9), T), None);
        assert_eq!(w.step(&claude(98.4), T + 5), fired("98"));
        assert!(w.waits_again());
        // It hovers at its line: nothing more.
        assert_eq!(w.step(&claude(97.0), T + 10), None);
        assert_eq!(w.step(&claude(98.0), T + 15), None);
        assert_eq!(w.step(&claude(99.0), T + 20), None);
        assert!(w.waits_again(), "97 is not far enough under 98");
        // Back under by the margin, then at its line again.
        assert_eq!(w.step(&claude(95.0), T + 25), None);
        assert!(!w.waits_again());
        assert_eq!(w.step(&claude(98.0), T + 30), fired("98"));
        // The window starts afresh: watched again.
        assert_eq!(w.step(&claude(0.0), T + 35), None);
        assert!(!w.waits_again());
    }

    #[test]
    fn an_account_already_full_does_not_hide_the_one_in_use() {
        // Two Claude Code accounts: the first used up its week, the user
        // works on the second.
        let two = |used: f32| {
            seen(
                &["agents"],
                vec![
                    quota_of(Tool::Claude, Span::FiveHours, 100.0),
                    quota_of(Tool::Claude, Span::Week, 100.0),
                    second(Span::FiveHours, used),
                    second(Span::Week, 20.0),
                ],
            )
        };
        let (mut w, already) = Watch::set(1, rule(quota(98), Repeat::Once), &two(40.0), T);
        assert!(already, "the first account is at its line as it is set");
        assert_eq!(w.step(&two(60.0), T + 5), None);
        assert_eq!(w.step(&two(97.0), T + 10), None);
        // The second account comes to the line: told, with its own share.
        assert_eq!(w.step(&two(98.6), T + 15), fired("98"));
        assert_eq!(w.step(&two(99.0), T + 20), None);
        // Kept across a launch, the windows told do not tell again.
        let mut back = Watch::from_value(&w.to_value()).unwrap();
        assert_eq!(back.step(&two(99.5), T + 25), None);
        // Only the five-hour windows, for a rule about them.
        let five = Condition::Quota {
            tool: Tool::Claude,
            percent: 98,
            window: Window::FiveHours,
        };
        let (mut w, _) = Watch::set(1, rule(five, Repeat::Every), &two(40.0), T);
        assert_eq!(w.step(&two(98.0), T + 5), fired("98"));
        // Each window on its own: the second goes back under and returns.
        assert_eq!(w.step(&two(10.0), T + 10), None);
        assert_eq!(w.step(&two(99.0), T + 15), fired("99"));
    }

    #[test]
    fn a_quota_reads_the_tool_and_the_window_it_names() {
        let both = seen(
            &["agents"],
            vec![
                quota_of(Tool::Claude, Span::FiveHours, 30.0),
                quota_of(Tool::Claude, Span::Week, 91.0),
                quota_of(Tool::Codex, Span::FiveHours, 99.0),
            ],
        );
        let of = |tool, window| {
            watch(Condition::Quota {
                tool,
                percent: 90,
                window,
            })
            .step(&both, T)
        };
        assert_eq!(of(Tool::Claude, Window::Any), fired("91"), "the fullest");
        assert_eq!(of(Tool::Claude, Window::FiveHours), None);
        assert_eq!(of(Tool::Claude, Window::Week), fired("91"));
        assert_eq!(of(Tool::Codex, Window::Any), fired("99"));
        assert_eq!(of(Tool::Codex, Window::Week), None, "not read: unknown");
    }

    #[test]
    fn nothing_changes_while_its_module_is_off_or_has_not_read() {
        let mut w = watch(quota(90));
        assert_eq!(w.step(&claude(95.0), T), fired("95"));
        let before = w.clone();
        // Off (not live), or on without a reading: neither tells nor arms.
        assert_eq!(w.step(&Seen::default(), T + 5), None);
        assert_eq!(w.step(&seen(&["agents"], Vec::new()), T + 10), None);
        assert_eq!(w.step(&battery(10, false), T + 15), None);
        assert_eq!(w, before);
        let mut low = watch(Condition::BatteryLow { percent: 20 });
        assert_eq!(low.step(&claude(95.0), T), None);
        assert!(low.armed);
    }

    #[test]
    fn a_condition_that_holds_as_it_is_set_tells_the_next_time() {
        let (mut w, already) = Watch::set(1, rule(quota(90), Repeat::Once), &claude(93.0), T);
        assert!(already && w.waits_again());
        assert_eq!(w.step(&claude(94.0), T + 5), None);
        assert_eq!(w.step(&claude(10.0), T + 10), None);
        assert_eq!(w.step(&claude(90.0), T + 15), fired("90"));
        let (w, already) = Watch::set(1, rule(quota(90), Repeat::Once), &claude(50.0), T);
        assert!(!already && !w.waits_again());
        // Not read yet: armed, it tells at the first reading that holds.
        let (mut w, already) = Watch::set(1, rule(quota(90), Repeat::Once), &Seen::default(), T);
        assert!(!already && w.armed);
        assert_eq!(w.step(&claude(93.0), T + 5), fired("93"));
    }

    #[test]
    fn a_low_battery_tells_on_battery_and_again_after_a_charge() {
        let mut w = watch(Condition::BatteryLow { percent: 20 });
        assert_eq!(w.step(&battery(21, false), T), None);
        assert_eq!(w.step(&battery(15, true), T + 5), None, "on the charger");
        assert_eq!(w.step(&battery(20, false), T + 10), fired("20"));
        assert_eq!(w.step(&battery(21, false), T + 15), None);
        assert_eq!(w.step(&battery(22, false), T + 20), None);
        assert_eq!(w.step(&battery(19, false), T + 25), None, "it hovered");
        assert_eq!(w.step(&battery(23, false), T + 30), None);
        assert_eq!(w.step(&battery(20, false), T + 35), fired("20"));
        // Plugged in arms it again whatever the level.
        assert_eq!(w.step(&battery(12, true), T + 40), None);
        assert_eq!(w.step(&battery(12, false), T + 45), fired("12"));
    }

    #[test]
    fn a_charged_battery_tells_on_the_charger_at_its_level() {
        let mut w = watch(Condition::BatteryCharged { percent: 80 });
        assert_eq!(w.step(&battery(90, false), T), None, "not plugged in");
        assert_eq!(w.step(&battery(79, true), T + 5), None);
        assert_eq!(w.step(&battery(80, true), T + 10), fired("80"));
        assert_eq!(w.step(&battery(78, true), T + 15), None);
        assert_eq!(w.step(&battery(81, true), T + 20), None, "it hovered");
        assert_eq!(
            w.step(&battery(85, false), T + 25),
            None,
            "unplugged: armed"
        );
        assert_eq!(w.step(&battery(84, true), T + 30), fired("84"));
        // To 100 %: when macOS says it is full.
        let mut full = watch(Condition::BatteryCharged { percent: 100 });
        assert_eq!(full.step(&battery(99, true), T), None);
        assert_eq!(full.step(&battery(100, true), T + 5), fired("100"));
    }

    #[test]
    fn a_disk_tells_under_its_line_and_again_after_a_real_cleanup() {
        let mut w = watch(Condition::DiskFree { gb: 10 });
        assert_eq!(w.step(&disk(10), T), None, "10.5 GB free");
        assert_eq!(w.step(&disk(9), T + 5), fired("9"));
        assert_eq!(w.step(&disk(10), T + 10), None);
        assert_eq!(
            w.step(&disk(9), T + 15),
            None,
            "a gigabyte back is no cleanup"
        );
        assert_eq!(w.step(&disk(11), T + 20), None);
        assert!(w.armed, "11.5 GB: past 10 and a tenth");
        assert_eq!(w.step(&disk(8), T + 25), fired("8"));
        // A large line asks for a tenth of it back.
        let mut big = watch(Condition::DiskFree { gb: 100 });
        assert_eq!(big.step(&disk(90), T), fired("90"));
        assert_eq!(big.step(&disk(105), T + 5), None);
        assert!(!big.armed);
        assert_eq!(big.step(&disk(110), T + 10), None);
        assert!(big.armed);
    }

    #[test]
    fn a_busy_processor_tells_after_its_minutes_on_end_through_a_short_dip() {
        let busy = Condition::CpuBusy {
            percent: 80,
            minutes: 2,
        };
        let mut w = watch(busy.clone());
        assert_eq!(w.step(&cpu(0.9), T), None);
        assert_eq!(w.step(&cpu(0.85), T + 60), None);
        // A dip of ten seconds does not start the count again.
        assert_eq!(w.step(&cpu(0.4), T + 100), None);
        assert_eq!(w.step(&cpu(0.9), T + 110), None);
        assert_eq!(w.step(&cpu(0.9), T + 119), None);
        assert_eq!(w.step(&cpu(0.91), T + 120), fired("91"));
        // It tells again only after a calm minute well under its line.
        assert_eq!(w.step(&cpu(0.75), T + 130), None);
        assert_eq!(w.step(&cpu(0.75), T + 300), None);
        assert!(!w.armed, "75 is not ten points under 80");
        assert_eq!(w.step(&cpu(0.3), T + 310), None);
        assert_eq!(w.step(&cpu(0.3), T + 369), None);
        assert!(!w.armed);
        assert_eq!(w.step(&cpu(0.3), T + 370), None);
        assert!(w.armed);
        // A dip of half a minute starts the count again.
        let mut w = watch(busy);
        assert_eq!(w.step(&cpu(0.9), T), None);
        assert_eq!(w.step(&cpu(0.4), T + 90), None);
        assert_eq!(w.step(&cpu(0.4), T + 115), None);
        assert_eq!(w.step(&cpu(0.9), T + 125), None);
        assert_eq!(w.step(&cpu(0.9), T + 200), None, "75 s since it came back");
        assert_eq!(w.step(&cpu(0.9), T + 245), fired("90"));
        // The Mac slept: the spell is not counted through the gap.
        let mut w = watch(Condition::CpuBusy {
            percent: 80,
            minutes: 2,
        });
        assert_eq!(w.step(&cpu(0.9), T), None);
        w.pause();
        assert_eq!(w.step(&cpu(0.9), T + 7200), None);
        assert_eq!(w.step(&cpu(0.9), T + 7320), fired("90"));
    }

    #[test]
    fn a_hot_mac_tells_once_it_stayed_hot_and_again_after_it_cooled() {
        let mut w = watch(Condition::MacHot);
        assert_eq!(w.step(&heat(true), T), None);
        assert_eq!(w.step(&heat(false), T + 10), None);
        assert_eq!(w.step(&heat(true), T + 20), None);
        assert_eq!(w.step(&heat(true), T + 49), None);
        assert_eq!(w.step(&heat(true), T + 50), HAPPENED);
        assert_eq!(w.step(&heat(false), T + 60), None);
        assert_eq!(w.step(&heat(true), T + 100), None, "cool for a moment only");
        assert_eq!(w.step(&heat(false), T + 110), None);
        assert_eq!(w.step(&heat(false), T + 230), None);
        assert!(w.armed);
    }

    #[test]
    fn the_network_lost_is_not_a_blip_and_back_needs_a_loss_seen() {
        let mut lost = watch(Condition::NetworkLost);
        assert_eq!(lost.step(&online(false), T), None);
        assert_eq!(lost.step(&online(true), T + 5), None, "a blip");
        assert_eq!(lost.step(&online(false), T + 10), None);
        assert_eq!(lost.step(&online(false), T + 20), HAPPENED);
        assert_eq!(lost.step(&online(false), T + 60), None, "told once");
        assert_eq!(lost.step(&online(true), T + 70), None);
        assert!(lost.armed);

        let mut back = watch(Condition::NetworkBack);
        assert_eq!(back.step(&online(true), T), None, "it never went");
        assert_eq!(back.step(&online(false), T + 5), None);
        assert_eq!(back.step(&online(true), T + 8), None, "a blip");
        assert_eq!(back.step(&online(false), T + 10), None);
        assert_eq!(back.step(&online(false), T + 25), None);
        assert_eq!(back.step(&online(true), T + 30), HAPPENED);
        assert_eq!(back.step(&online(true), T + 35), None);
        // Every time: the next loss, the next return.
        assert_eq!(back.step(&online(false), T + 40), None);
        assert_eq!(back.step(&online(false), T + 55), None);
        assert_eq!(back.step(&online(true), T + 60), HAPPENED);
    }

    #[test]
    fn a_quota_starting_afresh_tells_for_a_window_that_was_getting_full() {
        let reset = Condition::QuotaReset {
            tool: Tool::Claude,
            window: Window::Any,
        };
        let mut w = watch(reset.clone());
        // The week's window at 12 % is not followed; the 5-hour one is.
        assert_eq!(w.step(&claude(60.0), T), None);
        assert_eq!(w.step(&claude(61.0), T + 60), None);
        assert_eq!(w.step(&claude(0.0), T + 120), HAPPENED);
        assert_eq!(w.step(&claude(1.0), T + 180), None);
        assert_eq!(w.step(&claude(30.0), T + 240), None);
        assert_eq!(w.step(&claude(2.0), T + 300), HAPPENED, "the next window");
        // One that was never seen getting full says nothing.
        let mut w = watch(reset);
        assert_eq!(w.step(&claude(3.0), T), None);
        assert_eq!(w.step(&claude(0.0), T + 60), None);
    }

    #[test]
    fn a_quiet_agent_tells_once_after_it_was_seen_replying() {
        let replied = |last: u64| {
            seen(
                &["agents"],
                vec![Reading::Agent {
                    tool: Tool::Claude,
                    account: 0,
                    last_at: Some(last),
                }],
            )
        };
        let quiet = Condition::AgentQuiet {
            tool: Tool::Claude,
            minutes: 2,
        };
        // Its last reply was long ago as the watch begins: nothing to wait for.
        let mut w = watch(quiet.clone());
        assert_eq!(w.step(&replied(T - 3600), T), None);
        assert_eq!(w.step(&replied(T - 3600), T + 600), None);
        // It replies, then stops.
        assert_eq!(w.step(&replied(T + 630), T + 660), None);
        assert_eq!(w.step(&replied(T + 700), T + 720), None);
        assert_eq!(w.step(&replied(T + 700), T + 819), None);
        assert_eq!(w.step(&replied(T + 700), T + 820), HAPPENED);
        assert_eq!(w.step(&replied(T + 700), T + 900), None, "told once");
        // The next task.
        assert_eq!(w.step(&replied(T + 1000), T + 1010), None);
        assert_eq!(w.step(&replied(T + 1000), T + 1130), HAPPENED);
        // Codex is not read: unknown.
        let mut codex = watch(Condition::AgentQuiet {
            tool: Tool::Codex,
            minutes: 2,
        });
        assert_eq!(codex.step(&replied(T), T + 600), None);
        assert_eq!(codex.memo, Memo::None);
    }

    #[test]
    fn a_meeting_is_told_once_and_never_once_it_began() {
        let meeting = |id: &str, title: &str, start: u64| Reading::Meeting {
            id: id.into(),
            title: title.into(),
            start,
        };
        let day = |_now: u64| {
            seen(
                &["agenda"],
                vec![
                    meeting("a", "Sync", T + 600),
                    meeting("b", "Review", T + 4000),
                ],
            )
        };
        let mut w = watch(Condition::MeetingIn { minutes: 5 });
        assert_eq!(w.step(&day(T), T), None, "in ten minutes");
        assert_eq!(
            w.step(&day(T), T + 300),
            Some(Fire {
                value: Some("Sync".into()),
                missed: false,
                due: Some(T + 600),
            }),
            "with its start, for what is said of it later"
        );
        assert_eq!(w.step(&day(T), T + 310), None, "once");
        assert_eq!(bare(w.step(&day(T), T + 3700)), fired("Review"));
        // Wibble comes on after it began: never told.
        let mut late = watch(Condition::MeetingIn { minutes: 5 });
        assert_eq!(late.step(&day(T), T + 601), None);
        // Already within its lead as the watch is set: not told.
        let (mut w, already) = Watch::set(
            1,
            rule(Condition::MeetingIn { minutes: 15 }, Repeat::Every),
            &day(T),
            T,
        );
        assert!(already);
        assert_eq!(w.step(&day(T), T + 5), None);
        assert_eq!(bare(w.step(&day(T), T + 3200)), fired("Review"));
        // The calendar off: unknown, and what was told is kept.
        assert_eq!(w.step(&Seen::default(), T + 3300), None);
        assert_eq!(w.memo, Memo::Names(vec!["a".into(), "b".into()]));
        // No meeting ahead is not a module that is off.
        let empty = seen(&["agenda"], Vec::new());
        assert_eq!(
            now_of(&Condition::MeetingIn { minutes: 5 }, &empty, T),
            Now::Nothing
        );
    }

    #[test]
    fn a_focus_and_a_call_tell_when_they_end_after_they_were_seen_on() {
        let focus = |on| seen(&["focus"], vec![Reading::Focus(on)]);
        let mut w = watch(Condition::FocusEnds);
        assert_eq!(w.step(&focus(false), T), None, "none was on");
        assert_eq!(w.step(&focus(true), T + 10), None);
        assert_eq!(w.step(&focus(false), T + 20), None);
        assert_eq!(w.step(&focus(true), T + 22), None, "back on at once");
        assert_eq!(w.step(&focus(false), T + 30), None);
        assert_eq!(w.step(&focus(false), T + 34), None);
        assert_eq!(w.step(&focus(false), T + 35), HAPPENED);
        assert_eq!(w.step(&focus(false), T + 40), None);

        let call = |on| seen(&["calls"], vec![Reading::Call(on)]);
        let mut w = watch(Condition::CallEnds);
        assert_eq!(w.step(&call(false), T), None);
        assert_eq!(w.step(&call(true), T + 10), None);
        assert_eq!(w.step(&call(false), T + 20), HAPPENED);
        assert_eq!(w.step(&call(false), T + 30), None);
        assert_eq!(w.step(&call(true), T + 40), None);
        assert_eq!(w.step(&call(false), T + 50), HAPPENED);
    }

    #[test]
    fn a_clock_watch_is_due_today_if_still_ahead_else_tomorrow_then_daily() {
        let ten = daytime::timestamp(2026, 11, 12, 10, 0).unwrap();
        let at = |day: u32, hour: u32, minute: u32| {
            daytime::timestamp(2026, 11, day, hour, minute).unwrap()
        };
        assert_eq!(next_due(17 * 60, ten), at(12, 17, 0));
        assert_eq!(next_due(9 * 60 + 30, ten), at(13, 9, 30));
        assert_eq!(next_due(10 * 60, ten), at(13, 10, 0), "this very minute");
        assert_eq!(next_due(23 * 60, at(12, 23, 30)), at(13, 23, 0));
        assert_eq!(next_due(5, at(12, 23, 59)), at(13, 0, 5));

        let clock = Condition::Clock {
            at: 17 * 60,
            text: "call Paul".into(),
        };
        let (mut w, already) = Watch::set(1, rule(clock, Repeat::Every), &Seen::default(), ten);
        assert!(!already);
        assert_eq!(w.memo, Memo::Due(at(12, 17, 0)));
        assert_eq!(w.step(&Seen::default(), at(12, 16, 59)), None);
        assert_eq!(bare(w.step(&Seen::default(), at(12, 17, 0))), HAPPENED);
        assert_eq!(w.memo, Memo::Due(at(13, 17, 0)), "the same time tomorrow");
        assert_eq!(w.step(&Seen::default(), at(12, 17, 1)), None);
        // The Mac slept through it: told late, as Wibble was running,
        // with the time it was due.
        assert_eq!(
            w.step(&Seen::default(), at(13, 20, 0)),
            Some(Fire {
                value: None,
                missed: false,
                due: Some(at(13, 17, 0)),
            })
        );
        // A time kept from another time zone (here, one that is not 5 pm
        // on this Mac's clock) is set right: 5 pm here.
        w.memo = Memo::Due(at(14, 11, 0));
        assert_eq!(w.step(&Seen::default(), at(14, 9, 0)), None);
        assert_eq!(w.memo, Memo::Due(at(14, 17, 0)));
        assert_eq!(w.step(&Seen::default(), at(14, 11, 0)), None);
        assert_eq!(w.memo, Memo::Due(at(14, 17, 0)));
    }

    #[test]
    fn a_watch_read_at_launch_makes_nothing_up() {
        let ten = daytime::timestamp(2026, 11, 12, 10, 0).unwrap();
        let read = |w: &Watch| Watch::from_value(&w.to_value()).unwrap();
        // A level kept armed, and what it remembered of a spell dropped.
        let mut busy = watch(Condition::CpuBusy {
            percent: 80,
            minutes: 2,
        });
        busy.step(&cpu(0.9), T);
        assert_eq!(busy.memo, Memo::Since(T));
        let back = read(&busy);
        assert!(back.armed && back.fresh);
        assert_eq!(back.memo, Memo::None);
        assert_eq!((back.id, back.set_at, &back.rule), (1, T, &busy.rule));
        // A level that told stays told.
        let mut told = watch(quota(90));
        told.step(&claude(95.0), T);
        let mut back = read(&told);
        assert!(back.waits_again());
        assert_eq!(back.step(&claude(96.0), T + 10), None);
        // An armed level that holds at the first reading tells, once.
        let mut armed = read(&watch(quota(90)));
        assert_eq!(armed.step(&claude(96.0), T), fired("96"));
        assert_eq!(armed.step(&claude(96.0), T + 5), None);
        // An event's first half seen before the quit is forgotten.
        let mut back_online = watch(Condition::NetworkBack);
        back_online.step(&online(false), T);
        back_online.step(&online(false), T + 30);
        let mut again = read(&back_online);
        assert_eq!(again.memo, Memo::None);
        assert_eq!(again.step(&online(true), T + 9000), None);
        // The meetings told are kept.
        let mut meeting = watch(Condition::MeetingIn { minutes: 5 });
        meeting.memo = Memo::Names(vec!["a".into()]);
        assert_eq!(read(&meeting).memo, meeting.memo);
        // A clock time passed while Wibble was closed: an hour at most is
        // told late, more is only kept as missed.
        let clock = |hour: u16| {
            Watch::set(
                1,
                rule(
                    Condition::Clock {
                        at: hour * 60,
                        text: String::new(),
                    },
                    Repeat::Once,
                ),
                &Seen::default(),
                ten,
            )
            .0
        };
        let at = |hour: u32, minute: u32| daytime::timestamp(2026, 11, 12, hour, minute).unwrap();
        let mut late = read(&clock(11));
        assert_eq!(bare(late.step(&Seen::default(), at(11, 40))), HAPPENED);
        let mut missed = read(&clock(11));
        assert_eq!(
            missed.step(&Seen::default(), at(12, 1)),
            Some(Fire {
                value: None,
                missed: true,
                due: Some(at(11, 0)),
            })
        );
        let mut ahead = read(&clock(11));
        assert_eq!(ahead.step(&Seen::default(), at(10, 30)), None);
        assert!(!ahead.fresh);
        assert_eq!(bare(ahead.step(&Seen::default(), at(11, 0))), HAPPENED);
        // A rule that is not of the catalog is no watch.
        let mut odd = watch(quota(90)).to_value();
        odd["rule"]["when"] = "moon_phase".into();
        assert_eq!(Watch::from_value(&odd), None);
        assert_eq!(Watch::from_value(&serde_json::json!({ "id": 3 })), None);
    }

    #[test]
    fn what_reads_now_is_shown_or_said_off() {
        assert_eq!(now_of(&quota(90), &claude(62.7), T), Now::Percent(62));
        assert_eq!(now_of(&quota(90), &Seen::default(), T), Now::Off);
        assert_eq!(
            now_of(&Condition::DiskFree { gb: 10 }, &disk(212), T),
            Now::Gb(212)
        );
        assert_eq!(
            now_of(&Condition::NetworkLost, &online(true), T),
            Now::Flag(true)
        );
        assert_eq!(
            now_of(
                &Condition::BatteryLow { percent: 20 },
                &battery(82, false),
                T
            ),
            Now::Percent(82)
        );
        let clock = Condition::Clock {
            at: 0,
            text: String::new(),
        };
        assert_eq!(now_of(&clock, &Seen::default(), T), Now::Nothing);
    }

    #[test]
    fn what_is_seen_comes_from_the_survey() {
        use crate::module::Surveyed;
        let module = |id, readings: Vec<Reading>| Surveyed {
            id,
            name: String::new(),
            cards: Vec::new(),
            glance: None,
            menu: Vec::new(),
            readings,
        };
        let survey = Survey {
            modules: vec![
                module("battery", battery(50, false).readings),
                module("disk", Vec::new()),
                module("network", vec![Reading::Online(true)]),
            ],
        };
        let seen = Seen::of(&survey);
        assert_eq!(seen.live, ["battery", "network"]);
        assert_eq!(seen.readings.len(), 2);
        assert!(seen.reads(Kind::Clock) && seen.reads(Kind::NetworkBack));
        assert!(!seen.reads(Kind::DiskFree));
    }
}
