//! The opened views of the everyday cards, each drawn for its card: the
//! coding agents' windows against their pace ([`Block::Pace`]), the
//! timer's ring ([`Block::Dial`]), the agenda's day hour by hour
//! ([`Block::Day`]) and the reminders' checks ([`Block::Checks`]).
//!
//! Each is one view in the panel's document (y down), holding its texts
//! and its drawn parts: a bar, a ring and the day's lines are layers in
//! views of their own (y up), coloured from the theme's roles and dressed
//! again when the appearance changes. They move only to show a change:
//! a bar fills and its pace mark comes in, the ring drains between two
//! seconds, the day's events come in one after the other and the line for
//! now breathes, a check fills before it is sent. With Reduce Motion they
//! are only set, never moved.
//!
//! [`Block::Pace`]: crate::module::Block::Pace
//! [`Block::Dial`]: crate::module::Block::Dial
//! [`Block::Day`]: crate::module::Block::Day
//! [`Block::Checks`]: crate::module::Block::Checks

use std::cell::{Cell, RefCell};
use std::ptr::NonNull;
use std::rc::Rc;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSAccessibilityStaticTextRole, NSView};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString, NSTimer};
use objc2_quartz_core::{
    CABasicAnimation, CALayer, CAMediaTiming, CAMediaTimingFunction, CAShapeLayer,
    kCAFillModeBackwards, kCAMediaTimingFunctionEaseInEaseOut, kCAMediaTimingFunctionEaseOut,
    kCAMediaTimingFunctionLinear,
};

use crate::module::ui::{Check, Day, Dial, Pace};
use crate::module::{CardAction, ControlKey};
use crate::ui::design::color::Rgb;
use crate::ui::design::elevation::Elevation;
use crate::ui::design::icons::Icon;
use crate::ui::design::motion;
use crate::ui::design::palette::{self, Palette, Token};
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::spring::{self, Spring};
use crate::ui::design::typography::{Role, TextStyle};
use crate::ui::design::views::{ButtonContent, ButtonKind, Paragraph, Pebble, PebbleButton, skin};
use crate::ui::top_down::TopDownView;

/// A bar's thickness, its pace mark's (wide, then how far it stands out
/// of the bar on each side), and the gaps around the bar.
const BAR: f64 = 10.0;
const MARK_W: f64 = 2.0;
const MARK_OUT: f64 = 4.0;
const BAR_ABOVE: f64 = 6.0;
const NOTE_GAP: f64 = 5.0;
/// Between an account's name and its first window, and between two
/// windows.
const TITLE_GAP: f64 = 10.0;
const WINDOW_GAP: f64 = 14.0;
/// The legend's little mark, beside its words.
const LEGEND_MARK: f64 = 12.0;
const LEGEND_GAP: f64 = 6.0;
/// The ring: its side, its line, and the gap from it to its buttons and
/// between two of them.
const RING: f64 = 190.0;
const RING_LINE: f64 = 11.0;
const RING_GAP: f64 = space::L;
const BUTTON_GAP: f64 = space::M;
/// The figure inside the ring.
const DIAL_FIGURE: f64 = 40.0;
/// A day: its heading's line, an hour's height, the hours' column, an
/// event's least height, its colour stripe, the line and dot for now.
const DAY_HEAD: f64 = 24.0;
const HOUR: f64 = 38.0;
const HOURS_W: f64 = 44.0;
const EVENT_LEAST: f64 = 30.0;
const STRIPE: f64 = 4.0;
const NOW_LINE: f64 = 2.0;
const NOW_DOT: f64 = 10.0;
/// A check's line: its least height, the check's room, the gap to the
/// words; a check fills this long before its press is sent.
const CHECK_LINE: f64 = 56.0;
const CHECK_W: f64 = space::MIN_HIT;
const CHECK_TEXT_GAP: f64 = space::S;
const CHECK_SEND: f64 = 0.32;
/// A fill springs to its new size; the ring's first drawing and the
/// day's events come in eased.
const FILL: Spring = Spring::new(0.5, 0.8);
const DRAW_IN: f64 = 0.7;
const STAGGER: f64 = 0.06;
/// How strong a track is: `paper2` this far toward `ink`.
const TRACK: f64 = 0.12;

fn track_of(palette: &Palette) -> Rgb {
    palette
        .rgb(Token::Paper2)
        .mix(palette.rgb(Token::Ink), TRACK)
}

fn text(mtm: MainThreadMarker, text: &str, style: TextStyle, color: Token) -> Retained<Paragraph> {
    let view = Paragraph::new(mtm, text, style, color, false);
    view.setAccessibilityElement(false);
    view
}

fn wrapped(
    mtm: MainThreadMarker,
    text: &str,
    style: TextStyle,
    color: Token,
) -> Retained<Paragraph> {
    let view = Paragraph::new(mtm, text, style, color, true);
    view.setAccessibilityElement(false);
    view
}

/// A figure in the mono face, its digits all as wide.
fn figure_style(role: Role) -> TextStyle {
    TextStyle {
        tabular: true,
        ..role.style()
    }
}

/// A label in the mono face, sentence case.
fn label_style() -> TextStyle {
    Role::Label.style()
}

fn container(mtm: MainThreadMarker) -> Retained<TopDownView> {
    let view = TopDownView::new(
        mtm,
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
    );
    view.setWantsLayer(true);
    view
}

/// Eases `key` on `layer` from `from` to its value over `seconds`, after
/// `delay`, holding `from` until then.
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

/// A straight line from `from` to `to`.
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

