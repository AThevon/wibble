//! A card's gauge (`module::Gauge`): a small picture of its figure that
//! makes it known before a word is read, in the card's colour. A ring
//! for a timer or a quota (a short word inside it: "5 h", "wk"), a
//! battery as full as it is, a bar for a disk, a small area chart for
//! the processor, a track of the hours ahead for the next meeting.
//!
//! Each is a few shape layers: a quiet track (the card's `paper` mixed a
//! little toward `ink`, never a fill of its own colour) and what is
//! filled, in the card's colour where it keeps 3:1 on its `paper`. A
//! change of figure springs the fill to its new place (a fade with Reduce
//! Motion). The geometry is pure and tested; the panel's graphs share it.

use objc2::rc::Retained;
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGMutablePath, CGPath};
use objc2_quartz_core::{CALayer, CAShapeLayer, kCALineCapButt, kCALineCapRound, kCALineJoinRound};

use crate::module::Gauge;
use crate::ui::design::color::Rgb;
use crate::ui::design::icons::Icon;
use crate::ui::design::motion;
use crate::ui::design::spring::{self, Spring};
use crate::ui::design::typography::{Role, TextStyle};
use crate::ui::design::views::skin::{self, Line};

/// A ring's side, and its stroke; smaller on a compact card.
const RING: f64 = 36.0;
const RING_COMPACT: f64 = 32.0;
const RING_STROKE: f64 = 4.0;
/// A battery's body (its nub outside it), and its outline.
const BATTERY: (f64, f64) = (34.0, 18.0);
const BATTERY_COMPACT: (f64, f64) = (28.0, 15.0);
const BATTERY_RIM: f64 = 1.8;
const NUB: (f64, f64) = (2.6, 7.0);
/// An area chart's height, across the card.
const SPARK: f64 = 26.0;
const SPARK_LINE: f64 = 1.8;
/// The dot on the newest reading.
const SPARK_DOT: f64 = 4.5;
/// A bar's and a track's thickness, and the room above and under them.
const BAR: f64 = 6.0;
const SPAN: f64 = 10.0;
/// The hours' track under a meeting's block, and its hour marks.
const SPAN_TRACK: f64 = 4.0;
const SPAN_TICK: f64 = 2.6;
/// Hours on the track (its marks between them).
const SPAN_HOURS: usize = 4;
pub const STRIP_GAP: f64 = 8.0;
/// Between a gauge in the corner and the texts beside it.
pub const CORNER_GAP: f64 = 10.0;
/// How strong the track is: `paper` this far toward `ink`.
const TRACK: f64 = 0.12;
/// The area under a chart's line: its colour at this opacity, flat.
const AREA: f64 = 0.2;
/// How a change of figure moves.
const MOVE: Spring = Spring::new(0.5, 0.8);
/// A card's chart moves on over the time between two readings while the
/// panel is closed.
const CARD_GLIDE: f64 = 5.0;

/// The word in a ring: small and firm, in the reading face (the mono
/// face draws its spaces too wide for a ring).
fn ring_style(compact: bool) -> TextStyle {
    let size = if compact { 8.5 } else { 10.0 };
    Role::Small.style().size(size, size + 3.0).weight(600.0)
}

/// The room a gauge takes in a card's corner (width, height), or `None`
/// for one drawn across the card. Pure.
pub fn corner(gauge: &Gauge, compact: bool) -> Option<(f64, f64)> {
    match gauge {
        Gauge::Ring { .. } if compact => Some((RING_COMPACT, RING_COMPACT)),
        Gauge::Ring { .. } => Some((RING, RING)),
        Gauge::Battery { .. } => {
            let (w, h) = if compact { BATTERY_COMPACT } else { BATTERY };
            Some((w + NUB.0 + 1.0, h))
        }
        Gauge::Bar { .. } | Gauge::Span { .. } | Gauge::Spark(_) => None,
    }
}

/// The height a gauge drawn across the card takes, its gaps included
/// (0 for one in the corner). Pure.
pub fn strip(gauge: &Gauge) -> f64 {
    match gauge {
        Gauge::Bar { .. } => BAR + STRIP_GAP,
        Gauge::Span { .. } => SPAN + STRIP_GAP,
        Gauge::Spark(_) => SPARK + STRIP_GAP,
        _ => 0.0,
    }
}

