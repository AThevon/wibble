//! The live readings a panel shows: a reading over time as a small area
//! chart ([`Block::Graph`]), readings side by side as gauges
//! ([`Block::Meters`]), and who takes what as bars beside each app's icon
//! ([`Block::Shares`]). Each sits on a quiet `paper2` pebble, as the
//! panel's facts do, words first and figures after them.
//!
//! A chart glides: when a new reading comes, the line drawn with it
//! starts where the old one was and slides left over the time between two
//! readings, so the chart moves on as a strip of paper rather than
//! jumping (still with Reduce Motion). A gauge springs to its new
//! fill. Colours come from the theme's roles, made to keep 3:1 on the
//! pebble; never a gradient, never a glow: the area under a line is the
//! line's colour, flat and faint.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityImageRole, NSAccessibilityStaticTextRole, NSImage,
    NSImageScaling, NSImageView, NSView, NSWorkspace,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{
    CABasicAnimation, CALayer, CAMediaTiming, CAMediaTimingFunction, CAShapeLayer,
    kCAFillModeBackwards, kCAMediaTimingFunctionEaseOut, kCAMediaTimingFunctionLinear,
};

use super::card::tint_ink;
use super::gauge::{self, chart_paths, chart_points};
use crate::module::pocket::Tint;
use crate::module::{Graph, Meter, Share};
use crate::ui::design::color::Rgb;
use crate::ui::design::elevation::Elevation;
use crate::ui::design::motion;
use crate::ui::design::palette::{self, Palette, Token};
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::spring::{self, Spring};
use crate::ui::design::typography::{Role, TextStyle};
use crate::ui::design::views::icon_view::IconView;
use crate::ui::design::views::skin;
use crate::ui::design::views::{Paragraph, Pebble};

/// Inside a pebble, on its sides and above and under what it holds.
const PAD_X: f64 = space::M;
const PAD_Y: f64 = space::M;
/// A chart's height, and the gap between its line of words and it.
const CHART: f64 = 52.0;
const CHART_GAP: f64 = space::S;
/// The line under a chart, and how the area under its line is filled.
const AREA: f64 = 0.22;
const LINE: f64 = 2.0;
const SECOND: f64 = 1.6;
const DOT: f64 = 6.0;
/// Between two gauges side by side, and their bar.
const METER_GAP: f64 = space::S;
const BAR: f64 = 6.0;
const BAR_GAP: f64 = space::S;
/// Between a pip and the next.
const PIP_GAP: f64 = 4.0;
/// A line of a list of shares: its height, the app's icon, the bar's
/// width and the figure's room.
const SHARE_LINE: f64 = 30.0;
const SHARE_GAP: f64 = 4.0;
const APP_ICON: f64 = 22.0;
const SHARE_BAR: f64 = 84.0;
const SHARE_FIGURE: f64 = 44.0;
/// Between an icon and its words.
const ICON_GAP: f64 = 6.0;
/// A gauge's new fill.
const MOVE: Spring = Spring::new(0.5, 0.8);
/// The newest reading's dot popping as it comes.
const POP: Spring = Spring::new(0.42, 0.45);
/// A chart drawing itself in as the panel opens, and the gauges filling
/// one after the other.
const DRAW_IN: f64 = 0.7;
const STAGGER: f64 = 0.06;
/// How strong a track is: `paper2` this far toward `ink`.
const TRACK: f64 = 0.12;

/// The colour of a reading tinted `tint` on its `paper2` pebble: the
/// role where it keeps 3:1, else mixed toward `ink`; the accent for
/// `Plain`.
fn ink_of(tint: Tint, palette: &Palette) -> Rgb {
    // On the monitor, `loop` is strain (full, hot, low): a warm attention
    // colour, never a green that reads as healthy.
    if tint == Tint::Loop {
        let (warm, ink, paper) = (
            palette.rgb(Token::Error),
            palette.rgb(Token::Ink),
            palette.rgb(Token::Paper2),
        );
        return (0..=20)
            .map(|step| warm.mix(ink, f64::from(step) * 0.05))
            .find(|each| each.contrast(paper) >= 3.0)
            .unwrap_or(ink);
    }
    let tint = if tint == Tint::Plain {
        Tint::Accent
    } else {
        tint
    };
    tint_ink(tint, palette, 3.0).unwrap_or(palette.rgb(Token::Accent))
}

fn track_of(palette: &Palette) -> Rgb {
    palette
        .rgb(Token::Paper2)
        .mix(palette.rgb(Token::Ink), TRACK)
}

fn quiet_pebble(mtm: MainThreadMarker, variant: Variant) -> Retained<Pebble> {
    Pebble::new(
        mtm,
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
        PebbleSize::L,
        variant,
        Token::Paper2,
        Elevation::Flat,
    )
}

fn text(mtm: MainThreadMarker, text: &str, style: TextStyle, color: Token) -> Retained<Paragraph> {
    let view = Paragraph::new(mtm, text, style, color, false);
    // Read with its block, as one element.
    view.setAccessibilityElement(false);
    view
}

/// How a figure is set: the labels' mono face, a little bigger.
fn figure_style() -> TextStyle {
    TextStyle {
        tabular: true,
        ..Role::Body.style()
    }
}

/// The words before a figure: read first.
fn words_style() -> TextStyle {
    Role::BodyStrong.style()
}

