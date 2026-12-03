//! The keep awake's sheet ([`Block::Cup`]): a cup in a ring. The ring is
//! the time left of the length chosen, `chosen` and round-capped on a
//! quiet track, and empties as it goes; the cup steams, two wisps rising
//! one after the other, while the Mac is kept awake. Under the cup, the
//! time left in small and its figure. The whole is a switch: a click, or
//! VoiceOver's press, turns it.
//!
//! Turned on, the ring sweeps in from empty on a spring and the steam
//! fades in; turned off, the ring draws back and the steam stops. A new
//! minute eases the ring down. With Reduce Motion the ring is set at once
//! and the cup does not steam (its colour still says it is on).

use std::cell::{Cell, RefCell};
use std::f64::consts::{FRAC_PI_2, PI};

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityCheckBoxRole, NSAccessibilitySwitchSubrole, NSView,
};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGMutablePath, CGPath};
use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CALayer, CAShapeLayer, CATransaction};

use crate::module::Cup;
use crate::ui::design::palette::{self, Token};
use crate::ui::design::spring::{self, Spring};
use crate::ui::design::typography::Role;
use crate::ui::design::views::Paragraph;
use crate::ui::design::{keyframes, motion};
use crate::ui::terrarium::click::ClickView;

/// The ring: its width across, its stroke.
pub const RING: f64 = 132.0;
const STROKE: f64 = 10.0;
/// The cup's box, and its line.
const CUP: CGSize = CGSize::new(34.0, 30.0);
const CUP_LINE: f64 = 2.5;
/// Between the cup and the caption, and the caption and the figure.
const CUP_GAP: f64 = 4.0;
/// A wisp: how far it rises, how long one takes, and the second's delay.
const RISE: f64 = 10.0;
const STEAM_PERIOD: f64 = 2.6;
const STEAM_DELAY: f64 = 0.9;
/// The ring sweeping in, and easing down for a new minute.
const SWEEP: Spring = Spring::new(0.5, 0.85);

pub struct CupIvars {
    /// The cup and its steam, moved as one.
    art: Retained<CALayer>,
    track: Retained<CAShapeLayer>,
    arc: Retained<CAShapeLayer>,
    cup: Retained<CAShapeLayer>,
    steam: [Retained<CAShapeLayer>; 2],
    awake: Cell<bool>,
    left: Cell<f64>,
    /// Drawn once: the first time shows as it is, without a sweep.
    drawn: Cell<bool>,
    spoken: RefCell<String>,
}

define_class!(
    /// A cup in a ring: drawn in layers, y-up.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleCupView"]
    #[ivars = CupIvars]
    pub struct CupView;

    impl CupView {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }
    }
);

/// A circle `radius` around `center` from its top, clockwise (y-up): a
/// stroke's `strokeEnd` is then how full it is.
fn ring_path(center: (f64, f64), radius: f64) -> CFRetained<CGPath> {
    let path = CGMutablePath::new();
    // SAFETY: a null transform is the identity; the path is live.
    unsafe {
        CGMutablePath::add_arc(
            Some(&path),
            std::ptr::null(),
            center.0,
            center.1,
            radius,
            FRAC_PI_2,
            FRAC_PI_2 - 2.0 * PI,
            true,
        );
    }
    CFRetained::from(&*path as &CGPath)
}

/// The cup in its box, y-up from its bottom left: a bowl open at the top,
/// round at the bottom, and its handle on the right.
fn cup_path() -> CFRetained<CGPath> {
    let path = CGMutablePath::new();
    let null = std::ptr::null();
    let p = Some(&*path);
    // SAFETY: a null transform is the identity; the path is live.
    unsafe {
        CGMutablePath::move_to_point(p, null, 4.0, 19.0);
        CGMutablePath::add_line_to_point(p, null, 4.0, 9.0);
        CGMutablePath::add_curve_to_point(p, null, 4.0, 3.0, 8.0, 1.5, 15.0, 1.5);
        CGMutablePath::add_curve_to_point(p, null, 22.0, 1.5, 26.0, 3.0, 26.0, 9.0);
        CGMutablePath::add_line_to_point(p, null, 26.0, 19.0);
        CGMutablePath::move_to_point(p, null, 26.0, 16.0);
        CGMutablePath::add_curve_to_point(p, null, 32.0, 16.0, 32.0, 8.0, 26.0, 8.0);
    }
    CFRetained::from(&*path as &CGPath)
}

/// A wisp of steam at `x`, from just over the cup's rim.
fn wisp_path(x: f64) -> CFRetained<CGPath> {
    let path = CGMutablePath::new();
    let null = std::ptr::null();
    // SAFETY: a null transform is the identity; the path is live.
    unsafe {
        CGMutablePath::move_to_point(Some(&path), null, x, 22.0);
        CGMutablePath::add_curve_to_point(Some(&path), null, x - 2.0, 25.0, x + 2.0, 27.0, x, 30.0);
    }
    CFRetained::from(&*path as &CGPath)
}

