//! The little scene on Privacy › Screenshots (docs/design.md, "The
//! window's touches"): two screens side by side, "Your screen" and "What
//! others see", each a `paper` pebble on its `cast` line with a strip of
//! menu bar, a window in `paper2` with its `hint` lines, and the wibble at its
//! bottom right (its kind's portrait). Hidden from captures, the wibble is
//! gone from the others' screen, a dashed `ink2` outline in its place;
//! when the switch turns it fades out (or back) once, over 0.45 s, and
//! nothing moves after. With Reduce Motion it is simply so.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSView};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSNumber, NSPoint, NSRect, NSSize};
use objc2_quartz_core::{CALayer, CAShapeLayer, CATransaction};

use super::portrait::show_portrait;
use super::touches::{self, VANISH};
use crate::module::Scene;
use crate::ui::design::keyframes;
use crate::ui::design::palette::{self, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::skin::{self, Line};

/// The screens' height, the gap between them, under their captions.
const SCREEN: f64 = 112.0;
const GAP: f64 = space::M;
const CAPTION_GAP: f64 = space::XS;
/// The screen's line, its menu bar, the window in it, the wibble.
const EDGE: f64 = 2.0;
const BAR: f64 = 8.0;
const WIBBLE: f64 = 44.0;

/// One screen's layers.
struct Screen {
    frame: Retained<CAShapeLayer>,
    bar: Retained<CAShapeLayer>,
    window: Retained<CAShapeLayer>,
    lines: Retained<CAShapeLayer>,
    ghost: Retained<CAShapeLayer>,
    wibble: Retained<CALayer>,
    caption: RefCell<Line>,
}

impl Screen {
    fn new(root: &CALayer) -> Screen {
        let screen = Screen {
            frame: CAShapeLayer::new(),
            bar: CAShapeLayer::new(),
            window: CAShapeLayer::new(),
            lines: CAShapeLayer::new(),
            ghost: CAShapeLayer::new(),
            wibble: CALayer::new(),
            caption: RefCell::new(Line::new(Role::Small.style().weight(600.0))),
        };
        for layer in [
            &screen.frame,
            &screen.bar,
            &screen.window,
            &screen.lines,
            &screen.ghost,
        ] {
            root.addSublayer(layer);
        }
        root.addSublayer(&screen.wibble);
        root.addSublayer(&screen.caption.borrow().layer);
        // It shrinks into its feet as it goes.
        screen.wibble.setAnchorPoint(CGPoint::new(0.5, 0.0));
        let dash = NSArray::from_retained_slice(&[NSNumber::new_f64(4.0), NSNumber::new_f64(3.0)]);
        screen.ghost.setLineDashPattern(Some(&dash));
        screen.ghost.setLineWidth(1.5);
        screen
    }

    /// Lays it out in `rect` (y up), its caption over it.
    fn place(&self, rect: CGRect) {
        let radii = Radii::of(PebbleSize::M, Variant::B);
        let inner = CGRect::new(
            CGPoint::new(rect.origin.x + EDGE, rect.origin.y + EDGE),
            CGSize::new(rect.size.width - 2.0 * EDGE, rect.size.height - 2.0 * EDGE),
        );
        self.frame.setPath(Some(&pebble::path(rect, radii)));
        self.frame.setLineWidth(EDGE);
        let top = inner.origin.y + inner.size.height;
        let bar = CGRect::new(
            CGPoint::new(inner.origin.x + 6.0, top - BAR - 4.0),
            CGSize::new(inner.size.width - 12.0, BAR / 2.0),
        );
        self.bar
            .setPath(Some(&pebble::path(bar, Radii::uniform(BAR / 4.0))));
        let window = CGRect::new(
            CGPoint::new(inner.origin.x + space::M, inner.origin.y + space::L),
            CGSize::new(
                (inner.size.width * 0.58).round(),
                inner.size.height - space::L - BAR - space::M,
            ),
        );
        self.window.setPath(Some(&pebble::path(
            window,
            Radii::of(PebbleSize::S, Variant::A),
        )));
        // Three lines of text in the window.
        let path = objc2_core_graphics::CGMutablePath::new();
        for i in 0..3 {
            let width = window.size.width * if i == 2 { 0.4 } else { 0.62 };
            let line = CGRect::new(
                CGPoint::new(
                    window.origin.x + space::S,
                    window.origin.y + window.size.height - space::M - 3.0 - f64::from(i) * 10.0,
                ),
                CGSize::new(width, 4.0),
            );
            pebble::add_segments(&path, &pebble::outline(line, Radii::uniform(2.0)));
        }
        self.lines.setPath(Some(&path));
        let feet = CGPoint::new(
            inner.origin.x + inner.size.width - space::S - WIBBLE / 2.0,
            inner.origin.y + space::XS,
        );
        self.wibble
            .setBounds(CGRect::new(CGPoint::ZERO, CGSize::new(WIBBLE, WIBBLE)));
        self.wibble.setPosition(feet);
        let ghost = CGRect::new(
            CGPoint::new(feet.x - WIBBLE * 0.4, feet.y + 2.0),
            CGSize::new(WIBBLE * 0.8, WIBBLE * 0.8),
        );
        self.ghost.setPath(Some(&pebble::path(
            ghost,
            Radii::of(PebbleSize::S, Variant::C),
        )));
        let mut caption = self.caption.borrow_mut();
        caption.limit(rect.size.width);
        let line = Role::Small.style().line_height;
        caption.place(rect.origin.x, top + EDGE + CAPTION_GAP + line / 2.0);
    }

    fn paint(&self, palette: &palette::Palette, caption: &str) {
        self.frame.setFillColor(Some(&palette.cg(Token::Paper)));
        self.frame.setStrokeColor(Some(&palette.cg(Token::Cast)));
        self.bar.setFillColor(Some(&palette.cg(Token::Paper2)));
        self.window.setFillColor(Some(&palette.cg(Token::Paper2)));
        self.lines.setFillColor(Some(&palette.cg(Token::Hint)));
        self.ghost.setFillColor(None);
        self.ghost.setStrokeColor(Some(&palette.cg(Token::Ink2)));
        self.caption.borrow_mut().set(caption, palette, Token::Ink2);
    }

    /// The wibble shown (`1`) or gone (`0`), and its scale.
    fn show(&self, shown: f64, scale: f64) {
        crate::ui::design::spring::set(&self.wibble, "opacity", shown);
        touches::set_scale(&self.wibble, scale);
        crate::ui::design::spring::set(&self.ghost, "opacity", 1.0 - shown);
    }
}

pub struct SceneIvars {
    scene: Cell<Scene>,
    captions: RefCell<(String, String)>,
    yours: Screen,
    others: Screen,
}

define_class!(
    /// The shared screen.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleSharedScene"]
    #[ivars = SceneIvars]
    pub struct SceneView;

    impl SceneView {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }

        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, size: NSSize) {
            // SAFETY: forwards the size to NSView.
            unsafe { msg_send![super(self), setFrameSize: size] }
            self.lay_out();
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing_changed(&self) {
            if let Some(layer) = self.layer() {
                skin::set_scale(&layer, skin::backing_scale(self));
            }
        }
    }
);

