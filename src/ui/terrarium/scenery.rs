//! The case's paper layers that nobody touches: the sky in three flat
//! bands for the hour, the ground with its rounded bank, and the habitat's
//! decor between them (docs/design.md). Each is a plain,
//! non-flipped view of shape layers, so their paths read y up.

use std::cell::Cell;

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::NSView;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGMutablePath, CGPath};
use objc2_foundation::{NSArray, NSNumber, NSPoint, NSRect, NSString};
use objc2_quartz_core::{
    CABasicAnimation, CACurrentMediaTime, CAKeyframeAnimation, CALayer, CAMediaTiming,
    CAMediaTimingFunction, CAShapeLayer, CATransition, kCALineCapRound,
    kCAMediaTimingFunctionEaseInEaseOut, kCATransitionFade,
};

use super::layout::{self, BAND_TOPS};
use crate::ui::design::habitat::{
    Decor, Facet, FloaterShape, Floaters, Panes, Shape, Side, Stem, Tuft,
};
use crate::ui::design::motion;
use crate::ui::design::palette::Token;
use crate::ui::design::palette::{self, Palette};
use crate::ui::design::pebble::{self, Radii};
use crate::ui::design::sky::{self, SkyPhase};
use crate::ui::design::spring::REDUCED_FADE;
use crate::ui::design::views::skin;

/// A plain layer-backed view whose layer draws nothing itself.
fn layer_view(mtm: MainThreadMarker, frame: NSRect) -> (Retained<NSView>, Retained<CALayer>) {
    let holder = NSView::initWithFrame(NSView::alloc(mtm), frame);
    holder.setWantsLayer(true);
    let layer = holder.layer().expect("a view that wants a layer has one");
    (holder, layer)
}

fn cg(rect: NSRect) -> CGRect {
    CGRect::new(
        CGPoint::new(rect.origin.x, rect.origin.y),
        CGSize::new(rect.size.width, rect.size.height),
    )
}

/// A band of paper from `top` (y down from the view's top) to the bottom
/// of a view `size` big, its top edge two humps: the corners' radii as
/// shares of the width and heights, left then right, cut as the habitat's
/// ground is.
fn bank(
    size: CGSize,
    top: f64,
    left: (f64, f64),
    right: (f64, f64),
    facets: Option<&[(f64, f64)]>,
    clumps: Option<&[(f64, f64)]>,
    waves: Option<&[(f64, f64)]>,
) -> objc2_core_foundation::CFRetained<CGPath> {
    let height = (size.height - top).max(0.0);
    if let Some(clumps) = clumps.filter(|clumps| !clumps.is_empty()) {
        return foliage(size.width, height, clumps);
    }
    if let Some(waves) = waves.filter(|waves| waves.len() >= 2) {
        return swell(size.width, height, waves, 0.0);
    }
    if let Some(points) = facets.filter(|points| points.len() >= 2) {
        // Layered stone: the edge a faceted line, each point that far
        // under the band's top.
        let path = CGMutablePath::new();
        let w = size.width;
        // SAFETY: a fresh path, points within the view.
        unsafe {
            CGMutablePath::move_to_point(Some(&path), std::ptr::null(), 0.0, 0.0);
            for &(x, dip) in points {
                CGMutablePath::add_line_to_point(
                    Some(&path),
                    std::ptr::null(),
                    x * w,
                    (height - dip).max(0.0),
                );
            }
            CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), w, 0.0);
            CGMutablePath::close_subpath(Some(&path));
        }
        return objc2_core_foundation::CFRetained::from(&*path as &CGPath);
    }
    let rect = CGRect::new(CGPoint::ZERO, CGSize::new(size.width, height));
    let w = size.width;
    let radii = Radii(
        [
            (left.0 * w, left.1),
            (right.0 * w, right.1),
            (0.0, 0.0),
            (0.0, 0.0),
        ],
        crate::ui::design::habitat::current().forms.ground.cut,
    );
    pebble::path(rect, radii)
}

/// A band of foliage `width` wide whose top is `height` up: its edge a row
/// of round clumps, each where it ends (a share of the width) and how high
/// it bulges over the edge's foot, the tallest touching the top.
fn foliage(
    width: f64,
    height: f64,
    clumps: &[(f64, f64)],
) -> objc2_core_foundation::CFRetained<CGPath> {
    let tallest = clumps.iter().map(|c| c.1).fold(0.0, f64::max);
    let foot = (height - tallest).max(0.0);
    let path = CGMutablePath::new();
    let mut x0 = 0.0;
    // SAFETY: a fresh path, points within the view.
    unsafe {
        CGMutablePath::move_to_point(Some(&path), std::ptr::null(), 0.0, 0.0);
        CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), 0.0, foot);
        for &(end, bulge) in clumps {
            let x1 = end * width;
            // A round dome: its controls straight over its two feet.
            let up = foot + bulge * 4.0 / 3.0;
            CGMutablePath::add_curve_to_point(
                Some(&path),
                std::ptr::null(),
                x0 + (x1 - x0) * 0.04,
                up,
                x1 - (x1 - x0) * 0.04,
                up,
                x1,
                foot,
            );
            x0 = x1;
        }
        CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), width, 0.0);
        CGMutablePath::close_subpath(Some(&path));
    }
    objc2_core_foundation::CFRetained::from(&*path as &CGPath)
}

/// A band `width` wide whose top is `height` up, its edge a smooth swell
/// through `points` (each a share of the width and how high it rises over
/// the edge's foot, the highest touching the top), carried on `pad`
/// points past each side (a band that slides aside never shows its end).
pub fn swell(
    width: f64,
    height: f64,
    points: &[(f64, f64)],
    pad: f64,
) -> objc2_core_foundation::CFRetained<CGPath> {
    let tallest = points.iter().map(|p| p.1).fold(0.0, f64::max);
    let foot = (height - tallest).max(0.0);
    let at = |i: usize| {
        let (x, up) = points[i.min(points.len() - 1)];
        (x * width, foot + up)
    };
    let path = CGMutablePath::new();
    let first = at(0);
    let last = at(points.len() - 1);
    // SAFETY: a fresh path, points within the view (and the pad).
    unsafe {
        CGMutablePath::move_to_point(Some(&path), std::ptr::null(), -pad, 0.0);
        CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), -pad, first.1);
        CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), first.0, first.1);
        // Catmull-Rom through the points, as cubic curves: each control a
        // sixth of the way along its neighbours' chord, so the edge is
        // smooth where two curves meet.
        for i in 0..points.len() - 1 {
            let p0 = at(i.saturating_sub(1));
            let (p1, p2) = (at(i), at(i + 1));
            let p3 = at(i + 2);
            let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0);
            let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0);
            CGMutablePath::add_curve_to_point(
                Some(&path),
                std::ptr::null(),
                c1.0,
                c1.1,
                c2.0,
                c2.1,
                p2.0,
                p2.1,
            );
        }
        CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), width + pad, last.1);
        CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), width + pad, 0.0);
        CGMutablePath::close_subpath(Some(&path));
    }
    objc2_core_foundation::CFRetained::from(&*path as &CGPath)
}

