//! The portrait at the top of Wibble › Looks (docs/design.md, "The
//! window's touches"): the chosen kind's still, as the chooser draws it
//! (`ui::portraits`), standing on a `paper` pebble beside the kinds. It
//! breathes (1 to 1.02 over 4 s, from its feet) and squashes once, as a
//! blink, when the theme or the kind changes. Still with Reduce Motion.
//!
//! [`KindsView`] holds it and the kinds' stacked options: side by side,
//! or the portrait over them on a narrow page.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSView};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use objc2_quartz_core::CALayer;

use super::touches::{self, Looping};
use crate::ui::design::elevation::Elevation;
use crate::ui::design::palette::{self, Token};
use crate::ui::design::pebble::{PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::views::skin::{self, Skin};
use crate::ui::pocket_editor::options::OptionList;
use crate::ui::top_down::TopDownView;

/// The stage, and the figure on it (as wide as it may get, its feet this
/// far over the stage's floor).
pub const STAGE: (f64, f64) = (120.0, 148.0);
const FIGURE: f64 = 96.0;
const FLOOR: f64 = space::M;
/// Between the stage and the kinds beside it, or over them.
const GAP: f64 = space::L;
/// From this wide, the stage goes beside the kinds.
const BESIDE_FROM: f64 = 340.0;

/// Shows `kind`'s portrait in `layer` (scaled to fit it, its feet on its
/// bottom edge); false while it is not drawn yet.
pub fn show_portrait(layer: &CALayer, kind: &str) -> bool {
    let Some(image) = crate::ui::portraits::get(kind) else {
        // SAFETY: no contents is a valid value.
        unsafe { layer.setContents(None) };
        return false;
    };
    let image: &objc2_core_graphics::CGImage = &image;
    // SAFETY: a CGImage is a valid layer contents.
    unsafe {
        layer.setContents(Some(
            &*(image as *const objc2_core_graphics::CGImage).cast::<AnyObject>(),
        ));
    }
    // SAFETY: a constant Core Animation exports.
    layer.setContentsGravity(unsafe { objc2_quartz_core::kCAGravityResizeAspect });
    true
}

pub struct StageIvars {
    kind: RefCell<&'static str>,
    theme: Cell<Option<&'static str>>,
    skin: RefCell<Option<Skin>>,
    /// What blinks, and in it what breathes.
    hop: Retained<CALayer>,
    figure: Retained<CALayer>,
    breath: RefCell<Option<Looping>>,
}

define_class!(
    /// The kind's portrait on its pebble.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleKindStage"]
    #[ivars = StageIvars]
    pub struct KindStage;

    impl KindStage {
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
            if let Some(skin) = self.ivars().skin.borrow().as_ref() {
                skin::set_scale(&skin.root, skin::backing_scale(self));
            }
        }

        #[unsafe(method(viewDidMoveToWindow))]
        fn moved_to_window(&self) {
            // Breathing only while it is in a window: none off the page.
            let ivars = self.ivars();
            if self.window().is_some() {
                if ivars.breath.borrow().is_none() {
                    let looping = touches::keep_breathing(self.mtm(), &ivars.figure);
                    ivars.breath.replace(Some(looping));
                }
            } else if let Some(looping) = ivars.breath.take() {
                looping.stop();
            }
        }
    }
);

