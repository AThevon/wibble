//! The sheets of the helpers that read the Mac, drawn for each of them
//! rather than as a list: the processor's pulse ([`Block::Pulse`]), flat
//! bars two to a line, a rate's last minute drawn small in place of its
//! bar ([`Block::Bars`]), who takes the most
//! ([`Block::Busiest`]), the battery drawn as full as it is
//! ([`Block::Charge`]) with small tiles under it ([`Block::Chips`]), what
//! comes down and goes up as a mirrored chart ([`Block::Flows`]), and the
//! disk as a thick bar with its two lines ([`Block::Capacity`]).
//!
//! Everything sits flat on the sheet, words first and figures big, small
//! capitals for the captions. What moves is only the data: on opening,
//! the bars and the battery spring to their fill one after the other and
//! the charts draw themselves in; then each new reading glides a chart on
//! by one step, over the time between two readings, and the newest dot
//! pops. A sheen crosses the battery now and then. Only stroke ends,
//! transforms and opacity are animated, never a frame. With Reduce Motion
//! everything shows at its value at once, and nothing loops.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSAccessibilityGroupRole, NSView};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGMutablePath, CGPath};
use objc2_foundation::{NSArray, NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{
    CAAnimationGroup, CABasicAnimation, CALayer, CAMediaTiming, CAMediaTimingFunction,
    CAShapeLayer, kCAFillModeBackwards, kCAMediaTimingFunctionEaseInEaseOut,
    kCAMediaTimingFunctionEaseOut,
};

use super::card::tint_ink;
use super::gauge::{self, smooth};
use super::monitor::{self, BarView, ChartView, moved_on};
use crate::module::pocket::Tint;
use crate::module::{Capacity, Charge, Fact, FlatBar, Flows, Graph, Pulse, Share};
use crate::ui::design::color::Rgb;
use crate::ui::design::elevation::Elevation;
use crate::ui::design::motion;
use crate::ui::design::palette::{self, Palette, Token};
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::spring::{self, Spring};
use crate::ui::design::typography::{Role, TextStyle};
use crate::ui::design::views::skin;
use crate::ui::design::views::{Paragraph, Pebble};

/// The pulse's chart, and the gap above it.
const PULSE_CHART: f64 = 72.0;
const PULSE_GAP: f64 = space::M;
/// Between a big figure and its words, and between them and a caption.
const FIGURE_GAP: f64 = space::S;
const CAPTION_GAP: f64 = 2.0;
/// Flat bars: their thickness, the gap between two side by side, between
/// a label and its bar, and between a bar and its line.
const FLAT_BAR: f64 = 8.0;
/// A rate's last minute, drawn small in place of a flat bar.
const TRACE: f64 = 24.0;
const FLAT_SIDE_GAP: f64 = space::L;
const FLAT_GAP: f64 = 6.0;
/// A line of who takes the most: its height, its bar's thickness, the
/// room of its figure, and the share of the width its name takes.
const BUSY_LINE: f64 = 22.0;
const BUSY_BAR: f64 = 6.0;
const BUSY_FIGURE: f64 = 44.0;
const BUSY_NAME: f64 = 0.3;
/// The battery drawn: its height, the widest it gets, its rim, its
/// corners, the nub and the gap inside it.
const CELL_HEIGHT: f64 = 62.0;
const CELL_WIDTH: f64 = 248.0;
const CELL_RIM: f64 = 2.5;
const CELL_RADIUS: f64 = 12.0;
const NUB: (f64, f64) = (7.0, 20.0);
const NUB_GAP: f64 = 4.0;
const CELL_INSET: f64 = 6.0;
/// How long the sheen takes to cross, and how often it comes.
const SHEEN: f64 = 1.1;
const SHEEN_EVERY: f64 = 7.0;
/// A tile under the battery.
const CHIP_PAD: f64 = space::M;
const CHIP_GAP: f64 = space::S;
/// The mirrored chart, its areas' strength, and the gap above and under.
const FLOW_CHART: f64 = 120.0;
const FLOW_AREA: f64 = 0.5;
const FLOW_GAP: f64 = space::M;
const FLOW_FOOT: f64 = space::S;
/// The disk's bar, how far its marks stand out of it, and their width.
const ROOM_BAR: f64 = 22.0;
const MARK_OVER: f64 = 5.0;
const MARK_WIDTH: f64 = 2.0;
const ROOM_GAP: f64 = space::M;
/// The fills springing in, one after the other, as the sheet opens.
const FILL: Spring = Spring::new(0.55, 0.8);
const FIRST_DELAY: f64 = 0.12;
const STAGGER: f64 = 0.06;
/// The mirrored chart growing out of its line as the sheet opens.
const GROW_IN: f64 = 0.6;

/// A reading's colour, tinted `tint`, keeping 3:1 on the sheet.
fn ink_of(tint: Tint, palette: &Palette) -> Rgb {
    let tint = if tint == Tint::Plain {
        Tint::Accent
    } else {
        tint
    };
    tint_ink(tint, palette, 3.0).unwrap_or(palette.rgb(Token::Accent))
}

/// A token's colour, kept at 3:1 on the sheet by mixing it toward `ink`.
fn token_ink(token: Token, palette: &Palette) -> Rgb {
    let (color, ink, paper) = (
        palette.rgb(token),
        palette.rgb(Token::Ink),
        palette.rgb(Token::Paper),
    );
    (0..=20)
        .map(|step| color.mix(ink, f64::from(step) * 0.05))
        .find(|each| each.contrast(paper) >= 3.0)
        .unwrap_or(ink)
}

fn text(mtm: MainThreadMarker, words: &str, style: TextStyle, color: Token) -> Retained<Paragraph> {
    let view = Paragraph::new(mtm, words, style, color, false);
    // Read with its block, as one element.
    view.setAccessibilityElement(false);
    view
}

/// A big figure: the title face, tabular.
fn figure_style() -> TextStyle {
    TextStyle {
        tabular: true,
        ..Role::Display.style()
    }
}

/// A caption in small capitals.
fn caption_style() -> TextStyle {
    Role::Label.style().uppercase()
}

/// A view's frame from the top of a y-up parent `height` tall.
fn from_top(height: f64, x: f64, top: f64, size: NSSize) -> NSRect {
    NSRect::new(
        NSPoint::new(x.round(), (height - top - size.height).round()),
        size,
    )
}

/// What a sketch does when the theme or the appearance changes.
type Restyle = Box<dyn Fn(&Palette)>;

/// The sketch's ivars: its [`Restyle`].
pub struct SketchIvars {
    restyle: RefCell<Option<Restyle>>,
}

define_class!(
    /// A view that only holds layers (or the block's other views), styled
    /// again when the appearance or the theme changes.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleSketchView"]
    #[ivars = SketchIvars]
    pub struct SketchView;

    impl SketchView {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }
    }
);