/// The sky: three flat bands of the phase's colors, crossfaded when the
/// phase changes.
pub struct Sky {
    pub view: Retained<NSView>,
    bands: [Retained<CAShapeLayer>; 3],
    phase: Cell<SkyPhase>,
    /// A snapshot's hour holds until it is let go.
    pinned: Cell<bool>,
}

impl Sky {
    pub fn new(mtm: MainThreadMarker, frame: NSRect) -> Sky {
        let (view, layer) = layer_view(mtm, frame);
        let bands = [
            CAShapeLayer::new(),
            CAShapeLayer::new(),
            CAShapeLayer::new(),
        ];
        for band in &bands {
            layer.addSublayer(band);
        }
        let phase = SkyPhase::now();
        palette::set_phase(phase);
        let sky = Sky {
            view,
            bands,
            phase: Cell::new(phase),
            pinned: Cell::new(false),
        };
        sky.layout();
        sky
    }

    pub fn phase(&self) -> SkyPhase {
        self.phase.get()
    }

    /// Shapes the bands to the view's size.
    pub fn layout(&self) {
        let CGSize { width, height } = self.view.bounds().size;
        let size = CGSize::new(width, height);
        skin::quietly(|| {
            let full = CGRect::new(CGPoint::ZERO, size);
            self.bands[0].setPath(Some(&pebble::path(full, Radii::uniform(0.0))));
            // The second and third bands' humps: the habitat's.
            let ground = crate::ui::design::habitat::current().forms.ground;
            let humps = ground.sky;
            for (i, (band, (top, (left, right)))) in self.bands[1..]
                .iter()
                .zip(BAND_TOPS.iter().zip(humps))
                .enumerate()
            {
                let facets = ground.strata.map(|strata| strata.sky[i]);
                let clumps = ground.foliage.map(|foliage| foliage.sky[i]);
                let waves = ground.shore.map(|shore| shore.sky[i]);
                band.setPath(Some(&bank(size, *top, left, right, facets, clumps, waves)));
            }
        });
    }

    /// Colors the bands for the phase shown.
    pub fn paint(&self, palette: &Palette) {
        let colors = palette.sky(self.phase.get());
        skin::quietly(|| {
            for (band, color) in self.bands.iter().zip(colors) {
                band.setFillColor(Some(&color.cg()));
            }
        });
    }

    /// Moves to the phase of the hour now, crossfading over [`sky::CROSSFADE`]
    /// (a quick fade with Reduce Motion); whether it changed.
    pub fn follow_clock(&self, palette: &Palette) -> bool {
        if self.pinned.get() {
            return false;
        }
        let now = SkyPhase::now();
        if now == self.phase.get() {
            return false;
        }
        let fade = CATransition::animation();
        // SAFETY: the transition type constants are immutable statics.
        fade.setType(unsafe { kCATransitionFade });
        fade.setDuration(if motion::reduced() {
            REDUCED_FADE
        } else {
            sky::CROSSFADE
        });
        if let Some(layer) = self.view.layer() {
            layer.addAnimation_forKey(&fade, Some(&NSString::from_str("phase")));
        }
        self.phase.set(now);
        self.paint(palette);
        // The ground and the shadows on the sky follow it.
        palette::set_phase(now);
        true
    }

    /// Moves to the hour's phase at once, without a crossfade (the window
    /// opening after hours closed); whether it changed.
    pub fn catch_up(&self, palette: &Palette) -> bool {
        let now = SkyPhase::now();
        if self.pinned.get() || now == self.phase.get() {
            return false;
        }
        self.phase.set(now);
        self.paint(palette);
        palette::set_phase(now);
        true
    }

    /// Shows `phase` and keeps it (snapshots); `None` follows the clock again.
    pub fn pin(&self, phase: Option<SkyPhase>, palette: &Palette) {
        self.pinned.set(phase.is_some());
        let phase = phase.unwrap_or_else(SkyPhase::now);
        self.phase.set(phase);
        self.paint(palette);
        palette::set_phase(phase);
    }
}

/// The ground: `soil` from its rounded bank down to the case's bottom,
/// a ledge of layered stone with its seams, turf over earth, or foam
/// lapping over the sea.
pub struct Ground {
    pub view: Retained<NSView>,
    /// The turf's clumps (foliage) or the foam (a shore), over the soil.
    turf: Retained<CAShapeLayer>,
    soil: Retained<CAShapeLayer>,
    seams: Retained<CAShapeLayer>,
}

impl Ground {
    /// A ground filling `frame`, whose top is the bank's highest point,
    /// the habitat's hill above the ground's straight edge.
    pub fn new(mtm: MainThreadMarker, frame: NSRect) -> Ground {
        let (view, layer) = layer_view(mtm, frame);
        let turf = CAShapeLayer::new();
        layer.addSublayer(&turf);
        let soil = CAShapeLayer::new();
        layer.addSublayer(&soil);
        let seams = CAShapeLayer::new();
        layer.addSublayer(&seams);
        let ground = Ground {
            view,
            turf,
            soil,
            seams,
        };
        ground.layout();
        ground
    }

