//! A switch card turning on and off, pure: what each part of the card does
//! `t` seconds in, stepped on the design's springs, so the snapshots and
//! the app's keyframes (sampled at [`FRAME_RATE`]) show the same motion.
//!
//! Turning on: the `chosen` fill spreads as a solid circle from where the
//! card was clicked until it covers it, the card springs back from its
//! press past its size (taller, a little narrower, as a jelly does) and
//! settles, and the dot before the title pops in once the fill reaches it.
//! Turning off is calmer: the fill draws back into the click on a damped
//! spring, fading as it gets small, and the card only comes back from its
//! press. The texts that change come in with a little lift (from below
//! turning on, from above turning off). The shadow passes to its new
//! color while the fill covers from a third to most of the card.

use crate::ui::design::spring::{Spring, SpringState};

/// The keyframes' rate.
pub const FRAME_RATE: f64 = 60.0;
/// A pressed card's size, as a fraction of its own: smaller on both axes,
/// so its texts keep their shape and it stays inside its place.
pub const PRESSED: f64 = 0.97;
/// How far a changed text comes from, in points.
pub const LIFT: f64 = 8.0;
const LIFT_OFF: f64 = -5.0;
/// How long a changed text takes to show.
const INK_IN: f64 = 0.14;
/// When the dot starts to pop, after the fill set off.
const DOT_DELAY: f64 = 0.07;
/// The longest motion, in frames.
const MAX_FRAMES: usize = 120;
/// Turning off, the fill fades out under this much of the card.
const FADE_UNDER: f64 = 0.4;
/// The shadow passes to its new color while the turn goes from the first
/// to the second share of the card covered (or uncovered).
const CAST_FROM: f64 = 0.3;
const CAST_TO: f64 = 0.8;

/// The fill spreading: quick, hardly past the card.
const SPREAD: Spring = Spring::new(0.44, 0.82);
/// The fill drawing back: no overshoot.
const DRAW_BACK: Spring = Spring::new(0.42, 1.0);
/// The card's pop out of its press when it turns on.
const POP: Spring = Spring::new(0.42, 0.32);
/// The upward push the pop starts with, in heights a second.
const POP_KICK: f64 = 1.6;
/// The card coming back from its press when it turns off.
const SETTLE: Spring = Spring::PRESS;
/// The dot popping in.
const DOT: Spring = Spring::new(0.34, 0.4);
/// A changed text settling into place.
const TEXT: Spring = Spring::SETTLE;

/// The card at one instant of a turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// The fill's circle, as a fraction of the radius that covers the card.
    pub flood: f64,
    /// The card's width and height scales.
    pub scale: (f64, f64),
    /// The `on` dot's scale.
    pub dot: f64,
    /// The fill's opacity.
    pub alpha: f64,
}

impl Frame {
    /// A card at rest, on or off.
    pub fn rest(on: bool) -> Frame {
        Frame {
            flood: if on { 1.0 } else { 0.0 },
            scale: (1.0, 1.0),
            dot: 1.0,
            alpha: 1.0,
        }
    }
}

/// A changed text at one instant: its offset (y-up) and its opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink {
    pub dy: f64,
    pub alpha: f64,
}

/// Where a turn starts from: the fill and the card's height as shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub on: bool,
    pub flood: f64,
    pub height: f64,
}

impl Turn {
    /// A turn from rest after a press (a click, Space or Return).
    pub fn pressed(on: bool) -> Turn {
        Turn {
            on,
            flood: if on { 0.0 } else { 1.0 },
            height: PRESSED,
        }
    }

    /// The card `t` seconds in.
    pub fn at(self, t: f64) -> Frame {
        let mut steps = Steps::new(self);
        steps.advance(t.max(0.0));
        steps.frame()
    }

