//! What a module reads now, as values: the level of the battery, the room
//! on the disk, a quota's share used. Its cards and its glance say the same
//! in words, for the user; these are for another module to check a
//! condition on (`Module::readings`, gathered with the survey), without a
//! watcher of its own. Plain data, nothing here touches AppKit.
//!
//! And a watch's rule ([`Rule`]): one condition of a fixed catalog over
//! those readings, as whoever sets one writes it.

use super::ControlKey;

/// One value a module reads now. A module gives none while it is off or
/// has not read anything yet.
#[derive(Clone, Debug, PartialEq)]
pub enum Reading {
    /// The battery: 0 to 100, on the charger or not, and what macOS says
    /// of the charge.
    Battery {
        percent: u8,
        plugged: bool,
        charging: bool,
        charged: bool,
    },
    /// The startup disk, in bytes.
    Disk { free: u64, total: u64 },
    /// How busy the whole processor is, 0 to 1.
    Cpu { busy: f32 },
    /// Whether the Mac runs hot.
    Heat { hot: bool },
    /// Online or not, as the network module shows it (already steadied).
    Online(bool),
    /// One quota window of a coding agent's account: the share used now,
    /// in percent (nothing once its reset has passed), and when it starts
    /// afresh, seconds since the epoch.
    Quota {
        tool: Tool,
        account: u8,
        span: Span,
        used: f32,
        resets_at: Option<u64>,
    },
    /// When a coding agent's account last replied, seconds since the epoch.
    Agent {
        tool: Tool,
        account: u8,
        last_at: Option<u64>,
    },
    /// A meeting to come (or just begun): its id, its title, its start in
    /// seconds since the epoch.
    Meeting {
        id: String,
        title: String,
        start: u64,
    },
    /// Whether a Focus keeps the creature calm.
    Focus(bool),
    /// Whether a call is under way.
    Call(bool),
    /// A watch that is set, as the Watches module keeps it: for who
    /// would set one more to know it is there already, or how many are.
    Watching(Rule),
}

/// A coding agent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    Claude,
    Codex,
}

/// A quota window's length, among those both tools name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Span {
    FiveHours,
    Week,
}

impl Tool {
    pub const ALL: [Tool; 2] = [Tool::Claude, Tool::Codex];

    /// Its name in a rule's JSON.
    pub const fn id(self) -> &'static str {
        match self {
            Tool::Claude => "claude",
            Tool::Codex => "codex",
        }
    }

    /// Its name as its maker writes it, the same in every language.
    pub const fn name(self) -> &'static str {
        match self {
            Tool::Claude => "Claude Code",
            Tool::Codex => "Codex",
        }
    }

    fn from_id(id: &str) -> Option<Tool> {
        Tool::ALL.into_iter().find(|tool| tool.id() == id)
    }
}

// --- A watch's rule -------------------------------------------------------
//
// "Tell me when X happens": X is one condition of a fixed catalog, each
// read from what a module gives as readings (or from the clock), with its
// parameters. A rule is plain data: whoever sets one (the Watches module's
// own form, the brain from what the user asked) writes the same JSON, and
// the Watches module reads it strictly before it keeps it. Checking a rule
// is the Watches module's, in code, on its ticks: never an engine's.

/// The module that keeps the watches.
pub const MODULE: &str = "watches";
/// The most watches it keeps.
pub const MOST: usize = 12;
/// Its control that sets a watch: `Value::Text` of a rule's JSON
/// ([`Rule::to_json`]), read again with [`Rule::from_json`].
pub const ADD: ControlKey = ControlKey::new("add");

/// The longest text a clock watch carries, in characters.
pub const TEXT_MAX: usize = 80;
/// The minutes in a day.
const DAY: u16 = 24 * 60;

/// What to watch for, and whether once or every time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub when: Condition,
    pub repeat: Repeat,
}

/// How many times a watch tells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Repeat {
    /// The watch ends once it told.
    #[default]
    Once,
    /// It tells again each time the condition comes back, after it went
    /// away.
    Every,
}

/// Which of a tool's quota windows a rule is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Window {
    /// The fullest of them.
    #[default]
    Any,
    FiveHours,
    Week,
}

impl Window {
    pub const ALL: [Window; 3] = [Window::Any, Window::FiveHours, Window::Week];

