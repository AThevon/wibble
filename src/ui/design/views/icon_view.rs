//! An icon of the set on its own, in a color of the palette; an image to
//! VoiceOver, read by its label.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSAccessibilityImageRole, NSView};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::CALayer;

use super::skin;
use crate::ui::design::icons::{self, Icon};
use crate::ui::design::palette::{self, Token};

pub struct IconViewIvars {
    icon: Cell<Icon>,
    color: Cell<Token>,
    layer: RefCell<Option<Retained<CALayer>>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleIconView"]
    #[ivars = IconViewIvars]
    pub struct IconView;

    impl IconView {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing_changed(&self) {
            self.restyle();
        }
    }
);

impl IconView {
    /// `icon` drawn `size` points square in `color`.
    pub fn new(mtm: MainThreadMarker, icon: Icon, size: f64, color: Token) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(IconViewIvars {
            icon: Cell::new(icon),
            color: Cell::new(color),
            layer: RefCell::new(None),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(size, size));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        view.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        view.setAccessibilityRole(Some(unsafe { NSAccessibilityImageRole }));
        view.setAccessibilityLabel(Some(&NSString::from_str(icon.label())));
        palette::watch(&*view, Self::restyle);
        view.restyle();
        view
    }

    pub fn set_color(&self, color: Token) {
        self.ivars().color.set(color);
        self.restyle();
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let rgb = palette::for_view(self).rgb(ivars.color.get());
        let size = self.bounds().size.width.min(self.bounds().size.height);
        skin::quietly(|| {
            if let Some(old) = ivars.layer.take() {
                old.removeFromSuperlayer();
            }
            let layer = ivars.icon.get().layer(size, rgb);
            layer.setFrame(CGRect::new(CGPoint::ZERO, CGSize::new(size, size)));
            if let Some(host) = self.layer() {
                host.addSublayer(&layer);
            }
            skin::set_scale(&layer, skin::backing_scale(self));
            icons::recolor(&layer, rgb);
            ivars.layer.replace(Some(layer));
        });
    }
}