/// A circle of `radius` about `center`, starting at its top and going
/// clockwise (y up): `strokeEnd` then drains it from its start.
fn ring_path(
    center: (f64, f64),
    radius: f64,
) -> objc2_core_foundation::CFRetained<objc2_core_graphics::CGPath> {
    let path = objc2_core_graphics::CGMutablePath::new();
    let top = std::f64::consts::FRAC_PI_2;
    // SAFETY: a null transform is the identity; the path is live.
    unsafe {
        objc2_core_graphics::CGMutablePath::add_arc(
            Some(&path),
            std::ptr::null(),
            center.0,
            center.1,
            radius,
            top,
            top - std::f64::consts::TAU,
            true,
        );
    }
    objc2_core_foundation::CFRetained::from(&*path as &objc2_core_graphics::CGPath)
}

// ---------------------------------------------------------------- pace

/// A bar's ivars: how full, where its pace mark is, whether it runs
/// ahead (warm), its layers.
pub struct PaceBarIvars {
    fill: Cell<f64>,
    mark: Cell<Option<f64>>,
    ahead: Cell<bool>,
    delay: Cell<f64>,
    track: Retained<CAShapeLayer>,
    filled: Retained<CAShapeLayer>,
    tick: Retained<CALayer>,
    shown: Cell<bool>,
}

define_class!(
    /// A bar filled as far as a window is used, a mark where its pace is.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibblePaceBar"]
    #[ivars = PaceBarIvars]
    pub struct PaceBar;

    impl PaceBar {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }
    }
);

impl PaceBar {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let line = || {
            let layer = CAShapeLayer::new();
            layer.setFillColor(None);
            // SAFETY: Core Animation's cap constants are immutable statics.
            unsafe { layer.setLineCap(objc2_quartz_core::kCALineCapRound) };
            layer
        };
        let this = Self::alloc(mtm).set_ivars(PaceBarIvars {
            fill: Cell::new(0.0),
            mark: Cell::new(None),
            ahead: Cell::new(false),
            delay: Cell::new(0.0),
            track: line(),
            filled: line(),
            tick: CALayer::new(),
            shown: Cell::new(false),
        });
        let frame = NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(1.0, BAR + 2.0 * MARK_OUT),
        );
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        if let Some(host) = view.layer() {
            host.addSublayer(&view.ivars().track);
            host.addSublayer(&view.ivars().filled);
            host.addSublayer(&view.ivars().tick);
        }
        view.setAccessibilityElement(false);
        palette::watch(&*view, Self::restyle);
        view
    }

    fn set(&self, fill: f32, mark: Option<f32>, ahead: bool) {
        let ivars = self.ivars();
        let fill = f64::from(fill.clamp(0.0, 1.0));
        let mark = mark.map(|m| f64::from(m.clamp(0.0, 1.0)));
        let moved = (ivars.fill.get() - fill).abs() > 1e-6;
        let marked = ivars.mark.get() != mark;
        let warmed = ivars.ahead.replace(ahead) != ahead;
        ivars.fill.set(fill);
        ivars.mark.set(mark);
        if !ivars.shown.get() {
            return;
        }
        if marked {
            self.place_mark();
        }
        if warmed {
            self.restyle();
        }
        if moved {
            skin::quietly(|| ivars.filled.setHidden(fill <= 0.0));
            spring::animate(&ivars.filled, "strokeEnd", fill, FILL);
        }
    }

    fn resize(&self, width: f64) {
        let size = NSSize::new(width, BAR + 2.0 * MARK_OUT);
        if self.frame().size != size {
            self.setFrameSize(size);
        }
        self.draw();
    }

    fn draw(&self) {
        let ivars = self.ivars();
        let w = self.frame().size.width;
        if w <= BAR {
            return;
        }
        let mid = MARK_OUT + BAR / 2.0;
        let path = segment((BAR / 2.0, mid), (w - BAR / 2.0, mid));
        skin::quietly(|| {
            for layer in [&ivars.track, &ivars.filled] {
                layer.setPath(Some(&path));
                layer.setLineWidth(BAR);
            }
            ivars.filled.setHidden(ivars.fill.get() <= 0.0);
        });
        spring::set(&ivars.filled, "strokeEnd", ivars.fill.get());
        self.place_mark();
        let first = !ivars.shown.replace(true);
        if first && !motion::reduced() {
            let delay = ivars.delay.get();
            spring_in(
                &ivars.filled,
                "strokeEnd",
                0.0,
                ivars.fill.get(),
                FILL,
                delay,
            );
            ease_in(&ivars.tick, "opacity", 0.0, 1.0, 0.35, delay + 0.25);
            spring_in(
                &ivars.tick,
                "transform.scale.y",
                0.2,
                1.0,
                FILL,
                delay + 0.25,
            );
        }
        self.restyle();
    }

    fn place_mark(&self) {
        let ivars = self.ivars();
        let w = self.frame().size.width;
        skin::quietly(|| match ivars.mark.get() {
            Some(mark) => {
                let x = BAR / 2.0 + mark * (w - BAR) - MARK_W / 2.0;
                ivars.tick.setHidden(false);
                ivars.tick.setFrame(CGRect::new(
                    CGPoint::new(x.round(), 0.0),
                    CGSize::new(MARK_W, BAR + 2.0 * MARK_OUT),
                ));
                ivars.tick.setCornerRadius(MARK_W / 2.0);
            }
            None => ivars.tick.setHidden(true),
        });
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        let ink = if ivars.ahead.get() {
            palette.rgb(Token::Waiting)
        } else {
            palette.rgb(Token::Accent)
        };
        skin::quietly(|| {
            ivars.track.setStrokeColor(Some(&track_of(&palette).cg()));
            ivars.filled.setStrokeColor(Some(&ink.cg()));
            ivars
                .tick
                .setBackgroundColor(Some(&palette.rgb(Token::Ink).cg()));
        });
        if let Some(host) = self.layer() {
            skin::set_scale(&host, skin::backing_scale(self));
        }
    }
}