    pub const fn id(self) -> &'static str {
        match self {
            Window::Any => "any",
            Window::FiveHours => "5h",
            Window::Week => "week",
        }
    }

    fn from_id(id: &str) -> Option<Window> {
        Window::ALL.into_iter().find(|window| window.id() == id)
    }

    /// Whether a window of `span` is one it is about.
    pub fn holds(self, span: Span) -> bool {
        match self {
            Window::Any => true,
            Window::FiveHours => span == Span::FiveHours,
            Window::Week => span == Span::Week,
        }
    }
}

/// One condition of the catalog, with its parameters, each within its
/// bounds ([`Rule::from_json`] brings them there).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Condition {
    /// A coding agent's quota at `percent` used or more.
    Quota {
        tool: Tool,
        percent: u8,
        window: Window,
    },
    /// A coding agent's quota window starts afresh.
    QuotaReset { tool: Tool, window: Window },
    /// A coding agent that was replying has said nothing for `minutes`:
    /// its task is over, or it waits for the user.
    AgentQuiet { tool: Tool, minutes: u8 },
    /// On battery, at `percent` or less.
    BatteryLow { percent: u8 },
    /// On the charger, charged to `percent` or more.
    BatteryCharged { percent: u8 },
    /// Less than `gb` gigabytes free on the startup disk.
    DiskFree { gb: u16 },
    /// The processor at `percent` busy or more for `minutes` on end.
    CpuBusy { percent: u8, minutes: u8 },
    /// The Mac runs hot.
    MacHot,
    /// The network is lost.
    NetworkLost,
    /// The network is back after it was lost.
    NetworkBack,
    /// A meeting starts in `minutes` or less.
    MeetingIn { minutes: u8 },
    /// The Focus that was on ends.
    FocusEnds,
    /// The call under way ends.
    CallEnds,
    /// The clock reaches `at` (minutes after midnight, local time), with
    /// a short text of the user's (may be empty).
    Clock { at: u16, text: String },
}

/// A condition without its parameters: the catalog's entries, in the order
/// they are offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Quota,
    QuotaReset,
    AgentQuiet,
    BatteryLow,
    BatteryCharged,
    DiskFree,
    CpuBusy,
    MacHot,
    NetworkLost,
    NetworkBack,
    MeetingIn,
    FocusEnds,
    CallEnds,
    Clock,
}

/// A parameter's bounds and the value a new rule starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub least: u16,
    pub most: u16,
    pub first: u16,
}

impl Bounds {
    const fn new(least: u16, most: u16, first: u16) -> Bounds {
        Bounds { least, most, first }
    }

    /// `n` as a whole number, when it is within the bounds: a number
    /// out of them is not brought back in, it is not this parameter.
    fn take(self, n: f64) -> Option<u16> {
        let n = if n.is_finite() { n.round() } else { -1.0 };
        (f64::from(self.least)..=f64::from(self.most))
            .contains(&n)
            .then_some(n as u16)
    }
}

pub const QUOTA_PERCENT: Bounds = Bounds::new(50, 100, 90);
pub const BATTERY_LOW_PERCENT: Bounds = Bounds::new(5, 95, 20);
pub const BATTERY_CHARGED_PERCENT: Bounds = Bounds::new(50, 100, 80);
pub const DISK_GB: Bounds = Bounds::new(1, 500, 10);
pub const CPU_PERCENT: Bounds = Bounds::new(50, 95, 80);
pub const CPU_MINUTES: Bounds = Bounds::new(1, 30, 5);
pub const MEETING_MINUTES: Bounds = Bounds::new(1, 60, 5);
/// How long a coding agent may be quiet before it is told, in minutes: one
/// of these (the nearest to what was asked).
pub const QUIET_MINUTES: [u8; 4] = [1, 2, 5, 10];
const QUIET_FIRST: u8 = 2;
/// "In N minutes", for a clock watch: a day at most.
const IN_MINUTES: Bounds = Bounds::new(1, DAY, 1);

impl Kind {
    pub const ALL: [Kind; 14] = [
        Kind::Quota,
        Kind::QuotaReset,
        Kind::AgentQuiet,
        Kind::BatteryLow,
        Kind::BatteryCharged,
        Kind::DiskFree,
        Kind::CpuBusy,
        Kind::MacHot,
        Kind::NetworkLost,
        Kind::NetworkBack,
        Kind::MeetingIn,
        Kind::FocusEnds,
        Kind::CallEnds,
        Kind::Clock,
    ];

