//! The egg that hatches on the welcome's first step, as poses over time,
//! pure: the egg settles, wobbles twice, cracks, wobbles once more, its
//! top flies off and its bottom drops away while the jelly hops out with
//! a squash and a stretch and a few bits of shell fly; then it blinks.
//! The view samples [`pose`] into keyframes (and the snapshots draw it at
//! any time); with Reduce Motion it shows the last pose at once.
//!
//! Units are the drawing's (`jelly::UNIT` wide), y up, each part about
//! its own anchor (the egg and the jelly at their feet).

use std::f64::consts::PI;

/// How long it all lasts, seconds.
pub const LENGTH: f64 = 2.7;
/// When the egg splits.
pub const SPLIT: f64 = 1.7;
/// How many bits of shell fly.
pub const BITS: usize = 8;

/// Where one part is, about its anchor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub dx: f64,
    pub dy: f64,
    /// Radians, counter-clockwise.
    pub turn: f64,
    pub sx: f64,
    pub sy: f64,
    pub alpha: f64,
}

impl Part {
    pub const STILL: Part = Part {
        dx: 0.0,
        dy: 0.0,
        turn: 0.0,
        sx: 1.0,
        sy: 1.0,
        alpha: 1.0,
    };
    pub const GONE: Part = Part {
        alpha: 0.0,
        ..Part::STILL
    };
}

/// Everything at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    /// The whole egg.
    pub egg: Part,
    /// How much of the crack is drawn, 0 to 1.
    pub crack: f64,
    /// The whole egg's alpha: 1 until it splits, then its halves take over.
    pub whole: f64,
    /// Its halves, about the egg (gone until it splits).
    pub top: Part,
    pub bottom: Part,
    pub jelly: Part,
    /// The eyes: 0 open, 1 closed.
    pub blink: f64,
    /// The bits of shell, from the crack's middle: offset and alpha.
    pub bits: [(f64, f64, f64); BITS],
}

/// 0 before `from`, 1 after `to`, straight between.
fn window(t: f64, from: f64, to: f64) -> f64 {
    ((t - from) / (to - from)).clamp(0.0, 1.0)
}

/// A spring's way from 0 to 1 after `t` seconds (0 before): `response`
/// its period, `damping` its damping fraction (under 1: it overshoots).
pub fn spring(t: f64, response: f64, damping: f64) -> f64 {
    if t <= 0.0 {
        return 0.0;
    }
    let omega = 2.0 * PI / response;
    let zeta = damping.clamp(0.01, 0.99);
    let wd = omega * (1.0 - zeta * zeta).sqrt();
    let decay = (-zeta * omega * t).exp();
    1.0 - decay * ((wd * t).cos() + zeta / (1.0 - zeta * zeta).sqrt() * (wd * t).sin())
}

/// A wobble between `from` and `to`: `amplitude` radians at first,
/// `rate` swings a second, dying away.
fn wobble(t: f64, from: f64, to: f64, amplitude: f64, rate: f64) -> f64 {
    if t < from || t > to {
        return 0.0;
    }
    let u = t - from;
    amplitude * (2.0 * PI * rate * u).sin() * (1.0 - u / (to - from))
}