impl SketchView {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(SketchIvars {
            restyle: RefCell::new(None),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        palette::watch(&*view, Self::restyle);
        view
    }

    /// A block's holder: one element to VoiceOver, read as `spoken`.
    fn holder(mtm: MainThreadMarker) -> Retained<Self> {
        let view = Self::new(mtm);
        view.setAccessibilityElement(true);
        // SAFETY: AppKit's role constants are immutable statics.
        view.setAccessibilityRole(Some(unsafe { NSAccessibilityGroupRole }));
        view
    }

    fn say(&self, spoken: &str) {
        self.setAccessibilityLabel(Some(&NSString::from_str(spoken)));
    }

    fn on_restyle(&self, restyle: impl Fn(&Palette) + 'static) {
        self.ivars().restyle.replace(Some(Box::new(restyle)));
        self.restyle();
    }

    fn restyle(&self) {
        let palette = palette::for_view(self);
        if let Some(restyle) = self.ivars().restyle.borrow().as_ref() {
            skin::quietly(|| restyle(&palette));
        }
        if let Some(host) = self.layer() {
            skin::set_scale(&host, skin::backing_scale(self));
        }
    }

    fn host(&self) -> Retained<CALayer> {
        self.layer().expect("a layer-backed view")
    }
}

fn shape() -> Retained<CAShapeLayer> {
    let layer = CAShapeLayer::new();
    layer.setFillColor(None);
    layer
}

fn retained(path: &CGMutablePath) -> CFRetained<CGPath> {
    CFRetained::from(path as &CGPath)
}

/// A straight line from `from` to `to`.
fn segment(from: (f64, f64), to: (f64, f64)) -> CFRetained<CGPath> {
    let path = CGMutablePath::new();
    // SAFETY: a null transform is the identity; the path is live.
    unsafe {
        CGMutablePath::move_to_point(Some(&path), std::ptr::null(), from.0, from.1);
        CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), to.0, to.1);
    }
    retained(&path)
}

fn rounded(rect: CGRect, radius: f64) -> CFRetained<CGPath> {
    let path = CGMutablePath::new();
    let r = radius
        .min(rect.size.height / 2.0)
        .min(rect.size.width / 2.0);
    // SAFETY: a null transform is the identity; the path is live.
    unsafe {
        CGMutablePath::add_rounded_rect(Some(&path), std::ptr::null(), rect, r, r);
    }
    retained(&path)
}

/// The area between `points` (x growing) and the line at `base`, as a
/// smooth line that never overshoots them. Pure but for the path.
fn area_to(points: &[(f64, f64)], base: f64) -> CFRetained<CGPath> {
    let path = CGMutablePath::new();
    if let (Some(first), Some(last)) = (points.first(), points.last()) {
        let null = std::ptr::null();
        // SAFETY: a null transform is the identity; the path is live.
        unsafe {
            CGMutablePath::move_to_point(Some(&path), null, first.0, base);
            CGMutablePath::add_line_to_point(Some(&path), null, first.0, first.1);
            for (c1, c2, to) in smooth(points) {
                CGMutablePath::add_curve_to_point(
                    Some(&path),
                    null,
                    c1.0,
                    c1.1,
                    c2.0,
                    c2.1,
                    to.0,
                    to.1,
                );
            }
            CGMutablePath::add_line_to_point(Some(&path), null, last.0, base);
            CGMutablePath::close_subpath(Some(&path));
        }
    }
    retained(&path)
}

/// The points of one half of a mirrored chart `width` wide: `values`
/// (0 to 1, oldest first) from `base` up (`way` 1) or down (`way` -1),
/// at most `room` from it, one step more on the left for when it glides.
/// Pure.
pub fn half_points(values: &[f32], width: f64, base: f64, room: f64, way: f64) -> Vec<(f64, f64)> {
    let n = values.len();
    if n == 0 {
        return Vec::new();
    }
    let step = if n > 1 { width / (n - 1) as f64 } else { 0.0 };
    let points: Vec<(f64, f64)> = values
        .iter()
        .enumerate()
        .map(|(i, v)| (i as f64 * step, base + way * gauge::clamp(*v) * room))
        .collect();
    gauge::lead_in(&points)
}

/// Where the line of a mirrored chart `height` tall goes (y up) and how
/// far a reading of 1 reaches from it, so the two halves share the height
/// as their highest readings (`over` and `under`, 0 to 1, on the same
/// scale) need: the larger fills its side, the other its own, and no band
/// stays empty under the line. Readings that together reach less than 1
/// keep the full scale, centred. `edge` is kept clear top and bottom.
/// Pure.
pub fn mirror_split(over: f32, under: f32, height: f64, edge: f64) -> (f64, f64) {
    let inner = (height - 2.0 * edge).max(0.0);
    let (over, under) = (gauge::clamp(over), gauge::clamp(under));
    let room = inner / (over + under).max(1.0);
    let spare = inner - (over + under) * room;
    ((edge + spare / 2.0 + under * room).round(), room)
}

/// The highest of `values`, 0 when there are none.
fn peak(values: &[f32]) -> f32 {
    values.iter().copied().fold(0.0, f32::max)
}

/// Where each of `marks` (0 to 1) falls on a bar `width` wide, kept
/// inside its round ends. Pure.
pub fn mark_xs(marks: &[f32], width: f64, ends: f64) -> Vec<f64> {
    let room = (width - 2.0 * ends).max(0.0);
    marks
        .iter()
        .map(|m| (ends + gauge::clamp(*m) * room).round())
        .collect()
}