    pub fn layout(&self) {
        let CGSize { width, height } = self.view.bounds().size;
        let size = CGSize::new(width, height);
        let ground = crate::ui::design::habitat::current().forms.ground;
        let bank_humps = ground.bank;
        let ledge = ground.strata.map(|strata| strata.ledge);
        // The seams: the ledge's line again, deeper in the rock.
        let seams = CGMutablePath::new();
        if let Some(strata) = ground.strata {
            for depth in strata.seams {
                for (i, &(x, dip)) in strata.ledge.iter().enumerate() {
                    let (x, y) = (x * width, (height - dip - depth).max(0.0));
                    // SAFETY: a fresh path, points within the view.
                    unsafe {
                        if i == 0 {
                            CGMutablePath::move_to_point(Some(&seams), std::ptr::null(), x, y);
                        } else {
                            CGMutablePath::add_line_to_point(Some(&seams), std::ptr::null(), x, y);
                        }
                    }
                }
            }
        }
        let clumps = ground.foliage.map(|foliage| foliage.ground);
        let earth = ground.foliage.map(|foliage| foliage.earth);
        let shore = ground.shore;
        // Turf: its clumps in moss, the soil the same clumps lower under it;
        // or foam, the sea's own swell lower under it.
        let sill = ground.sill;
        let turf = ground
            .foliage
            .map(|foliage| foliage.turf)
            .or(shore.map(|shore| shore.wash))
            .or(sill.map(|sill| sill.top))
            .unwrap_or(0.0);
        if let Some(sill) = sill {
            // The sill's shade under its nose, the seams between its
            // boards from there down.
            let y = (height - sill.top - sill.shade.0).max(0.0);
            // SAFETY: a fresh path, points within the view.
            unsafe {
                CGMutablePath::move_to_point(Some(&seams), std::ptr::null(), 0.0, y);
                CGMutablePath::add_line_to_point(Some(&seams), std::ptr::null(), width, y);
                for share in sill.joints {
                    let x = (share * width).round();
                    CGMutablePath::move_to_point(Some(&seams), std::ptr::null(), x, y);
                    CGMutablePath::add_line_to_point(Some(&seams), std::ptr::null(), x, 0.0);
                }
            }
        }
        skin::quietly(|| {
            self.turf
                .setHidden(clumps.is_none() && shore.is_none() && sill.is_none());
            if let Some(clumps) = clumps {
                self.turf.setPath(Some(&foliage(width, height, clumps)));
            } else if let Some(shore) = shore {
                self.turf
                    .setPath(Some(&swell(width, height, shore.foam, shore.lap.abs())));
            } else if sill.is_some() {
                // The sill's top, its whole depth in the sun.
                let top = CGRect::new(CGPoint::ZERO, CGSize::new(width, height));
                self.turf
                    .setPath(Some(&pebble::path(top, Radii::uniform(0.0))));
            }
            self.soil.setPath(Some(&bank(
                size,
                turf,
                bank_humps.0,
                bank_humps.1,
                ledge,
                earth,
                shore.map(|shore| shore.sea),
            )));
            self.seams.setPath(Some(&seams));
            self.seams.setFillColor(None);
            self.seams
                .setLineWidth(sill.map_or(1.5, |sill| sill.shade.1));
            // SAFETY: the line join constants are immutable statics.
            self.seams
                .setLineJoin(unsafe { objc2_quartz_core::kCALineJoinBevel });
        });
        self.animate();
    }

    /// The foam's lap, or with Reduce Motion (or no shore) none: it lies
    /// still.
    pub fn animate(&self) {
        self.turf.removeAllAnimations();
        let Some(shore) = crate::ui::design::habitat::current().forms.ground.shore else {
            return;
        };
        if motion::reduced() || shore.lap == 0.0 || shore.period <= 0.0 {
            return;
        }
        self.turf.addAnimation_forKey(
            &sliding(shore.lap, shore.period, CACurrentMediaTime()),
            Some(&NSString::from_str("lap")),
        );
    }

    pub fn paint(&self, palette: &Palette) {
        // The foam of a shore, the sun on a sill's top, the turf of
        // foliage.
        let ground = crate::ui::design::habitat::current().forms.ground;
        let turf = if ground.shore.is_some() || ground.sill.is_some() {
            Token::Bubble
        } else {
            Token::Moss2
        };
        skin::quietly(|| {
            self.turf.setFillColor(Some(&palette.cg(turf)));
            self.soil.setFillColor(Some(&palette.cg(Token::Soil)));
            self.seams
                .setStrokeColor(Some(&palette.cg(Token::SoilCast)));
        });
    }
}

/// A fleck of crystal dust `size` wide: four points, its waist a third of
/// its reach, in a box from the origin.
fn fleck(size: f64) -> objc2_core_foundation::CFRetained<CGPath> {
    let path = CGMutablePath::new();
    let (c, r, w) = (size / 2.0, size / 2.0, size / 2.0 * 0.32);
    let points = [
        (c, c + r),
        (c + w, c + w),
        (c + r, c),
        (c + w, c - w),
        (c, c - r),
        (c - w, c - w),
        (c - r, c),
        (c - w, c + w),
    ];
    for (index, (x, y)) in points.into_iter().enumerate() {
        // SAFETY: a null transform is the identity; the path is new and mutable.
        unsafe {
            if index == 0 {
                CGMutablePath::move_to_point(Some(&path), std::ptr::null(), x, y);
            } else {
                CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), x, y);
            }
        }
    }
    CGMutablePath::close_subpath(Some(&path));
    objc2_core_foundation::CFRetained::from(&*path as &CGPath)
}

/// A gull's wings, as it flaps or glides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wings {
    Up,
    Down,
    Glide,
}

/// A far seagull `size` wide, in a box from the origin (y up): two wings
/// meeting at its body, a little below their shoulders, stroked.
fn gull(size: f64, wings: Wings) -> objc2_core_foundation::CFRetained<CGPath> {
    let path = CGMutablePath::new();
    let (w, mid) = (size, size / 2.0);
    // Its tips' and shoulders' heights, of its size.
    let (tip, shoulder) = match wings {
        Wings::Up => (0.78, 0.7),
        Wings::Down => (0.22, 0.62),
        Wings::Glide => (0.5, 0.66),
    };
    let body = 0.42 * size;
    // SAFETY: a fresh path and finite points.
    unsafe {
        CGMutablePath::move_to_point(Some(&path), std::ptr::null(), 0.0, tip * size);
        CGMutablePath::add_quad_curve_to_point(
            Some(&path),
            std::ptr::null(),
            w * 0.27,
            shoulder * size + 0.12 * size,
            mid,
            body,
        );
        CGMutablePath::add_quad_curve_to_point(
            Some(&path),
            std::ptr::null(),
            w * 0.73,
            shoulder * size + 0.12 * size,
            w,
            tip * size,
        );
    }
    objc2_core_foundation::CFRetained::from(&*path as &CGPath)
}

/// A dandelion seed `size` tall, in a box from the origin (y up): a small
/// seed at its foot, its beak rising from it, and a crown of fine rays
/// fanning out over the beak's top, stroked; the seed filled too.
pub fn seed(size: f64) -> objc2_core_foundation::CFRetained<CGPath> {
    let path = CGMutablePath::new();
    let mid = size / 2.0;
    let (seed_w, seed_h) = (0.14 * size, 0.24 * size);
    let top = 0.6 * size;
    // SAFETY: a fresh path and finite points.
    unsafe {
        CGMutablePath::add_ellipse_in_rect(
            Some(&path),
            std::ptr::null(),
            CGRect::new(
                CGPoint::new(mid - seed_w / 2.0, 0.0),
                CGSize::new(seed_w, seed_h),
            ),
        );
        CGMutablePath::move_to_point(Some(&path), std::ptr::null(), mid, seed_h);
        CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), mid, top);
        // Seven rays from 15 to 165 degrees, each its length again a
        // little shorter toward the sides.
        for i in 0..7 {
            let a = (15.0 + 25.0 * i as f64).to_radians();
            let reach = 0.4 * size * (0.82 + 0.18 * a.sin());
            CGMutablePath::move_to_point(Some(&path), std::ptr::null(), mid, top);
            CGMutablePath::add_line_to_point(
                Some(&path),
                std::ptr::null(),
                mid + reach * a.cos(),
                top + reach * a.sin(),
            );
        }
    }
    objc2_core_foundation::CFRetained::from(&*path as &CGPath)
}