impl SceneView {
    /// The scene `scene`, its screens captioned `yours` and `others`.
    pub fn new(mtm: MainThreadMarker, scene: Scene, yours: &str, others: &str) -> Retained<Self> {
        let root = CALayer::new();
        let this = Self::alloc(mtm).set_ivars(SceneIvars {
            scene: Cell::new(scene),
            captions: RefCell::new((yours.to_string(), others.to_string())),
            yours: Screen::new(&root),
            others: Screen::new(&root),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, Self::height()));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setLayer(Some(&root));
        view.setWantsLayer(true);
        // What it shows, the switch under it says.
        view.setAccessibilityElement(false);
        palette::watch(&*view, Self::restyle);
        view.restyle();
        view.rest();
        view
    }

    /// Its height: the captions and the screens.
    pub fn height() -> f64 {
        Role::Small.style().line_height + CAPTION_GAP + SCREEN
    }

    /// Shows `scene`: when the wibble was hidden or shown since, it fades
    /// out of the others' screen, or back, once.
    pub fn set_scene(&self, scene: Scene) {
        let was = self.ivars().scene.replace(scene);
        let (
            Scene::SharedScreen { kind, hidden },
            Scene::SharedScreen {
                kind: old,
                hidden: before,
            },
        ) = (scene, was);
        if kind != old {
            self.restyle();
        }
        if hidden == before {
            return;
        }
        if touches::still() || self.window().is_none() {
            self.rest();
            return;
        }
        let others = &self.ivars().others;
        let alpha = keyframes::sample(VANISH, |t| touches::vanish(hidden, t).0);
        let scale = keyframes::sample(VANISH, |t| touches::vanish(hidden, t).1);
        let ghost: Vec<f64> = alpha.iter().map(|a| 1.0 - a).collect();
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        keyframes::play_numbers(&others.wibble, "opacity", &alpha, VANISH);
        keyframes::play_numbers(&others.wibble, "transform.scale", &scale, VANISH);
        keyframes::play_numbers(&others.ghost, "opacity", &ghost, VANISH);
        CATransaction::commit();
    }

    /// For snapshots: `t` seconds into the last change.
    pub fn pose(&self, t: f64) {
        let Scene::SharedScreen { hidden, .. } = self.ivars().scene.get();
        let (shown, scale) = touches::vanish(hidden, t);
        skin::quietly(|| self.ivars().others.show(shown, scale));
    }

    /// As it stands, still.
    fn rest(&self) {
        let Scene::SharedScreen { hidden, .. } = self.ivars().scene.get();
        let ivars = self.ivars();
        skin::quietly(|| {
            ivars.yours.show(1.0, 1.0);
            if hidden {
                ivars.others.show(0.0, touches::VANISH_SCALE);
            } else {
                ivars.others.show(1.0, 1.0);
            }
        });
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        let Scene::SharedScreen { kind, .. } = ivars.scene.get();
        let captions = ivars.captions.borrow();
        skin::quietly(|| {
            ivars.yours.paint(&palette, &captions.0);
            ivars.others.paint(&palette, &captions.1);
            for screen in [&ivars.yours, &ivars.others] {
                if !show_portrait(&screen.wibble, kind) {
                    crate::ui::portraits::request_ids([kind]);
                }
            }
        });
        drop(captions);
        self.lay_out();
    }

    fn lay_out(&self) {
        let ivars = self.ivars();
        let width = self.bounds().size.width;
        let each = ((width - GAP) / 2.0).floor().max(1.0);
        skin::quietly(|| {
            ivars
                .yours
                .place(CGRect::new(CGPoint::ZERO, CGSize::new(each, SCREEN)));
            ivars.others.place(CGRect::new(
                CGPoint::new(each + GAP, 0.0),
                CGSize::new(each, SCREEN),
            ));
        });
        if let Some(layer) = self.layer() {
            skin::set_scale(&layer, skin::backing_scale(self));
        }
    }
}