/// A view's frame from the top of a y-up parent `height` tall.
fn from_top(height: f64, x: f64, top: f64, size: NSSize) -> NSRect {
    NSRect::new(
        NSPoint::new(x.round(), (height - top - size.height).round()),
        size,
    )
}

/// How many readings `new` moved on from `old`: the old ones but the
/// newest found again `k` places earlier, for `k` of 1 to 4. Pure.
pub fn moved_on(old: &[f32], new: &[f32]) -> Option<usize> {
    let n = old.len();
    if n < 3 || new.len() != n {
        return None;
    }
    (1..=4.min(n - 2)).find(|&k| {
        // The newest old reading may still have changed: left out.
        old[k..n - 1]
            .iter()
            .zip(&new[..n - 1 - k])
            .all(|(a, b)| (a - b).abs() < 1e-4)
    })
}

/// The chart's ivars: what it shows, and its layers.
pub struct ChartIvars {
    values: RefCell<Vec<f32>>,
    line: RefCell<Vec<f32>>,
    tint: Cell<Tint>,
    every: Cell<f32>,
    /// What slides: the area, its line, the second line and the dot.
    plot: Retained<CALayer>,
    area: Retained<CAShapeLayer>,
    stroke: Retained<CAShapeLayer>,
    second: Retained<CAShapeLayer>,
    dot: Retained<CAShapeLayer>,
    base: Retained<CAShapeLayer>,
    /// Drawn with readings once: it draws itself in the first time.
    drawn: Cell<bool>,
}

define_class!(
    /// A small area chart that glides as readings come.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleChartView"]
    #[ivars = ChartIvars]
    pub struct ChartView;

    impl ChartView {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }
    }
);