/// A share as drawn: within 0 and 1, nothing for what is not a number.
pub fn clamp(share: f32) -> f64 {
    if share.is_finite() {
        f64::from(share).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// The points of a chart `width` by `height` (y-up) for `values`,
/// oldest first, evenly spread from its left edge to its right, `inset`
/// kept at the top and bottom for the line's width. Pure.
pub fn chart_points(values: &[f32], width: f64, height: f64, inset: f64) -> Vec<(f64, f64)> {
    let n = values.len();
    if n == 0 {
        return Vec::new();
    }
    let room = (height - 2.0 * inset).max(0.0);
    let step = if n > 1 { width / (n - 1) as f64 } else { 0.0 };
    values
        .iter()
        .enumerate()
        .map(|(i, v)| (i as f64 * step, inset + clamp(*v) * room))
        .collect()
}

/// One cubic piece of a smooth line: its two handles and its end.
pub type Piece = ((f64, f64), (f64, f64), (f64, f64));

/// A smooth line through `points` (x growing) that never overshoots
/// them: a monotone cubic (Fritsch and Carlson), so a chart never dips
/// under nothing or past its top between two readings. Pure.
pub fn smooth(points: &[(f64, f64)]) -> Vec<Piece> {
    let n = points.len();
    if n < 2 {
        return Vec::new();
    }
    let slopes: Vec<f64> = points
        .windows(2)
        .map(|w| {
            let dx = w[1].0 - w[0].0;
            if dx.abs() < 1e-9 {
                0.0
            } else {
                (w[1].1 - w[0].1) / dx
            }
        })
        .collect();
    let mut tangents = vec![0.0; n];
    tangents[0] = slopes[0];
    tangents[n - 1] = slopes[n - 2];
    for i in 1..n - 1 {
        let (a, b) = (slopes[i - 1], slopes[i]);
        tangents[i] = if a * b <= 0.0 {
            0.0
        } else {
            // The harmonic mean keeps it within both.
            2.0 * a * b / (a + b)
        };
    }
    points
        .windows(2)
        .zip(tangents.windows(2))
        .map(|(p, t)| {
            let dx = p[1].0 - p[0].0;
            (
                (p[0].0 + dx / 3.0, p[0].1 + t[0] * dx / 3.0),
                (p[1].0 - dx / 3.0, p[1].1 - t[1] * dx / 3.0),
                p[1],
            )
        })
        .collect()
}

/// The line through `points`, smooth, and the area under it down to 0.
pub fn chart_paths(points: &[(f64, f64)]) -> (CFRetained<CGPath>, CFRetained<CGPath>) {
    let line = CGMutablePath::new();
    let area = CGMutablePath::new();
    let null = std::ptr::null();
    if let (Some(first), Some(last)) = (points.first(), points.last()) {
        let (l, a) = (Some(&*line), Some(&*area));
        // SAFETY: a null transform is the identity; both paths are live.
        unsafe {
            CGMutablePath::move_to_point(l, null, first.0, first.1);
            CGMutablePath::move_to_point(a, null, first.0, 0.0);
            CGMutablePath::add_line_to_point(a, null, first.0, first.1);
            for (c1, c2, to) in smooth(points) {
                CGMutablePath::add_curve_to_point(l, null, c1.0, c1.1, c2.0, c2.1, to.0, to.1);
                CGMutablePath::add_curve_to_point(a, null, c1.0, c1.1, c2.0, c2.1, to.0, to.1);
            }
            CGMutablePath::add_line_to_point(a, null, last.0, 0.0);
            CGMutablePath::close_subpath(a);
        }
    }
    (
        CFRetained::from(&*line as &CGPath),
        CFRetained::from(&*area as &CGPath),
    )
}

/// `points` with the first one again a step further left: a chart
/// sliding right as it moves on keeps its left edge drawn. Pure.
pub fn lead_in(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    match points {
        [first, second, ..] => {
            let step = second.0 - first.0;
            let mut out = Vec::with_capacity(points.len() + 1);
            out.push((first.0 - step, first.1));
            out.extend_from_slice(points);
            out
        }
        _ => points.to_vec(),
    }
}

/// A straight stroke from `from` to `to`.
fn segment(from: (f64, f64), to: (f64, f64)) -> CFRetained<CGPath> {
    let path = CGMutablePath::new();
    // SAFETY: a null transform is the identity; the path is live.
    unsafe {
        CGMutablePath::move_to_point(Some(&path), std::ptr::null(), from.0, from.1);
        CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), to.0, to.1);
    }
    CFRetained::from(&*path as &CGPath)
}

