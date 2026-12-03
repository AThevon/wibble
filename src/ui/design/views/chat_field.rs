//! The field a conversation is written in (the Talk place, the pocket's
//! Ask field, the chat in the pocket): a soft filled pebble, its
//! surface's quiet paper with a 1 pt hairline inside (a faint `ink2`),
//! the hairline turning `accent` while it has the keyboard, never a ring
//! nor a thick rim. Its send button sits at its end, on the last line,
//! dimmed while the field is empty. The placeholder is in `hint`. It
//! grows with what is written, up to [`MAX_LINES`] lines, then scrolls.
//!
//! Return sends (the text, trimmed, not empty) and keeps the keyboard;
//! Shift or Option and Return break the line; Esc leaves a field holding
//! text, and goes on to the window (which closes) from an empty one; Tab
//! moves on. The text is an AppKit text view with nothing of its own
//! drawn; the field draws the rest in layers.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSBorderType, NSEvent, NSEventModifierFlags, NSFocusRingType, NSScrollView,
    NSScrollerStyle, NSTextView, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::CAShapeLayer;

use super::button::{ButtonContent, ButtonKind, PebbleButton};
use super::skin::{self, Line, Surface};
use crate::ui::design::icons::Icon;
use crate::ui::design::palette::{self, Mode, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::{Role, TextStyle};

/// The most lines it grows to before its text scrolls.
pub const MAX_LINES: usize = 4;
/// Its hairline: 1 pt, inside its edge.
pub const HAIRLINE: f64 = 1.0;
/// From the edge to the text, on its left.
const PAD_X: f64 = space::M + space::XXS;
/// Between the text and the send button, and from the button to the edge.
const BUTTON_GAP: f64 = space::XS;
const BUTTON_END: f64 = space::XS + space::XXS;
/// How strong the hairline is at rest and under the pointer, in light and
/// dark: a faint `ink2`, enough to say where the field ends.
const REST: (f64, f64) = (0.16, 0.20);
const HOVER: (f64, f64) = (0.30, 0.34);

/// The hairline's color and strength for a field in `mode`, focused or
/// hovered: `accent` whole while it has the keyboard, else a faint
/// `ink2`. Pure.
pub fn hairline(mode: Mode, focused: bool, hovered: bool) -> (Token, f64) {
    let pick = |(light, dark): (f64, f64)| if mode == Mode::Dark { dark } else { light };
    if focused {
        (Token::Accent, 1.0)
    } else if hovered {
        (Token::Ink2, pick(HOVER))
    } else {
        (Token::Ink2, pick(REST))
    }
}

/// The hairline of a settings text box ([`hairline`]'s), or of one drawn
/// as part of the card it sits on (`on_card`, a panel's editor): its fill
/// is the card's, so its hairline at rest is a little stronger. Pure.
pub fn box_hairline(mode: Mode, focused: bool, on_card: bool) -> (Token, f64) {
    match hairline(mode, focused, false) {
        (Token::Ink2, _) if on_card => (Token::Ink2, if mode == Mode::Dark { 0.55 } else { 0.5 }),
        each => each,
    }
}

/// How many lines a field shows for a text of `lines` lines: one at least,
/// [`MAX_LINES`] at most. Pure.
pub fn shown_lines(lines: usize) -> usize {
    lines.clamp(1, MAX_LINES)
}

/// A field's height for `lines` lines of `line_height`: one line is as
/// tall as a button (36 pt), more lines add theirs. Pure.
pub fn height_for(lines: usize, line_height: f64) -> f64 {
    let lines = shown_lines(lines) as f64;
    let one = space::HEIGHT_M;
    (one + (lines - 1.0) * line_height).round()
}

/// Told whether the text has the keyboard.
type Focused = dyn Fn(bool);
/// Told what was sent.
type Submit = dyn Fn(String);
/// Told the field's new height.
type Grown = dyn Fn(f64);

#[derive(Default)]
pub struct ChatTextIvars {
    changed: RefCell<Option<Box<dyn Fn()>>>,
    focused: RefCell<Option<Box<Focused>>>,
    submit: RefCell<Option<Box<dyn Fn()>>>,
}

define_class!(
    /// The field's text: Return sends, Shift or Option and Return break
    /// the line, Esc leaves it (and goes on when it is empty).
    #[unsafe(super(NSTextView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleChatText"]
    #[ivars = ChatTextIvars]
    pub struct ChatText;

    impl ChatText {
        #[unsafe(method(didChangeText))]
        fn did_change_text(&self) {
            // SAFETY: forwards to NSTextView, which posts its notifications.
            unsafe { msg_send![super(self), didChangeText] }
            if let Some(changed) = self.ivars().changed.borrow().as_ref() {
                changed();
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

        #[unsafe(method(insertNewline:))]
        fn insert_newline(&self, sender: Option<&AnyObject>) {
            let breaks = NSEvent::modifierFlags_class()
                .intersects(NSEventModifierFlags::Shift | NSEventModifierFlags::Option);
            if breaks {
                // SAFETY: forwards to NSTextView, which inserts a line break.
                unsafe { msg_send![super(self), insertNewline: sender] }
            } else if let Some(submit) = self.ivars().submit.borrow().as_ref() {
                submit();
            }
        }

        #[unsafe(method(cancelOperation:))]
        fn cancel_operation(&self, sender: Option<&AnyObject>) {
            let empty = self.string().length() == 0;
            if let Some(window) = self.window() {
                window.makeFirstResponder(None);
                if empty {
                    // SAFETY: every responder answers `cancelOperation:`.
                    let _: () = unsafe { msg_send![&*window, cancelOperation: sender] };
                }
            }
        }
    }
);

impl ChatText {
    fn blank(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ChatTextIvars::default());
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: NSTextView's initializer, called once on a fresh allocation.
        let text: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        text
    }
}

pub struct ChatFieldIvars {
    surface: Cell<Surface>,
    style: Cell<TextStyle>,
    focused: Cell<bool>,
    hovered: Cell<bool>,
    /// Shown focused whatever the keyboard: for snapshots.
    pinned: Cell<Option<bool>>,
    /// Its hairline drawn at rest too (else only under the pointer and
    /// with the keyboard: a field alone in its own pebble).
    rest_edge: Cell<bool>,
    /// The lines the text takes now (one at least).
    lines: Cell<usize>,
    placeholder_text: RefCell<String>,
    /// Shorter ways to say the placeholder, shown in its place, the first
    /// that fits, when it does not fit the field whole.
    shorter: RefCell<Vec<String>>,
    /// The placeholder as drawn now: the whole or a shorter one.
    shown: RefCell<String>,
    fill: Retained<CAShapeLayer>,
    edge: Retained<CAShapeLayer>,
    placeholder: RefCell<Option<Line>>,
    scroll: RefCell<Option<Retained<NSScrollView>>>,
    text: RefCell<Option<Retained<ChatText>>>,
    send: RefCell<Option<Retained<PebbleButton>>>,
    submit: RefCell<Option<Box<Submit>>>,
    /// Told the field's new height when it grows or shrinks.
    grown: RefCell<Option<Box<Grown>>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleChatField"]
    #[ivars = ChatFieldIvars]
    pub struct ChatField;

    impl ChatField {
        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, _event: &NSEvent) {
            // A click on the padding still puts the caret in the text.
            self.focus();
        }

        #[unsafe(method(mouseEntered:))]
        fn mouse_entered(&self, _event: &NSEvent) {
            self.ivars().hovered.set(true);
            self.paint();
        }

        #[unsafe(method(mouseExited:))]
        fn mouse_exited(&self, _event: &NSEvent) {
            self.ivars().hovered.set(false);
            self.paint();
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

impl ChatField {
    /// A field `width` wide, one line tall, showing `placeholder` while
    /// empty (VoiceOver's name for it too); its send button says `send`.
    pub fn new(mtm: MainThreadMarker, width: f64, placeholder: &str, send: &str) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ChatFieldIvars {
            surface: Cell::new(Surface::Paper),
            style: Cell::new(Role::Body.style()),
            focused: Cell::new(false),
            hovered: Cell::new(false),
            pinned: Cell::new(None),
            rest_edge: Cell::new(true),
            lines: Cell::new(1),
            placeholder_text: RefCell::new(placeholder.to_string()),
            shorter: RefCell::new(Vec::new()),
            shown: RefCell::new(String::new()),
            fill: CAShapeLayer::new(),
            edge: CAShapeLayer::new(),
            placeholder: RefCell::new(None),
            scroll: RefCell::new(None),
            text: RefCell::new(None),
            send: RefCell::new(None),
            submit: RefCell::new(None),
            grown: RefCell::new(None),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, space::HEIGHT_M));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let field: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        field.setWantsLayer(true);
        if let Some(layer) = field.layer() {
            layer.addSublayer(&field.ivars().fill);
            layer.addSublayer(&field.ivars().edge);
        }
        // SAFETY: Core Animation's fill rule constants are immutable statics.
        field
            .ivars()
            .edge
            .setFillRule(unsafe { objc2_quartz_core::kCAFillRuleEvenOdd });
        let line = Line::new(field.ivars().style.get());
        if let Some(layer) = field.layer() {
            layer.addSublayer(&line.layer);
        }
        field.ivars().placeholder.replace(Some(line));

        let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), frame);
        scroll.setDrawsBackground(false);
        scroll.setBorderType(NSBorderType::NoBorder);
        scroll.setHasVerticalScroller(true);
        scroll.setAutohidesScrollers(true);
        scroll.setScrollerStyle(NSScrollerStyle::Overlay);
        let text = ChatText::blank(mtm);
        text.setFocusRingType(NSFocusRingType::None);
        text.setRichText(false);
        text.setAllowsUndo(true);
        text.setDrawsBackground(false);
        text.setTextContainerInset(NSSize::new(0.0, 0.0));
        text.setVerticallyResizable(true);
        text.setHorizontallyResizable(false);
        text.setMaxSize(NSSize::new(f64::MAX, f64::MAX));
        // SAFETY: the text view made its own container and keeps it.
        if let Some(container) = unsafe { text.textContainer() } {
            container.setLineFragmentPadding(0.0);
            container.setWidthTracksTextView(true);
        }
        text.setAccessibilityLabel(Some(&NSString::from_str(placeholder)));
        text.setAccessibilityPlaceholderValue(Some(&NSString::from_str(placeholder)));
        scroll.setDocumentView(Some(&text));
        field.addSubview(&scroll);

        let button = PebbleButton::new(
            mtm,
            ButtonKind::Send,
            ButtonContent {
                label: String::new(),
                icon: Some(Icon::Send),
                count: None,
            },
        );
        button.set_compact(true);
        button.set_spoken(Some(send));
        button.setToolTip(Some(&NSString::from_str(send)));
        button.setFrameSize(NSSize::new(
            button.fitting_width(),
            ButtonKind::Send.view_height(),
        ));
        field.addSubview(&button);

        let weak = objc2::rc::Weak::from_retained(&field);
        text.ivars().changed.replace(Some(Box::new({
            let weak = weak.clone();
            move || {
                if let Some(field) = weak.load() {
                    field.text_changed();
                }
            }
        })));
        text.ivars().focused.replace(Some(Box::new({
            let weak = weak.clone();
            move |focused| {
                if let Some(field) = weak.load() {
                    field.ivars().focused.set(focused);
                    field.paint();
                }
            }
        })));
        text.ivars().submit.replace(Some(Box::new({
            let weak = weak.clone();
            move || {
                if let Some(field) = weak.load() {
                    field.send();
                }
            }
        })));
        button.set_action(move || {
            if let Some(field) = weak.load() {
                field.send();
            }
        });
        field.ivars().scroll.replace(Some(scroll));
        field.ivars().text.replace(Some(text));
        field.ivars().send.replace(Some(button));
        skin::track_pointer(&field, false);
        palette::watch(&*field, Self::restyle);
        field.restyle();
        field
    }

    /// Runs `submit` with the text (trimmed, not empty) on Return or the
    /// send button; the field empties and keeps the keyboard.
    pub fn set_submit(&self, submit: impl Fn(String) + 'static) {
        self.ivars().submit.replace(Some(Box::new(submit)));
    }

    /// Runs `grown` with the field's new height each time it changes.
    pub fn set_grown(&self, grown: impl Fn(f64) + 'static) {
        self.ivars().grown.replace(Some(Box::new(grown)));
    }

    /// The paper it sits on: it takes the other one as its fill.
    pub fn set_surface(&self, surface: Surface) {
        if self.ivars().surface.replace(surface) != surface {
            self.paint();
        }
    }

    /// Without its hairline at rest: a field that is all its pebble holds
    /// (the pocket's Ask field) needs no second frame inside the first.
    pub fn set_rest_edge(&self, shown: bool) {
        if self.ivars().rest_edge.replace(shown) != shown {
            self.paint();
        }
    }

    /// Writes in `style` (the pocket's compact chat writes small).
    pub fn set_style(&self, style: TextStyle) {
        if self.ivars().style.get() != style {
            self.ivars().style.set(style);
            if let Some(line) = self.ivars().placeholder.borrow_mut().as_mut() {
                line.style = style;
            }
            self.restyle();
            self.text_changed();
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

    /// Shorter ways to say the placeholder ("Ask Wibble"), tried in order
    /// when it does not fit the field whole (a compact pocket's chat): the
    /// first that fits shows, the shortest cut if none does. VoiceOver
    /// still reads the whole one.
    pub fn set_placeholder_shorter(&self, shorter: &[String]) {
        if *self.ivars().shorter.borrow() == shorter {
            return;
        }
        self.ivars().shorter.replace(shorter.to_vec());
        self.restyle();
    }

    /// The placeholder to draw in `width`: the whole one, else the first
    /// shorter one that fits.
    fn placeholder_for(&self, width: f64) -> String {
        let whole = self.ivars().placeholder_text.borrow().clone();
        let shorter = self.ivars().shorter.borrow();
        let style = self.ivars().style.get();
        let color = objc2_app_kit::NSColor::blackColor();
        let measure = |text: &str| {
            objc2_app_kit::NSAttributedStringNSStringDrawing::size(&*style.attributed(text, &color))
                .width
                .ceil()
        };
        let mut all = vec![whole];
        all.extend(shorter.iter().cloned());
        let at = first_fitting(&all, width, measure);
        all.swap_remove(at)
    }

    /// The send button's spoken name and tooltip.
    pub fn set_send_words(&self, send: &str) {
        if let Some(button) = self.ivars().send.borrow().as_ref() {
            button.set_spoken(Some(send));
            button.setToolTip(Some(&NSString::from_str(send)));
        }
    }

    /// Its height for the text it holds now, within [`MAX_LINES`].
    pub fn fitting_height(&self) -> f64 {
        height_for(
            self.ivars().lines.get(),
            self.ivars().style.get().line_height,
        )
    }

    pub fn text(&self) -> String {
        self.ivars()
            .text
            .borrow()
            .as_ref()
            .map_or_else(String::new, |text| text.string().to_string())
    }

    /// The user is writing in it (it has the keyboard).
    pub fn is_editing(&self) -> bool {
        self.ivars().focused.get()
    }

    /// Puts the caret in the text.
    pub fn focus(&self) {
        if let (Some(window), Some(text)) = (self.window(), self.ivars().text.borrow().as_ref()) {
            window.makeFirstResponder(Some(text));
        }
    }

    /// The text view: what takes the keyboard.
    pub fn text_view(&self) -> Option<Retained<NSView>> {
        self.ivars().text.borrow().as_ref().map(|text| {
            Retained::into_super(Retained::into_super(Retained::into_super(text.clone())))
        })
    }

    /// Shows `value` as if typed, sending nothing: for snapshots.
    pub fn type_text(&self, value: &str) {
        if let Some(text) = self.ivars().text.borrow().as_ref() {
            text.setString(&NSString::from_str(value));
        }
        self.text_changed();
    }

    /// Drawn focused (or not) whatever has the keyboard: for snapshots.
    pub fn show_focused(&self, focused: Option<bool>) {
        self.ivars().pinned.set(focused);
        self.paint();
    }

    fn send(&self) {
        let text = self.text();
        if text.trim().is_empty() {
            return;
        }
        if let Some(view) = self.ivars().text.borrow().as_ref() {
            view.setString(&NSString::from_str(""));
        }
        self.text_changed();
        if let Some(submit) = self.ivars().submit.borrow().as_ref() {
            submit(text.trim().to_string());
        }
    }

    /// The text changed: the placeholder, the button and the height follow.
    fn text_changed(&self) {
        let empty = self.text().is_empty();
        if let Some(line) = self.ivars().placeholder.borrow().as_ref() {
            skin::quietly(|| line.layer.setHidden(!empty));
        }
        if let Some(button) = self.ivars().send.borrow().as_ref() {
            button.set_enabled(!self.text().trim().is_empty());
        }
        let before = self.fitting_height();
        self.ivars().lines.set(self.measure_lines());
        let after = self.fitting_height();
        if after != before {
            if let Some(grown) = self.ivars().grown.borrow().as_ref() {
                grown(after);
            } else {
                let width = self.frame().size.width;
                self.setFrameSize(NSSize::new(width, after));
            }
        }
        self.layout_parts();
        if let Some(text) = self.ivars().text.borrow().as_ref() {
            text.scrollRangeToVisible(text.selectedRange());
        }
    }

    /// The lines the text takes at the text's width now.
    fn measure_lines(&self) -> usize {
        let line_height = self.ivars().style.get().line_height;
        let text = self.ivars().text.borrow();
        let Some(text) = text.as_ref() else {
            return 1;
        };
        // SAFETY: the text view's own layout manager and container, read on
        // the main thread.
        let height = unsafe {
            match (text.layoutManager(), text.textContainer()) {
                (Some(layout), Some(container)) => {
                    layout.ensureLayoutForTextContainer(&container);
                    let used = layout.usedRectForTextContainer(&container).size.height;
                    let extra = layout.extraLineFragmentRect().size.height;
                    used + if text.string().length() > 0 {
                        extra
                    } else {
                        0.0
                    }
                }
                _ => line_height,
            }
        };
        ((height / line_height).round() as usize).max(1)
    }

    /// The text's room: from the left padding to the send button.
    fn text_width(&self) -> f64 {
        let button = self
            .ivars()
            .send
            .borrow()
            .as_ref()
            .map_or(0.0, |button| button.frame().size.width);
        (self.bounds().size.width - PAD_X - BUTTON_GAP - button - BUTTON_END).max(0.0)
    }

    fn layout_parts(&self) {
        let bounds = self.bounds();
        let (w, h) = (bounds.size.width, bounds.size.height);
        let radii = Radii::of(PebbleSize::M, Variant::C).fitted(w, h);
        let local = CGRect::new(CGPoint::ZERO, bounds.size);
        skin::quietly(|| {
            self.ivars().fill.setPath(Some(&pebble::path(local, radii)));
            self.ivars()
                .edge
                .setPath(Some(&pebble::ring(local, radii, -HAIRLINE, HAIRLINE)));
        });
        let style = self.ivars().style.get();
        let line_height = style.line_height;
        let shown = shown_lines(self.ivars().lines.get()) as f64;
        // The text block in the middle of the field, its lines whole.
        let pad_y = ((h - shown * line_height) / 2.0).max(0.0);
        let width = self.text_width();
        let text_frame = NSRect::new(
            NSPoint::new(PAD_X, pad_y),
            NSSize::new(width, (h - 2.0 * pad_y).max(0.0)),
        );
        if let Some(scroll) = self.ivars().scroll.borrow().as_ref() {
            scroll.setFrame(text_frame);
        }
        if let Some(text) = self.ivars().text.borrow().as_ref() {
            text.setMinSize(NSSize::new(width, text_frame.size.height));
            let content = text.frame();
            text.setFrameSize(NSSize::new(width, content.size.height));
        }
        if let Some(button) = self.ivars().send.borrow().as_ref() {
            let size = button.frame().size;
            // Where it sits in a field of one line, whatever the lines: at
            // the bottom, beside the last line, where the writing ends;
            // the same in the Talk place and the pocket.
            let one = height_for(1, line_height);
            let y = ((one - size.height) / 2.0).max(0.0).min(h - size.height);
            button.setFrameOrigin(NSPoint::new(
                (w - BUTTON_END - size.width).round(),
                y.round(),
            ));
        }
        let shown = self.placeholder_for(width);
        if *self.ivars().shown.borrow() != shown {
            let palette = palette::for_view(self);
            if let Some(line) = self.ivars().placeholder.borrow_mut().as_mut() {
                line.set(&shown, &palette, Token::Hint);
            }
            self.ivars().shown.replace(shown);
        }
        if let Some(line) = self.ivars().placeholder.borrow_mut().as_mut() {
            line.limit(width);
            line.place(PAD_X, h - pad_y - line_height / 2.0);
        }
    }

    fn paint(&self) {
        let palette = palette::for_view(self);
        let ivars = self.ivars();
        let focused = ivars.pinned.get().unwrap_or(ivars.focused.get());
        let hovered = ivars.hovered.get();
        let (token, strength) = hairline(palette.mode, focused, hovered);
        let strength = if focused || hovered || ivars.rest_edge.get() {
            strength
        } else {
            0.0
        };
        let fill = ivars.surface.get().quiet_fill();
        skin::quietly(|| {
            ivars.fill.setFillColor(Some(&palette.cg(fill)));
            ivars
                .edge
                .setFillColor(Some(&palette.rgb(token).cg_alpha(strength)));
        });
        if let Some(button) = ivars.send.borrow().as_ref() {
            button.set_surface(match fill {
                Token::Paper2 => Surface::Paper2,
                _ => Surface::Paper,
            });
        }
    }

    fn restyle(&self) {
        let palette = palette::for_view(self);
        let style = self.ivars().style.get();
        if let Some(text) = self.ivars().text.borrow().as_ref() {
            let ink = palette.ns(Token::Ink);
            text.setFont(Some(&style.font()));
            text.setTextColor(Some(&ink));
            text.setInsertionPointColor(Some(&palette.ns(Token::Accent)));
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
        let placeholder = self.placeholder_for(self.text_width());
        if let Some(line) = self.ivars().placeholder.borrow_mut().as_mut() {
            line.set(&placeholder, &palette, Token::Hint);
        }
        self.ivars().shown.replace(placeholder);
        self.paint();
        self.text_changed();
        if let Some(layer) = self.layer() {
            skin::set_scale(&layer, skin::backing_scale(self));
        }
    }
}

/// The first of `texts` no wider than `width` as `measure` measures them,
/// else the narrowest (cut with an ellipsis where it is drawn).
fn first_fitting(texts: &[String], width: f64, measure: impl Fn(&str) -> f64) -> usize {
    let widths: Vec<f64> = texts.iter().map(|text| measure(text)).collect();
    widths
        .iter()
        .position(|w| *w <= width)
        .or_else(|| {
            (0..widths.len()).min_by(|a, b| {
                widths[*a]
                    .partial_cmp(&widths[*b])
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        })
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_placeholder_too_long_gives_way_to_a_shorter_one() {
        let letters = |text: &str| 10.0 * text.chars().count() as f64;
        let texts = [
            "Demandez quelque chose à Wibble".to_string(),
            "Demander à Wibble".to_string(),
            "Demander".to_string(),
        ];
        assert_eq!(first_fitting(&texts, 400.0, letters), 0);
        assert_eq!(first_fitting(&texts, 250.0, letters), 1);
        assert_eq!(first_fitting(&texts, 100.0, letters), 2);
        // None fits: the narrowest, cut where it is drawn.
        assert_eq!(first_fitting(&texts, 20.0, letters), 2);
        assert_eq!(first_fitting(&[], 20.0, letters), 0);
    }

    #[test]
    fn it_grows_a_line_at_a_time_up_to_four() {
        let line = Role::Body.style().line_height;
        assert_eq!(height_for(0, line), space::HEIGHT_M);
        assert_eq!(height_for(1, line), space::HEIGHT_M);
        assert_eq!(height_for(2, line), space::HEIGHT_M + line);
        assert_eq!(height_for(4, line), space::HEIGHT_M + 3.0 * line);
        assert_eq!(height_for(9, line), height_for(4, line));
    }

    #[test]
    fn its_hairline_is_faint_at_rest_and_accent_with_the_keyboard() {
        for mode in Mode::ALL {
            let (rest, strength) = hairline(mode, false, false);
            assert_eq!(rest, Token::Ink2);
            assert!(strength < 0.5, "{mode:?}: {strength}");
            let (_, hover) = hairline(mode, false, true);
            assert!(hover > strength);
            assert_eq!(hairline(mode, true, false), (Token::Accent, 1.0));
        }
    }

    #[test]
    fn the_class_registers() {
        use objc2::ClassType;
        assert_eq!(ChatField::class().name().to_str(), Ok("WibbleChatField"));
        assert_eq!(ChatText::class().name().to_str(), Ok("WibbleChatText"));
    }
}