impl ChartView {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let shape = || {
            let layer = CAShapeLayer::new();
            layer.setFillColor(None);
            layer
        };
        let this = Self::alloc(mtm).set_ivars(ChartIvars {
            values: RefCell::new(Vec::new()),
            line: RefCell::new(Vec::new()),
            tint: Cell::new(Tint::Accent),
            every: Cell::new(1.0),
            plot: CALayer::new(),
            area: shape(),
            stroke: shape(),
            second: shape(),
            dot: shape(),
            base: shape(),
            drawn: Cell::new(false),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        if let Some(host) = view.layer() {
            host.setMasksToBounds(true);
            let ivars = view.ivars();
            host.addSublayer(&ivars.base);
            host.addSublayer(&ivars.plot);
            ivars.plot.addSublayer(&ivars.area);
            ivars.plot.addSublayer(&ivars.stroke);
            ivars.plot.addSublayer(&ivars.second);
            ivars.plot.addSublayer(&ivars.dot);
        }
        for layer in [&view.ivars().stroke, &view.ivars().second] {
            // SAFETY: Core Animation's cap and join constants are immutable statics.
            unsafe {
                layer.setLineCap(objc2_quartz_core::kCALineCapRound);
                layer.setLineJoin(objc2_quartz_core::kCALineJoinRound);
            }
        }
        palette::watch(&*view, Self::restyle);
        view
    }

    /// Shows `graph`'s readings: glides on when they moved on from the
    /// last ones.
    pub fn show(&self, graph: &Graph) {
        let ivars = self.ivars();
        let moved = moved_on(&ivars.values.borrow(), &graph.values);
        ivars.values.replace(graph.values.clone());
        ivars.line.replace(graph.line.clone());
        ivars.tint.set(graph.tint);
        ivars.every.set(graph.every.max(0.1));
        self.draw(moved);
    }

    /// Sized again: drawn for the new size.
    pub fn resize(&self, size: NSSize) {
        if self.frame().size != size {
            self.setFrameSize(size);
            self.draw(None);
        }
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        let ink = ink_of(ivars.tint.get(), &palette);
        skin::quietly(|| {
            ivars.area.setFillColor(Some(&ink.cg_alpha(AREA)));
            ivars.stroke.setStrokeColor(Some(&ink.cg()));
            ivars.second.setStrokeColor(Some(&palette.cg(Token::Ink2)));
            ivars.dot.setFillColor(Some(&ink.cg()));
            ivars.dot.setStrokeColor(Some(&palette.cg(Token::Paper2)));
            ivars.base.setStrokeColor(Some(&track_of(&palette).cg()));
        });
        if let Some(host) = self.layer() {
            skin::set_scale(&host, skin::backing_scale(self));
        }
    }

    /// The paths for the size and the readings; a glide of `moved`
    /// readings from where the old line was.
    fn draw(&self, moved: Option<usize>) {
        let ivars = self.ivars();
        let size = self.frame().size;
        let (w, h) = (size.width, size.height);
        if w <= 1.0 || h <= 1.0 {
            return;
        }
        let values = ivars.values.borrow();
        let inset = DOT / 2.0 + 1.0;
        // The newest reading's dot stays whole at the right edge.
        let room = w - DOT / 2.0 - 1.0;
        let points = chart_points(&values, room, h, inset);
        // A step more on the left, out of sight, for when it glides on.
        let (line, area) = chart_paths(&gauge::lead_in(&points));
        let second_points = chart_points(&ivars.line.borrow(), room, h, inset);
        let (second, _) = chart_paths(&gauge::lead_in(&second_points));
        let step = if values.len() > 1 {
            room / (values.len() - 1) as f64
        } else {
            0.0
        };
        skin::quietly(|| {
            ivars
                .plot
                .setFrame(CGRect::new(CGPoint::ZERO, CGSize::new(w, h)));
            ivars.area.setPath(Some(&area));
            ivars.stroke.setPath(Some(&line));
            ivars.stroke.setLineWidth(LINE);
            ivars.second.setPath(Some(&second));
            ivars.second.setLineWidth(SECOND);
            ivars.second.setHidden(second_points.len() < 2);
            ivars.base.setPath(Some(&base_path(w)));
            ivars.base.setLineWidth(1.0);
            match points.last() {
                Some(&(x, y)) => {
                    // Its own small square, so it pops around its middle.
                    ivars.dot.setHidden(false);
                    ivars.dot.setLineWidth(2.0);
                    ivars.dot.setFrame(CGRect::new(
                        CGPoint::new(x - DOT / 2.0, y - DOT / 2.0),
                        CGSize::new(DOT, DOT),
                    ));
                    ivars.dot.setPath(Some(&dot_path(DOT / 2.0, DOT / 2.0)));
                }
                None => ivars.dot.setHidden(true),
            }
        });
        let still = motion::reduced();
        if !ivars.drawn.get() && points.len() > 1 {
            ivars.drawn.set(true);
            if !still {
                // The line draws itself in from the left, the area and the
                // newest reading come after it.
                ease_in(&ivars.stroke, "strokeEnd", 0.0, 1.0, DRAW_IN, 0.0);
                ease_in(&ivars.second, "strokeEnd", 0.0, 1.0, DRAW_IN, 0.08);
                ease_in(
                    &ivars.area,
                    "opacity",
                    0.0,
                    1.0,
                    DRAW_IN * 0.8,
                    DRAW_IN * 0.3,
                );
                spring_in(&ivars.dot, "transform.scale", 0.0, 1.0, POP, DRAW_IN * 0.85);
            }
        } else if let Some(k) = moved.filter(|_| !still && step > 0.0) {
            glide(&ivars.plot, k as f64 * step, f64::from(ivars.every.get()));
            pop(&ivars.dot);
        }
        drop(values);
        self.restyle();
    }
}

/// The faint line a chart stands on.
fn base_path(width: f64) -> objc2_core_foundation::CFRetained<objc2_core_graphics::CGPath> {
    let path = objc2_core_graphics::CGMutablePath::new();
    // SAFETY: a null transform is the identity; the path is live.
    unsafe {
        objc2_core_graphics::CGMutablePath::move_to_point(Some(&path), std::ptr::null(), 0.0, 0.5);
        objc2_core_graphics::CGMutablePath::add_line_to_point(
            Some(&path),
            std::ptr::null(),
            width,
            0.5,
        );
    }
    objc2_core_foundation::CFRetained::from(&*path as &objc2_core_graphics::CGPath)
}

fn dot_path(x: f64, y: f64) -> objc2_core_foundation::CFRetained<objc2_core_graphics::CGPath> {
    let rect = CGRect::new(
        CGPoint::new(x - DOT / 2.0, y - DOT / 2.0),
        CGSize::new(DOT, DOT),
    );
    // SAFETY: a null transform is the identity.
    unsafe { objc2_core_graphics::CGPath::with_ellipse_in_rect(rect, std::ptr::null()) }
}

/// Slides `layer` from `by` points right of its place back to it, evenly
/// over `seconds`: the chart moving on as a new reading comes in.
pub(crate) fn glide(layer: &CALayer, by: f64, seconds: f64) {
    let key = NSString::from_str("transform.translation.x");
    let slide = CABasicAnimation::animationWithKeyPath(Some(&key));
    // SAFETY: the values are numbers, the property a layer's scalar.
    unsafe {
        slide.setFromValue(Some(&objc2_foundation::NSNumber::new_f64(by)));
        slide.setToValue(Some(&objc2_foundation::NSNumber::new_f64(0.0)));
    }
    slide.setDuration(seconds.clamp(0.2, 6.0));
    // SAFETY: the timing function name is an immutable static.
    let linear = CAMediaTimingFunction::functionWithName(unsafe { kCAMediaTimingFunctionLinear });
    slide.setTimingFunction(Some(&linear));
    layer.addAnimation_forKey(&slide, Some(&key));
}

/// The newest reading's dot pops as it comes in.
pub(crate) fn pop(layer: &CALayer) {
    spring_in(layer, "transform.scale", 1.7, 1.0, POP, 0.0);
}

/// Eases `key` on `layer` from `from` to its value over `seconds`, after
/// `delay` (showing `from` until then).
fn ease_in(layer: &CALayer, key: &str, from: f64, to: f64, seconds: f64, delay: f64) {
    let key = NSString::from_str(key);
    let ease = CABasicAnimation::animationWithKeyPath(Some(&key));
    // SAFETY: the values are numbers, the property a layer's scalar.
    unsafe {
        ease.setFromValue(Some(&objc2_foundation::NSNumber::new_f64(from)));
        ease.setToValue(Some(&objc2_foundation::NSNumber::new_f64(to)));
    }
    ease.setDuration(seconds);
    // SAFETY: the timing function name and fill mode are immutable statics.
    unsafe {
        ease.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(
            kCAMediaTimingFunctionEaseOut,
        )));
        ease.setFillMode(kCAFillModeBackwards);
    }
    ease.setBeginTime(objc2_quartz_core::CACurrentMediaTime() + delay);
    layer.addAnimation_forKey(&ease, Some(&key));
}