fn shape(width: f64) -> Retained<CAShapeLayer> {
    let layer = CAShapeLayer::new();
    layer.setFillColor(None);
    layer.setLineWidth(width);
    // SAFETY: Core Animation's cap and join constants are immutable statics.
    unsafe {
        layer.setLineCap(objc2_quartz_core::kCALineCapRound);
        layer.setLineJoin(objc2_quartz_core::kCALineJoinRound);
    }
    layer
}

impl CupView {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(CupIvars {
            art: CALayer::new(),
            track: shape(STROKE),
            arc: shape(STROKE),
            cup: shape(CUP_LINE),
            steam: [shape(CUP_LINE), shape(CUP_LINE)],
            awake: Cell::new(false),
            left: Cell::new(0.0),
            drawn: Cell::new(false),
            spoken: RefCell::new(String::new()),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(RING, RING));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        let ivars = view.ivars();
        let center = (RING / 2.0, RING / 2.0);
        let radius = (RING - STROKE) / 2.0;
        ivars.track.setPath(Some(&ring_path(center, radius)));
        ivars.arc.setPath(Some(&ring_path(center, radius)));
        ivars.arc.setStrokeEnd(0.0);
        ivars.cup.setPath(Some(&cup_path()));
        for (wisp, x) in ivars.steam.iter().zip([11.0, 18.0]) {
            wisp.setPath(Some(&wisp_path(x)));
            wisp.setOpacity(0.0);
        }
        if let Some(host) = view.layer() {
            host.addSublayer(&ivars.track);
            host.addSublayer(&ivars.arc);
            let art = &ivars.art;
            art.setFrame(CGRect::new(
                CGPoint::new((RING - CUP.width) / 2.0, (RING - CUP.height) / 2.0),
                CUP,
            ));
            art.addSublayer(&ivars.cup);
            for wisp in &ivars.steam {
                art.addSublayer(wisp);
            }
            host.addSublayer(art);
        }
        palette::watch(&*view, Self::restyle);
        view
    }

    fn restyle(&self) {
        let palette = palette::for_view(self);
        let ivars = self.ivars();
        let track = palette
            .rgb(Token::Paper2)
            .mix(palette.rgb(Token::Ink), 0.12);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        ivars.track.setStrokeColor(Some(&track.cg()));
        ivars.arc.setStrokeColor(Some(&palette.cg(Token::Chosen)));
        let cup = if ivars.awake.get() {
            Token::Ink
        } else {
            Token::Ink2
        };
        ivars.cup.setStrokeColor(Some(&palette.cg(cup)));
        for wisp in &ivars.steam {
            wisp.setStrokeColor(Some(&palette.cg(Token::Chosen)));
        }
        CATransaction::commit();
    }

    /// Shows `cup`: the ring sweeps or eases to it, the steam starts or
    /// stops.
    fn show(&self, cup: &Cup) {
        let ivars = self.ivars();
        let fill = if cup.awake {
            f64::from(cup.left.clamp(0.0, 1.0))
        } else {
            0.0
        };
        let was_awake = ivars.awake.replace(cup.awake);
        let first = !ivars.drawn.replace(true);
        ivars.left.set(fill);
        ivars.spoken.replace(cup.spoken.clone());
        let still = first || motion::reduced();
        if still {
            spring::set(&ivars.arc, "strokeEnd", fill);
        } else {
            spring::animate(&ivars.arc, "strokeEnd", fill, SWEEP);
        }
        if was_awake != cup.awake || first {
            self.restyle();
            self.steam(cup.awake && !motion::reduced());
        }
    }

    /// The steam rising, or not.
    fn steam(&self, on: bool) {
        for (i, wisp) in self.ivars().steam.iter().enumerate() {
            if !on {
                keyframes::stop(wisp, "opacity");
                keyframes::stop(wisp, "transform.translation.y");
                wisp.setOpacity(0.0);
                continue;
            }
            // One wisp's breath, the second a step behind the first.
            let shift = |t: f64| (t - STEAM_DELAY * i as f64 / STEAM_PERIOD).rem_euclid(1.0);
            let opacity = keyframes::sample(STEAM_PERIOD, |t| {
                let t = shift(t);
                if t < 0.4 {
                    t / 0.4 * 0.9
                } else {
                    0.9 * (1.0 - (t - 0.4) / 0.6)
                }
            });
            let rise = keyframes::sample(STEAM_PERIOD, |t| -4.0 + shift(t) * RISE);
            wisp.setOpacity(1.0);
            keyframes::repeat_numbers(wisp, "opacity", &opacity, STEAM_PERIOD);
            keyframes::repeat_numbers(wisp, "transform.translation.y", &rise, STEAM_PERIOD);
        }
    }
}