    /// Its name in a rule's JSON (`"when"`).
    pub const fn id(self) -> &'static str {
        match self {
            Kind::Quota => "quota",
            Kind::QuotaReset => "quota_reset",
            Kind::AgentQuiet => "agent_quiet",
            Kind::BatteryLow => "battery_low",
            Kind::BatteryCharged => "battery_charged",
            Kind::DiskFree => "disk_free",
            Kind::CpuBusy => "cpu_busy",
            Kind::MacHot => "mac_hot",
            Kind::NetworkLost => "network_lost",
            Kind::NetworkBack => "network_back",
            Kind::MeetingIn => "meeting_in",
            Kind::FocusEnds => "focus_ends",
            Kind::CallEnds => "call_ends",
            Kind::Clock => "clock",
        }
    }

    pub fn from_id(id: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.id() == id)
    }

    /// The module whose readings it is checked on; `None` for the clock.
    pub const fn source(self) -> Option<&'static str> {
        match self {
            Kind::Quota | Kind::QuotaReset | Kind::AgentQuiet => Some("agents"),
            Kind::BatteryLow | Kind::BatteryCharged => Some("battery"),
            Kind::DiskFree => Some("disk"),
            Kind::CpuBusy | Kind::MacHot => Some("system"),
            Kind::NetworkLost | Kind::NetworkBack => Some("network"),
            Kind::MeetingIn => Some("agenda"),
            Kind::FocusEnds => Some("focus"),
            Kind::CallEnds => Some("calls"),
            Kind::Clock => None,
        }
    }

    /// The condition a new rule of this kind starts with; a clock one at
    /// `at`.
    pub fn first(self, at: u16) -> Condition {
        let tool = Tool::Claude;
        let n = |bounds: Bounds| bounds.first as u8;
        match self {
            Kind::Quota => Condition::Quota {
                tool,
                percent: n(QUOTA_PERCENT),
                window: Window::Any,
            },
            Kind::QuotaReset => Condition::QuotaReset {
                tool,
                window: Window::Any,
            },
            Kind::AgentQuiet => Condition::AgentQuiet {
                tool,
                minutes: QUIET_FIRST,
            },
            Kind::BatteryLow => Condition::BatteryLow {
                percent: n(BATTERY_LOW_PERCENT),
            },
            Kind::BatteryCharged => Condition::BatteryCharged {
                percent: n(BATTERY_CHARGED_PERCENT),
            },
            Kind::DiskFree => Condition::DiskFree { gb: DISK_GB.first },
            Kind::CpuBusy => Condition::CpuBusy {
                percent: n(CPU_PERCENT),
                minutes: n(CPU_MINUTES),
            },
            Kind::MacHot => Condition::MacHot,
            Kind::NetworkLost => Condition::NetworkLost,
            Kind::NetworkBack => Condition::NetworkBack,
            Kind::MeetingIn => Condition::MeetingIn {
                minutes: n(MEETING_MINUTES),
            },
            Kind::FocusEnds => Condition::FocusEnds,
            Kind::CallEnds => Condition::CallEnds,
            Kind::Clock => Condition::Clock {
                at: at % DAY,
                text: String::new(),
            },
        }
    }
}

/// The kinds that can be watched now: those whose module reads something
/// (`live`, the ids of the modules that are on), and the clock, in catalog
/// order.
pub fn available(live: &[&str]) -> Vec<Kind> {
    Kind::ALL
        .into_iter()
        .filter(|kind| kind.source().is_none_or(|source| live.contains(&source)))
        .collect()
}

impl Condition {
    pub const fn kind(&self) -> Kind {
        match self {
            Condition::Quota { .. } => Kind::Quota,
            Condition::QuotaReset { .. } => Kind::QuotaReset,
            Condition::AgentQuiet { .. } => Kind::AgentQuiet,
            Condition::BatteryLow { .. } => Kind::BatteryLow,
            Condition::BatteryCharged { .. } => Kind::BatteryCharged,
            Condition::DiskFree { .. } => Kind::DiskFree,
            Condition::CpuBusy { .. } => Kind::CpuBusy,
            Condition::MacHot => Kind::MacHot,
            Condition::NetworkLost => Kind::NetworkLost,
            Condition::NetworkBack => Kind::NetworkBack,
            Condition::MeetingIn { .. } => Kind::MeetingIn,
            Condition::FocusEnds => Kind::FocusEnds,
            Condition::CallEnds => Kind::CallEnds,
            Condition::Clock { .. } => Kind::Clock,
        }
    }
}

