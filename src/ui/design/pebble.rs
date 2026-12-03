//! Pebbles: shapes with four irregular elliptical corners
//! (docs/design.md). Siblings rotate through the variants so no two neighbours
//! match. Each size's corners differ by about half their radius and stay
//! within its height, so the irregularity still reads at 26 pt high
//! rather than melting into a pill. Paths are built in the y-up coordinates of a layer in an
//! unflipped view: the top edge is the rect's max y.

use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGMutablePath, CGPath};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PebbleSize {
    /// Chips and counters, 26 pt high.
    S,
    /// Buttons, nav, the input, 36 to 40 pt high.
    M,
    /// Sheets and cards.
    L,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Variant {
    A,
    B,
    C,
}

impl Variant {
    pub const ALL: [Variant; 3] = [Variant::A, Variant::B, Variant::C];

    /// The variant of the `index`th sibling, so neighbours never match.
    pub fn nth(index: usize) -> Variant {
        Self::ALL[index % 3]
    }
}

/// Four elliptical corners, (x, y) each: top-left, top-right, bottom-right,
/// bottom-left, as in CSS's `border-radius: x x x x / y y y y`; then how
/// far each corner is cut flat, from 0 (a quarter ellipse, the jelly's soft
/// pebbles) to 1 (a straight chamfer): a cut stone keeps a facet at each
/// corner, its ends still softened. Under 0, the corners stay round and the
/// top edge dips in a little left of its middle, that fraction of the
/// shape's height deep (4 points at most): a bean, a paw pad
/// (`Radii::bean`). Over 1, the corners stay round and stand that
/// fraction (less the 1) of the height under the shape's top (4 points at
/// most), the top edge rising between them in a long low swell that
/// crests right of its middle: a wave (`Radii::swell`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radii(pub [(f64, f64); 4], pub f64);

impl Radii {
    /// The corners of a pebble of `size` and `variant`, in the habitat's
    /// forms (`habitat::Forms::pebbles`).
    pub fn of(size: PebbleSize, variant: Variant) -> Radii {
        super::habitat::current().forms.pebbles[size as usize][variant as usize]
    }

    /// The same radius at every corner, round (a dot, a pill, a ring).
    pub const fn uniform(radius: f64) -> Radii {
        let c = (radius, radius);
        Radii([c, c, c, c], 0.0)
    }

    /// Four round corners (no cut).
    pub const fn round(corners: [(f64, f64); 4]) -> Radii {
        Radii(corners, 0.0)
    }

    /// The same corners cut by `cut` (see [`Radii`]).
    pub const fn cut(self, cut: f64) -> Radii {
        Radii(self.0, cut)
    }

    /// Four round corners and a top edge dented `dent` of the height deep
    /// (see [`Radii`]): a paw pad.
    pub const fn bean(corners: [(f64, f64); 4], dent: f64) -> Radii {
        Radii(corners, -dent)
    }

    /// Four round corners and a top edge swelling `swell` of the height
    /// over them (see [`Radii`]): a wave.
    pub const fn swell(corners: [(f64, f64); 4], swell: f64) -> Radii {
        Radii(corners, 1.0 + swell)
    }

    /// How far a swell's top edge rises over its corners on a shape
    /// `height` high, points; 0 for any other edge.
    pub fn rise(self, height: f64) -> f64 {
        if self.1 > 1.0 {
            ((self.1 - 1.0).min(0.3) * height).min(SWELL_MAX)
        } else {
            0.0
        }
    }

    /// Each radius grown by `by` (shrunk when negative), for a shape drawn
    /// around this one at that distance, e.g. the focus ring.
    pub fn grown(self, by: f64) -> Radii {
        Radii(
            self.0.map(|(x, y)| ((x + by).max(0.0), (y + by).max(0.0))),
            self.1,
        )
    }

    /// `t` of the way from these corners to `to`'s (0 these, 1 `to`'s), a
    /// shape turning into another. The edge goes through round when the
    /// two are of different kinds (a cut to a swell), never through a
    /// third (a swell shrinking past a chamfer).
    pub fn toward(self, to: Radii, t: f64) -> Radii {
        let t = t.clamp(0.0, 1.0);
        let corners = std::array::from_fn(|i| {
            let (a, b) = (self.0[i], to.0[i]);
            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
        });
        let (from, into) = (Edge::of(self.1), Edge::of(to.1));
        let edge = match (from, into) {
            (Edge::Round, _) => into.scaled(t),
            (_, Edge::Round) => from.scaled(1.0 - t),
            _ if std::mem::discriminant(&from) == std::mem::discriminant(&into) => {
                from.with(from.amount() + (into.amount() - from.amount()) * t)
            }
            _ if t < 0.5 => from.scaled(1.0 - 2.0 * t),
            _ => into.scaled(2.0 * t - 1.0),
        };
        Radii(corners, edge)
    }

    /// Scaled down as CSS does when two corners would overlap on a side
    /// of a `width` by `height` shape.
    pub fn fitted(self, width: f64, height: f64) -> Radii {
        let [tl, tr, br, bl] = self.0;
        let ratio = |side: f64, a: f64, b: f64| if a + b > 0.0 { side / (a + b) } else { 1.0 };
        let factor = [
            ratio(width, tl.0, tr.0),
            ratio(height, tr.1, br.1),
            ratio(width, br.0, bl.0),
            ratio(height, bl.1, tl.1),
        ]
        .into_iter()
        .fold(1.0_f64, f64::min)
        .max(0.0);
        Radii(self.0.map(|(x, y)| (x * factor, y * factor)), self.1)
    }
}

/// A pebble's top edge and how much of it there is (see [`Radii`]).
#[derive(Clone, Copy)]
enum Edge {
    Round,
    Cut(f64),
    Bean(f64),
    Swell(f64),
}

impl Edge {
    fn of(value: f64) -> Edge {
        if value == 0.0 {
            Edge::Round
        } else if value < 0.0 {
            Edge::Bean(-value)
        } else if value > 1.0 {
            Edge::Swell(value - 1.0)
        } else {
            Edge::Cut(value)
        }
    }

    fn amount(self) -> f64 {
        match self {
            Edge::Round => 0.0,
            Edge::Cut(a) | Edge::Bean(a) | Edge::Swell(a) => a,
        }
    }

    /// The same kind of edge with `amount` of it, round once there is
    /// next to none (a swell of nothing would read as a full chamfer).
    fn with(self, amount: f64) -> f64 {
        if amount < 1e-3 {
            return 0.0;
        }
        match self {
            Edge::Round => 0.0,
            Edge::Cut(_) => amount.min(1.0),
            Edge::Bean(_) => -amount,
            Edge::Swell(_) => 1.0 + amount,
        }
    }

    fn scaled(self, by: f64) -> f64 {
        self.with(self.amount() * by)
    }
}

/// One step of an outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    Move(CGPoint),
    Line(CGPoint),
    /// Two control points, then the end.
    Curve(CGPoint, CGPoint, CGPoint),
    Close,
}

