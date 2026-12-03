//! The menu's AppKit classes: the panel it floats in (it takes the
//! keyboard without bringing the app forward), the view over its sheets
//! that hears the pointer and the keys, and the invisible items VoiceOver
//! reads as the menu's.

use std::cell::RefCell;
use std::rc::Rc;

use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send};
use objc2::{MainThreadMarker, MainThreadOnly, rc::Retained, runtime::AnyObject};
use objc2_app_kit::{NSAccessibility, NSAccessibilityMenuItemRole, NSAccessibilityMenuRole};
use objc2_app_kit::{NSBackingStoreType, NSEvent, NSPanel, NSView};
use objc2_app_kit::{NSTrackingArea, NSTrackingAreaOptions};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use crate::ui::floating::{self, FloatStyle};

/// A key the menu acts on.
#[derive(Clone, Debug, PartialEq)]
pub enum Key {
    Up,
    Down,
    /// Opens a submenu.
    Right,
    /// Goes back out of one.
    Left,
    Home,
    End,
    /// Return, Enter or Space.
    Choose,
    /// Space, which also types when a search is under way.
    Space(f64),
    /// Esc.
    Close,
    /// Letters typed to jump to an item, and when (seconds).
    Type(String, f64),
}

/// What the view tells the menu, points in the view's coordinates.
#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    Move(NSPoint),
    Down(NSPoint),
    Drag(NSPoint),
    Up(NSPoint),
    Exit,
    Key(Key),
    /// The palette or the appearance changed.
    Restyle,
}

/// Mac virtual key codes the menu reads.
mod code {
    pub const RETURN: u16 = 36;
    pub const SPACE: u16 = 49;
    pub const ESCAPE: u16 = 53;
    pub const ENTER: u16 = 76;
    pub const HOME: u16 = 115;
    pub const END: u16 = 119;
    pub const LEFT: u16 = 123;
    pub const RIGHT: u16 = 124;
    pub const DOWN: u16 = 125;
    pub const UP: u16 = 126;
}

/// The key `event` is to the menu, if any.
fn key_of(event: &NSEvent) -> Option<Key> {
    let key = match event.keyCode() {
        code::UP => Key::Up,
        code::DOWN => Key::Down,
        code::LEFT => Key::Left,
        code::RIGHT => Key::Right,
        code::HOME => Key::Home,
        code::END => Key::End,
        code::RETURN | code::ENTER => Key::Choose,
        code::SPACE => Key::Space(event.timestamp()),
        code::ESCAPE => Key::Close,
        _ => {
            let typed = event.characters()?.to_string();
            let typed: String = typed.chars().filter(|c| c.is_alphanumeric()).collect();
            if typed.is_empty() {
                return None;
            }
            Key::Type(typed, event.timestamp())
        }
    };
    Some(key)
}

type Closer = Rc<dyn Fn()>;
type Handler = Rc<dyn Fn(Input)>;

#[derive(Default)]
pub struct MenuPanelIvars {
    on_resign: RefCell<Option<Closer>>,
}

define_class!(
    /// Borderless and non-activating, yet able to take the keyboard.
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleMenuPanel"]
    #[ivars = MenuPanelIvars]
    pub struct MenuPanel;

    impl MenuPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn takes_keys(&self) -> bool {
            true
        }

        /// Another window took the keyboard: the menu closes.
        #[unsafe(method(resignKeyWindow))]
        fn resign_key_window(&self) {
            // SAFETY: forwards to NSWindow.
            unsafe { msg_send![super(self), resignKeyWindow] }
            let closer = self.ivars().on_resign.borrow().clone();
            if let Some(close) = closer {
                close();
            }
        }
    }
);

impl MenuPanel {
    /// A one-point panel, dressed as the menu's (`floating::dress`); the
    /// menu sizes it as it opens.
    pub fn new(mtm: MainThreadMarker) -> Retained<MenuPanel> {
        let blank = Self::alloc(mtm).set_ivars(MenuPanelIvars::default());
        let dot = NSRect::new(NSPoint::ZERO, NSSize::new(1.0, 1.0));
        let style = floating::frame_style();
        let buffered = NSBackingStoreType::Buffered;
        // SAFETY: the panel's designated initializer, sent once to the
        // object just allocated, with a valid style and backing.
        let menu: Retained<Self> = unsafe {
            msg_send![super(blank), initWithContentRect: dot, styleMask: style, backing: buffered, defer: false]
        };
        floating::dress(&menu, FloatStyle::Menu);
        // It still works while a system sheet or alert is up.
        menu.setWorksWhenModal(true);
        menu
    }

    /// What runs when the panel loses the keyboard.
    pub fn on_resign(&self, close: impl Fn() + 'static) {
        self.ivars().on_resign.replace(Some(Rc::new(close)));
    }
}

#[derive(Default)]
pub struct MenuViewIvars {
    handler: RefCell<Option<Handler>>,
}

