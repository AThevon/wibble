//! The shortcut's keys, and a way to type new ones: a small pebble that
//! says them ("⌃⌥Space"); pressed, it says "Type the new keys…" and the
//! next combination typed (Control, Option or Command with a letter, a
//! digit or Space) becomes the shortcut. Esc, a click elsewhere or the
//! keyboard leaving it put it back as it was; a combination without
//! Control, Option or Command is refused and it keeps listening.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::module::pocket::Keys;
use crate::ui::design::views::{ButtonContent, PebbleButton, Surface};
use crate::ui::hotkey;

/// Esc's virtual key code.
const ESCAPE: u16 = 0x35;

/// What a key typed while listening comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Typed {
    Keys(Keys),
    /// A key with no Control, Option or Command, or no key a shortcut takes.
    Refused,
    Cancelled,
}

/// What the keys typed (`code`, `control`...) make, pure.
pub fn typed(code: u16, control: bool, option: bool, command: bool, shift: bool) -> Typed {
    if code == ESCAPE && !(control || option || command) {
        return Typed::Cancelled;
    }
    let Some(key) = hotkey::key_of(code) else {
        return Typed::Refused;
    };
    let keys = Keys {
        control,
        option,
        command,
        shift,
        key,
    };
    if keys.valid() {
        Typed::Keys(keys)
    } else {
        Typed::Refused
    }
}

/// What hears the keys typed.
type Heard = Rc<dyn Fn(Typed)>;

pub struct CatcherIvars {
    heard: RefCell<Option<Heard>>,
    listening: Cell<bool>,
}

define_class!(
    /// Takes the keyboard while the keys are being typed.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleKeysCatcher"]
    #[ivars = CatcherIvars]
    pub struct KeysCatcher;

    impl KeysCatcher {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            self.ivars().listening.get()
        }

        #[unsafe(method(resignFirstResponder))]
        fn resign_first_responder(&self) -> bool {
            if self.ivars().listening.get() {
                self.hear(Typed::Cancelled);
            }
            true
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            self.take(event);
        }

        // Command's combinations would go to the menus first.
        #[unsafe(method(performKeyEquivalent:))]
        fn perform_key_equivalent(&self, event: &NSEvent) -> bool {
            let first = self
                .window()
                .and_then(|window| window.firstResponder())
                .is_some_and(|responder| {
                    std::ptr::addr_eq(Retained::as_ptr(&responder), self as *const Self)
                });
            let take = self.ivars().listening.get() && first;
            if take {
                self.take(event);
            }
            take
        }
    }
);

impl KeysCatcher {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(CatcherIvars {
            heard: RefCell::new(None),
            listening: Cell::new(false),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }

    fn take(&self, event: &NSEvent) {
        let flags = event.modifierFlags();
        let has = |flag| flags.contains(flag);
        let heard = typed(
            event.keyCode(),
            has(NSEventModifierFlags::Control),
            has(NSEventModifierFlags::Option),
            has(NSEventModifierFlags::Command),
            has(NSEventModifierFlags::Shift),
        );
        self.hear(heard);
    }

    fn hear(&self, typed: Typed) {
        if typed != Typed::Refused {
            self.ivars().listening.set(false);
        }
        let heard = self.ivars().heard.borrow().clone();
        if let Some(heard) = heard {
            heard(typed);
        }
    }
}

/// The words it says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecorderWords {
    /// "Type the new keys…"
    pub listening: String,
    /// What VoiceOver hears for the button: "Change the keys".
    pub change: String,
}

/// The pebble and its catcher.
pub struct Recorder {
    pub button: Retained<PebbleButton>,
    catcher: Retained<KeysCatcher>,
    label: RefCell<String>,
    words: RefCell<RecorderWords>,
    listening: Rc<Cell<bool>>,
}

impl Recorder {
    /// `parent` holds the catcher (it takes no room).
    pub fn new(mtm: MainThreadMarker, parent: &NSView) -> Rc<Recorder> {
        let button = PebbleButton::small(mtm, "", None, "");
        button.set_surface(Surface::Paper2);
        let catcher = KeysCatcher::new(mtm);
        parent.addSubview(&catcher);
        let recorder = Rc::new(Recorder {
            button,
            catcher,
            label: RefCell::new(String::new()),
            words: RefCell::new(RecorderWords::default()),
            listening: Rc::new(Cell::new(false)),
        });
        let me = Rc::downgrade(&recorder);
        recorder.button.set_action(move || {
            if let Some(me) = me.upgrade() {
                me.listen();
            }
        });
        recorder
    }

    /// Runs `heard` with every combination typed; the keys kept are the
    /// caller's to show again with [`Recorder::show`].
    pub fn set_heard(self: &Rc<Self>, heard: impl Fn(Typed) + 'static) {
        let me = Rc::downgrade(self);
        let heard = Rc::new(heard);
        self.catcher
            .ivars()
            .heard
            .replace(Some(Rc::new(move |typed: Typed| {
                if let Some(me) = me.upgrade()
                    && typed != Typed::Refused
                {
                    me.listening.set(false);
                    me.redraw();
                }
                heard(typed);
            })));
    }

    pub fn set_words(&self, words: RecorderWords) {
        self.words.replace(words);
        self.redraw();
    }

    /// Shows `label` ("⌃⌥Space") while not listening.
    pub fn show(&self, label: &str) {
        self.label.replace(label.to_string());
        self.redraw();
    }

    pub fn is_listening(&self) -> bool {
        self.listening.get()
    }

    /// Stops listening, the keys kept as they were.
    pub fn cancel(&self) {
        if !self.listening.get() {
            return;
        }
        match self.catcher.window() {
            // Giving the keyboard up cancels (`resignFirstResponder`).
            Some(window) => {
                window.makeFirstResponder(None);
            }
            None => self.catcher.hear(Typed::Cancelled),
        }
        if self.listening.get() {
            self.catcher.hear(Typed::Cancelled);
        }
    }

    fn listen(&self) {
        self.listening.set(true);
        self.catcher.ivars().listening.set(true);
        if let Some(window) = self.catcher.window() {
            window.makeFirstResponder(Some(&self.catcher));
        }
        self.redraw();
    }

    fn redraw(&self) {
        let listening = self.listening.get();
        let words = self.words.borrow();
        let label = if listening {
            words.listening.clone()
        } else {
            self.label.borrow().clone()
        };
        self.button.set_content(ButtonContent {
            label: label.clone(),
            icon: None,
            count: None,
        });
        self.button.set_selected(listening);
        let spoken = format!("{label}. {}", words.change);
        self.button.set_spoken(Some(&spoken));
        let height = self.button.frame().size.height;
        self.button
            .setFrameSize(NSSize::new(self.button.fitting_width(), height));
    }
}