/// The deepest a bean's dent goes, points (see [`Radii`]).
const DENT_MAX: f64 = 4.0;
/// The highest a swell rises, points (see [`Radii`]).
const SWELL_MAX: f64 = 4.0;

/// How far a cubic's control points sit along a quarter ellipse's tangents.
const KAPPA: f64 = 0.552_284_749_8;

/// The outline of a pebble filling `rect`, clockwise from the top-left
/// corner's end, radii fitted to it; a cut corner's control points are
/// drawn toward its ends, flattening the quarter ellipse into a facet.
pub fn outline(rect: CGRect, radii: Radii) -> [Segment; 10] {
    let (x0, y0) = (rect.origin.x, rect.origin.y);
    // A swell's corners stand under its crest, the top edge rising
    // between them up to the rect's top.
    let rise = radii.rise(rect.size.height);
    let (x1, y1) = (x0 + rect.size.width, y0 + rect.size.height - rise);
    let [tl, tr, br, bl] = radii.fitted(rect.size.width, y1 - y0).0;
    let p = CGPoint::new;
    let cut = if radii.1 > 1.0 { 0.0 } else { radii.1 };
    let k = KAPPA * (1.0 - cut.clamp(0.0, 1.0));
    // A bean's dent: the top edge sags that deep a little left of its
    // middle, never more than `DENT_MAX` (a sheet stays flat enough to
    // read); a cubic's middle sits three quarters of the way to its
    // control points.
    let dent = ((-radii.1).clamp(0.0, 0.3) * rect.size.height).min(DENT_MAX) / 0.75;
    let (a, b) = (x0 + tl.0, x1 - tr.0);
    let top = if rise > 0.0 && b > a {
        // Its controls on the rect's top: it crests three quarters of the
        // way up to it, right of its middle.
        Segment::Curve(
            p(a + 0.3 * (b - a), y1 + rise),
            p(a + 0.92 * (b - a), y1 + rise),
            p(b, y1),
        )
    } else if dent > 0.0 && b > a {
        Segment::Curve(
            p(a + 0.25 * (b - a), y1 - dent),
            p(a + 0.55 * (b - a), y1 - dent),
            p(b, y1),
        )
    } else {
        Segment::Line(p(b, y1))
    };
    [
        Segment::Move(p(a, y1)),
        top,
        Segment::Curve(
            p(x1 - tr.0 + k * tr.0, y1),
            p(x1, y1 - tr.1 + k * tr.1),
            p(x1, y1 - tr.1),
        ),
        Segment::Line(p(x1, y0 + br.1)),
        Segment::Curve(
            p(x1, y0 + br.1 - k * br.1),
            p(x1 - br.0 + k * br.0, y0),
            p(x1 - br.0, y0),
        ),
        Segment::Line(p(x0 + bl.0, y0)),
        Segment::Curve(
            p(x0 + bl.0 - k * bl.0, y0),
            p(x0, y0 + bl.1 - k * bl.1),
            p(x0, y0 + bl.1),
        ),
        Segment::Line(p(x0, y1 - tl.1)),
        Segment::Curve(
            p(x0, y1 - tl.1 + k * tl.1),
            p(x0 + tl.0 - k * tl.0, y1),
            p(x0 + tl.0, y1),
        ),
        Segment::Close,
    ]
}

