//! A section's label over what it names (docs/design.md): Martian
//! Mono in capitals, `ink2`, e.g. "TODAY", "WHAT IT PICKS UP". Text to
//! VoiceOver, read as typed rather than spelled out in capitals.

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSAccessibilityStaticTextRole, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::skin::{self, Line};
use crate::ui::design::palette::{self, Token};
use crate::ui::design::typography::Role;

pub struct SectionLabelIvars {
    text: RefCell<String>,
    color: std::cell::Cell<Token>,
    line: RefCell<Line>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleSectionLabel"]
    #[ivars = SectionLabelIvars]
    pub struct SectionLabel;

    impl SectionLabel {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing_changed(&self) {
            self.restyle();
        }

        #[unsafe(method_id(accessibilityLabel))]
        fn accessibility_label(&self) -> Option<Retained<NSString>> {
            Some(NSString::from_str(&self.ivars().text.borrow()))
        }
    }
);

impl SectionLabel {
    /// `text` as a section label, sized to it, at the origin.
    pub fn new(mtm: MainThreadMarker, text: &str) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(SectionLabelIvars {
            text: RefCell::new(text.to_string()),
            color: std::cell::Cell::new(Token::Ink2),
            line: RefCell::new(Line::new(Role::Label.style().uppercase())),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, Self::height()));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let label: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        label.setWantsLayer(true);
        if let Some(layer) = label.layer() {
            layer.addSublayer(&label.ivars().line.borrow().layer);
        }
        label.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        label.setAccessibilityRole(Some(unsafe { NSAccessibilityStaticTextRole }));
        palette::watch(&*label, Self::restyle);
        label.restyle();
        label
    }

    /// Its height: one line of the label style.
    pub fn height() -> f64 {
        Role::Label.style().line_height
    }

    pub fn set_text(&self, text: &str) {
        self.ivars().text.replace(text.to_string());
        self.restyle();
    }

    /// In another color than `ink2`, e.g. the sky's label color.
    pub fn set_color(&self, color: Token) {
        self.ivars().color.set(color);
        self.restyle();
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        let mut line = ivars.line.borrow_mut();
        line.set(&ivars.text.borrow(), &palette, ivars.color.get());
        let height = Self::height();
        self.setFrameSize(NSSize::new(line.size.width, height));
        line.place(0.0, height / 2.0);
        skin::set_scale(&line.layer, skin::backing_scale(self));
    }
}