    /// Every frame from the start until it is all at rest, the last one
    /// exactly at rest.
    pub fn frames(self) -> Vec<Frame> {
        let mut steps = Steps::new(self);
        let mut frames = vec![steps.frame()];
        while !steps.settled() && frames.len() < MAX_FRAMES {
            steps.advance(1.0 / FRAME_RATE);
            frames.push(steps.frame());
        }
        frames.push(Frame::rest(self.on));
        frames
    }
}

/// The card's width and height scales for its `height` one: under its
/// size the same on both axes (a press), past it narrower as it is taller
/// (a jelly keeping about its volume).
pub fn scales(height: f64) -> (f64, f64) {
    if height <= 1.0 {
        (height, height)
    } else {
        (1.0 - (height - 1.0) * 0.6, height)
    }
}

/// How far the shadow has gone from its old color to its new one, with
/// the fill at `flood` (0 to 1).
pub fn cast_mix(on: bool, flood: f64) -> f64 {
    let done = if on { flood } else { 1.0 - flood };
    ((done - CAST_FROM) / (CAST_TO - CAST_FROM)).clamp(0.0, 1.0)
}

/// When, as fractions of `frames`, the shadow starts and ends passing to
/// its new color.
pub fn cast_span(on: bool, frames: &[Frame]) -> (f64, f64) {
    let last = frames.len().saturating_sub(1).max(1) as f64;
    let at = |reached: &dyn Fn(f64) -> bool| {
        let i = frames
            .iter()
            .position(|frame| reached(cast_mix(on, frame.flood)))
            .unwrap_or(frames.len().saturating_sub(1));
        i as f64 / last
    };
    let start = at(&|mix| mix > 0.0);
    let end = at(&|mix| mix >= 1.0);
    (start.min(end), end)
}

/// The springs of a turn, stepped together.
struct Steps {
    on: bool,
    t: f64,
    /// Where the fill started.
    from: f64,
    flood: SpringState,
    height: SpringState,
    dot: SpringState,
}

impl Steps {
    fn new(turn: Turn) -> Steps {
        let target = if turn.on { 1.0 } else { 0.0 };
        let spread = if turn.on { SPREAD } else { DRAW_BACK };
        let mut height = SpringState::new(if turn.on { POP } else { SETTLE }, turn.height, 1.0);
        if turn.on {
            height.velocity = POP_KICK;
        }
        Steps {
            on: turn.on,
            t: 0.0,
            from: turn.flood,
            flood: SpringState::new(spread, turn.flood, target),
            height,
            dot: SpringState::new(DOT, if turn.on { 0.0 } else { 1.0 }, 1.0),
        }
    }

    fn advance(&mut self, seconds: f64) {
        let end = self.t + seconds;
        self.flood.advance(seconds);
        self.height.advance(seconds);
        // The dot waits for the fill.
        let waited = (end - DOT_DELAY.max(self.t)).clamp(0.0, seconds);
        if self.on {
            self.dot.advance(waited);
        }
        self.t = end;
    }

    fn frame(&self) -> Frame {
        let flood = self.flood.value.max(0.0);
        // Turning off, it fades as it gets small, from where it started.
        let under = FADE_UNDER.min(self.from);
        let alpha = if self.on || under <= 0.0 {
            1.0
        } else {
            (flood / under).clamp(0.0, 1.0).powi(2)
        };
        Frame {
            flood,
            scale: scales(self.height.value),
            dot: self.dot.value.max(0.0),
            alpha,
        }
    }

    fn settled(&self) -> bool {
        self.flood.is_settled(0.002) && self.height.is_settled(0.0015) && self.dot.is_settled(0.002)
    }
}

/// A text changed by a turn `t` seconds after it changed.
pub fn ink_at(on: bool, t: f64) -> Ink {
    let mut dy = SpringState::new(TEXT, if on { -LIFT } else { -LIFT_OFF }, 0.0);
    dy.advance(t.max(0.0));
    Ink {
        dy: dy.value,
        alpha: (t / INK_IN).clamp(0.0, 1.0),
    }
}