/// Springs `key` on `layer` from `from` to its value, after `delay`.
fn spring_in(layer: &CALayer, key: &str, from: f64, to: f64, spring: Spring, delay: f64) {
    let key = NSString::from_str(key);
    let animation = spring.animation(&key, from, to);
    // SAFETY: the fill mode is an immutable static.
    unsafe { animation.setFillMode(kCAFillModeBackwards) };
    animation.setBeginTime(objc2_quartz_core::CACurrentMediaTime() + delay);
    layer.addAnimation_forKey(&animation, Some(&key));
}

/// A gauge's ivars: how full it is, in how many pips, its colour.
pub struct BarIvars {
    fill: Cell<f64>,
    steps: Cell<u8>,
    tint: Cell<Tint>,
    track: Retained<CAShapeLayer>,
    filled: Retained<CAShapeLayer>,
    /// Drawn once at least: later changes spring.
    shown: Cell<bool>,
    /// How long after the panel opens it fills the first time.
    delay: Cell<f64>,
}

define_class!(
    /// A bar filled as full as a reading, or a row of pips lit as far.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleBarView"]
    #[ivars = BarIvars]
    pub struct BarView;

    impl BarView {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }
    }
);

impl BarView {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let shape = || {
            let layer = CAShapeLayer::new();
            layer.setFillColor(None);
            // SAFETY: Core Animation's cap constants are immutable statics.
            unsafe { layer.setLineCap(objc2_quartz_core::kCALineCapRound) };
            layer
        };
        let this = Self::alloc(mtm).set_ivars(BarIvars {
            fill: Cell::new(0.0),
            steps: Cell::new(0),
            tint: Cell::new(Tint::Accent),
            track: shape(),
            filled: shape(),
            shown: Cell::new(false),
            delay: Cell::new(0.0),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, BAR));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        if let Some(host) = view.layer() {
            host.addSublayer(&view.ivars().track);
            host.addSublayer(&view.ivars().filled);
        }
        palette::watch(&*view, Self::restyle);
        view
    }

    /// `fill` of it full (0 to 1), in `steps` pips (0: a smooth bar).
    pub fn set(&self, fill: f32, steps: u8, tint: Tint) {
        let ivars = self.ivars();
        let fill = gauge::clamp(fill);
        let changed = ivars.steps.get() != steps || ivars.tint.get() != tint;
        let moved = (ivars.fill.get() - fill).abs() > 1e-6;
        ivars.fill.set(fill);
        ivars.steps.set(steps);
        ivars.tint.set(tint);
        if changed || !ivars.shown.get() {
            self.draw();
        } else if moved {
            self.fill_to(fill, true);
        }
    }

    pub fn resize(&self, size: NSSize) {
        if self.frame().size != size {
            self.setFrameSize(size);
            self.draw();
        }
    }

    /// Fills the first time `delay` seconds after it shows: a row of
    /// gauges fills one after the other.
    pub fn set_delay(&self, delay: f64) {
        self.ivars().delay.set(delay);
    }

    fn fill_to(&self, fill: f64, animate: bool) {
        let ivars = self.ivars();
        if ivars.steps.get() > 0 {
            self.draw_pips();
            return;
        }
        skin::quietly(|| ivars.filled.setHidden(fill <= 0.0));
        if animate {
            spring::animate(&ivars.filled, "strokeEnd", fill, MOVE);
        } else {
            spring::set(&ivars.filled, "strokeEnd", fill);
        }
    }

    fn draw(&self) {
        let ivars = self.ivars();
        let size = self.frame().size;
        if size.width <= 1.0 {
            return;
        }
        let first = !ivars.shown.replace(true);
        let entrance = first && !motion::reduced();
        if ivars.steps.get() > 0 {
            self.draw_pips();
            if entrance {
                ease_in(&ivars.filled, "opacity", 0.0, 1.0, 0.35, ivars.delay.get());
            }
        } else {
            let h = size.height;
            let path = segment(
                (h / 2.0, h / 2.0),
                ((size.width - h / 2.0).max(h / 2.0), h / 2.0),
            );
            skin::quietly(|| {
                for layer in [&ivars.track, &ivars.filled] {
                    layer.setPath(Some(&path));
                    layer.setLineWidth(h);
                    layer.setFillColor(None);
                }
            });
            self.fill_to(ivars.fill.get(), false);
            if entrance {
                spring_in(
                    &ivars.filled,
                    "strokeEnd",
                    0.0,
                    ivars.fill.get(),
                    MOVE,
                    ivars.delay.get(),
                );
            }
        }
        self.restyle();
    }

    /// Pips: the lit ones filled in the colour, the others the track's.
    fn draw_pips(&self) {
        let ivars = self.ivars();
        let size = self.frame().size;
        let steps = usize::from(ivars.steps.get().max(1));
        let lit = (ivars.fill.get() * steps as f64).round() as usize;
        let each = ((size.width - PIP_GAP * (steps - 1) as f64) / steps as f64).max(1.0);
        let h = size.height;
        let lit_path = objc2_core_graphics::CGMutablePath::new();
        let dim_path = objc2_core_graphics::CGMutablePath::new();
        for i in 0..steps {
            let rect = CGRect::new(
                CGPoint::new(i as f64 * (each + PIP_GAP), 0.0),
                CGSize::new(each, h),
            );
            let target = if i < lit { &lit_path } else { &dim_path };
            // SAFETY: a null transform is the identity; the paths are live.
            unsafe {
                objc2_core_graphics::CGMutablePath::add_rounded_rect(
                    Some(target),
                    std::ptr::null(),
                    rect,
                    (h / 2.0).min(each / 2.0),
                    (h / 2.0).min(each / 2.0),
                );
            }
        }
        skin::quietly(|| {
            ivars.track.setLineWidth(0.0);
            ivars.filled.setLineWidth(0.0);
            ivars
                .track
                .setPath(Some(&objc2_core_foundation::CFRetained::from(
                    &*dim_path as &objc2_core_graphics::CGPath,
                )));
            ivars
                .filled
                .setPath(Some(&objc2_core_foundation::CFRetained::from(
                    &*lit_path as &objc2_core_graphics::CGPath,
                )));
            ivars.filled.setHidden(false);
        });
        spring::set(&ivars.filled, "strokeEnd", 1.0);
        self.restyle();
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        let ink = ink_of(ivars.tint.get(), &palette);
        let track = track_of(&palette);
        let pips = ivars.steps.get() > 0;
        skin::quietly(|| {
            if pips {
                ivars.track.setFillColor(Some(&track.cg()));
                ivars.filled.setFillColor(Some(&ink.cg()));
                ivars.track.setStrokeColor(None);
                ivars.filled.setStrokeColor(None);
            } else {
                ivars.track.setStrokeColor(Some(&track.cg()));
                ivars.filled.setStrokeColor(Some(&ink.cg()));
                ivars.track.setFillColor(None);
                ivars.filled.setFillColor(None);
            }
        });
        if let Some(host) = self.layer() {
            skin::set_scale(&host, skin::backing_scale(self));
        }
    }
}