/// Adds `segments` to `path`.
pub fn add_segments(path: &CGMutablePath, segments: &[Segment]) {
    let null = std::ptr::null();
    for segment in segments {
        // SAFETY: a null transform is the identity; the path is a live mutable path.
        unsafe {
            match *segment {
                Segment::Move(to) => CGMutablePath::move_to_point(Some(path), null, to.x, to.y),
                Segment::Line(to) => CGMutablePath::add_line_to_point(Some(path), null, to.x, to.y),
                Segment::Curve(c1, c2, to) => CGMutablePath::add_curve_to_point(
                    Some(path),
                    null,
                    c1.x,
                    c1.y,
                    c2.x,
                    c2.y,
                    to.x,
                    to.y,
                ),
                Segment::Close => CGMutablePath::close_subpath(Some(path)),
            }
        }
    }
}

/// The pebble filling `rect` as a path.
pub fn path(rect: CGRect, radii: Radii) -> CFRetained<CGPath> {
    let path = CGMutablePath::new();
    add_segments(&path, &outline(rect, radii));
    CFRetained::from(&*path as &CGPath)
}

/// A ring `width` wide drawn `gap` outside the pebble filling `rect`, as one
/// path to fill even-odd: the focus ring, a dark-mode outline.
pub fn ring(rect: CGRect, radii: Radii, gap: f64, width: f64) -> CFRetained<CGPath> {
    let path = CGMutablePath::new();
    let inner = inset(rect, -gap);
    let outer = inset(rect, -(gap + width));
    add_segments(&path, &outline(outer, radii.grown(gap + width)));
    add_segments(&path, &outline(inner, radii.grown(gap)));
    CFRetained::from(&*path as &CGPath)
}