/// `text` as a clock watch keeps it: on one line, its spaces single, at
/// most [`TEXT_MAX`] characters.
pub fn tidy_text(text: &str) -> String {
    let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let kept: String = one_line.chars().take(TEXT_MAX).collect();
    kept.trim_end().to_string()
}

/// The nearest of [`QUIET_MINUTES`] to `minutes`; `None` out of their
/// range.
pub fn quiet_minutes(minutes: f64) -> Option<u8> {
    let (least, most) = (QUIET_MINUTES[0], QUIET_MINUTES[QUIET_MINUTES.len() - 1]);
    if !minutes.is_finite()
        || minutes.round() < f64::from(least)
        || minutes.round() > f64::from(most)
    {
        return None;
    }
    let mut best = QUIET_FIRST;
    for choice in QUIET_MINUTES {
        if (f64::from(choice) - minutes).abs() < (f64::from(best) - minutes).abs() {
            best = choice;
        }
    }
    Some(best)
}

/// "17:05" as minutes after midnight.
pub fn minute_of(text: &str) -> Option<u16> {
    let (hour, minute) = text.trim().split_once(':')?;
    let digits =
        |part: &str| (1..=2).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit());
    if !digits(hour) || minute.len() != 2 || !digits(minute) {
        return None;
    }
    let (hour, minute): (u16, u16) = (hour.parse().ok()?, minute.parse().ok()?);
    (hour < 24 && minute < 60).then_some(hour * 60 + minute)
}

/// Minutes after midnight as "17:05".
pub fn clock_face(at: u16) -> String {
    let at = at % DAY;
    format!("{:02}:{:02}", at / 60, at % 60)
}

impl Rule {
    /// The rule `json` writes, read strictly: `None` unless `"when"` names
    /// a condition of the catalog, with every parameter it needs, each of
    /// its type (a number for a number, never a text holding one) and
    /// within its bounds: a number out of them makes no rule, so that
    /// what is set is what was asked, never something near it. A key it
    /// does not know is ignored, a clock's text is tidied to one short
    /// line.
    /// `now` is the local time, in minutes after midnight, for a clock
    /// watch asked "in N minutes".
    pub fn from_json(json: &serde_json::Value, now: u16) -> Option<Rule> {
        let fields = json.as_object()?;
        let kind = Kind::from_id(fields.get("when")?.as_str()?)?;
        // A number that must be there.
        let number = |key: &str| fields.get(key)?.as_f64();
        // One that may be left out: `Some(None)` when it is.
        let maybe = |key: &str| match fields.get(key) {
            None | Some(serde_json::Value::Null) => Some(None),
            Some(value) => value.as_f64().map(Some),
        };
        let percent = |bounds: Bounds| Some(bounds.take(number("percent")?)? as u8);
        let tool = || Tool::from_id(fields.get("tool")?.as_str()?);
        let window = || match fields.get("window") {
            None | Some(serde_json::Value::Null) => Some(Window::Any),
            Some(value) => Window::from_id(value.as_str()?),
        };
        let when = match kind {
            Kind::Quota => Condition::Quota {
                tool: tool()?,
                percent: percent(QUOTA_PERCENT)?,
                window: window()?,
            },
            Kind::QuotaReset => Condition::QuotaReset {
                tool: tool()?,
                window: window()?,
            },
            Kind::AgentQuiet => Condition::AgentQuiet {
                tool: tool()?,
                minutes: match maybe("minutes")? {
                    None => QUIET_FIRST,
                    Some(minutes) => quiet_minutes(minutes)?,
                },
            },
            Kind::BatteryLow => Condition::BatteryLow {
                percent: percent(BATTERY_LOW_PERCENT)?,
            },
            Kind::BatteryCharged => Condition::BatteryCharged {
                percent: percent(BATTERY_CHARGED_PERCENT)?,
            },
            Kind::DiskFree => Condition::DiskFree {
                gb: DISK_GB.take(number("gb")?)?,
            },
            Kind::CpuBusy => Condition::CpuBusy {
                percent: percent(CPU_PERCENT)?,
                minutes: match maybe("minutes")? {
                    None => CPU_MINUTES.first,
                    Some(minutes) => CPU_MINUTES.take(minutes)?,
                } as u8,
            },
            Kind::MacHot => Condition::MacHot,
            Kind::NetworkLost => Condition::NetworkLost,
            Kind::NetworkBack => Condition::NetworkBack,
            Kind::MeetingIn => Condition::MeetingIn {
                minutes: MEETING_MINUTES.take(number("minutes")?)? as u8,
            },
            Kind::FocusEnds => Condition::FocusEnds,
            Kind::CallEnds => Condition::CallEnds,
            Kind::Clock => {
                // A null is a key left out, here as everywhere.
                let given = |key: &str| fields.get(key).filter(|value| !value.is_null());
                let at = match (given("at"), given("in")) {
                    (Some(at), _) => minute_of(at.as_str()?)?,
                    (None, Some(within)) => {
                        let within = IN_MINUTES.take(within.as_f64()?)?;
                        ((u32::from(now % DAY) + u32::from(within)) % u32::from(DAY)) as u16
                    }
                    (None, None) => return None,
                };
                let text = match fields.get("text") {
                    None | Some(serde_json::Value::Null) => String::new(),
                    Some(text) => tidy_text(text.as_str()?),
                };
                Condition::Clock { at, text }
            }
        };
        let repeat = match fields.get("repeat") {
            None | Some(serde_json::Value::Null) | Some(serde_json::Value::Bool(false)) => {
                Repeat::Once
            }
            Some(serde_json::Value::Bool(true)) => Repeat::Every,
            Some(_) => return None,
        };
        Some(Rule { when, repeat })
    }

