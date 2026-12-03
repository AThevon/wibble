//! The menu's own icons: what the shared set has no drawing for (the toys,
//! focus, quitting). Drawn as the set's are (docs/design.md): on the
//! 24 pt grid, y-down, solid shapes and 2.4 pt round strokes in one ink,
//! and made into a layer [`icons::recolor`] paints like any other icon.

use std::f64::consts::PI;

use objc2::rc::Retained;
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGMutablePath, CGPath};
use objc2_quartz_core::{CALayer, CAShapeLayer, kCALineCapRound, kCALineJoinRound};

use crate::creature::scene::ToyLook;
use crate::ui::design::color::Rgb;
use crate::ui::design::icons::{self, GRID, Icon, STROKE};

/// What a menu row shows before its title.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Glyph {
    /// One of the shared set.
    Icon(Icon),
    /// The toys' submenu: a ball.
    Play,
    /// Serve a bubbleberry: a berry with its leaf.
    Berry,
    /// Roll a marble: a marble with its swirl.
    Marble,
    /// Soap hiccup: a few bubbles.
    Soap,
    /// Caillou's crystal shards: two crystal points on the ground.
    Crystal,
    /// Caillou's pebble: a smooth stone with a band round it.
    Pebble,
    /// Tiggy's ball of yarn: wound threads and a loose end.
    Yarn,
    /// Tiggy's feather: a curved vane on its shaft.
    Feather,
    /// Melow's juice: a juice box and its bent straw.
    Juice,
    /// Melow's beach ball: its gores meeting at a cap.
    BeachBall,
    /// Sprig's watering can: its body, its handle, its spout and rose.
    WateringCan,
    /// Sprig's dandelion puff: a round seed head on its stalk, a seed off.
    Dandelion,
    /// Focus mode: a crescent moon.
    Focus,
    /// Quit: the power sign.
    Quit,
    /// Hiding: an antenna's loop peeking over a line.
    Peek,
    /// Showing in screenshots: an eye.
    Eye,
    /// One of a few choices: a ring, a dot in it when chosen.
    Radio(bool),
    /// "More": three dots in a row.
    More,
    /// A kind of wibble: a round dot in its default theme's accent (the
    /// sheet paints it in the kind's own colour, not the menu's ink).
    KindDot(&'static str),
}

/// One drawing step on the grid, y-down.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cmd {
    M(f64, f64),
    L(f64, f64),
    Q(f64, f64, f64, f64),
    C(f64, f64, f64, f64, f64, f64),
    Z,
}

use Cmd::*;

impl Glyph {
    /// Every glyph drawn here (the shared icons are tested with their set).
    #[cfg(test)]
    pub const OWN: [Glyph; 20] = [
        Glyph::Play,
        Glyph::Berry,
        Glyph::Marble,
        Glyph::Soap,
        Glyph::Crystal,
        Glyph::Pebble,
        Glyph::Yarn,
        Glyph::Feather,
        Glyph::Juice,
        Glyph::BeachBall,
        Glyph::WateringCan,
        Glyph::Dandelion,
        Glyph::Focus,
        Glyph::Quit,
        Glyph::Peek,
        Glyph::Eye,
        Glyph::Radio(false),
        Glyph::Radio(true),
        Glyph::More,
        Glyph::KindDot("jelly"),
    ];

    /// A toy's row in the Play submenu, by what the toy is.
    pub fn toy(look: ToyLook) -> Glyph {
        match look {
            ToyLook::Bubbleberries => Glyph::Berry,
            ToyLook::Marble => Glyph::Marble,
            ToyLook::Suds => Glyph::Soap,
            ToyLook::Crystals => Glyph::Crystal,
            ToyLook::Pebble => Glyph::Pebble,
            ToyLook::Yarn => Glyph::Yarn,
            ToyLook::Feather => Glyph::Feather,
            ToyLook::Juice => Glyph::Juice,
            ToyLook::BeachBall => Glyph::BeachBall,
            ToyLook::WateringCan => Glyph::WateringCan,
            ToyLook::Dandelion => Glyph::Dandelion,
        }
    }

    /// A layer `size` points square drawing the glyph in `color`.
    pub fn layer(self, size: f64, color: Rgb) -> Retained<CALayer> {
        match self {
            Glyph::Icon(icon) => icon.layer(size, color),
            own => {
                let (fill, stroke) = own.cmds();
                layer(&fill, &stroke, size, color)
            }
        }
    }

