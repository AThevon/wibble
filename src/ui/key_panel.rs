//! A floating panel that can become key, its Esc sent to a closure, the
//! keys no view took (arrows, `?`, Tab) offered to another first, and the
//! Edit menu's Undo (Cmd-Z) when no text takes it, for what the panel
//! holds to undo (the pocket's edit mode).
//!
//! A borderless panel refuses key status unless told otherwise, and Esc
//! reaches `cancelOperation:` only when no view on the way interprets it:
//! the main menu's Esc item covers the rest (`main_menu`).

use std::cell::RefCell;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{NSBackingStoreType, NSEvent, NSMenuItem, NSPanel, NSScreen};
use objc2_foundation::NSRect;

use super::floating;

/// Told a key no view took; true when it used it.
pub type OnKey = Rc<dyn Fn(&NSEvent) -> bool>;

/// Whether there is something to undo now, and the undo itself.
pub type OnUndo = (Rc<dyn Fn() -> bool>, Rc<dyn Fn()>);

/// What the panel runs when Esc reaches it, and for the other keys.
pub struct KeyPanelState {
    on_escape: Rc<dyn Fn()>,
    on_key: RefCell<Option<OnKey>>,
    on_undo: RefCell<Option<OnUndo>>,
}

define_class!(
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleKeyPanel"]
    #[ivars = KeyPanelState]
    pub struct KeyPanel;

    impl KeyPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn takes_keys(&self) -> bool {
            true
        }

        /// Placed by Wibble itself, always within a screen's visible
        /// frame: macOS never moves it, as it would a window it finds
        /// past the menu bar, and the pocket in it with it.
        #[unsafe(method(constrainFrameRect:toScreen:))]
        fn keep_frame(&self, frame: NSRect, _screen: Option<&NSScreen>) -> NSRect {
            frame
        }

        #[unsafe(method(cancelOperation:))]
        fn escape_pressed(&self, _sender: Option<&AnyObject>) {
            let run = Rc::clone(&self.ivars().on_escape);
            run();
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let on_key = self.ivars().on_key.borrow().clone();
            if on_key.is_some_and(|on_key| on_key(event)) {
                return;
            }
            // SAFETY: forwards the event to NSPanel (Tab, a beep).
            unsafe { msg_send![super(self), keyDown: event] }
        }

        #[unsafe(method(undo:))]
        fn undo(&self, _sender: Option<&AnyObject>) {
            let undo = self.ivars().on_undo.borrow().clone();
            if let Some((can, run)) = undo
                && can()
            {
                run();
            }
        }

        #[unsafe(method(validateMenuItem:))]
        fn validate_menu_item(&self, item: &NSMenuItem) -> bool {
            if item.action() == Some(sel!(undo:)) {
                let undo = self.ivars().on_undo.borrow().clone();
                undo.is_some_and(|(can, _)| can())
            } else {
                // SAFETY: forwards to NSPanel, which validates its own items.
                unsafe { msg_send![super(self), validateMenuItem: item] }
            }
        }
    }
);

impl KeyPanel {
    /// A borderless, non-activating panel at `frame`; dress it with
    /// `floating::dress` for its role.
    pub fn new(mtm: MainThreadMarker, frame: NSRect, on_escape: Rc<dyn Fn()>) -> Retained<Self> {
        let fresh = Self::alloc(mtm).set_ivars(KeyPanelState {
            on_escape,
            on_key: RefCell::new(None),
            on_undo: RefCell::new(None),
        });
        let style = floating::frame_style();
        let buffered = NSBackingStoreType::Buffered;
        // SAFETY: NSPanel's designated initializer, sent once to the
        // object just allocated, with a valid style and backing.
        unsafe {
            msg_send![super(fresh), initWithContentRect: frame, styleMask: style, backing: buffered, defer: false]
        }
    }
}

impl KeyPanel {
    /// Offers `on_key` the keys no view took, before the panel's own.
    pub fn set_on_key(&self, on_key: OnKey) {
        self.ivars().on_key.replace(Some(on_key));
    }

    /// Takes the Edit menu's Undo while `undo.0` says there is something
    /// to undo, running `undo.1`; a text with the keyboard takes it first.
    pub fn set_on_undo(&self, undo: OnUndo) {
        self.ivars().on_undo.replace(Some(undo));
    }
}

#[cfg(test)]
mod tests {
    use objc2::ClassType;
    use objc2::runtime::Sel;
    use objc2::sel;

    use super::KeyPanel;

    #[test]
    fn the_class_registers_with_its_overrides() {
        let class = KeyPanel::class();
        assert_eq!(class.name().to_str(), Ok("WibbleKeyPanel"));
        let answers = |s: Sel| class.instance_method(s).is_some();
        assert!(answers(sel!(canBecomeKeyWindow)));
        assert!(answers(sel!(cancelOperation:)));
        assert!(answers(sel!(keyDown:)));
        assert!(answers(sel!(undo:)));
        assert!(answers(sel!(validateMenuItem:)));
    }
}
