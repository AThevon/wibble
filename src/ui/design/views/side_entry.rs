//! An entry of a page's side list (docs/design.md), as in a list + detail
//! page: its title, and at the end of its first line an optional state in
//! small `ink2` type ("On"). A title too long for its line goes on to a
//! second one, broken between words where it reads best (no short word
//! alone under a full line), as wide as the selected title's strong type
//! needs, so selecting it never changes its height; a third line when a
//! second is not enough, cut with an ellipsis only past that; every entry
//! of one line is as tall, and each line more a line taller. No fill of its own;
//! hovered it takes the quiet fill, selected an accent tint with its title
//! in `accent` (and the habitat's mark before it, `habitat::Marker`), never
//! a light fill on a dark page. It holds still: no
//! lift, no tilt, the focus ring on its shape. A radio button to
//! VoiceOver: its title and state as its label, selected or not as its
//! value, told when that changes; the keyboard's focus scrolls it into
//! view.
//!
//! The detail view's nav is made of them too: a group's line leads with
//! its icon (`ink2`, `accent` while its group shows), the group shown
//! has its title strong, its pages under it are compact lines, and a
//! line holding something new ends with a `loop` dot. The arrows go
//! to whoever asked for them ([`SideEntry::set_arrows`]).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityPostNotification, NSAccessibilityRadioButtonRole,
    NSAccessibilityValueChangedNotification, NSAttributedStringNSStringDrawing, NSColor, NSCursor,
    NSEvent, NSFocusRingType,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CALayer, CAShapeLayer};