/// The glass's bars over a sky `width` wide down to `ground_top` (y down
/// in a view `height` high): one along each of the sky's band edges, one
/// up at each muntin's share of the width; y up.
pub fn glazing(
    panes: &Panes,
    width: f64,
    height: f64,
    ground_top: f64,
) -> objc2_core_foundation::CFRetained<CGPath> {
    let path = CGMutablePath::new();
    let bar = panes.bar;
    let rect = |x: f64, y: f64, w: f64, h: f64| {
        CGRect::new(CGPoint::new(x, height - y - h), CGSize::new(w, h))
    };
    // SAFETY: a fresh path and finite rects.
    unsafe {
        for top in BAND_TOPS {
            if top + bar < ground_top {
                CGMutablePath::add_rect(
                    Some(&path),
                    std::ptr::null(),
                    rect(0.0, top - bar / 2.0, width, bar),
                );
            }
        }
        for share in panes.muntins {
            let x = (share * width - bar / 2.0).round();
            CGMutablePath::add_rect(Some(&path), std::ptr::null(), rect(x, 0.0, bar, ground_top));
        }
    }
    objc2_core_foundation::CFRetained::from(&*path as &CGPath)
}

/// The beams of sun through the glass, from under its first bar down to
/// `ground_top` (y down in a view `width` by `height`): flat slanting
/// bands; y up.
pub fn beams(
    panes: &Panes,
    width: f64,
    height: f64,
    ground_top: f64,
) -> objc2_core_foundation::CFRetained<CGPath> {
    let path = CGMutablePath::new();
    let top = BAND_TOPS[0] + panes.bar / 2.0;
    let fall = (ground_top - top).max(0.0);
    let lean = fall * panes.beams.slant.to_radians().tan();
    let (y_top, y_bottom) = (height - top, height - ground_top);
    for &(share, band) in panes.beams.bands {
        let x = share * width;
        // SAFETY: a fresh path and finite points.
        unsafe {
            CGMutablePath::move_to_point(Some(&path), std::ptr::null(), x, y_top);
            CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), x + band, y_top);
            CGMutablePath::add_line_to_point(
                Some(&path),
                std::ptr::null(),
                x + band - lean,
                y_bottom,
            );
            CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), x - lean, y_bottom);
            CGMutablePath::close_subpath(Some(&path));
        }
    }
    objc2_core_foundation::CFRetained::from(&*path as &CGPath)
}

/// A facet's shape in a tuft's box `height` high, y up.
fn facet_path(shape: &Shape, height: f64) -> objc2_core_foundation::CFRetained<CGPath> {
    match shape {
        Shape::Polygon(points) => {
            let path = CGMutablePath::new();
            for (index, (x, y)) in points.iter().enumerate() {
                let y = height - y;
                // SAFETY: a null transform is the identity; the path is new and mutable.
                unsafe {
                    if index == 0 {
                        CGMutablePath::move_to_point(Some(&path), std::ptr::null(), *x, y);
                    } else {
                        CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), *x, y);
                    }
                }
            }
            CGMutablePath::close_subpath(Some(&path));
            objc2_core_foundation::CFRetained::from(&*path as &CGPath)
        }
        Shape::Pebble((x, y, w, h), radii) => {
            let rect = CGRect::new(CGPoint::new(*x, height - y - h), CGSize::new(*w, *h));
            pebble::path(rect, *radii)
        }
        Shape::Curve(points) => {
            let path = CGMutablePath::new();
            if let Some(&(x, y)) = points.first() {
                // SAFETY: a null transform is the identity; the path is new and mutable.
                unsafe {
                    CGMutablePath::move_to_point(Some(&path), std::ptr::null(), x, height - y);
                    for [c1, c2, end] in points[1..].as_chunks::<3>().0 {
                        CGMutablePath::add_curve_to_point(
                            Some(&path),
                            std::ptr::null(),
                            c1.0,
                            height - c1.1,
                            c2.0,
                            height - c2.1,
                            end.0,
                            height - end.1,
                        );
                    }
                }
                CGMutablePath::close_subpath(Some(&path));
            }
            objc2_core_foundation::CFRetained::from(&*path as &CGPath)
        }
    }
}

/// How far floater `index` has drifted aside `f` of the way up its rise,
/// for a habitat's `drift`: one slow sway each way, every other floater
/// the other way first.
pub fn floater_drift(drift: f64, index: usize, f: f64) -> f64 {
    let side = if index.is_multiple_of(2) { 1.0 } else { -1.0 };
    side * drift * (std::f64::consts::TAU * f).sin()
}

/// Where a floater is `t` seconds into its rise of `period`: how far up,
/// as a share of its rise, and how opaque (it fades in, then out).
pub fn floater_at(t: f64, period: f64) -> (f64, f64) {
    let f = (t / period).rem_euclid(1.0);
    let opacity = if f < 0.1 {
        0.9 * f / 0.1
    } else if f < 0.8 {
        0.9 - 0.2 * (f - 0.1) / 0.7
    } else {
        0.7 * (1.0 - (f - 0.8) / 0.2)
    };
    (f, opacity)
}

/// Floater `index`'s place across the pond (a share of it, spread evenly
/// over however many there are, a little jittered), its period and how far
/// into it it starts.
pub fn floater_track(floaters: &Floaters, index: usize) -> (f64, f64, f64) {
    let count = floaters.count.max(1) as f64;
    let jitter = ((index % 3) as f64 - 1.0) * 0.2;
    let across = (index as f64 + 0.5 + jitter) / count;
    let (short, long) = floaters.periods;
    let period = (short + (index % 4) as f64 * 0.5).min(long);
    let delay = index as f64 * 0.83;
    (across, period, delay)
}

define_class!(
    /// A view no click lands on: the decor drawn over the case's pebbles.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleDecorView"]
    pub struct DecorView;

    impl DecorView {
        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, _point: NSPoint) -> Option<Retained<NSView>> {
            None
        }
    }
);

impl DecorView {
    fn new(mtm: MainThreadMarker, frame: NSRect) -> Retained<DecorView> {
        let blank = Self::alloc(mtm).set_ivars(());
        // SAFETY: `initWithFrame:` is how an NSView starts; this one was
        // just allocated and is initialised only here.
        unsafe { msg_send![super(blank), initWithFrame: frame] }
    }
}

