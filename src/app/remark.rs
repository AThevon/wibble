//! When the creature may say something of its own, and for how long the
//! speech bubble stays. Pure.
//!
//! It speaks of its own only with [`Tell::Bubble`]: with a pebble or
//! nothing chosen, no remark is said at all. Then at most one bubble an
//! hour ([`Talk::Rarely`], the default) or a quarter of an hour
//! ([`Talk::Often`]), and with [`Talk::UrgentOnly`] none but what cannot
//! wait; no remark during the first day after Wibble first ran, but the
//! welcome; none during a call, a Focus or while the user is away. A
//! remark that cannot be said when it comes waits [`WAIT`] seconds at most
//! for the creature to be free (put down, its pocket closed), then is
//! forgotten: it was about that moment. The welcome waits as long as it
//! takes.
//!
//! What a module notices ([`Gate::notice`]) is told under the same
//! spacing, the first day too (it is about the Mac, not small talk), but
//! waits for its turn instead of being forgotten: it still holds. What
//! cannot wait (a meeting about to start, a battery nearly
//! out, what the user set up and waits for) goes through the spacing, the
//! first day and a Focus, never a call. A reading (the battery at 76%) is
//! only mused about after twice the spacing without a word
//! ([`Gate::muses`]), so the remarks keep their turn, and does not make
//! what a module notices wait ([`Gate::mused`]).

use crate::module::{Remark, Talk, Tell};

/// The first day, seconds: only the welcome is said.
pub const FIRST_DAY: u64 = 24 * 3600;
/// How long a remark waits for the creature to be free, seconds.
pub const WAIT: f64 = 30.0;
/// How long one the user waits for (a timer's end) waits, seconds: a call
/// to end, the user to come back.
pub const ASKED_WAIT: f64 = 20.0 * 60.0;

/// The shortest time between two bubbles of its own, seconds; `None`:
/// only what cannot wait is said.
pub fn gap(talk: Talk) -> Option<f64> {
    match talk {
        Talk::UrgentOnly => None,
        Talk::Rarely => Some(3600.0),
        Talk::Often => Some(900.0),
    }
}

/// How long the bubble shows `text`, seconds: 6, longer for a longer text
/// (a little more per letter past 40), 12 at most.
pub fn showing_for(text: &str) -> f64 {
    let letters = text.chars().count() as f64;
    (6.0 + (letters - 40.0).max(0.0) * 0.08).min(12.0)
}

/// What the moment allows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// Seconds since this launch.
    pub now: f64,
    /// Seconds since 1970.
    pub wall: u64,
    /// When Wibble first ran, seconds since 1970 (0: not known, taken as
    /// long ago).
    pub met_at: u64,
    /// How the user is told: nothing is said of its own but in a bubble.
    pub tell: Tell,
    pub talk: Talk,
    /// A call, a Focus, the user away.
    pub hushed: bool,
    /// A call, or the user away (a Focus is not): what even a remark the
    /// user waits for waits out.
    pub busy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Say it now.
    Say,
    /// Not now, maybe in a moment (the creature is busy or hushed).
    Wait,
    /// Never: too soon after the last one, the first day, or turned off.
    Drop,
}

#[derive(Debug, Default)]
pub struct Gate {
    /// When the last remark or notice was said, seconds since this launch.
    last: Option<f64>,
    /// What `last` was before that.
    before: Option<f64>,
    /// When it last mused about a reading.
    mused: Option<f64>,
}

impl Gate {
    /// Whether `remark` may be said at `moment`, `free` whether the
    /// creature can show a bubble now.
    pub fn verdict(&self, remark: &Remark, moment: Moment, free: bool) -> Verdict {
        if moment.tell != Tell::Bubble {
            return Verdict::Drop;
        }
        if remark.asked {
            return if moment.busy || !free {
                Verdict::Wait
            } else {
                Verdict::Say
            };
        }
        if !remark.welcome {
            let Some(gap) = gap(moment.talk) else {
                return Verdict::Drop;
            };
            if moment.first_day()
                || self.too_soon(moment.now, gap)
                || self.just_mused(moment.now, gap)
            {
                return Verdict::Drop;
            }
        }
        if moment.hushed || !free {
            return Verdict::Wait;
        }
        Verdict::Say
    }

