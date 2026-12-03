//! The windows' small rewards (docs/design.md, "Springs and Reduce
//! Motion"), pure: what each does `t` seconds in, stepped on the design's
//! springs, so the snapshots and the app's keyframes (sampled once, when
//! the motion starts, at [`keyframes::RATE`](super::keyframes::RATE))
//! show the same motion. None plays with Reduce Motion; none runs once it
//! has landed.
//!
//! - **A figure rolls** to its new value when a press changed it (the
//!   timer's `-`, `+` and Start): the new figure comes from [`ROLL`] pt
//!   below when it went up (from above when it went down), fading in over
//!   [`ROLL_IN`] s, and settles on `spring.settle`, while the old one
//!   goes on its way out the other side over [`ROLL_OUT`] s, from where
//!   it is (a roll cut short by the next press goes on from there): the
//!   place is never empty, a quick run of presses rolls on without a
//!   blink. Only within [`ROLL_AFTER`] s of the press, so a press that
//!   changed nothing never rolls the next tick of a clock.
//! - **A switch's knob follows through**: it stretches along its way in
//!   proportion to its speed on `spring.select`, flattening a little, so
//!   it lands round with a small tick past its side and back.
//! - **Something grows out of where it comes from**: from [`GROW_FROM`]
//!   of its size and [`GROW_RISE`] pt toward that place, fading in over
//!   [`GROW_IN`] s, on `spring.grow`, a little past its size: a choice's
//!   sheet out of its row, the speech bubble out of its tail.

use super::spring::{STEP, Spring, SpringState};

/// How far a rolled figure comes from, in points.
pub const ROLL: f64 = 7.0;
/// How long a rolled figure takes to show.
pub const ROLL_IN: f64 = 0.09;
/// How long the old figure takes to go.
pub const ROLL_OUT: f64 = 0.06;
/// How long after a press a changed figure still rolls: the press's own
/// change comes on the next tick (a sixth of a second at the calmest),
/// well before a clock's next second, mostly.
pub const ROLL_AFTER: f64 = 0.4;
/// The spring a figure rolls on.
const ROLL_SPRING: Spring = Spring::SETTLE;

/// The knob's stretch at its fastest: wider by this share, and flatter by
/// [`FLATTEN`] of it.
pub const STRETCH: f64 = 0.16;
const FLATTEN: f64 = 0.45;

/// What grows out of its place starts this small, this far toward it.
pub const GROW_FROM: f64 = 0.9;
pub const GROW_RISE: f64 = 6.0;
/// How long it takes to show.
pub const GROW_IN: f64 = 0.1;
/// The spring it grows on: quick, a little past its size.
pub const GROW: Spring = Spring::new(0.34, 0.62);

/// The longest of these motions, in seconds.
const LONGEST: f64 = 1.0;
/// Within these, a motion has landed: a scale, an offset in points.
const SETTLED: f64 = 0.002;
const SETTLED_PT: f64 = 0.1;

