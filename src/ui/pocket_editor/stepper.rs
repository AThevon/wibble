//! A value with a `-` and a `+` beside it ("3 columns"), to sit at the end
//! of a settings row: the buttons dimmed at the ends of the range, the
//! value read by VoiceOver with the buttons' words.

use std::cell::RefCell;
use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::options::Shared;
use crate::ui::design::Icon;
use crate::ui::design::palette::Token;
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{Paragraph, PebbleButton, Surface};
use crate::ui::top_down::TopDownView;

/// Between a button and the value.
const GAP: f64 = space::S;

pub struct Stepper {
    pub view: Retained<TopDownView>,
    less: Retained<PebbleButton>,
    more: Retained<PebbleButton>,
    value: Retained<Paragraph>,
    /// The value's width: the widest it may say, so nothing moves.
    width: RefCell<f64>,
    action: Shared<i32>,
}

impl Stepper {
    /// `less` and `more` are the buttons' words ("Fewer columns").
    pub fn new(mtm: MainThreadMarker, less: &str, more: &str) -> Stepper {
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        let view = TopDownView::new(mtm, frame);
        let less = PebbleButton::icon_only(mtm, Icon::Minus, less);
        let more = PebbleButton::icon_only(mtm, Icon::Plus, more);
        for button in [&less, &more] {
            button.set_surface(Surface::Paper2);
            view.addSubview(button);
        }
        less.set_index(0);
        more.set_index(1);
        let value = Paragraph::new(mtm, "", Role::Body.style().weight(500.0), Token::Ink, false);
        view.addSubview(&value);
        let action: Shared<i32> = Rc::new(RefCell::new(None));
        for (button, delta) in [(&less, -1), (&more, 1)] {
            let action = action.clone();
            button.set_action(move || {
                let action = action.borrow().clone();
                if let Some(action) = action {
                    action(delta);
                }
            });
        }
        let stepper = Stepper {
            view,
            less,
            more,
            value,
            width: RefCell::new(0.0),
            action,
        };
        stepper.layout();
        stepper
    }

    /// Runs `action` with -1 or +1.
    pub fn set_action(&self, action: impl Fn(i32) + 'static) {
        self.action.replace(Some(Rc::new(action)));
    }

    /// Shows `value` (as wide as the widest of `widest`), the buttons
    /// usable as `less` and `more` say.
    pub fn set(&self, value: &str, widest: &[String], less: bool, more: bool) {
        self.value.set_text(value);
        let mut width: f64 = 0.0;
        for text in widest.iter().map(String::as_str).chain([value]) {
            self.value.set_text(text);
            width = width.max(self.value.natural_width());
        }
        self.value.set_text(value);
        self.width.replace(width);
        self.less.set_enabled(less);
        self.more.set_enabled(more);
        let spoken = NSString::from_str(value);
        let spoken: &objc2::runtime::AnyObject = &spoken;
        // SAFETY: a string is a valid accessibility value.
        unsafe { NSAccessibility::setAccessibilityValue(&**self.view, Some(spoken)) };
        self.layout();
    }

    fn layout(&self) {
        let height = self.less.frame().size.height;
        let less = self.less.frame().size.width;
        let value_w = *self.width.borrow();
        self.less.setFrameOrigin(NSPoint::new(0.0, 0.0));
        let text_h = self.value.fit(value_w.max(1.0));
        let x = less + GAP;
        // The value centered in its room.
        let shown = self.value.frame().size.width;
        self.value.setFrameOrigin(NSPoint::new(
            x + ((value_w - shown) / 2.0).round(),
            ((height - text_h) / 2.0).round(),
        ));
        self.more
            .setFrameOrigin(NSPoint::new(x + value_w + GAP, 0.0));
        let width = x + value_w + GAP + self.more.frame().size.width;
        self.view.setFrameSize(NSSize::new(width, height));
    }

    pub fn as_view(&self) -> &NSView {
        &self.view
    }
}
