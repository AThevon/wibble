//! The lines of the agents' own files, read without loading them whole:
//! the new end of a transcript since the last look, or the last stretch
//! of a log, and what one line of Claude Code's transcripts and of Codex's
//! rollouts says about usage and quotas. Pure but for the file reads.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use serde::Deserialize;

/// A quota window's length, as the tools name them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Span {
    FiveHours,
    Week,
    /// Any other length, in minutes.
    Minutes(u32),
}

impl Span {
    /// Codex gives a window's length in minutes (300, sometimes 299).
    pub(crate) fn of_minutes(minutes: i64) -> Span {
        match minutes {
            295..=305 => Span::FiveHours,
            10_070..=10_090 => Span::Week,
            m => Span::Minutes(u32::try_from(m.max(1)).unwrap_or(u32::MAX)),
        }
    }

    /// Claude Code's names: `five_hour`, `seven_day` (and `seven_day_opus`...).
    pub(crate) fn of_name(name: &str) -> Option<Span> {
        if name == "five_hour" {
            Some(Span::FiveHours)
        } else if name.starts_with("seven_day") {
            Some(Span::Week)
        } else {
            None
        }
    }

    pub(crate) fn seconds(self) -> u64 {
        match self {
            Span::FiveHours => 5 * 3600,
            Span::Week => 7 * 24 * 3600,
            Span::Minutes(m) => u64::from(m) * 60,
        }
    }
}

/// A quota window as last reported: how much of it is used, in percent,
/// and when it starts afresh (seconds since the epoch).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Window {
    pub(crate) span: Span,
    pub(crate) used: f32,
    pub(crate) resets_at: Option<u64>,
}

impl Window {
    /// The share used at `now`: nothing once its reset has passed.
    pub(crate) fn used_at(&self, now: u64) -> f32 {
        match self.resets_at {
            Some(at) if at <= now => 0.0,
            _ => self.used.clamp(0.0, 100.0),
        }
    }

    /// Whether the window has started afresh by `now`.
    pub(crate) fn reset_by(&self, now: u64) -> bool {
        self.resets_at.is_some_and(|at| at <= now)
    }
}

/// How far a file was read: the byte after the last whole line taken.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Tail {
    pub(crate) offset: u64,
    /// Whether the file was read once already.
    pub(crate) begun: bool,
}

impl Tail {
    /// The whole lines added to `path` since the last call, at most the
    /// last `cap` bytes of them (the first call reads only the file's last
    /// `cap` bytes, from its first whole line). A file that shrank is read
    /// again from its end. A line not ended yet waits for the next call.
    pub(crate) fn read_new(&mut self, path: &Path, cap: u64) -> Vec<String> {
        let Ok(mut file) = File::open(path) else {
            return Vec::new();
        };
        let len = file.metadata().map(|m| m.len()).unwrap_or(0);
        if len < self.offset {
            self.offset = 0;
            self.begun = false;
        }
        let mut start = if self.begun { self.offset } else { 0 };
        let skipping = len.saturating_sub(start) > cap || (!self.begun && len > cap);
        if skipping {
            start = len.saturating_sub(cap);
        }
        self.begun = true;
        if start >= len {
            self.offset = len;
            return Vec::new();
        }
        let mut bytes = Vec::new();
        if file.seek(SeekFrom::Start(start)).is_err()
            || file.take(len - start).read_to_end(&mut bytes).is_err()
        {
            return Vec::new();
        }
        let mut from = 0;
        if skipping && start > 0 {
            // Mid-line: the part before the first line break is cut.
            match bytes.iter().position(|&b| b == b'\n') {
                Some(cut) => from = cut + 1,
                None => {
                    self.offset = start + bytes.len() as u64;
                    return Vec::new();
                }
            }
        }
        let Some(last) = bytes.iter().rposition(|&b| b == b'\n') else {
            self.offset = start + from as u64;
            return Vec::new();
        };
        let lines = split_lines(&bytes[from.min(last + 1)..=last]);
        self.offset = start + last as u64 + 1;
        lines
    }
}

/// The whole lines of the last `cap` bytes of `path`, oldest first.
pub(crate) fn last_lines(path: &Path, cap: u64) -> Vec<String> {
    Tail::default().read_new(path, cap)
}

fn split_lines(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|&b| b == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| String::from_utf8_lossy(line).into_owned())
        .collect()
}

