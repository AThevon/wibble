//! The window stretching out of the creature and going back into it
//! (docs/design.md): where the case goes on
//! screen, kept on it whatever edge the creature is near; the two springs,
//! across and up, sampled into keyframes about the creature's head; and
//! the panel, big enough for the case's shadow and its overshoot.

use objc2_core_foundation::CGFloat;
use objc2_foundation::{NSPoint, NSRect, NSSize};
use objc2_quartz_core::CATransform3D;

use crate::ui::design::habitat::Emergence;
use crate::ui::design::spring::{self, SpringState};

/// Room around the case for its shadow: sides, top, bottom.
const SHADOW_SIDES: f64 = 28.0;
const SHADOW_TOP: f64 = 24.0;
const SHADOW_BOTTOM: f64 = 64.0;
/// Keyframes per second.
pub const FRAME_RATE: f64 = 60.0;
/// Within this of its size, the window counts as open.
const SETTLED: f64 = 0.002;

/// Where the window goes for a creature whose head is at `anchor`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// The panel, on screen.
    pub panel: NSRect,
    /// The case, in the panel (y up).
    pub case: NSRect,
    /// The creature's head, in the panel (y up): what the case scales about.
    pub anchor: NSPoint,
}

/// The case `size` big above `anchor` (the creature's head, on screen),
/// `gap` above it, centered on it, kept inside `visible` (the screen's
/// visible frame); the panel holds the case's shadow and its overshoot.
pub fn place(size: NSSize, anchor: NSPoint, visible: NSRect, emergence: &Emergence) -> Placement {
    let (vx, vy) = (visible.origin.x, visible.origin.y);
    let (vw, vh) = (visible.size.width, visible.size.height);
    let x = (anchor.x - size.width / 2.0)
        .min(vx + vw - size.width)
        .max(vx);
    let y = (anchor.y + emergence.gap)
        .min(vy + vh - size.height)
        .max(vy);
    let case = NSRect::new(NSPoint::new(x.round(), y.round()), size);
    around(case, anchor, emergence)
}

/// What a case beside the creature keeps clear of its body: the
/// emergence's gap, a medium space at least.
pub fn side_gap(gap: f64) -> f64 {
    gap.max(crate::ui::design::space::M)
}

/// The case `size` big beside `body` (the creature on screen): on its
/// left or its right, `gap` from it, its middle at the head's height
/// (`anchor`), kept inside `visible`; it comes out of the creature's side
/// at the head's height.
pub fn place_beside(
    size: NSSize,
    anchor: NSPoint,
    body: NSRect,
    visible: NSRect,
    emergence: &Emergence,
    left: bool,
) -> Placement {
    let (vx, vy) = (visible.origin.x, visible.origin.y);
    let (vw, vh) = (visible.size.width, visible.size.height);
    let side = if left {
        body.origin.x
    } else {
        body.origin.x + body.size.width
    };
    let gap = side_gap(emergence.gap);
    let x = if left {
        side - gap - size.width
    } else {
        side + gap
    };
    let x = x.min(vx + vw - size.width).max(vx);
    let y = (anchor.y - size.height / 2.0)
        .min(vy + vh - size.height)
        .max(vy);
    let case = NSRect::new(NSPoint::new(x.round(), y.round()), size);
    around(case, NSPoint::new(side, anchor.y), emergence)
}

/// The panel around `case`, holding its shadow and its overshoot as it
/// scales about `anchor`.
fn around(case: NSRect, anchor: NSPoint, emergence: &Emergence) -> Placement {
    let size = case.size;
    // The case at its widest and tallest, about the anchor, and as it
    // leans on its way.
    let (over_x, over_y) = overshoot(emergence);
    let mut grown = scaled(case, anchor, (1.0 + over_x, 1.0 + over_y));
    if emergence.tilt != 0.0 {
        for scale in opening(emergence) {
            grown = union(grown, leaning(case, anchor, scale, lean(emergence, scale)));
        }
    }
    let left = case.origin.x.min(grown.origin.x) - SHADOW_SIDES;
    let bottom = case.origin.y.min(grown.origin.y) - SHADOW_BOTTOM;
    let right = (case.origin.x + size.width).max(grown.origin.x + grown.size.width) + SHADOW_SIDES;
    let top = (case.origin.y + size.height).max(grown.origin.y + grown.size.height) + SHADOW_TOP;
    let panel = NSRect::new(
        NSPoint::new(left.floor(), bottom.floor()),
        NSSize::new((right - left).ceil(), (top - bottom).ceil()),
    );
    Placement {
        panel,
        case: NSRect::new(
            NSPoint::new(
                case.origin.x - panel.origin.x,
                case.origin.y - panel.origin.y,
            ),
            size,
        ),
        anchor: NSPoint::new(anchor.x - panel.origin.x, anchor.y - panel.origin.y),
    }
}

