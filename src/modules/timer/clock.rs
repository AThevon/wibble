//! The timer's states and how time moves them on: pure, tested without a
//! clock of its own (every call is given `now`). Times are [`Moment`]s,
//! which count the Mac's sleep: a run ends when its time has passed, lid
//! closed or not.

use std::time::Duration;

use crate::daytime::Moment;

/// Where the timer is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Clock {
    /// Waiting to be started.
    Idle,
    /// Counting down to `until`, a run of `length`.
    Running { until: Moment, length: Duration },
    /// Ran its whole `length`, noticed at `since`.
    Done { since: Moment, length: Duration },
}

/// What a step of time did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// Nothing changed state.
    Nothing,
    /// The run just came to its end.
    Ended,
    /// The "done" card has shown long enough: back to waiting.
    Rested,
}

/// A run that ended this long before it is seen ends without a word.
const STALE: Duration = Duration::from_secs(60 * 60);

impl Clock {
    /// Starts a run of `length` from `now`, whatever it was doing.
    pub(crate) fn start(&mut self, now: Moment, length: Duration) {
        *self = Clock::Running {
            until: now + length,
            length,
        };
    }

    /// Back to waiting; whether anything was stopped.
    pub(crate) fn stop(&mut self) -> bool {
        let was = *self != Clock::Idle;
        *self = Clock::Idle;
        was
    }

    /// Moves on to `now`: a run that is over is done, and a done that has
    /// shown for `done_for` goes back to waiting.
    pub(crate) fn step(&mut self, now: Moment, done_for: Duration) -> Step {
        match *self {
            // Ended long ago (the Mac slept through it, the lid closed
            // until the next day): back to waiting, without a celebration
            // hours late. Within the hour, it ends at the wake.
            Clock::Running { until, .. } if now >= until + STALE => {
                *self = Clock::Idle;
                Step::Rested
            }
            Clock::Running { until, length } if now >= until => {
                *self = Clock::Done { since: now, length };
                Step::Ended
            }
            Clock::Done { since, .. } if now >= since + done_for => {
                *self = Clock::Idle;
                Step::Rested
            }
            _ => Step::Nothing,
        }
    }

    /// Moves a run's end by `by` seconds (fewer with a negative `by`),
    /// keeping what is left between `floor` and `ceiling`; a run that
    /// already has `floor` or less left keeps it. The run's length follows.
    /// Whether anything changed; nothing but a run moves.
    pub(crate) fn adjust(
        &mut self,
        now: Moment,
        by: i64,
        floor: Duration,
        ceiling: Duration,
    ) -> bool {
        let Clock::Running { until, length } = *self else {
            return false;
        };
        let left = until.saturating_duration_since(now);
        let moved = if by < 0 {
            left.saturating_sub(Duration::from_secs(by.unsigned_abs()))
                .max(floor)
                .min(left)
        } else {
            (left + Duration::from_secs(by.unsigned_abs()))
                .min(ceiling)
                .max(left)
        };
        if moved == left {
            return false;
        }
        let length = if moved > left {
            length + (moved - left)
        } else {
            length.saturating_sub(left - moved)
        };
        *self = Clock::Running {
            until: now + moved,
            length,
        };
        true
    }

    pub(crate) fn running(&self) -> bool {
        matches!(self, Clock::Running { .. })
    }

    /// Whole seconds left in a run (rounded up, so a run starts on its full
    /// length and shows 0:00 only once over); `None` when not running.
    pub(crate) fn left(&self, now: Moment) -> Option<u64> {
        let Clock::Running { until, .. } = *self else {
            return None;
        };
        let left = until.saturating_duration_since(now);
        Some(left.as_millis().div_ceil(1000) as u64)
    }
}