/// Seconds since the epoch of an RFC 3339 time in UTC or with an offset
/// ("2026-11-11T00:09:32.322Z", "2026-11-11T01:09:32+01:00").
pub(crate) fn epoch(text: &str) -> Option<u64> {
    let b = text.as_bytes();
    if b.len() < 19 || b[4] != b'-' || b[7] != b'-' || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let num = |from: usize, to: usize| -> Option<i64> { text.get(from..to)?.parse().ok() };
    let (year, month, day) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (hour, minute, second) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return None;
    }
    let mut rest = &text[19..];
    if let Some(fraction) = rest.strip_prefix('.') {
        let digits = fraction.bytes().take_while(u8::is_ascii_digit).count();
        rest = &fraction[digits..];
    }
    let offset = match rest {
        "" | "Z" | "z" => 0,
        zone if zone.len() == 6 && (zone.starts_with('+') || zone.starts_with('-')) => {
            let sign = if zone.starts_with('-') { -1 } else { 1 };
            let h: i64 = zone.get(1..3)?.parse().ok()?;
            let m: i64 = zone.get(4..6)?.parse().ok()?;
            sign * (h * 3600 + m * 60)
        }
        _ => return None,
    };
    let days = days_from_civil(year, month, day);
    let secs = days * 86_400 + hour * 3600 + minute * 60 + second - offset;
    u64::try_from(secs).ok()
}

/// Days from 1970-01-01 to a date of the proleptic Gregorian calendar.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// What one line of a Claude Code transcript tells.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ClaudeLine {
    /// A reply of the model: its id (a reply is written once per block,
    /// with the same id and usage), when, and the tokens it used: input,
    /// output and cache writes (cache reads left out).
    Reply { id: String, at: u64, tokens: u64 },
    /// A request turned down for a quota, open again at `resets_at`.
    Limited { span: Span, resets_at: u64, at: u64 },
}

#[derive(Deserialize)]
struct RawClaude {
    #[serde(rename = "type")]
    kind: Option<String>,
    timestamp: Option<String>,
    #[serde(rename = "requestId")]
    request_id: Option<String>,
    message: Option<RawMessage>,
    #[serde(rename = "quotaLimits")]
    quota: Option<RawQuota>,
}

#[derive(Deserialize)]
struct RawMessage {
    id: Option<String>,
    usage: Option<RawUsage>,
}

#[derive(Deserialize)]
struct RawUsage {
    input_tokens: Option<u64>,
    output_tokens: Option<u64>,
    cache_creation_input_tokens: Option<u64>,
}

#[derive(Deserialize)]
struct RawQuota {
    status: Option<String>,
    #[serde(rename = "resetsAt")]
    resets_at: Option<u64>,
    #[serde(rename = "rateLimitType")]
    kind: Option<String>,
}

/// One line of a transcript (`~/.claude/projects/<project>/<session>.jsonl`),
/// when it is a reply with its usage or a request refused for a quota.
pub(crate) fn claude_line(line: &str) -> Option<ClaudeLine> {
    // Most lines are something else: a cheap look before parsing.
    if !line.contains("\"assistant\"") {
        return None;
    }
    let raw: RawClaude = serde_json::from_str(line).ok()?;
    if raw.kind.as_deref() != Some("assistant") {
        return None;
    }
    let at = epoch(raw.timestamp.as_deref()?)?;
    if let Some(quota) = raw.quota
        && quota.status.as_deref() == Some("rejected")
        && let Some(resets_at) = quota.resets_at
    {
        let span = quota
            .kind
            .as_deref()
            .and_then(Span::of_name)
            .unwrap_or(Span::FiveHours);
        return Some(ClaudeLine::Limited {
            span,
            resets_at,
            at,
        });
    }
    let message = raw.message?;
    let usage = message.usage?;
    let tokens = usage.input_tokens.unwrap_or(0)
        + usage.output_tokens.unwrap_or(0)
        + usage.cache_creation_input_tokens.unwrap_or(0);
    if tokens == 0 {
        return None;
    }
    let id = match (message.id, raw.request_id) {
        (Some(id), Some(request)) => format!("{id}/{request}"),
        (Some(id), None) => id,
        (None, Some(request)) => request,
        (None, None) => return None,
    };
    Some(ClaudeLine::Reply { id, at, tokens })
}