/// Eases `key` on `layer` from `from` to its value over `seconds`, after
/// `delay`, showing `from` until then; nothing with Reduce Motion.
fn ease_in(layer: &CALayer, key: &str, from: f64, seconds: f64, delay: f64) {
    if motion::reduced() {
        return;
    }
    let key = NSString::from_str(key);
    let ease = CABasicAnimation::animationWithKeyPath(Some(&key));
    // SAFETY: the value is a number, the property a layer's scalar.
    unsafe { ease.setFromValue(Some(&NSNumber::new_f64(from))) };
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

/// A big figure with its words beside it, on one line when they fit,
/// else the words under it; returns the height, the texts placed in a
/// y-up parent `height` tall at `top` (or measured only, `height` 0).
fn figure_line(
    figure: &Paragraph,
    words: &Paragraph,
    width: f64,
    place: Option<(f64, f64)>,
) -> f64 {
    let figure_h = figure.fit(width);
    let figure_w = figure.frame().size.width;
    let together = figure_w + FIGURE_GAP + words.natural_width() <= width;
    let words_h = if together {
        words.fit(width - figure_w - FIGURE_GAP)
    } else {
        words.fit(width)
    };
    let height = if together {
        figure_h.max(words_h)
    } else {
        figure_h + words_h
    };
    if let Some((parent, top)) = place {
        let figure_size = figure.frame().size;
        figure.setFrame(from_top(parent, 0.0, top, figure_size));
        let words_size = words.frame().size;
        if together {
            // On the figure's baseline, about.
            let down = (figure_h - words_h - 3.0).max(0.0);
            words.setFrame(from_top(
                parent,
                figure_w + FIGURE_GAP,
                top + down,
                words_size,
            ));
        } else {
            words.setFrame(from_top(parent, 0.0, top + figure_h, words_size));
        }
    }
    height
}

/// The processor's pulse: its figure big, its words beside it, a caption
/// in small capitals, then the chart with a dotted line at half.
pub struct PulseBlock {
    pub holder: Retained<SketchView>,
    figure: Retained<Paragraph>,
    words: Retained<Paragraph>,
    caption: Retained<Paragraph>,
    half: Retained<SketchView>,
    line: Retained<CAShapeLayer>,
    chart: Retained<ChartView>,
}

impl PulseBlock {
    pub fn new(mtm: MainThreadMarker, pulse: &Pulse) -> PulseBlock {
        let holder = SketchView::holder(mtm);
        let figure = text(mtm, &pulse.figure, figure_style(), Token::Ink);
        let words = text(mtm, &pulse.words, Role::Body.style(), Token::Ink2);
        let caption = text(mtm, &pulse.caption, caption_style(), Token::Ink2);
        let half = SketchView::new(mtm);
        let line = shape();
        line.setLineWidth(1.0);
        line.setLineDashPattern(Some(&NSArray::from_retained_slice(&[
            NSNumber::new_f64(2.0),
            NSNumber::new_f64(4.0),
        ])));
        half.host().addSublayer(&line);
        let dotted = line.clone();
        half.on_restyle(move |palette| {
            dotted.setStrokeColor(Some(&palette.rgb(Token::Ink2).cg_alpha(0.45)));
        });
        let chart = ChartView::new(mtm);
        for view in [&*figure, &*words, &*caption] {
            holder.addSubview(view);
        }
        holder.addSubview(&half);
        holder.addSubview(&chart);
        let block = PulseBlock {
            holder,
            figure,
            words,
            caption,
            half,
            line,
            chart,
        };
        block.update(pulse);
        block
    }

    pub fn update(&self, pulse: &Pulse) {
        self.figure.set_text(&pulse.figure);
        self.words.set_text(&pulse.words);
        self.caption.set_text(&pulse.caption);
        self.holder.say(&pulse.spoken);
        self.chart.show(&Graph {
            label: String::new(),
            words: String::new(),
            figure: String::new(),
            spoken: String::new(),
            values: pulse.values.clone(),
            line: Vec::new(),
            every: pulse.every,
            tint: pulse.tint,
            icon: None,
        });
    }

    /// Lays it out at `y` (top down), `width` wide; returns its height.
    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let first = figure_line(&self.figure, &self.words, width, None);
        let caption_h = self.caption.fit(width);
        let height = first + CAPTION_GAP + caption_h + PULSE_GAP + PULSE_CHART;
        self.holder
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        figure_line(&self.figure, &self.words, width, Some((height, 0.0)));
        let caption_size = self.caption.frame().size;
        self.caption
            .setFrame(from_top(height, 0.0, first + CAPTION_GAP, caption_size));
        let chart = NSSize::new(width, PULSE_CHART);
        self.half
            .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), chart));
        let mid = (PULSE_CHART / 2.0).round() + 0.5;
        skin::quietly(|| self.line.setPath(Some(&segment((0.0, mid), (width, mid)))));
        self.chart.resize(chart);
        self.chart.setFrameOrigin(NSPoint::new(0.0, 0.0));
        height
    }
}

/// A small chart's layers, in place of a flat bar.
struct TraceLayers {
    above: Retained<CAShapeLayer>,
    below: Retained<CAShapeLayer>,
    line: Retained<CAShapeLayer>,
}

/// One flat bar: its label, the bar (or the last minute drawn small), its
/// line.
struct FlatTile {
    label: Retained<Paragraph>,
    bar: Retained<BarView>,
    trace: Retained<SketchView>,
    layers: std::rc::Rc<TraceLayers>,
    values: RefCell<Option<(Vec<f32>, Vec<f32>)>>,
    drawn: Cell<bool>,
    delay: f64,
    caption: Retained<Paragraph>,
}

impl FlatTile {
    fn new(mtm: MainThreadMarker, bar: &FlatBar, delay: f64) -> FlatTile {
        let trace = SketchView::new(mtm);
        let layers = std::rc::Rc::new(TraceLayers {
            above: shape(),
            below: shape(),
            line: shape(),
        });
        let host = trace.host();
        host.setMasksToBounds(true);
        host.addSublayer(&layers.above);
        host.addSublayer(&layers.below);
        host.addSublayer(&layers.line);
        let (styled, tint) = (layers.clone(), bar.tint);
        trace.on_restyle(move |palette| {
            let above = ink_of(tint, palette);
            let below = token_ink(Token::Waiting, palette);
            styled.above.setFillColor(Some(&above.cg_alpha(FLOW_AREA)));
            styled.below.setFillColor(Some(&below.cg_alpha(FLOW_AREA)));
            styled
                .line
                .setStrokeColor(Some(&palette.rgb(Token::Ink2).cg_alpha(0.35)));
        });
        let tile = FlatTile {
            label: text(mtm, &bar.label, caption_style(), Token::Ink2),
            bar: BarView::new(mtm),
            trace,
            layers,
            values: RefCell::new(None),
            drawn: Cell::new(false),
            delay,
            caption: text(mtm, &bar.caption, Role::Small.style(), Token::Ink2),
        };
        tile.bar.set_delay(delay);
        tile
    }

    fn update(&self, bar: &FlatBar) {
        self.label.set_text(&bar.label);
        self.caption.set_text(&bar.caption);
        self.bar.setHidden(bar.trace.is_some());
        self.trace.setHidden(bar.trace.is_none());
        match &bar.trace {
            Some(trace) => {
                self.values
                    .replace(Some((trace.above.clone(), trace.below.clone())));
                self.draw();
            }
            None => {
                self.values.replace(None);
                self.bar.set(bar.fill, 0, bar.tint);
            }
        }
    }

    /// What it draws, as tall as it is.
    fn graphic(&self) -> f64 {
        if self.values.borrow().is_some() {
            TRACE
        } else {
            FLAT_BAR
        }
    }

    /// The small chart: one area up from the bottom, or two each way from
    /// a line set where both fill it ([`mirror_split`]); grown out of its
    /// line the first time.
    fn draw(&self) {
        let size = self.trace.frame().size;
        let (w, h) = (size.width, size.height);
        let values = self.values.borrow();
        let Some((above, below)) = values.as_ref() else {
            return;
        };
        if w <= 1.0 || h <= 1.0 {
            return;
        }
        let (base, room) = if below.is_empty() {
            (0.5, h - 1.5)
        } else {
            mirror_split(peak(above), peak(below), h, 1.0)
        };
        let layers = &self.layers;
        skin::quietly(|| {
            for layer in [&layers.above, &layers.below] {
                layer.setFrame(CGRect::new(CGPoint::ZERO, CGSize::new(w, h)));
            }
            layers.above.setPath(Some(&area_to(
                &half_points(above, w, base, room, 1.0),
                base,
            )));
            layers.below.setPath(Some(&area_to(
                &half_points(below, w, base, room, -1.0),
                base,
            )));
            layers
                .line
                .setPath(Some(&segment((0.0, base + 0.5), (w, base + 0.5))));
            layers.line.setLineWidth(1.0);
        });
        if !self.drawn.get() && above.len() > 1 {
            self.drawn.set(true);
            for layer in [&layers.above, &layers.below] {
                layer.setAnchorPoint(CGPoint::new(0.5, base / h));
                layer.setPosition(CGPoint::new(w / 2.0, base));
                ease_in(layer, "transform.scale.y", 0.05, GROW_IN, self.delay);
                ease_in(layer, "opacity", 0.0, GROW_IN * 0.6, self.delay);
            }
        }
        self.trace.restyle();
    }