define_class!(
    /// Over the sheets: every click and key in the menu comes here.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleMenuView"]
    #[ivars = MenuViewIvars]
    pub struct MenuView;

    impl MenuView {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn first_click_counts(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        /// The rows, the switches and the items are drawn, not clicked:
        /// the view takes every click over the menu.
        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, point: NSPoint) -> Option<Retained<NSView>> {
            let frame = self.frame();
            let inside = point.x >= frame.origin.x
                && point.y >= frame.origin.y
                && point.x < frame.origin.x + frame.size.width
                && point.y < frame.origin.y + frame.size.height;
            inside.then(|| Retained::from(&**self as &NSView))
        }

        #[unsafe(method(mouseMoved:))]
        fn mouse_moved(&self, event: &NSEvent) {
            self.send(Input::Move(self.local(event)));
        }

        #[unsafe(method(mouseEntered:))]
        fn mouse_entered(&self, event: &NSEvent) {
            self.send(Input::Move(self.local(event)));
        }

        #[unsafe(method(mouseExited:))]
        fn pointer_left(&self, _event: &NSEvent) {
            self.send(Input::Exit);
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            self.send(Input::Down(self.local(event)));
        }

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, event: &NSEvent) {
            self.send(Input::Drag(self.local(event)));
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            self.send(Input::Up(self.local(event)));
        }

        #[unsafe(method(rightMouseDown:))]
        fn right_mouse_down(&self, event: &NSEvent) {
            self.send(Input::Down(self.local(event)));
        }

        #[unsafe(method(rightMouseUp:))]
        fn right_mouse_up(&self, event: &NSEvent) {
            self.send(Input::Up(self.local(event)));
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            match key_of(event) {
                Some(key) => self.send(Input::Key(key)),
                // SAFETY: forwards the event to NSView, up the responder chain.
                None => unsafe { msg_send![super(self), keyDown: event] },
            }
        }

        /// Esc is also the main menu's key for closing the window: here it
        /// closes the menu, before the main menu sees it.
        #[unsafe(method(performKeyEquivalent:))]
        fn perform_key_equivalent(&self, event: &NSEvent) -> bool {
            if event.keyCode() == code::ESCAPE {
                self.send(Input::Key(Key::Close));
                true
            } else {
                // SAFETY: forwards the event to NSView.
                unsafe { msg_send![super(self), performKeyEquivalent: event] }
            }
        }

        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.send(Input::Restyle);
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing_changed(&self) {
            self.send(Input::Restyle);
        }
    }
);

impl MenuView {
    pub fn new(mtm: MainThreadMarker) -> Retained<MenuView> {
        let this = Self::alloc(mtm).set_ivars(MenuViewIvars::default());
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        view.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        view.setAccessibilityRole(Some(unsafe { NSAccessibilityMenuRole }));
        // Moves and exits over the whole view, whichever app is active.
        use NSTrackingAreaOptions as Track;
        let heard = Track::MouseMoved
            | Track::MouseEnteredAndExited
            | Track::ActiveAlways
            | Track::InVisibleRect;
        let listener: &AnyObject = &view;
        // SAFETY: the area reports to the view, which keeps it for as long
        // as the view lives; nothing rides along as user info.
        let tracking = unsafe {
            NSTrackingArea::initWithRect_options_owner_userInfo(
                NSTrackingArea::alloc(),
                frame,
                heard,
                Some(listener),
                None,
            )
        };
        view.addTrackingArea(&tracking);
        crate::ui::design::palette::watch(&*view, |view| view.send(Input::Restyle));
        view
    }

    /// Who hears the view's input.
    pub fn set_handler(&self, handler: impl Fn(Input) + 'static) {
        self.ivars().handler.replace(Some(Rc::new(handler)));
    }

    /// Tells the menu `input`, as if the view had heard it.
    pub fn send(&self, input: Input) {
        // Out of the cell first: what it runs may set another handler.
        let handler = self.ivars().handler.borrow().clone();
        if let Some(handler) = handler {
            handler(input);
        }
    }

    fn local(&self, event: &NSEvent) -> NSPoint {
        self.convertPoint_fromView(event.locationInWindow(), None)
    }
}

#[derive(Default)]
pub struct MenuItemIvars {
    press: RefCell<Option<Closer>>,
}

define_class!(
    /// A row as VoiceOver knows it: a menu item it can press. It draws
    /// nothing; the sheet draws the row.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleMenuItem"]
    #[ivars = MenuItemIvars]
    pub struct MenuItem;

    impl MenuItem {
        #[unsafe(method(accessibilityPerformPress))]
        fn accessibility_press(&self) -> bool {
            let press = self.ivars().press.borrow().clone();
            match press {
                Some(press) => {
                    press();
                    true
                }
                None => false,
            }
        }
    }
);

impl MenuItem {
    /// An item called `title` over `frame`, running `press` (none for a
    /// line of information).
    pub fn new(
        mtm: MainThreadMarker,
        frame: NSRect,
        title: &str,
        press: Option<Closer>,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(MenuItemIvars {
            press: RefCell::new(press),
        });
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let item: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        item.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        item.setAccessibilityRole(Some(unsafe { NSAccessibilityMenuItemRole }));
        item.setAccessibilityLabel(Some(&NSString::from_str(title)));
        item.setAccessibilityEnabled(item.ivars().press.borrow().is_some());
        item
    }
}

#[cfg(test)]
mod tests {
    use objc2::{ClassType, sel};

    use super::{MenuItem, MenuPanel, MenuView};

    #[test]
    fn the_menu_classes_register_with_their_overrides() {
        let panel = MenuPanel::class();
        assert_eq!(panel.name().to_str(), Ok("WibbleMenuPanel"));
        assert!(panel.instance_method(sel!(canBecomeKeyWindow)).is_some());
        assert!(panel.instance_method(sel!(resignKeyWindow)).is_some());
        let view = MenuView::class();
        assert_eq!(view.name().to_str(), Ok("WibbleMenuView"));
        assert!(view.instance_method(sel!(keyDown:)).is_some());
        assert!(view.instance_method(sel!(mouseMoved:)).is_some());
        let item = MenuItem::class();
        assert_eq!(item.name().to_str(), Ok("WibbleMenuItem"));
        assert!(
            item.instance_method(sel!(accessibilityPerformPress))
                .is_some()
        );
    }
}