/// How far past its size each spring takes the window, a little more.
fn overshoot(emergence: &Emergence) -> (f64, f64) {
    let x = spring::response(emergence.x, emergence.from.0, 1.0, 0.01).overshoot;
    let y = spring::response(emergence.y, emergence.from.1, 1.0, 0.01).overshoot;
    (x + 0.01, y + 0.01)
}

/// The bounds of `rect` scaled by `scale` and turned `turn` radians
/// (counter-clockwise) about `anchor`.
pub fn leaning(rect: NSRect, anchor: NSPoint, scale: (f64, f64), turn: f64) -> NSRect {
    let small = scaled(rect, anchor, scale);
    let (sin, cos) = turn.sin_cos();
    let (x0, y0) = (small.origin.x, small.origin.y);
    let (x1, y1) = (x0 + small.size.width, y0 + small.size.height);
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| {
        let (dx, dy) = (x - anchor.x, y - anchor.y);
        (
            anchor.x + dx * cos - dy * sin,
            anchor.y + dx * sin + dy * cos,
        )
    });
    let left = corners.iter().map(|c| c.0).fold(f64::INFINITY, f64::min);
    let right = corners
        .iter()
        .map(|c| c.0)
        .fold(f64::NEG_INFINITY, f64::max);
    let bottom = corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
    let top = corners
        .iter()
        .map(|c| c.1)
        .fold(f64::NEG_INFINITY, f64::max);
    NSRect::new(
        NSPoint::new(left, bottom),
        NSSize::new(right - left, top - bottom),
    )
}

fn union(a: NSRect, b: NSRect) -> NSRect {
    let left = a.origin.x.min(b.origin.x);
    let bottom = a.origin.y.min(b.origin.y);
    let right = (a.origin.x + a.size.width).max(b.origin.x + b.size.width);
    let top = (a.origin.y + a.size.height).max(b.origin.y + b.size.height);
    NSRect::new(
        NSPoint::new(left, bottom),
        NSSize::new(right - left, top - bottom),
    )
}

/// `rect` scaled by `scale` about `anchor`.
pub fn scaled(rect: NSRect, anchor: NSPoint, (sx, sy): (f64, f64)) -> NSRect {
    NSRect::new(
        NSPoint::new(
            anchor.x + sx * (rect.origin.x - anchor.x),
            anchor.y + sy * (rect.origin.y - anchor.y),
        ),
        NSSize::new(rect.size.width * sx, rect.size.height * sy),
    )
}

/// How long the width and the height each wait at their start: a lag
/// above zero holds the height, below zero the width.
fn waits(emergence: &Emergence) -> (f64, f64) {
    (emergence.lag.min(0.0).abs(), emergence.lag.max(0.0))
}

/// The width and height scales `t` seconds into the opening (the one
/// waiting the emergence's lag).
pub fn opening_at(emergence: &Emergence, t: f64) -> (f64, f64) {
    let mut x = SpringState::new(emergence.x, emergence.from.0, 1.0);
    let mut y = SpringState::new(emergence.y, emergence.from.1, 1.0);
    let (wait_x, wait_y) = waits(emergence);
    if t > wait_x {
        x.advance(t - wait_x);
    }
    if t > wait_y {
        y.advance(t - wait_y);
    }
    (x.value, y.value)
}

