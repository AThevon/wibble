//! A watch in words, made from its rule alone: its noun phrase ("Claude
//! Code quota at 98%"), the line that offers its kind, the fact once it
//! fired ("The Claude Code quota is at 98%."), and what its module reads
//! now. Never an engine's words.

use crate::daytime;
use crate::i18n::{Lang, Tr};
use crate::module::watch::{Condition, Kind, Repeat, Rule, Window};

use super::engine::Now;

/// "98%", "98 %".
pub fn percent(n: impl ToString, tr: &Tr) -> String {
    tr.with("watches.percent", &[("n", &n.to_string())])
}

/// "10 GB", "10 Go".
pub fn gb(n: impl ToString, tr: &Tr) -> String {
    tr.with("watches.gb", &[("n", &n.to_string())])
}

/// "5 min".
pub fn minutes(n: impl ToString, tr: &Tr) -> String {
    tr.with("watches.minutes", &[("n", &n.to_string())])
}

/// A time of day, from minutes after midnight: "5 pm", "5:05 pm" in
/// English, "17 h", "17 h 05" in French.
pub fn time(at: u16, tr: &Tr) -> String {
    let (hour, minute) = ((at / 60) % 24, at % 60);
    let m = format!("{minute:02}");
    let (h, key) = match tr.lang() {
        Lang::En => {
            let h = match hour % 12 {
                0 => 12,
                h => h,
            };
            let key = match (hour < 12, minute == 0) {
                (true, true) => "watches.am",
                (true, false) => "watches.am_minutes",
                (false, true) => "watches.pm",
                (false, false) => "watches.pm_minutes",
            };
            (h, key)
        }
        Lang::Fr if minute == 0 => (hour, "watches.pm"),
        Lang::Fr => (hour, "watches.pm_minutes"),
    };
    tr.with(key, &[("h", &h.to_string()), ("m", &m)])
}

/// The local time of day of a moment, in minutes after midnight.
pub fn minute_at(at: u64) -> u16 {
    daytime::of(at).map_or(0, |time| (time.hour * 60 + time.minute) as u16)
}

/// The rule as a noun phrase, to follow "Tell me when:" or "I watch for:"
/// ("Claude Code quota at 98%", "battery charged to 80%", "at 5 pm: call
/// Paul").
pub fn rule(rule: &Rule, tr: &Tr) -> String {
    match &rule.when {
        Condition::Quota {
            tool,
            percent: line,
            window,
        } => {
            let key = match window {
                Window::Any => "watches.rule.quota",
                Window::FiveHours => "watches.rule.quota_five",
                Window::Week => "watches.rule.quota_week",
            };
            tr.with(key, &[("tool", tool.name()), ("pct", &percent(line, tr))])
        }
        Condition::QuotaReset { tool, window } => {
            let key = match window {
                Window::Any => "watches.rule.quota_reset",
                Window::FiveHours => "watches.rule.quota_reset_five",
                Window::Week => "watches.rule.quota_reset_week",
            };
            tr.with(key, &[("tool", tool.name())])
        }
        Condition::AgentQuiet { tool, minutes: n } => tr.with(
            "watches.rule.agent_quiet",
            &[("tool", tool.name()), ("n", &minutes(n, tr))],
        ),
        Condition::BatteryLow { percent: line } => {
            tr.with("watches.rule.battery_low", &[("pct", &percent(line, tr))])
        }
        Condition::BatteryCharged { percent: line } => tr.with(
            "watches.rule.battery_charged",
            &[("pct", &percent(line, tr))],
        ),
        Condition::DiskFree { gb: line } => {
            tr.with("watches.rule.disk_free", &[("gb", &gb(line, tr))])
        }
        Condition::CpuBusy {
            percent: line,
            minutes: n,
        } => tr.with(
            "watches.rule.cpu_busy",
            &[("pct", &percent(line, tr)), ("n", &minutes(n, tr))],
        ),
        Condition::MacHot => tr.get("watches.rule.mac_hot").to_string(),
        Condition::NetworkLost => tr.get("watches.rule.network_lost").to_string(),
        Condition::NetworkBack => tr.get("watches.rule.network_back").to_string(),
        Condition::MeetingIn { minutes: n } => {
            tr.with("watches.rule.meeting_in", &[("n", &minutes(n, tr))])
        }
        Condition::FocusEnds => tr.get("watches.rule.focus_ends").to_string(),
        Condition::CallEnds => tr.get("watches.rule.call_ends").to_string(),
        Condition::Clock { at, text } if text.is_empty() => {
            tr.with("watches.rule.clock", &[("time", &time(*at, tr))])
        }
        Condition::Clock { at, text } => tr.with(
            "watches.rule.clock_text",
            &[("time", &time(*at, tr)), ("text", text)],
        ),
    }
}

