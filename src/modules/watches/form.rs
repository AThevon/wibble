//! The form that sets a watch without the AI, as the pocket's panel shows
//! it: where it stands (the list, the choice of a condition, the rule
//! being set) and what each press changes of the rule. Pure: the panel's
//! blocks are made from it by the module.

use crate::module::watch::{
    BATTERY_CHARGED_PERCENT, BATTERY_LOW_PERCENT, Bounds, CPU_PERCENT, Condition, QUIET_MINUTES,
    QUOTA_PERCENT, Tool, Window,
};

/// Where the panel stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Form {
    /// The watches set and what they told.
    #[default]
    List,
    /// Choosing a condition.
    Pick,
    /// Setting the rule chosen.
    Edit(crate::module::watch::Rule),
}

/// Gigabytes free a disk watch may ask for.
pub const GB_STEPS: [u16; 9] = [1, 2, 5, 10, 20, 50, 100, 200, 500];
/// Minutes before a meeting.
pub const MEETING_STEPS: [u16; 7] = [1, 2, 5, 10, 15, 30, 60];
/// Minutes the processor stays busy.
pub const CPU_MINUTES_STEPS: [u8; 6] = [1, 2, 5, 10, 15, 30];
/// What - and + move a clock watch by, in minutes; the hour buttons move
/// it by sixty.
pub const CLOCK_STEP: u16 = 5;
const DAY: u16 = 24 * 60;

/// The rule's main number (its tests read the steps through it).
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figure {
    Percent(u8),
    Gb(u16),
    Minutes(u8),
    /// Minutes after midnight.
    Clock(u16),
}

/// One of a rule's choices among a few options, each a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Tool,
    Window,
    /// How long, in minutes: after how long an agent is quiet, how long
    /// the processor stays busy.
    Minutes,
}

impl Choice {
    pub const ALL: [Choice; 3] = [Choice::Tool, Choice::Window, Choice::Minutes];
}

/// The next step of a percentage: by five, and by one from 90 up when
/// `fine` (a quota is watched close to its end).
fn step_percent(now: u8, up: bool, bounds: Bounds, fine: bool) -> u8 {
    let now = u16::from(now);
    let next = match (up, fine) {
        (true, true) if now >= 90 => now + 1,
        (false, true) if now > 90 => now - 1,
        (true, _) => (now / 5 + 1) * 5,
        (false, _) => now.saturating_sub(1) / 5 * 5,
    };
    next.clamp(bounds.least, bounds.most) as u8
}

/// The next of `steps` above or under `now`.
fn step_in<T: Copy + PartialOrd>(steps: &[T], now: T, up: bool) -> T {
    let next = if up {
        steps.iter().find(|step| **step > now)
    } else {
        steps.iter().rev().find(|step| **step < now)
    };
    next.copied().unwrap_or(now)
}

/// The rule's main number, if it has one.
#[cfg(test)]
pub fn figure(when: &Condition) -> Option<Figure> {
    match when {
        Condition::Quota { percent, .. }
        | Condition::BatteryLow { percent }
        | Condition::BatteryCharged { percent }
        | Condition::CpuBusy { percent, .. } => Some(Figure::Percent(*percent)),
        Condition::DiskFree { gb } => Some(Figure::Gb(*gb)),
        Condition::MeetingIn { minutes } => Some(Figure::Minutes(*minutes)),
        Condition::Clock { at, .. } => Some(Figure::Clock(*at)),
        Condition::QuotaReset { .. }
        | Condition::AgentQuiet { .. }
        | Condition::MacHot
        | Condition::NetworkLost
        | Condition::NetworkBack
        | Condition::FocusEnds
        | Condition::CallEnds => None,
    }
}

/// `when` with its main number a step up or down, within its bounds (a
/// clock goes round the day).
pub fn stepped(when: &Condition, up: bool) -> Condition {
    let mut next = when.clone();
    match &mut next {
        Condition::Quota { percent, .. } => {
            *percent = step_percent(*percent, up, QUOTA_PERCENT, true);
        }
        Condition::BatteryLow { percent } => {
            *percent = step_percent(*percent, up, BATTERY_LOW_PERCENT, false);
        }
        Condition::BatteryCharged { percent } => {
            *percent = step_percent(*percent, up, BATTERY_CHARGED_PERCENT, false);
        }
        Condition::CpuBusy { percent, .. } => {
            *percent = step_percent(*percent, up, CPU_PERCENT, false);
        }
        Condition::DiskFree { gb } => *gb = step_in(&GB_STEPS, *gb, up),
        Condition::MeetingIn { minutes } => {
            *minutes = step_in(&MEETING_STEPS, u16::from(*minutes), up) as u8;
        }
        Condition::Clock { at, .. } => *at = turned(*at, up, CLOCK_STEP),
        _ => {}
    }
    next
}