/// A tuft's stems and the layer drawing each.
type StemLayers = Vec<(Stem, Retained<CAShapeLayer>)>;
/// A tuft's facets and the layer drawing each.
type FacetLayers = Vec<(Facet, Retained<CAShapeLayer>)>;
/// A tuft's box, its stems and its facets.
type TuftLayers = Vec<(Tuft, Retained<CALayer>, StemLayers, FacetLayers)>;

/// The habitat's decor: floaters rising behind the case's pebbles, tufts
/// standing on the ground's edge (behind the nav and the sheet, so they
/// never cross a control), looping until motion is reduced.
pub struct DecorLayers {
    /// Behind the ground and the pebbles: the floaters.
    pub view: Retained<NSView>,
    /// In front of the ground, behind the nav and the sheet: the tufts,
    /// which no click lands on.
    pub front: Retained<DecorView>,
    decor: Decor,
    tufts: TuftLayers,
    floaters: Vec<Retained<CAShapeLayer>>,
    /// The greenhouse's glass and the sun's beams through it, behind the
    /// floaters (`habitat::Panes`).
    glass: Option<Glass>,
    /// The width the loops were started for: a new one starts them again.
    width: Cell<f64>,
    /// How high the floaters rise: the habitat's rise, less when the room
    /// under what covers them (the nav) is shorter.
    rise: Cell<f64>,
}

/// A greenhouse's glazing bars and the beams of sun through its glass.
struct Glass {
    panes: Panes,
    bars: Retained<CAShapeLayer>,
    beams: Retained<CAShapeLayer>,
}

/// The tufts', the floaters' and the glass's layers of `decor`, added to
/// `front` and `back`.
fn decor_layers(
    back: &CALayer,
    front: &CALayer,
    decor: &Decor,
) -> (TuftLayers, Vec<Retained<CAShapeLayer>>, Option<Glass>) {
    let glass = decor.panes.map(|panes| {
        let beams = CAShapeLayer::new();
        back.addSublayer(&beams);
        let bars = CAShapeLayer::new();
        back.addSublayer(&bars);
        Glass { panes, bars, beams }
    });
    let tufts = decor
        .tufts
        .iter()
        .map(|tuft| {
            let box_layer = CALayer::new();
            front.addSublayer(&box_layer);
            let facets = tuft
                .facets
                .iter()
                .map(|facet| {
                    let shape = CAShapeLayer::new();
                    box_layer.addSublayer(&shape);
                    (*facet, shape)
                })
                .collect();
            let stems = tuft
                .stems
                .iter()
                .map(|stem| {
                    let shape = CAShapeLayer::new();
                    shape.setFillColor(None);
                    shape.setLineWidth(stem.width);
                    // SAFETY: Core Animation's line cap constants are immutable statics.
                    shape.setLineCap(unsafe { kCALineCapRound });
                    box_layer.addSublayer(&shape);
                    (*stem, shape)
                })
                .collect();
            (*tuft, box_layer, stems, facets)
        })
        .collect();
    let floaters = (0..decor.floaters.count)
        .map(|_| {
            let ring = CAShapeLayer::new();
            if matches!(
                decor.floaters.shape,
                FloaterShape::Ring | FloaterShape::Gull | FloaterShape::Seed
            ) {
                ring.setFillColor(None);
                ring.setLineWidth(decor.floaters.ring);
                // SAFETY: Core Animation's line cap and join constants are
                // immutable statics.
                unsafe {
                    ring.setLineCap(kCALineCapRound);
                    ring.setLineJoin(objc2_quartz_core::kCALineJoinRound);
                }
            }
            back.addSublayer(&ring);
            ring
        })
        .collect();
    (tufts, floaters, glass)
}

impl DecorLayers {
    pub fn new(mtm: MainThreadMarker, frame: NSRect, decor: Decor) -> DecorLayers {
        let (view, layer) = layer_view(mtm, frame);
        let front = DecorView::new(mtm, frame);
        front.setWantsLayer(true);
        let front_layer = front.layer().expect("a view that wants a layer has one");
        let (tufts, floaters, glass) = decor_layers(&layer, &front_layer, &decor);
        DecorLayers {
            view,
            front,
            decor,
            tufts,
            floaters,
            glass,
            width: Cell::new(0.0),
            rise: Cell::new(decor.floaters.rise),
        }
    }

    /// Another habitat's decor in place of this one (`habitat::set_current`):
    /// its layers made anew, laid out and started at the next `layout`.
    pub fn set_decor(&mut self, decor: Decor) {
        if decor == self.decor {
            return;
        }
        for (_, box_layer, _, _) in &self.tufts {
            box_layer.removeFromSuperlayer();
        }
        for ring in &self.floaters {
            ring.removeFromSuperlayer();
        }
        if let Some(glass) = &self.glass {
            glass.bars.removeFromSuperlayer();
            glass.beams.removeFromSuperlayer();
        }
        let (Some(back), Some(front)) = (self.view.layer(), self.front.layer()) else {
            return;
        };
        let (tufts, floaters, glass) = decor_layers(&back, &front, &decor);
        self.decor = decor;
        self.tufts = tufts;
        self.floaters = floaters;
        self.glass = glass;
        self.width.set(0.0);
        self.rise.set(decor.floaters.rise);
    }