use super::skin::{self, Flags, Line, Motion, Skin, State};
use crate::ui::design::icons::{self, Icon};
use crate::ui::design::palette::{self, Mode, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::{Role, TextStyle};

/// From the entry's edge to its text, and between its title and state.
const PADDING: f64 = space::M;
/// The paw print's middle (it is 7.2 points wide), and how far the selected
/// title steps aside for it: 6 points of pill before it, 4 after.
const PAW_X: f64 = 6.0 + 3.6;
const PAW_INDENT: f64 = 6.0 + 7.2 + 4.0 - PADDING;
/// The sun's middle, 6 points in from the pill's edge, and how far the
/// title steps aside for it (5 points after it).
const SUN_X: f64 = 6.0 + 4.5;
const SUN_INDENT: f64 = 6.0 + 9.0 + 5.0 - PADDING;
/// The sprout's stem, 6 points in from the pill's edge and its left leaf,
/// and how far the title steps aside for it (5 points after it).
const SPROUT_X: f64 = 6.0 + 4.6;
const SPROUT_INDENT: f64 = 6.0 + 9.6 + 5.0 - PADDING;
const STATE_GAP: f64 = space::S;
/// The accent tint of the selected entry, in light and dark (more under
/// the pointer or a press).
const TINT: [f64; 2] = [0.12, 0.2];
const TINT_MORE: f64 = 0.05;
/// A compact line (a page under its group in the nav).
const COMPACT: f64 = 30.0;
/// Between a line's icon and its title.
const ICON_GAP: f64 = space::S + space::XXS;
/// The arrows' virtual key codes.
const DOWN: u16 = 125;
const UP: u16 = 126;

/// What the arrows up and down run, when someone asked.
type Arrows = RefCell<Option<Rc<dyn Fn(isize)>>>;

pub struct SideEntryIvars {
    title: RefCell<String>,
    state: RefCell<Option<String>>,
    selected: Cell<bool>,
    variant: Cell<Variant>,
    flags: Cell<Flags>,
    action: RefCell<Option<Rc<dyn Fn()>>>,
    skin: RefCell<Option<Skin>>,
    tint: Retained<CAShapeLayer>,
    /// The habitat's mark of the selected entry (`habitat::Marker`).
    marker: Retained<CAShapeLayer>,
    title_line: RefCell<Line>,
    /// The title's second line, when it takes two, and its third, when a
    /// second is not enough.
    rest_line: RefCell<Line>,
    third_line: RefCell<Line>,
    state_line: RefCell<Line>,
    /// The icon leading the line, and its layer.
    icon: RefCell<Option<(Icon, Retained<CALayer>)>>,
    /// Compact (a page under its group), its title stepped in this far,
    /// its title strong (the group shown).
    compact: Cell<bool>,
    indent: Cell<f64>,
    open: Cell<bool>,
    /// Something new waits there: a `loop` dot at the line's end.
    waiting: Cell<bool>,
    /// What VoiceOver adds to its name while something waits ("new
    /// answer"); empty for nothing.
    waiting_words: RefCell<String>,
    dot: Retained<CAShapeLayer>,
    /// What the arrows up and down do (-1, 1), when someone asked.
    arrows: Arrows,
}

define_class!(
    #[unsafe(super(objc2_app_kit::NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleSideEntry"]
    #[ivars = SideEntryIvars]
    pub struct SideEntry;

    impl SideEntry {
        // The keyboard's focus only, as a pebble button's.
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            !self.ivars().flags.get().disabled && !super::button::clicking(self.mtm())
        }

        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            self.update(|flags| flags.focused = true);
            // Tabbed to further down the list: it scrolls into view.
            self.scrollRectToVisible(self.bounds());
            true
        }

        #[unsafe(method(resignFirstResponder))]
        fn resign_first_responder(&self) -> bool {
            self.update(|flags| flags.focused = false);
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
            let inside = self.contains(event);
            self.update(|flags| flags.pressed = inside);
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            let inside = self.contains(event);
            self.update(|flags| flags.pressed = false);
            if inside {
                self.fire();
            }
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let keys = event.charactersIgnoringModifiers().map(|keys| keys.to_string());
            let arrows = self.ivars().arrows.borrow().clone();
            let by = match event.keyCode() {
                UP => Some(-1),
                DOWN => Some(1),
                _ => None,
            };
            if let (Some(arrows), Some(by)) = (arrows, by) {
                arrows(by);
            } else if matches!(keys.as_deref(), Some(" " | "\r")) {
                self.update(|flags| flags.pressed = true);
            } else {
                // SAFETY: forwards the event to NSView, which passes it up the responder chain.
                unsafe { msg_send![super(self), keyDown: event] }
            }
        }

        #[unsafe(method(keyUp:))]
        fn key_up(&self, event: &NSEvent) {
            if self.ivars().flags.get().pressed {
                self.update(|flags| flags.pressed = false);
                self.fire();
            } else {
                // SAFETY: forwards the event to NSView.
                unsafe { msg_send![super(self), keyUp: event] }
            }
        }

        #[unsafe(method(resetCursorRects))]
        fn reset_cursor_rects(&self) {
            self.addCursorRect_cursor(self.bounds(), &NSCursor::pointingHandCursor());
        }

        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, size: NSSize) {
            // SAFETY: forwards the size to NSView.
            unsafe { msg_send![super(self), setFrameSize: size] }
            self.layout_entry();
        }

        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing_changed(&self) {
            self.rescale();
        }

        #[unsafe(method(accessibilityPerformPress))]
        fn accessibility_press(&self) -> bool {
            self.fire();
            true
        }

        #[unsafe(method_id(accessibilityLabel))]
        fn accessibility_label(&self) -> Option<Retained<NSString>> {
            let ivars = self.ivars();
            let title = ivars.title.borrow();
            let mut label = match ivars.state.borrow().as_deref() {
                Some(state) => format!("{title}, {state}"),
                None => title.clone(),
            };
            let words = ivars.waiting_words.borrow();
            if ivars.waiting.get() && !words.is_empty() {
                label.push_str(", ");
                label.push_str(&words);
            }
            Some(NSString::from_str(&label))
        }

        // A radio button's value: 1 for the one selected.
        #[unsafe(method_id(accessibilityValue))]
        fn accessibility_value(&self) -> Option<Retained<AnyObject>> {
            let selected = NSNumber::new_bool(self.ivars().selected.get());
            Some(Retained::into_super(Retained::into_super(Retained::into_super(selected))))
        }

        #[unsafe(method(isAccessibilitySelected))]
        fn accessibility_selected(&self) -> bool {
            self.ivars().selected.get()
        }
    }
);