/// The changed text's frames, from the change until it is in place.
pub fn ink_frames(on: bool) -> Vec<Ink> {
    let mut dy = SpringState::new(TEXT, if on { -LIFT } else { -LIFT_OFF }, 0.0);
    let mut frames = Vec::new();
    let mut t = 0.0;
    loop {
        frames.push(Ink {
            dy: dy.value,
            alpha: (t / INK_IN).clamp(0.0, 1.0),
        });
        if (dy.is_settled(0.05) && t >= INK_IN) || frames.len() >= MAX_FRAMES {
            break;
        }
        dy.advance(1.0 / FRAME_RATE);
        t += 1.0 / FRAME_RATE;
    }
    frames.push(Ink {
        dy: 0.0,
        alpha: 1.0,
    });
    frames
}

/// The radius that covers a card of `size` from `origin` (both in
/// points): the distance to its farthest corner.
pub fn reach(size: (f64, f64), origin: (f64, f64)) -> f64 {
    let (w, h) = size;
    let (x, y) = origin;
    let dx = x.max(w - x);
    let dy = y.max(h - y);
    (dx * dx + dy * dy).sqrt().ceil() + 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first_time(frames: &[Frame], reached: impl Fn(&Frame) -> bool) -> f64 {
        let i = frames.iter().position(reached).expect("it gets there");
        i as f64 / FRAME_RATE
    }

    #[test]
    fn turning_on_the_fill_covers_the_card_in_about_a_quarter_second() {
        let frames = Turn::pressed(true).frames();
        assert_eq!(frames[0].flood, 0.0);
        let covered = first_time(&frames, |f| f.flood >= 0.98);
        assert!((0.15..0.35).contains(&covered), "{covered}");
        // It hardly goes past the card, and never back under it once there.
        let peak = frames.iter().map(|f| f.flood).fold(0.0, f64::max);
        assert!(peak < 1.04, "{peak}");
        assert_eq!(*frames.last().unwrap(), Frame::rest(true));
        // All over within a second.
        assert!(frames.len() as f64 / FRAME_RATE < 1.1, "{}", frames.len());
    }

    #[test]
    fn turning_on_the_card_pops_past_its_size_then_settles() {
        let frames = Turn::pressed(true).frames();
        assert_eq!(frames[0].scale.1, PRESSED);
        let tallest = frames.iter().map(|f| f.scale.1).fold(0.0, f64::max);
        assert!((1.03..1.08).contains(&tallest), "{tallest}");
        // Narrower as it is taller: the width moves the other way.
        let at_peak = frames.iter().find(|f| f.scale.1 == tallest).unwrap();
        assert!(at_peak.scale.0 < 1.0);
        // Never wider than the card.
        assert!(frames.iter().all(|f| f.scale.0 <= 1.0));
    }

    #[test]
    fn a_pressed_card_keeps_its_shape_inside_its_place() {
        assert_eq!(scales(PRESSED), (PRESSED, PRESSED));
        const { assert!(PRESSED < 1.0) };
        assert_eq!(Turn::pressed(true).at(0.0).scale, (PRESSED, PRESSED));
    }

    #[test]
    fn the_dot_pops_in_after_the_fill_set_off() {
        let on = Turn::pressed(true);
        assert_eq!(on.at(DOT_DELAY / 2.0).dot, 0.0);
        let frames = on.frames();
        let biggest = frames.iter().map(|f| f.dot).fold(0.0, f64::max);
        assert!((1.15..1.4).contains(&biggest), "{biggest}");
    }

    #[test]
    fn turning_off_is_calmer() {
        let frames = Turn::pressed(false).frames();
        assert_eq!(frames[0].flood, 1.0);
        // The fill draws back without going past nothing.
        assert!(frames.iter().all(|f| f.flood >= 0.0 && f.flood <= 1.0));
        let gone = first_time(&frames, |f| f.flood <= 0.02);
        assert!((0.2..0.6).contains(&gone), "{gone}");
        // It fades as it gets small, never a blot at the end.
        assert_eq!(frames[0].alpha, 1.0);
        assert!(
            frames
                .iter()
                .all(|f| f.flood > FADE_UNDER || f.alpha < 1.0 || f.flood == 0.0)
        );
        let small = frames.iter().find(|f| f.flood < 0.15).unwrap();
        assert!(small.alpha < 0.15, "{}", small.alpha);
        // The card barely goes past its size, and the dot does not move.
        let tallest = frames.iter().map(|f| f.scale.1).fold(0.0, f64::max);
        assert!(tallest < 1.01, "{tallest}");
        assert!(frames.iter().all(|f| f.dot == 1.0));
        assert_eq!(*frames.last().unwrap(), Frame::rest(false));
    }

    #[test]
    fn turning_on_the_fill_is_solid() {
        assert!(Turn::pressed(true).frames().iter().all(|f| f.alpha == 1.0));
    }

    #[test]
    fn a_turn_back_from_a_small_fill_fades_from_whole() {
        let back = Turn {
            on: false,
            flood: 0.1,
            height: 1.0,
        };
        assert_eq!(back.at(0.0).alpha, 1.0);
        assert!(back.at(0.1).alpha < 1.0);
    }

    #[test]
    fn the_shadow_changes_color_as_the_fill_covers_the_card() {
        assert_eq!(cast_mix(true, 0.0), 0.0);
        assert_eq!(cast_mix(true, 1.0), 1.0);
        assert_eq!(cast_mix(false, 1.0), 0.0);
        assert_eq!(cast_mix(false, 0.0), 1.0);
        assert!((cast_mix(true, 0.55) - 0.5).abs() < 1e-9);
        for on in [true, false] {
            let frames = Turn::pressed(on).frames();
            let (start, end) = cast_span(on, &frames);
            // Not at once, and done before the turn ends.
            assert!(
                start > 0.0 && start < end && end < 1.0,
                "{on} {start} {end}"
            );
        }
    }

    #[test]
    fn a_turn_back_halfway_starts_where_the_fill_is() {
        let back = Turn {
            on: false,
            flood: 0.6,
            height: 1.0,
        };
        assert_eq!(back.at(0.0).flood, 0.6);
        assert!(back.at(0.05).flood < 0.6);
    }

    #[test]
    fn the_frames_match_the_instants() {
        let on = Turn::pressed(true);
        let frames = on.frames();
        for i in [3, 7, 15] {
            let at = on.at(i as f64 / FRAME_RATE);
            assert!((frames[i].flood - at.flood).abs() < 1e-3, "{i}");
            assert!((frames[i].scale.1 - at.scale.1).abs() < 1e-3, "{i}");
            assert!((frames[i].dot - at.dot).abs() < 1e-3, "{i}");
        }
    }

    #[test]
    fn a_changed_text_lifts_into_place() {
        let on = ink_frames(true);
        assert_eq!(
            on[0],
            Ink {
                dy: -LIFT,
                alpha: 0.0
            }
        );
        assert_eq!(
            *on.last().unwrap(),
            Ink {
                dy: 0.0,
                alpha: 1.0
            }
        );
        assert!(ink_at(true, 0.1).dy > -LIFT && ink_at(true, 0.1).dy < 0.0);
        assert_eq!(ink_at(true, 0.5).alpha, 1.0);
        // Turning off it comes down from above.
        assert!(ink_at(false, 0.0).dy > 0.0);
        assert!(on.len() < 60, "{}", on.len());
    }

    #[test]
    fn the_fill_reaches_the_farthest_corner() {
        assert_eq!(reach((30.0, 40.0), (0.0, 0.0)), 51.0);
        assert_eq!(reach((30.0, 40.0), (30.0, 40.0)), 51.0);
        // From the middle, half the diagonal.
        assert_eq!(reach((60.0, 80.0), (30.0, 40.0)), 51.0);
    }
}