/// The rule's phrase as written for its sentence, with its slots
/// (`{tool}`, `{pct}`, `{gb}`, `{n}`, `{time}`, `{text}`) for the pills: a
/// quota's window is a pill of its own, so the plain phrase.
pub fn template(when: &Condition) -> &'static str {
    match when {
        Condition::Quota { .. } => "watches.rule.quota",
        Condition::QuotaReset { .. } => "watches.rule.quota_reset",
        Condition::AgentQuiet { .. } => "watches.rule.agent_quiet",
        Condition::BatteryLow { .. } => "watches.rule.battery_low",
        Condition::BatteryCharged { .. } => "watches.rule.battery_charged",
        Condition::DiskFree { .. } => "watches.rule.disk_free",
        Condition::CpuBusy { .. } => "watches.rule.cpu_busy",
        Condition::MacHot => "watches.rule.mac_hot",
        Condition::NetworkLost => "watches.rule.network_lost",
        Condition::NetworkBack => "watches.rule.network_back",
        Condition::MeetingIn { .. } => "watches.rule.meeting_in",
        Condition::FocusEnds => "watches.rule.focus_ends",
        Condition::CallEnds => "watches.rule.call_ends",
        Condition::Clock { text, .. } if text.is_empty() => "watches.rule.clock",
        Condition::Clock { .. } => "watches.rule.clock_text",
    }
}

/// A phrase cut at its slots: its runs of words (`Ok`) and the names of
/// its slots (`Err`), in order.
pub fn slots(phrase: &str) -> Vec<Result<String, String>> {
    let mut out = Vec::new();
    let mut rest = phrase;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}').map(|at| open + at) else {
            break;
        };
        if open > 0 {
            out.push(Ok(rest[..open].to_string()));
        }
        out.push(Err(rest[open + 1..close].to_string()));
        rest = &rest[close + 1..];
    }
    if !rest.is_empty() {
        out.push(Ok(rest.to_string()));
    }
    out
}