    /// Places the tufts on the ground's edge at `ground_top` and the
    /// floaters rising out of it across `pond` (from and to, in x), no
    /// higher than `ceiling` (the nav's bottom: they never show between its
    /// pebbles), where nothing covers them (both y down in the view). The
    /// loops run on where they are; a new width or rise starts them again.
    pub fn layout(&self, ground_top: f64, pond: (f64, f64), ceiling: f64) {
        let bounds = self.view.bounds();
        self.front.setFrame(bounds);
        let (width, height) = (bounds.size.width, bounds.size.height);
        skin::quietly(|| {
            for (tuft, box_layer, stems, facets) in &self.tufts {
                let (w, h) = tuft.size;
                let x = match tuft.side {
                    Side::Left => tuft.inset,
                    Side::Right => width - tuft.inset - w,
                };
                let frame = layout::flip(layout::rect(x, ground_top - h, w, h), height);
                box_layer.setFrame(cg(frame));
                if tuft.mirrored {
                    // About the box's middle, its anchor point: it stays in place.
                    box_layer.setSublayerTransform(objc2_quartz_core::CATransform3D {
                        m11: -1.0,
                        ..identity()
                    });
                }
                for (facet, shape) in facets {
                    shape.setBounds(CGRect::new(CGPoint::ZERO, CGSize::new(w, h)));
                    // A facet that sways turns about its pivot.
                    let (px, py) = facet.sway.map_or((w / 2.0, h / 2.0), |sway| sway.pivot);
                    shape.setAnchorPoint(CGPoint::new(px / w, (h - py) / h));
                    shape.setPosition(CGPoint::new(px, h - py));
                    shape.setPath(Some(&facet_path(&facet.shape, h)));
                }
                for (stem, shape) in stems {
                    let [foot, c1, c2, tip] = stem.curve;
                    let up = |(px, py): (f64, f64)| (px - foot.0, h - py);
                    let path = CGMutablePath::new();
                    let ((x0, y0), (x1, y1), (x2, y2), (x3, y3)) =
                        (up(foot), up(c1), up(c2), up(tip));
                    // SAFETY: a null transform is the identity; the path is new and mutable.
                    unsafe {
                        CGMutablePath::move_to_point(Some(&path), std::ptr::null(), x0, y0);
                        CGMutablePath::add_curve_to_point(
                            Some(&path),
                            std::ptr::null(),
                            x1,
                            y1,
                            x2,
                            y2,
                            x3,
                            y3,
                        );
                    }
                    shape.setPath(Some(&path));
                    // The stem sways about its foot.
                    shape.setBounds(CGRect::new(CGPoint::ZERO, CGSize::new(1.0, 1.0)));
                    shape.setAnchorPoint(CGPoint::ZERO);
                    shape.setPosition(CGPoint::new(foot.0, h - foot.1));
                }
            }
            let floaters = &self.decor.floaters;
            for (index, ring) in self.floaters.iter().enumerate() {
                let size = floaters.sizes[index % floaters.sizes.len()];
                let (across, _, _) = floater_track(floaters, index);
                ring.setBounds(CGRect::new(CGPoint::ZERO, CGSize::new(size, size)));
                let circle = CGRect::new(CGPoint::ZERO, CGSize::new(size, size));
                let path = match floaters.shape {
                    FloaterShape::Ring | FloaterShape::Mote => {
                        pebble::path(circle, Radii::uniform(size / 2.0))
                    }
                    FloaterShape::Fleck => fleck(size),
                    FloaterShape::Gull => gull(size, Wings::Glide),
                    FloaterShape::Seed => seed(size),
                };
                ring.setPath(Some(&path));
                ring.setPosition(CGPoint::new(
                    (pond.0 + (pond.1 - pond.0) * across).round(),
                    height - ground_top + size / 2.0,
                ));
            }
            if let Some(glass) = &self.glass {
                glass
                    .bars
                    .setPath(Some(&glazing(&glass.panes, width, height, ground_top)));
                glass
                    .beams
                    .setPath(Some(&beams(&glass.panes, width, height, ground_top)));
            }
        });
        let biggest = floaters_biggest(&self.decor.floaters);
        let rise = self
            .decor
            .floaters
            .rise
            .min(ground_top - ceiling - biggest)
            .max(0.0)
            .round();
        let new_rise = self.rise.replace(rise) != rise;
        if self.width.replace(width) != width || new_rise {
            self.animate();
        }
    }

    pub fn paint(&self, palette: &Palette) {
        skin::quietly(|| {
            for (_, _, stems, facets) in &self.tufts {
                for (stem, shape) in stems {
                    shape.setStrokeColor(Some(&palette.cg(stem.color)));
                }
                for (facet, shape) in facets {
                    shape.setFillColor(Some(&palette.cg(facet.color)));
                }
            }
            let color = palette.cg(self.decor.floaters.color);
            for ring in &self.floaters {
                match self.decor.floaters.shape {
                    FloaterShape::Ring | FloaterShape::Gull => ring.setStrokeColor(Some(&color)),
                    FloaterShape::Fleck | FloaterShape::Mote => ring.setFillColor(Some(&color)),
                    FloaterShape::Seed => {
                        ring.setStrokeColor(Some(&color));
                        ring.setFillColor(Some(&color));
                    }
                }
            }
            if let Some(glass) = &self.glass {
                glass.bars.setFillColor(Some(&palette.cg(Token::SkyCast)));
                glass.beams.setFillColor(Some(&palette.cg(Token::Bubble)));
                // No sun at night; only a hint of it on a dark page.
                glass.beams.setHidden(palette.phase == SkyPhase::Night);
                let dim = match palette.mode {
                    palette::Mode::Light => 1.0,
                    palette::Mode::Dark => 0.35,
                };
                glass
                    .beams
                    .setOpacity((glass.panes.beams.opacity * dim) as f32);
            }
        });
    }