fn segment(
    from: (f64, f64),
    to: (f64, f64),
) -> objc2_core_foundation::CFRetained<objc2_core_graphics::CGPath> {
    let path = objc2_core_graphics::CGMutablePath::new();
    // SAFETY: a null transform is the identity; the path is live.
    unsafe {
        objc2_core_graphics::CGMutablePath::move_to_point(
            Some(&path),
            std::ptr::null(),
            from.0,
            from.1,
        );
        objc2_core_graphics::CGMutablePath::add_line_to_point(
            Some(&path),
            std::ptr::null(),
            to.0,
            to.1,
        );
    }
    objc2_core_foundation::CFRetained::from(&*path as &objc2_core_graphics::CGPath)
}

/// A reading over time on its pebble: its icon and name, its words and
/// figure at the end of that line, the chart under them.
pub struct GraphBlock {
    pub pebble: Retained<Pebble>,
    icon: Option<Retained<IconView>>,
    label: Retained<Paragraph>,
    words: Retained<Paragraph>,
    figure: Retained<Paragraph>,
    chart: Retained<ChartView>,
    /// Two series (down and up): its words always under its name, so its
    /// height holds as they change.
    two: Cell<bool>,
}

impl GraphBlock {
    pub fn new(mtm: MainThreadMarker, graph: &Graph) -> GraphBlock {
        let pebble = quiet_pebble(mtm, Variant::B);
        let icon = graph.icon.map(|icon| {
            let view = IconView::new(mtm, icon, space::ICON_S, Token::Ink2);
            view.setAccessibilityElement(false);
            pebble.addSubview(&view);
            view
        });
        let label = text(mtm, &graph.label, Role::Body.style(), Token::Ink2);
        let words = text(mtm, &graph.words, words_style(), Token::Ink);
        let figure = text(mtm, &graph.figure, figure_style(), Token::Ink2);
        let chart = ChartView::new(mtm);
        for view in [&label, &words, &figure] {
            pebble.addSubview(view);
        }
        pebble.addSubview(&chart);
        let block = GraphBlock {
            pebble,
            icon,
            label,
            words,
            figure,
            chart,
            two: Cell::new(!graph.line.is_empty()),
        };
        block.update(graph);
        block
    }

    pub fn update(&self, graph: &Graph) {
        self.label.set_text(&graph.label);
        self.words.set_text(&graph.words);
        self.figure.set_text(&graph.figure);
        self.pebble.set_label(&graph.spoken);
        self.two.set(!graph.line.is_empty());
        self.chart.show(graph);
    }