impl SideEntry {
    /// An entry titled `title`, with `state` at its end if any, `width` wide.
    pub fn new(
        mtm: MainThreadMarker,
        title: &str,
        state: Option<&str>,
        width: f64,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(SideEntryIvars {
            title: RefCell::new(title.to_string()),
            state: RefCell::new(state.map(str::to_string)),
            selected: Cell::new(false),
            variant: Cell::new(Variant::A),
            flags: Cell::new(Flags::default()),
            action: RefCell::new(None),
            skin: RefCell::new(None),
            tint: CAShapeLayer::new(),
            marker: CAShapeLayer::new(),
            title_line: RefCell::new(Line::new(Role::Body.style())),
            rest_line: RefCell::new(Line::new(Role::Body.style())),
            third_line: RefCell::new(Line::new(Role::Body.style())),
            state_line: RefCell::new(Line::new(Role::Small.style())),
            icon: RefCell::new(None),
            compact: Cell::new(false),
            indent: Cell::new(0.0),
            open: Cell::new(false),
            waiting: Cell::new(false),
            waiting_words: RefCell::new(String::new()),
            dot: CAShapeLayer::new(),
            arrows: RefCell::new(None),
        });
        let size = NSSize::new(width, Self::height());
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), size);
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let entry: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        entry.setFocusRingType(NSFocusRingType::None);
        let skin = Skin::new(&entry);
        // Its own fill is the tint, under the text and over the hidden one.
        skin.set_bare(true);
        let ivars = entry.ivars();
        skin.body.insertSublayer_atIndex(&ivars.tint, 1);
        skin.body.addSublayer(&ivars.marker);
        skin.body.addSublayer(&ivars.title_line.borrow().layer);
        skin.body.addSublayer(&ivars.rest_line.borrow().layer);
        skin.body.addSublayer(&ivars.third_line.borrow().layer);
        skin.body.addSublayer(&ivars.state_line.borrow().layer);
        let dot = CGRect::new(CGPoint::ZERO, CGSize::new(space::DOT, space::DOT));
        ivars.dot.setBounds(dot);
        ivars
            .dot
            .setPath(Some(&pebble::path(dot, Radii::uniform(space::DOT / 2.0))));
        ivars.dot.setHidden(true);
        skin.body.addSublayer(&ivars.dot);
        ivars.skin.replace(Some(skin));
        entry.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        entry.setAccessibilityRole(Some(unsafe { NSAccessibilityRadioButtonRole }));
        skin::track_pointer(&entry, false);
        palette::watch(&*entry, Self::restyle);
        entry.restyle();
        entry.fit(width);
        entry
    }

    /// The height of an entry of one line, with a state or without.
    pub fn height() -> f64 {
        space::HEIGHT_M
    }

    /// The height of an entry of `lines` lines of title (one to three).
    pub fn height_of(lines: usize) -> f64 {
        Self::height() + (lines.clamp(1, 3) - 1) as f64 * Role::Body.style().line_height
    }

    /// Lays it out `width` wide, its title on one line or two; returns its
    /// height, which it takes.
    pub fn fit(&self, width: f64) -> f64 {
        let (_, rest, third) = self.split(width);
        let lines = 1 + usize::from(rest.is_some()) + usize::from(third.is_some());
        let height = if self.ivars().compact.get() {
            COMPACT + (lines - 1) as f64 * Role::Body.style().line_height
        } else {
            Self::height_of(lines)
        };
        self.setFrameSize(NSSize::new(width, height));
        height
    }

    /// An icon leading its title (a group of the nav), or none.
    pub fn set_icon(&self, icon: Option<Icon>) {
        let ivars = self.ivars();
        if ivars.icon.borrow().as_ref().map(|(each, _)| *each) == icon {
            return;
        }
        if let Some((_, old)) = ivars.icon.take() {
            old.removeFromSuperlayer();
        }
        if let (Some(icon), Some(skin)) = (icon, ivars.skin.borrow().as_ref()) {
            let palette = palette::for_view(self);
            let layer = icon.layer(space::ICON_M, palette.rgb(Token::Ink2));
            skin.body.addSublayer(&layer);
            ivars.icon.replace(Some((icon, layer)));
        }
        self.restyle();
    }

    /// Compact (a page under its group, 30 points), its title stepped
    /// `indent` in: under its group's title.
    pub fn set_compact(&self, compact: bool, indent: f64) {
        self.ivars().compact.set(compact);
        self.ivars().indent.set(indent);
        self.restyle();
    }

    /// Its title strong: the group shown, whose pages are under it.
    pub fn set_open(&self, open: bool) {
        if self.ivars().open.replace(open) != open {
            self.restyle();
        }
    }

    /// A `loop` dot at its end while something new waits there, and
    /// `words` after its name to VoiceOver ("new answer"), which hears
    /// the change.
    pub fn set_waiting(&self, waiting: bool, words: &str) {
        self.ivars().waiting_words.replace(words.to_string());
        if self.ivars().waiting.replace(waiting) != waiting {
            self.restyle();
            let element: &objc2::runtime::AnyObject = self.as_ref();
            // SAFETY: a view is an accessibility element; the notification
            // is one of AppKit's constants.
            unsafe {
                objc2_app_kit::NSAccessibilityPostNotification(
                    element,
                    objc2_app_kit::NSAccessibilityTitleChangedNotification,
                );
            }
        }
    }

    /// Runs `arrows(-1)` on the arrow up and `arrows(1)` on the arrow down
    /// while it has the keyboard.
    pub fn set_arrows(&self, arrows: Rc<dyn Fn(isize)>) {
        self.ivars().arrows.replace(Some(arrows));
    }

    /// Before its title: its padding, its step in and its icon.
    fn lead(&self) -> f64 {
        let ivars = self.ivars();
        let icon = if ivars.icon.borrow().is_some() {
            space::ICON_M + ICON_GAP
        } else {
            0.0
        };
        ivars.indent.get() + icon
    }

    /// The width its state takes at the end of the first line, the gap
    /// before it included, on an entry `width` wide.
    fn state_room(&self, width: f64) -> f64 {
        let room = (width - 2.0 * PADDING).max(0.0);
        let state = self.ivars().state.borrow();
        match state.as_deref() {
            Some(state) if !state.is_empty() => {
                let shown = measure(Role::Small.style(), state).min(room / 2.0);
                shown + STATE_GAP
            }
            _ => 0.0,
        }
    }

    /// The title's first line, and its second if it needs one, on an
    /// entry `width` wide: broken as the strong type and the mark of a
    /// selected entry need, so the break holds whether it is selected or
    /// not.
    fn split(&self, width: f64) -> (String, Option<String>, Option<String>) {
        // The room the habitat's mark takes before a selected title too,
        // so the break holds as it is chosen (a paw, a sun, a sprout).
        use crate::ui::design::habitat::Marker;
        let mark = match crate::ui::design::habitat::current().forms.marker {
            Marker::Paw => PAW_INDENT,
            Marker::Sun => SUN_INDENT,
            Marker::Sprout => SPROUT_INDENT,
            _ => 0.0,
        };
        let room = (width - 2.0 * PADDING - self.lead() - mark).max(0.0);
        let first = (room - self.state_room(width)).max(0.0);
        let strong = Role::BodyStrong.style();
        let measure = |text: &str| measure(strong, text);
        let (head, rest) = split_even(&self.ivars().title.borrow(), first, room, measure);
        // A second line still too long (a long word in a long language):
        // a third, rather than cut.
        match rest {
            Some(rest) if measure(&rest) > room => {
                let (second, third) = split_even(&rest, room, room, measure);
                (head, Some(second), third)
            }
            rest => (head, rest, None),
        }
    }

    /// Runs `action` on a click, Space, Return or VoiceOver's press.
    pub fn set_action(&self, action: impl Fn() + 'static) {
        self.ivars().action.replace(Some(Rc::new(action)));
    }

    /// Its place in the list, so no two neighbours share a shape.
    pub fn set_index(&self, index: usize) {
        self.ivars().variant.set(Variant::nth(index));
        self.layout_entry();
    }

    pub fn set_selected(&self, selected: bool) {
        if self.ivars().selected.replace(selected) != selected {
            self.restyle();
            let element: &AnyObject = self.as_ref();
            // SAFETY: the entry is an accessibility element; the
            // notification is one of AppKit's constants.
            unsafe {
                NSAccessibilityPostNotification(element, NSAccessibilityValueChangedNotification)
            };
        }
    }

    pub fn is_selected(&self) -> bool {
        self.ivars().selected.get()
    }

    /// Shows `state` at once and keeps it: for snapshots.
    pub fn show(&self, state: State) {
        self.ivars().flags.set(Flags::showing(state));
        self.restyle();
    }

    fn contains(&self, event: &NSEvent) -> bool {
        let point = self.convertPoint_fromView(event.locationInWindow(), None);
        skin::inside(self.bounds(), point)
    }

    fn fire(&self) {
        // Out of the cell first: what it runs may change it.
        let action = self.ivars().action.borrow().clone();
        if let Some(action) = action {
            action();
        }
    }

    fn update(&self, change: impl FnOnce(&mut Flags)) {
        let mut flags = self.ivars().flags.get();
        change(&mut flags);
        if flags != self.ivars().flags.get() {
            self.ivars().flags.set(flags);
            self.restyle();
        }
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        let flags = ivars.flags.get();
        let selected = ivars.selected.get();
        let busy = flags.hovered || flags.pressed;
        let tint = if selected {
            let alpha = TINT[usize::from(palette.mode == Mode::Dark)];
            let alpha = if busy { alpha + TINT_MORE } else { alpha };
            Some(palette.rgb(Token::Accent).cg_alpha(alpha))
        } else if flags.pressed {
            let alpha = TINT[usize::from(palette.mode == Mode::Dark)];
            Some(palette.rgb(Token::Accent).cg_alpha(alpha / 2.0))
        } else if flags.hovered {
            Some(palette.cg(Token::Paper2))
        } else {
            None
        };
        let lit = selected || ivars.open.get();
        skin::quietly(|| {
            ivars.tint.setFillColor(tint.as_deref());
            ivars.marker.setFillColor(Some(&palette.cg(Token::Accent)));
            ivars.dot.setFillColor(Some(&palette.cg(Token::Loop)));
            if let Some((_, layer)) = ivars.icon.borrow().as_ref() {
                let ink = if lit { Token::Accent } else { Token::Ink2 };
                icons::recolor(layer, palette.rgb(ink));
            }
        });
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            skin.paint(&palette, Token::Paper, None, None);
        }
        ivars.state_line.borrow_mut().set(
            ivars.state.borrow().as_deref().unwrap_or_default(),
            &palette,
            Token::Ink2,
        );
        self.layout_entry();
        self.rescale();
    }

    fn rescale(&self) {
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin::set_scale(&skin.body, skin::backing_scale(self));
        }
    }

    /// The tint's shape, the title on one line or two before the state at
    /// the end of the first.
    fn layout_entry(&self) {
        let ivars = self.ivars();
        let bounds = self.bounds();
        let (width, height) = (bounds.size.width, bounds.size.height);
        let radii = Radii::of(PebbleSize::M, ivars.variant.get());
        let palette = palette::for_view(self);
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            skin.shape(bounds, bounds, radii, None, None);
            skin.show(ivars.flags.get(), Motion::STILL, palette.mode, false);
        }
        let local = CGRect::new(CGPoint::ZERO, CGSize::new(width, height));
        skin::quietly(|| {
            ivars.tint.setFrame(local);
            ivars.tint.setPath(Some(&pebble::path(local, radii)));
        });
        let lead = self.lead();
        let room = (width - 2.0 * PADDING - lead).max(0.0);
        let (first, rest, third) = self.split(width);
        // The first line's middle: the entry's, or a half line up a line
        // more.
        let line = Role::Body.style().line_height;
        let more = usize::from(rest.is_some()) + usize::from(third.is_some());
        let mid = height / 2.0 + more as f64 * line / 2.0;
        let mut state = ivars.state_line.borrow_mut();
        state.limit(room / 2.0);
        let waiting = ivars.waiting.get();
        let state_width = if ivars.state.borrow().is_some() {
            state.size.width
        } else if waiting {
            space::DOT
        } else {
            0.0
        };
        state.place(width - PADDING - state_width, mid);
        let gap = if state_width > 0.0 { STATE_GAP } else { 0.0 };
        let palette = palette::for_view(self);
        let selected = ivars.selected.get();
        let ink = if selected { Token::Accent } else { Token::Ink };
        let style = if selected || ivars.open.get() {
            Role::BodyStrong.style()
        } else {
            Role::Body.style()
        };
        // The habitat's mark in the padding before the selected title: a
        // crystal standing, a paw print (wider: the title steps aside for
        // it, so it has air on both sides).
        use crate::ui::design::habitat::Marker;
        let marker = crate::ui::design::habitat::current().forms.marker;
        let marked = selected && marker != Marker::None;
        let indent = match marker {
            Marker::Paw if marked => PAW_INDENT,
            Marker::Sun if marked => SUN_INDENT,
            Marker::Sprout if marked => SPROUT_INDENT,
            _ => 0.0,
        };
        let mut title = ivars.title_line.borrow_mut();
        title.style = style;
        title.set(&first, &palette, ink);
        title.limit((room - indent - state_width - gap).max(0.0));
        title.place(PADDING + indent + lead, mid);
        let mut second = ivars.rest_line.borrow_mut();
        second.style = style;
        second.set(rest.as_deref().unwrap_or_default(), &palette, ink);
        second.limit((room - indent).max(0.0));
        second.place(PADDING + indent + lead, mid - line);
        let mut last = ivars.third_line.borrow_mut();
        last.style = style;
        last.set(third.as_deref().unwrap_or_default(), &palette, ink);
        last.limit((room - indent).max(0.0));
        last.place(PADDING + indent + lead, mid - 2.0 * line);
        // A page's mark goes before its title, stepped in with it.
        let step = ivars.indent.get();
        skin::quietly(|| {
            second.layer.setHidden(rest.is_none());
            last.layer.setHidden(third.is_none());
            ivars.marker.setHidden(!marked);
            if marked {
                let path = match marker {
                    // 6 points in from the pill's edge, 4 before the title.
                    Marker::Paw => paw(PAW_X + step, mid),
                    Marker::Sun => sun(SUN_X + step, mid),
                    Marker::Sprout => sprout(SPROUT_X + step, mid),
                    _ => crystal(PADDING / 2.0 + step, mid),
                };
                ivars.marker.setPath(Some(&path));
            }
            if let Some((_, layer)) = ivars.icon.borrow().as_ref() {
                let size = space::ICON_M;
                layer.setFrame(CGRect::new(
                    CGPoint::new(PADDING + indent + step, (mid - size / 2.0).round()),
                    CGSize::new(size, size),
                ));
            }
            ivars
                .dot
                .setHidden(!waiting || ivars.state.borrow().is_some());
            ivars
                .dot
                .setPosition(CGPoint::new(width - PADDING - space::DOT / 2.0, mid));
        });
    }
}

