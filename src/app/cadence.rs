//! How often the app ticks (D15). Pure.
//!
//! On every frame of the display, up to 60 a second, while the creature
//! moves under the user's eyes; on every other one while it is awake at
//! rest; 4 a second while it only breathes in its sleep, and slowest when
//! none of its windows can be seen. The behaviour does not slow down with it:
//! the tick runs it over the real time elapsed, in short steps.
//!
//! The two fast paces are whole divisions of the display's refresh rate,
//! so each picture stays on screen for the same number of refreshes: an
//! uneven pace (60 pictures a second on a 50 Hz display) judders, which
//! reads worse than a lower even one.

/// What the tick saw of the creature and its windows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    /// It only breathes (`creature_view::calm`).
    pub calm: bool,
    /// One of its windows is on screen and not covered.
    pub seen: bool,
    /// Something moves or may move: it is carried, falling, a reaction
    /// plays, a toy is out, the pointer is near, the detail view, the
    /// pocket or the menu is open.
    pub busy: bool,
    /// Its body moves across the screen or plays something: carried,
    /// thrown, falling, walking, rolling, hanging, a reaction or an antic,
    /// a toy that rolls, comes or goes, hiding or coming back. Not a toy
    /// lying there (a dish waiting, a suds pile drying).
    pub moving: bool,
}

/// What holds the pace back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    /// The refresh rate of the creature's display, frames a second (0 when
    /// unknown).
    pub display_hz: f64,
    /// Spare the Mac: the Saver quality (chosen, or taken in Low Power
    /// Mode), or a Mac that runs hot. Motion then runs at the pace of rest.
    pub spare: bool,
}

/// How the next ticks come.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cadence {
    /// On the display's frames, `hz` of them a second: a whole division of
    /// its refresh rate.
    Frames { hz: f64 },
    /// On a timer, `hz` times a second: nothing moves under the user's eyes.
    Timer { hz: f64 },
}

impl Cadence {
    pub fn hz(self) -> f64 {
        match self {
            Cadence::Frames { hz } | Cadence::Timer { hz } => hz,
        }
    }

    /// Seconds between two ticks.
    pub fn interval(self) -> f64 {
        1.0 / self.hz()
    }
}

/// The most ticks a second, whatever the display: 60 on a 60 or a 120 Hz
/// display, 72 on a 144 Hz one, 75 on a 75 Hz one. Twice the pictures on a
/// 120 Hz display would cost twice as much for a small creature.
const MOST_HZ: f64 = 75.0;
/// A display whose rate is unknown is taken as this.
const USUAL_HZ: f64 = 60.0;
/// At rest it ticks at half the fast pace, unless that falls under this
/// (a 30 or a 24 Hz display keeps its own rate).
const LEAST_REST_HZ: f64 = 24.0;
/// Busy with no window in sight: nothing is drawn, the behaviour goes on.
const UNSEEN_BUSY_HZ: f64 = 30.0;
/// Asleep it only breathes, a breath every 4.6 s that lifts its crown by
/// about a centimetre (1.5 pt at size 1): at 4 pictures a second it moves a
/// pixel at most from one to the next, and it sleeps all night.
const CALM_HZ: f64 = 4.0;
const UNSEEN_HZ: f64 = 2.0;

/// How long after its last move the creature is still taken as moving,
/// seconds: a landing's squash, its springs coming to rest.
pub const SETTLE: f64 = 1.5;

/// The longest stretch of time the behaviour runs as one step.
pub const STEP: f64 = 0.1;
/// The most time one tick catches up on (a stall, the Mac waking).
pub const CATCH_UP: f64 = 1.0;

/// The fast pace on a display refreshing `display_hz` times a second: its
/// rate divided by the smallest whole number that brings it to
/// [`MOST_HZ`] or under. Never above the display's rate, and always a whole
/// division of it.
pub fn fast_rate(display_hz: f64) -> f64 {
    let display = if display_hz.is_finite() && display_hz >= 1.0 {
        display_hz
    } else {
        USUAL_HZ
    };
    display / (display / MOST_HZ).ceil().max(1.0)
}

/// The pace at rest on that display: half the fast one (every other
/// picture of it, so going from one to the other never shifts the beat).
pub fn rest_rate(display_hz: f64) -> f64 {
    let fast = fast_rate(display_hz);
    if fast / 2.0 >= LEAST_REST_HZ {
        fast / 2.0
    } else {
        fast
    }
}