/// The opening's scales, [`FRAME_RATE`] a second, until it rests at 1.
pub fn opening(emergence: &Emergence) -> Vec<(f64, f64)> {
    let mut x = SpringState::new(emergence.x, emergence.from.0, 1.0);
    let mut y = SpringState::new(emergence.y, emergence.from.1, 1.0);
    let mut frames = vec![(x.value, y.value)];
    let mut t = 0.0;
    let (wait_x, wait_y) = waits(emergence);
    while !(x.is_settled(SETTLED) && y.is_settled(SETTLED)) && frames.len() < 120 {
        t += 1.0 / FRAME_RATE;
        if t > wait_x + 1e-9 {
            x.advance(1.0 / FRAME_RATE);
        }
        if t > wait_y + 1e-9 {
            y.advance(1.0 / FRAME_RATE);
        }
        frames.push((x.value, y.value));
    }
    frames.push((1.0, 1.0));
    frames
}

/// The closing's scales: the same springs pulling back, until both have
/// reached the habitat's closed scale, where the window goes.
pub fn closing(emergence: &Emergence) -> Vec<(f64, f64)> {
    let closed = emergence.closed_scale;
    let mut x = SpringState::new(emergence.x, 1.0, closed);
    let mut y = SpringState::new(emergence.y, 1.0, closed);
    let mut frames = vec![(1.0, 1.0)];
    let (mut x_in, mut y_in) = (false, false);
    while !(x_in && y_in) && frames.len() < 120 {
        x.advance(1.0 / FRAME_RATE);
        y.advance(1.0 / FRAME_RATE);
        x_in |= x.value <= closed;
        y_in |= y.value <= closed;
        // A spring already in stays there: it does not bounce back out.
        let sx = if x_in { closed } else { x.value };
        let sy = if y_in { closed } else { y.value };
        frames.push((sx, sy));
    }
    frames
}

/// How far the window leans at `scale` on its way out (or back in), in
/// radians counter-clockwise: the emergence's tilt at its start,
/// straightening as its height comes out (its width, as a leaf unfurls),
/// a touch the other way while it overshoots.
pub fn lean(emergence: &Emergence, (sx, sy): (f64, f64)) -> f64 {
    if emergence.tilt == 0.0 {
        return 0.0;
    }
    let (start, s) = if emergence.unfurl {
        (emergence.from.0, sx)
    } else {
        (emergence.from.1, sy)
    };
    let from = start.min(emergence.closed_scale);
    let out = ((s - from) / (1.0 - from)).min(1.5);
    // Clockwise on screen is negative in a y-up layer.
    -emergence.tilt.to_radians() * (1.0 - out)
}

/// The transform of a layer of the window `scale` on its way out of
/// `anchor` (scaled and leaning as `emergence` says), for a layer whose
/// own anchor point sits at `pivot`.
pub fn emerging(
    emergence: &Emergence,
    scale: (f64, f64),
    anchor: NSPoint,
    pivot: NSPoint,
) -> CATransform3D {
    turned(scale, lean(emergence, scale), anchor, pivot)
}

/// The layer transform drawing a layer scaled by `scale` about `anchor`
/// (both in its superlayer's points), for a layer whose own anchor point
/// sits at `pivot`: Core Animation scales about the pivot, the
/// translation moves that to the anchor.
pub fn transform(scale: (f64, f64), anchor: NSPoint, pivot: NSPoint) -> CATransform3D {
    turned(scale, 0.0, anchor, pivot)
}