    /// Its parts from `top` (y down) at `left`, `w` wide, its graphic in a
    /// band `band` tall, in a holder `height` tall.
    fn place(&self, height: f64, left: f64, top: f64, w: f64, label: f64, band: f64) {
        let size = self.label.frame().size;
        self.label.setFrame(from_top(height, left, top, size));
        let own = self.graphic();
        let at = top + label + FLAT_GAP + ((band - own) / 2.0).round();
        self.bar.resize(NSSize::new(w, FLAT_BAR));
        self.bar
            .setFrame(from_top(height, left, at, NSSize::new(w, FLAT_BAR)));
        let size = NSSize::new(w, TRACE);
        let resized = self.trace.frame().size != size;
        self.trace.setFrame(from_top(height, left, at, size));
        if resized {
            self.draw();
        }
        let size = self.caption.frame().size;
        self.caption.setFrame(from_top(
            height,
            left,
            top + label + FLAT_GAP + band + FLAT_GAP,
            size,
        ));
    }
}

/// Flat bars, two to a line; a rate's the last minute drawn small.
pub struct BarsBlock {
    pub holder: Retained<SketchView>,
    tiles: Vec<FlatTile>,
}

impl BarsBlock {
    pub fn new(mtm: MainThreadMarker, bars: &[FlatBar]) -> BarsBlock {
        let holder = SketchView::holder(mtm);
        let tiles = bars
            .iter()
            .enumerate()
            .map(|(i, bar)| {
                let tile = FlatTile::new(mtm, bar, FIRST_DELAY + i as f64 * STAGGER);
                holder.addSubview(&tile.label);
                holder.addSubview(&tile.bar);
                holder.addSubview(&tile.trace);
                holder.addSubview(&tile.caption);
                tile
            })
            .collect();
        let block = BarsBlock { holder, tiles };
        block.update(bars);
        block
    }

    pub fn update(&self, bars: &[FlatBar]) {
        for (tile, bar) in self.tiles.iter().zip(bars) {
            tile.update(bar);
        }
        let spoken: Vec<String> = bars
            .iter()
            .map(|bar| match &bar.trace {
                Some(trace) => trace.spoken.clone(),
                None => format!("{}: {}", bar.label, bar.caption),
            })
            .collect();
        self.holder.say(&spoken.join(". "));
    }

    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let half = ((width - FLAT_SIDE_GAP) / 2.0).floor();
        let mut lines = Vec::new();
        for pair in self.tiles.chunks(2) {
            let w = if pair.len() == 1 { width } else { half };
            let label = pair.iter().map(|t| t.label.fit(w)).fold(0.0, f64::max);
            let band = pair.iter().map(FlatTile::graphic).fold(0.0, f64::max);
            let caption = pair.iter().map(|t| t.caption.fit(w)).fold(0.0, f64::max);
            lines.push((w, label, band, caption));
        }
        let height: f64 = lines
            .iter()
            .map(|(_, label, band, caption)| label + FLAT_GAP + band + FLAT_GAP + caption)
            .sum::<f64>()
            + space::M * lines.len().saturating_sub(1) as f64;
        self.holder
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        let mut top = 0.0;
        for (pair, (w, label, band, caption)) in self.tiles.chunks(2).zip(lines) {
            for (i, tile) in pair.iter().enumerate() {
                let left = if i == 0 { 0.0 } else { width - w };
                tile.place(height, left, top, w, label, band);
            }
            top += label + FLAT_GAP + band + FLAT_GAP + caption + space::M;
        }
        height
    }
}

/// One line of who takes the most.
struct BusyLine {
    name: Retained<Paragraph>,
    bar: Retained<BarView>,
    figure: Retained<Paragraph>,
}

/// Who takes the most, flat: a name, a bar, a figure.
pub struct BusiestBlock {
    pub holder: Retained<SketchView>,
    lines: Vec<BusyLine>,
}

impl BusiestBlock {
    pub fn new(mtm: MainThreadMarker, shares: &[Share]) -> BusiestBlock {
        let holder = SketchView::holder(mtm);
        let figure_style = TextStyle {
            tabular: true,
            ..Role::Figure.style()
        };
        let lines = shares
            .iter()
            .enumerate()
            .map(|(i, share)| {
                let line = BusyLine {
                    name: text(mtm, &share.title, Role::Body.style(), Token::Ink),
                    bar: BarView::new(mtm),
                    figure: text(mtm, &share.figure, figure_style, Token::Ink2),
                };
                line.bar.set_delay(FIRST_DELAY + 0.1 + i as f64 * STAGGER);
                holder.addSubview(&line.name);
                holder.addSubview(&line.bar);
                holder.addSubview(&line.figure);
                line
            })
            .collect();
        let block = BusiestBlock { holder, lines };
        block.update(shares);
        block
    }

    pub fn update(&self, shares: &[Share]) {
        let most = shares
            .iter()
            .map(|share| share.fill)
            .fold(0.0_f32, f32::max)
            .max(1e-3);
        for (line, share) in self.lines.iter().zip(shares) {
            line.name.set_text(&share.title);
            line.figure.set_text(&share.figure);
            line.bar.set(share.fill / most, 0, Tint::Accent);
        }
        let spoken: Vec<String> = shares
            .iter()
            .map(|share| format!("{} {}", share.title, share.figure))
            .collect();
        self.holder.say(&spoken.join(", "));
    }

    /// Where each line ends, down from the top of what they were placed in.
    pub fn line_ends(&self) -> Vec<f64> {
        let top = self.holder.frame().origin.y;
        (1..=self.lines.len())
            .map(|i| top + i as f64 * BUSY_LINE + (i - 1) as f64 * 4.0)
            .collect()
    }

    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let n = self.lines.len();
        let height = n as f64 * BUSY_LINE + n.saturating_sub(1) as f64 * 4.0;
        self.holder
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        let name_w = (width * BUSY_NAME).floor();
        let bar_x = name_w + space::S;
        let bar_w = (width - bar_x - BUSY_FIGURE - space::M).max(1.0);
        for (i, line) in self.lines.iter().enumerate() {
            let top = i as f64 * (BUSY_LINE + 4.0);
            let name_h = line.name.fit(name_w);
            let size = line.name.frame().size;
            line.name.setFrame(from_top(
                height,
                0.0,
                top + (BUSY_LINE - name_h) / 2.0,
                size,
            ));
            line.bar.resize(NSSize::new(bar_w, BUSY_BAR));
            line.bar.setFrame(from_top(
                height,
                bar_x,
                top + (BUSY_LINE - BUSY_BAR) / 2.0,
                NSSize::new(bar_w, BUSY_BAR),
            ));
            let figure_h = line.figure.fit(BUSY_FIGURE);
            let size = line.figure.frame().size;
            line.figure.setFrame(from_top(
                height,
                width - size.width,
                top + (BUSY_LINE - figure_h) / 2.0,
                size,
            ));
        }
        height
    }
}