/// `x` eased from 0 to 1 over `length` seconds, held after.
fn ease_in(t: f64, length: f64) -> f64 {
    let x = (t / length).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// `spring` from `from` to `to`, `t` seconds in.
fn spring_at(spring: Spring, from: f64, to: f64, t: f64) -> SpringState {
    let mut state = SpringState::new(spring, from, to);
    state.advance(t.max(0.0));
    state
}

/// How long `spring` takes from `from` to `to` to land within
/// `tolerance`, at least `least`.
fn length_of(spring: Spring, from: f64, to: f64, tolerance: f64, least: f64) -> f64 {
    let mut state = SpringState::new(spring, from, to);
    let mut t = 0.0;
    while !state.is_settled(tolerance) && t < LONGEST {
        state.step(STEP);
        t += STEP;
    }
    t.max(least)
}

/// A rolled figure `t` seconds in: its offset (y-up, toward where it
/// lands) and its opacity. `up`: it went up, and comes from below.
pub fn roll_at(up: bool, t: f64) -> (f64, f64) {
    let from = if up { -ROLL } else { ROLL };
    (
        spring_at(ROLL_SPRING, from, 0.0, t).value,
        ease_in(t, ROLL_IN),
    )
}

/// The old figure `t` seconds into going, from `from` (its offset and
/// opacity as it was shown): its offset (y-up) and opacity. `up`: the new
/// one comes from below, so this one goes up.
pub fn leave_at(up: bool, from: (f64, f64), t: f64) -> (f64, f64) {
    let way = ease_in(t, ROLL_OUT);
    let to = if up { ROLL } else { -ROLL };
    (from.0 + to * way, from.1 * (1.0 - way))
}

/// How long a roll lasts.
pub fn roll_length() -> f64 {
    length_of(ROLL_SPRING, ROLL, 0.0, SETTLED_PT, ROLL_IN)
}

/// The knob `t` seconds into its way from one side to the other: how
/// far along it is (0 to 1, a little past) and its width and height
/// scales.
pub fn knob_at(t: f64) -> (f64, (f64, f64)) {
    let state = spring_at(Spring::SELECT, 0.0, 1.0, t);
    let speed = (state.velocity / top_speed(Spring::SELECT)).abs().min(1.0);
    let wide = STRETCH * speed;
    (state.value, (1.0 + wide, 1.0 - wide * FLATTEN))
}

/// How long the knob takes to land.
pub fn knob_length() -> f64 {
    length_of(Spring::SELECT, 0.0, 1.0, SETTLED, 0.0)
}

/// The fastest `spring` goes from 0 to 1, a way a second.
fn top_speed(spring: Spring) -> f64 {
    let mut state = SpringState::new(spring, 0.0, 1.0);
    let mut fastest = 0.0_f64;
    let mut t = 0.0;
    while t < LONGEST {
        state.step(STEP);
        fastest = fastest.max(state.velocity.abs());
        t += STEP;
    }
    fastest
}

/// Something growing out of its place `t` seconds in: its scale, how far
/// it still is toward its place (in points) and its opacity.
pub fn grow_at(t: f64) -> (f64, f64, f64) {
    let scale = spring_at(GROW, GROW_FROM, 1.0, t).value;
    let rise = spring_at(GROW, GROW_RISE, 0.0, t).value;
    (scale, rise, ease_in(t, GROW_IN))
}

/// How long a growing lasts.
pub fn grow_length() -> f64 {
    length_of(GROW, GROW_FROM, 1.0, SETTLED, GROW_IN)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::design::spring::response;

    #[test]
    fn a_roll_comes_from_the_way_the_figure_went_and_lands() {
        let (up, alpha) = roll_at(true, 0.0);
        assert!((up + ROLL).abs() < 1e-9 && alpha == 0.0);
        let (down, _) = roll_at(false, 0.0);
        assert!((down - ROLL).abs() < 1e-9);
        let end = roll_length();
        assert!(end > ROLL_IN && end < 0.6, "{end}");
        let (dy, alpha) = roll_at(true, end);
        assert!(dy.abs() < 0.05 && alpha == 1.0, "{dy} {alpha}");
    }

    #[test]
    fn the_old_figure_goes_the_other_way_from_where_it_is() {
        assert_eq!(leave_at(true, (0.0, 1.0), 0.0), (0.0, 1.0));
        let (dy, alpha) = leave_at(true, (0.0, 1.0), ROLL_OUT);
        assert!((dy - ROLL).abs() < 1e-9 && alpha == 0.0);
        let (dy, _) = leave_at(false, (0.0, 1.0), ROLL_OUT);
        assert!((dy + ROLL).abs() < 1e-9);
        // Cut short halfway in: on from there, never back to whole.
        let (dy, alpha) = leave_at(true, (-3.0, 0.5), 0.0);
        assert!(dy == -3.0 && alpha == 0.5);
        assert!(leave_at(true, (-3.0, 0.5), 0.03).1 < 0.5);
        // At any time, the two together never leave the place empty.
        for i in 0..=9 {
            let t = i as f64 * 0.01;
            let shown = roll_at(true, t).1 + leave_at(true, (0.0, 1.0), t).1;
            assert!(shown > 0.45, "{t}: {shown}");
        }
    }

    #[test]
    fn the_knob_stretches_with_its_speed_and_lands_round() {
        let (at, (sx, sy)) = knob_at(0.0);
        assert!(at == 0.0 && sx == 1.0 && sy == 1.0);
        let widest = (0..240)
            .map(|i| knob_at(i as f64 / 240.0).1.0)
            .fold(0.0, f64::max);
        assert!((widest - (1.0 + STRETCH)).abs() < 0.01, "{widest}");
        // A tick past its side, then round on it.
        let past = response(Spring::SELECT, 0.0, 1.0, 0.01).overshoot;
        assert!(past > 0.01 && past < 0.06, "{past}");
        let (at, (sx, sy)) = knob_at(knob_length());
        assert!((at - 1.0).abs() < 0.01 && (sx - 1.0).abs() < 0.01 && (sy - 1.0).abs() < 0.01);
    }

    #[test]
    fn what_grows_goes_a_little_past_its_size_and_settles() {
        let (scale, rise, alpha) = grow_at(0.0);
        assert!(scale == GROW_FROM && rise == GROW_RISE && alpha == 0.0);
        let peak = response(GROW, GROW_FROM, 1.0, 0.01).overshoot;
        assert!(peak > 0.005 && peak < 0.02, "{peak}");
        let (scale, rise, alpha) = grow_at(grow_length());
        assert!((scale - 1.0).abs() < 0.005 && rise.abs() < 0.05 && alpha == 1.0);
    }
}