/// The cup's block in a panel: the ring, its texts, and the click over it.
pub struct CupBlock {
    pub view: Retained<NSView>,
    ring: Retained<CupView>,
    caption: Retained<Paragraph>,
    figure: Retained<Paragraph>,
    click: Retained<ClickView>,
}

impl CupBlock {
    pub fn new(mtm: MainThreadMarker, cup: &Cup) -> CupBlock {
        let view = NSView::initWithFrame(
            NSView::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(RING, RING)),
        );
        let ring = CupView::new(mtm);
        view.addSubview(&ring);
        let caption = Paragraph::new(mtm, &cup.caption, Role::Label.style(), Token::Ink2, false);
        let figure = Paragraph::new(mtm, &cup.figure, Role::Title.style(), Token::Ink, false);
        view.addSubview(&caption);
        view.addSubview(&figure);
        let click = ClickView::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(RING, RING)),
        );
        click.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        unsafe {
            click.setAccessibilityRole(Some(NSAccessibilityCheckBoxRole));
            click.setAccessibilitySubrole(Some(NSAccessibilitySwitchSubrole));
        }
        view.addSubview(&click);
        let block = CupBlock {
            view,
            ring,
            caption,
            figure,
            click,
        };
        block.update(cup);
        block
    }

    /// Shows `cup` now; a click on it runs `turn`.
    pub fn update(&self, cup: &Cup) {
        self.ring.show(cup);
        self.caption.set_text(&cup.caption);
        self.caption.setHidden(cup.caption.is_empty());
        self.figure.set_text(&cup.figure);
        self.click
            .setAccessibilityLabel(Some(&NSString::from_str(&cup.spoken)));
        let value = NSNumber::new_bool(cup.awake);
        // SAFETY: a switch's value is a number, 1 when on.
        unsafe {
            self.click
                .setAccessibilityValue(Some(&value as &objc2::runtime::AnyObject));
        }
        self.lay_texts();
    }

    pub fn set_action(&self, turn: impl Fn() + 'static) {
        let label = self.ring.ivars().spoken.borrow().clone();
        self.click.set_action(turn, Some(&label));
        // Read as a switch, not a button, whatever `set_action` said.
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        unsafe {
            self.click
                .setAccessibilityRole(Some(NSAccessibilityCheckBoxRole));
            self.click
                .setAccessibilitySubrole(Some(NSAccessibilitySwitchSubrole));
        }
    }

    /// The caption and the figure under the cup, in the middle (y-up).
    fn lay_texts(&self) {
        let figure_h = self.figure.fit(RING - 2.0 * STROKE - 8.0);
        let figure_w = self.figure.frame().size.width;
        let caption_h = if self.caption.isHidden() {
            0.0
        } else {
            self.caption.fit(RING)
        };
        let caption_w = self.caption.frame().size.width;
        let below = figure_h + caption_h + CUP_GAP;
        let whole = CUP.height + below;
        let top = (RING + whole) / 2.0;
        let cup_y = top - CUP.height;
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.ring.ivars().art.setFrame(CGRect::new(
            CGPoint::new(((RING - CUP.width) / 2.0).round(), cup_y.round()),
            CUP,
        ));
        CATransaction::commit();
        let mut y = cup_y - CUP_GAP;
        if caption_h > 0.0 {
            y -= caption_h;
            self.caption
                .setFrameOrigin(NSPoint::new(((RING - caption_w) / 2.0).round(), y.round()));
        }
        y -= figure_h;
        self.figure
            .setFrameOrigin(NSPoint::new(((RING - figure_w) / 2.0).round(), y.round()));
    }

    /// Laid out at `y` (top down) in a column `width` wide from `x`: the
    /// ring in its middle. Returns its height.
    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let left = (x + (width - RING) / 2.0).round();
        self.view
            .setFrame(NSRect::new(NSPoint::new(left, y), NSSize::new(RING, RING)));
        RING
    }
}

#[cfg(test)]
mod tests {
    use objc2::{ClassType, sel};

    use super::*;

    #[test]
    fn the_class_registers_with_its_overrides() {
        let class = CupView::class();
        assert_eq!(class.name().to_str(), Ok("WibbleCupView"));
        assert!(
            class
                .instance_method(sel!(viewDidChangeEffectiveAppearance))
                .is_some()
        );
    }

    #[test]
    fn the_cup_fits_in_the_ring_with_its_texts() {
        let below = CUP_GAP + Role::Label.style().line_height + Role::Title.style().line_height;
        assert!(CUP.height + below < RING - 2.0 * STROKE, "{below}");
    }
}