/// The battery drawn: its rim, its nub, its charge and the sheen.
struct CellLayers {
    rim: Retained<CAShapeLayer>,
    nub: Retained<CAShapeLayer>,
    fill: Retained<CAShapeLayer>,
    clip: Retained<CAShapeLayer>,
    sheen: Retained<CAShapeLayer>,
    bolt: Retained<CAShapeLayer>,
}

/// The battery's charge: the battery drawn, then its figure and words.
pub struct ChargeBlock {
    pub holder: Retained<SketchView>,
    cell: Retained<SketchView>,
    layers: std::rc::Rc<CellLayers>,
    figure: Retained<Paragraph>,
    words: Retained<Paragraph>,
    level: Cell<f64>,
    tint: std::rc::Rc<Cell<Tint>>,
    charging: Cell<bool>,
    shown: Cell<bool>,
}

impl ChargeBlock {
    pub fn new(mtm: MainThreadMarker, charge: &Charge) -> ChargeBlock {
        let holder = SketchView::holder(mtm);
        let cell = SketchView::new(mtm);
        let layers = std::rc::Rc::new(CellLayers {
            rim: shape(),
            nub: shape(),
            fill: shape(),
            clip: shape(),
            sheen: shape(),
            bolt: shape(),
        });
        let host = cell.host();
        host.addSublayer(&layers.rim);
        host.addSublayer(&layers.nub);
        // The charge and its sheen inside the rim's rounded inside.
        let inside = CALayer::new();
        // SAFETY: the mask is a live layer the cell keeps.
        unsafe { inside.setMask(Some(&layers.clip)) };
        inside.addSublayer(&layers.fill);
        inside.addSublayer(&layers.sheen);
        host.addSublayer(&inside);
        host.addSublayer(&layers.bolt);
        // SAFETY: Core Animation's cap constants are immutable statics.
        unsafe { layers.fill.setLineCap(objc2_quartz_core::kCALineCapButt) };
        let tint = std::rc::Rc::new(Cell::new(charge.tint));
        let (styled, shade) = (layers.clone(), tint.clone());
        cell.on_restyle(move |palette| {
            let ink = ink_of(shade.get(), palette);
            let rim = palette.rgb(Token::Ink2);
            styled.rim.setStrokeColor(Some(&rim.cg_alpha(0.7)));
            styled.nub.setFillColor(Some(&rim.cg_alpha(0.7)));
            styled.fill.setStrokeColor(Some(&ink.cg()));
            styled
                .clip
                .setFillColor(Some(&palette.rgb(Token::Ink).cg()));
            styled
                .sheen
                .setFillColor(Some(&palette.rgb(Token::Paper).cg_alpha(0.22)));
            styled
                .bolt
                .setFillColor(Some(&palette.rgb(Token::Paper).cg()));
        });
        let figure = text(mtm, &charge.figure, figure_style(), Token::Ink);
        let words = text(mtm, &charge.words, Role::Body.style(), Token::Ink2);
        holder.addSubview(&cell);
        holder.addSubview(&figure);
        holder.addSubview(&words);
        let block = ChargeBlock {
            holder,
            cell,
            layers,
            figure,
            words,
            level: Cell::new(0.0),
            tint,
            charging: Cell::new(false),
            shown: Cell::new(false),
        };
        block.update(charge);
        block
    }

    pub fn update(&self, charge: &Charge) {
        self.figure.set_text(&charge.figure);
        self.words.set_text(&charge.words);
        self.holder.say(&charge.spoken);
        let level = gauge::clamp(charge.level);
        let moved = (self.level.replace(level) - level).abs() > 1e-6;
        let restyled = self.tint.replace(charge.tint) != charge.tint
            || self.charging.replace(charge.charging) != charge.charging;
        if restyled {
            self.cell.restyle();
            self.draw();
        } else if moved && self.shown.get() {
            spring::animate(&self.layers.fill, "strokeEnd", level, FILL);
        }
    }

    /// The paths for the cell's size; the first time, the charge springs
    /// in from empty and the sheen starts coming by.
    fn draw(&self) {
        let size = self.cell.frame().size;
        let (w, h) = (size.width, size.height);
        if w <= 1.0 {
            return;
        }
        let layers = &self.layers;
        let body = CGRect::new(
            CGPoint::new(CELL_RIM / 2.0, CELL_RIM / 2.0),
            CGSize::new(w - NUB.0 - NUB_GAP - CELL_RIM, h - CELL_RIM),
        );
        let inner = CGRect::new(
            CGPoint::new(CELL_RIM + CELL_INSET - 1.0, CELL_RIM + CELL_INSET - 1.0),
            CGSize::new(
                body.size.width - 2.0 * (CELL_INSET - 1.0) - CELL_RIM,
                body.size.height - 2.0 * (CELL_INSET - 1.0) - CELL_RIM,
            ),
        );
        let y = h / 2.0;
        let first = !self.shown.replace(true);
        skin::quietly(|| {
            layers.rim.setPath(Some(&rounded(body, CELL_RADIUS)));
            layers.rim.setLineWidth(CELL_RIM);
            layers.nub.setPath(Some(&rounded(
                CGRect::new(
                    CGPoint::new(w - NUB.0, (h - NUB.1) / 2.0),
                    CGSize::new(NUB.0, NUB.1),
                ),
                2.5,
            )));
            layers
                .clip
                .setPath(Some(&rounded(inner, CELL_RADIUS - CELL_INSET + 1.0)));
            layers.fill.setPath(Some(&segment(
                (inner.origin.x, y),
                (inner.origin.x + inner.size.width, y),
            )));
            layers.fill.setLineWidth(inner.size.height);
            // A slanted band, out of sight on the left until it crosses.
            let band = CGMutablePath::new();
            let slant = inner.size.height * 0.5;
            let bw = 26.0;
            let (x0, y0, y1) = (
                inner.origin.x - bw - slant,
                inner.origin.y,
                inner.origin.y + inner.size.height,
            );
            // SAFETY: a null transform is the identity; the path is live.
            unsafe {
                let null = std::ptr::null();
                CGMutablePath::move_to_point(Some(&band), null, x0 + slant, y1);
                CGMutablePath::add_line_to_point(Some(&band), null, x0 + slant + bw, y1);
                CGMutablePath::add_line_to_point(Some(&band), null, x0 + bw, y0);
                CGMutablePath::add_line_to_point(Some(&band), null, x0, y0);
                CGMutablePath::close_subpath(Some(&band));
            }
            layers.sheen.setPath(Some(&retained(&band)));
            layers.bolt.setPath(Some(&bolt_path(inner)));
            layers.bolt.setHidden(!self.charging.get());
        });
        let level = self.level.get();
        if first && !motion::reduced() {
            spring::set(&layers.fill, "strokeEnd", 0.0);
            let fill = layers.fill.clone();
            let key = NSString::from_str("strokeEnd");
            let animation = FILL.animation(&key, 0.0, level);
            // SAFETY: the fill mode is an immutable static.
            unsafe { animation.setFillMode(kCAFillModeBackwards) };
            animation.setBeginTime(objc2_quartz_core::CACurrentMediaTime() + FIRST_DELAY);
            spring::set(&fill, "strokeEnd", level);
            fill.addAnimation_forKey(&animation, Some(&key));
            sheen(
                &layers.sheen,
                inner.size.width + 2.0 * (26.0 + inner.size.height),
            );
        } else {
            spring::set(&layers.fill, "strokeEnd", level);
        }
        self.cell.restyle();
    }

    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let cell_w = width.min(CELL_WIDTH);
        let line = figure_line(&self.figure, &self.words, width, None);
        let height = CELL_HEIGHT + space::M + line;
        self.holder
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        let size = NSSize::new(cell_w, CELL_HEIGHT);
        let resized = self.cell.frame().size != size;
        self.cell.setFrame(from_top(height, 0.0, 0.0, size));
        if resized || !self.shown.get() {
            self.draw();
        }
        figure_line(
            &self.figure,
            &self.words,
            width,
            Some((height, CELL_HEIGHT + space::M)),
        );
        height
    }
}