impl KindStage {
    pub fn new(mtm: MainThreadMarker, kind: &'static str) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(StageIvars {
            kind: RefCell::new(kind),
            theme: Cell::new(None),
            skin: RefCell::new(None),
            hop: CALayer::new(),
            figure: CALayer::new(),
            breath: RefCell::new(None),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(STAGE.0, STAGE.1));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        let skin = Skin::new(&view);
        let ivars = view.ivars();
        // Both grow from the feet.
        ivars.hop.setAnchorPoint(CGPoint::new(0.5, 0.0));
        ivars.figure.setAnchorPoint(CGPoint::new(0.5, 0.0));
        ivars.hop.addSublayer(&ivars.figure);
        skin.body.addSublayer(&ivars.hop);
        ivars.skin.replace(Some(skin));
        view.setAccessibilityElement(false);
        palette::watch(&*view, Self::restyle);
        show_portrait(&ivars.figure, kind);
        view.lay_out();
        view
    }

    /// The kind whose portrait it shows.
    pub fn kind(&self) -> &'static str {
        *self.ivars().kind.borrow()
    }

    /// Shows `kind`: its portrait, with a blink when it changed.
    pub fn set_kind(&self, kind: &'static str) {
        let ivars = self.ivars();
        let changed = *ivars.kind.borrow() != kind;
        ivars.kind.replace(kind);
        let shown = skin::quietly(|| show_portrait(&ivars.figure, kind));
        if changed && shown {
            touches::blink_once(&ivars.hop);
        }
    }

    /// For snapshots: the breath `t` seconds in, and the blink `blink`
    /// seconds into one (none when `None`).
    pub fn pose(&self, t: f64, blink: Option<f64>) {
        let ivars = self.ivars();
        // Its loop off, or it is what a snapshot draws.
        if let Some(looping) = ivars.breath.take() {
            looping.stop();
        }
        let (x, y) = blink.map_or((1.0, 1.0), touches::blink);
        let scale = touches::breath(t);
        skin::quietly(|| {
            touches::set_scale(&ivars.figure, scale);
            crate::ui::design::spring::set(&ivars.hop, "transform.scale.x", x);
            crate::ui::design::spring::set(&ivars.hop, "transform.scale.y", y);
        });
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            skin.paint(
                &palette,
                Token::Paper,
                Elevation::Raised.shadow(palette.mode),
                None,
            );
        }
        // A new theme: the portrait blinks, as the wibble takes it on.
        let theme = palette.theme_name();
        if ivars
            .theme
            .replace(Some(theme))
            .is_some_and(|was| was != theme)
        {
            touches::blink_once(&ivars.hop);
        }
        // Drawn since: shown now.
        let kind = *ivars.kind.borrow();
        if !skin::quietly(|| show_portrait(&ivars.figure, kind)) {
            crate::ui::portraits::request_ids([kind]);
        }
    }

    fn lay_out(&self) {
        let ivars = self.ivars();
        let bounds = self.bounds();
        let palette = palette::for_view(self);
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            skin.shape(
                bounds,
                bounds,
                Radii::of(PebbleSize::L, Variant::C),
                Elevation::Raised.shadow(palette.mode),
                None,
            );
        }
        let side = FIGURE.min(bounds.size.width - 2.0 * space::M).max(1.0);
        skin::quietly(|| {
            let feet = CGPoint::new(bounds.size.width / 2.0, FLOOR);
            ivars
                .hop
                .setBounds(CGRect::new(CGPoint::ZERO, CGSize::new(side, side)));
            ivars.hop.setPosition(feet);
            ivars
                .figure
                .setBounds(CGRect::new(CGPoint::ZERO, CGSize::new(side, side)));
            ivars.figure.setPosition(CGPoint::new(side / 2.0, 0.0));
        });
        self.restyle();
    }
}

/// The kinds of wibble as the Looks page has them: the portrait of the one
/// chosen, and the kinds stacked one per line.
pub struct KindsView {
    pub view: Retained<TopDownView>,
    pub stage: Retained<KindStage>,
    pub list: RefCell<OptionList>,
}

impl KindsView {
    pub fn new(mtm: MainThreadMarker, list: OptionList, kind: &'static str) -> KindsView {
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        let view = TopDownView::new(mtm, frame);
        let stage = KindStage::new(mtm, kind);
        view.addSubview(&stage);
        view.addSubview(&list.view);
        KindsView {
            view,
            stage,
            list: RefCell::new(list),
        }
    }

    /// Lays them out `width` wide: the stage beside the kinds, or over
    /// them on a narrow page; returns the height, which it takes.
    pub fn fit(&self, width: f64) -> f64 {
        let list = self.list.borrow();
        let height = if width >= BESIDE_FROM {
            let left = STAGE.0 + GAP;
            let listed = list.fit((width - left).max(1.0));
            list.view.setFrameOrigin(NSPoint::new(left, 0.0));
            self.stage.setFrame(NSRect::new(
                NSPoint::new(0.0, 0.0),
                NSSize::new(STAGE.0, STAGE.1),
            ));
            listed.max(STAGE.1)
        } else {
            self.stage.setFrame(NSRect::new(
                NSPoint::new(0.0, 0.0),
                NSSize::new(STAGE.0, STAGE.1),
            ));
            let listed = list.fit(width);
            list.view.setFrameOrigin(NSPoint::new(0.0, STAGE.1 + GAP));
            STAGE.1 + GAP + listed
        };
        self.view.setFrameSize(NSSize::new(width, height));
        height
    }
}
