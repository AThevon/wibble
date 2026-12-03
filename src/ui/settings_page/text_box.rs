//! A text the user writes on a settings card (a name, a reminder's note),
//! drawn as the conversation's field is (`views::chat_field`): a soft
//! filled pebble, its surface's quiet paper, a 1 pt hairline inside (a
//! faint `ink2`, turning `accent` while it has the keyboard, never a
//! ring), a few lines high or one line for a name (which never wraps: a
//! long one slides along under the caret), its placeholder in `hint`. Return or
//! leaving it saves what was typed, Shift or Option and Return break the
//! line (never in a box of one line), Esc puts back what was saved, Tab
//! moves on. A note's box ([`TextBox::set_note_keys`], in a pocket panel)
//! takes Return as a new line, saves on Cmd and Return or on leaving it,
//! and lets Esc through to its window once it has saved. Like the ground's input, the text is an AppKit text view with
//! nothing of its own drawn; the skin draws the rest.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSBorderType, NSEvent, NSEventModifierFlags, NSFocusRingType, NSScrollView,
    NSScrollerStyle, NSTextView, NSView,
};
use objc2_foundation::{NSPoint, NSRange, NSRect, NSSize, NSString};

use crate::ui::design::palette::{self, Mode, Token};
use crate::ui::design::pebble::{PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::{Role, TextStyle};
use crate::ui::design::views::chat_field::{self, HAIRLINE};
use crate::ui::design::views::skin::{self, Edge, Flags, Line, Motion, Skin, State, Surface};

/// The lines that show before the text scrolls.
pub const LINES: usize = 3;
/// Around the text: above and below, then on its sides.
const PAD_Y: f64 = space::S + space::XXS;
const PAD_X: f64 = space::M + space::XXS;
/// Where the text starts, from the box's left edge.
pub const TEXT_X: f64 = PAD_X;

/// Told whether the text has the focus.
type Flag = dyn Fn(bool);

/// A key a box may hand to what it sits in ([`TextBox::set_keys`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Return,
}

/// Told a key; true when it used it.
type Keys = dyn Fn(Key) -> bool;

#[derive(Default)]
pub struct BoxTextIvars {
    /// Return never breaks the line.
    one_line: Cell<bool>,
    changed: RefCell<Option<Box<dyn Fn()>>>,
    focused: RefCell<Option<Box<Flag>>>,
    cancel: RefCell<Option<Box<dyn Fn()>>>,
    /// A box that sends what it holds on Return (a question), rather
    /// than keeping it.
    submit: RefCell<Option<Box<dyn Fn()>>>,
    /// A note's keys: Return breaks the line, Cmd and Return save, Esc
    /// saves and goes on to the window.
    note: Cell<bool>,
    /// Saves at once (Cmd and Return in a note).
    commit: RefCell<Option<Box<dyn Fn()>>>,
    /// The most characters it takes, 0 for no limit.
    max: Cell<usize>,
    /// Up, Down and Return offered to what it sits in first (a list it
    /// searches).
    keys: RefCell<Option<Box<Keys>>>,
    /// A secret: the view holds a dot per character and `real` what was
    /// typed, in UTF-16 units as the view counts its ranges.
    secret: Cell<bool>,
    real: RefCell<Vec<u16>>,
}