/// What Claude Code's status line handed Wibble's script: its
/// `rate_limits`, kept with the time it was written down.
pub(crate) fn claude_limits(text: &str) -> Option<(Vec<Window>, Option<u64>)> {
    #[derive(Deserialize)]
    struct Record {
        at: Option<u64>,
        rate_limits: Option<serde_json::Map<String, serde_json::Value>>,
    }
    let record: Record = serde_json::from_str(text).ok()?;
    let mut windows = Vec::new();
    for (name, window) in record.rate_limits? {
        let Some(span) = Span::of_name(&name) else {
            continue;
        };
        let Some(used) = window.get("used_percentage").and_then(|v| v.as_f64()) else {
            continue;
        };
        let resets_at = window.get("resets_at").and_then(|v| v.as_u64());
        // Two weekly windows (all models, one model): the fuller one counts.
        match windows.iter_mut().find(|w: &&mut Window| w.span == span) {
            Some(known) if known.used >= used as f32 => {}
            Some(known) => {
                *known = Window {
                    span,
                    used: used as f32,
                    resets_at,
                }
            }
            None => windows.push(Window {
                span,
                used: used as f32,
                resets_at,
            }),
        }
    }
    windows.sort_by_key(|w| w.span);
    Some((windows, record.at))
}

/// What one line of a Codex rollout (`~/.codex/sessions/YYYY/MM/DD/rollout-*.jsonl`)
/// tells: a `token_count` event, with the session's tokens so far and the
/// quotas, when it carries them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CodexCount {
    pub(crate) at: Option<u64>,
    pub(crate) total_tokens: Option<u64>,
    pub(crate) windows: Vec<Window>,
}

#[derive(Deserialize)]
struct RawCodexLine {
    timestamp: Option<String>,
    payload: Option<RawCodexEvent>,
}

#[derive(Deserialize)]
struct RawCodexEvent {
    #[serde(rename = "type")]
    kind: Option<String>,
    info: Option<RawCodexInfo>,
    rate_limits: Option<RawCodexLimits>,
}

#[derive(Deserialize)]
struct RawCodexInfo {
    total_token_usage: Option<RawCodexTokens>,
}

#[derive(Deserialize)]
struct RawCodexTokens {
    total_tokens: Option<i64>,
}

#[derive(Deserialize)]
struct RawCodexLimits {
    primary: Option<RawCodexWindow>,
    secondary: Option<RawCodexWindow>,
}

#[derive(Deserialize)]
struct RawCodexWindow {
    used_percent: Option<f64>,
    window_minutes: Option<i64>,
    /// Recent versions: seconds since the epoch.
    resets_at: Option<i64>,
    /// Older versions: seconds after the event.
    resets_in_seconds: Option<i64>,
}

/// A rollout line, when it is a `token_count` event: either
/// `{"timestamp", "type": "event_msg", "payload": {"type": "token_count", ...}}`
/// or, in older rollouts, the event itself.
pub(crate) fn codex_line(line: &str) -> Option<CodexCount> {
    if !line.contains("token_count") {
        return None;
    }
    let raw: RawCodexLine = serde_json::from_str(line).ok()?;
    let event = match raw.payload {
        Some(event) => event,
        None => serde_json::from_str::<RawCodexEvent>(line).ok()?,
    };
    if event.kind.as_deref() != Some("token_count") {
        return None;
    }
    let at = raw.timestamp.as_deref().and_then(epoch);
    let total_tokens = event
        .info
        .and_then(|info| info.total_token_usage)
        .and_then(|usage| usage.total_tokens)
        .and_then(|n| u64::try_from(n).ok());
    let mut windows = Vec::new();
    if let Some(limits) = event.rate_limits {
        for (window, default) in [
            (limits.primary, Span::FiveHours),
            (limits.secondary, Span::Week),
        ] {
            let Some(window) = window else { continue };
            let Some(used) = window.used_percent else {
                continue;
            };
            let span = window.window_minutes.map_or(default, Span::of_minutes);
            let resets_at = match (window.resets_at, window.resets_in_seconds, at) {
                (Some(when), _, _) => u64::try_from(when).ok(),
                (None, Some(after), Some(at)) => u64::try_from(after).ok().map(|s| at + s),
                _ => None,
            };
            windows.push(Window {
                span,
                used: used as f32,
                resets_at,
            });
        }
    }
    Some(CodexCount {
        at,
        total_tokens,
        windows,
    })
}