/// `rect` shrunk by `by` on every side (grown when negative).
pub fn inset(rect: CGRect, by: f64) -> CGRect {
    CGRect::new(
        CGPoint::new(rect.origin.x + by, rect.origin.y + by),
        CGSize::new(
            (rect.size.width - 2.0 * by).max(0.0),
            (rect.size.height - 2.0 * by).max(0.0),
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(segments: &[Segment]) -> Vec<CGPoint> {
        segments
            .iter()
            .flat_map(|segment| match *segment {
                Segment::Move(p) | Segment::Line(p) => vec![p],
                Segment::Curve(a, b, p) => vec![a, b, p],
                Segment::Close => vec![],
            })
            .collect()
    }

    #[test]
    fn the_table_reads_like_master() {
        // M variant A: 14/15 22/17 15/19 24/18.
        assert_eq!(
            Radii::of(PebbleSize::M, Variant::A).0,
            [(14., 15.), (22., 17.), (15., 19.), (24., 18.)]
        );
        assert_eq!(Variant::nth(4), Variant::B);
    }

    #[test]
    fn every_pebble_outline_is_closed_and_stays_in_its_rect() {
        let shapes = [
            (PebbleSize::S, [26.0, 60.0, 140.0]),
            (PebbleSize::M, [36.0, 90.0, 132.0]),
            (PebbleSize::L, [70.0, 300.0, 520.0]),
        ];
        for (size, widths) in shapes {
            let height = widths[0];
            for width in widths {
                for variant in Variant::ALL {
                    let rect = CGRect::new(CGPoint::new(4.0, 6.0), CGSize::new(width, height));
                    let segments = outline(rect, Radii::of(size, variant));
                    assert!(matches!(segments[0], Segment::Move(_)));
                    assert_eq!(segments[9], Segment::Close);
                    let all = points(&segments);
                    // The last curve ends where the outline started.
                    let (start, end) = (all[0], all[all.len() - 1]);
                    assert!((start.x - end.x).abs() < 1e-9 && (start.y - end.y).abs() < 1e-9);
                    for p in &all {
                        assert!(p.x >= 4.0 - 1e-9 && p.x <= 4.0 + width + 1e-9, "{p:?}");
                        assert!(p.y >= 6.0 - 1e-9 && p.y <= 6.0 + height + 1e-9, "{p:?}");
                    }
                    // Every straight side runs forward, never backward.
                    let sides = [
                        (all[0], all[1]),
                        (all[4], all[5]),
                        (all[8], all[9]),
                        (all[12], all[13]),
                    ];
                    assert!(sides[0].0.x <= sides[0].1.x + 1e-9);
                    assert!(sides[1].0.y >= sides[1].1.y - 1e-9);
                    assert!(sides[2].0.x >= sides[2].1.x - 1e-9);
                    assert!(sides[3].0.y <= sides[3].1.y + 1e-9);
                }
            }
        }
    }

    #[test]
    fn corners_turn_into_others_without_a_third_edge_on_the_way() {
        let card = Radii::round([(18.0, 18.0), (14.0, 14.0), (18.0, 18.0), (12.0, 12.0)]);
        let note = Radii::uniform(6.0);
        assert_eq!(card.toward(note, 0.0), card);
        assert_eq!(card.toward(note, 1.0), note);
        assert_eq!(card.toward(note, 0.5).0[0], (12.0, 12.0));
        // A swell going round never passes a chamfer (an edge of 1).
        let wave = Radii::swell(card.0, 0.2);
        for step in 0..=20 {
            let edge = wave.toward(note, f64::from(step) / 20.0).1;
            assert!(edge == 0.0 || edge > 1.0, "{edge}");
        }
        // A cut into a bean goes through round.
        let cut = card.cut(0.6);
        let bean = Radii::bean(card.0, 0.1);
        assert_eq!(cut.toward(bean, 0.5).1, 0.0);
        assert!((cut.toward(bean, 0.25).1 - 0.3).abs() < 1e-9);
        assert!((cut.toward(bean, 0.75).1 + 0.05).abs() < 1e-9);
    }

    #[test]
    fn radii_shrink_like_css_when_corners_would_overlap() {
        // S at 20 high: 13 + 13 on the right side is 26, so all scale by 20/26.
        let fitted = Radii::of(PebbleSize::S, Variant::A).fitted(70.0, 20.0);
        assert!((fitted.0[1].1 + fitted.0[2].1 - 20.0).abs() < 1e-9);
        assert!((fitted.0[0].0 - 9.0 * 20.0 / 26.0).abs() < 1e-9);
        // A sheet keeps its radii.
        let sheet = Radii::of(PebbleSize::L, Variant::A);
        assert_eq!(sheet.fitted(400.0, 300.0), sheet);
    }

    #[test]
    fn every_size_keeps_its_corners_at_its_height_and_neighbours_differ() {
        for habitat in crate::ui::design::habitat::ALL {
            crate::ui::design::habitat::set_current(habitat.creature);
            corners_keep_to_their_height_and_neighbours_differ();
        }
        crate::ui::design::habitat::set_current("jelly");
    }

    #[test]
    fn a_cut_corner_is_flatter_than_a_round_one_and_keeps_to_its_rect() {
        let rect = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(100.0, 40.0));
        let corners = [(12.0, 14.0), (16.0, 12.0), (10.0, 12.0), (14.0, 16.0)];
        // The top-right corner's first control point: along the top edge.
        let control = |cut: f64| match outline(rect, Radii(corners, cut))[2] {
            Segment::Curve(c1, _, _) => c1.x,
            _ => unreachable!(),
        };
        let start = 100.0 - 16.0;
        assert!((control(0.0) - (start + KAPPA * 16.0)).abs() < 1e-9);
        assert!(control(0.55) < control(0.0));
        assert!((control(1.0) - start).abs() < 1e-9);
        let path = path(rect, Radii(corners, 0.55));
        let bounds = CGPath::path_bounding_box(Some(&path));
        assert!((bounds.size.width - 100.0).abs() < 0.01);
        assert!((bounds.size.height - 40.0).abs() < 0.01);
        // Grown or fitted, a cut stays cut.
        assert_eq!(Radii(corners, 0.55).grown(2.0).1, 0.55);
        assert_eq!(Radii(corners, 0.55).fitted(20.0, 10.0).1, 0.55);
    }

    #[test]
    fn a_swell_rises_between_its_corners_and_keeps_to_its_rect() {
        let rect = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(160.0, 40.0));
        let corners = [(16.0, 16.0), (10.0, 12.0), (10.0, 12.0), (16.0, 16.0)];
        let swell = Radii::swell(corners, 0.07);
        let rise = swell.rise(40.0);
        assert!((rise - 2.8).abs() < 1e-9, "{rise}");
        // 4 points at most, however tall.
        assert_eq!(swell.rise(400.0), 4.0);
        assert_eq!(Radii::round(corners).rise(40.0), 0.0);
        let segments = outline(rect, swell);
        // The corners stand that much under the top, the edge between
        // them rises to the rect's top (its controls), never past it.
        let Segment::Move(start) = segments[0] else {
            unreachable!()
        };
        assert!((start.y - (40.0 - rise)).abs() < 1e-9);
        let Segment::Curve(c1, c2, end) = segments[1] else {
            unreachable!()
        };
        assert!((c1.y - 40.0).abs() < 1e-9 && (c2.y - 40.0).abs() < 1e-9);
        assert!((end.y - (40.0 - rise)).abs() < 1e-9);
        // Its crest right of its middle.
        assert!((c1.x + c2.x) / 2.0 > (start.x + end.x) / 2.0);
        let path = path(rect, swell);
        let bounds = CGPath::path_bounding_box(Some(&path));
        assert!(bounds.size.height <= 40.0 + 1e-9 && bounds.size.height > 39.0);
        assert!((bounds.size.width - 160.0).abs() < 0.01);
        // Grown (a focus ring) or fitted, a swell stays a swell, its
        // corners round.
        assert_eq!(swell.grown(2.0).1, swell.1);
        assert!(swell.fitted(20.0, 10.0).1 > 1.0);
        let Segment::Curve(round, _, _) = segments[2] else {
            unreachable!()
        };
        assert!((round.x - (160.0 - 10.0 + KAPPA * 10.0)).abs() < 1e-9);
    }

    fn corners_keep_to_their_height_and_neighbours_differ() {
        for (size, height) in [
            (PebbleSize::S, 26.0),
            (PebbleSize::M, 36.0),
            (PebbleSize::L, 64.0),
        ] {
            for variant in Variant::ALL {
                let radii = Radii::of(size, variant);
                // Not scaled down at its height: the shape drawn is the table's.
                assert_eq!(
                    radii.fitted(height * 2.0, height),
                    radii,
                    "{size:?} {variant:?}"
                );
                // Within one pebble, corners differ by a third at least.
                let xs: Vec<f64> = radii.0.iter().map(|(x, _)| *x).collect();
                let (low, high) = xs
                    .iter()
                    .fold((f64::MAX, 0.0_f64), |(l, h), x| (l.min(*x), h.max(*x)));
                assert!(high / low >= 1.5, "{size:?} {variant:?}: {xs:?}");
            }
            // Neighbours never share a corner at the same place.
            for (a, b) in [
                (Variant::A, Variant::B),
                (Variant::B, Variant::C),
                (Variant::C, Variant::A),
            ] {
                let (a, b) = (Radii::of(size, a).0, Radii::of(size, b).0);
                assert!(a.iter().zip(&b).all(|(p, q)| p != q), "{size:?}");
            }
        }
    }

    #[test]
    fn the_path_bounds_are_the_rect() {
        let rect = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(120.0, 36.0));
        let path = path(rect, Radii::of(PebbleSize::M, Variant::C));
        let bounds = CGPath::path_bounding_box(Some(&path));
        assert!((bounds.size.width - 120.0).abs() < 0.01);
        assert!((bounds.size.height - 36.0).abs() < 0.01);
        assert!(!CGPath::is_empty(Some(&path)));
    }
}