/// A little crystal standing about (`x`, `y`): a pointed column, 5 by 11
/// points, y up.
fn crystal(x: f64, y: f64) -> objc2_core_foundation::CFRetained<objc2_core_graphics::CGPath> {
    use objc2_core_graphics::{CGMutablePath, CGPath};
    let path = CGMutablePath::new();
    let points = [
        (x - 2.5, y - 5.5),
        (x + 2.5, y - 5.5),
        (x + 2.5, y + 2.5),
        (x, y + 5.5),
        (x - 2.5, y + 2.5),
    ];
    // SAFETY: a fresh path and finite points.
    unsafe {
        CGMutablePath::move_to_point(Some(&path), std::ptr::null(), points[0].0, points[0].1);
        for &(px, py) in &points[1..] {
            CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), px, py);
        }
        CGMutablePath::close_subpath(Some(&path));
    }
    objc2_core_foundation::CFRetained::from(&*path as &CGPath)
}

/// A little paw print about (`x`, `y`): a round pad and three toes over
/// it, 7 by 7 points, y up.
fn paw(x: f64, y: f64) -> objc2_core_foundation::CFRetained<objc2_core_graphics::CGPath> {
    use objc2_core_graphics::{CGMutablePath, CGPath};
    let path = CGMutablePath::new();
    let oval = |cx: f64, cy: f64, w: f64, h: f64| {
        CGRect::new(CGPoint::new(cx - w / 2.0, cy - h / 2.0), CGSize::new(w, h))
    };
    for rect in [
        oval(x, y - 1.5, 4.8, 4.0),
        oval(x - 2.6, y + 1.5, 2.0, 2.4),
        oval(x, y + 2.7, 2.1, 2.5),
        oval(x + 2.6, y + 1.5, 2.0, 2.4),
    ] {
        // SAFETY: a fresh path and finite rects.
        unsafe { CGMutablePath::add_ellipse_in_rect(Some(&path), std::ptr::null(), rect) };
    }
    objc2_core_foundation::CFRetained::from(&*path as &CGPath)
}

