//! The bubble of a row of Wibble › Reactions and calm (docs/design.md,
//! "The window's touches"): as the pointer comes over the row, the little
//! bubble of what its switch makes Wibble do (`module::Bubble`: "…", "!",
//! "z", "o", a note) comes up over the switch, holds, and goes, once
//! (1.2 s). The bubble is the creature's (`design::thought`): a small
//! pebble with its tail, in `paper` as the "…" over its head, on its crisp
//! `cast` shadow, its mark in `ink`.
//!
//! [`BubbleRow`] lies over the whole row and only listens to the pointer:
//! clicks go through it. Nothing plays with Reduce Motion, or while one
//! plays.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSEvent, NSView};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use objc2_quartz_core::{CACurrentMediaTime, CALayer, CAShapeLayer, CATransaction};

use super::touches::{self, BUBBLE};
use crate::module::Bubble;
use crate::ui::design::icons::Icon;
use crate::ui::design::keyframes;
use crate::ui::design::palette::{self, Token};
use crate::ui::design::thought;
use crate::ui::design::typography::Role;
use crate::ui::design::views::skin::{self, Line};

/// The bubble's body, its shadow's drop, its icon.
pub const BODY: CGSize = CGSize::new(28.0, 22.0);
const DROP: f64 = 2.0;
const ICON: f64 = 14.0;

/// What a bubble says: its mark in words, or an icon.
fn mark(bubble: Bubble) -> Result<&'static str, Icon> {
    match bubble {
        Bubble::Hush => Ok("…"),
        Bubble::Look => Ok("!"),
        Bubble::Doze => Ok("z"),
        Bubble::Yawn => Ok("o"),
        Bubble::Dance => Err(Icon::Music),
    }
}

pub struct BubbleIvars {
    bubble: Bubble,
    /// Where the tail's tip is in the view (y up).
    tip: Cell<CGPoint>,
    /// What rises and fades, and in it the shadow, the paper, the mark.
    group: Retained<CALayer>,
    cast: Retained<CAShapeLayer>,
    paper: Retained<CAShapeLayer>,
    text: RefCell<Line>,
    icon: RefCell<Option<Retained<CALayer>>>,
    /// When the last one started, not to start another over it.
    started: Cell<f64>,
}

define_class!(
    /// A row's bubble, and the pointer's coming over the row.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleReactionBubble"]
    #[ivars = BubbleIvars]
    pub struct BubbleRow;

    impl BubbleRow {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }

        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, _point: NSPoint) -> Option<Retained<NSView>> {
            // Clicks go to the row under it.
            None
        }

        #[unsafe(method(mouseEntered:))]
        fn mouse_entered(&self, _event: &NSEvent) {
            self.play();
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing_changed(&self) {
            if let Some(layer) = self.layer() {
                skin::set_scale(&layer, skin::backing_scale(self));
            }
        }
    }
);