    /// Lays it out at `y` (top down), `width` wide; returns its height.
    /// Its name, words and figure on one line when they fit (and it draws
    /// one reading); else its name, then its words and figure under it.
    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let inner = (width - 2.0 * PAD_X).max(0.0);
        let icon_w = if self.icon.is_some() {
            space::ICON_S + ICON_GAP
        } else {
            0.0
        };
        let figure_h = self.figure.fit(inner);
        let figure_w = self.figure.frame().size.width;
        let words_w = self.words.natural_width();
        let label_w = self.label.natural_width();
        let one_line =
            !self.two.get() && icon_w + label_w + space::M + words_w + space::S + figure_w <= inner;
        let words_h = self.words.fit((inner - figure_w - space::S).max(0.0));
        let words_size = self.words.frame().size;
        let label_room = if one_line {
            (inner - icon_w - figure_w - words_size.width - space::M - space::S).max(0.0)
        } else {
            (inner - icon_w).max(0.0)
        };
        let label_h = self.label.fit(label_room);
        let first = label_h.max(space::ICON_S);
        let second = words_h.max(figure_h);
        let lines = if one_line {
            first.max(second)
        } else {
            first + 2.0 + second
        };
        let height = PAD_Y + lines + CHART_GAP + CHART + PAD_Y;
        self.pebble
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        let mid = PAD_Y + if one_line { lines } else { first } / 2.0;
        if let Some(icon) = &self.icon {
            let side = space::ICON_S;
            icon.setFrame(from_top(
                height,
                PAD_X,
                mid - side / 2.0,
                NSSize::new(side, side),
            ));
        }
        let label_size = self.label.frame().size;
        self.label.setFrame(from_top(
            height,
            PAD_X + icon_w,
            mid - label_size.height / 2.0,
            label_size,
        ));
        let figure_size = self.figure.frame().size;
        if one_line {
            let figure_x = PAD_X + inner - figure_size.width;
            self.figure.setFrame(from_top(
                height,
                figure_x,
                mid - figure_size.height / 2.0,
                figure_size,
            ));
            self.words.setFrame(from_top(
                height,
                figure_x - space::S - words_size.width,
                mid - words_size.height / 2.0,
                words_size,
            ));
        } else {
            let mid = PAD_Y + first + 2.0 + second / 2.0;
            self.words.setFrame(from_top(
                height,
                PAD_X,
                mid - words_size.height / 2.0,
                words_size,
            ));
            self.figure.setFrame(from_top(
                height,
                PAD_X + words_size.width + space::S,
                mid - figure_size.height / 2.0,
                figure_size,
            ));
        }
        let chart = NSSize::new(inner, CHART);
        self.chart.resize(chart);
        self.chart
            .setFrameOrigin(NSPoint::new(PAD_X, PAD_Y.round()));
        height
    }
}

/// One gauge on its pebble: its icon and name, its words then its
/// figure, its bar.
struct MeterTile {
    pebble: Retained<Pebble>,
    icon: Option<Retained<IconView>>,
    label: Retained<Paragraph>,
    words: Retained<Paragraph>,
    figure: Retained<Paragraph>,
    bar: Retained<BarView>,
}

/// Readings side by side, two to a line (one alone across).
pub struct MetersBlock {
    tiles: Vec<MeterTile>,
}

impl MetersBlock {
    pub fn new(mtm: MainThreadMarker, meters: &[Meter]) -> MetersBlock {
        let tiles = meters
            .iter()
            .enumerate()
            .map(|(i, meter)| {
                let pebble = quiet_pebble(mtm, Variant::nth(i + 1));
                let icon = meter.icon.map(|icon| {
                    let view = IconView::new(mtm, icon, space::ICON_S, Token::Ink2);
                    view.setAccessibilityElement(false);
                    pebble.addSubview(&view);
                    view
                });
                let label = text(mtm, &meter.label, Role::Small.style(), Token::Ink2);
                let words = text(mtm, &meter.words, words_style(), Token::Ink);
                let figure = text(mtm, &meter.figure, Role::Small.style(), Token::Ink2);
                let bar = BarView::new(mtm);
                bar.set_delay(0.15 + i as f64 * STAGGER);
                for view in [&label, &words, &figure] {
                    pebble.addSubview(view);
                }
                pebble.addSubview(&bar);
                MeterTile {
                    pebble,
                    icon,
                    label,
                    words,
                    figure,
                    bar,
                }
            })
            .collect();
        let block = MetersBlock { tiles };
        block.update(meters);
        block
    }

    pub fn views(&self) -> Vec<Retained<NSView>> {
        self.tiles
            .iter()
            .map(|tile| Retained::into_super(tile.pebble.clone()))
            .collect()
    }

    pub fn update(&self, meters: &[Meter]) {
        for (tile, meter) in self.tiles.iter().zip(meters) {
            tile.label.set_text(&meter.label);
            tile.words.set_text(&meter.words);
            tile.figure.set_text(&meter.figure);
            tile.bar.set(meter.fill, meter.steps, meter.tint);
            tile.pebble.set_label(&format!(
                "{}: {}, {}",
                meter.label, meter.words, meter.figure
            ));
        }
    }

    /// Where each line of tiles ends, down from the top of what they were
    /// placed in (after [`MetersBlock::place`]): a panel cut short is cut
    /// between two lines, never through one.
    pub fn line_ends(&self) -> Vec<f64> {
        self.tiles
            .chunks(2)
            .map(|pair| {
                let frame = pair[0].pebble.frame();
                frame.origin.y + frame.size.height
            })
            .collect()
    }

    /// Lays the tiles out at `y`, `width` wide; returns their height.
    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let half = ((width - METER_GAP) / 2.0).floor();
        let mut top = y;
        for pair in self.tiles.chunks(2) {
            let alone = pair.len() == 1;
            let w = if alone { width } else { half };
            let heights: Vec<f64> = pair.iter().map(|tile| tile.measure(w)).collect();
            let h = heights.iter().copied().fold(0.0, f64::max);
            for (i, tile) in pair.iter().enumerate() {
                let left = x + if i == 0 { 0.0 } else { width - half };
                tile.place(left, top, w, h);
            }
            top += h + METER_GAP;
        }
        (top - y - METER_GAP).max(0.0)
    }
}

impl MeterTile {
    /// Its texts fitted to a tile `width` wide; its height then.
    fn measure(&self, width: f64) -> f64 {
        let inner = (width - 2.0 * PAD_X).max(0.0);
        let icon_w = if self.icon.is_some() {
            space::ICON_S + ICON_GAP
        } else {
            0.0
        };
        let label_h = self.label.fit((inner - icon_w).max(0.0));
        let figure_h = self.figure.fit(inner);
        let figure_w = self.figure.frame().size.width;
        let together = self.words.natural_width() + space::S + figure_w <= inner;
        let words_h = self.words.fit(inner);
        let words_line = if together {
            words_h.max(figure_h)
        } else {
            words_h + figure_h
        };
        PAD_Y + label_h.max(space::ICON_S) + 2.0 + words_line + BAR_GAP + BAR + PAD_Y
    }

