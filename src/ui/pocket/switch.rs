//! What makes a whole card a switch, or a button: a clear view over the
//! card that takes the click, Space and Return, and VoiceOver's press, and
//! reads as a switch with its value ([`Kind::Switch`]) or as a button with
//! a hint ([`Kind::Button`], a card without an action, which opens its
//! module's settings). It draws nothing: it tells the card what the
//! pointer and the keyboard do ([`Flags`]) and when to turn (or open),
//! with the click's point (in its own y-up coordinates, the card's) or
//! none from the keyboard and VoiceOver.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityButtonRole, NSAccessibilityCheckBoxRole,
    NSAccessibilityPostNotification, NSAccessibilitySwitchSubrole,
    NSAccessibilityValueChangedNotification, NSCursor, NSEvent, NSFocusRingType, NSView,
};
use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, NSString};

use crate::ui::design::views::button::clicking;
use crate::ui::design::views::skin::{self, Flags};

type Told = dyn Fn(Flags);
type Turned = dyn Fn(Option<NSPoint>);

/// What the card is to VoiceOver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A switch, with its value.
    Switch,
    /// A button: a press opens something.
    Button,
}

pub struct CardSwitchIvars {
    kind: Kind,
    on: Cell<bool>,
    label: RefCell<String>,
    flags: Cell<Flags>,
    told: RefCell<Option<Box<Told>>>,
    turned: RefCell<Option<Box<Turned>>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleCardSwitch"]
    #[ivars = CardSwitchIvars]
    pub struct CardSwitch;

    impl CardSwitch {
        // The keyboard's focus only, as a pebble button's; never while it
        // is hidden (the card inert, in the pocket's edit mode).
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            !clicking(self.mtm()) && !self.isHiddenOrHasHiddenAncestor()
        }

        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            self.update(|flags| flags.focused = true);
            true
        }

        #[unsafe(method(resignFirstResponder))]
        fn resign_first_responder(&self) -> bool {
            // A key held as the focus leaves lets the card go, unturned.
            self.update(|flags| {
                flags.focused = false;
                flags.pressed = false;
            });
            true
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn first_click_counts(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseEntered:))]
        fn mouse_entered(&self, _event: &NSEvent) {
            self.update(|flags| flags.hovered = true);
        }

        #[unsafe(method(mouseExited:))]
        fn mouse_exited(&self, _event: &NSEvent) {
            self.update(|flags| flags.hovered = false);
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, _event: &NSEvent) {
            self.update(|flags| flags.pressed = true);
        }

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, event: &NSEvent) {
            let inside = skin::inside(self.bounds(), self.point(event));
            self.update(|flags| flags.pressed = inside);
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            let point = self.point(event);
            self.update(|flags| flags.pressed = false);
            if skin::inside(self.bounds(), point) {
                self.turn(Some(point));
            }
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            if turns(event) {
                if !event.isARepeat() {
                    self.update(|flags| flags.pressed = true);
                }
            } else {
                // SAFETY: forwards the event to NSView, which passes it up the responder chain.
                unsafe { msg_send![super(self), keyDown: event] }
            }
        }

        #[unsafe(method(keyUp:))]
        fn key_up(&self, event: &NSEvent) {
            // Only the key that pressed it turns it.
            if turns(event) && self.ivars().flags.get().pressed {
                self.update(|flags| flags.pressed = false);
                self.turn(None);
            } else {
                // SAFETY: forwards the event to NSView.
                unsafe { msg_send![super(self), keyUp: event] }
            }
        }

        #[unsafe(method(resetCursorRects))]
        fn reset_cursor_rects(&self) {
            self.addCursorRect_cursor(self.bounds(), &NSCursor::pointingHandCursor());
        }

        #[unsafe(method(accessibilityPerformPress))]
        fn accessibility_press(&self) -> bool {
            self.turn(None);
            true
        }

        #[unsafe(method_id(accessibilityValue))]
        fn accessibility_value(&self) -> Option<Retained<AnyObject>> {
            let switch = self.ivars().kind == Kind::Switch;
            switch.then(|| {
                let on = NSNumber::new_bool(self.ivars().on.get());
                Retained::into_super(Retained::into_super(Retained::into_super(on)))
            })
        }

        #[unsafe(method_id(accessibilityLabel))]
        fn accessibility_label(&self) -> Option<Retained<NSString>> {
            Some(NSString::from_str(&self.ivars().label.borrow()))
        }
    }
);

/// Space and Return press and turn the card.
fn turns(event: &NSEvent) -> bool {
    let keys = event
        .charactersIgnoringModifiers()
        .map(|keys| keys.to_string());
    matches!(keys.as_deref(), Some(" " | "\r"))
}

impl CardSwitch {
    pub fn new(mtm: MainThreadMarker, kind: Kind) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(CardSwitchIvars {
            kind,
            on: Cell::new(false),
            label: RefCell::new(String::new()),
            flags: Cell::new(Flags::default()),
            told: RefCell::new(None),
            turned: RefCell::new(None),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setFocusRingType(NSFocusRingType::None);
        view.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        unsafe {
            match kind {
                Kind::Switch => {
                    view.setAccessibilityRole(Some(NSAccessibilityCheckBoxRole));
                    view.setAccessibilitySubrole(Some(NSAccessibilitySwitchSubrole));
                }
                Kind::Button => view.setAccessibilityRole(Some(NSAccessibilityButtonRole)),
            }
        }
        skin::track_pointer(&view, false);
        view
    }

    /// `told` hears each change of its flags, `turned` each turn.
    pub fn set_handlers(
        &self,
        told: impl Fn(Flags) + 'static,
        turned: impl Fn(Option<NSPoint>) + 'static,
    ) {
        self.ivars().told.replace(Some(Box::new(told)));
        self.ivars().turned.replace(Some(Box::new(turned)));
    }

    /// What VoiceOver reads: the card's words, and whether it is on (a
    /// button ignores `on`). VoiceOver is told when either changes.
    pub fn set_spoken(&self, label: &str, on: bool) {
        let on = on && self.ivars().kind == Kind::Switch;
        let old = self.ivars().label.replace(label.to_string());
        let was = self.ivars().on.replace(on);
        if (old != label || was != on) && self.window().is_some() {
            let element: &AnyObject = self.as_ref();
            // SAFETY: the switch is an accessibility element; the
            // notification is one of AppKit's constants.
            unsafe {
                NSAccessibilityPostNotification(element, NSAccessibilityValueChangedNotification)
            };
        }
    }

    /// What a press does, to VoiceOver (a button's hint) and in the
    /// pointer's tooltip.
    pub fn set_hint(&self, hint: &str) {
        let hint = NSString::from_str(hint);
        self.setAccessibilityHelp(Some(&hint));
        self.setToolTip(Some(&hint));
    }

    fn point(&self, event: &NSEvent) -> NSPoint {
        self.convertPoint_fromView(event.locationInWindow(), None)
    }

    fn update(&self, change: impl FnOnce(&mut Flags)) {
        let mut flags = self.ivars().flags.get();
        change(&mut flags);
        if flags != self.ivars().flags.get() {
            self.ivars().flags.set(flags);
            if let Some(told) = self.ivars().told.borrow().as_ref() {
                told(flags);
            }
        }
    }

    fn turn(&self, point: Option<NSPoint>) {
        if let Some(turned) = self.ivars().turned.borrow().as_ref() {
            turned(point);
        }
    }
}