/// The pose at `t` seconds (clamped to the motion's length).
pub fn pose(t: f64) -> Pose {
    let t = t.clamp(0.0, LENGTH);
    // In: from a little lower and smaller, settling.
    let settle = spring(t, 0.38, 0.6);
    let scale = 0.92 + 0.08 * settle;
    // A squash as it cracks.
    let squash = if (1.28..1.42).contains(&t) {
        0.05 * (PI * (t - 1.28) / 0.14).sin()
    } else {
        0.0
    };
    let egg = Part {
        dx: 0.0,
        dy: -14.0 * (1.0 - settle),
        turn: wobble(t, 0.45, 0.85, 0.07, 5.0)
            + wobble(t, 0.95, 1.3, 0.12, 6.0)
            + wobble(t, 1.42, 1.66, 0.09, 8.0),
        sx: scale * (1.0 + squash),
        sy: scale * (1.0 - squash),
        alpha: window(t, 0.0, 0.18),
    };
    let crack = window(t, 1.28, 1.42);
    let u = (t - SPLIT).max(0.0);
    let split = t >= SPLIT;
    let top = if split {
        Part {
            dx: 46.0 * u,
            dy: 230.0 * u - 300.0 * u * u,
            turn: -1.9 * u,
            alpha: 1.0 - window(t, 1.95, 2.3),
            ..Part::STILL
        }
    } else {
        Part::GONE
    };
    let bottom = if split {
        Part {
            dy: -10.0 * window(t, SPLIT + 0.02, 1.95),
            sx: 1.0 + 0.04 * window(t, SPLIT, 1.8),
            alpha: 1.0 - window(t, 1.85, 2.0),
            ..Part::STILL
        }
    } else {
        Part::GONE
    };
    // The jelly hops out: up and back down, growing, its height on a
    // bouncier spring than its width (the stretch, then the squash).
    let hop = (u / 0.42).min(1.0);
    let jelly = if split {
        Part {
            dx: 0.0,
            dy: 30.0 * (PI * hop).sin() - 12.0 * (1.0 - window(t, SPLIT, 1.8)),
            turn: 0.0,
            sx: 0.3 + 0.7 * spring(u, 0.5, 0.62),
            sy: 0.3 + 0.7 * spring(u, 0.42, 0.45),
            alpha: window(t, SPLIT, SPLIT + 0.06),
        }
    } else {
        Part::GONE
    };
    let blink = {
        let b = window(t, 2.38, 2.46) - window(t, 2.5, 2.6);
        b.clamp(0.0, 1.0)
    };
    let mut bits = [(0.0, 0.0, 0.0); BITS];
    if split {
        for (i, bit) in bits.iter_mut().enumerate() {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let spread = 0.25 + 0.16 * (i / 2) as f64;
            let speed = 150.0 + 26.0 * ((i * 7) % 5) as f64;
            let angle = PI / 2.0 + side * spread * 1.6;
            let (vx, vy) = (speed * angle.cos(), speed * angle.sin());
            let dx = vx * u;
            let dy = vy * u - 0.5 * 520.0 * u * u;
            let alpha = 1.0 - window(u, 0.35, 0.7);
            *bit = (dx, dy, alpha);
        }
    }
    Pose {
        egg,
        crack,
        whole: if split { 0.0 } else { 1.0 },
        top,
        bottom,
        jelly,
        blink,
        bits,
    }
}

/// Points of an outline, in order.
pub type Outline = Vec<(f64, f64)>;

/// The egg's outline, `w` by `h`, its middle at the origin, y up: an
/// ellipse a little narrower at the top. `count` points, counter-clockwise
/// from its right.
pub fn outline(w: f64, h: f64, count: usize) -> Vec<(f64, f64)> {
    (0..count)
        .map(|i| {
            let theta = 2.0 * PI * i as f64 / count as f64;
            let (s, c) = theta.sin_cos();
            let narrow = 1.0 - 0.13 * s;
            (w / 2.0 * c * narrow, h / 2.0 * s)
        })
        .collect()
}

/// The crack across the egg at height `at` (from its middle): a zigzag
/// of `teeth` from its left edge to its right, `depth` high.
pub fn crack(outline: &[(f64, f64)], at: f64, teeth: usize, depth: f64) -> Vec<(f64, f64)> {
    let (left, right) = crossings(outline, at);
    let teeth = teeth.max(1);
    (0..=teeth * 2)
        .map(|i| {
            let x = left + (right - left) * i as f64 / (teeth * 2) as f64;
            let y = match i {
                0 => at,
                i if i == teeth * 2 => at,
                i if i % 2 == 1 => at - depth / 2.0,
                _ => at + depth / 2.0,
            };
            (x, y)
        })
        .collect()
}

/// Where a line across at height `at` meets the outline: its left and
/// right x.
fn crossings(outline: &[(f64, f64)], at: f64) -> (f64, f64) {
    let mut xs = Vec::new();
    for (i, &(x1, y1)) in outline.iter().enumerate() {
        let (x2, y2) = outline[(i + 1) % outline.len()];
        if (y1 - at) * (y2 - at) <= 0.0 && (y1 - y2).abs() > f64::EPSILON {
            xs.push(x1 + (at - y1) / (y2 - y1) * (x2 - x1));
        }
    }
    let left = xs.iter().copied().fold(f64::INFINITY, f64::min);
    let right = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (left, right)
}