/// A clock moved by `by` minutes, to the next multiple of it, round the day.
fn turned(at: u16, up: bool, by: u16) -> u16 {
    let at = at % DAY;
    if up {
        ((at / by + 1) * by) % DAY
    } else if !at.is_multiple_of(by) {
        at / by * by
    } else {
        (at + DAY - by) % DAY
    }
}

/// A clock watch an hour later or earlier, its minutes kept.
pub fn hour_moved(when: &Condition, up: bool) -> Condition {
    let mut next = when.clone();
    if let Condition::Clock { at, .. } = &mut next {
        *at = (*at % DAY + if up { 60 } else { DAY - 60 }) % DAY;
    }
    next
}

/// Whether a step that way changes anything (a button at its end is dimmed).
pub fn can_step(when: &Condition, up: bool) -> bool {
    stepped(when, up) != *when
}

/// The choices `when` has: each with how many options and the one chosen.
pub fn choices(when: &Condition) -> Vec<(Choice, usize, usize)> {
    let tool = |tool: &Tool| {
        let chosen = Tool::ALL.iter().position(|t| t == tool).unwrap_or(0);
        (Choice::Tool, Tool::ALL.len(), chosen)
    };
    let window = |window: &Window| {
        let chosen = Window::ALL.iter().position(|w| w == window).unwrap_or(0);
        (Choice::Window, Window::ALL.len(), chosen)
    };
    let minutes = |steps: &[u8], minutes: u8| {
        let chosen = steps.iter().position(|m| *m == minutes).unwrap_or(0);
        (Choice::Minutes, steps.len(), chosen)
    };
    match when {
        Condition::Quota {
            tool: t, window: w, ..
        }
        | Condition::QuotaReset { tool: t, window: w } => {
            vec![tool(t), window(w)]
        }
        Condition::AgentQuiet {
            tool: t,
            minutes: m,
        } => {
            vec![tool(t), minutes(&QUIET_MINUTES, *m)]
        }
        Condition::CpuBusy { minutes: m, .. } => vec![minutes(&CPU_MINUTES_STEPS, *m)],
        _ => Vec::new(),
    }
}

/// The minutes offered for `when`'s [`Choice::Minutes`].
pub fn minute_options(when: &Condition) -> &'static [u8] {
    match when {
        Condition::AgentQuiet { .. } => &QUIET_MINUTES,
        Condition::CpuBusy { .. } => &CPU_MINUTES_STEPS,
        _ => &[],
    }
}

