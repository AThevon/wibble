//! Falling asleep while the user is away (docs/creature.md, "Sleepy" and "Sleep"):
//! the app says when the user steps away and comes back
//! (`Creature::set_away`, from the presence module's stance). After a while
//! away, a resting or strolling creature lies down to sleep, and stays
//! asleep while the user is gone; back, it wakes (the core plays the
//! `Wake` stretch).

use super::doing::{Doing, Doze, Rest};
use super::{Attention, Creature};

/// Seconds away before the creature sleeps: the presence module already
/// waited 5 minutes before saying so, and the yawn and the drowse fill these.
pub const AWAY_SLEEP: f64 = 300.0;
/// While away, a nap never runs out sooner than this.
const KEEP_ASLEEP: f64 = 5.0;

/// Whether the user is away, and since when; whether the creature sleeps
/// because of it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Away {
    for_seconds: Option<f64>,
    pub(super) asleep: bool,
}

impl Creature {
    /// The user stepped away from the Mac (`true`) or came back. Back, it
    /// wakes; to the music, into a dance's whole rest, so that a kind slow
    /// to get up (a melow) still dances before it moves on.
    pub fn set_away(&mut self, away: bool) {
        match (away, self.away.for_seconds) {
            (true, None) => self.away.for_seconds = Some(0.0),
            (true, Some(_)) => {}
            (false, _) => {
                self.away.for_seconds = None;
                if std::mem::take(&mut self.away.asleep) && matches!(self.doing, Doing::Doze(_)) {
                    let rest = if self.dances() {
                        self.usual_rest()
                    } else {
                        Doing::Rest(Rest::for_secs(2.5))
                    };
                    self.go(rest);
                }
            }
        }
    }

    /// Whether the user is away, as the app last said.
    pub fn is_away(&self) -> bool {
        self.away.for_seconds.is_some()
    }

    /// After the step: away long enough, it lies down and keeps sleeping,
    /// unless something works or waits for the user, or the detail view is open.
    pub(super) fn drowse(&mut self, dt: f64, attention: Attention) {
        let Some(seconds) = self.away.for_seconds.as_mut() else {
            return;
        };
        *seconds += dt;
        let kept_up = attention.working || attention.waiting || attention.panel_open;
        if *seconds < AWAY_SLEEP || kept_up {
            return;
        }
        match &mut self.doing {
            Doing::Rest(_) | Doing::Stroll(_) => {
                self.away.asleep = true;
                self.go(Doing::Doze(Doze { left: KEEP_ASLEEP }));
            }
            Doing::Doze(doze) => {
                self.away.asleep = true;
                doze.left = doze.left.max(KEEP_ASLEEP);
            }
            _ => {}
        }
    }
}