define_class!(
    /// The box's text: Return leaves it (which saves), Shift or Option and
    /// Return break the line, Esc puts the saved text back.
    #[unsafe(super(NSTextView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleSettingsText"]
    #[ivars = BoxTextIvars]
    pub struct BoxText;

    impl BoxText {
        #[unsafe(method(didChangeText))]
        fn did_change_text(&self) {
            // SAFETY: forwards to NSTextView, which posts its notifications.
            unsafe { msg_send![super(self), didChangeText] }
            if let Some(changed) = self.ivars().changed.borrow().as_ref() {
                changed();
            }
        }

        #[unsafe(method(shouldChangeTextInRange:replacementString:))]
        fn should_change_text(&self, range: NSRange, replacement: Option<&NSString>) -> bool {
            // SAFETY: forwards to NSTextView.
            let allowed: bool = unsafe {
                msg_send![super(self), shouldChangeTextInRange: range, replacementString: replacement]
            };
            let max = self.ivars().max.get();
            match replacement {
                // A secret: typed into what the box holds, dots into the
                // view, by hand; the view types nothing itself.
                Some(replacement) if allowed && self.ivars().secret.get() => {
                    self.type_secret(range, &replacement.to_string());
                    false
                }
                // A note longer than it keeps is not typed nor pasted.
                Some(replacement) if allowed && max > 0 => {
                    let after = self
                        .string()
                        .stringByReplacingCharactersInRange_withString(range, replacement);
                    after.to_string().chars().count() <= max
                }
                _ => allowed,
            }
        }

        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            // SAFETY: forwards to NSTextView.
            let became: bool = unsafe { msg_send![super(self), becomeFirstResponder] };
            if became && let Some(focused) = self.ivars().focused.borrow().as_ref() {
                focused(true);
            }
            became
        }

        #[unsafe(method(resignFirstResponder))]
        fn resign_first_responder(&self) -> bool {
            // SAFETY: forwards to NSTextView.
            let resigned: bool = unsafe { msg_send![super(self), resignFirstResponder] };
            if resigned && let Some(focused) = self.ivars().focused.borrow().as_ref() {
                focused(false);
            }
            resigned
        }

        #[unsafe(method(insertTab:))]
        fn insert_tab(&self, _sender: Option<&AnyObject>) {
            if let Some(window) = self.window() {
                window.selectKeyViewFollowingView(self);
            }
        }

        #[unsafe(method(insertBacktab:))]
        fn insert_backtab(&self, _sender: Option<&AnyObject>) {
            if let Some(window) = self.window() {
                window.selectKeyViewPrecedingView(self);
            }
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            // Cmd and Return save a note where it stands.
            let command = event.modifierFlags().contains(NSEventModifierFlags::Command);
            let enter = matches!(event.keyCode(), 36 | 76);
            if self.ivars().note.get() && command && enter {
                if let Some(commit) = self.ivars().commit.borrow().as_ref() {
                    commit();
                }
                return;
            }
            // SAFETY: forwards the event to NSTextView, which types it.
            unsafe { msg_send![super(self), keyDown: event] }
        }

        #[unsafe(method(moveUp:))]
        fn move_up(&self, sender: Option<&AnyObject>) {
            if !self.offer(Key::Up) {
                // SAFETY: forwards to NSTextView, which moves the caret.
                unsafe { msg_send![super(self), moveUp: sender] }
            }
        }

        #[unsafe(method(moveDown:))]
        fn move_down(&self, sender: Option<&AnyObject>) {
            if !self.offer(Key::Down) {
                // SAFETY: forwards to NSTextView, which moves the caret.
                unsafe { msg_send![super(self), moveDown: sender] }
            }
        }

        #[unsafe(method(moveLeft:))]
        fn move_left(&self, sender: Option<&AnyObject>) {
            if !self.offer(Key::Left) {
                // SAFETY: forwards to NSTextView, which moves the caret.
                unsafe { msg_send![super(self), moveLeft: sender] }
            }
        }

        #[unsafe(method(moveRight:))]
        fn move_right(&self, sender: Option<&AnyObject>) {
            if !self.offer(Key::Right) {
                // SAFETY: forwards to NSTextView, which moves the caret.
                unsafe { msg_send![super(self), moveRight: sender] }
            }
        }

        #[unsafe(method(insertNewline:))]
        fn insert_newline(&self, sender: Option<&AnyObject>) {
            if self.offer(Key::Return) {
                return;
            }
            let breaks = self.ivars().note.get()
                || !self.ivars().one_line.get()
                && NSEvent::modifierFlags_class()
                    .intersects(NSEventModifierFlags::Shift | NSEventModifierFlags::Option);
            if breaks {
                // SAFETY: forwards to NSTextView, which inserts a line break.
                unsafe { msg_send![super(self), insertNewline: sender] }
            } else if let Some(submit) = self.ivars().submit.borrow().as_ref() {
                submit();
            } else if let Some(window) = self.window() {
                // Leaving the box saves it.
                window.makeFirstResponder(None);
            }
        }

        #[unsafe(method(cancelOperation:))]
        fn cancel_operation(&self, sender: Option<&AnyObject>) {
            let note = self.ivars().note.get();
            if !note && let Some(cancel) = self.ivars().cancel.borrow().as_ref() {
                cancel();
            }
            if let Some(window) = self.window() {
                // Leaving the box saves a note...
                window.makeFirstResponder(None);
                if note {
                    // ...and its Esc goes on to the window (the panel closes).
                    // SAFETY: every responder answers `cancelOperation:`.
                    let _: () = unsafe { msg_send![&*window, cancelOperation: sender] };
                }
            }
        }
    }
);