/// `text` with its first letter small, to go on in a sentence.
pub fn small(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_lowercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// `text` with its first letter a capital, to stand alone on a line.
pub fn capital(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// The rule's phrase on a line of its own.
pub fn title(of: &Rule, tr: &Tr) -> String {
    capital(&rule(of, tr))
}

/// The line that offers a kind in the chooser.
pub fn pick(kind: Kind, tr: &Tr) -> String {
    let key = match kind {
        Kind::Quota => "watches.pick.quota",
        Kind::QuotaReset => "watches.pick.quota_reset",
        Kind::AgentQuiet => "watches.pick.agent_quiet",
        Kind::BatteryLow => "watches.pick.battery_low",
        Kind::BatteryCharged => "watches.pick.battery_charged",
        Kind::DiskFree => "watches.pick.disk_free",
        Kind::CpuBusy => "watches.pick.cpu_busy",
        Kind::MacHot => "watches.pick.mac_hot",
        Kind::NetworkLost => "watches.pick.network_lost",
        Kind::NetworkBack => "watches.pick.network_back",
        Kind::MeetingIn => "watches.pick.meeting_in",
        Kind::FocusEnds => "watches.pick.focus_ends",
        Kind::CallEnds => "watches.pick.call_ends",
        Kind::Clock => "watches.pick.clock",
    };
    tr.get(key).to_string()
}

/// What happened, once the rule fired, as a sentence: `value` is what was
/// read then, bare (a percentage, gigabytes left, a meeting's title),
/// else what the rule asked for.
pub fn fired(of: &Rule, value: Option<&str>, tr: &Tr) -> String {
    match &of.when {
        Condition::Quota {
            tool,
            percent: line,
            ..
        } => {
            let read = value.map_or_else(|| percent(line, tr), |v| percent(v, tr));
            tr.with(
                "watches.fired.quota",
                &[("tool", tool.name()), ("pct", &read)],
            )
        }
        Condition::QuotaReset { tool, .. } => {
            tr.with("watches.fired.quota_reset", &[("tool", tool.name())])
        }
        Condition::AgentQuiet { tool, minutes: n } => tr.with(
            "watches.fired.agent_quiet",
            &[("tool", tool.name()), ("n", &minutes(n, tr))],
        ),
        Condition::BatteryLow { percent: line } => {
            let read = value.map_or_else(|| percent(line, tr), |v| percent(v, tr));
            tr.with("watches.fired.battery_low", &[("pct", &read)])
        }
        Condition::BatteryCharged { percent: line } => {
            let read = value.map_or_else(|| percent(line, tr), |v| percent(v, tr));
            tr.with("watches.fired.battery_charged", &[("pct", &read)])
        }
        Condition::DiskFree { gb: line } => {
            let read = value.map_or_else(|| gb(line, tr), |v| gb(v, tr));
            tr.with("watches.fired.disk_free", &[("gb", &read)])
        }
        Condition::CpuBusy {
            percent: line,
            minutes: n,
        } => tr.with(
            "watches.fired.cpu_busy",
            &[("pct", &percent(line, tr)), ("n", &minutes(n, tr))],
        ),
        Condition::MacHot => tr.get("watches.fired.mac_hot").to_string(),
        Condition::NetworkLost => tr.get("watches.fired.network_lost").to_string(),
        Condition::NetworkBack => tr.get("watches.fired.network_back").to_string(),
        Condition::MeetingIn { minutes: n } => match value.filter(|title| !title.is_empty()) {
            Some(title) => tr.with(
                "watches.fired.meeting_in",
                &[("title", title), ("n", &minutes(n, tr))],
            ),
            None => tr.with("watches.fired.meeting_untitled", &[("n", &minutes(n, tr))]),
        },
        Condition::FocusEnds => tr.get("watches.fired.focus_ends").to_string(),
        Condition::CallEnds => tr.get("watches.fired.call_ends").to_string(),
        Condition::Clock { at, text } if text.is_empty() => {
            tr.with("watches.fired.clock", &[("time", &time(*at, tr))])
        }
        Condition::Clock { at, text } => tr.with(
            "watches.fired.clock_text",
            &[("time", &time(*at, tr)), ("text", text)],
        ),
    }
}

/// A meeting a watch told of, said at `now`: how long is left before it
/// starts ("Sync starts in 4 min."), or that it began ("Sync began at
/// 2 pm."), so an alert read late does not announce what is past.
pub fn meeting(title: Option<&str>, start: u64, now: u64, tr: &Tr) -> String {
    let title = title.filter(|title| !title.is_empty());
    if now >= start {
        let time = time(minute_at(start), tr);
        return match title {
            Some(title) => tr.with(
                "watches.fired.meeting_began",
                &[("title", title), ("time", &time)],
            ),
            None => tr.with("watches.fired.meeting_began_untitled", &[("time", &time)]),
        };
    }
    let left = minutes((start - now).div_ceil(60), tr);
    match title {
        Some(title) => tr.with(
            "watches.fired.meeting_in",
            &[("title", title), ("n", &left)],
        ),
        None => tr.with("watches.fired.meeting_untitled", &[("n", &left)]),
    }
}

/// A clock watch said after its time: "It was 5 pm: call Paul".
pub fn clock_was(at: u16, text: &str, tr: &Tr) -> String {
    if text.is_empty() {
        tr.with("watches.late.clock", &[("time", &time(at, tr))])
    } else {
        tr.with(
            "watches.late.clock_text",
            &[("time", &time(at, tr)), ("text", text)],
        )
    }
}

/// "Once", "Every time".
pub fn times(repeat: Repeat, tr: &Tr) -> &'static str {
    match repeat {
        Repeat::Once => tr.get("watches.once"),
        Repeat::Every => tr.get("watches.every"),
    }
}

/// What `when`'s module reads now, in a few words ("62%", "online",
/// "next: Sync, 3 pm"); `None` when there is nothing to show.
pub fn reading(when: &Condition, now: &Now, tr: &Tr) -> Option<String> {
    let flag = |on: bool, yes: &'static str, no: &'static str| {
        Some(tr.get(if on { yes } else { no }).to_string())
    };
    match now {
        Now::Off | Now::Nothing => match (when, now) {
            (Condition::MeetingIn { .. }, Now::Nothing) => {
                Some(tr.get("watches.now.no_meeting").to_string())
            }
            (Condition::AgentQuiet { .. }, Now::Nothing) => {
                Some(tr.get("watches.now.never").to_string())
            }
            _ => None,
        },
        Now::Percent(n) => Some(percent(n, tr)),
        Now::Gb(n) => Some(tr.with("watches.now.gb", &[("value", &gb(n, tr))])),
        Now::Flag(on) => match when {
            Condition::MacHot => flag(*on, "watches.now.hot", "watches.now.cool"),
            Condition::FocusEnds => flag(*on, "watches.now.focus", "watches.now.no_focus"),
            Condition::CallEnds => flag(*on, "watches.now.call", "watches.now.no_call"),
            _ => flag(*on, "watches.now.online", "watches.now.offline"),
        },
        Now::Meeting { title, start } => Some(tr.with(
            "watches.now.meeting",
            &[("title", title), ("time", &time(minute_at(*start), tr))],
        )),
        Now::Ago(seconds) if *seconds < 60 => Some(tr.get("watches.now.just").to_string()),
        Now::Ago(seconds) => {
            Some(tr.with("watches.now.ago", &[("time", &minutes(seconds / 60, tr))]))
        }
    }
}

/// "a, b and c".
pub fn list(items: &[String], tr: &Tr) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => tr.with("watches.and", &[("list", &most.join(", ")), ("last", last)]),
    }
}

/// When a watch fired, beside it: "Today, 2:05 pm", "Yesterday, 9 am",
/// "3 days ago, 9 am".
pub fn when(at: u64, now: u64, tr: &Tr) -> String {
    let clock = time(minute_at(at), tr);
    // Noon of each day, a day apart whatever the clocks did.
    let noon = |moment: u64| {
        daytime::date_of(moment)
            .and_then(|date| daytime::timestamp(date.year, date.month, date.day, 12, 0))
    };
    let days = match (noon(at), noon(now)) {
        (Some(then), Some(today)) => (today.saturating_sub(then) + 43_200) / 86_400,
        _ => 0,
    };
    match days {
        0 => tr.with("watches.today", &[("time", &clock)]),
        1 => tr.with("watches.yesterday", &[("time", &clock)]),
        n => tr.with(
            "watches.days_ago",
            &[("n", &n.to_string()), ("time", &clock)],
        ),
    }
}
