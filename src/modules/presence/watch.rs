//! What the idle time means for the creature, as a pure state machine fed
//! with readings: tested without a Mac.

use super::PresencePrefs;
use crate::daytime;
use crate::module::Gesture;

/// Below this idle time, someone away is back.
const BACK_UNDER: f64 = 10.0;
/// Late night: from 23:00 to 04:59.
const LATE_FROM: u32 = 23;
const LATE_UNTIL: u32 = 5;
/// The user counts as working late when they touched the Mac this recently.
const WORKING_UNDER: f64 = 60.0;
/// Between two late-night yawns.
const LATE_EVERY: u64 = 45 * 60;
/// After a late-night yawn the creature stays drowsy (docs/creature.md,
/// Sleepy) at least this long; the user's next touch after it shakes it
/// off (`Wake`), since they are not away and nothing else would.
const DROWSY_FOR: u64 = 20;

#[derive(Debug)]
pub(super) struct Watch {
    /// Idle seconds that make the user away; 0 never does.
    away_after: u64,
    away: bool,
    last_late_yawn: Option<u64>,
    /// When the creature yawned late at night and has not been woken since.
    drowsy_since: Option<u64>,
}

impl Watch {
    pub(super) fn new(away_after: u64) -> Self {
        Self {
            away_after,
            away: false,
            last_late_yawn: None,
            drowsy_since: None,
        }
    }

    /// Whether the user is away now.
    pub(super) fn is_away(&self) -> bool {
        self.away
    }

    /// The input was `idle` seconds old at `at`: the gestures the creature
    /// makes. Going away and coming back are not among them: the module
    /// holds the `Away` stance for those, and the core yawns and wakes.
    pub(super) fn read(&mut self, idle: f64, at: u64, prefs: &PresencePrefs) -> Vec<Gesture> {
        let mut gestures = Vec::new();
        let gone = self.away_after > 0 && idle >= self.away_after as f64;
        if !self.away && gone {
            self.away = true;
            // Back, the `Wake` the user gets ends this drowsiness too.
            self.drowsy_since = None;
        } else if self.away && idle < BACK_UNDER {
            self.away = false;
        }
        if let Some(since) = self.drowsy_since
            && !self.away
            && idle < BACK_UNDER
            && at.saturating_sub(since) >= DROWSY_FOR
        {
            self.drowsy_since = None;
            gestures.push(Gesture::Wake);
        }
        if prefs.late && !self.away && idle < WORKING_UNDER && is_late(at) {
            let due = self
                .last_late_yawn
                .is_none_or(|last| at.saturating_sub(last) >= LATE_EVERY);
            if due {
                self.last_late_yawn = Some(at);
                self.drowsy_since = Some(at);
                gestures.push(Gesture::Sleepy);
            }
        }
        gestures
    }
}

/// Whether `at` is late at night on the Mac's clock.
fn is_late(at: u64) -> bool {
    daytime::of(at).is_some_and(|time| time.hour >= LATE_FROM || time.hour < LATE_UNTIL)
}