/// A circle `radius` around `center` from its top, clockwise (y-up):
/// a stroke's `strokeEnd` is then how full it is.
fn ring_path(center: (f64, f64), radius: f64) -> CFRetained<CGPath> {
    let path = CGMutablePath::new();
    let top = std::f64::consts::FRAC_PI_2;
    // SAFETY: a null transform is the identity; the path is live.
    unsafe {
        CGMutablePath::add_arc(
            Some(&path),
            std::ptr::null(),
            center.0,
            center.1,
            radius,
            top,
            top - 2.0 * std::f64::consts::PI,
            true,
        );
    }
    CFRetained::from(&*path as &CGPath)
}

/// A rounded rectangle.
fn rounded(rect: CGRect, radius: f64) -> CFRetained<CGPath> {
    // SAFETY: a null transform is the identity.
    unsafe { CGPath::with_rounded_rect(rect, radius, radius, std::ptr::null()) }
}

fn shape() -> Retained<CAShapeLayer> {
    let layer = CAShapeLayer::new();
    layer.setFillColor(None);
    // SAFETY: Core Animation's cap and join constants are immutable statics.
    unsafe {
        layer.setLineCap(kCALineCapRound);
        layer.setLineJoin(kCALineJoinRound);
    }
    layer
}

/// The colours a gauge is painted in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inks {
    /// What is filled: the card's colour where it reads on its `paper`.
    pub fill: Rgb,
    /// The quiet track under it.
    pub track: Rgb,
    /// The card's `paper`: a bolt cut out of a full battery.
    pub paper: Rgb,
    /// A word inside a ring.
    pub text: Rgb,
}

impl Inks {
    /// `fill` on `paper`, with `ink` for the track and the words.
    pub fn new(fill: Rgb, paper: Rgb, ink: Rgb, text: Rgb) -> Inks {
        Inks {
            fill,
            track: paper.mix(ink, TRACK),
            paper,
            text,
        }
    }
}

/// A gauge's layers, in a card or a ghost of it.
pub struct GaugeLayers {
    pub root: Retained<CALayer>,
    track: Retained<CAShapeLayer>,
    fill: Retained<CAShapeLayer>,
    /// A chart's area, a battery's bolt.
    extra: Retained<CAShapeLayer>,
    /// The newest reading's dot.
    dot: Retained<CAShapeLayer>,
    label: Line,
    gauge: Gauge,
    compact: bool,
    /// Where it was last placed, in the card.
    frame: CGRect,
    /// Painted and placed once: later changes move.
    shown: bool,
    /// How many readings a chart moved on by at its last paint.
    moved: Option<usize>,
}

impl GaugeLayers {
    pub fn new(gauge: &Gauge, compact: bool) -> GaugeLayers {
        let root = CALayer::new();
        let track = shape();
        let fill = shape();
        let extra = shape();
        let dot = shape();
        let label = Line::new(ring_style(compact));
        root.addSublayer(&track);
        root.addSublayer(&extra);
        root.addSublayer(&fill);
        root.addSublayer(&dot);
        root.addSublayer(&label.layer);
        // A chart is cut at its edges as it glides.
        root.setMasksToBounds(matches!(gauge, Gauge::Spark(_)));
        GaugeLayers {
            root,
            track,
            fill,
            extra,
            dot,
            label,
            gauge: gauge.clone(),
            compact,
            frame: CGRect::ZERO,
            shown: false,
            moved: None,
        }
    }

    /// Whether `gauge` is drawn the same way (a new figure moves it).
    pub fn same_kind(&self, gauge: &Gauge) -> bool {
        std::mem::discriminant(&self.gauge) == std::mem::discriminant(gauge)
    }