/// What a secret shows for each UTF-16 unit typed.
const DOT: &str = "\u{2022}";

/// `typed` put in place of `range` (start and length, in UTF-16 units)
/// of `real`, a range past the end kept inside it; what the view shows
/// in its place (a dot per unit) and where the caret goes. Pure.
pub(crate) fn type_over(
    real: &mut Vec<u16>,
    range: (usize, usize),
    typed: &str,
) -> (String, usize) {
    // A key is one line: what is pasted loses its line breaks and blanks
    // at both ends.
    let typed: Vec<u16> = typed
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .encode_utf16()
        .collect();
    let start = range.0.min(real.len());
    let end = (start + range.1).min(real.len());
    let dots = DOT.repeat(typed.len());
    let caret = start + typed.len();
    real.splice(start..end, typed);
    (dots, caret)
}

impl BoxText {
    /// `typed` over `range` of a secret: kept in `real`, dots in the view.
    fn type_secret(&self, range: NSRange, typed: &str) {
        let (dots, caret) = type_over(
            &mut self.ivars().real.borrow_mut(),
            (range.location, range.length),
            typed,
        );
        let shown = self.string().length();
        let start = range.location.min(shown);
        let within = NSRange::new(start, range.length.min(shown - start));
        self.replaceCharactersInRange_withString(within, &NSString::from_str(&dots));
        self.setSelectedRange(NSRange::new(caret, 0));
        self.didChangeText();
    }

    /// `key` offered to what the box sits in; true when it took it.
    fn offer(&self, key: Key) -> bool {
        self.ivars()
            .keys
            .borrow()
            .as_ref()
            .is_some_and(|keys| keys(key))
    }

    /// An empty text view, sized later by its scroll view.
    fn blank(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(BoxTextIvars::default());
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: NSTextView's initializer, called once on a fresh allocation.
        let text: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        text
    }
}

/// Told the text once the user is done with it.
type Saved = dyn Fn(String);

pub struct TextBoxIvars {
    /// The lines that show: [`LINES`], as many as asked, or 1 for a name.
    lines: usize,
    flags: Cell<Flags>,
    surface: Cell<Surface>,
    /// Drawn as part of the card it sits on: its `paper` and a quiet edge,
    /// the same in light and dark.
    on_card: Cell<bool>,
    /// The text as last saved (or set), which Esc puts back.
    saved: RefCell<String>,
    placeholder_text: RefCell<String>,
    skin: RefCell<Option<Skin>>,
    placeholder: RefCell<Option<Line>>,
    scroll: RefCell<Option<Retained<NSScrollView>>>,
    text: RefCell<Option<Retained<BoxText>>>,
    save: RefCell<Option<Box<Saved>>>,
    /// Told each time the user changes the text.
    edited: RefCell<Option<Box<dyn Fn()>>>,
    /// Told when the user leaves the box (after what changed is saved).
    left: RefCell<Option<Box<dyn Fn()>>>,
    /// Drawn as writing on its paper, with no box ([`TextBox::set_bare`]).
    bare: Cell<Option<Bare>>,
}

/// How a bare box writes ([`TextBox::set_bare`]): its text's style, its
/// ink, and its placeholder's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bare {
    pub style: TextStyle,
    pub ink: Token,
    pub hint: Token,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleSettingsTextBox"]
    #[ivars = TextBoxIvars]
    pub struct TextBox;

    impl TextBox {
        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, _event: &NSEvent) {
            // A click on the padding still puts the caret in the text.
            self.focus();
        }

        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, size: NSSize) {
            // SAFETY: forwards the size to NSView.
            unsafe { msg_send![super(self), setFrameSize: size] }
            self.layout_parts();
        }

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