    fn place(&self, x: f64, y: f64, width: f64, height: f64) {
        let inner = (width - 2.0 * PAD_X).max(0.0);
        self.pebble
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        let icon_w = if self.icon.is_some() {
            space::ICON_S + ICON_GAP
        } else {
            0.0
        };
        let label_size = self.label.frame().size;
        let label_line = label_size.height.max(space::ICON_S);
        if let Some(icon) = &self.icon {
            let side = space::ICON_S;
            icon.setFrame(from_top(
                height,
                PAD_X,
                PAD_Y + (label_line - side) / 2.0,
                NSSize::new(side, side),
            ));
        }
        self.label.setFrame(from_top(
            height,
            PAD_X + icon_w,
            PAD_Y + (label_line - label_size.height) / 2.0,
            label_size,
        ));
        let top = PAD_Y + label_line + 2.0;
        let words = self.words.frame().size;
        let figure = self.figure.frame().size;
        self.words.setFrame(from_top(height, PAD_X, top, words));
        if words.width + space::S + figure.width <= inner {
            // On the words' line, its baseline about theirs.
            self.figure.setFrame(from_top(
                height,
                PAD_X + words.width + space::S,
                top + (words.height - figure.height).max(0.0) - 1.0,
                figure,
            ));
        } else {
            self.figure
                .setFrame(from_top(height, PAD_X, top + words.height, figure));
        }
        self.bar.resize(NSSize::new(inner, BAR));
        self.bar.setFrameOrigin(NSPoint::new(PAD_X, PAD_Y));
    }
}

thread_local! {
    /// The apps' icons asked of the Finder, by bundle: a panel drawn anew
    /// each second asks once.
    static APP_ICONS: RefCell<HashMap<String, Option<Retained<NSImage>>>> =
        RefCell::new(HashMap::new());
}

/// The icon macOS shows for the app at `bundle`, if it is there.
fn app_icon(bundle: &str) -> Option<Retained<NSImage>> {
    APP_ICONS.with(|icons| {
        icons
            .borrow_mut()
            .entry(bundle.to_string())
            .or_insert_with(|| {
                // The app as the Finder shows it: an app run from a system
                // volume (Safari, from its cryptex) by its place in
                // /Applications, else the real bundle, not a link to it
                // (the icon of a link carries the alias arrow).
                let path = std::path::Path::new(bundle);
                let listed = path
                    .file_name()
                    .map(|name| std::path::Path::new("/Applications").join(name))
                    .filter(|listed| bundle.contains("/Cryptexes/") && listed.is_dir());
                let real = match listed {
                    Some(listed) => listed,
                    None => std::fs::canonicalize(path).ok()?,
                };
                let real = real.to_str()?;
                Some(NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(real)))
            })
            .clone()
    })
}

/// The first letter of `name`, for an app without an icon.
pub fn initial(name: &str) -> String {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map_or_else(|| "·".to_string(), |c| c.to_uppercase().collect())
}

/// One app's line: its icon (or its initial on a pebble), its name, its
/// bar and its figure.
struct ShareLine {
    image: Retained<NSImageView>,
    badge: Retained<Pebble>,
    letter: Retained<Paragraph>,
    title: Retained<Paragraph>,
    bar: Retained<BarView>,
    figure: Retained<Paragraph>,
    /// The bundle its icon came from.
    app: RefCell<Option<String>>,
}

/// Who takes what, on one quiet pebble.
pub struct SharesBlock {
    pub pebble: Retained<Pebble>,
    lines: Vec<ShareLine>,
}

impl SharesBlock {
    /// Where each line ends, the last with the pebble, from the top of the
    /// document it was placed in (after [`SharesBlock::place`]): a panel
    /// cut short is cut between two lines, never through one.
    pub fn line_ends(&self) -> Vec<f64> {
        let frame = self.pebble.frame();
        let count = self.lines.len();
        (1..count)
            .map(|i| {
                let i = i as f64;
                frame.origin.y + PAD_Y - 4.0 + i * SHARE_LINE + (i - 0.5) * SHARE_GAP
            })
            .chain(std::iter::once(frame.origin.y + frame.size.height))
            .collect()
    }

