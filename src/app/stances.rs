//! What every module holds, merged, and what the creature shows of it.
//! Pure.
//!
//! Each module holds at most one lasting state (a [`Stance`]). The creature
//! shows their union: quiet if any module says Quiet, Out or Gone (out of
//! sight too, for Out and Gone; nothing of it shown there, for Gone), calm if any says Calm, the tempo of the Dance set last, away if any says Away. No module
//! can end what another holds: the creature only leaves a state when the
//! last module holding it lets go.

use crate::creature::Reaction;
use crate::module::Stance;

/// What every module holds, and what the creature shows of it.
#[derive(Default)]
pub struct Stances {
    /// At most one per module, in the order set.
    held: Vec<(&'static str, Stance)>,
    shown: Shown,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shown {
    quiet: bool,
    /// Quiet, and out of sight until it ends.
    out: bool,
    /// Out, and nothing of it shows once out of sight.
    gone: bool,
    calm: bool,
    bpm: Option<u16>,
    away: bool,
}

/// What to tell the creature after `settle`.
#[derive(Debug, Default, PartialEq)]
pub struct Change {
    /// Mode reactions to push, in order.
    pub reactions: Vec<Reaction>,
    /// `Some(away)` when away changed.
    pub away: Option<bool>,
}

impl Stances {
    /// `module` now holds `stance` (`None`: lets go of what it held). Held
    /// again unchanged, it keeps its place: a module repeating its Dance
    /// does not take the tempo back from a later one.
    pub fn hold(&mut self, module: &'static str, stance: Option<Stance>) {
        let mine = self.held.iter().position(|(m, _)| *m == module);
        match (mine, stance) {
            (Some(i), Some(s)) if self.held[i].1 == s => {}
            (Some(i), _) => {
                self.held.remove(i);
                if let Some(s) = stance {
                    self.held.push((module, s));
                }
            }
            (None, Some(s)) => self.held.push((module, s)),
            (None, None) => {}
        }
    }

    /// The union now, diffed with what is shown: quiet on and off give
    /// Quiet and QuietEnd, calm gives Focus and FocusEnd, a tempo set or
    /// changed gives Dance, cleared DanceEnd; away coming gives Sleepy (a
    /// yawn as the user leaves) and `away: Some(true)`, going gives Wake and
    /// `away: Some(false)`. Never Calm, which would end every module's mode.
    pub fn settle(&mut self) -> Change {
        let any = |want: fn(&Stance) -> bool| self.held.iter().any(|(_, s)| want(s));
        let now = Shown {
            quiet: any(|s| matches!(s, Stance::Quiet | Stance::Out | Stance::Gone)),
            out: any(|s| matches!(s, Stance::Out | Stance::Gone)),
            gone: any(|s| *s == Stance::Gone),
            calm: any(|s| *s == Stance::Calm),
            bpm: self.held.iter().rev().find_map(|(_, s)| match s {
                Stance::Dance { bpm } => Some(*bpm),
                _ => None,
            }),
            away: any(|s| *s == Stance::Away),
        };
        let was = std::mem::replace(&mut self.shown, now);
        let mut change = Change::default();
        let mut toggle = |on: bool, before: bool, start: Reaction, end: Reaction| {
            if on != before {
                change.reactions.push(if on { start } else { end });
            }
        };
        toggle(now.quiet, was.quiet, Reaction::Quiet, Reaction::QuietEnd);
        toggle(now.calm, was.calm, Reaction::Focus, Reaction::FocusEnd);
        match (now.bpm, was.bpm) {
            (Some(bpm), before) if before != Some(bpm) => {
                change.reactions.push(Reaction::Dance { bpm });
            }
            (None, Some(_)) => change.reactions.push(Reaction::DanceEnd),
            _ => {}
        }
        if now.away != was.away {
            change.reactions.push(if now.away {
                Reaction::Sleepy
            } else {
                Reaction::Wake
            });
            change.away = Some(now.away);
        }
        change
    }

    /// Whether the creature shows the user away (as of the last `settle`).
    pub fn is_away(&self) -> bool {
        self.shown.away
    }

    /// Whether the creature is quiet for a call (as of the last `settle`).
    pub fn is_quiet(&self) -> bool {
        self.shown.quiet
    }

    /// Whether a call or a screen share sends it out of sight (as of the
    /// last `settle`).
    pub fn is_out(&self) -> bool {
        self.shown.out
    }

    /// Whether, once out of sight, nothing of it may show (as of the last
    /// `settle`): no peek at the edge, nothing drawn.
    pub fn is_gone(&self) -> bool {
        self.shown.gone
    }

    /// Whether it keeps its remarks to itself: a call, a Focus (or a timer
    /// running, which is calm too), the user away.
    pub fn is_hushed(&self) -> bool {
        self.shown.quiet || self.shown.calm || self.shown.away
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calm_lasts_while_any_module_holds_it() {
        let mut stances = Stances::default();
        stances.hold("focus", Some(Stance::Calm));
        stances.hold("calls", Some(Stance::Calm));
        assert_eq!(stances.settle().reactions, vec![Reaction::Focus]);
        stances.hold("calls", None);
        assert_eq!(stances.settle(), Change::default(), "no FocusEnd yet");
        stances.hold("focus", None);
        assert_eq!(stances.settle().reactions, vec![Reaction::FocusEnd]);
    }

    #[test]
    fn the_latest_tempo_wins_and_the_other_returns_when_it_lets_go() {
        let mut stances = Stances::default();
        stances.hold("music", Some(Stance::Dance { bpm: 100 }));
        assert_eq!(
            stances.settle().reactions,
            vec![Reaction::Dance { bpm: 100 }]
        );
        stances.hold("radio", Some(Stance::Dance { bpm: 128 }));
        // Repeating its own tempo does not take it back.
        stances.hold("music", Some(Stance::Dance { bpm: 100 }));
        assert_eq!(
            stances.settle().reactions,
            vec![Reaction::Dance { bpm: 128 }]
        );
        stances.hold("radio", None);
        assert_eq!(
            stances.settle().reactions,
            vec![Reaction::Dance { bpm: 100 }]
        );
        stances.hold("music", None);
        assert_eq!(stances.settle().reactions, vec![Reaction::DanceEnd]);
    }

    #[test]
    fn away_yawns_once_and_back_wakes_once() {
        let mut stances = Stances::default();
        stances.hold("presence", Some(Stance::Away));
        let gone = stances.settle();
        assert_eq!(gone.reactions, vec![Reaction::Sleepy]);
        assert_eq!(gone.away, Some(true));
        assert!(stances.is_away());
        stances.hold("presence", Some(Stance::Away));
        assert_eq!(stances.settle(), Change::default());
        stances.hold("presence", None);
        let back = stances.settle();
        assert_eq!(back.reactions, vec![Reaction::Wake]);
        assert_eq!(back.away, Some(false));
        assert!(!stances.is_away());
    }

    #[test]
    fn settling_twice_changes_nothing_the_second_time() {
        let mut stances = Stances::default();
        stances.hold("calls", Some(Stance::Quiet));
        stances.hold("focus", Some(Stance::Calm));
        stances.hold("music", Some(Stance::Dance { bpm: 90 }));
        let first = stances.settle();
        assert_eq!(
            first.reactions,
            vec![
                Reaction::Quiet,
                Reaction::Focus,
                Reaction::Dance { bpm: 90 }
            ]
        );
        assert_eq!(stances.settle(), Change::default());
        // One module's stance replaced by another of its own.
        stances.hold("calls", Some(Stance::Calm));
        assert_eq!(stances.settle().reactions, vec![Reaction::QuietEnd]);
    }

    #[test]
    fn out_is_quiet_too_and_lasts_while_any_module_holds_it() {
        let mut stances = Stances::default();
        stances.hold("calls", Some(Stance::Out));
        assert_eq!(stances.settle().reactions, vec![Reaction::Quiet]);
        assert!(stances.is_out() && stances.is_quiet() && stances.is_hushed());
        // Told to stay during the call: quiet goes on, in sight.
        stances.hold("calls", Some(Stance::Quiet));
        assert_eq!(stances.settle(), Change::default());
        assert!(!stances.is_out() && stances.is_quiet());
        stances.hold("calls", None);
        assert_eq!(stances.settle().reactions, vec![Reaction::QuietEnd]);
        assert!(!stances.is_out() && !stances.is_quiet());
    }

    #[test]
    fn gone_is_out_and_quiet_and_ends_with_the_last_to_hold_it() {
        let mut stances = Stances::default();
        stances.hold("games", Some(Stance::Gone));
        assert_eq!(stances.settle().reactions, vec![Reaction::Quiet]);
        assert!(stances.is_gone() && stances.is_out() && stances.is_quiet());
        // A call sending it out meanwhile: still nothing of it shows.
        stances.hold("calls", Some(Stance::Out));
        assert_eq!(stances.settle(), Change::default());
        assert!(stances.is_gone());
        stances.hold("games", None);
        assert_eq!(stances.settle(), Change::default(), "the call goes on");
        assert!(!stances.is_gone() && stances.is_out());
        stances.hold("calls", None);
        assert_eq!(stances.settle().reactions, vec![Reaction::QuietEnd]);
        assert!(!stances.is_out() && !stances.is_quiet());
    }

    #[test]
    fn letting_go_of_nothing_is_harmless() {
        let mut stances = Stances::default();
        stances.hold("calls", None);
        assert_eq!(stances.settle(), Change::default());
        assert!(!stances.reactions_never_calm());
    }

    impl Stances {
        /// No change ever carries Calm (it would end every mode).
        fn reactions_never_calm(&mut self) -> bool {
            for stance in [
                Stance::Quiet,
                Stance::Out,
                Stance::Gone,
                Stance::Calm,
                Stance::Away,
                Stance::Dance { bpm: 1 },
            ] {
                self.hold("x", Some(stance));
                if self.settle().reactions.contains(&Reaction::Calm) {
                    return true;
                }
                self.hold("x", None);
                if self.settle().reactions.contains(&Reaction::Calm) {
                    return true;
                }
            }
            false
        }
    }
}