/// The cadence for `pace` within `limits`:
///
/// - seen, and awake or busy: on the display's frames, at the fast rate
///   while it moves (60 on most displays), at the rest rate otherwise (30),
///   and at the rest rate always when sparing the Mac;
/// - busy with no window seen: a timer at 30;
/// - asleep, seen, nothing going on: a timer at 4;
/// - not seen: a timer at 2.
pub fn cadence(pace: Pace, limits: Limits) -> Cadence {
    if pace.seen && (pace.busy || pace.moving || !pace.calm) {
        let hz = if pace.moving && !limits.spare {
            fast_rate(limits.display_hz)
        } else {
            rest_rate(limits.display_hz)
        };
        Cadence::Frames { hz }
    } else if pace.busy || pace.moving {
        Cadence::Timer { hz: UNSEEN_BUSY_HZ }
    } else if !pace.seen {
        Cadence::Timer { hz: UNSEEN_HZ }
    } else {
        Cadence::Timer { hz: CALM_HZ }
    }
}

/// The seconds a tick runs the behaviour for: `on_clock` since the last
/// tick, or, when this tick and the last one were both called for a frame
/// of the display (`frames`: when the last one was to show, and this one),
/// the time between the two frames. Pictures are then exactly one period
/// apart in the motion as they are on screen, however early or late each
/// call came: no judder.
pub fn elapsed(on_clock: f64, frames: Option<(f64, f64)>) -> f64 {
    match frames {
        Some((before, now)) if now > before && now - before <= CATCH_UP => now - before,
        _ => on_clock,
    }
}

