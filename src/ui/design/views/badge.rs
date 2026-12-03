//! A counter: a `loop` capsule with the number in `loopink`
//! (docs/design.md). [`BadgeLayers`] draws one inside another
//! view; [`CounterBadge`] is one on its own.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSAccessibilityStaticTextRole, NSView};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CALayer, CAShapeLayer};

use super::skin::{self, Line};
use crate::ui::design::palette::{self, Palette, Token};
use crate::ui::design::pebble::{self, Radii};
use crate::ui::design::typography::Role;

/// The capsule's height and the space beside its number.
const HEIGHT: f64 = 17.0;
const PADDING: f64 = 6.0;
/// Past this, the count reads "99+".
const MOST: u32 = 99;

/// What the badge reads for `count`.
pub fn text(count: u32) -> String {
    if count > MOST {
        format!("{MOST}+")
    } else {
        count.to_string()
    }
}

pub struct BadgeLayers {
    pub root: Retained<CALayer>,
    capsule: Retained<CAShapeLayer>,
    line: RefCell<Line>,
    count: Cell<u32>,
}

impl BadgeLayers {
    pub fn new(count: u32) -> BadgeLayers {
        let root = CALayer::new();
        let capsule = CAShapeLayer::new();
        let line = Line::new(Role::Figure.style());
        root.addSublayer(&capsule);
        root.addSublayer(&line.layer);
        BadgeLayers {
            root,
            capsule,
            line: RefCell::new(line),
            count: Cell::new(count),
        }
    }

    pub fn set_count(&self, count: u32, palette: &Palette) {
        self.count.set(count);
        self.paint(palette);
    }

    pub fn width(&self) -> f64 {
        (self.line.borrow().size.width + 2.0 * PADDING).max(HEIGHT)
    }

    pub fn height(&self) -> f64 {
        HEIGHT
    }

    pub fn paint(&self, palette: &Palette) {
        skin::quietly(|| self.capsule.setFillColor(Some(&palette.cg(Token::Loop))));
        self.line
            .borrow_mut()
            .set(&text(self.count.get()), palette, Token::LoopInk);
    }

    /// Places the capsule with its left edge at `x`, centered on `mid_y`.
    pub fn place(&self, x: f64, mid_y: f64) {
        let size = CGSize::new(self.width(), HEIGHT);
        let local = CGRect::new(CGPoint::ZERO, size);
        skin::quietly(|| {
            self.root.setFrame(CGRect::new(
                CGPoint::new(x.round(), (mid_y - HEIGHT / 2.0).round()),
                size,
            ));
            self.capsule
                .setPath(Some(&pebble::path(local, Radii::uniform(HEIGHT / 2.0))));
        });
        let line = self.line.borrow();
        line.place((size.width - line.size.width) / 2.0, HEIGHT / 2.0);
    }

    pub fn remove(&self) {
        self.root.removeFromSuperlayer();
    }
}

pub struct CounterBadgeIvars {
    layers: BadgeLayers,
}

define_class!(
    /// A counter on its own, e.g. beside a nav entry.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleCounterBadge"]
    #[ivars = CounterBadgeIvars]
    pub struct CounterBadge;

    impl CounterBadge {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing_changed(&self) {
            skin::set_scale(&self.ivars().layers.root, skin::backing_scale(self));
        }

        #[unsafe(method_id(accessibilityLabel))]
        fn accessibility_label(&self) -> Option<Retained<NSString>> {
            let count = self.ivars().layers.count.get();
            Some(NSString::from_str(&format!("{count} new")))
        }
    }
);

impl CounterBadge {
    pub fn new(mtm: MainThreadMarker, count: u32) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(CounterBadgeIvars {
            layers: BadgeLayers::new(count),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(HEIGHT, HEIGHT));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let badge: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        badge.setWantsLayer(true);
        badge.setClipsToBounds(false);
        if let Some(layer) = badge.layer() {
            layer.addSublayer(&badge.ivars().layers.root);
        }
        badge.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        badge.setAccessibilityRole(Some(unsafe { NSAccessibilityStaticTextRole }));
        palette::watch(&*badge, Self::restyle);
        badge.restyle();
        badge
    }

    pub fn set_count(&self, count: u32) {
        self.ivars().layers.count.set(count);
        self.restyle();
    }

    fn restyle(&self) {
        let layers = &self.ivars().layers;
        layers.paint(&palette::for_view(self));
        self.setFrameSize(NSSize::new(layers.width(), HEIGHT));
        layers.place(0.0, HEIGHT / 2.0);
        skin::set_scale(&layers.root, skin::backing_scale(self));
    }
}