/// A little retro sunset about (`x`, `y`): a sun 9 points wide, its
/// lower half sliced by two stripes of air that thin toward the top, y up.
fn sun(x: f64, y: f64) -> objc2_core_foundation::CFRetained<objc2_core_graphics::CGPath> {
    use objc2_core_graphics::{CGMutablePath, CGPath};
    let path = CGMutablePath::new();
    let r = 4.5;
    // Its slices, bottom to top, as heights over its middle: the sun is
    // what lies between the gaps.
    let slices = [(-0.82, -0.52), (-0.32, -0.08), (0.08, 1.0)];
    for (low, high) in slices {
        let (low, high) = (low * r, high * r);
        // The circle's edge at a height, sampled from the slice's bottom to
        // its top on the right, back down on the left.
        let half = |h: f64| (r * r - h * h).max(0.0).sqrt();
        let steps = 10;
        let mut points = Vec::with_capacity(2 * steps + 2);
        for i in 0..=steps {
            let h = low + (high - low) * i as f64 / steps as f64;
            points.push((x + half(h), y + h));
        }
        for i in (0..=steps).rev() {
            let h = low + (high - low) * i as f64 / steps as f64;
            points.push((x - half(h), y + h));
        }
        // SAFETY: a fresh path and finite points.
        unsafe {
            CGMutablePath::move_to_point(Some(&path), std::ptr::null(), points[0].0, points[0].1);
            for &(px, py) in &points[1..] {
                CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), px, py);
            }
            CGMutablePath::close_subpath(Some(&path));
        }
    }
    objc2_core_foundation::CFRetained::from(&*path as &CGPath)
}