/// `elapsed` seconds (capped at [`CATCH_UP`]) cut into equal steps of at
/// most [`STEP`]: how many, and how long each. Nothing elapsed is one step
/// of zero, so the creature still sees the tick.
pub fn steps(elapsed: f64) -> (u32, f64) {
    let elapsed = if elapsed.is_finite() {
        elapsed.clamp(0.0, CATCH_UP)
    } else {
        0.0
    };
    let count = (elapsed / STEP).ceil().max(1.0);
    (count as u32, elapsed / count)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOVING: Pace = Pace {
        calm: false,
        seen: true,
        busy: true,
        moving: true,
    };
    const AT_REST: Pace = Pace {
        calm: false,
        seen: true,
        busy: false,
        moving: false,
    };
    const ASLEEP: Pace = Pace {
        calm: true,
        seen: true,
        busy: false,
        moving: false,
    };

    fn on(display_hz: f64) -> Limits {
        Limits {
            display_hz,
            spare: false,
        }
    }

    fn sparing(display_hz: f64) -> Limits {
        Limits {
            display_hz,
            spare: true,
        }
    }

    #[test]
    fn each_pace_has_its_rate() {
        let at = |pace| cadence(pace, on(60.0));
        assert_eq!(at(MOVING), Cadence::Frames { hz: 60.0 });
        assert_eq!(at(AT_REST), Cadence::Frames { hz: 30.0 });
        // The pointer near, a menu open: busy, but nothing of it moves.
        let near = Pace {
            busy: true,
            ..AT_REST
        };
        assert_eq!(at(near), Cadence::Frames { hz: 30.0 });
        assert_eq!(at(ASLEEP), Cadence::Timer { hz: 4.0 });
        let unseen = |pace: Pace| Pace {
            seen: false,
            ..pace
        };
        assert_eq!(at(unseen(ASLEEP)), Cadence::Timer { hz: 2.0 });
        assert_eq!(at(unseen(AT_REST)), Cadence::Timer { hz: 2.0 });
        // Busy out of sight: the behaviour goes on at 30, on the timer.
        assert_eq!(at(unseen(MOVING)), Cadence::Timer { hz: 30.0 });
        assert_eq!(at(unseen(near)), Cadence::Timer { hz: 30.0 });
        assert_eq!(Cadence::Timer { hz: 6.0 }.interval(), 1.0 / 6.0);
    }

    #[test]
    fn busy_wins_over_sleep() {
        // Asleep with the pointer near, or lifted in its sleep.
        let near = Pace {
            busy: true,
            ..ASLEEP
        };
        assert_eq!(cadence(near, on(60.0)), Cadence::Frames { hz: 30.0 });
        let lifted = Pace {
            busy: true,
            moving: true,
            ..ASLEEP
        };
        assert_eq!(cadence(lifted, on(60.0)), Cadence::Frames { hz: 60.0 });
    }

    #[test]
    fn the_fast_rate_follows_the_display() {
        for (display, fast, rest) in [
            (60.0, 60.0, 30.0),
            (120.0, 60.0, 30.0),
            (240.0, 60.0, 30.0),
            (50.0, 50.0, 25.0),
            (100.0, 50.0, 25.0),
            (144.0, 72.0, 36.0),
            (75.0, 75.0, 37.5),
            (90.0, 45.0, 45.0),
            (165.0, 55.0, 27.5),
            (48.0, 48.0, 24.0),
            (30.0, 30.0, 30.0),
            (24.0, 24.0, 24.0),
            // Unknown: as a 60 Hz display.
            (0.0, 60.0, 30.0),
            (f64::NAN, 60.0, 30.0),
        ] {
            assert_eq!(fast_rate(display), fast, "{display} Hz");
            assert_eq!(rest_rate(display), rest, "{display} Hz");
        }
    }

    #[test]
    fn every_rate_on_frames_divides_the_display_rate_and_never_passes_it() {
        for display in 20..=360 {
            let display = f64::from(display);
            for pace in [MOVING, AT_REST] {
                for limits in [on(display), sparing(display)] {
                    let Cadence::Frames { hz } = cadence(pace, limits) else {
                        panic!("seen and awake, it ticks on the frames");
                    };
                    let every = display / hz;
                    assert!(hz <= display && hz <= MOST_HZ, "{hz} on {display} Hz");
                    assert!(
                        (every - every.round()).abs() < 1e-9 && every >= 1.0,
                        "{hz} on {display} Hz: a picture every {every} refreshes"
                    );
                    // Smooth enough to watch on any display from 24 Hz up.
                    assert!(hz >= LEAST_REST_HZ.min(display), "{hz} on {display} Hz");
                }
            }
            // At rest it shows every other picture of the fast pace, or all.
            let ratio = fast_rate(display) / rest_rate(display);
            assert!(ratio == 1.0 || ratio == 2.0);
        }
    }

    #[test]
    fn sparing_the_mac_keeps_motion_at_the_pace_of_rest() {
        assert_eq!(cadence(MOVING, sparing(60.0)), Cadence::Frames { hz: 30.0 });
        assert_eq!(
            cadence(AT_REST, sparing(60.0)),
            Cadence::Frames { hz: 30.0 }
        );
        assert_eq!(cadence(MOVING, sparing(50.0)), Cadence::Frames { hz: 25.0 });
        // The slow paces are what they are.
        assert_eq!(cadence(ASLEEP, sparing(60.0)), Cadence::Timer { hz: 4.0 });
    }

    #[test]
    fn between_two_frames_the_time_is_the_frames_own() {
        // Called 3 ms late, then 2 ms early: the motion still advances by
        // one period each.
        let period = 1.0 / 60.0;
        assert_eq!(
            elapsed(period + 0.003, Some((10.0, 10.0 + period))),
            10.0 + period - 10.0
        );
        // A frame skipped: two periods.
        let two = elapsed(0.03, Some((10.0, 10.0 + 2.0 * period)));
        assert!((two - 2.0 * period).abs() < 1e-12);
        // The first frame after a timer tick, a clock that went back, a
        // long stop: the time on the clock.
        assert_eq!(elapsed(0.2, None), 0.2);
        assert_eq!(elapsed(0.2, Some((10.0, 9.0))), 0.2);
        assert_eq!(elapsed(0.2, Some((10.0, 10.0))), 0.2);
        assert_eq!(elapsed(3.0, Some((10.0, 13.0))), 3.0);
    }

    #[test]
    fn a_slow_tick_runs_the_whole_time_in_short_steps() {
        let (count, each) = steps(0.5);
        assert_eq!(count, 5);
        assert!((each * f64::from(count) - 0.5).abs() < 1e-12);
        for hz in [30.0, 60.0, 120.0] {
            let (count, each) = steps(1.0 / hz);
            assert_eq!(count, 1);
            assert!((each - 1.0 / hz).abs() < 1e-12);
        }
        let (count, each) = steps(0.25);
        assert_eq!(count, 3);
        assert!(each <= STEP);
    }

    #[test]
    fn a_stall_catches_up_one_second_at_most() {
        let (count, each) = steps(40.0);
        assert_eq!(count, 10);
        assert!((each - STEP).abs() < 1e-12);
        assert_eq!(steps(-1.0), (1, 0.0));
        assert_eq!(steps(f64::NAN), (1, 0.0));
        assert_eq!(steps(0.0), (1, 0.0));
    }
}