    /// The shapes to fill and the lines to stroke.
    fn cmds(self) -> (Vec<Cmd>, Vec<Cmd>) {
        let mut fill = Vec::new();
        let mut stroke = Vec::new();
        match self {
            Glyph::Icon(_) => {}
            // A ball and its seam.
            Glyph::Play => {
                circle(12.0, 12.0, 8.4, &mut stroke);
                stroke.extend([M(5.4, 7.6), Q(12.0, 12.0, 5.4, 16.4)]);
                stroke.extend([M(18.6, 7.6), Q(12.0, 12.0, 18.6, 16.4)]);
            }
            Glyph::Berry => {
                circle(11.4, 14.4, 6.6, &mut stroke);
                // The stem, and its leaf.
                stroke.extend([M(11.4, 7.8), Q(11.6, 5.6, 13.4, 4.2)]);
                fill.extend([
                    M(13.0, 5.6),
                    Q(16.0, 2.4, 20.2, 3.6),
                    Q(18.2, 7.4, 13.0, 5.6),
                    Z,
                ]);
                circle(9.0, 12.4, 1.5, &mut fill);
            }
            Glyph::Marble => {
                circle(12.0, 12.0, 8.4, &mut stroke);
                arc(12.0, 12.0, 4.2, 150.0, 330.0, false, &mut stroke);
                circle(15.2, 8.6, 1.6, &mut fill);
            }
            Glyph::Soap => {
                circle(9.4, 14.6, 5.4, &mut stroke);
                circle(17.4, 7.8, 3.2, &mut stroke);
                circle(18.2, 17.0, 1.7, &mut fill);
            }
            Glyph::Crystal => {
                stroke.extend([M(4.4, 20.4), L(19.6, 20.4)]);
                stroke.extend([
                    M(7.4, 20.4),
                    L(7.4, 9.8),
                    L(10.8, 4.4),
                    L(14.2, 9.8),
                    L(14.2, 20.4),
                ]);
                stroke.extend([M(14.2, 14.2), L(17.2, 11.4), L(19.4, 14.4), L(18.6, 20.4)]);
                fill.extend([M(10.8, 7.2), L(12.4, 9.8), L(10.8, 15.0), Z]);
            }
            Glyph::Pebble => {
                stroke.extend([
                    M(3.0, 13.0),
                    C(3.0, 8.6, 7.0, 6.2, 12.0, 6.2),
                    C(17.0, 6.2, 21.0, 8.6, 21.0, 13.0),
                    C(21.0, 17.4, 17.0, 19.8, 12.0, 19.8),
                    C(7.0, 19.8, 3.0, 17.4, 3.0, 13.0),
                    Z,
                ]);
                stroke.extend([M(9.6, 6.6), Q(7.6, 13.0, 10.0, 19.4)]);
                circle(15.4, 11.0, 1.4, &mut fill);
            }
            Glyph::Yarn => {
                circle(11.6, 11.4, 7.6, &mut stroke);
                stroke.extend([M(4.6, 13.6), Q(10.4, 8.0, 17.2, 6.4)]);
                stroke.extend([M(6.8, 17.2), Q(13.2, 12.4, 19.0, 12.0)]);
                stroke.extend([M(16.6, 17.2), Q(18.6, 21.4, 21.4, 19.8)]);
            }
            Glyph::Feather => {
                stroke.extend([
                    M(7.8, 16.2),
                    C(6.8, 10.4, 11.6, 4.6, 19.8, 3.6),
                    C(19.4, 10.4, 14.6, 15.6, 7.8, 16.2),
                    Z,
                ]);
                stroke.extend([M(4.4, 20.4), Q(10.4, 12.4, 16.8, 6.8)]);
            }
            Glyph::Juice => {
                // The box, its top's fold, the straw out of it and bent.
                stroke.extend([M(7.4, 9.6), L(16.6, 9.6), L(16.6, 20.4), L(7.4, 20.4), Z]);
                stroke.extend([M(7.4, 13.0), L(16.6, 13.0)]);
                stroke.extend([M(13.6, 9.6), L(13.6, 5.4), L(17.4, 3.4)]);
            }
            Glyph::BeachBall => {
                circle(12.0, 12.4, 8.2, &mut stroke);
                // The gores, from the cap near its top to its far side.
                circle(13.4, 8.4, 1.6, &mut fill);
                stroke.extend([M(12.0, 9.6), Q(7.6, 13.0, 8.4, 20.0)]);
                stroke.extend([M(14.6, 9.8), Q(16.2, 15.0, 13.4, 20.4)]);
                stroke.extend([M(11.8, 7.8), Q(7.4, 6.4, 4.0, 11.2)]);
            }
            Glyph::WateringCan => {
                // The can a little narrower at its foot, its handle over it.
                stroke.extend([M(4.6, 11.4), L(15.0, 11.4), L(14.0, 20.4), L(5.6, 20.4), Z]);
                stroke.extend([M(6.6, 11.4), Q(9.8, 5.4, 13.0, 11.4)]);
                // The spout up to its rose.
                stroke.extend([M(14.6, 15.4), L(19.2, 9.0)]);
                circle(20.0, 7.8, 1.9, &mut fill);
            }
            Glyph::Dandelion => {
                // The seed head, its heart, its stalk, a seed blown off.
                circle(11.2, 9.0, 6.0, &mut stroke);
                circle(11.2, 9.0, 1.7, &mut fill);
                stroke.extend([M(11.2, 15.0), Q(11.8, 18.4, 10.4, 21.4)]);
                circle(19.4, 17.8, 1.4, &mut fill);
            }
            Glyph::Focus => crescent(&mut fill),
            Glyph::Quit => {
                arc(12.0, 13.0, 7.6, -55.0, 235.0, false, &mut stroke);
                stroke.extend([M(12.0, 3.6), L(12.0, 11.0)]);
            }
            Glyph::Peek => {
                // The ground, a stem out of it, the loop on top.
                stroke.extend([M(3.2, 18.6), L(20.8, 18.6)]);
                stroke.extend([M(12.0, 18.6), Q(12.6, 14.8, 12.0, 11.8)]);
                circle(12.0, 8.0, 3.6, &mut stroke);
            }
            Glyph::Eye => {
                // Its lids, and the pupil in their middle.
                stroke.extend([
                    M(2.8, 12.0),
                    Q(12.0, 2.8, 21.2, 12.0),
                    Q(12.0, 21.2, 2.8, 12.0),
                    Z,
                ]);
                circle(12.0, 12.0, 3.0, &mut fill);
            }
            Glyph::Radio(chosen) => {
                circle(12.0, 12.0, 7.6, &mut stroke);
                if chosen {
                    circle(12.0, 12.0, 3.8, &mut fill);
                }
            }
            Glyph::More => {
                for x in [5.6, 12.0, 18.4] {
                    circle(x, 12.0, 1.8, &mut fill);
                }
            }
            Glyph::KindDot(_) => circle(12.0, 12.0, 8.4, &mut fill),
        }
        (fill, stroke)
    }
}