    /// Starts the loops, or with Reduce Motion stops them: the reeds stand
    /// still, the crystals hold their light and the bubbles or flecks go.
    pub fn animate(&self) {
        let reduced = motion::reduced();
        let now = CACurrentMediaTime();
        let numbers = |values: &[f64]| {
            let numbers: Vec<_> = values.iter().map(|v| NSNumber::new_f64(*v)).collect();
            NSArray::from_retained_slice(&numbers)
        };
        for (_, _, _, facets) in &self.tufts {
            for (facet, shape) in facets {
                shape.removeAllAnimations();
                skin::quietly(|| shape.setOpacity(1.0));
                let Some(glint) = facet.glint else {
                    continue;
                };
                if reduced {
                    continue;
                }
                // Lit, fading slowly to faint and back, holding lit a while.
                let fade =
                    CAKeyframeAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
                // SAFETY: arrays of NSNumber are valid values and key times.
                unsafe {
                    fade.setValues(Some(&any(numbers(&[1.0, 1.0, glint.faint, 1.0]))));
                }
                fade.setKeyTimes(Some(&numbers(&[0.0, 0.35, 0.65, 1.0])));
                // SAFETY: the timing function name constants are immutable statics.
                fade.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(unsafe {
                    kCAMediaTimingFunctionEaseInEaseOut
                })));
                fade.setDuration(glint.period);
                fade.setRepeatCount(f32::INFINITY);
                fade.setTimeOffset(glint.delay);
                fade.setBeginTime(now);
                shape.addAnimation_forKey(&fade, Some(&NSString::from_str("glint")));
            }
            for (facet, shape) in facets {
                let Some(sway) = facet.sway else {
                    continue;
                };
                if reduced {
                    continue;
                }
                shape.addAnimation_forKey(
                    &swaying(sway.swing, sway.period, sway.delay, now),
                    Some(&NSString::from_str("sway")),
                );
            }
        }
        for (_, _, stems, _) in &self.tufts {
            for (stem, shape) in stems {
                shape.removeAllAnimations();
                if reduced {
                    continue;
                }
                shape.addAnimation_forKey(
                    &swaying(stem.swing, stem.period, stem.delay, now),
                    Some(&NSString::from_str("sway")),
                );
            }
        }
        if let Some(glass) = &self.glass {
            // The beams slide aside and back as the sun moves.
            glass.beams.removeAllAnimations();
            let beams = glass.panes.beams;
            if !reduced && beams.drift != 0.0 && beams.period > 0.0 {
                glass.beams.addAnimation_forKey(
                    &sliding(beams.drift, beams.period, now),
                    Some(&NSString::from_str("sun")),
                );
            }
        }
        let floaters = &self.decor.floaters;
        for (index, ring) in self.floaters.iter().enumerate() {
            ring.removeAllAnimations();
            let (_, period, delay) = floater_track(floaters, index);
            // At rest it shows where it is in its rise at the start, as
            // a still frame of the loop (a snapshot draws it so).
            let (up, opacity) = floater_at(delay, period);
            skin::quietly(|| {
                ring.setHidden(reduced);
                ring.setOpacity(opacity as f32);
                ring.setTransform(objc2_quartz_core::CATransform3D {
                    m41: floater_drift(floaters.drift, index, up),
                    m42: up * self.rise.get(),
                    ..identity()
                });
            });
            if reduced {
                continue;
            }
            let rise = CAKeyframeAnimation::animationWithKeyPath(Some(&NSString::from_str(
                "transform.translation.y",
            )));
            let fade =
                CAKeyframeAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
            // SAFETY: arrays of NSNumber are valid values and key times.
            unsafe {
                rise.setValues(Some(&any(numbers(&[0.0, self.rise.get()]))));
                fade.setValues(Some(&any(numbers(&[0.0, 0.9, 0.7, 0.0]))));
            }
            rise.setKeyTimes(Some(&numbers(&[0.0, 1.0])));
            fade.setKeyTimes(Some(&numbers(&[0.0, 0.1, 0.8, 1.0])));
            if floaters.shape == FloaterShape::Mote {
                // A mote twinkles as it drifts: dimming and coming back
                // twice, each its own way.
                let (values, times) = twinkle(index);
                // SAFETY: arrays of NSNumber are valid values and key times.
                unsafe { fade.setValues(Some(&any(numbers(&values)))) };
                fade.setKeyTimes(Some(&numbers(&times)));
            }
            let mut animations = vec![("rise", rise), ("fade", fade)];
            if floaters.shape == FloaterShape::Gull {
                // A gull flaps twice, then glides the rest of its way.
                let size = floaters.sizes[index % floaters.sizes.len()];
                let flap =
                    CAKeyframeAnimation::animationWithKeyPath(Some(&NSString::from_str("path")));
                let wings = [
                    Wings::Glide,
                    Wings::Up,
                    Wings::Down,
                    Wings::Up,
                    Wings::Down,
                    Wings::Glide,
                    Wings::Glide,
                ];
                let paths: Vec<Retained<objc2::runtime::AnyObject>> = wings
                    .iter()
                    .map(|w| {
                        let path = gull(size, *w);
                        // SAFETY: a CGPath is an object Core Animation takes
                        // as a path value.
                        unsafe {
                            Retained::retain(
                                (&*path as *const CGPath)
                                    .cast::<objc2::runtime::AnyObject>()
                                    .cast_mut(),
                            )
                        }
                        .expect("a live path")
                    })
                    .collect();
                // SAFETY: an array of CGPaths, as the path key path expects.
                unsafe { flap.setValues(Some(&NSArray::from_retained_slice(&paths))) };
                let start = 0.05 + (index % 3) as f64 * 0.04;
                let beat = 0.045;
                flap.setKeyTimes(Some(&numbers(&[
                    0.0,
                    start,
                    start + beat,
                    start + 2.0 * beat,
                    start + 3.0 * beat,
                    start + 4.0 * beat,
                    1.0,
                ])));
                animations.push(("flap", flap));
            }
            if floaters.drift != 0.0 {
                // The sway aside, sampled along the rise.
                let aside = CAKeyframeAnimation::animationWithKeyPath(Some(&NSString::from_str(
                    "transform.translation.x",
                )));
                let steps: Vec<f64> = (0..=16).map(|i| i as f64 / 16.0).collect();
                let offsets: Vec<f64> = steps
                    .iter()
                    .map(|f| floater_drift(floaters.drift, index, *f))
                    .collect();
                // SAFETY: arrays of NSNumber are valid values and key times.
                unsafe { aside.setValues(Some(&any(numbers(&offsets)))) };
                aside.setKeyTimes(Some(&numbers(&steps)));
                animations.push(("drift", aside));
            }
            for (key, animation) in animations {
                animation.setDuration(period);
                animation.setRepeatCount(f32::INFINITY);
                animation.setTimeOffset(delay);
                animation.setBeginTime(now);
                ring.addAnimation_forKey(&animation, Some(&NSString::from_str(key)));
            }
        }
    }
}

/// A slide `by` points aside and back over `period` seconds, from `now`,
/// easing at both ends: foam lapping on the shore.
fn sliding(by: f64, period: f64, now: f64) -> Retained<CABasicAnimation> {
    let slide = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str(
        "transform.translation.x",
    )));
    // SAFETY: NSNumber is a valid value for a scalar key path.
    unsafe {
        slide.setFromValue(Some(&NSNumber::new_f64(-by)));
        slide.setToValue(Some(&NSNumber::new_f64(by)));
    }
    slide.setDuration(period / 2.0);
    slide.setAutoreverses(true);
    slide.setRepeatCount(f32::INFINITY);
    slide.setBeginTime(now);
    // SAFETY: the timing function name constants are immutable statics.
    slide.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(unsafe {
        kCAMediaTimingFunctionEaseInEaseOut
    })));
    slide
}

/// A sway from and to `swing` (degrees, clockwise on screen) and back
/// over `period` seconds, `delay` into it, from `now`.
fn swaying(swing: (f64, f64), period: f64, delay: f64, now: f64) -> Retained<CABasicAnimation> {
    // Clockwise on screen is negative y up.
    let (from, to) = (-swing.0.to_radians(), -swing.1.to_radians());
    let sway =
        CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("transform.rotation.z")));
    // SAFETY: NSNumber is a valid value for a scalar key path.
    unsafe {
        sway.setFromValue(Some(&NSNumber::new_f64(from)));
        sway.setToValue(Some(&NSNumber::new_f64(to)));
    }
    sway.setDuration(period / 2.0);
    sway.setAutoreverses(true);
    sway.setRepeatCount(f32::INFINITY);
    sway.setTimeOffset(delay);
    sway.setBeginTime(now);
    // SAFETY: the timing function name constants are immutable statics.
    sway.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(unsafe {
        kCAMediaTimingFunctionEaseInEaseOut
    })));
    sway
}

/// A mote's opacity along its rise, and when: it comes in, dims and
/// brightens twice (mote `index`'s own way), and goes.
pub fn twinkle(index: usize) -> (Vec<f64>, Vec<f64>) {
    let shift = (index % 3) as f64 * 0.05;
    (
        vec![0.0, 0.95, 0.3, 0.95, 0.35, 0.85, 0.0],
        vec![0.0, 0.1, 0.28 + shift, 0.45 + shift, 0.6 + shift, 0.78, 1.0],
    )
}