impl TextBox {
    /// A box `width` wide holding `value`, showing `placeholder` while
    /// empty; VoiceOver reads `label` (its row's title) as its name.
    pub fn new(
        mtm: MainThreadMarker,
        width: f64,
        label: &str,
        placeholder: &str,
        value: &str,
    ) -> Retained<Self> {
        Self::make(mtm, width, label, placeholder, value, LINES)
    }

    /// A box `lines` tall (at least 2), for a note: Shift or Option and
    /// Return add a line.
    pub fn tall(
        mtm: MainThreadMarker,
        width: f64,
        label: &str,
        placeholder: &str,
        value: &str,
        lines: usize,
    ) -> Retained<Self> {
        Self::make(mtm, width, label, placeholder, value, lines.max(2))
    }

    /// A box of one line, for a name: Return always saves.
    pub fn one_line(
        mtm: MainThreadMarker,
        width: f64,
        label: &str,
        placeholder: &str,
        value: &str,
    ) -> Retained<Self> {
        Self::make(mtm, width, label, placeholder, value, 1)
    }

    fn make(
        mtm: MainThreadMarker,
        width: f64,
        label: &str,
        placeholder: &str,
        value: &str,
        lines: usize,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(TextBoxIvars {
            lines,
            flags: Cell::new(Flags::default()),
            surface: Cell::new(Surface::Paper2),
            on_card: Cell::new(false),
            saved: RefCell::new(value.to_string()),
            placeholder_text: RefCell::new(placeholder.to_string()),
            skin: RefCell::new(None),
            placeholder: RefCell::new(None),
            scroll: RefCell::new(None),
            text: RefCell::new(None),
            save: RefCell::new(None),
            edited: RefCell::new(None),
            left: RefCell::new(None),
            bare: Cell::new(None),
        });
        let frame = NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(width, Self::height_of(lines)),
        );
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let field: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        let skin = Skin::new(&field);
        let line = Line::new(Role::Body.style());
        skin.body.addSublayer(&line.layer);
        field.ivars().skin.replace(Some(skin));
        field.ivars().placeholder.replace(Some(line));