impl BubbleRow {
    pub fn new(mtm: MainThreadMarker, bubble: Bubble) -> Retained<Self> {
        let root = CALayer::new();
        let this = Self::alloc(mtm).set_ivars(BubbleIvars {
            bubble,
            tip: Cell::new(CGPoint::ZERO),
            group: CALayer::new(),
            cast: CAShapeLayer::new(),
            paper: CAShapeLayer::new(),
            text: RefCell::new(Line::new(Role::BodyStrong.style())),
            icon: RefCell::new(None),
            started: Cell::new(f64::NEG_INFINITY),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setLayer(Some(&root));
        view.setWantsLayer(true);
        let ivars = view.ivars();
        ivars.group.addSublayer(&ivars.cast);
        ivars.group.addSublayer(&ivars.paper);
        ivars.group.addSublayer(&ivars.text.borrow().layer);
        root.addSublayer(&ivars.group);
        // It grows out of its tail.
        ivars.group.setAnchorPoint(CGPoint::new(0.5, 0.0));
        ivars.group.setOpacity(0.0);
        view.setAccessibilityElement(false);
        skin::track_pointer(&view, false);
        palette::watch(&*view, Self::restyle);
        view.restyle();
        view
    }

    /// Covers the row `size` big, the bubble's tail at `tip` (y up).
    pub fn place(&self, frame: NSRect, tip: CGPoint) {
        self.setFrame(frame);
        self.ivars().tip.set(tip);
        self.lay_out();
    }

    /// Plays it once, unless one plays or motion is reduced.
    pub fn play(&self) {
        let ivars = self.ivars();
        let now = CACurrentMediaTime();
        if touches::still() || now - ivars.started.get() < BUBBLE {
            return;
        }
        ivars.started.set(now);
        let alpha = keyframes::sample(BUBBLE, |t| touches::bubble(t).0);
        let scale = keyframes::sample(BUBBLE, |t| touches::bubble(t).1);
        let rise = keyframes::sample(BUBBLE, |t| touches::bubble(t).2);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        keyframes::play_numbers(&ivars.group, "opacity", &alpha, BUBBLE);
        keyframes::play_numbers(&ivars.group, "transform.scale", &scale, BUBBLE);
        keyframes::play_numbers(&ivars.group, "transform.translation.y", &rise, BUBBLE);
        CATransaction::commit();
    }

    /// For snapshots: `t` seconds into one.
    pub fn pose(&self, t: f64) {
        let (alpha, scale, rise) = touches::bubble(t);
        let group = &self.ivars().group;
        skin::quietly(|| {
            crate::ui::design::spring::set(group, "opacity", alpha);
            touches::set_scale(group, scale);
            crate::ui::design::spring::set(group, "transform.translation.y", rise);
        });
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        skin::quietly(|| {
            ivars.paper.setFillColor(Some(&palette.cg(Token::Paper)));
            // In dark, `paper` is close to the card under it: a fine rim
            // draws the bubble's shape, not only its mark.
            let dark = palette.mode == crate::ui::design::palette::Mode::Dark;
            ivars
                .paper
                .setStrokeColor(dark.then(|| palette.cg(Token::Rim)).as_deref());
            ivars.paper.setLineWidth(1.0);
            ivars.cast.setFillColor(Some(&palette.cg(Token::Cast)));
            match mark(ivars.bubble) {
                Ok(text) => ivars.text.borrow_mut().set(text, &palette, Token::Ink),
                Err(icon) => {
                    if let Some(old) = ivars.icon.take() {
                        old.removeFromSuperlayer();
                    }
                    let layer = icon.layer(ICON, palette.rgb(Token::Ink));
                    ivars.group.addSublayer(&layer);
                    ivars.icon.replace(Some(layer));
                }
            }
        });
        self.lay_out();
    }

    fn lay_out(&self) {
        let ivars = self.ivars();
        let tip = ivars.tip.get();
        let height = BODY.height + thought::TAIL;
        let local_tip = CGPoint::new(BODY.width / 2.0, 0.0);
        let body = CGRect::new(CGPoint::new(0.0, thought::TAIL), BODY);
        let outline = thought::outline(body, thought::radii(), local_tip);
        skin::quietly(|| {
            ivars
                .group
                .setBounds(CGRect::new(CGPoint::ZERO, CGSize::new(BODY.width, height)));
            ivars.group.setPosition(tip);
            ivars.paper.setPath(Some(&outline));
            ivars.cast.setPath(Some(&outline));
            ivars.cast.setFrame(CGRect::new(
                CGPoint::new(0.0, -DROP),
                CGSize::new(BODY.width, height),
            ));
            let mid = CGPoint::new(BODY.width / 2.0, thought::TAIL + BODY.height / 2.0);
            let text = ivars.text.borrow();
            if !text.layer.isHidden() {
                text.place(mid.x - text.size.width / 2.0, mid.y);
            }
            if let Some(icon) = ivars.icon.borrow().as_ref() {
                icon.setPosition(mid);
            }
        });
        if let Some(layer) = self.layer() {
            skin::set_scale(&layer, skin::backing_scale(self));
        }
    }
}