/// A small bolt in the middle of `inside`, cut out of the charge while
/// it charges.
fn bolt_path(inside: CGRect) -> CFRetained<CGPath> {
    let (cx, cy) = (
        inside.origin.x + inside.size.width / 2.0,
        inside.origin.y + inside.size.height / 2.0,
    );
    let s = inside.size.height * 0.36;
    let points = [
        (0.15, 1.0),
        (-0.45, -0.1),
        (-0.02, -0.1),
        (-0.15, -1.0),
        (0.45, 0.1),
        (0.02, 0.1),
    ];
    let path = CGMutablePath::new();
    // SAFETY: a null transform is the identity; the path is live.
    unsafe {
        let null = std::ptr::null();
        for (i, (px, py)) in points.iter().enumerate() {
            let (x, y) = (cx + px * s, cy + py * s);
            if i == 0 {
                CGMutablePath::move_to_point(Some(&path), null, x, y);
            } else {
                CGMutablePath::add_line_to_point(Some(&path), null, x, y);
            }
        }
        CGMutablePath::close_subpath(Some(&path));
    }
    retained(&path)
}

/// The sheen crossing `by` points now and then, forever (never with
/// Reduce Motion).
fn sheen(layer: &CALayer, by: f64) {
    if motion::reduced() {
        return;
    }
    let key = NSString::from_str("transform.translation.x");
    let cross = CABasicAnimation::animationWithKeyPath(Some(&key));
    // SAFETY: the values are numbers, the property a layer's scalar.
    unsafe {
        cross.setFromValue(Some(&NSNumber::new_f64(0.0)));
        cross.setToValue(Some(&NSNumber::new_f64(by)));
    }
    cross.setDuration(SHEEN);
    // SAFETY: the timing function name is an immutable static.
    cross.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(unsafe {
        kCAMediaTimingFunctionEaseInEaseOut
    })));
    let group = CAAnimationGroup::new();
    let cross: Retained<objc2_quartz_core::CAAnimation> =
        Retained::into_super(Retained::into_super(cross));
    group.setAnimations(Some(&NSArray::from_retained_slice(&[cross])));
    group.setDuration(SHEEN_EVERY);
    group.setRepeatCount(f32::INFINITY);
    // The first one once the charge has filled.
    group.setBeginTime(objc2_quartz_core::CACurrentMediaTime() + 1.4);
    layer.addAnimation_forKey(&group, Some(&NSString::from_str("sheen")));
}

/// Small quiet tiles side by side, a label over a value each.
pub struct ChipsBlock {
    pub holder: Retained<SketchView>,
    chips: Vec<(Retained<Pebble>, Retained<Paragraph>, Retained<Paragraph>)>,
}

impl ChipsBlock {
    pub fn new(mtm: MainThreadMarker, facts: &[Fact]) -> ChipsBlock {
        let holder = SketchView::holder(mtm);
        let chips = facts
            .iter()
            .enumerate()
            .map(|(i, fact)| {
                let pebble = Pebble::new(
                    mtm,
                    NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
                    PebbleSize::M,
                    Variant::nth(i + 1),
                    Token::Paper2,
                    Elevation::Flat,
                );
                let label = text(mtm, &fact.label, caption_style(), Token::Ink2);
                let value = text(
                    mtm,
                    &fact.value,
                    TextStyle {
                        tabular: true,
                        ..Role::Title.style().weight(500.0)
                    },
                    Token::Ink,
                );
                pebble.addSubview(&label);
                pebble.addSubview(&value);
                holder.addSubview(&pebble);
                (pebble, label, value)
            })
            .collect();
        let block = ChipsBlock { holder, chips };
        block.update(facts);
        block
    }

    pub fn update(&self, facts: &[Fact]) {
        for ((_, label, value), fact) in self.chips.iter().zip(facts) {
            label.set_text(&fact.label);
            value.set_text(&fact.value);
        }
        let spoken: Vec<String> = facts
            .iter()
            .map(|fact| format!("{}: {}", fact.label, fact.value))
            .collect();
        self.holder.say(&spoken.join(". "));
    }

    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let n = self.chips.len().max(1) as f64;
        let w = ((width - CHIP_GAP * (n - 1.0)) / n).floor();
        let inner = (w - 2.0 * CHIP_PAD).max(0.0);
        let height = self
            .chips
            .iter()
            .map(|(_, label, value)| {
                CHIP_PAD + label.fit(inner) + 2.0 + value.fit(inner) + CHIP_PAD
            })
            .fold(0.0, f64::max);
        self.holder
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        for (i, (pebble, label, value)) in self.chips.iter().enumerate() {
            let left = i as f64 * (w + CHIP_GAP);
            pebble.setFrame(from_top(height, left, 0.0, NSSize::new(w, height)));
            let size = label.frame().size;
            label.setFrame(from_top(height, CHIP_PAD, CHIP_PAD, size));
            let top = CHIP_PAD + size.height + 2.0;
            let size = value.frame().size;
            value.setFrame(from_top(height, CHIP_PAD, top, size));
        }
        height
    }
}

/// The mirrored chart's layers.
struct FlowLayers {
    plot: Retained<CALayer>,
    down: Retained<CAShapeLayer>,
    up: Retained<CAShapeLayer>,
    line: Retained<CAShapeLayer>,
}

/// One side of a flow's heading: its arrow, its figure, its unit.
struct FlowHead {
    arrow: Retained<Paragraph>,
    figure: Retained<Paragraph>,
    unit: Retained<Paragraph>,
}