/// The egg's two halves along `crack` (left to right): the top one and
/// the bottom one, each a closed outline sharing the crack.
pub fn halves(outline: &[(f64, f64)], crack: &[(f64, f64)]) -> (Outline, Outline) {
    let at = crack.first().map_or(0.0, |p| p.1);
    // Each point by its angle from the right, counter-clockwise; under
    // the crack, the right side's few points just below it come after a
    // whole turn, so that they run from the left round the bottom to the
    // right.
    let angle = |p: &(f64, f64)| p.1.atan2(p.0).rem_euclid(2.0 * PI);
    let mut above: Vec<(f64, f64)> = outline.iter().copied().filter(|p| p.1 > at).collect();
    above.sort_by(|a, b| angle(a).total_cmp(&angle(b)));
    let unwound = |p: &(f64, f64)| {
        let a = angle(p);
        if a < PI / 2.0 { a + 2.0 * PI } else { a }
    };
    let mut under: Vec<(f64, f64)> = outline.iter().copied().filter(|p| p.1 <= at).collect();
    under.sort_by(|a, b| unwound(a).total_cmp(&unwound(b)));
    // Top: from the right over the top to the left, then the crack back
    // from the left to the right.
    let mut top = above;
    top.extend(crack.iter().copied());
    // Bottom: the crack from the left to the right, then from the right
    // round the bottom back to the left.
    let mut bottom: Vec<(f64, f64)> = crack.to_vec();
    bottom.extend(under.into_iter().rev());
    (top, bottom)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_starts_as_a_whole_egg_and_ends_with_the_jelly_alone() {
        let first = pose(0.0);
        assert_eq!(first.egg.alpha, 0.0);
        assert_eq!(first.jelly.alpha, 0.0);
        assert_eq!(first.crack, 0.0);
        let before = pose(SPLIT - 0.01);
        assert_eq!(before.crack, 1.0, "cracked before it splits");
        assert_eq!(
            (before.whole, before.top.alpha),
            (1.0, 0.0),
            "whole until it splits"
        );
        assert_eq!(pose(SPLIT).whole, 0.0);
        assert_eq!(before.jelly.alpha, 0.0);
        let last = pose(LENGTH);
        assert_eq!(last.top.alpha, 0.0);
        assert_eq!(last.bottom.alpha, 0.0);
        assert!(last.bits.iter().all(|bit| bit.2 == 0.0));
        assert_eq!(last.jelly.alpha, 1.0);
        assert_eq!(last.blink, 0.0, "its eyes open at the end");
        // Settled at its size, on its feet.
        assert!((last.jelly.sx - 1.0).abs() < 0.03, "{:?}", last.jelly);
        assert!((last.jelly.sy - 1.0).abs() < 0.03, "{:?}", last.jelly);
        assert!(last.jelly.dy.abs() < 0.5, "{:?}", last.jelly);
        assert_eq!(pose(LENGTH + 5.0), last, "it holds its last pose");
    }

    #[test]
    fn the_jelly_stretches_as_it_hops_out_and_the_top_flies_off() {
        let mid = pose(SPLIT + 0.2);
        assert!(mid.jelly.dy > 10.0, "{:?}", mid.jelly);
        assert!(
            mid.jelly.sy > mid.jelly.sx,
            "taller than wide on its way up"
        );
        assert!(mid.top.dy > 20.0 && mid.top.turn < 0.0, "{:?}", mid.top);
        assert!(mid.bits.iter().all(|bit| bit.2 > 0.0));
        // The egg wobbles before it cracks, and only then.
        assert!(pose(0.6).egg.turn.abs() > 0.01);
        assert_eq!(pose(0.2).egg.turn, 0.0);
        // It blinks once, after the hop.
        assert!(pose(2.48).blink > 0.9);
    }

    #[test]
    fn a_spring_overshoots_and_settles() {
        assert_eq!(spring(0.0, 0.4, 0.5), 0.0);
        let peak = (1..200)
            .map(|i| spring(i as f64 / 200.0, 0.4, 0.4))
            .fold(0.0, f64::max);
        assert!(peak > 1.05, "{peak}");
        assert!((spring(3.0, 0.4, 0.5) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn the_halves_share_the_crack_and_cover_the_egg() {
        let egg = outline(68.0, 88.0, 64);
        let line = crack(&egg, 6.0, 4, 8.0);
        assert_eq!(line.len(), 9);
        let (left, right) = (line[0], line[line.len() - 1]);
        assert!(left.0 < -30.0 && right.0 > 30.0, "{left:?} {right:?}");
        let (top, bottom) = halves(&egg, &line);
        assert!(top.iter().all(|p| p.1 >= 6.0 - 4.0 - 1e-9));
        assert!(bottom.iter().all(|p| p.1 <= 6.0 + 4.0 + 1e-9));
        assert_eq!(top.len() + bottom.len(), egg.len() + 2 * line.len());
        // The top reaches the egg's top, the bottom its bottom.
        let highest = top.iter().map(|p| p.1).fold(f64::MIN, f64::max);
        let lowest = bottom.iter().map(|p| p.1).fold(f64::MAX, f64::min);
        assert!((highest - 44.0).abs() < 0.5 && (lowest + 44.0).abs() < 0.5);
    }
}