/// A little sprout about (`x`, `y`): a stem rising from under the line's
/// middle, two round leaves opening off its top, the right one a little
/// higher and bigger, 9.6 by 11 points, y up.
fn sprout(x: f64, y: f64) -> objc2_core_foundation::CFRetained<objc2_core_graphics::CGPath> {
    use objc2_core_graphics::{CGMutablePath, CGPath};
    let path = CGMutablePath::new();
    let (top, foot) = (y + 1.2, y - 5.5);
    // SAFETY: a fresh path and finite points.
    unsafe {
        CGMutablePath::add_rect(
            Some(&path),
            std::ptr::null(),
            CGRect::new(
                CGPoint::new(x - 0.65, foot),
                CGSize::new(1.3, top - foot + 0.4),
            ),
        );
        // Each leaf: out from the stem's top to its tip along its upper
        // edge, back along its lower one.
        for (side, reach, lift) in [(-1.0, 4.4, 3.0), (1.0, 5.0, 4.3)] {
            let tip = (x + side * reach, top + lift);
            CGMutablePath::move_to_point(Some(&path), std::ptr::null(), x, top);
            CGMutablePath::add_curve_to_point(
                Some(&path),
                std::ptr::null(),
                x + side * 0.6,
                top + lift + 1.6,
                tip.0 - side * 1.4,
                tip.1 + 1.4,
                tip.0,
                tip.1,
            );
            CGMutablePath::add_curve_to_point(
                Some(&path),
                std::ptr::null(),
                tip.0 + side * 0.2,
                top + 0.6,
                x + side * 1.6,
                top - 0.8,
                x,
                top,
            );
            CGMutablePath::close_subpath(Some(&path));
        }
    }
    objc2_core_foundation::CFRetained::from(&*path as &CGPath)
}

