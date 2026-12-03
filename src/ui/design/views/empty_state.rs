//! What a page shows when it has nothing to show (docs/design.md): one icon of the set, one line saying why and what will come
//! here, and at most one action, all centered. No illustration, no
//! second paragraph.

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityGroupRole, NSTextAlignment, NSTextField, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::button::{ButtonContent, ButtonKind, PebbleButton};
use super::icon_view::IconView;
use super::skin::Surface;
use crate::ui::design::icons::Icon;
use crate::ui::design::palette::{self, Token};
use crate::ui::design::space;
use crate::ui::design::typography::Role;

/// Between the icon, the line and the action.
const GAP: f64 = space::M;

pub struct EmptyStateIvars {
    text: RefCell<String>,
    icon: Retained<IconView>,
    line: Retained<NSTextField>,
    action: RefCell<Option<Retained<PebbleButton>>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleEmptyState"]
    #[ivars = EmptyStateIvars]
    pub struct EmptyState;

    impl EmptyState {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }
    }
);

impl EmptyState {
    /// `icon` over `text`; lay it out with [`fit`](Self::fit).
    pub fn new(mtm: MainThreadMarker, icon: Icon, text: &str) -> Retained<Self> {
        let icon = IconView::new(mtm, icon, space::ICON_L, Token::Ink2);
        // The line says it all; the icon is decoration.
        icon.setAccessibilityElement(false);
        let line = NSTextField::wrappingLabelWithString(&NSString::from_str(""), mtm);
        line.setSelectable(false);
        line.setAlignment(NSTextAlignment::Center);
        let this = Self::alloc(mtm).set_ivars(EmptyStateIvars {
            text: RefCell::new(text.to_string()),
            icon,
            line,
            action: RefCell::new(None),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.addSubview(&view.ivars().icon);
        view.addSubview(&view.ivars().line);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        view.setAccessibilityRole(Some(unsafe { NSAccessibilityGroupRole }));
        palette::watch(&*view, Self::restyle);
        view.restyle();
        view
    }

    /// Adds the one action under the line: a secondary button `label`
    /// running `run` (it should only send to a feature's mailbox).
    pub fn set_action(&self, label: &str, run: impl Fn() + 'static) {
        let button = PebbleButton::new(
            self.mtm(),
            ButtonKind::Secondary,
            ButtonContent {
                label: label.to_string(),
                ..ButtonContent::default()
            },
        );
        button.set_action(run);
        if let Some(old) = self.ivars().action.replace(Some(button.clone())) {
            old.removeFromSuperview();
        }
        self.addSubview(&button);
    }

    /// The paper it sits on, for its action (see [`Surface`]).
    pub fn set_surface(&self, surface: Surface) {
        if let Some(button) = self.ivars().action.borrow().as_ref() {
            button.set_surface(surface);
        }
    }

    pub fn set_text(&self, text: &str) {
        self.ivars().text.replace(text.to_string());
        self.restyle();
        self.fit(self.frame().size.width);
    }

    /// Lays it out centered, `width` wide (its line at most
    /// `space::EMPTY_WIDTH`); returns its height, which it takes. Center
    /// it vertically in the page.
    pub fn fit(&self, width: f64) -> f64 {
        let ivars = self.ivars();
        let icon = space::ICON_L;
        ivars.icon.setFrame(NSRect::new(
            NSPoint::new(((width - icon) / 2.0).round(), 0.0),
            NSSize::new(icon, icon),
        ));
        let room = width.min(space::EMPTY_WIDTH);
        ivars.line.setPreferredMaxLayoutWidth(room);
        let line = ivars.line.fittingSize();
        let line_width = line.width.min(room).ceil();
        let mut y = icon + GAP;
        ivars.line.setFrame(NSRect::new(
            NSPoint::new(((width - line_width) / 2.0).round(), y),
            NSSize::new(line_width, line.height),
        ));
        y += line.height;
        if let Some(button) = ivars.action.borrow().as_ref() {
            y += GAP;
            let size = NSSize::new(button.fitting_width(), ButtonKind::Secondary.view_height());
            button.setFrame(NSRect::new(
                NSPoint::new(((width - size.width) / 2.0).round(), y),
                size,
            ));
            y += size.height;
        }
        self.setFrameSize(NSSize::new(width, y));
        y
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        let style = Role::Body.style();
        ivars.line.setAttributedStringValue(
            &style.centered(&ivars.text.borrow(), &palette.ns(Token::Ink2)),
        );
        ivars.line.setAlignment(NSTextAlignment::Center);
        self.setAccessibilityLabel(Some(&NSString::from_str(&ivars.text.borrow())));
    }
}