/// [`transform`], the layer also turned by `turn` radians
/// (counter-clockwise) about `anchor`.
pub fn turned((sx, sy): (f64, f64), turn: f64, anchor: NSPoint, pivot: NSPoint) -> CATransform3D {
    let (sin, cos) = turn.sin_cos();
    // Scaled, then turned: a point p is drawn at pivot + M (p - pivot) + t,
    // and the anchor stays where it is: t = d - M d, d = anchor - pivot.
    let (m11, m12, m21, m22) = (sx * cos, sx * sin, -sy * sin, sy * cos);
    let (dx, dy) = (anchor.x - pivot.x, anchor.y - pivot.y);
    let tx = dx - (dx * m11 + dy * m21);
    let ty = dy - (dx * m12 + dy * m22);
    let (m11, m12, m21, m22) = (
        m11 as CGFloat,
        m12 as CGFloat,
        m21 as CGFloat,
        m22 as CGFloat,
    );
    let (tx, ty) = (tx as CGFloat, ty as CGFloat);
    CATransform3D {
        m11,
        m12,
        m13: 0.0,
        m14: 0.0,
        m21,
        m22,
        m23: 0.0,
        m24: 0.0,
        m31: 0.0,
        m32: 0.0,
        m33: 1.0,
        m34: 0.0,
        m41: tx,
        m42: ty,
        m43: 0.0,
        m44: 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::design::habitat;

    fn screen() -> NSRect {
        NSRect::new(NSPoint::new(0.0, 40.0), NSSize::new(1440.0, 820.0))
    }

    fn emergence() -> Emergence {
        habitat::current().emergence
    }

    fn contains(outer: NSRect, inner: NSRect) -> bool {
        inner.origin.x >= outer.origin.x - 1e-9
            && inner.origin.y >= outer.origin.y - 1e-9
            && inner.origin.x + inner.size.width <= outer.origin.x + outer.size.width + 1e-9
            && inner.origin.y + inner.size.height <= outer.origin.y + outer.size.height + 1e-9
    }

    fn on_screen(p: &Placement) -> NSRect {
        NSRect::new(
            NSPoint::new(
                p.panel.origin.x + p.case.origin.x,
                p.panel.origin.y + p.case.origin.y,
            ),
            p.case.size,
        )
    }

    #[test]
    fn a_stone_window_cracks_open_across_before_it_lifts_without_a_bounce() {
        let e = habitat::CAILLOU.emergence;
        // While the width opens, the height waits.
        let (x, y) = opening_at(&e, e.lag * 0.9);
        assert!(x > e.from.0 + 0.1, "{x}");
        assert_eq!(y, e.from.1);
        // Across, it never goes past its size; up, a small give.
        let frames = opening(&e);
        let widest = frames.iter().map(|f| f.0).fold(0.0, f64::max);
        let tallest = frames.iter().map(|f| f.1).fold(0.0, f64::max);
        assert!(widest <= 1.0 + 1e-3, "{widest}");
        assert!(tallest > 1.0 && tallest < 1.05, "{tallest}");
        assert_eq!(*frames.last().unwrap(), (1.0, 1.0));
        // The jelly's height does not wait.
        let jelly = habitat::JELLY.emergence;
        assert!(opening_at(&jelly, 0.02).1 > jelly.from.1);
    }

    #[test]
    fn a_cubs_window_crouches_then_pounces_its_height_first_with_a_bounce() {
        let e = habitat::TIGGY.emergence;
        // While the height leaps, the width waits.
        let (x, y) = opening_at(&e, -e.lag * 0.9);
        assert_eq!(x, e.from.0);
        assert!(y > e.from.1 + 0.1, "{y}");
        // Both bounce past their size, then rest.
        let frames = opening(&e);
        let widest = frames.iter().map(|f| f.0).fold(0.0, f64::max);
        let tallest = frames.iter().map(|f| f.1).fold(0.0, f64::max);
        assert!(widest > 1.02 && widest < 1.15, "{widest}");
        assert!(tallest > 1.05 && tallest < 1.25, "{tallest}");
        assert_eq!(*frames.last().unwrap(), (1.0, 1.0));
    }

    #[test]
    fn a_melows_window_rises_like_a_lazy_wave_leaning_then_straight() {
        let e = habitat::MELOW.emergence;
        let frames = opening(&e);
        // Wide and low at first, leaning its tilt.
        assert_eq!(frames[0], e.from);
        let start = lean(&e, frames[0]);
        assert!((start + e.tilt.to_radians()).abs() < 1e-9, "{start}");
        // It straightens as it rises, upright once open, and hardly
        // overshoots either way.
        let leans: Vec<f64> = frames.iter().map(|f| lean(&e, *f)).collect();
        assert!(
            leans[..leans.len() / 3]
                .windows(2)
                .all(|w| w[1] >= w[0] - 1e-12)
        );
        assert_eq!(*leans.last().unwrap(), 0.0);
        assert!(
            leans.iter().all(|l| *l <= 0.3_f64.to_radians()),
            "{leans:?}"
        );
        let tallest = frames.iter().map(|f| f.1).fold(0.0, f64::max);
        assert!(tallest < 1.04, "{tallest}");
        // Unhurried, yet open in about a second.
        let seconds = frames.len() as f64 / FRAME_RATE;
        assert!(seconds > 0.5 && seconds < 1.3, "{seconds}");
        // The upright habitats never lean.
        for other in [&habitat::JELLY, &habitat::CAILLOU, &habitat::TIGGY] {
            assert_eq!(lean(&other.emergence, other.emergence.from), 0.0);
        }
    }

    #[test]
    fn a_sprigs_window_unfurls_like_a_leaf_straightening_as_it_widens() {
        let e = habitat::SPRIG.emergence;
        let frames = opening(&e);
        assert_eq!(frames[0], e.from);
        let start = lean(&e, frames[0]);
        assert!((start + e.tilt.to_radians()).abs() < 1e-9, "{start}");
        // The height rises first while the width waits.
        let early = opening_at(&e, 0.05);
        assert!(
            early.1 > e.from.1 + 0.05 && early.0 == e.from.0,
            "{early:?}"
        );
        // The lean follows the width: still leaning while the height is
        // nearly out, upright once open.
        let (i, _) = frames
            .iter()
            .enumerate()
            .find(|(_, f)| f.1 > 0.9)
            .expect("its height comes out");
        assert!(lean(&e, frames[i]).abs() > 0.3 * e.tilt.to_radians().abs());
        assert_eq!(lean(&e, *frames.last().unwrap()), 0.0);
        let widest = frames.iter().map(|f| f.0).fold(0.0, f64::max);
        assert!(widest > 1.02 && widest < 1.12, "{widest}");
        let seconds = frames.len() as f64 / FRAME_RATE;
        assert!(seconds > 0.4 && seconds < 1.4, "{seconds}");
        // The panel holds it at every lean.
        let size = NSSize::new(700.0, 540.0);
        let p = place(size, NSPoint::new(720.0, 140.0), screen(), &e);
        let panel = NSRect::new(NSPoint::new(0.0, 0.0), p.panel.size);
        for scale in frames {
            let leaning = leaning(p.case, p.anchor, scale, lean(&e, scale));
            assert!(contains(panel, leaning), "{scale:?}: {leaning:?}");
        }
    }

    #[test]
    fn the_panel_holds_a_leaning_case_all_the_way_out() {
        let e = habitat::MELOW.emergence;
        let size = NSSize::new(700.0, 540.0);
        let p = place(size, NSPoint::new(720.0, 140.0), screen(), &e);
        let panel = NSRect::new(NSPoint::new(0.0, 0.0), p.panel.size);
        for scale in opening(&e) {
            let leaning = leaning(p.case, p.anchor, scale, lean(&e, scale));
            assert!(contains(panel, leaning), "{scale:?}: {leaning:?}");
        }
    }

    #[test]
    fn a_turned_transform_keeps_the_anchor_and_turns_about_it() {
        let anchor = NSPoint::new(100.0, -20.0);
        let pivot = NSPoint::new(350.0, 270.0);
        let turn = 0.1_f64;
        let t = turned((0.5, 0.5), turn, anchor, pivot);
        let draw = |x: f64, y: f64| {
            (
                pivot.x + t.m11 * (x - pivot.x) + t.m21 * (y - pivot.y) + t.m41,
                pivot.y + t.m12 * (x - pivot.x) + t.m22 * (y - pivot.y) + t.m42,
            )
        };
        let (ax, ay) = draw(anchor.x, anchor.y);
        assert!((ax - anchor.x).abs() < 1e-9 && (ay - anchor.y).abs() < 1e-9);
        // A point straight above the anchor, half as far and turned.
        let (x, y) = draw(100.0, 180.0);
        let (sin, cos) = turn.sin_cos();
        assert!((x - (100.0 - 100.0 * sin)).abs() < 1e-9, "{x}");
        assert!((y - (-20.0 + 100.0 * cos)).abs() < 1e-9, "{y}");
        // Without a turn, the plain transform.
        assert_eq!(
            turned((0.5, 0.25), 0.0, anchor, pivot),
            transform((0.5, 0.25), anchor, pivot)
        );
    }

    #[test]
    fn the_case_sits_above_the_creature_centered_on_it() {
        let size = NSSize::new(700.0, 540.0);
        let p = place(size, NSPoint::new(720.0, 140.0), screen(), &emergence());
        let case = on_screen(&p);
        assert_eq!(case.origin.x, 370.0);
        assert_eq!(case.origin.y, 140.0 + emergence().gap);
        // The anchor is the creature's head, just under the case's middle.
        assert_eq!(p.anchor.x, p.case.origin.x + 350.0);
        assert!(p.anchor.y < p.case.origin.y);
    }

    #[test]
    fn near_an_edge_the_case_stays_on_screen_and_scales_from_the_creature() {
        let size = NSSize::new(700.0, 540.0);
        for anchor in [
            NSPoint::new(30.0, 120.0),
            NSPoint::new(1430.0, 120.0),
            NSPoint::new(720.0, 700.0),
        ] {
            let p = place(size, anchor, screen(), &emergence());
            let case = on_screen(&p);
            assert!(contains(screen(), case), "{anchor:?}: {case:?}");
            // The anchor stays at the creature, wherever the case went.
            assert_eq!(
                (p.panel.origin.x + p.anchor.x, p.panel.origin.y + p.anchor.y),
                (anchor.x, anchor.y)
            );
            // The panel holds the case at its widest and tallest.
            let (ox, oy) = overshoot(&emergence());
            let grown = scaled(p.case, p.anchor, (1.0 + ox, 1.0 + oy));
            let panel = NSRect::new(NSPoint::new(0.0, 0.0), p.panel.size);
            assert!(contains(panel, grown), "{anchor:?}: {grown:?} in {panel:?}");
        }
    }

    #[test]
    fn opening_starts_small_overshoots_and_rests_at_full_size() {
        let e = emergence();
        let frames = opening(&e);
        assert_eq!(frames[0], e.from);
        assert_eq!(*frames.last().unwrap(), (1.0, 1.0));
        let peak_x = frames.iter().map(|f| f.0).fold(0.0, f64::max);
        let peak_y = frames.iter().map(|f| f.1).fold(0.0, f64::max);
        assert!((peak_x - 1.073).abs() < 0.01, "{peak_x}");
        assert!((peak_y - 1.134).abs() < 0.01, "{peak_y}");
        // Done in well under a second.
        assert!((frames.len() as f64) / FRAME_RATE < 1.0);
        // The snapshot's times read the same springs.
        let at = opening_at(&e, 10.0 / FRAME_RATE);
        assert!((at.0 - frames[10].0).abs() < 1e-9 && (at.1 - frames[10].1).abs() < 1e-9);
    }

    #[test]
    fn closing_goes_back_in_and_stops_at_the_closed_scale() {
        let e = emergence();
        let frames = closing(&e);
        assert_eq!(frames[0], (1.0, 1.0));
        assert_eq!(*frames.last().unwrap(), (e.closed_scale, e.closed_scale));
        assert!((frames.len() as f64) / FRAME_RATE < 0.6, "{}", frames.len());
    }

    #[test]
    fn the_transform_scales_about_the_anchor_whatever_the_pivot() {
        let anchor = NSPoint::new(100.0, -20.0);
        for pivot in [NSPoint::new(0.0, 0.0), NSPoint::new(350.0, 270.0)] {
            let t = transform((0.5, 0.25), anchor, pivot);
            // A point p is drawn at pivot + s (p - pivot) + t.
            let draw = |x: f64, y: f64| {
                (
                    pivot.x + t.m11 * (x - pivot.x) + t.m41,
                    pivot.y + t.m22 * (y - pivot.y) + t.m42,
                )
            };
            let (ax, ay) = draw(anchor.x, anchor.y);
            assert!((ax - anchor.x).abs() < 1e-9 && (ay - anchor.y).abs() < 1e-9);
            let (x, y) = draw(300.0, 380.0);
            assert!((x - 200.0).abs() < 1e-9 && (y - 80.0).abs() < 1e-9);
        }
    }
}