    pub fn new(mtm: MainThreadMarker, shares: &[Share]) -> SharesBlock {
        let pebble = quiet_pebble(mtm, Variant::C);
        let lines = shares
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let image = NSImageView::new(mtm);
                image.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
                image.setAccessibilityElement(false);
                // SAFETY: AppKit's accessibility role constants are immutable statics.
                image.setAccessibilityRole(Some(unsafe { NSAccessibilityImageRole }));
                let badge = Pebble::new(
                    mtm,
                    NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(APP_ICON, APP_ICON)),
                    PebbleSize::S,
                    Variant::A,
                    Token::Paper,
                    Elevation::Flat,
                );
                let letter = text(mtm, "", Role::Small.style().weight(600.0), Token::Ink2);
                badge.addSubview(&letter);
                let title = Paragraph::new(mtm, "", Role::Body.style(), Token::Ink, false);
                title.setAccessibilityElement(true);
                // SAFETY: AppKit's accessibility role constants are immutable statics.
                title.setAccessibilityRole(Some(unsafe { NSAccessibilityStaticTextRole }));
                let bar = BarView::new(mtm);
                bar.set_delay(0.25 + i as f64 * STAGGER);
                let figure = text(mtm, "", figure_style(), Token::Ink);
                pebble.addSubview(&image);
                pebble.addSubview(&badge);
                pebble.addSubview(&title);
                pebble.addSubview(&bar);
                pebble.addSubview(&figure);
                ShareLine {
                    image,
                    badge,
                    letter,
                    title,
                    bar,
                    figure,
                    app: RefCell::new(None),
                }
            })
            .collect();
        let block = SharesBlock { pebble, lines };
        block.update(shares);
        block
    }

    pub fn update(&self, shares: &[Share]) {
        let most = shares
            .iter()
            .map(|share| gauge::clamp(share.fill))
            .fold(0.0, f64::max);
        for (line, share) in self.lines.iter().zip(shares) {
            line.title.set_text(&share.title);
            // A name cut at its end shows whole under the pointer.
            line.title
                .setToolTip(Some(&NSString::from_str(&share.title)));
            line.figure.set_text(&share.figure);
            line.title
                .setAccessibilityLabel(Some(&NSString::from_str(&format!(
                    "{}, {}",
                    share.title, share.figure
                ))));
            // Against the busiest: the first bar is always long.
            let fill = if most > 0.0 {
                gauge::clamp(share.fill) / most
            } else {
                0.0
            };
            line.bar.set(fill as f32, 0, Tint::Accent);
            if *line.app.borrow() != share.app {
                line.app.replace(share.app.clone());
                let icon = share.app.as_deref().and_then(app_icon);
                line.image.setImage(icon.as_deref());
                line.image.setHidden(icon.is_none());
                line.badge.setHidden(icon.is_some());
            }
            line.letter.set_text(&initial(&share.title));
        }
    }

    /// Lays its lines out at `y`, `width` wide; returns its height.
    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let count = self.lines.len() as f64;
        let height =
            (2.0 * (PAD_Y - 4.0) + count * SHARE_LINE + (count - 1.0).max(0.0) * SHARE_GAP)
                .max(space::HEIGHT_ROW);
        self.pebble
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        let inner = (width - 2.0 * PAD_X).max(0.0);
        // A narrow panel keeps the names and draws shorter bars.
        let bar_w = SHARE_BAR.min((inner * 0.28).floor());
        for (i, line) in self.lines.iter().enumerate() {
            let top = PAD_Y - 4.0 + i as f64 * (SHARE_LINE + SHARE_GAP);
            let mid = top + SHARE_LINE / 2.0;
            let icon = NSSize::new(APP_ICON, APP_ICON);
            line.image
                .setFrame(from_top(height, PAD_X, mid - APP_ICON / 2.0, icon));
            line.badge
                .setFrame(from_top(height, PAD_X, mid - APP_ICON / 2.0, icon));
            let letter_h = line.letter.fit(APP_ICON);
            let letter_w = line.letter.frame().size.width;
            line.letter.setFrameOrigin(NSPoint::new(
                ((APP_ICON - letter_w) / 2.0).round(),
                ((APP_ICON - letter_h) / 2.0).round(),
            ));
            let figure_h = line.figure.fit(SHARE_FIGURE);
            let figure_w = line.figure.frame().size.width;
            let end = PAD_X + inner;
            line.figure.setFrame(from_top(
                height,
                end - figure_w,
                mid - figure_h / 2.0,
                NSSize::new(figure_w, figure_h),
            ));
            let bar_x = end - SHARE_FIGURE - space::S - bar_w;
            line.bar.resize(NSSize::new(bar_w, BAR));
            line.bar.setFrame(from_top(
                height,
                bar_x,
                mid - BAR / 2.0,
                NSSize::new(bar_w, BAR),
            ));
            let title_x = PAD_X + APP_ICON + space::S;
            let title_h = line.title.fit((bar_x - space::M - title_x).max(0.0));
            let title_w = line.title.frame().size.width;
            line.title.setFrame(from_top(
                height,
                title_x,
                mid - title_h / 2.0,
                NSSize::new(title_w, title_h),
            ));
        }
        height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chart_knows_when_its_readings_moved_on() {
        let old = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6];
        let new = [0.2, 0.3, 0.4, 0.5, 0.6, 0.9];
        assert_eq!(moved_on(&old, &new), Some(1));
        let two = [0.3, 0.4, 0.5, 0.6, 0.7, 0.8];
        assert_eq!(moved_on(&old, &two), Some(2));
        // The newest old reading may have changed since.
        let newest = [0.2, 0.3, 0.4, 0.5, 0.55, 0.9];
        assert_eq!(moved_on(&old, &newest), Some(1));
        // Something else altogether: drawn at once.
        assert_eq!(moved_on(&old, &[0.9; 6]), None);
        assert_eq!(moved_on(&old, &old), None, "the same readings");
        assert_eq!(moved_on(&[], &[0.1]), None);
        assert_eq!(moved_on(&old, &new[..5]), None);
    }

    #[test]
    fn an_app_without_an_icon_shows_its_initial() {
        assert_eq!(initial("Google Chrome"), "G");
        assert_eq!(initial("élan"), "É");
        assert_eq!(initial("  (node)"), "N");
        assert_eq!(initial(""), "·");
    }
}