/// A whole circle, closed.
fn circle(cx: f64, cy: f64, r: f64, out: &mut Vec<Cmd>) {
    arc(cx, cy, r, 0.0, 360.0, false, out);
    out.push(Z);
}

/// An arc from `from` to `to` degrees (clockwise on the y-down grid from
/// +x as they grow), in cubic curves of a quarter turn at most; `joined`
/// carries on from the current point rather than starting a new shape.
fn arc(cx: f64, cy: f64, r: f64, from: f64, to: f64, joined: bool, out: &mut Vec<Cmd>) {
    let (from, to) = (from.to_radians(), to.to_radians());
    let pieces = ((to - from).abs() / (PI / 2.0)).ceil().max(1.0) as usize;
    let step = (to - from) / pieces as f64;
    let k = 4.0 / 3.0 * (step / 4.0).tan();
    let at = |a: f64| (cx + r * a.cos(), cy + r * a.sin());
    let start = at(from);
    out.push(if joined {
        L(start.0, start.1)
    } else {
        M(start.0, start.1)
    });
    for i in 0..pieces {
        let (a0, a1) = (from + step * i as f64, from + step * (i + 1) as f64);
        let (p0, p1) = (at(a0), at(a1));
        out.push(C(
            p0.0 - k * r * a0.sin(),
            p0.1 + k * r * a0.cos(),
            p1.0 + k * r * a1.sin(),
            p1.1 - k * r * a1.cos(),
            p1.0,
            p1.1,
        ));
    }
}

/// The moon: a disc with a smaller one bitten out of its top right, its
/// two arcs meeting where the circles cross.
fn crescent(out: &mut Vec<Cmd>) {
    let (c1, r1): ((f64, f64), f64) = ((11.4, 12.6), 8.6);
    let (c2, r2): ((f64, f64), f64) = ((16.4, 8.0), 7.0);
    let (dx, dy) = (c2.0 - c1.0, c2.1 - c1.1);
    let d = dx.hypot(dy);
    let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
    let h = (r1 * r1 - a * a).sqrt();
    let (px, py) = (c1.0 + a * dx / d, c1.1 + a * dy / d);
    let p1 = (px + h * dy / d, py - h * dx / d);
    let p2 = (px - h * dy / d, py + h * dx / d);
    let angle = |c: (f64, f64), p: (f64, f64)| (p.1 - c.1).atan2(p.0 - c.0).to_degrees();
    // Both arcs bulge away from the bite: towards the first circle's side.
    let away = (c1.1 - c2.1).atan2(c1.0 - c2.0).to_degrees();
    let sweep = |from: f64, to: f64| {
        let ahead = (to - from).rem_euclid(360.0);
        let mid = from + ahead / 2.0;
        let off = ((mid - away).rem_euclid(360.0) + 180.0).rem_euclid(360.0) - 180.0;
        if off.abs() < 90.0 {
            (from, from + ahead)
        } else {
            (from, from + ahead - 360.0)
        }
    };
    let (from, to) = sweep(angle(c1, p1), angle(c1, p2));
    arc(c1.0, c1.1, r1, from, to, false, out);
    let (from, to) = sweep(angle(c2, p2), angle(c2, p1));
    arc(c2.0, c2.1, r2, from, to, true, out);
    out.push(Z);
}