/// A window's line: its name and figure, its bar, its note.
struct PaceLine {
    label: Retained<Paragraph>,
    figure: Retained<Paragraph>,
    bar: Retained<PaceBar>,
    note: Retained<Paragraph>,
}

/// An account's windows against their pace.
pub struct PaceBlock {
    pub view: Retained<TopDownView>,
    title: Retained<Paragraph>,
    legend: Retained<Paragraph>,
    legend_mark: Retained<NSView>,
    lines: Vec<PaceLine>,
}

impl PaceBlock {
    pub fn new(mtm: MainThreadMarker, pace: &Pace) -> PaceBlock {
        let view = container(mtm);
        let title = text(mtm, &pace.title, label_style(), Token::Ink2);
        let legend = text(mtm, "", label_style(), Token::Ink2);
        let legend_mark = NSView::initWithFrame(
            NSView::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(MARK_W, LEGEND_MARK)),
        );
        legend_mark.setWantsLayer(true);
        view.addSubview(&title);
        view.addSubview(&legend);
        view.addSubview(&legend_mark);
        let lines = pace
            .windows
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let label = text(mtm, "", Role::Body.style(), Token::Ink);
                let figure = text(mtm, "", figure_style(Role::BodyStrong), Token::Ink);
                let bar = PaceBar::new(mtm);
                bar.ivars().delay.set(0.12 + i as f64 * STAGGER);
                let note = wrapped(mtm, "", Role::Small.style(), Token::Ink2);
                for each in [&label, &figure, &note] {
                    view.addSubview(each);
                }
                view.addSubview(&bar);
                PaceLine {
                    label,
                    figure,
                    bar,
                    note,
                }
            })
            .collect();
        let block = PaceBlock {
            view,
            title,
            legend,
            legend_mark,
            lines,
        };
        block.update(pace);
        block
    }

    pub fn update(&self, pace: &Pace) {
        self.title.set_text(&pace.title);
        self.legend
            .set_text(pace.legend.as_deref().unwrap_or_default());
        self.legend.setHidden(pace.legend.is_none());
        self.legend_mark.setHidden(pace.legend.is_none());
        let palette = palette::for_view(&self.view);
        if let Some(layer) = self.legend_mark.layer() {
            skin::quietly(|| {
                layer.setBackgroundColor(Some(&palette.rgb(Token::Ink).cg()));
                layer.setCornerRadius(MARK_W / 2.0);
            });
        }
        let mut spoken: Vec<String> = (!pace.title.is_empty())
            .then(|| pace.title.clone())
            .into_iter()
            .collect();
        for (line, window) in self.lines.iter().zip(&pace.windows) {
            line.label.set_text(&window.label);
            line.figure.set_text(&window.figure);
            line.note.set_text(&window.note);
            line.bar.set(window.fill, window.mark, window.ahead);
            spoken.push(format!(
                "{} {}, {}",
                window.label, window.figure, window.note
            ));
        }
        self.view.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        self.view
            .setAccessibilityRole(Some(unsafe { NSAccessibilityStaticTextRole }));
        self.view
            .setAccessibilityLabel(Some(&NSString::from_str(&spoken.join(". "))));
    }

    /// Lays it out at `y`, `width` wide; returns its height.
    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        // Without a title (the sheet's header names the account), its line
        // holds the legend alone, or nothing.
        let untitled = self.title.text().is_empty();
        self.title.setHidden(untitled);
        let title_h = if untitled && self.legend.isHidden() {
            0.0
        } else {
            self.title.fit(width)
        };
        let mut legend_w = 0.0;
        if !self.legend.isHidden() {
            let h = self.legend.fit(width / 2.0);
            legend_w = self.legend.frame().size.width;
            self.legend.setFrameOrigin(NSPoint::new(
                width - legend_w,
                ((title_h - h) / 2.0).round(),
            ));
            self.legend_mark.setFrame(NSRect::new(
                NSPoint::new(
                    width - legend_w - LEGEND_GAP - MARK_W,
                    ((title_h - LEGEND_MARK) / 2.0).round(),
                ),
                NSSize::new(MARK_W, LEGEND_MARK),
            ));
        }
        let room = (width - legend_w - LEGEND_GAP - MARK_W - space::S).max(width / 2.0);
        self.title.fit(room);
        self.title.setFrameOrigin(NSPoint::new(0.0, 0.0));
        let mut top = if title_h > 0.0 {
            title_h + TITLE_GAP
        } else {
            0.0
        };
        for (i, line) in self.lines.iter().enumerate() {
            if i > 0 {
                top += WINDOW_GAP;
            }
            let figure_h = line.figure.fit(width / 2.0);
            let figure_w = line.figure.frame().size.width;
            let label_h = line.label.fit((width - figure_w - space::S).max(0.0));
            let row_h = label_h.max(figure_h);
            line.label
                .setFrameOrigin(NSPoint::new(0.0, top + (row_h - label_h).round()));
            line.figure.setFrameOrigin(NSPoint::new(
                width - figure_w,
                top + (row_h - figure_h).round(),
            ));
            top += row_h + BAR_ABOVE - MARK_OUT;
            line.bar.setFrameOrigin(NSPoint::new(0.0, top));
            line.bar.resize(width);
            top += BAR + 2.0 * MARK_OUT + NOTE_GAP - MARK_OUT;
            let note_h = line.note.fit(width);
            line.note.setFrameOrigin(NSPoint::new(0.0, top));
            top += note_h;
        }
        let height = top.ceil();
        self.view
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        height
    }
}

// ---------------------------------------------------------------- dial