/// Seconds as a clock face: "25:00", "4:07", "0:09".
pub(crate) fn face(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Whole minutes in `seconds`, rounded up: "about 3 min left" from 2:10.
pub(crate) fn minutes_up(seconds: u64) -> u64 {
    seconds.div_ceil(60)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: Duration = Duration::from_secs(60);

    #[test]
    fn a_run_counts_down_ends_and_rests() {
        let t = Moment::now();
        let mut clock = Clock::Idle;
        assert_eq!(clock.left(t), None);
        assert_eq!(clock.step(t + 99 * MIN, MIN), Step::Nothing);
        clock.start(t, 25 * MIN);
        assert!(clock.running());
        assert_eq!(clock.left(t), Some(1500), "starts on its full length");
        assert_eq!(clock.left(t + Duration::from_millis(400)), Some(1500));
        assert_eq!(clock.left(t + Duration::from_secs(1)), Some(1499));
        assert_eq!(clock.step(t + 24 * MIN, 3 * MIN), Step::Nothing);
        let end = t + 25 * MIN;
        assert_eq!(clock.left(end - Duration::from_millis(1)), Some(1));
        assert_eq!(clock.step(end, 3 * MIN), Step::Ended);
        assert_eq!(
            clock,
            Clock::Done {
                since: end,
                length: 25 * MIN
            }
        );
        assert_eq!(clock.left(end), None);
        assert_eq!(clock.step(end + 2 * MIN, 3 * MIN), Step::Nothing);
        assert_eq!(clock.step(end + 3 * MIN, 3 * MIN), Step::Rested);
        assert_eq!(clock, Clock::Idle);
    }

    #[test]
    fn a_late_tick_ends_it_once_and_rests_from_then() {
        let t = Moment::now();
        let mut clock = Clock::Idle;
        clock.start(t, 15 * MIN);
        // The Mac was busy: the tick comes a minute late.
        let late = t + 16 * MIN;
        assert_eq!(clock.step(late, 3 * MIN), Step::Ended);
        assert_eq!(clock.step(late, 3 * MIN), Step::Nothing, "once");
        assert_eq!(clock.step(late + 2 * MIN, 3 * MIN), Step::Nothing);
        assert_eq!(clock.step(late + 3 * MIN, 3 * MIN), Step::Rested);
    }

    #[test]
    fn a_run_takes_more_or_less_time_within_its_bounds() {
        let t = Moment::now();
        let (floor, ceiling) = (MIN, 120 * MIN);
        let mut clock = Clock::Idle;
        assert!(!clock.adjust(t, 300, floor, ceiling), "nothing runs");
        clock.start(t, 25 * MIN);
        let later = t + 10 * MIN;
        assert!(clock.adjust(later, 300, floor, ceiling));
        assert_eq!(clock.left(later), Some(20 * 60));
        assert!(clock.adjust(later, -300, floor, ceiling));
        assert!(clock.adjust(later, -300, floor, ceiling));
        assert_eq!(clock.left(later), Some(10 * 60));
        // Never below a minute left, and a run that ends soon stays so.
        assert!(clock.adjust(later, -3000, floor, ceiling));
        assert_eq!(clock.left(later), Some(60));
        assert!(!clock.adjust(later, -300, floor, ceiling));
        let last = later + Duration::from_secs(30);
        assert!(!clock.adjust(last, -300, floor, ceiling));
        assert_eq!(clock.left(last), Some(30));
        // Never past the ceiling.
        assert!(clock.adjust(last, 300 * 60, floor, ceiling));
        assert_eq!(clock.left(last), Some(120 * 60));
        assert!(!clock.adjust(last, 300, floor, ceiling));
        // The length follows: it ends when it says.
        let Clock::Running { length, .. } = clock else {
            panic!("still running");
        };
        assert_eq!(length, 10 * MIN + Duration::from_secs(30) + 120 * MIN);
    }

    #[test]
    fn stopping_and_starting_again_are_plain() {
        let t = Moment::now();
        let mut clock = Clock::Idle;
        assert!(!clock.stop(), "nothing to stop");
        clock.start(t, 25 * MIN);
        assert!(clock.stop());
        assert_eq!(clock, Clock::Idle);
        clock.start(t, 25 * MIN);
        assert_eq!(clock.step(t + 25 * MIN, MIN), Step::Ended);
        // Started again from done.
        clock.start(t + 26 * MIN, 45 * MIN);
        assert_eq!(clock.left(t + 26 * MIN), Some(45 * 60));
    }

    #[test]
    fn the_face_reads_minutes_and_seconds() {
        assert_eq!(face(1500), "25:00");
        assert_eq!(face(3600), "60:00");
        assert_eq!(face(247), "4:07");
        assert_eq!(face(9), "0:09");
        assert_eq!(face(0), "0:00");
        assert_eq!(minutes_up(130), 3);
        assert_eq!(minutes_up(120), 2);
        assert_eq!(minutes_up(1), 1);
        assert_eq!(minutes_up(0), 0);
    }
}
