//! A plain view that runs a closure when clicked: a line or an area of the
//! detail view that leads somewhere.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSAccessibilityButtonRole, NSCursor, NSEvent, NSView};
use objc2_foundation::{NSRect, NSString};

#[derive(Default)]
pub struct ClickViewIvars {
    run: RefCell<Option<Rc<dyn Fn()>>>,
    /// Shows the pointing hand over it.
    hand: Cell<bool>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleClickView"]
    #[ivars = ClickViewIvars]
    pub struct ClickView;

    impl ClickView {
        // Laid out from the top, as the pages around it.
        #[unsafe(method(isFlipped))]
        fn lays_out_from_the_top(&self) -> bool {
            true
        }

        // Takes the click itself rather than moving the window.
        #[unsafe(method(mouseDownCanMoveWindow))]
        fn mouse_down_can_move_window(&self) -> bool {
            false
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, _event: &NSEvent) {}

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            let point = self.convertPoint_fromView(event.locationInWindow(), None);
            if self.mouse_inRect(point, self.bounds()) {
                self.fire();
            }
        }

        #[unsafe(method(resetCursorRects))]
        fn cursor_over_it(&self) {
            if self.ivars().hand.get() {
                let hand = NSCursor::pointingHandCursor();
                self.addCursorRect_cursor(self.bounds(), &hand);
            }
        }

        #[unsafe(method(accessibilityPerformPress))]
        fn accessibility_press(&self) -> bool {
            self.fire();
            true
        }
    }
);

impl ClickView {
    /// A click area at `frame`, doing nothing until `set_action`.
    pub fn new(mtm: MainThreadMarker, frame: NSRect) -> Retained<ClickView> {
        let blank = Self::alloc(mtm).set_ivars(ClickViewIvars::default());
        // SAFETY: `initWithFrame:` is how an NSView starts; this one was
        // just allocated and is initialised only here.
        unsafe { msg_send![super(blank), initWithFrame: frame] }
    }

    /// Runs `run` on a click; with `hand`, the pointer shows it can be
    /// clicked, and VoiceOver reads it as a button named `label`.
    pub fn set_action(&self, run: impl Fn() + 'static, hand: Option<&str>) {
        self.ivars().run.replace(Some(Rc::new(run)));
        self.ivars().hand.set(hand.is_some());
        if let Some(label) = hand {
            self.setAccessibilityElement(true);
            // SAFETY: AppKit's accessibility role constants are immutable statics.
            self.setAccessibilityRole(Some(unsafe { NSAccessibilityButtonRole }));
            self.setAccessibilityLabel(Some(&NSString::from_str(label)));
        }
    }

    fn fire(&self) {
        // Out of the cell first: what it runs may change it.
        let run = self.ivars().run.borrow().clone();
        if let Some(run) = run {
            run();
        }
    }
}

#[cfg(test)]
mod tests {
    use objc2::{ClassType, sel};

    use super::ClickView;

    #[test]
    fn the_class_registers_with_its_overrides() {
        let class = ClickView::class();
        assert_eq!(class.name().to_str(), Ok("WibbleClickView"));
        for name in [
            sel!(isFlipped),
            sel!(mouseUp:),
            sel!(resetCursorRects),
            sel!(accessibilityPerformPress),
        ] {
            assert!(class.instance_method(name).is_some(), "{name:?}");
        }
    }
}