/// A ring's ivars: how much is left, whether it runs, its layers.
pub struct RingIvars {
    left: Cell<f64>,
    running: Cell<bool>,
    track: Retained<CAShapeLayer>,
    arc: Retained<CAShapeLayer>,
    shown: Cell<bool>,
}

define_class!(
    /// A ring that drains as a countdown goes.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleDialRing"]
    #[ivars = RingIvars]
    pub struct DialRing;

    impl DialRing {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }
    }
);

impl DialRing {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let line = || {
            let layer = CAShapeLayer::new();
            layer.setFillColor(None);
            // SAFETY: Core Animation's cap constants are immutable statics.
            unsafe { layer.setLineCap(objc2_quartz_core::kCALineCapRound) };
            layer
        };
        let this = Self::alloc(mtm).set_ivars(RingIvars {
            left: Cell::new(1.0),
            running: Cell::new(false),
            track: line(),
            arc: line(),
            shown: Cell::new(false),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(RING, RING));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        if let Some(host) = view.layer() {
            host.addSublayer(&view.ivars().track);
            host.addSublayer(&view.ivars().arc);
        }
        view.setAccessibilityElement(false);
        palette::watch(&*view, Self::restyle);
        view
    }

    fn set(&self, left: f32, running: bool) {
        let ivars = self.ivars();
        let left = f64::from(left.clamp(0.0, 1.0));
        let was = ivars.left.replace(left);
        let ran = ivars.running.replace(running);
        if !ivars.shown.get() || (was - left).abs() < 1e-6 {
            return;
        }
        if running && ran && left < was && !motion::reduced() {
            // A second gone: it drains on evenly until the next.
            let key = NSString::from_str("strokeEnd");
            let drain = CABasicAnimation::animationWithKeyPath(Some(&key));
            // SAFETY: the values are numbers, the property a layer's scalar.
            unsafe {
                drain.setFromValue(Some(&objc2_foundation::NSNumber::new_f64(was)));
                drain.setToValue(Some(&objc2_foundation::NSNumber::new_f64(left)));
                drain.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(
                    kCAMediaTimingFunctionLinear,
                )));
            }
            drain.setDuration(1.0);
            spring::set(&ivars.arc, "strokeEnd", left);
            ivars.arc.addAnimation_forKey(&drain, Some(&key));
        } else {
            spring::animate(&ivars.arc, "strokeEnd", left, FILL);
        }
    }

    fn draw(&self) {
        let ivars = self.ivars();
        let center = (RING / 2.0, RING / 2.0);
        let radius = RING / 2.0 - RING_LINE / 2.0;
        let path = ring_path(center, radius);
        skin::quietly(|| {
            for layer in [&ivars.track, &ivars.arc] {
                layer.setPath(Some(&path));
                layer.setLineWidth(RING_LINE);
            }
        });
        spring::set(&ivars.arc, "strokeEnd", ivars.left.get());
        if !ivars.shown.replace(true) && !motion::reduced() {
            ease_in(
                &ivars.arc,
                "strokeEnd",
                0.0,
                ivars.left.get(),
                DRAW_IN,
                0.08,
            );
        }
        self.restyle();
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        skin::quietly(|| {
            ivars.track.setStrokeColor(Some(&track_of(&palette).cg()));
            ivars
                .arc
                .setStrokeColor(Some(&palette.rgb(Token::Accent).cg()));
        });
        if let Some(host) = self.layer() {
            skin::set_scale(&host, skin::backing_scale(self));
        }
    }
}

/// The timer's ring, its figure and caption inside, its buttons under.
pub struct DialBlock {
    pub view: Retained<TopDownView>,
    ring: Retained<DialRing>,
    pub figure: Retained<Paragraph>,
    caption: Retained<Paragraph>,
    pub less: Option<Retained<PebbleButton>>,
    pub more: Option<Retained<PebbleButton>>,
    pub main: Option<Retained<PebbleButton>>,
}

impl DialBlock {
    /// `button` makes a button of a kind for an action, as the panel's.
    pub fn new(
        mtm: MainThreadMarker,
        dial: &Dial,
        button: &dyn Fn(ButtonKind, &CardAction) -> Retained<PebbleButton>,
    ) -> DialBlock {
        let view = container(mtm);
        let ring = DialRing::new(mtm);
        view.addSubview(&ring);
        let style = TextStyle {
            tabular: true,
            ..Role::Display.style().size(DIAL_FIGURE, DIAL_FIGURE + 4.0)
        };
        let figure = Paragraph::new(mtm, &dial.figure, style, Token::Ink, false);
        figure.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        figure.setAccessibilityRole(Some(unsafe { NSAccessibilityStaticTextRole }));
        let caption = text(mtm, &dial.caption, Role::Small.style(), Token::Ink2);
        view.addSubview(&figure);
        view.addSubview(&caption);
        let make = |kind, action: &Option<CardAction>| {
            action.as_ref().map(|action| {
                let made = button(kind, action);
                view.addSubview(&made);
                made
            })
        };
        let less = make(ButtonKind::Secondary, &dial.less);
        let main = make(ButtonKind::Primary, &dial.main);
        let more = make(ButtonKind::Secondary, &dial.more);
        let block = DialBlock {
            view,
            ring,
            figure,
            caption,
            less,
            more,
            main,
        };
        block.update(dial);
        block
    }