/// The largest floater's size.
fn floaters_biggest(floaters: &Floaters) -> f64 {
    floaters.sizes.iter().copied().fold(0.0, f64::max)
}

/// An array of `T` as an array of objects, as Core Animation takes values.
pub fn any<T: objc2::Message>(array: Retained<NSArray<T>>) -> Retained<NSArray> {
    // SAFETY: an array of `T` is an array of objects.
    unsafe { Retained::cast_unchecked(array) }
}

fn identity() -> objc2_quartz_core::CATransform3D {
    objc2_quartz_core::CATransform3D {
        m11: 1.0,
        m12: 0.0,
        m13: 0.0,
        m14: 0.0,
        m21: 0.0,
        m22: 1.0,
        m23: 0.0,
        m24: 0.0,
        m31: 0.0,
        m32: 0.0,
        m33: 1.0,
        m34: 0.0,
        m41: 0.0,
        m42: 0.0,
        m43: 0.0,
        m44: 1.0,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_decor_view_class_registers() {
        use objc2::ClassType;
        let class = super::DecorView::class();
        assert_eq!(class.name().to_str(), Ok("WibbleDecorView"));
        assert!(class.instance_method(objc2::sel!(hitTest:)).is_some());
    }

    use super::*;
    use crate::ui::design::habitat;

    #[test]
    fn a_floater_drifts_aside_and_back_its_neighbour_the_other_way() {
        assert_eq!(floater_drift(7.0, 0, 0.0), 0.0);
        assert!((floater_drift(7.0, 0, 0.25) - 7.0).abs() < 1e-9);
        assert!((floater_drift(7.0, 1, 0.25) + 7.0).abs() < 1e-9);
        assert!(floater_drift(7.0, 2, 1.0).abs() < 1e-9);
        // Without a drift, it rises straight.
        assert_eq!(floater_drift(0.0, 3, 0.4), 0.0);
    }

    #[test]
    fn a_swell_runs_smooth_through_its_points_its_highest_at_the_top() {
        let points = [(0.0, 2.0), (0.3, 8.0), (0.6, 1.0), (1.0, 5.0)];
        let path = swell(200.0, 30.0, &points, 6.0);
        let bounds = CGPath::path_bounding_box(Some(&path));
        // From the pad left of the band to the pad right of it, from its
        // bottom up to its top (a curve may bulge a hair past a point).
        assert!((bounds.origin.x + 6.0).abs() < 1e-9);
        assert!((bounds.size.width - 212.0).abs() < 1e-9);
        assert!(bounds.origin.y.abs() < 1e-9);
        assert!((bounds.size.height - 30.0).abs() < 1.0, "{bounds:?}");
        // Its crest where its highest point is, a trough where its lowest.
        let inside = |x: f64, y: f64| {
            // SAFETY: a null transform is the identity; the path is live.
            unsafe {
                CGPath::contains_point(Some(&path), std::ptr::null(), CGPoint::new(x, y), false)
            }
        };
        assert!(inside(60.0, 29.5));
        assert!(!inside(120.0, 25.0));
    }

    #[test]
    fn a_gull_flaps_its_wings_up_and_down_about_its_body() {
        let height = |wings| {
            let bounds = CGPath::path_bounding_box(Some(&gull(12.0, wings)));
            (bounds.origin.y, bounds.origin.y + bounds.size.height)
        };
        let (up, down, glide) = (height(Wings::Up), height(Wings::Down), height(Wings::Glide));
        assert!(
            up.1 > glide.1 && glide.1 > down.1 - 1e-9,
            "{up:?} {glide:?} {down:?}"
        );
        assert!(down.0 < up.0, "its tips drop below its body");
        let bounds = CGPath::path_bounding_box(Some(&gull(12.0, Wings::Glide)));
        assert!((bounds.size.width - 12.0).abs() < 1e-9);
    }

    #[test]
    fn a_dandelion_seed_stands_on_its_seed_under_its_crown() {
        let bounds = CGPath::path_bounding_box(Some(&seed(12.0)));
        assert!(bounds.origin.y.abs() < 1e-9, "its seed at the foot");
        assert!(bounds.size.height <= 12.0 && bounds.size.height > 9.0);
        assert!(bounds.origin.x >= 0.0 && bounds.origin.x + bounds.size.width <= 12.0);
    }

    #[test]
    fn the_glass_bars_the_sky_and_its_beams_fall_to_the_ground() {
        let panes = habitat::SPRIG.decor.panes.expect("the sprig's glass");
        let (width, height, ground) = (800.0, 600.0, 570.0);
        let bars = CGPath::path_bounding_box(Some(&glazing(&panes, width, height, ground)));
        // From the case's top down to the ground, across its width.
        assert!((bars.origin.y - (height - ground)).abs() < 1e-9);
        assert!((bars.origin.y + bars.size.height - height).abs() < 1e-9);
        assert!((bars.size.width - width).abs() < 1e-9);
        let beams = CGPath::path_bounding_box(Some(&beams(&panes, width, height, ground)));
        // From under the first bar, never over the top band's row.
        let top = height - beams.origin.y - beams.size.height;
        assert!(top >= BAND_TOPS[0], "{top}");
        assert!((beams.origin.y - (height - ground)).abs() < 1e-9);
    }

    #[test]
    fn a_floater_fades_in_rises_and_fades_out() {
        assert_eq!(floater_at(0.0, 7.0), (0.0, 0.0));
        let (up, opacity) = floater_at(0.7, 7.0);
        assert!((up - 0.1).abs() < 1e-9 && (opacity - 0.9).abs() < 1e-9);
        let (_, opacity) = floater_at(5.6, 7.0);
        assert!((opacity - 0.7).abs() < 1e-9);
        let (_, opacity) = floater_at(6.999, 7.0);
        assert!(opacity < 0.01);
    }

    #[test]
    fn floaters_spread_across_and_keep_to_their_periods() {
        let mut floaters = habitat::current().decor.floaters;
        // However many a habitat has, they stay in its pond.
        for count in [1, 4, 30] {
            floaters.count = count;
            assert!((0..count).all(|i| (0.0..1.0).contains(&floater_track(&floaters, i).0)));
        }
        floaters.count = habitat::current().decor.floaters.count;
        let tracks: Vec<_> = (0..floaters.count)
            .map(|i| floater_track(&floaters, i))
            .collect();
        for window in tracks.windows(2) {
            assert!(window[1].0 > window[0].0);
        }
        assert!(tracks.iter().all(|(across, period, _)| {
            (0.0..1.0).contains(across)
                && *period >= floaters.periods.0
                && *period <= floaters.periods.1
        }));
    }
}