        let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), frame);
        scroll.setDrawsBackground(false);
        scroll.setBorderType(NSBorderType::NoBorder);
        scroll.setHasVerticalScroller(lines > 1);
        scroll.setAutohidesScrollers(true);
        scroll.setScrollerStyle(NSScrollerStyle::Overlay);
        let text = BoxText::blank(mtm);
        text.ivars().one_line.set(lines == 1);
        text.setFocusRingType(NSFocusRingType::None);
        text.setRichText(false);
        text.setAllowsUndo(true);
        text.setDrawsBackground(false);
        text.setTextContainerInset(NSSize::new(0.0, 0.0));
        text.setVerticallyResizable(true);
        // One line never wraps: a long name slides along under the caret.
        text.setHorizontallyResizable(lines == 1);
        text.setMaxSize(NSSize::new(f64::MAX, f64::MAX));
        // SAFETY: the text view made its own container and keeps it.
        if let Some(container) = unsafe { text.textContainer() } {
            container.setLineFragmentPadding(0.0);
            container.setWidthTracksTextView(lines > 1);
            if lines == 1 {
                container.setSize(NSSize::new(f64::MAX, f64::MAX));
            }
        }
        text.setString(&NSString::from_str(value));
        text.setAccessibilityLabel(Some(&NSString::from_str(label)));
        text.setAccessibilityPlaceholderValue(Some(&NSString::from_str(placeholder)));
        scroll.setDocumentView(Some(&text));
        field.addSubview(&scroll);

        let weak = objc2::rc::Weak::from_retained(&field);
        text.ivars().changed.replace(Some(Box::new({
            let weak = weak.clone();
            move || {
                if let Some(field) = weak.load() {
                    field.show_placeholder();
                    if let Some(edited) = field.ivars().edited.borrow().as_ref() {
                        edited();
                    }
                }
            }
        })));
        text.ivars().cancel.replace(Some(Box::new({
            let weak = weak.clone();
            move || {
                if let Some(field) = weak.load() {
                    let saved = field.ivars().saved.borrow().clone();
                    field.set_text(&saved);
                }
            }
        })));
        text.ivars().focused.replace(Some(Box::new(move |focused| {
            if let Some(field) = weak.load() {
                field.update(|flags| flags.focused = focused);
                if !focused {
                    field.done();
                    if let Some(left) = field.ivars().left.borrow().as_ref() {
                        left();
                    }
                }
            }
        })));
        field.ivars().scroll.replace(Some(scroll));
        field.ivars().text.replace(Some(text));
        palette::watch(&*field, Self::restyle);
        field.restyle();
        field
    }

    /// Its height: [`LINES`] lines and the padding.
    pub fn height() -> f64 {
        Self::height_of(LINES)
    }

    /// The height of a box of `lines`: one line is as tall as a button.
    fn height_of(lines: usize) -> f64 {
        if lines == 1 {
            space::HEIGHT_M
        } else {
            2.0 * PAD_Y + lines as f64 * Role::Body.style().line_height
        }
    }

    /// The lines it shows before its text scrolls: 1 for a name.
    pub fn lines(&self) -> usize {
        self.ivars().lines
    }

    /// Writes straight on what it sits on (a sticky note): no box, no
    /// edge, no padding, its text in `bare`'s style and ink.
    pub fn set_bare(&self, bare: Bare) {
        self.ivars().bare.set(Some(bare));
        let line = Line::new(bare.style);
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            if let Some(old) = self.ivars().placeholder.borrow().as_ref() {
                old.layer.removeFromSuperlayer();
            }
            skin.body.addSublayer(&line.layer);
        }
        self.ivars().placeholder.replace(Some(line));
        self.restyle();
    }

    /// The style its text is set in.
    fn text_style(&self) -> TextStyle {
        self.ivars()
            .bare
            .get()
            .map_or_else(|| Role::Body.style(), |bare| bare.style)
    }

    /// This box's height.
    pub fn box_height(&self) -> f64 {
        Self::height_of(self.ivars().lines)
    }

    /// Above and below the text: its one line in the middle.
    fn pad_y(&self) -> f64 {
        if self.ivars().bare.get().is_some() {
            return 0.0;
        }
        let lines = self.ivars().lines;
        (self.box_height() - lines as f64 * Role::Body.style().line_height) / 2.0
    }

    /// Runs `save` with the text each time the user is done with a change
    /// (Return, or leaving the box).
    pub fn set_save(&self, save: impl Fn(String) + 'static) {
        self.ivars().save.replace(Some(Box::new(save)));
    }

    /// Makes it a note's box: Return breaks the line, Cmd and Return save
    /// where it stands, Esc saves and goes on to the window (which closes
    /// the panel holding it).
    pub fn set_note_keys(&self) {
        let weak = objc2::rc::Weak::new(self);
        if let Some(text) = self.ivars().text.borrow().as_ref() {
            text.ivars().note.set(true);
            text.ivars().commit.replace(Some(Box::new(move || {
                if let Some(field) = weak.load() {
                    field.done();
                }
            })));
        }
    }

    /// Takes at most `max` characters: what would pass them is not typed
    /// nor pasted.
    pub fn set_max_chars(&self, max: usize) {
        if let Some(text) = self.ivars().text.borrow().as_ref() {
            text.ivars().max.set(max);
        }
    }

    /// Offers the arrows and Return to `keys` first (a list or a grid the
    /// box searches); what it does not take, the box does.
    pub fn set_keys(&self, keys: impl Fn(Key) -> bool + 'static) {
        if let Some(text) = self.ivars().text.borrow().as_ref() {
            text.ivars().keys.replace(Some(Box::new(keys)));
        }
    }

    /// Runs `left` each time the user leaves the box (Return, Esc, a
    /// click elsewhere), once what changed is saved.
    pub fn set_left(&self, left: impl Fn() + 'static) {
        self.ivars().left.replace(Some(Box::new(left)));
    }

    /// Runs `edited` each time the user changes the text.
    pub fn set_edited(&self, edited: impl Fn() + 'static) {
        self.ivars().edited.replace(Some(Box::new(edited)));
    }

    /// Makes it a box that sends: Return runs `submit` with the text (not
    /// empty once trimmed) and empties the box, which keeps the keyboard;
    /// leaving it keeps what was typed and sends nothing.
    pub fn set_submit(&self, submit: impl Fn(String) + 'static) {
        let weak = objc2::rc::Weak::new(self);
        let send = move || {
            let Some(field) = weak.load() else {
                return;
            };
            let text = field.text();
            if text.trim().is_empty() {
                return;
            }
            field.ivars().saved.replace(String::new());
            field.set_text("");
            submit(text);
        };
        if let Some(text) = self.ivars().text.borrow().as_ref() {
            text.ivars().submit.replace(Some(Box::new(send)));
        }
        // Leaving it sends nothing: what it saves is nobody's.
        self.ivars().save.replace(None);
    }

    /// Writes `value` and presses Return, as typing it would: for tests
    /// and snapshots of a box that sends.
    pub fn submit_text(&self, value: &str) {
        self.set_text(value);
        if let Some(text) = self.ivars().text.borrow().as_ref()
            && let Some(submit) = text.ivars().submit.borrow().as_ref()
        {
            submit();
        }
    }

    /// What it shows while empty, and VoiceOver's name for it.
    pub fn set_placeholder(&self, placeholder: &str) {
        if *self.ivars().placeholder_text.borrow() == placeholder {
            return;
        }
        self.ivars()
            .placeholder_text
            .replace(placeholder.to_string());
        if let Some(text) = self.ivars().text.borrow().as_ref() {
            let words = NSString::from_str(placeholder);
            text.setAccessibilityPlaceholderValue(Some(&words));
            text.setAccessibilityLabel(Some(&words));
        }
        self.restyle();
    }

    /// Shows `value` in the box as if typed, sending nothing: for snapshots.
    pub fn type_text(&self, value: &str) {
        self.set_text(value);
    }

    /// The paper it sits on (see [`Surface`]).
    /// Drawn as part of the card it sits on (a panel's editor): the card's
    /// `paper` inside a quiet edge, alike in light and dark.
    pub fn set_on_card(&self) {
        self.ivars().on_card.set(true);
        self.restyle();
        self.layout_parts();
    }

    pub fn set_surface(&self, surface: Surface) {
        self.ivars().surface.set(surface);
        self.restyle();
    }

    pub fn text(&self) -> String {
        self.ivars()
            .text
            .borrow()
            .as_ref()
            .map_or_else(String::new, |text| {
                if text.ivars().secret.get() {
                    String::from_utf16_lossy(&text.ivars().real.borrow())
                } else {
                    text.string().to_string()
                }
            })
    }

    /// What is typed never shows: a dot per character, with no way to
    /// show it, and nothing to undo back into view. For a box of one
    /// line (an API key).
    pub fn set_secret(&self) {
        if let Some(text) = self.ivars().text.borrow().as_ref() {
            text.ivars().secret.set(true);
            text.setAllowsUndo(false);
        }
        let held = self.text();
        self.set_text(&held);
    }

    /// Whether what is typed in it never shows.
    pub fn is_secret(&self) -> bool {
        self.ivars()
            .text
            .borrow()
            .as_ref()
            .is_some_and(|text| text.ivars().secret.get())
    }

    /// What the box shows (dots for a secret): for tests and snapshots.
    pub fn shown_text(&self) -> String {
        self.ivars()
            .text
            .borrow()
            .as_ref()
            .map_or_else(String::new, |text| text.string().to_string())
    }

    /// The user is typing in it (it has the keyboard).
    pub fn is_editing(&self) -> bool {
        self.ivars().flags.get().focused
    }

    /// Shows `value` as the saved text, unless the user is typing in it.
    pub fn set_value(&self, value: &str) {
        if self.ivars().flags.get().focused {
            return;
        }
        self.ivars().saved.replace(value.to_string());
        if self.text() != value {
            self.set_text(value);
        }
    }

    /// Puts the caret in the text.
    pub fn focus(&self) {
        if let (Some(window), Some(text)) = (self.window(), self.ivars().text.borrow().as_ref()) {
            window.makeFirstResponder(Some(text));
        }
    }

    /// Shows `state` at once and keeps it: for snapshots.
    #[allow(dead_code)]
    pub fn show(&self, state: State) {
        self.ivars().flags.set(Flags::showing(state));
        self.apply(false);
    }

    /// Writes `value` and saves it, as typing it then Return would: for
    /// snapshots.
    pub fn write_and_save(&self, value: &str) {
        self.set_text(value);
        self.layout_parts();
        self.done();
    }

    fn set_text(&self, value: &str) {
        if let Some(text) = self.ivars().text.borrow().as_ref() {
            if text.ivars().secret.get() {
                let mut real = Vec::new();
                let (dots, _) = type_over(&mut real, (0, 0), value);
                text.ivars().real.replace(real);
                text.setString(&NSString::from_str(&dots));
            } else {
                text.setString(&NSString::from_str(value));
            }
        }
        self.show_placeholder();
    }

    /// The user left the box: saves what changed.
    fn done(&self) {
        let text = self.text();
        if *self.ivars().saved.borrow() == text {
            return;
        }
        self.ivars().saved.replace(text.clone());
        if let Some(save) = self.ivars().save.borrow().as_ref() {
            save(text);
        }
    }

    fn show_placeholder(&self) {
        let empty = self.text().is_empty();
        if let Some(line) = self.ivars().placeholder.borrow().as_ref() {
            skin::quietly(|| line.layer.setHidden(!empty));
        }
    }

    fn update(&self, change: impl FnOnce(&mut Flags)) {
        let mut flags = self.ivars().flags.get();
        change(&mut flags);
        if flags != self.ivars().flags.get() {
            self.ivars().flags.set(flags);
            self.apply(true);
        }
    }

    /// A box neither lifts nor squashes: the caret's target must not move
    /// under the pointer. Focus rings it; disabled dims it.
    fn apply(&self, animated: bool) {
        let palette = palette::for_view(self);
        let flags = self.ivars().flags.get();
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            // No ring: the hairline turns accent instead.
            let ringless = Flags {
                focused: false,
                ..flags
            };
            skin.show(ringless, Motion::STILL, palette.mode, animated);
            let (token, strength) =
                chat_field::box_hairline(palette.mode, flags.focused, self.ivars().on_card.get());
            skin.paint_edge(&palette.rgb(token).cg_alpha(strength));
        }
        if let Some(scroll) = self.ivars().scroll.borrow().as_ref() {
            scroll.setAlphaValue(if flags.disabled { 0.5 } else { 1.0 });
        }
    }

    /// Its edge inside: a 1 pt hairline, colored as [`TextBox::apply`]
    /// says.
    fn edge(&self, _mode: Mode) -> Edge {
        Edge {
            color: Token::Ink2,
            gap: -HAIRLINE,
            width: HAIRLINE,
        }
    }

    fn layout_parts(&self) {
        let bounds = self.bounds();
        let palette = palette::for_view(self);
        let radii =
            Radii::of(PebbleSize::M, Variant::C).fitted(bounds.size.width, bounds.size.height);
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            let bare = self.ivars().bare.get().is_some();
            let edge = (!bare).then(|| self.edge(palette.mode));
            skin.shape(bounds, bounds, radii, None, edge);
            skin.set_unboxed(bare);
        }
        let pad_x = if self.ivars().bare.get().is_some() {
            0.0
        } else {
            PAD_X
        };
        let width = (bounds.size.width - 2.0 * pad_x).max(0.0);
        let pad_y = self.pad_y();
        let text_frame = NSRect::new(
            NSPoint::new(pad_x, pad_y),
            NSSize::new(width, (bounds.size.height - 2.0 * pad_y).max(0.0)),
        );
        if let Some(scroll) = self.ivars().scroll.borrow().as_ref() {
            scroll.setFrame(text_frame);
        }
        if let Some(text) = self.ivars().text.borrow().as_ref() {
            if self.ivars().lines == 1 {
                // At least the box's width, longer with a long name.
                text.setMinSize(NSSize::new(width, text_frame.size.height));
                text.sizeToFit();
            } else {
                let content = text.frame();
                text.setFrameSize(NSSize::new(width, content.size.height));
            }
        }
        if let Some(line) = self.ivars().placeholder.borrow_mut().as_mut() {
            line.limit(width);
            // The first line's middle, from the top (y-up).
            let line_height = self.text_style().line_height;
            line.place(pad_x, bounds.size.height - pad_y - line_height / 2.0);
        }
        self.apply(false);
    }

    fn restyle(&self) {
        let palette = palette::for_view(self);
        let bare = self.ivars().bare.get();
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            let fill = if self.ivars().on_card.get() {
                Token::Paper
            } else {
                self.ivars().surface.get().quiet_fill()
            };
            skin.paint(&palette, fill, None, Some(self.edge(palette.mode)));
            // Bare: the writing alone, on the paper under it.
            skin.set_unboxed(bare.is_some());
        }
        let style = self.text_style();
        if let Some(text) = self.ivars().text.borrow().as_ref() {
            let ink = palette.ns(bare.map_or(Token::Ink, |bare| bare.ink));
            text.setFont(Some(&style.font()));
            text.setTextColor(Some(&ink));
            text.setInsertionPointColor(Some(&ink));
            let attributes = style.paragraph_attributes(&ink);
            // SAFETY: the dictionary holds a font, a color and a paragraph style.
            unsafe { text.setTypingAttributes(&attributes) };
            // SAFETY: the text view's own storage, changed on the main thread.
            if let Some(storage) = unsafe { text.textStorage() } {
                let all = objc2_foundation::NSRange::new(0, storage.length());
                // SAFETY: the same attributes, over the whole text.
                unsafe { storage.setAttributes_range(Some(&attributes), all) };
            }
        }
        let placeholder = self.ivars().placeholder_text.borrow().clone();
        if let Some(line) = self.ivars().placeholder.borrow_mut().as_mut() {
            line.set(
                &placeholder,
                &palette,
                bare.map_or(Token::Hint, |bare| bare.hint),
            );
        }
        self.show_placeholder();
        self.layout_parts();
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin::set_scale(&skin.body, skin::backing_scale(self));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    fn held(real: &[u16]) -> String {
        String::from_utf16_lossy(real)
    }

    #[test]
    fn a_secret_keeps_what_is_typed_and_shows_a_dot_for_each_unit() {
        let mut real = Vec::new();
        // Pasted whole, a line break and blanks around it let go.
        let (dots, caret) = type_over(&mut real, (0, 0), "  sk-abc123\n");
        assert_eq!(held(&real), "sk-abc123");
        assert_eq!(dots, DOT.repeat(9));
        assert_eq!(caret, 9);
        assert!(!dots.contains("sk"), "nothing of the key in what shows");
        // Typed at the end, one character at a time.
        let (dots, caret) = type_over(&mut real, (9, 0), "X");
        assert_eq!(
            (held(&real).as_str(), dots.as_str(), caret),
            ("sk-abc123X", DOT, 10)
        );
        // A selection typed over, in the middle.
        let (dots, caret) = type_over(&mut real, (3, 3), "ZZ");
        assert_eq!(held(&real), "sk-ZZ123X");
        assert_eq!((dots, caret), (DOT.repeat(2), 5));
        // Backspace: a range replaced by nothing.
        let (dots, caret) = type_over(&mut real, (8, 1), "");
        assert_eq!(
            (held(&real).as_str(), dots.as_str(), caret),
            ("sk-ZZ123", "", 8)
        );
        // Everything selected and cut.
        type_over(&mut real, (0, 8), "");
        assert!(real.is_empty());
    }

    #[test]
    fn a_secret_counts_as_the_view_does_and_never_reaches_past_its_end() {
        // A character of two UTF-16 units is two dots: the view's ranges
        // and what is held stay in step.
        let mut real = Vec::new();
        let (dots, caret) = type_over(&mut real, (0, 0), "a\u{1f600}b");
        assert_eq!(real, units("a\u{1f600}b"));
        assert_eq!((dots, caret), (DOT.repeat(4), 4));
        // A range past the end is kept inside what is held.
        let (_, caret) = type_over(&mut real, (10, 5), "z");
        assert_eq!(held(&real), "a\u{1f600}bz");
        assert_eq!(caret, 5);
        let (_, caret) = type_over(&mut real, (3, 50), "");
        assert_eq!((held(&real).as_str(), caret), ("a\u{1f600}", 3));
    }
}