impl FlowHead {
    fn new(mtm: MainThreadMarker, arrow: &str, color: Token, holder: &SketchView) -> FlowHead {
        let head = FlowHead {
            arrow: text(mtm, arrow, Role::Title.style(), color),
            figure: text(mtm, "", figure_style(), Token::Ink),
            unit: text(
                mtm,
                "",
                TextStyle {
                    tabular: true,
                    ..Role::Figure.style()
                },
                Token::Ink2,
            ),
        };
        holder.addSubview(&head.arrow);
        holder.addSubview(&head.figure);
        holder.addSubview(&head.unit);
        head
    }

    fn height(&self) -> f64 {
        self.figure.fit(400.0).max(self.arrow.fit(40.0))
    }

    fn place(&self, parent: f64, x: f64, line: f64) {
        let arrow = self.arrow.frame().size;
        self.arrow
            .setFrame(from_top(parent, x, (line - arrow.height) / 2.0, arrow));
        let figure_x = x + arrow.width + space::M;
        let figure = self.figure.frame().size;
        self.figure
            .setFrame(from_top(parent, figure_x, 0.0, figure));
        self.unit.fit(80.0);
        let unit = self.unit.frame().size;
        self.unit.setFrame(from_top(
            parent,
            figure_x + figure.width + space::XS,
            (line - unit.height - 3.0).max(0.0),
            unit,
        ));
    }
}

/// What comes down and goes up: the two rates, the mirrored chart, a
/// caption at each end.
pub struct FlowsBlock {
    pub holder: Retained<SketchView>,
    down: FlowHead,
    up: FlowHead,
    chart: Retained<SketchView>,
    layers: std::rc::Rc<FlowLayers>,
    caption: Retained<Paragraph>,
    span: Retained<Paragraph>,
    values: RefCell<(Vec<f32>, Vec<f32>)>,
    every: Cell<f32>,
    drawn: Cell<bool>,
}

impl FlowsBlock {
    pub fn new(mtm: MainThreadMarker, flows: &Flows) -> FlowsBlock {
        let holder = SketchView::holder(mtm);
        let down = FlowHead::new(mtm, "\u{2193}", Token::Accent, &holder);
        let up = FlowHead::new(mtm, "\u{2191}", Token::Waiting, &holder);
        let chart = SketchView::new(mtm);
        let layers = std::rc::Rc::new(FlowLayers {
            plot: CALayer::new(),
            down: shape(),
            up: shape(),
            line: shape(),
        });
        let host = chart.host();
        host.setMasksToBounds(true);
        host.addSublayer(&layers.plot);
        layers.plot.addSublayer(&layers.down);
        layers.plot.addSublayer(&layers.up);
        host.addSublayer(&layers.line);
        let styled = layers.clone();
        chart.on_restyle(move |palette| {
            let down = ink_of(Tint::Accent, palette);
            let up = token_ink(Token::Waiting, palette);
            styled.down.setFillColor(Some(&down.cg_alpha(FLOW_AREA)));
            styled.up.setFillColor(Some(&up.cg_alpha(FLOW_AREA)));
            styled
                .line
                .setStrokeColor(Some(&palette.rgb(Token::Ink2).cg_alpha(0.35)));
        });
        let caption = text(mtm, &flows.caption, caption_style(), Token::Ink2);
        let span = text(mtm, &flows.span, caption_style(), Token::Ink2);
        holder.addSubview(&chart);
        holder.addSubview(&caption);
        holder.addSubview(&span);
        let block = FlowsBlock {
            holder,
            down,
            up,
            chart,
            layers,
            caption,
            span,
            values: RefCell::new((Vec::new(), Vec::new())),
            every: Cell::new(2.0),
            drawn: Cell::new(false),
        };
        block.update(flows);
        block
    }

    pub fn update(&self, flows: &Flows) {
        self.down.figure.set_text(&flows.down.figure);
        self.down.unit.set_text(&flows.down.unit);
        self.up.figure.set_text(&flows.up.figure);
        self.up.unit.set_text(&flows.up.unit);
        self.caption.set_text(&flows.caption);
        self.span.set_text(&flows.span);
        self.holder.say(&flows.spoken);
        self.every.set(flows.every.max(0.1));
        let moved = moved_on(&self.values.borrow().0, &flows.down.values);
        self.values
            .replace((flows.down.values.clone(), flows.up.values.clone()));
        self.draw(moved);
    }

    fn draw(&self, moved: Option<usize>) {
        let size = self.chart.frame().size;
        let (w, h) = (size.width, size.height);
        if w <= 1.0 || h <= 1.0 {
            return;
        }
        let (down, up) = &*self.values.borrow();
        let (mid, room) = mirror_split(peak(down), peak(up), h, 2.0);
        let layers = &self.layers;
        skin::quietly(|| {
            layers
                .plot
                .setFrame(CGRect::new(CGPoint::ZERO, CGSize::new(w, h)));
            for layer in [&layers.down, &layers.up] {
                layer.setFrame(CGRect::new(CGPoint::ZERO, CGSize::new(w, h)));
            }
            layers
                .down
                .setPath(Some(&area_to(&half_points(down, w, mid, room, 1.0), mid)));
            layers
                .up
                .setPath(Some(&area_to(&half_points(up, w, mid, room, -1.0), mid)));
            layers
                .line
                .setPath(Some(&segment((0.0, mid + 0.5), (w, mid + 0.5))));
            layers.line.setLineWidth(1.0);
        });
        let still = motion::reduced();
        let step = if down.len() > 1 {
            w / (down.len() - 1) as f64
        } else {
            0.0
        };
        if !self.drawn.get() && down.len() > 1 {
            self.drawn.set(true);
            // Grown out of the line, each way.
            for (layer, delay) in [(&layers.down, 0.05), (&layers.up, 0.12)] {
                layer.setAnchorPoint(CGPoint::new(0.5, mid / h));
                layer.setPosition(CGPoint::new(w / 2.0, mid));
                ease_in(layer, "transform.scale.y", 0.05, GROW_IN, delay);
                ease_in(layer, "opacity", 0.0, GROW_IN * 0.6, delay);
            }
        } else if let Some(k) = moved.filter(|_| !still && step > 0.0) {
            monitor::glide(&layers.plot, k as f64 * step, f64::from(self.every.get()));
        }
        self.chart.restyle();
    }

    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let line = self.down.height().max(self.up.height());
        let caption_h = self
            .caption
            .fit(width / 2.0)
            .max(self.span.fit(width / 2.0));
        let height = line + FLOW_GAP + FLOW_CHART + FLOW_FOOT + caption_h;
        self.holder
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        self.down.place(height, 0.0, line);
        self.up.place(height, (width / 2.0).round(), line);
        let size = NSSize::new(width, FLOW_CHART);
        let resized = self.chart.frame().size != size;
        self.chart
            .setFrame(from_top(height, 0.0, line + FLOW_GAP, size));
        if resized {
            self.draw(None);
        }
        let size = self.caption.frame().size;
        self.caption
            .setFrame(from_top(height, 0.0, height - caption_h, size));
        let size = self.span.frame().size;
        self.span.setFrame(from_top(
            height,
            width - size.width,
            height - caption_h,
            size,
        ));
        height
    }
}