    pub fn update(&self, dial: &Dial) {
        self.figure.set_text(&dial.figure);
        self.figure
            .setAccessibilityLabel(Some(&NSString::from_str(&dial.words)));
        self.caption.set_text(&dial.caption);
        self.ring.set(dial.left, dial.running);
    }

    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let left = ((width - RING) / 2.0).round();
        self.ring.setFrame(NSRect::new(
            NSPoint::new(left, 0.0),
            NSSize::new(RING, RING),
        ));
        self.ring.draw();
        let inner = RING - 2.0 * RING_LINE - 2.0 * space::M;
        let figure_h = self.figure.fit(inner);
        let caption_h = self.caption.fit(inner);
        let both = figure_h + caption_h;
        let top = ((RING - both) / 2.0).round();
        let fw = self.figure.frame().size.width;
        self.figure
            .setFrameOrigin(NSPoint::new((width / 2.0 - fw / 2.0).round(), top));
        let cw = self.caption.frame().size.width;
        self.caption.setFrameOrigin(NSPoint::new(
            (width / 2.0 - cw / 2.0).round(),
            top + figure_h,
        ));
        let row: Vec<&Retained<PebbleButton>> = [&self.less, &self.main, &self.more]
            .into_iter()
            .flatten()
            .collect();
        let widths: Vec<f64> = row.iter().map(|b| b.frame().size.width).collect();
        let used: f64 = widths.iter().sum::<f64>() + BUTTON_GAP * (row.len().max(1) - 1) as f64;
        let mut at = ((width - used) / 2.0).round();
        let top = RING + RING_GAP;
        let mut height = RING;
        for (button, w) in row.iter().zip(&widths) {
            let h = button.frame().size.height;
            button.setFrameOrigin(NSPoint::new(at, top));
            at += w + BUTTON_GAP;
            height = height.max(top + h);
        }
        self.view
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        height
    }
}

// ---------------------------------------------------------------- day

/// Where `minute` of the day falls, from the top of the hours shown
/// (`from` to `to`, minutes), `hour` points an hour. Pure.
pub fn day_y(minute: u32, from: u32, to: u32, hour: f64) -> f64 {
    let at = minute.clamp(from, to.max(from));
    f64::from(at - from) / 60.0 * hour
}

/// An event's colour stripe and the colour its calendar has, if any.
type Stripe = (Retained<NSView>, Option<[u8; 3]>);

/// An event's views: its pebble, its stripe, its words.
struct EventView {
    pebble: Retained<Pebble>,
    stripe: Retained<NSView>,
    /// The line for now where it crosses the event: before its words and
    /// after them when it passes through them.
    now: [Retained<NSView>; 2],
    title: Retained<Paragraph>,
    detail: Retained<Paragraph>,
}

/// The day's ivars: what it draws in colour, dressed again with the
/// appearance.
pub struct DayIvars {
    rules: RefCell<Vec<Retained<NSView>>>,
    stripes: RefCell<Vec<Stripe>>,
    now_line: RefCell<Option<Retained<NSView>>>,
    now_dot: RefCell<Option<Retained<NSView>>>,
    now_marks: RefCell<Vec<Retained<NSView>>>,
}

define_class!(
    /// A day's hours, y down, its lines coloured from the theme.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleDayView"]
    #[ivars = DayIvars]
    pub struct DayView;

    impl DayView {
        #[unsafe(method(isFlipped))]
        fn y_grows_down(&self) -> bool {
            true
        }

        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }
    }
);

impl DayView {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(DayIvars {
            rules: RefCell::new(Vec::new()),
            stripes: RefCell::new(Vec::new()),
            now_line: RefCell::new(None),
            now_dot: RefCell::new(None),
            now_marks: RefCell::new(Vec::new()),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        palette::watch(&*view, Self::restyle);
        view
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        let rule = palette.rgb(Token::Paper).mix(palette.rgb(Token::Ink), 0.14);
        skin::quietly(|| {
            for view in ivars.rules.borrow().iter() {
                if let Some(layer) = view.layer() {
                    layer.setBackgroundColor(Some(&rule.cg()));
                }
            }
            for (view, color) in ivars.stripes.borrow().iter() {
                let color = color
                    .map(|[r, g, b]| Rgb { r, g, b })
                    .unwrap_or(palette.rgb(Token::Accent));
                if let Some(layer) = view.layer() {
                    layer.setBackgroundColor(Some(&color.cg()));
                }
            }
            let warm = palette.rgb(Token::Waiting);
            let marks = ivars.now_marks.borrow();
            for view in [&*ivars.now_line.borrow(), &*ivars.now_dot.borrow()]
                .into_iter()
                .flatten()
                .chain(marks.iter())
            {
                if let Some(layer) = view.layer() {
                    layer.setBackgroundColor(Some(&warm.cg()));
                }
            }
        });
    }
}

fn plain_view(mtm: MainThreadMarker) -> Retained<NSView> {
    let view = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
    );
    view.setWantsLayer(true);
    view.setAccessibilityElement(false);
    view
}

/// The agenda's day: its heading and date, the hours and their lines,
/// the events at their times, the line for now across them.
pub struct DayBlock {
    pub view: Retained<DayView>,
    title: Retained<Paragraph>,
    date: Retained<Paragraph>,
    hours: Vec<Retained<Paragraph>>,
    events: Vec<EventView>,
    now_line: Retained<NSView>,
    now_dot: Retained<NSView>,
    day: RefCell<Day>,
    /// Its events came in once: later renders only set them.
    shown: Cell<bool>,
}