/// How wide `text` is in `style`.
fn measure(style: TextStyle, text: &str) -> f64 {
    let color = NSColor::blackColor();
    style.attributed(text, &color).size().width.ceil()
}

/// `title` on a first line `width` wide, as `measure` measures it, and
/// the rest on a second line if it does not fit: broken before the last
/// word that fits, or nowhere when even its first word does not (the line
/// is then cut). Plain spaces only break it.
pub(crate) fn split_title(
    title: &str,
    width: f64,
    measure: impl Fn(&str) -> f64,
) -> (String, Option<String>) {
    if measure(title) <= width {
        return (title.to_string(), None);
    }
    let mut first = String::new();
    let mut words = title.split(' ').peekable();
    while let Some(word) = words.peek() {
        let joined = if first.is_empty() {
            (*word).to_string()
        } else {
            format!("{first} {word}")
        };
        if measure(&joined) > width {
            break;
        }
        first = joined;
        words.next();
    }
    if first.is_empty() {
        return (title.to_string(), None);
    }
    let rest: Vec<&str> = words.collect();
    let rest = rest.join(" ");
    let rest = rest.trim();
    if rest.is_empty() {
        (first, None)
    } else {
        (first, Some(rest.to_string()))
    }
}

/// As [`split_title`], the break that reads best, the first line within
/// `first` and the second within `rest`: no short word left alone under
/// a full line ("Ce qui part, / et où", not "Ce qui part, et / où"), then
/// a first line a little longer than the second, as short as it can be
/// ("Reactions / and calm"), else the two as even as they can be; a
/// second line is cut only when no break lets it fit. Pure.
pub(crate) fn split_even(
    title: &str,
    first: f64,
    rest: f64,
    measure: impl Fn(&str) -> f64,
) -> (String, Option<String>) {
    if measure(title) <= first {
        return (title.to_string(), None);
    }
    let words: Vec<&str> = title.split(' ').collect();
    // The lower the better: an orphan, a second line longer, a length.
    let mut best: Option<((bool, bool, f64), usize)> = None;
    for k in 1..words.len() {
        let head = measure(&words[..k].join(" "));
        if head > first {
            break;
        }
        let tail = measure(&words[k..].join(" "));
        if tail > rest {
            continue;
        }
        let orphan = k + 1 == words.len() && tail < 0.6 * head;
        let longer = tail > head;
        let score = (orphan, longer, if longer { tail } else { head });
        if best.is_none_or(|(was, _)| score < was) {
            best = Some((score, k));
        }
    }
    match best {
        Some((_, k)) => (words[..k].join(" "), Some(words[k..].join(" "))),
        // No break lets the second line fit: as many words first as fit.
        None => split_title(title, first, measure),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_on_two_lines_breaks_them_even() {
        assert_eq!(
            split_even("Battery", 150.0, 150.0, letters),
            ("Battery".to_string(), None)
        );
        // Not a word alone under a full line.
        assert_eq!(
            split_even("Ce qui part, et où", 150.0, 150.0, letters),
            ("Ce qui part,".to_string(), Some("et où".to_string()))
        );
        assert_eq!(
            split_even("Reactions and calm", 150.0, 150.0, letters),
            ("Reactions".to_string(), Some("and calm".to_string()))
        );
        assert_eq!(
            split_even("Captures et partage d'écran", 200.0, 200.0, letters),
            (
                "Captures et".to_string(),
                Some("partage d'écran".to_string())
            )
        );
        assert_eq!(
            split_even("Historique du presse-papiers", 150.0, 150.0, letters),
            (
                "Historique du".to_string(),
                Some("presse-papiers".to_string())
            )
        );
        // The second line fitting first: never cut while a break fits it.
        assert_eq!(
            split_even("Screenshots and screen sharing", 160.0, 160.0, letters),
            (
                "Screenshots and".to_string(),
                Some("screen sharing".to_string())
            )
        );
        // A first line kept short of the state at its end.
        assert_eq!(
            split_even("What is sent where", 80.0, 150.0, letters),
            ("What is".to_string(), Some("sent where".to_string()))
        );
        // No break fits the second line: as many words first as fit.
        assert_eq!(
            split_even("Screenshots and screen sharing", 120.0, 120.0, letters),
            (
                "Screenshots".to_string(),
                Some("and screen sharing".to_string())
            )
        );
    }

    #[test]
    fn an_entry_fits_a_hit() {
        assert!(SideEntry::height() >= space::MIN_HIT);
        assert_eq!(SideEntry::height_of(1), SideEntry::height());
        assert!(SideEntry::height_of(2) > SideEntry::height());
        assert!(SideEntry::height_of(3) > SideEntry::height_of(2));
        assert_eq!(SideEntry::height_of(4), SideEntry::height_of(3));
    }

    /// A letter is 10 wide.
    fn letters(text: &str) -> f64 {
        10.0 * text.chars().count() as f64
    }

    #[test]
    fn a_long_title_goes_on_to_a_second_line_between_words() {
        assert_eq!(
            split_title("Battery", 150.0, letters),
            ("Battery".to_string(), None)
        );
        assert_eq!(
            split_title("Historique du presse-papiers", 150.0, letters),
            (
                "Historique du".to_string(),
                Some("presse-papiers".to_string())
            )
        );
        // A first word too long: one line, cut by the entry.
        assert_eq!(
            split_title("Presse-papiers-historique", 100.0, letters),
            ("Presse-papiers-historique".to_string(), None)
        );
        // A no-break space holds two words together.
        assert_eq!(
            split_title("Keep\u{a0}awake now", 100.0, letters),
            ("Keep\u{a0}awake".to_string(), Some("now".to_string()))
        );
    }
}