/// How full something is: its words, a line, the bar with its marks, a
/// caption at each end.
pub struct CapacityBlock {
    pub holder: Retained<SketchView>,
    words: Retained<Paragraph>,
    detail: Retained<Paragraph>,
    bar: Retained<BarView>,
    marks: Retained<SketchView>,
    layers: std::rc::Rc<Vec<Retained<CAShapeLayer>>>,
    used: Retained<Paragraph>,
    names: Retained<Paragraph>,
    at: RefCell<Vec<f32>>,
    drawn: Cell<bool>,
}

impl CapacityBlock {
    pub fn new(mtm: MainThreadMarker, capacity: &Capacity) -> CapacityBlock {
        let holder = SketchView::holder(mtm);
        let words = text(mtm, &capacity.words, Role::Display.style(), Token::Ink);
        let detail = text(mtm, &capacity.detail, Role::Body.style(), Token::Ink2);
        let bar = BarView::new(mtm);
        bar.set_delay(FIRST_DELAY);
        let marks = SketchView::new(mtm);
        // One mark a line: where it fills up, where it is almost full.
        let layers = std::rc::Rc::new(vec![shape(), shape()]);
        for layer in layers.iter() {
            layer.setLineWidth(MARK_WIDTH);
            marks.host().addSublayer(layer);
        }
        let styled = layers.clone();
        marks.on_restyle(move |palette| {
            let colors = [
                token_ink(Token::Waiting, palette),
                token_ink(Token::Error, palette),
            ];
            for (layer, color) in styled.iter().zip(colors) {
                layer.setStrokeColor(Some(&color.cg()));
            }
        });
        let used = text(mtm, &capacity.used, caption_style(), Token::Ink2);
        let names = text(mtm, &capacity.names, caption_style(), Token::Ink2);
        for view in [&*words, &*detail] {
            holder.addSubview(view);
        }
        holder.addSubview(&bar);
        holder.addSubview(&marks);
        holder.addSubview(&used);
        holder.addSubview(&names);
        let block = CapacityBlock {
            holder,
            words,
            detail,
            bar,
            marks,
            layers,
            used,
            names,
            at: RefCell::new(Vec::new()),
            drawn: Cell::new(false),
        };
        block.update(capacity);
        block
    }

    pub fn update(&self, capacity: &Capacity) {
        self.words.set_text(&capacity.words);
        self.detail.set_text(&capacity.detail);
        self.used.set_text(&capacity.used);
        self.names.set_text(&capacity.names);
        self.holder.say(&capacity.spoken);
        self.bar.set(capacity.fill, 0, capacity.tint);
        let changed = *self.at.borrow() != capacity.marks;
        self.at.replace(capacity.marks.clone());
        if changed {
            self.draw_marks();
        }
    }

    fn draw_marks(&self) {
        let size = self.marks.frame().size;
        if size.width <= 1.0 {
            return;
        }
        let xs = mark_xs(&self.at.borrow(), size.width, ROOM_BAR / 2.0);
        skin::quietly(|| {
            for (i, layer) in self.layers.iter().enumerate() {
                match xs.get(i) {
                    Some(&x) => {
                        layer.setHidden(false);
                        layer.setPath(Some(&segment((x, 0.0), (x, size.height))));
                    }
                    None => layer.setHidden(true),
                }
            }
        });
        if !self.drawn.replace(true) {
            for (i, layer) in self.layers.iter().enumerate() {
                ease_in(layer, "opacity", 0.0, 0.3, 0.45 + i as f64 * STAGGER);
            }
        }
        self.marks.restyle();
    }

    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let words_h = self.words.fit(width);
        let detail_h = self.detail.fit(width);
        let caption_h = self.used.fit(width / 2.0).max(self.names.fit(width / 2.0));
        let bar_top = words_h + 2.0 + detail_h + ROOM_GAP + MARK_OVER;
        let height = bar_top + ROOM_BAR + MARK_OVER + space::S + caption_h;
        self.holder
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        let size = self.words.frame().size;
        self.words.setFrame(from_top(height, 0.0, 0.0, size));
        let size = self.detail.frame().size;
        self.detail
            .setFrame(from_top(height, 0.0, words_h + 2.0, size));
        let bar = NSSize::new(width, ROOM_BAR);
        self.bar.resize(bar);
        self.bar.setFrame(from_top(height, 0.0, bar_top, bar));
        let marks = NSSize::new(width, ROOM_BAR + 2.0 * MARK_OVER);
        let resized = self.marks.frame().size != marks;
        self.marks
            .setFrame(from_top(height, 0.0, bar_top - MARK_OVER, marks));
        if resized {
            self.draw_marks();
        }
        let top = height - caption_h;
        let size = self.used.frame().size;
        self.used.setFrame(from_top(height, 0.0, top, size));
        let size = self.names.frame().size;
        self.names
            .setFrame(from_top(height, width - size.width, top, size));
        height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_half_of_a_flow_grows_its_own_way_from_the_line() {
        let up = half_points(&[0.0, 0.5, 1.0], 100.0, 50.0, 40.0, 1.0);
        // A step more on the left, then the readings.
        assert_eq!(up.len(), 4);
        assert_eq!(up[1], (0.0, 50.0));
        assert_eq!(up[2], (50.0, 70.0));
        assert_eq!(up[3], (100.0, 90.0));
        let down = half_points(&[1.0, 2.0], 100.0, 50.0, 40.0, -1.0);
        assert_eq!(down[1], (0.0, 10.0));
        assert_eq!(down[2], (100.0, 10.0), "kept within its half");
        assert!(half_points(&[], 100.0, 50.0, 40.0, 1.0).is_empty());
    }

    #[test]
    fn a_mirrored_chart_leaves_no_band_empty() {
        // Down at its top, up at a fifth: the line low, both halves full.
        let (line, room) = mirror_split(1.0, 0.2, 100.0, 2.0);
        assert_eq!(line, 18.0);
        assert!((room - 80.0).abs() < 1e-4);
        assert!((line + room - 98.0).abs() < 0.5, "down reaches the top");
        assert!((line - 0.2 * room - 2.0).abs() < 0.5, "up the bottom");
        // As much both ways: the line in the middle, as before.
        assert_eq!(mirror_split(1.0, 1.0, 100.0, 2.0), (50.0, 48.0));
        // Little either way: the full scale, centred.
        assert_eq!(mirror_split(0.2, 0.2, 100.0, 2.0), (50.0, 96.0));
        assert_eq!(mirror_split(0.0, 0.0, 100.0, 2.0).0, 50.0);
    }

    #[test]
    fn the_marks_stay_inside_the_bars_round_ends() {
        assert_eq!(mark_xs(&[0.0, 1.0], 200.0, 11.0), [11.0, 189.0]);
        assert_eq!(mark_xs(&[0.5], 200.0, 11.0), [100.0]);
        assert_eq!(mark_xs(&[2.0, -1.0], 200.0, 11.0), [189.0, 11.0]);
    }
}