impl DayBlock {
    pub fn new(mtm: MainThreadMarker, day: &Day) -> DayBlock {
        let view = DayView::new(mtm);
        let title = text(mtm, &day.title, label_style(), Token::Ink2);
        let date = text(mtm, &day.date, label_style(), Token::Ink2);
        view.addSubview(&title);
        view.addSubview(&date);
        let mut rules = Vec::new();
        let hours = day
            .hours
            .iter()
            .map(|label| {
                let hour = text(mtm, label, figure_style(Role::Label), Token::Ink2);
                view.addSubview(&hour);
                let rule = plain_view(mtm);
                view.addSubview(&rule);
                rules.push(rule);
                hour
            })
            .collect();
        // The line for now across the day: under the events, each of them
        // drawing it again under its words where it crosses it.
        let now_line = plain_view(mtm);
        view.addSubview(&now_line);
        let mut stripes = Vec::new();
        let mut marks = Vec::new();
        let events = day
            .events
            .iter()
            .enumerate()
            .map(|(i, event)| {
                let pebble = Pebble::new(
                    mtm,
                    NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
                    PebbleSize::M,
                    Variant::nth(i),
                    Token::Paper2,
                    Elevation::Flat,
                );
                let stripe = plain_view(mtm);
                if let Some(layer) = stripe.layer() {
                    layer.setCornerRadius(STRIPE / 2.0);
                }
                pebble.addSubview(&stripe);
                stripes.push((stripe.clone(), event.color));
                let now = [plain_view(mtm), plain_view(mtm)];
                for part in &now {
                    part.setHidden(true);
                    pebble.addSubview(part);
                    marks.push(part.clone());
                }
                let title = text(mtm, &event.title, Role::BodyStrong.style(), Token::Ink);
                let detail = text(mtm, "", Role::Small.style(), Token::Ink2);
                pebble.addSubview(&title);
                pebble.addSubview(&detail);
                view.addSubview(&pebble);
                EventView {
                    pebble,
                    stripe,
                    now,
                    title,
                    detail,
                }
            })
            .collect();
        let now_dot = plain_view(mtm);
        if let Some(layer) = now_dot.layer() {
            layer.setCornerRadius(NOW_DOT / 2.0);
        }
        // The dot for now over the events.
        view.addSubview(&now_dot);
        {
            let ivars = view.ivars();
            ivars.rules.replace(rules);
            ivars.stripes.replace(stripes);
            ivars.now_line.replace(Some(now_line.clone()));
            ivars.now_dot.replace(Some(now_dot.clone()));
            ivars.now_marks.replace(marks);
        }
        view.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        view.setAccessibilityRole(Some(unsafe { NSAccessibilityStaticTextRole }));
        let block = DayBlock {
            view,
            title,
            date,
            hours,
            events,
            now_line,
            now_dot,
            day: RefCell::new(day.clone()),
            shown: Cell::new(false),
        };
        block.update(day);
        block
    }

    pub fn update(&self, day: &Day) {
        self.day.replace(day.clone());
        self.title.set_text(&day.title);
        self.date.set_text(&day.date);
        for (view, label) in self.hours.iter().zip(&day.hours) {
            view.set_text(label);
        }
        {
            let mut stripes = self.view.ivars().stripes.borrow_mut();
            for ((view, event), stripe) in
                self.events.iter().zip(&day.events).zip(stripes.iter_mut())
            {
                view.title.set_text(&event.title);
                let detail = event
                    .detail
                    .as_ref()
                    .map(|d| format!("· {d}"))
                    .unwrap_or_default();
                view.detail.set_text(&detail);
                view.pebble.set_label(&event.spoken);
                stripe.1 = event.color;
            }
        }
        let spoken: Vec<&str> = day.events.iter().map(|e| e.spoken.as_str()).collect();
        self.view
            .setAccessibilityLabel(Some(&NSString::from_str(&format!(
                "{}, {}. {}",
                day.title,
                day.date,
                spoken.join(". ")
            ))));
        self.view.restyle();
    }

    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let day = self.day.borrow();
        let title_h = self.title.fit(width / 2.0);
        self.title.setFrameOrigin(NSPoint::new(0.0, 0.0));
        let date_h = self.date.fit(width / 2.0);
        let dw = self.date.frame().size.width;
        self.date
            .setFrameOrigin(NSPoint::new(width - dw, ((title_h - date_h) / 2.0).round()));
        let top = DAY_HEAD.max(title_h) + space::S;
        let line_x = HOURS_W;
        for (i, hour) in self.hours.iter().enumerate() {
            let h = hour.fit(HOURS_W);
            let at = top + i as f64 * HOUR;
            hour.setFrameOrigin(NSPoint::new(0.0, (at - h / 2.0).round()));
            if let Some(rule) = self.view.ivars().rules.borrow().get(i) {
                rule.setFrame(NSRect::new(
                    NSPoint::new(line_x, at.round()),
                    NSSize::new(width - line_x, 1.0),
                ));
            }
        }
        let span_h = day.hours.len().saturating_sub(1) as f64 * HOUR;
        let still = motion::reduced();
        let first = !self.shown.replace(true);
        let left = line_x + space::S;
        for (i, (view, event)) in self.events.iter().zip(&day.events).enumerate() {
            let y0 = top + day_y(event.start, day.from, day.to, HOUR);
            let y1 = top + day_y(event.end, day.from, day.to, HOUR);
            let h = (y1 - y0)
                .max(EVENT_LEAST)
                .min(top + span_h - y0 + EVENT_LEAST);
            let w = width - left;
            view.pebble.setFrame(NSRect::new(
                NSPoint::new(left, y0.round()),
                NSSize::new(w, h.round()),
            ));
            // The pebble is y up inside.
            view.stripe.setFrame(NSRect::new(
                NSPoint::new(0.0, 0.0),
                NSSize::new(STRIPE, h.round()),
            ));
            let inner = w - STRIPE - 2.0 * space::M;
            let th = view.title.fit(inner);
            let tw = view.title.frame().size.width;
            let dh = view.detail.fit((inner - tw - space::XS).max(0.0));
            let line = th.max(dh);
            let text_top = ((EVENT_LEAST.min(h) - line) / 2.0).max(4.0);
            view.title
                .setFrameOrigin(NSPoint::new(STRIPE + space::M, (h - text_top - th).round()));
            view.detail.setFrameOrigin(NSPoint::new(
                STRIPE + space::M + tw + space::XS,
                (h - text_top - th + (th - dh) - 1.0).round(),
            ));
            if first && !still {
                view.pebble.setWantsLayer(true);
                if let Some(layer) = view.pebble.layer() {
                    let delay = 0.1 + i as f64 * STAGGER;
                    ease_in(&layer, "opacity", 0.0, 1.0, 0.35, delay);
                    spring_in(&layer, "transform.translation.x", 10.0, 0.0, FILL, delay);
                }
            }
        }
        let now_at = day
            .now
            .filter(|now| *now >= day.from && *now <= day.to)
            .map(|now| (top + day_y(now, day.from, day.to, HOUR)).round());
        for view in &self.events {
            // Across an event, the line is the event's own (the pebble is
            // y up inside), broken around its words when it meets them.
            let frame = view.pebble.frame();
            let (y0, w, h) = (frame.origin.y, frame.size.width, frame.size.height);
            let Some(at) = now_at.filter(|at| *at > y0 && *at < y0 + h) else {
                for part in &view.now {
                    part.setHidden(true);
                }
                continue;
            };
            let y = (y0 + h - at - NOW_LINE / 2.0).round();
            // Where the words are, across and up: (left, right, bottom, top).
            let words = [&view.title, &view.detail]
                .iter()
                .map(|t| t.frame())
                .filter(|f| f.size.width > 0.0)
                .fold(None::<(f64, f64, f64, f64)>, |all, f| {
                    let (l, r) = (f.origin.x, f.origin.x + f.size.width);
                    let (b, t) = (f.origin.y, f.origin.y + f.size.height);
                    Some(all.map_or((l, r, b, t), |a| {
                        (a.0.min(l), a.1.max(r), a.2.min(b), a.3.max(t))
                    }))
                });
            let spans = match words.filter(|&(_, _, b, t)| y + NOW_LINE > b && y < t) {
                Some((l, r, _, _)) => [(0.0, l - space::XS), (r + space::S, w)],
                None => [(0.0, w), (w, w)],
            };
            for (part, (from, to)) in view.now.iter().zip(spans) {
                part.setHidden(to - from < 1.0);
                part.setFrame(NSRect::new(
                    NSPoint::new(from.round(), y),
                    NSSize::new((to - from).max(0.0).round(), NOW_LINE),
                ));
            }
        }
        match now_at {
            Some(at) => {
                self.now_line.setHidden(false);
                self.now_dot.setHidden(false);
                self.now_line.setFrame(NSRect::new(
                    NSPoint::new(line_x, at - NOW_LINE / 2.0),
                    NSSize::new(width - line_x, NOW_LINE),
                ));
                self.now_dot.setFrame(NSRect::new(
                    NSPoint::new(line_x - NOW_DOT / 2.0, at - NOW_DOT / 2.0),
                    NSSize::new(NOW_DOT, NOW_DOT),
                ));
                if first && !still {
                    breathe(&self.now_dot);
                }
            }
            _ => {
                self.now_line.setHidden(true);
                self.now_dot.setHidden(true);
            }
        }
        let height = (top + span_h + space::XS).ceil();
        self.view
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        self.view.restyle();
        height
    }
}