/// `when` with the option `index` of `choice` chosen; unchanged when it
/// has no such choice or option.
pub fn chosen(when: &Condition, choice: Choice, index: usize) -> Condition {
    let mut next = when.clone();
    let options = minute_options(when);
    match (&mut next, choice) {
        (Condition::Quota { tool, .. }, Choice::Tool)
        | (Condition::QuotaReset { tool, .. }, Choice::Tool)
        | (Condition::AgentQuiet { tool, .. }, Choice::Tool) => {
            if let Some(picked) = Tool::ALL.get(index) {
                *tool = *picked;
            }
        }
        (Condition::Quota { window, .. }, Choice::Window)
        | (Condition::QuotaReset { window, .. }, Choice::Window) => {
            if let Some(picked) = Window::ALL.get(index) {
                *window = *picked;
            }
        }
        (Condition::AgentQuiet { minutes, .. }, Choice::Minutes)
        | (Condition::CpuBusy { minutes, .. }, Choice::Minutes) => {
            if let Some(picked) = options.get(index) {
                *minutes = *picked;
            }
        }
        _ => {}
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::watch::Kind;

    fn quota(percent: u8) -> Condition {
        Condition::Quota {
            tool: Tool::Claude,
            percent,
            window: Window::Any,
        }
    }

    #[test]
    fn a_quota_steps_by_five_then_by_one_near_its_end() {
        let up = |n| figure(&stepped(&quota(n), true));
        let down = |n| figure(&stepped(&quota(n), false));
        assert_eq!(up(80), Some(Figure::Percent(85)));
        assert_eq!(up(83), Some(Figure::Percent(85)));
        assert_eq!(up(90), Some(Figure::Percent(91)));
        assert_eq!(up(98), Some(Figure::Percent(99)));
        assert_eq!(up(100), Some(Figure::Percent(100)));
        assert_eq!(down(98), Some(Figure::Percent(97)));
        assert_eq!(down(91), Some(Figure::Percent(90)));
        assert_eq!(down(90), Some(Figure::Percent(85)));
        assert_eq!(down(87), Some(Figure::Percent(85)));
        assert_eq!(down(50), Some(Figure::Percent(50)));
        assert!(!can_step(&quota(100), true) && can_step(&quota(100), false));
        assert!(!can_step(&quota(50), false));
    }

    #[test]
    fn the_other_numbers_step_within_their_bounds() {
        let low = |n| Condition::BatteryLow { percent: n };
        assert_eq!(stepped(&low(20), true), low(25));
        assert_eq!(stepped(&low(95), true), low(95));
        assert_eq!(stepped(&low(5), false), low(5));
        let charged = |n| Condition::BatteryCharged { percent: n };
        assert_eq!(stepped(&charged(95), true), charged(100));
        assert_eq!(stepped(&charged(50), false), charged(50));
        let disk = |gb| Condition::DiskFree { gb };
        assert_eq!(stepped(&disk(10), true), disk(20));
        assert_eq!(stepped(&disk(10), false), disk(5));
        assert_eq!(stepped(&disk(7), true), disk(10), "from between two steps");
        assert_eq!(stepped(&disk(500), true), disk(500));
        let meeting = |minutes| Condition::MeetingIn { minutes };
        assert_eq!(stepped(&meeting(5), true), meeting(10));
        assert_eq!(stepped(&meeting(1), false), meeting(1));
        // No number: nothing to step.
        assert_eq!(figure(&Condition::MacHot), None);
        assert!(!can_step(&Condition::MacHot, true));
    }

    #[test]
    fn a_clock_goes_round_the_day_by_five_minutes_or_an_hour() {
        let clock = |at| Condition::Clock {
            at,
            text: "tea".into(),
        };
        assert_eq!(stepped(&clock(17 * 60), true), clock(17 * 60 + 5));
        assert_eq!(stepped(&clock(17 * 60 + 2), true), clock(17 * 60 + 5));
        assert_eq!(stepped(&clock(17 * 60 + 2), false), clock(17 * 60));
        assert_eq!(stepped(&clock(0), false), clock(23 * 60 + 55));
        assert_eq!(stepped(&clock(23 * 60 + 55), true), clock(0));
        assert_eq!(hour_moved(&clock(23 * 60 + 10), true), clock(10));
        assert_eq!(hour_moved(&clock(10), false), clock(23 * 60 + 10));
        assert_eq!(hour_moved(&Condition::MacHot, true), Condition::MacHot);
    }

    #[test]
    fn each_kind_has_its_choices_and_one_chosen() {
        assert_eq!(
            choices(&quota(90)),
            [(Choice::Tool, 2, 0), (Choice::Window, 3, 0)]
        );
        let codex_week = chosen(&chosen(&quota(90), Choice::Tool, 1), Choice::Window, 2);
        assert_eq!(
            codex_week,
            Condition::Quota {
                tool: Tool::Codex,
                percent: 90,
                window: Window::Week,
            }
        );
        assert_eq!(
            choices(&codex_week),
            [(Choice::Tool, 2, 1), (Choice::Window, 3, 2)]
        );
        let quiet = Kind::AgentQuiet.first(0);
        assert_eq!(
            choices(&quiet),
            [(Choice::Tool, 2, 0), (Choice::Minutes, 4, 1)]
        );
        assert_eq!(
            chosen(&quiet, Choice::Minutes, 3),
            Condition::AgentQuiet {
                tool: Tool::Claude,
                minutes: 10,
            }
        );
        let busy = Kind::CpuBusy.first(0);
        assert_eq!(choices(&busy), [(Choice::Minutes, 6, 2)]);
        // No such choice, no such option: unchanged.
        assert_eq!(chosen(&busy, Choice::Tool, 1), busy);
        assert_eq!(chosen(&busy, Choice::Minutes, 9), busy);
        assert_eq!(choices(&Condition::NetworkLost), []);
        assert_eq!(Choice::ALL.len(), 3);
    }
}