    /// Shows `gauge` in `inks`; its figure springs from where it was.
    pub fn paint(&mut self, gauge: &Gauge, inks: Inks) {
        // A chart that moved on by a reading or two glides on.
        self.moved = match (&self.gauge, gauge) {
            (Gauge::Spark(old), Gauge::Spark(new)) if self.shown => {
                super::monitor::moved_on(old, new)
            }
            _ => None,
        };
        self.gauge = gauge.clone();
        skin::quietly(|| {
            self.track.setStrokeColor(Some(&inks.track.cg()));
            self.track.setFillColor(None);
            self.fill.setStrokeColor(Some(&inks.fill.cg()));
            self.fill.setFillColor(None);
            self.extra.setFillColor(None);
            self.extra.setStrokeColor(None);
            self.dot.setHidden(true);
            match gauge {
                Gauge::Spark(_) => {
                    self.extra.setFillColor(Some(&inks.fill.cg_alpha(AREA)));
                    self.dot.setFillColor(Some(&inks.fill.cg()));
                    self.dot.setStrokeColor(Some(&inks.paper.cg()));
                    self.dot.setLineWidth(1.5);
                    self.dot.setHidden(false);
                }
                Gauge::Span { .. } => {
                    self.extra.setFillColor(Some(&inks.text.cg()));
                }
                Gauge::Battery { level, charging } => {
                    // The bolt cut out of what is full, else drawn in the colour.
                    let over = clamp(*level) >= 0.55;
                    let bolt = if over { inks.paper } else { inks.fill };
                    self.extra
                        .setFillColor(charging.then(|| bolt.cg()).as_deref());
                    self.track
                        .setStrokeColor(Some(&inks.fill.mix(inks.paper, 0.35).cg()));
                }
                _ => {}
            }
        });
        let label = match gauge {
            Gauge::Ring { label, .. } => label.as_str(),
            _ => "",
        };
        self.label.set_rgb(label, inks.text);
        skin::quietly(|| self.label.layer.setHidden(label.is_empty()));
        if self.frame.size.width > 0.0 {
            self.draw();
        }
    }

    /// Lays it out in `frame` (in the card, y-up).
    pub fn place(&mut self, frame: CGRect) {
        let moved = self.frame.size.width != frame.size.width
            || self.frame.size.height != frame.size.height;
        self.frame = frame;
        skin::quietly(|| self.root.setFrame(frame));
        if moved || !self.shown {
            self.shown = false;
            self.draw();
        }
    }