    /// Whether what a module notices may be told in a bubble at `moment`,
    /// `urgent` whether it cannot wait. It is never dropped for coming
    /// too soon: it waits for its turn.
    pub fn notice(&self, urgent: bool, moment: Moment, free: bool) -> Verdict {
        if moment.tell != Tell::Bubble {
            return Verdict::Drop;
        }
        if urgent {
            return if moment.busy || !free {
                Verdict::Wait
            } else {
                Verdict::Say
            };
        }
        let Some(gap) = gap(moment.talk) else {
            return Verdict::Drop;
        };
        if self.too_soon(moment.now, gap) || moment.hushed || !free {
            return Verdict::Wait;
        }
        Verdict::Say
    }

    /// Whether the creature may muse about a reading at `moment`: twice
    /// the spacing after its last word (or this launch), never the first
    /// day, in a call, a Focus or while the user is away.
    pub fn muses(&self, moment: Moment, free: bool) -> bool {
        let Some(gap) = gap(moment.talk) else {
            return false;
        };
        moment.tell == Tell::Bubble
            && free
            && !moment.hushed
            && !moment.first_day()
            && moment.now - self.last.unwrap_or(0.0).max(self.mused.unwrap_or(0.0)) >= 2.0 * gap
    }

    fn just_mused(&self, now: f64, gap: f64) -> bool {
        self.mused.is_some_and(|mused| now - mused < gap)
    }

    fn too_soon(&self, now: f64, gap: f64) -> bool {
        self.last.is_some_and(|last| now - last < gap)
    }

    /// A remark or what a module notices was said at `now`.
    pub fn said(&mut self, now: f64) {
        self.before = self.last;
        self.last = Some(now);
    }

    /// What was just said was cut short before it was seen: it did not
    /// take its turn.
    pub fn unsaid(&mut self) {
        self.last = self.before;
    }

    /// A reading was mused about at `now`: the next one and the remarks
    /// wait their spacing, what a module notices does not.
    pub fn mused(&mut self, now: f64) {
        self.mused = Some(now);
    }
}