    /// The rule as JSON: what [`Rule::from_json`] reads back the same.
    pub fn to_value(&self) -> serde_json::Value {
        use serde_json::json;
        let mut value = match &self.when {
            Condition::Quota {
                tool,
                percent,
                window,
            } => json!({ "tool": tool.id(), "percent": percent, "window": window.id() }),
            Condition::QuotaReset { tool, window } => {
                json!({ "tool": tool.id(), "window": window.id() })
            }
            Condition::AgentQuiet { tool, minutes } => {
                json!({ "tool": tool.id(), "minutes": minutes })
            }
            Condition::BatteryLow { percent } | Condition::BatteryCharged { percent } => {
                json!({ "percent": percent })
            }
            Condition::DiskFree { gb } => json!({ "gb": gb }),
            Condition::CpuBusy { percent, minutes } => {
                json!({ "percent": percent, "minutes": minutes })
            }
            Condition::MeetingIn { minutes } => json!({ "minutes": minutes }),
            Condition::Clock { at, text } => json!({ "at": clock_face(*at), "text": text }),
            Condition::MacHot
            | Condition::NetworkLost
            | Condition::NetworkBack
            | Condition::FocusEnds
            | Condition::CallEnds => json!({}),
        };
        if let Some(fields) = value.as_object_mut() {
            fields.insert("when".into(), json!(self.when.kind().id()));
            fields.insert("repeat".into(), json!(self.repeat == Repeat::Every));
        }
        value
    }

    /// The delay of a clock rule written "in N minutes" (no `"at"`), in
    /// minutes: for who sets it later than it was written to count from
    /// that later moment. `None` for any other rule, or out of bounds.
    pub fn delay(json: &serde_json::Value) -> Option<u16> {
        let fields = json.as_object()?;
        if fields.get("when")?.as_str()? != Kind::Clock.id() {
            return None;
        }
        let given = |key: &str| fields.get(key).filter(|value| !value.is_null());
        if given("at").is_some() {
            return None;
        }
        IN_MINUTES.take(given("in")?.as_f64()?)
    }

    /// [`Rule::to_value`], written out.
    pub fn to_json(&self) -> String {
        self.to_value().to_string()
    }

    /// The module whose readings it is checked on; `None` for the clock.
    pub fn source(&self) -> Option<&'static str> {
        self.when.kind().source()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn read(json: serde_json::Value) -> Option<Rule> {
        Rule::from_json(&json, 10 * 60)
    }

    fn once(when: Condition) -> Rule {
        Rule {
            when,
            repeat: Repeat::Once,
        }
    }