    /// The paths for its size, and its figure (sprung once it showed).
    fn draw(&mut self) {
        let size = self.frame.size;
        let (w, h) = (size.width, size.height);
        let animate = self.shown;
        let to = |layer: &CAShapeLayer, end: f64| {
            if animate {
                spring::animate(layer, "strokeEnd", end, MOVE);
            } else {
                spring::set(layer, "strokeEnd", end);
            }
        };
        match &self.gauge {
            Gauge::Ring { fill, .. } => {
                let stroke = if self.compact { 3.4 } else { RING_STROKE };
                let radius = (w.min(h) - stroke) / 2.0;
                let path = ring_path((w / 2.0, h / 2.0), radius);
                skin::quietly(|| {
                    for layer in [&self.track, &self.fill] {
                        layer.setPath(Some(&path));
                        layer.setLineWidth(stroke);
                    }
                    // A ring just begun still shows where it starts.
                    let fill = clamp(*fill);
                    self.fill.setHidden(fill <= 0.0);
                });
                to(&self.fill, clamp(*fill));
                let label = &self.label;
                label.place(((w - label.size.width) / 2.0).round(), h / 2.0);
            }
            Gauge::Battery { level, .. } => {
                let nub = NUB;
                let body = CGRect::new(
                    CGPoint::new(BATTERY_RIM / 2.0, BATTERY_RIM / 2.0),
                    CGSize::new(w - nub.0 - 1.0 - BATTERY_RIM, h - BATTERY_RIM),
                );
                let radius = (h / 3.6).round();
                let inner = 2.0 + BATTERY_RIM / 2.0;
                let fill_h = (body.size.height - 2.0 * inner + BATTERY_RIM).max(1.0);
                let y = h / 2.0;
                let x0 = body.origin.x + inner;
                let x1 = body.origin.x + body.size.width - inner;
                let outline = rounded(body, radius);
                let nub_rect = CGRect::new(
                    CGPoint::new(w - nub.0, (h - nub.1) / 2.0),
                    CGSize::new(nub.0, nub.1),
                );
                skin::quietly(|| {
                    self.track.setPath(Some(&outline));
                    self.track.setLineWidth(BATTERY_RIM);
                    self.fill.setPath(Some(&segment((x0, y), (x1, y))));
                    self.fill.setLineWidth(fill_h);
                    // SAFETY: Core Animation's cap constants are immutable statics.
                    unsafe { self.fill.setLineCap(kCALineCapButt) };
                    self.fill.setHidden(false);
                    // The nub, filled in the colour of the outline.
                    self.dot.setHidden(false);
                    self.dot.setPath(Some(&rounded(nub_rect, 1.2)));
                    self.dot.setFillColor(self.track.strokeColor().as_deref());
                    self.dot.setLineWidth(0.0);
                    let side = (fill_h + 4.0).min(h - 2.0);
                    let (fill, _) = Icon::Bolt.paths(side);
                    self.extra.setPath(Some(&fill));
                    self.extra.setFrame(CGRect::new(
                        CGPoint::new(
                            (body.origin.x + (body.size.width - side) / 2.0).round(),
                            ((h - side) / 2.0).round(),
                        ),
                        CGSize::new(side, side),
                    ));
                });
                to(&self.fill, clamp(*level));
            }
            Gauge::Bar { fill } => {
                let y = h / 2.0;
                let path = segment((BAR / 2.0, y), ((w - BAR / 2.0).max(BAR / 2.0), y));
                skin::quietly(|| {
                    for layer in [&self.track, &self.fill] {
                        layer.setPath(Some(&path));
                        layer.setLineWidth(BAR);
                    }
                    self.fill.setHidden(clamp(*fill) <= 0.0);
                });
                to(&self.fill, clamp(*fill));
            }
            Gauge::Span { from, to: end } => {
                let y = h / 2.0;
                let reach = (w - SPAN).max(0.0);
                let start = SPAN / 2.0 + clamp(*from) * reach;
                let stop = SPAN / 2.0 + clamp(*end).max(clamp(*from)) * reach;
                // The hours ahead: a mark at each, under the block.
                let ticks = CGMutablePath::new();
                for hour in 1..SPAN_HOURS {
                    let x = SPAN / 2.0 + reach * hour as f64 / SPAN_HOURS as f64;
                    let dot = CGRect::new(
                        CGPoint::new(x - SPAN_TICK / 2.0, y - SPAN_TICK / 2.0),
                        CGSize::new(SPAN_TICK, SPAN_TICK),
                    );
                    // SAFETY: a null transform is the identity; the path is live.
                    unsafe {
                        CGMutablePath::add_ellipse_in_rect(Some(&ticks), std::ptr::null(), dot)
                    };
                }
                skin::quietly(|| {
                    self.track.setPath(Some(&segment(
                        (SPAN_TRACK / 2.0, y),
                        (w - SPAN_TRACK / 2.0, y),
                    )));
                    self.track.setLineWidth(SPAN_TRACK);
                    self.extra
                        .setPath(Some(&CFRetained::from(&*ticks as &CGPath)));
                    self.extra.setFrame(CGRect::new(CGPoint::ZERO, size));
                    self.fill.setPath(Some(&segment((start, y), (stop, y))));
                    self.fill.setLineWidth(SPAN);
                    self.fill.setHidden(false);
                    // Now, at the track's start: a small notch of the colour.
                    self.dot.setHidden(false);
                    self.dot.setLineWidth(0.0);
                    self.dot.setFillColor(self.fill.strokeColor().as_deref());
                    self.dot.setPath(Some(&rounded(
                        CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(2.0, h)),
                        1.0,
                    )));
                });
                spring::set(&self.fill, "strokeEnd", 1.0);
            }
            Gauge::Spark(values) => {
                let inset = SPARK_LINE / 2.0 + SPARK_DOT / 2.0;
                let points = chart_points(values, w - SPARK_DOT / 2.0, h, inset);
                // One more step to the left, out of sight: what shows there
                // while it glides on.
                let (line, area) = chart_paths(&lead_in(&points));
                skin::quietly(|| {
                    self.track.setPath(Some(&segment((0.0, 0.5), (w, 0.5))));
                    self.track.setLineWidth(1.0);
                    self.fill.setPath(Some(&line));
                    self.fill.setLineWidth(SPARK_LINE);
                    self.fill.setHidden(points.len() < 2);
                    self.extra.setPath(Some(&area));
                    self.extra.setFrame(CGRect::new(CGPoint::ZERO, size));
                    match points.last() {
                        Some(&(x, y)) => {
                            // Its own small square, so it pops around its middle.
                            self.dot.setHidden(false);
                            self.dot.setFrame(CGRect::new(
                                CGPoint::new(x - SPARK_DOT / 2.0, y - SPARK_DOT / 2.0),
                                CGSize::new(SPARK_DOT, SPARK_DOT),
                            ));
                            self.dot.setPath(Some(&rounded(
                                CGRect::new(CGPoint::ZERO, CGSize::new(SPARK_DOT, SPARK_DOT)),
                                SPARK_DOT / 2.0,
                            )));
                        }
                        None => self.dot.setHidden(true),
                    }
                });
                spring::set(&self.fill, "strokeEnd", 1.0);
                let step = if points.len() > 1 {
                    (w - SPARK_DOT / 2.0) / (points.len() - 1) as f64
                } else {
                    0.0
                };
                if let Some(k) = self.moved.take().filter(|_| animate && !motion::reduced()) {
                    for layer in [&*self.fill, &*self.extra, &*self.dot] {
                        super::monitor::glide(layer, k as f64 * step, CARD_GLIDE);
                    }
                    super::monitor::pop(&self.dot);
                }
            }
        }
        self.shown = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corner_gauges_keep_room_and_strips_take_a_line() {
        let ring = Gauge::Ring {
            fill: 0.4,
            label: "5 h".into(),
        };
        assert_eq!(corner(&ring, false), Some((RING, RING)));
        assert!(corner(&ring, true).unwrap().0 < RING);
        assert_eq!(strip(&ring), 0.0);
        let bar = Gauge::Bar { fill: 0.7 };
        assert_eq!(corner(&bar, false), None);
        assert!(strip(&bar) > BAR);
        assert!(ring.in_corner() && !bar.in_corner());
        let spark = Gauge::Spark(vec![0.1, 0.4]);
        assert_eq!(corner(&spark, false), None, "across the card");
        assert!(strip(&spark) > SPARK);
    }