/// The dot for now breathes, slowly, as long as it shows.
fn breathe(view: &NSView) {
    let Some(layer) = view.layer() else {
        return;
    };
    let key = NSString::from_str("opacity");
    let pulse = CABasicAnimation::animationWithKeyPath(Some(&key));
    // SAFETY: the values are numbers, the property a layer's scalar; the
    // timing function name is an immutable static.
    unsafe {
        pulse.setFromValue(Some(&objc2_foundation::NSNumber::new_f64(1.0)));
        pulse.setToValue(Some(&objc2_foundation::NSNumber::new_f64(0.45)));
        pulse.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(
            kCAMediaTimingFunctionEaseInEaseOut,
        )));
    }
    pulse.setDuration(1.6);
    pulse.setAutoreverses(true);
    pulse.setRepeatCount(f32::INFINITY);
    layer.addAnimation_forKey(&pulse, Some(&key));
}

// ---------------------------------------------------------------- checks

/// Sends a press of a key to the module.
pub type Press = Rc<dyn Fn(ControlKey)>;

/// A to-do's views: its check, its words, the rule under it.
struct CheckLine {
    check: Retained<PebbleButton>,
    title: Retained<Paragraph>,
    detail: Retained<Paragraph>,
    late: Retained<Paragraph>,
    rule: Retained<NSView>,
}

/// The reminders' checks: a line each, a round check that fills and ticks
/// when pressed, then sends.
pub struct ChecksBlock {
    pub view: Retained<TopDownView>,
    lines: Vec<CheckLine>,
    /// What each line sends, as the panel last gave it.
    sends: RefCell<Vec<Option<ControlKey>>>,
    /// Sends a press of `key` to the module.
    press: RefCell<Option<Press>>,
}