    #[test]
    fn only_a_condition_of_the_catalog_is_a_rule() {
        assert_eq!(
            read(json!({ "when": "quota", "tool": "claude", "percent": 98 })),
            Some(once(Condition::Quota {
                tool: Tool::Claude,
                percent: 98,
                window: Window::Any,
            }))
        );
        // Unknown, or not a rule at all.
        assert_eq!(read(json!({ "when": "stock_price", "percent": 98 })), None);
        assert_eq!(read(json!({ "when": "the weather turns" })), None);
        assert_eq!(read(json!({ "percent": 98 })), None);
        assert_eq!(read(json!({ "when": 3 })), None);
        assert_eq!(read(json!("quota")), None);
        assert_eq!(read(json!(["quota"])), None);
        // Every kind is known by its id, once.
        for kind in Kind::ALL {
            assert_eq!(Kind::from_id(kind.id()), Some(kind));
            assert_eq!(kind.first(0).kind(), kind);
        }
    }

    #[test]
    fn a_parameter_missing_or_of_another_type_is_no_rule() {
        assert_eq!(read(json!({ "when": "quota", "tool": "claude" })), None);
        assert_eq!(read(json!({ "when": "quota", "percent": 98 })), None);
        assert_eq!(
            read(json!({ "when": "quota", "tool": "gemini", "percent": 98 })),
            None
        );
        assert_eq!(
            read(json!({ "when": "quota", "tool": "claude", "percent": "98" })),
            None,
            "a text is not a number"
        );
        assert_eq!(
            read(json!({ "when": "quota", "tool": "claude", "percent": 98, "window": "month" })),
            None
        );
        assert_eq!(read(json!({ "when": "battery_low" })), None);
        assert_eq!(read(json!({ "when": "disk_free", "gb": true })), None);
        assert_eq!(read(json!({ "when": "meeting_in" })), None);
        assert_eq!(read(json!({ "when": "clock" })), None);
        assert_eq!(read(json!({ "when": "clock", "at": "25:00" })), None);
        assert_eq!(read(json!({ "when": "clock", "at": 17 })), None);
        assert_eq!(
            read(json!({ "when": "clock", "at": "17:00", "text": 3 })),
            None
        );
        assert_eq!(
            read(json!({ "when": "battery_low", "percent": 20, "repeat": "always" })),
            None
        );
        // What may be left out takes its usual value.
        assert_eq!(
            read(json!({ "when": "cpu_busy", "percent": 80 })),
            Some(once(Condition::CpuBusy {
                percent: 80,
                minutes: 5,
            }))
        );
        assert_eq!(
            read(json!({ "when": "agent_quiet", "tool": "codex" })),
            Some(once(Condition::AgentQuiet {
                tool: Tool::Codex,
                minutes: 2,
            }))
        );
    }

    #[test]
    fn a_number_out_of_its_bounds_is_no_rule_and_unknown_keys_are_ignored() {
        assert_eq!(
            read(
                json!({ "when": "quota", "tool": "codex", "percent": 100, "window": "week",
                "note": "please", "repeat": true })
            ),
            Some(Rule {
                when: Condition::Quota {
                    tool: Tool::Codex,
                    percent: 100,
                    window: Window::Week,
                },
                repeat: Repeat::Every,
            })
        );
        // Asked for 30 %, a watch at 50 % is not what was asked: no rule.
        for out in [
            json!({ "when": "quota", "tool": "claude", "percent": 30 }),
            json!({ "when": "quota", "tool": "claude", "percent": 250 }),
            json!({ "when": "quota", "tool": "claude", "percent": -5 }),
            json!({ "when": "quota", "tool": "claude", "percent": 1e9 }),
            json!({ "when": "battery_low", "percent": 2 }),
            json!({ "when": "battery_charged", "percent": 20 }),
            json!({ "when": "disk_free", "gb": 800 }),
            json!({ "when": "disk_free", "gb": 0 }),
            json!({ "when": "cpu_busy", "percent": 10 }),
            json!({ "when": "cpu_busy", "percent": 80, "minutes": 90 }),
            json!({ "when": "agent_quiet", "tool": "claude", "minutes": 30 }),
            json!({ "when": "agent_quiet", "tool": "claude", "minutes": 0 }),
            json!({ "when": "meeting_in", "minutes": -3 }),
            json!({ "when": "meeting_in", "minutes": 240 }),
            json!({ "when": "clock", "in": 0 }),
            json!({ "when": "clock", "in": 5000 }),
        ] {
            assert_eq!(read(out.clone()), None, "{out}");
        }
        // The bounds themselves are in, a fraction is rounded.
        assert_eq!(
            read(json!({ "when": "battery_low", "percent": 5 })),
            Some(once(Condition::BatteryLow { percent: 5 }))
        );
        assert_eq!(
            read(json!({ "when": "battery_charged", "percent": 79.6 })),
            Some(once(Condition::BatteryCharged { percent: 80 }))
        );
        assert_eq!(
            read(json!({ "when": "disk_free", "gb": 500 })),
            Some(once(Condition::DiskFree { gb: 500 }))
        );
        // A quiet spell takes the nearest of its few choices.
        assert_eq!(
            read(json!({ "when": "agent_quiet", "tool": "claude", "minutes": 4 })),
            Some(once(Condition::AgentQuiet {
                tool: Tool::Claude,
                minutes: 5,
            }))
        );
    }