    #[test]
    fn a_chart_leads_in_from_a_step_left_of_its_edge() {
        let points = [(0.0, 1.0), (10.0, 2.0), (20.0, 3.0)];
        assert_eq!(lead_in(&points)[0], (-10.0, 1.0));
        assert_eq!(lead_in(&points)[1..], points);
        assert_eq!(lead_in(&points[..1]), points[..1].to_vec());
    }

    #[test]
    fn a_share_is_clamped_and_nothing_for_nan() {
        assert_eq!(clamp(1.7), 1.0);
        assert_eq!(clamp(-0.2), 0.0);
        assert_eq!(clamp(f32::NAN), 0.0);
        assert_eq!(clamp(0.25), 0.25);
    }

    #[test]
    fn a_chart_spreads_its_readings_over_its_width() {
        let points = chart_points(&[0.0, 0.5, 1.0], 100.0, 40.0, 2.0);
        assert_eq!(points, vec![(0.0, 2.0), (50.0, 20.0), (100.0, 38.0)]);
        assert!(chart_points(&[], 100.0, 40.0, 2.0).is_empty());
        // One reading sits at the left edge, and draws no line.
        assert_eq!(chart_points(&[0.3], 100.0, 40.0, 0.0).len(), 1);
        assert!(smooth(&chart_points(&[0.3], 100.0, 40.0, 0.0)).is_empty());
    }

    #[test]
    fn the_smooth_line_never_overshoots_its_readings() {
        let values = [0.0, 0.0, 1.0, 0.1, 0.1, 0.9, 1.0, 1.0];
        let points = chart_points(&values, 70.0, 100.0, 0.0);
        let pieces = smooth(&points);
        assert_eq!(pieces.len(), points.len() - 1);
        // Every handle stays within the readings it joins: no dip under 0.
        for (piece, pair) in pieces.iter().zip(points.windows(2)) {
            let (low, high) = (pair[0].1.min(pair[1].1), pair[0].1.max(pair[1].1));
            for handle in [piece.0, piece.1] {
                assert!(
                    handle.1 >= low - 1e-9 && handle.1 <= high + 1e-9,
                    "{handle:?} past {pair:?}"
                );
            }
            assert_eq!(piece.2, pair[1]);
        }
        // Flat stays flat.
        for piece in &pieces[..1] {
            assert_eq!((piece.0).1, 0.0);
        }
    }
}