impl ChecksBlock {
    pub fn new(mtm: MainThreadMarker, checks: &[Check]) -> Rc<ChecksBlock> {
        let view = container(mtm);
        let lines = checks
            .iter()
            .map(|check| {
                let button = PebbleButton::new(mtm, ButtonKind::Check, Default::default());
                let side = ButtonKind::Check.view_height();
                button.setFrameSize(NSSize::new(side, side));
                button.set_spoken(Some(
                    &check
                        .done
                        .as_ref()
                        .map(|done| format!("{}: {}", done.title, check.title))
                        .unwrap_or_else(|| check.title.clone()),
                ));
                let title = text(mtm, &check.title, Role::Body.style(), Token::Ink);
                let detail = text(mtm, "", Role::Small.style(), Token::Ink2);
                let late = text(mtm, "", Role::Small.style().weight(600.0), Token::Waiting);
                let rule = plain_view(mtm);
                for each in [&title, &detail, &late] {
                    view.addSubview(each);
                }
                view.addSubview(&button);
                view.addSubview(&rule);
                CheckLine {
                    check: button,
                    title,
                    detail,
                    late,
                    rule,
                }
            })
            .collect();
        let block = Rc::new(ChecksBlock {
            view,
            lines,
            sends: RefCell::new(Vec::new()),
            press: RefCell::new(None),
        });
        for (i, line) in block.lines.iter().enumerate() {
            let weak = Rc::downgrade(&block);
            line.check.set_action(move || {
                if let Some(block) = weak.upgrade() {
                    block.tick(i);
                }
            });
        }
        block.update(checks, None);
        block
    }

    /// What it shows; `press` sends a press to the module.
    pub fn update(&self, checks: &[Check], press: Option<Press>) {
        if press.is_some() {
            self.press.replace(press);
        }
        let palette = palette::for_view(&self.view);
        let rule = palette.rgb(Token::Paper).mix(palette.rgb(Token::Ink), 0.14);
        let mut sends = Vec::with_capacity(checks.len());
        for (i, (line, check)) in self.lines.iter().zip(checks).enumerate() {
            line.title.set_text(&check.title);
            line.detail
                .set_text(check.detail.as_deref().unwrap_or_default());
            line.late
                .set_text(check.late.as_deref().unwrap_or_default());
            line.check
                .set_enabled(check.done.as_ref().is_some_and(|d| d.enabled));
            line.rule.setHidden(i + 1 == checks.len());
            if let Some(layer) = line.rule.layer() {
                skin::quietly(|| layer.setBackgroundColor(Some(&rule.cg())));
            }
            sends.push(check.done.as_ref().map(|done| done.key));
        }
        self.sends.replace(sends);
    }

    /// Line `i` ticked: its check fills, then the press goes.
    fn tick(&self, i: usize) {
        let Some(line) = self.lines.get(i) else {
            return;
        };
        let Some(key) = self.sends.borrow().get(i).copied().flatten() else {
            return;
        };
        line.check.set_content(ButtonContent {
            icon: Some(Icon::Check),
            ..ButtonContent::default()
        });
        line.check.set_selected(true);
        line.check.set_enabled(false);
        if !motion::reduced() {
            for view in [&line.title, &line.detail, &line.late] {
                view.setWantsLayer(true);
                if let Some(layer) = view.layer() {
                    let key = NSString::from_str("opacity");
                    let fade = CABasicAnimation::animationWithKeyPath(Some(&key));
                    // SAFETY: the values are numbers, the property a layer's scalar.
                    unsafe {
                        fade.setFromValue(Some(&objc2_foundation::NSNumber::new_f64(1.0)));
                        fade.setToValue(Some(&objc2_foundation::NSNumber::new_f64(0.45)));
                    }
                    fade.setDuration(CHECK_SEND);
                    spring::set(&layer, "opacity", 0.45);
                    layer.addAnimation_forKey(&fade, Some(&key));
                }
            }
        }
        let Some(press) = self.press.borrow().clone() else {
            return;
        };
        let wait = if motion::reduced() { 0.05 } else { CHECK_SEND };
        let block = RcBlock::new(move |_: NonNull<NSTimer>| press(key));
        // SAFETY: the block sends one press on the main thread; the timer
        // keeps it until then.
        let _timer =
            unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(wait, false, &block) };
    }

    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let text_x = CHECK_W + CHECK_TEXT_GAP;
        let inner = (width - text_x).max(0.0);
        let mut top = 0.0;
        for line in &self.lines {
            let th = line.title.fit(inner);
            let dh = line.detail.fit(inner);
            let dw = line.detail.frame().size.width;
            let lh = line.late.fit((inner - dw - space::S).max(0.0));
            let says = !line.detail.text().is_empty();
            let lates = !line.late.text().is_empty();
            let words = th + if says || lates { dh.max(lh) + 2.0 } else { 0.0 };
            let height = words.max(CHECK_LINE - 2.0 * space::S) + 2.0 * space::S;
            let words_top = top + ((height - words) / 2.0).round();
            line.title.setFrameOrigin(NSPoint::new(text_x, words_top));
            line.detail
                .setFrameOrigin(NSPoint::new(text_x, words_top + th + 2.0));
            let late_x = if says { text_x + dw + space::S } else { text_x };
            line.late
                .setFrameOrigin(NSPoint::new(late_x, words_top + th + 2.0));
            line.late.setHidden(!lates);
            let side = line.check.frame().size.height;
            line.check.setFrameOrigin(NSPoint::new(
                ((CHECK_W - side) / 2.0).round(),
                top + ((height - side) / 2.0).round(),
            ));
            top += height;
            line.rule.setFrame(NSRect::new(
                NSPoint::new(0.0, top.round()),
                NSSize::new(width, 1.0),
            ));
        }
        let height = top.ceil();
        self.view
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        height
    }

    /// Where each line ends, down from the top of what it was placed in:
    /// a panel cut short is cut between two lines.
    pub fn line_ends(&self) -> Vec<f64> {
        let origin = self.view.frame().origin.y;
        self.lines
            .iter()
            .map(|line| origin + line.rule.frame().origin.y)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_minute_falls_at_its_place_in_the_hours_shown() {
        assert_eq!(day_y(990, 900, 1260, 38.0), 57.0);
        assert_eq!(day_y(800, 900, 1260, 38.0), 0.0, "before: at the top");
        assert_eq!(day_y(1300, 900, 1260, 38.0), 228.0, "after: at the bottom");
    }
}