impl Moment {
    /// Within the first day after Wibble first ran.
    fn first_day(&self) -> bool {
        self.met_at > 0 && self.wall < self.met_at.saturating_add(FIRST_DAY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MET: u64 = 1_800_000_000;

    fn moment(now: f64, wall: u64, talk: Talk) -> Moment {
        Moment {
            now,
            wall,
            met_at: MET,
            tell: Tell::Bubble,
            talk,
            hushed: false,
            busy: false,
        }
    }

    fn plain() -> Remark {
        Remark::new("Your Mac has been sprinting for a while".into())
    }

    const LATER: u64 = MET + 2 * FIRST_DAY;

    #[test]
    fn one_an_hour_by_default_one_a_quarter_often_none_never() {
        let mut gate = Gate::default();
        let remark = plain();
        assert_eq!(
            gate.verdict(&remark, moment(0.0, LATER, Talk::Rarely), true),
            Verdict::Say
        );
        gate.said(0.0);
        let at = |now: f64, talk| gate.verdict(&remark, moment(now, LATER, talk), true);
        assert_eq!(at(1800.0, Talk::Rarely), Verdict::Drop);
        assert_eq!(at(3600.0, Talk::Rarely), Verdict::Say);
        assert_eq!(at(899.0, Talk::Often), Verdict::Drop);
        assert_eq!(at(900.0, Talk::Often), Verdict::Say);
        assert_eq!(at(99_999.0, Talk::UrgentOnly), Verdict::Drop);
    }

    #[test]
    fn the_first_day_only_the_welcome() {
        let gate = Gate::default();
        let hello = Remark {
            text: "Hi, I'm Wibble! Click me to see my pocket.".into(),
            welcome: true,
            asked: false,
        };
        let first = moment(0.0, MET + 60, Talk::Rarely);
        assert_eq!(gate.verdict(&hello, first, true), Verdict::Say);
        assert_eq!(gate.verdict(&plain(), first, true), Verdict::Drop);
        let next_day = moment(0.0, MET + FIRST_DAY, Talk::Rarely);
        assert_eq!(gate.verdict(&plain(), next_day, true), Verdict::Say);
        // Not known when it first ran: taken as long ago.
        let unknown = Moment { met_at: 0, ..first };
        assert_eq!(gate.verdict(&plain(), unknown, true), Verdict::Say);
    }

    #[test]
    fn hushed_or_busy_it_waits() {
        let gate = Gate::default();
        let hushed = Moment {
            hushed: true,
            ..moment(0.0, LATER, Talk::Often)
        };
        assert_eq!(gate.verdict(&plain(), hushed, true), Verdict::Wait);
        let calm = moment(0.0, LATER, Talk::Often);
        assert_eq!(gate.verdict(&plain(), calm, false), Verdict::Wait);
        // Never in a call, even the welcome.
        let hello = Remark {
            welcome: true,
            ..plain()
        };
        assert_eq!(gate.verdict(&hello, hushed, true), Verdict::Wait);
    }

    #[test]
    fn longer_texts_stay_longer_up_to_twelve_seconds() {
        assert_eq!(showing_for("Back online!"), 6.0);
        let long = "a".repeat(65);
        assert!((showing_for(&long) - 8.0).abs() < 1e-9);
        assert_eq!(showing_for(&"a".repeat(400)), 12.0);
    }

    #[test]
    fn what_the_user_waits_for_goes_through_the_spacing_and_a_focus() {
        let mut gate = Gate::default();
        let first_day = moment(10.0, MET + 60, Talk::UrgentOnly);
        let done = Remark::asked("That's a wrap!".into());
        assert_eq!(gate.verdict(&done, first_day, true), Verdict::Say);
        gate.said(10.0);
        let focus = Moment {
            hushed: true,
            ..moment(20.0, LATER, Talk::Rarely)
        };
        assert_eq!(gate.verdict(&done, focus, true), Verdict::Say);
        let call = Moment {
            busy: true,
            ..focus
        };
        assert_eq!(gate.verdict(&done, call, true), Verdict::Wait);
        assert_eq!(gate.verdict(&done, focus, false), Verdict::Wait);
    }

    #[test]
    fn with_a_pebble_or_nothing_chosen_it_says_nothing_of_its_own() {
        let gate = Gate::default();
        let done = Remark::asked("That's a wrap!".into());
        let hello = Remark {
            welcome: true,
            ..plain()
        };
        for tell in [Tell::Pill, Tell::Never] {
            let now = Moment {
                tell,
                ..moment(0.0, LATER, Talk::Often)
            };
            for remark in [&plain(), &done, &hello] {
                assert_eq!(gate.verdict(remark, now, true), Verdict::Drop);
            }
            assert_eq!(gate.notice(true, now, true), Verdict::Drop);
            assert_eq!(gate.notice(false, now, true), Verdict::Drop);
            assert!(!gate.muses(now, true));
        }
    }

    #[test]
    fn what_cannot_wait_is_told_whatever_the_spacing() {
        let mut gate = Gate::default();
        gate.said(100.0);
        // A minute after the last word, with the quietest choice, the
        // first day, in a Focus: a meeting about to start is told.
        for talk in [Talk::UrgentOnly, Talk::Rarely, Talk::Often] {
            let focus = Moment {
                hushed: true,
                ..moment(160.0, MET + 60, talk)
            };
            assert_eq!(gate.notice(true, focus, true), Verdict::Say);
            // Never over a call, or while the creature cannot show it.
            let call = Moment {
                busy: true,
                ..focus
            };
            assert_eq!(gate.notice(true, call, true), Verdict::Wait);
            assert_eq!(gate.notice(true, focus, false), Verdict::Wait);
        }
    }

    #[test]
    fn what_can_wait_waits_for_its_turn_and_is_never_dropped() {
        let mut gate = Gate::default();
        let at = |gate: &Gate, now: f64, talk| gate.notice(false, moment(now, LATER, talk), true);
        assert_eq!(at(&gate, 0.0, Talk::Rarely), Verdict::Say);
        gate.said(0.0);
        assert_eq!(at(&gate, 1800.0, Talk::Rarely), Verdict::Wait);
        assert_eq!(at(&gate, 3600.0, Talk::Rarely), Verdict::Say);
        assert_eq!(at(&gate, 899.0, Talk::Often), Verdict::Wait);
        assert_eq!(at(&gate, 900.0, Talk::Often), Verdict::Say);
        // Only what cannot wait: it is not told in a bubble.
        assert_eq!(at(&gate, 99_999.0, Talk::UrgentOnly), Verdict::Drop);
        // A Focus holds it back, the first day does not.
        let focus = Moment {
            hushed: true,
            ..moment(3600.0, LATER, Talk::Rarely)
        };
        assert_eq!(gate.notice(false, focus, true), Verdict::Wait);
        let first_day = moment(3600.0, MET + 60, Talk::Rarely);
        assert_eq!(gate.notice(false, first_day, true), Verdict::Say);
    }

    #[test]
    fn it_muses_about_a_reading_only_after_a_long_silence() {
        let mut gate = Gate::default();
        let at = |gate: &Gate, now: f64, talk| gate.muses(moment(now, LATER, talk), true);
        // Nothing at launch: two spacings first.
        assert!(!at(&gate, 0.0, Talk::Rarely));
        assert!(!at(&gate, 7199.0, Talk::Rarely));
        assert!(at(&gate, 7200.0, Talk::Rarely));
        assert!(at(&gate, 1800.0, Talk::Often));
        gate.mused(7200.0);
        assert!(
            !at(&gate, 7200.0 + 3600.0, Talk::Rarely),
            "a remark may come"
        );
        assert!(at(&gate, 7200.0 + 7200.0, Talk::Rarely));
        // Two spacings after a remark or a notice, too.
        gate.said(20_000.0);
        assert!(!at(&gate, 20_000.0 + 7199.0, Talk::Rarely));
        assert!(at(&gate, 20_000.0 + 7200.0, Talk::Rarely));
        assert!(!at(&gate, 999_999.0, Talk::UrgentOnly));
        // Never the first day, in a Focus, or while it cannot show it.
        assert!(!gate.muses(moment(99_999.0, MET + 60, Talk::Often), true));
        let focus = Moment {
            hushed: true,
            ..moment(99_999.0, LATER, Talk::Often)
        };
        assert!(!gate.muses(focus, true));
        assert!(!gate.muses(moment(99_999.0, LATER, Talk::Often), false));
    }

    #[test]
    fn a_reading_mused_about_does_not_make_a_notice_wait() {
        let mut gate = Gate::default();
        gate.mused(7200.0);
        // Two minutes after "Processor: 12% busy", the network goes.
        let soon_after = moment(7320.0, LATER, Talk::Rarely);
        assert_eq!(gate.notice(false, soon_after, true), Verdict::Say);
        // Small talk waits its spacing after it.
        assert_eq!(gate.verdict(&plain(), soon_after, true), Verdict::Drop);
        let later = moment(7200.0 + 3600.0, LATER, Talk::Rarely);
        assert_eq!(gate.verdict(&plain(), later, true), Verdict::Say);
    }

    #[test]
    fn what_was_cut_short_did_not_take_its_turn() {
        let mut gate = Gate::default();
        let at = |gate: &Gate, now: f64| gate.notice(false, moment(now, LATER, Talk::Rarely), true);
        gate.said(100.0);
        gate.said(4000.0);
        assert_eq!(at(&gate, 4010.0), Verdict::Wait);
        gate.unsaid();
        assert_eq!(at(&gate, 4010.0), Verdict::Say);
        // The first of this launch, cut short: nothing was said yet.
        let mut gate = Gate::default();
        gate.said(5.0);
        gate.unsaid();
        assert_eq!(at(&gate, 6.0), Verdict::Say);
    }

    #[test]
    fn the_hello_is_said_even_with_only_what_cannot_wait() {
        let gate = Gate::default();
        let hello = Remark {
            welcome: true,
            ..plain()
        };
        let first = moment(0.0, MET + 60, Talk::UrgentOnly);
        assert_eq!(gate.verdict(&hello, first, true), Verdict::Say);
    }
}