fn build(cmds: &[Cmd], size: f64) -> CFRetained<CGPath> {
    let scale = size / GRID;
    let (x, y) = (|x: f64| x * scale, |y: f64| (GRID - y) * scale);
    let path = CGMutablePath::new();
    let p = Some(&*path);
    let null = std::ptr::null();
    for &cmd in cmds {
        // SAFETY: a null transform is the identity; the path is a live mutable path.
        unsafe {
            match cmd {
                M(a, b) => CGMutablePath::move_to_point(p, null, x(a), y(b)),
                L(a, b) => CGMutablePath::add_line_to_point(p, null, x(a), y(b)),
                Q(c, d, a, b) => {
                    CGMutablePath::add_quad_curve_to_point(p, null, x(c), y(d), x(a), y(b))
                }
                C(c1, d1, c2, d2, a, b) => CGMutablePath::add_curve_to_point(
                    p,
                    null,
                    x(c1),
                    y(d1),
                    x(c2),
                    y(d2),
                    x(a),
                    y(b),
                ),
                Z => CGMutablePath::close_subpath(p),
            }
        }
    }
    CFRetained::from(&*path as &CGPath)
}

/// The same layers as the shared set's: the filled part first, then the
/// stroked one, so [`icons::recolor`] knows which is which.
fn layer(fill: &[Cmd], stroke: &[Cmd], size: f64, color: Rgb) -> Retained<CALayer> {
    let layer = CALayer::new();
    layer.setBounds(CGRect::new(CGPoint::ZERO, CGSize::new(size, size)));
    let filled = CAShapeLayer::new();
    filled.setPath(Some(&build(fill, size)));
    let stroked = CAShapeLayer::new();
    stroked.setPath(Some(&build(stroke, size)));
    stroked.setFillColor(None);
    stroked.setLineWidth(STROKE * size / GRID);
    // SAFETY: Core Animation's line cap and join constants are immutable statics.
    unsafe {
        stroked.setLineCap(kCALineCapRound);
        stroked.setLineJoin(kCALineJoinRound);
    }
    layer.addSublayer(&filled);
    layer.addSublayer(&stroked);
    icons::recolor(&layer, color);
    layer
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(cmds: &[Cmd]) -> Vec<(f64, f64)> {
        cmds.iter()
            .flat_map(|&cmd| match cmd {
                M(a, b) | L(a, b) => vec![(a, b)],
                Q(c, d, a, b) => vec![(c, d), (a, b)],
                C(c1, d1, c2, d2, a, b) => vec![(c1, d1), (c2, d2), (a, b)],
                Z => vec![],
            })
            .collect()
    }

    #[test]
    fn every_glyph_draws_inside_the_grid() {
        for glyph in Glyph::OWN {
            let (fill, stroke) = glyph.cmds();
            assert!(!fill.is_empty() || !stroke.is_empty(), "{glyph:?}");
            let reach = STROKE / 2.0;
            for (x, y) in points(&stroke) {
                assert!(
                    (reach..=GRID - reach).contains(&x) && (reach..=GRID - reach).contains(&y),
                    "{glyph:?} strokes off the grid at ({x:.1}, {y:.1})"
                );
            }
            for (x, y) in points(&fill) {
                assert!(
                    (0.5..=GRID - 0.5).contains(&x) && (0.5..=GRID - 0.5).contains(&y),
                    "{glyph:?} fills off the grid at ({x:.1}, {y:.1})"
                );
            }
        }
    }

    #[test]
    fn the_moon_is_a_closed_crescent_left_of_its_bite() {
        let (fill, _) = Glyph::Focus.cmds();
        assert!(matches!(fill.first(), Some(M(..))));
        assert_eq!(fill.last(), Some(&Z));
        // One shape: a single start, the second arc joined to the first.
        assert_eq!(fill.iter().filter(|cmd| matches!(cmd, M(..))).count(), 1);
        // Its bulk lies down and to the left, away from the bite.
        let pts = points(&fill);
        let mean = pts.iter().fold((0.0, 0.0), |(x, y), p| (x + p.0, y + p.1));
        let n = pts.len() as f64;
        assert!(mean.0 / n < 12.0 && mean.1 / n > 12.0, "{mean:?}");
    }
}