    #[test]
    fn a_null_hour_beside_a_delay_is_a_delay() {
        let written = json!({ "when": "clock", "at": null, "in": 20, "text": "tea" });
        assert_eq!(
            read(written.clone()),
            Some(once(Condition::Clock {
                at: 10 * 60 + 20,
                text: "tea".into(),
            }))
        );
        assert_eq!(Rule::delay(&written), Some(20));
        assert_eq!(Rule::delay(&json!({ "when": "clock", "in": 1 })), Some(1));
        // An hour given is no delay, nor is another kind's number.
        assert_eq!(
            Rule::delay(&json!({ "when": "clock", "at": "17:00", "in": 20 })),
            None
        );
        assert_eq!(Rule::delay(&json!({ "when": "meeting_in", "in": 5 })), None);
        assert_eq!(Rule::delay(&json!({ "when": "clock", "in": 5000 })), None);
    }

    #[test]
    fn a_clock_rule_reads_an_hour_or_a_delay_and_keeps_a_short_line() {
        assert_eq!(
            read(json!({ "when": "clock", "at": "17:05", "text": "  call\n Paul  " })),
            Some(once(Condition::Clock {
                at: 17 * 60 + 5,
                text: "call Paul".into(),
            }))
        );
        // In 20 minutes, at 10:00.
        assert_eq!(
            read(json!({ "when": "clock", "in": 20 })),
            Some(once(Condition::Clock {
                at: 10 * 60 + 20,
                text: String::new(),
            }))
        );
        // Past midnight.
        assert_eq!(
            Rule::from_json(&json!({ "when": "clock", "in": 30 }), 23 * 60 + 45),
            Some(once(Condition::Clock {
                at: 15,
                text: String::new(),
            }))
        );
        let long = "x".repeat(200);
        let Some(Rule {
            when: Condition::Clock { text, .. },
            ..
        }) = read(json!({ "when": "clock", "at": "9:00", "text": long }))
        else {
            panic!("a clock rule");
        };
        assert_eq!(text.chars().count(), TEXT_MAX);
        assert_eq!(minute_of("9:00"), Some(540));
        assert_eq!(minute_of("09:60"), None);
        assert_eq!(minute_of("9h"), None);
        assert_eq!(clock_face(540), "09:00");
    }

    #[test]
    fn every_rule_reads_back_from_its_own_json() {
        for kind in Kind::ALL {
            for repeat in [Repeat::Once, Repeat::Every] {
                let rule = Rule {
                    when: kind.first(17 * 60),
                    repeat,
                };
                let json: serde_json::Value = serde_json::from_str(&rule.to_json()).unwrap();
                assert_eq!(Rule::from_json(&json, 0), Some(rule), "{}", kind.id());
            }
        }
        let rule = Rule {
            when: Condition::Clock {
                at: 61,
                text: "\"quotes\" and é".into(),
            },
            repeat: Repeat::Every,
        };
        let json: serde_json::Value = serde_json::from_str(&rule.to_json()).unwrap();
        assert_eq!(Rule::from_json(&json, 0), Some(rule));
    }

    #[test]
    fn a_kind_is_available_while_its_module_reads() {
        assert_eq!(available(&[]), [Kind::Clock]);
        assert_eq!(
            available(&["battery", "network", "brain"]),
            [
                Kind::BatteryLow,
                Kind::BatteryCharged,
                Kind::NetworkLost,
                Kind::NetworkBack,
                Kind::Clock
            ]
        );
        let all = [
            "agents", "battery", "disk", "system", "network", "agenda", "focus", "calls",
        ];
        assert_eq!(available(&all), Kind::ALL);
        assert_eq!(Kind::Clock.source(), None);
        assert_eq!(
            once(Condition::MacHot).source(),
            Some("system"),
            "a rule's source is its kind's"
        );
    }
}
