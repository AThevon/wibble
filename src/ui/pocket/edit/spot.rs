//! The edit mode's one view: whatever it draws that takes a click is an
//! [`EditSpot`] in one of its [`SpotLook`]s, drawn in layers from the
//! habitat's tokens and forms, on a filled surface (the pocket's window
//! is transparent: a "+" drawn bare would let the click fall on the app
//! under it and could not be read on every desktop).
//!
//! - [`SpotLook::Plus`]: a free cell, a `paper2` pebble with a dashed
//!   `ink2` edge (`accent` while it is the picker's target or under the
//!   pointer) and a `paper` disc holding a plus in `accent`; small on the
//!   crown, big for an empty pocket.
//! - [`SpotLook::Tile`]: a tile's shield, a clear view over it taking the
//!   click meant for its card, drawing the dashed outline round it (4
//!   points out), or, selected, a ring in `accent` (never a fill).
//! - [`SpotLook::Badge`]: the remove badge, a `paper` disc with a minus.
//! - [`SpotLook::Sign`]: a tile "Wibble's choice", the same disc with the
//!   sun of the day in `accent`.
//! - [`SpotLook::Pill`]: a pocket's pill in the bar, `paper2`, the one in
//!   use within an `accent` ring on an `accent` tint; dashed for "+ New".
//! - [`SpotLook::Grip`]: a tile's resize grip at its bottom right
//!   corner, two short notches on a `paper` disc.
//! - [`SpotLook::Pick`]: a tile of the picker, `paper2` on its `cast`
//!   shadow, its module's icon in `accent` on a `paper` chip beside its
//!   title, then what it reads or what putting it sets off; a card in the
//!   pocket already flat (no fill, a quiet edge), its mark under its
//!   title in `accent` with a check; the one the keys are on within an
//!   `accent` ring, never a fill turned over.
//! - [`SpotLook::Hollow`]: where a tile dragged will land, its place sunk
//!   a shade into the tray ([`super::drag::hollow_look`]); or, for a grip
//!   dragged, the span it will take, a dashed `accent` outline.
//! - [`SpotLook::Container`]: a view holding others, which never takes a
//!   click itself: what is under it gets it.
//!
//! A spot given a drag ([`EditSpot::set_drag`]) hands the pointer on
//! from its press: past a few points the drag takes it and no click
//! fires.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityButtonRole, NSAccessibilityGroupRole, NSCursor, NSEvent,
    NSFocusRingType, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CALayer, CAShapeLayer};

use crate::ui::design::color::Rgb;
use crate::ui::design::icons::Icon;
use crate::ui::design::palette::{self, Mode, Palette, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::typography::{Role, TextStyle};
use crate::ui::design::views::button::clicking;
use crate::ui::design::views::skin::{self, Flags, Line};
use crate::ui::pocket::text::{self, Text};

/// The dashes of an edge: drawn, then left.
const DASH: (f64, f64) = (5.0, 4.0);
/// A "+" cell's dashed edge, and how strong its `ink2` is.
const PLUS_EDGE: f64 = 2.0;
const PLUS_EDGE_ALPHA: f64 = 0.55;
/// A tile's dashed outline: its width, its `ink2`'s strength, and how
/// far out of the tile it runs.
const OUTLINE: f64 = 1.5;
const OUTLINE_ALPHA: f64 = 0.7;
pub const OUTLINE_OUT: f64 = 4.0;
/// A selected tile's ring.
const RING: f64 = 2.5;
/// The disc in a "+" cell: normal, on the crown, for an empty pocket.
const DISC: f64 = 34.0;
const DISC_SMALL: f64 = 24.0;
const DISC_BIG: f64 = 52.0;
/// The badge's disc.
pub const BADGE: f64 = 24.0;
/// The grip's disc.
pub const GRIP: f64 = 22.0;
/// A disc's shadow, under it.
const DISC_CAST: f64 = 2.0;
/// A pill's height, its text's padding, its ring.
pub const PILL_HEIGHT: f64 = 26.0;
const PILL_PAD: f64 = 11.0;
const PILL_RING: f64 = 1.5;
/// The accent tint of the pill in use, light and dark.
const PILL_TINT: [f64; 2] = [0.12, 0.2];

/// How a spot looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpotLook {
    /// Holds others; takes no click itself.
    #[default]
    Container,
    /// A place to add: small on the crown, big for an empty pocket.
    Plus { small: bool, big: bool },
    /// A tile's shield and outline.
    Tile,
    /// The remove badge.
    Badge,
    /// The sign of a tile "Wibble's choice", on its top right corner: a
    /// disc like the badge with the sun of the day in `accent`.
    Sign,
    /// A pocket's pill: the one in use, or "+ New" (dashed).
    Pill { active: bool, dashed: bool },
    /// A tile of the picker ([`SpotRow`]): its icon on a chip, its title,
    /// its mark and its note; the one the keys are on within an `accent`
    /// ring.
    Pick { active: bool, enabled: bool },
    /// A tile with nothing to show now (a card whose helper is off, a
    /// choice with no card left, the chat without the brain): `paper2`
    /// within a dashed edge, its title and why ([`SpotRow`]).
    Ghost,
    /// A tile's resize grip.
    Grip,
    /// Where a tile dragged lands (sunk), or the span a grip asks for
    /// (`outline`).
    Hollow { outline: bool },
}

/// What the pointer does on a spot given a drag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Down,
    Moved,
    Up,
}

/// What a spot hands the pointer to: the press, where it is in the
/// window and when (seconds); true once the drag has taken it.
pub type DragCall = Rc<dyn Fn(Press, NSPoint, f64) -> bool>;

/// What a [`SpotLook::Pick`] (and a ghost: its title and note) shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpotRow {
    pub title: String,
    pub note: String,
    /// The note says what the pick sets off: in `accent`.
    pub warn: bool,
    /// Its module's icon.
    pub icon: Option<Icon>,
    /// A place (the chat, a choice) rather than a card: its chip dashed.
    pub hollow: bool,
    /// Its card is in the pocket already: said under its title, with a
    /// check, the tile flat.
    pub mark: String,
}

/// A picker's tile: the room in it, its chip and its icon, between its
/// chip and its title, between its top and its lines.
const PICK_PAD: f64 = 12.0;
const PICK_CHIP: f64 = 30.0;
const PICK_ICON: f64 = 16.0;
const PICK_TITLE_GAP: f64 = 10.0;
const PICK_LINES_GAP: f64 = 8.0;
/// Its title, and its note, on two lines at most.
const PICK_MOST: usize = 2;
/// The tint under a tile hovered or the keys', light and dark.
const PICK_TINT: [f64; 2] = [0.09, 0.16];
/// The quiet edge of a tile whose card is in the pocket already.
const PICK_HELD_EDGE: f64 = 0.35;

fn pick_title() -> TextStyle {
    Role::BodyStrong.style()
}

fn pick_line() -> TextStyle {
    Role::Small.style()
}

fn pick_mark() -> TextStyle {
    Role::Small.style().weight(600.0)
}

/// `text` wrapped to `width` as `measure` measures it, `most` lines at
/// most: the last one cut with an ellipsis when there is more.
fn lines_within(text: &str, width: f64, most: usize, measure: impl Fn(&str) -> f64) -> Vec<String> {
    let mut lines = text::wrap(text, width, &measure);
    if lines.len() <= most || most == 0 {
        lines.truncate(most);
        return lines;
    }
    let rest = lines[most - 1..].join(" ");
    lines.truncate(most - 1);
    let chars: Vec<char> = rest.chars().collect();
    let cut = |n: usize| format!("{}…", chars[..n].iter().collect::<String>().trim_end());
    let n = (0..chars.len())
        .rev()
        .find(|n| measure(&cut(*n)) <= width)
        .unwrap_or(0);
    lines.push(cut(n));
    lines
}

/// A tile's title and note in lines, the tile `width` wide: its title
/// beside its chip, its note across under them.
fn pick_lines(content: &SpotRow, width: f64) -> (Vec<String>, Vec<String>) {
    let beside = (width - 2.0 * PICK_PAD - PICK_CHIP - PICK_TITLE_GAP).max(1.0);
    let across = (width - 2.0 * PICK_PAD).max(1.0);
    (
        lines_within(
            &content.title,
            beside,
            PICK_MOST,
            text::measure(pick_title()),
        ),
        lines_within(&content.note, across, PICK_MOST, text::measure(pick_line())),
    )
}

/// How tall a tile is with `title` lines of title, a mark or not and
/// `note` lines under them: its chip's row (as tall as its title when
/// that is taller), its lines under it.
fn pick_height_of(title: usize, mark: bool, note: usize, title_line: f64, line: f64) -> f64 {
    let top = PICK_CHIP.max(title as f64 * title_line);
    let under = usize::from(mark) + note;
    let lines = if under == 0 {
        0.0
    } else {
        PICK_LINES_GAP + under as f64 * line
    };
    (2.0 * PICK_PAD + top + lines).ceil()
}

/// How tall a picker's tile of `content` is, `width` wide.
pub fn pick_height(content: &SpotRow, width: f64) -> f64 {
    let (title, note) = pick_lines(content, width);
    pick_height_of(
        title.len(),
        !content.mark.is_empty(),
        note.len(),
        pick_title().line_height,
        pick_line().line_height,
    )
}

struct RowParts {
    content: SpotRow,
    title: Line,
    note: Line,
    /// A tile's: its title's lines and its note's, its mark.
    heading: Text,
    lines: Text,
    mark: Line,
}

pub struct EditSpotIvars {
    look: Cell<SpotLook>,
    flags: Cell<Flags>,
    /// The picker's target, a tile selected.
    marked: Cell<bool>,
    label: RefCell<String>,
    action: RefCell<Option<Rc<dyn Fn()>>>,
    /// A drag from its press, and whether it has taken the pointer.
    drag: RefCell<Option<DragCall>>,
    dragging: Cell<bool>,
    /// A double click (a pocket's pill: renamed).
    double: RefCell<Option<Rc<dyn Fn()>>>,
    /// A tile's corners (the outline's are grown from them).
    radii: Cell<Option<Radii>>,
    fill: Retained<CAShapeLayer>,
    edge: Retained<CAShapeLayer>,
    cast: Retained<CAShapeLayer>,
    disc: Retained<CAShapeLayer>,
    glyph: RefCell<Option<Retained<CALayer>>>,
    text: RefCell<Line>,
    row: RefCell<Option<RowParts>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleEditSpot"]
    #[ivars = EditSpotIvars]
    pub struct EditSpot;

    impl EditSpot {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            self.takes_clicks() && !clicking(self.mtm())
        }

        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            self.update(|flags| flags.focused = true);
            true
        }

        #[unsafe(method(resignFirstResponder))]
        fn resign_first_responder(&self) -> bool {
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

        #[unsafe(method(mouseDownCanMoveWindow))]
        fn mouse_down_can_move_window(&self) -> bool {
            false
        }

        #[unsafe(method(hitTest:))]
        fn hit_test(&self, point: NSPoint) -> *mut NSView {
            // SAFETY: forwards to NSView, which finds the deepest view hit.
            let hit: *mut NSView = unsafe { msg_send![super(self), hitTest: point] };
            let me = (self as *const Self).cast::<NSView>().cast_mut();
            if hit == me && !self.takes_clicks() {
                return std::ptr::null_mut();
            }
            hit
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
        fn mouse_down(&self, event: &NSEvent) {
            let double = self.ivars().double.borrow().clone();
            if let Some(double) = double
                && event.clickCount() == 2
            {
                double();
                return;
            }
            self.update(|flags| flags.pressed = true);
            self.ivars().dragging.set(false);
            let drag = self.ivars().drag.borrow().clone();
            if let Some(drag) = drag {
                drag(Press::Down, event.locationInWindow(), event.timestamp());
            }
        }

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, event: &NSEvent) {
            let drag = self.ivars().drag.borrow().clone();
            if let Some(drag) = drag
                && drag(Press::Moved, event.locationInWindow(), event.timestamp())
            {
                if !self.ivars().dragging.replace(true) {
                    NSCursor::closedHandCursor().set();
                }
                self.update(|flags| flags.pressed = false);
                return;
            }
            let point = self.convertPoint_fromView(event.locationInWindow(), None);
            let inside = skin::inside(self.bounds(), point);
            self.update(|flags| flags.pressed = inside);
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            let point = self.convertPoint_fromView(event.locationInWindow(), None);
            self.update(|flags| flags.pressed = false);
            let drag = self.ivars().drag.borrow().clone();
            let dragged = self.ivars().dragging.replace(false);
            if let Some(drag) = drag {
                drag(Press::Up, event.locationInWindow(), event.timestamp());
            }
            if dragged {
                NSCursor::openHandCursor().set();
                return;
            }
            if skin::inside(self.bounds(), point) {
                self.fire();
            }
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let keys = event.charactersIgnoringModifiers().map(|keys| keys.to_string());
            // A tile's Space is the edit mode's: it takes the tile.
            let space_passes = matches!(self.ivars().look.get(), SpotLook::Tile | SpotLook::Ghost)
                && keys.as_deref() == Some(" ");
            if !space_passes && matches!(keys.as_deref(), Some(" " | "\r")) {
                if !event.isARepeat() {
                    self.update(|flags| flags.pressed = true);
                }
            } else {
                // SAFETY: forwards the event to NSView, up the responder chain.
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
            if self.takes_clicks() {
                let cursor = if self.ivars().drag.borrow().is_some() {
                    NSCursor::openHandCursor()
                } else {
                    NSCursor::pointingHandCursor()
                };
                self.addCursorRect_cursor(self.bounds(), &cursor);
            }
        }

        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, size: NSSize) {
            // SAFETY: forwards the size to NSView.
            unsafe { msg_send![super(self), setFrameSize: size] }
            self.restyle();
        }

        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }

        #[unsafe(method(accessibilityPerformPress))]
        fn accessibility_press(&self) -> bool {
            let takes = self.takes_clicks();
            if takes {
                self.fire();
            }
            takes
        }

        #[unsafe(method_id(accessibilityLabel))]
        fn accessibility_label(&self) -> Option<Retained<NSString>> {
            Some(NSString::from_str(&self.ivars().label.borrow()))
        }
    }
);

impl EditSpot {
    pub fn new(mtm: MainThreadMarker, look: SpotLook) -> Retained<EditSpot> {
        let this = Self::alloc(mtm).set_ivars(EditSpotIvars {
            look: Cell::new(look),
            flags: Cell::new(Flags::default()),
            marked: Cell::new(false),
            label: RefCell::new(String::new()),
            action: RefCell::new(None),
            drag: RefCell::new(None),
            dragging: Cell::new(false),
            double: RefCell::new(None),
            radii: Cell::new(None),
            fill: CAShapeLayer::new(),
            edge: CAShapeLayer::new(),
            cast: CAShapeLayer::new(),
            disc: CAShapeLayer::new(),
            glyph: RefCell::new(None),
            text: RefCell::new(Line::new(Role::Small.style().weight(600.0))),
            row: RefCell::new(None),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        view.setClipsToBounds(false);
        view.setFocusRingType(NSFocusRingType::None);
        if let Some(layer) = view.layer() {
            let ivars = view.ivars();
            for each in [&ivars.fill, &ivars.edge, &ivars.cast, &ivars.disc] {
                layer.addSublayer(each);
            }
            layer.addSublayer(&ivars.text.borrow().layer);
        }
        let takes = view.takes_clicks();
        view.setAccessibilityElement(takes);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        unsafe {
            view.setAccessibilityRole(Some(if takes {
                NSAccessibilityButtonRole
            } else {
                NSAccessibilityGroupRole
            }));
        }
        if takes {
            skin::track_pointer(&view, false);
        }
        palette::watch(&*view, Self::restyle);
        view.restyle();
        view
    }

    /// Runs `action` on a click, Space, Return and VoiceOver's press.
    pub fn set_action(&self, action: impl Fn() + 'static) {
        self.ivars().action.replace(Some(Rc::new(action)));
    }

    /// Hands the pointer to `drag` from a press on it (a tile, a grip):
    /// once `drag` takes it, no click fires.
    pub fn set_drag(&self, drag: DragCall) {
        self.ivars().drag.replace(Some(drag));
        if let Some(window) = self.window() {
            window.invalidateCursorRectsForView(self);
        }
    }

    /// Runs `double` on a double click.
    pub fn set_double(&self, double: impl Fn() + 'static) {
        self.ivars().double.replace(Some(Rc::new(double)));
    }

    /// What VoiceOver reads, and a pill's text.
    pub fn set_label(&self, label: &str) {
        if *self.ivars().label.borrow() == label {
            return;
        }
        self.ivars().label.replace(label.to_string());
        self.restyle();
    }

    /// What a row shows.
    pub fn set_row(&self, content: SpotRow) {
        let mut row = self.ivars().row.borrow_mut();
        if row.as_ref().is_some_and(|parts| parts.content == content) {
            return;
        }
        let parts = row.get_or_insert_with(|| {
            let parts = RowParts {
                content: SpotRow::default(),
                title: Line::new(Role::BodyStrong.style()),
                note: Line::new(Role::Small.style()),
                heading: Text::new(pick_title()),
                lines: Text::new(pick_line()),
                mark: Line::new(pick_mark()),
            };
            if let Some(layer) = self.layer() {
                for line in [&parts.title, &parts.note, &parts.mark] {
                    layer.addSublayer(&line.layer);
                }
                layer.addSublayer(&parts.heading.layer);
                layer.addSublayer(&parts.lines.layer);
            }
            parts
        });
        parts.content = content;
        drop(row);
        self.restyle();
    }

    pub fn set_look(&self, look: SpotLook) {
        if self.ivars().look.replace(look) != look {
            self.restyle();
        }
    }

    pub fn look(&self) -> SpotLook {
        self.ivars().look.get()
    }

    /// The picker's target (a "+"), a tile selected.
    pub fn set_marked(&self, marked: bool) {
        if self.ivars().marked.replace(marked) != marked {
            self.restyle();
        }
    }

    /// The corners of the tile it shields.
    pub fn set_radii(&self, radii: Radii) {
        if self.ivars().radii.replace(Some(radii)) != Some(radii) {
            self.restyle();
        }
    }

    /// A pill's width for its text.
    pub fn pill_width(&self) -> f64 {
        let palette = palette::for_view(self);
        let mut line = Line::new(Role::Small.style().weight(600.0));
        line.set(&self.ivars().label.borrow(), &palette, Token::Ink);
        (line.size.width + 2.0 * PILL_PAD).ceil()
    }

    /// Snapshots: drawn as the pointer over it would (hover), or at rest.
    pub fn show_hover(&self, hovered: bool) {
        self.update(|flags| flags.hovered = hovered);
    }

    fn takes_clicks(&self) -> bool {
        match self.ivars().look.get() {
            SpotLook::Container | SpotLook::Hollow { .. } => false,
            SpotLook::Pick { enabled, .. } => enabled,
            _ => true,
        }
    }

    fn fire(&self) {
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
        let palette = palette::for_view(self);
        let ivars = self.ivars();
        let bounds = self.bounds();
        let size = bounds.size;
        let rect = CGRect::new(CGPoint::ZERO, CGSize::new(size.width, size.height));
        let flags = ivars.flags.get();
        let lit = ivars.marked.get() || flags.hovered || flags.focused;
        skin::quietly(|| {
            for each in [&ivars.fill, &ivars.edge, &ivars.cast, &ivars.disc] {
                each.setHidden(true);
                each.setLineDashPattern(None);
                each.setLineWidth(0.0);
                each.setFillColor(None);
                each.setStrokeColor(None);
            }
            if let Some(old) = ivars.glyph.take() {
                old.removeFromSuperlayer();
            }
            ivars.text.borrow().layer.setHidden(true);
            if let Some(parts) = ivars.row.borrow().as_ref() {
                for line in [&parts.title, &parts.note, &parts.mark] {
                    line.layer.setHidden(true);
                }
                parts.heading.layer.setHidden(true);
                parts.lines.layer.setHidden(true);
            }
        });
        match ivars.look.get() {
            SpotLook::Container => {}
            SpotLook::Plus { small, big } => {
                let radii = if small {
                    Radii::of(PebbleSize::S, Variant::A)
                } else {
                    Radii::of(PebbleSize::L, Variant::B)
                }
                .fitted(size.width, size.height);
                let inset = PLUS_EDGE / 2.0;
                let path = pebble::path(pebble::inset(rect, inset), radii.grown(-inset));
                let edge = if lit {
                    palette.cg(Token::Accent)
                } else {
                    palette.rgb(Token::Ink2).cg_alpha(PLUS_EDGE_ALPHA)
                };
                let disc = if big {
                    DISC_BIG
                } else if small {
                    DISC_SMALL
                } else {
                    DISC
                }
                .min(size.width - 6.0)
                .min(size.height - 6.0)
                .max(12.0);
                let middle = CGPoint::new(size.width / 2.0, size.height / 2.0);
                let circle = |y: f64| {
                    pebble::path(
                        CGRect::new(
                            CGPoint::new(middle.x - disc / 2.0, middle.y - disc / 2.0 + y),
                            CGSize::new(disc, disc),
                        ),
                        Radii::uniform(disc / 2.0),
                    )
                };
                let glyph_size = (disc * 0.55).round();
                let glyph = Icon::Plus.layer(glyph_size, palette.rgb(Token::Accent));
                skin::quietly(|| {
                    ivars.fill.setPath(Some(&path));
                    ivars.fill.setFillColor(Some(&palette.cg(Token::Paper2)));
                    ivars.fill.setHidden(false);
                    ivars.edge.setPath(Some(&path));
                    ivars.edge.setStrokeColor(Some(&edge));
                    ivars.edge.setLineWidth(PLUS_EDGE);
                    ivars.edge.setLineDashPattern(Some(&dashes()));
                    ivars.edge.setHidden(false);
                    ivars.cast.setPath(Some(&circle(-DISC_CAST)));
                    ivars.cast.setFillColor(Some(&palette.cg(Token::Cast)));
                    ivars.cast.setHidden(false);
                    ivars.disc.setPath(Some(&circle(0.0)));
                    ivars.disc.setFillColor(Some(&palette.cg(Token::Paper)));
                    ivars.disc.setHidden(false);
                    glyph.setPosition(middle);
                });
                self.add_glyph(glyph);
            }
            SpotLook::Tile => {
                let radii = ivars
                    .radii
                    .get()
                    .unwrap_or_else(|| Radii::of(PebbleSize::L, Variant::A))
                    .grown(OUTLINE_OUT)
                    .fitted(size.width, size.height);
                let selected = ivars.marked.get() || flags.focused;
                let width = if selected { RING } else { OUTLINE };
                let path = pebble::path(pebble::inset(rect, width / 2.0), radii);
                let color = if selected {
                    palette.cg(Token::Accent)
                } else if flags.hovered {
                    palette.cg(Token::Ink2)
                } else {
                    palette.rgb(Token::Ink2).cg_alpha(OUTLINE_ALPHA)
                };
                skin::quietly(|| {
                    ivars.edge.setPath(Some(&path));
                    ivars.edge.setStrokeColor(Some(&color));
                    ivars.edge.setLineWidth(width);
                    if !selected {
                        ivars.edge.setLineDashPattern(Some(&dashes()));
                    }
                    ivars.edge.setHidden(false);
                });
            }
            SpotLook::Badge | SpotLook::Sign => {
                let disc = BADGE.min(size.width).min(size.height);
                let circle = |y: f64| {
                    pebble::path(
                        CGRect::new(
                            CGPoint::new((size.width - disc) / 2.0, (size.height - disc) / 2.0 + y),
                            CGSize::new(disc, disc),
                        ),
                        Radii::uniform(disc / 2.0),
                    )
                };
                let (fill, ink) = if flags.hovered || flags.pressed {
                    (Token::Ink, Token::Paper)
                } else {
                    (Token::Paper, Token::Ink)
                };
                let glyph = match self.look() {
                    SpotLook::Sign => Icon::Day.layer(13.0, palette.rgb(Token::Accent)),
                    _ => Icon::Minus.layer(12.0, palette.rgb(ink)),
                };
                skin::quietly(|| {
                    ivars.cast.setPath(Some(&circle(-DISC_CAST)));
                    ivars.cast.setFillColor(Some(&palette.cg(Token::Cast)));
                    ivars.cast.setHidden(false);
                    ivars.disc.setPath(Some(&circle(0.0)));
                    ivars.disc.setFillColor(Some(&palette.cg(fill)));
                    ivars
                        .disc
                        .setStrokeColor(Some(&palette.cg(if flags.focused {
                            Token::Accent
                        } else {
                            Token::Rim
                        })));
                    ivars.disc.setLineWidth(1.5);
                    ivars.disc.setHidden(false);
                    glyph.setPosition(CGPoint::new(size.width / 2.0, size.height / 2.0));
                });
                self.add_glyph(glyph);
            }
            SpotLook::Pill { active, dashed } => {
                let radii = Radii::of(PebbleSize::S, Variant::A).fitted(size.width, size.height);
                let path = pebble::path(pebble::inset(rect, PILL_RING / 2.0), radii);
                let dark = usize::from(palette.mode == Mode::Dark);
                type Ring = (
                    objc2_core_foundation::CFRetained<objc2_core_graphics::CGColor>,
                    bool,
                );
                let (fill, ring, ink): (Option<Rgb>, Option<Ring>, Token) = if dashed {
                    let ring = if lit {
                        palette.cg(Token::Accent)
                    } else {
                        palette.rgb(Token::Ink2).cg_alpha(0.6)
                    };
                    (None, Some((ring, true)), Token::Ink2)
                } else if active {
                    let tint = palette
                        .rgb(Token::Paper)
                        .mix(palette.rgb(Token::Accent), PILL_TINT[dark]);
                    (
                        Some(tint),
                        Some((palette.cg(Token::Accent), false)),
                        Token::Accent,
                    )
                } else {
                    let ring = lit.then(|| (palette.cg(Token::Accent), false));
                    (Some(palette.rgb(Token::Paper2)), ring, Token::Ink)
                };
                let mut text = ivars.text.borrow_mut();
                text.set(&ivars.label.borrow(), &palette, ink);
                text.limit(size.width - 2.0 * PILL_PAD);
                skin::quietly(|| {
                    if let Some(fill) = fill {
                        ivars.fill.setPath(Some(&path));
                        ivars.fill.setFillColor(Some(&fill.cg()));
                        ivars.fill.setHidden(false);
                    }
                    if let Some((ring, dashed)) = ring {
                        ivars.edge.setPath(Some(&path));
                        ivars.edge.setStrokeColor(Some(&ring));
                        ivars.edge.setLineWidth(PILL_RING);
                        if dashed {
                            ivars.edge.setLineDashPattern(Some(&dashes()));
                        }
                        ivars.edge.setHidden(false);
                    }
                    text.layer.setHidden(false);
                    text.layer.setContentsScale(skin::backing_scale(self));
                });
                let x = ((size.width - text.size.width) / 2.0).max(PILL_PAD);
                text.place(x, size.height / 2.0);
            }
            SpotLook::Pick { active, enabled } => {
                self.draw_pick(&palette, size, active, enabled);
            }
            SpotLook::Ghost => self.draw_ghost(&palette, size),
            SpotLook::Grip => self.draw_grip(&palette, size),
            SpotLook::Hollow { outline } => self.draw_hollow(&palette, size, outline),
        }
    }

    /// A grip: a `paper` disc on its shadow, two short notches across its
    /// corner in `ink2` (`accent` under the pointer or the keys).
    fn draw_grip(&self, palette: &Palette, size: NSSize) {
        let ivars = self.ivars();
        let flags = ivars.flags.get();
        let lit = flags.hovered || flags.focused || flags.pressed || ivars.marked.get();
        let disc = GRIP.min(size.width).min(size.height);
        let x = (size.width - disc) / 2.0;
        let y = (size.height - disc) / 2.0;
        let circle = |dy: f64| {
            pebble::path(
                CGRect::new(CGPoint::new(x, y + dy), CGSize::new(disc, disc)),
                Radii::uniform(disc / 2.0),
            )
        };
        // Two strokes down to the right, the second shorter (y-up).
        let notches = objc2_core_graphics::CGMutablePath::new();
        let middle = (size.width / 2.0, size.height / 2.0);
        for (from, to) in [(-4.5, 4.5), (0.5, 4.5)] {
            let (fx, fy) = (middle.0 + from, middle.1 - to);
            let (tx, ty) = (middle.0 + to, middle.1 - from);
            // SAFETY: a path made here and only drawn into here.
            unsafe {
                objc2_core_graphics::CGMutablePath::move_to_point(
                    Some(&notches),
                    std::ptr::null(),
                    fx,
                    fy,
                );
                objc2_core_graphics::CGMutablePath::add_line_to_point(
                    Some(&notches),
                    std::ptr::null(),
                    tx,
                    ty,
                );
            }
        }
        let ink = if lit {
            palette.cg(Token::Accent)
        } else {
            palette.cg(Token::Ink2)
        };
        // Over the disc: drawn as the badge's minus is.
        let strokes = CAShapeLayer::new();
        strokes.setFrame(CGRect::new(
            CGPoint::ZERO,
            CGSize::new(size.width, size.height),
        ));
        skin::quietly(|| {
            strokes.setPath(Some(&notches));
            strokes.setFillColor(None);
            strokes.setStrokeColor(Some(&ink));
            strokes.setLineWidth(1.8);
            // SAFETY: the line cap constants are immutable statics.
            strokes.setLineCap(unsafe { objc2_quartz_core::kCALineCapRound });
            ivars.cast.setPath(Some(&circle(-DISC_CAST)));
            ivars.cast.setFillColor(Some(&palette.cg(Token::Cast)));
            ivars.cast.setHidden(false);
            ivars.disc.setPath(Some(&circle(0.0)));
            ivars.disc.setFillColor(Some(&palette.cg(Token::Paper)));
            ivars
                .disc
                .setStrokeColor(Some(&palette.cg(if flags.focused {
                    Token::Accent
                } else {
                    Token::Rim
                })));
            ivars.disc.setLineWidth(1.5);
            ivars.disc.setHidden(false);
        });
        self.add_glyph(Retained::into_super(strokes));
    }

    /// Where a tile lands: its place sunk a shade into the tray, the soft
    /// shadow of its top edge inside it; or a grip's span, a dashed
    /// `accent` outline on an `accent` tint.
    fn draw_hollow(&self, palette: &Palette, size: NSSize, outline: bool) {
        let ivars = self.ivars();
        let rect = CGRect::new(CGPoint::ZERO, CGSize::new(size.width, size.height));
        let radii = ivars
            .radii
            .get()
            .unwrap_or_else(|| Radii::of(PebbleSize::L, Variant::A))
            .fitted(size.width, size.height);
        let path = pebble::path(pebble::inset(rect, 1.0), radii);
        let dark = usize::from(palette.mode == Mode::Dark);
        if outline {
            let tint = palette
                .rgb(Token::Paper2)
                .mix(palette.rgb(Token::Accent), PILL_TINT[dark]);
            skin::quietly(|| {
                ivars.fill.setPath(Some(&path));
                ivars.fill.setFillColor(Some(&tint.cg_alpha(0.55)));
                ivars.fill.setHidden(false);
                ivars.edge.setPath(Some(&path));
                ivars.edge.setStrokeColor(Some(&palette.cg(Token::Accent)));
                ivars.edge.setLineWidth(RING);
                ivars.edge.setLineDashPattern(Some(&dashes()));
                ivars.edge.setHidden(false);
            });
            return;
        }
        let look = super::drag::hollow_look(palette);
        // Its top edge's shadow: the shape less itself a little lower.
        let lower = pebble::path(
            CGRect::new(
                CGPoint::new(1.0, -2.0),
                CGSize::new(size.width - 2.0, size.height - 2.0),
            ),
            radii,
        );
        let crescent = objc2_core_graphics::CGMutablePath::new();
        // SAFETY: paths made here, added into one made here.
        unsafe {
            objc2_core_graphics::CGMutablePath::add_path(
                Some(&crescent),
                std::ptr::null(),
                Some(&path),
            );
            objc2_core_graphics::CGMutablePath::add_path(
                Some(&crescent),
                std::ptr::null(),
                Some(&lower),
            );
        }
        skin::quietly(|| {
            ivars.fill.setPath(Some(&path));
            ivars
                .fill
                .setFillColor(Some(&look.sink.cg_alpha(look.sink_alpha)));
            ivars.fill.setHidden(false);
            ivars.cast.setPath(Some(&crescent));
            // SAFETY: the fill rule constants are immutable statics.
            ivars
                .cast
                .setFillRule(unsafe { objc2_quartz_core::kCAFillRuleEvenOdd });
            ivars.cast.setFillColor(Some(
                &look.shadow.cg_alpha(look.shadow_opacity * look.sink_alpha),
            ));
            ivars.cast.setHidden(false);
        });
    }

    /// A picker's tile: its fill on its shadow (flat within a quiet edge
    /// for a card in the pocket already), its tint and ring, its chip and
    /// icon, its title beside them, its mark and its note under them.
    fn draw_pick(&self, palette: &Palette, size: NSSize, active: bool, enabled: bool) {
        let ivars = self.ivars();
        let flags = ivars.flags.get();
        let rect = CGRect::new(CGPoint::ZERO, CGSize::new(size.width, size.height));
        let radii = Radii::of(PebbleSize::L, Variant::A).fitted(size.width, size.height);
        let dark = usize::from(palette.mode == Mode::Dark);
        let mut row = ivars.row.borrow_mut();
        let Some(parts) = row.as_mut() else {
            return;
        };
        let content = parts.content.clone();
        let held = !content.mark.is_empty();
        let lit = enabled && (active || flags.hovered || flags.focused);
        let ringed = enabled && (active || flags.focused);
        let base = if held { Token::Paper } else { Token::Paper2 };
        let fill = if lit {
            Some(
                palette
                    .rgb(base)
                    .mix(palette.rgb(Token::Accent), PICK_TINT[dark]),
            )
        } else if held {
            None
        } else {
            Some(palette.rgb(Token::Paper2))
        };
        let path = pebble::path(pebble::inset(rect, 0.75), radii);
        let lower = pebble::path(
            CGRect::new(
                CGPoint::new(0.0, -2.0),
                CGSize::new(size.width, size.height),
            ),
            radii,
        );
        let (title_lines, note_lines) = pick_lines(&content, size.width);
        let ink = if !enabled {
            Token::Hint
        } else if held {
            Token::Ink2
        } else {
            Token::Ink
        };
        let note_ink = if !enabled {
            Token::Ink2
        } else if content.warn {
            Token::Accent
        } else {
            Token::Ink2
        };
        let icon_ink = if !enabled {
            Token::Hint
        } else if held {
            Token::Ink2
        } else {
            Token::Accent
        };
        let title_line = pick_title().line_height;
        let line = pick_line().line_height;
        let top = size.height - PICK_PAD;
        let row_h = PICK_CHIP.max(title_lines.len() as f64 * title_line);
        let chip = CGRect::new(
            CGPoint::new(PICK_PAD, (top - row_h / 2.0 - PICK_CHIP / 2.0).round()),
            CGSize::new(PICK_CHIP, PICK_CHIP),
        );
        let chip_radii = Radii::of(PebbleSize::S, Variant::A).fitted(PICK_CHIP, PICK_CHIP);
        let scale = skin::backing_scale(self);
        parts.heading.show(&title_lines, palette.rgb(ink));
        parts.lines.show(&note_lines, palette.rgb(note_ink));
        parts.mark.set(&content.mark, palette, Token::Accent);
        // Over the tile: its chip, its icon, its check.
        let glyphs = CALayer::new();
        let chip_shape = CAShapeLayer::new();
        chip_shape.setPath(Some(&pebble::path(pebble::inset(chip, 0.5), chip_radii)));
        chip_shape.setFillColor(Some(&palette.cg(if held {
            Token::Paper2
        } else {
            Token::Paper
        })));
        if content.hollow {
            chip_shape.setStrokeColor(Some(&palette.rgb(Token::Ink2).cg_alpha(0.6)));
            chip_shape.setLineWidth(1.2);
            chip_shape.setLineDashPattern(Some(&small_dashes()));
        }
        glyphs.addSublayer(&chip_shape);
        if let Some(icon) = content.icon {
            let glyph = icon.layer(PICK_ICON, palette.rgb(icon_ink));
            glyph.setPosition(CGPoint::new(
                chip.origin.x + PICK_CHIP / 2.0,
                chip.origin.y + PICK_CHIP / 2.0,
            ));
            glyphs.addSublayer(&glyph);
        }
        // Its shadow first (the bottom layer), then the tile, filled and
        // ringed in one shape over it.
        let edge = if ringed {
            Some((palette.cg(Token::Accent), 1.5))
        } else if held {
            Some((palette.rgb(Token::Ink2).cg_alpha(PICK_HELD_EDGE), 1.25))
        } else {
            None
        };
        skin::quietly(|| {
            if !held && enabled {
                ivars.fill.setPath(Some(&lower));
                ivars.fill.setFillColor(Some(&palette.cg(Token::Cast)));
                ivars.fill.setHidden(false);
            }
            ivars.disc.setPath(Some(&path));
            if let Some(fill) = fill {
                ivars.disc.setFillColor(Some(&fill.cg()));
            }
            if let Some((color, width)) = &edge {
                ivars.disc.setStrokeColor(Some(color));
                ivars.disc.setLineWidth(*width);
            }
            ivars.disc.setHidden(false);
            for layer in [&*parts.heading.layer, &*parts.lines.layer] {
                layer.setHidden(false);
            }
            for layer in parts.heading.line_layers().chain(parts.lines.line_layers()) {
                layer.setContentsScale(scale);
            }
            parts.mark.layer.setHidden(!held);
            parts.mark.layer.setContentsScale(scale);
        });
        // The title beside the chip, centred on its row.
        let title_x = PICK_PAD + PICK_CHIP + PICK_TITLE_GAP;
        let block = title_lines.len() as f64 * title_line;
        let title_top = top - (row_h - block) / 2.0;
        let at: Vec<(f64, f64)> = (0..title_lines.len())
            .map(|i| (title_x, title_top - (i as f64 + 0.5) * title_line))
            .collect();
        let whole = CGSize::new(size.width, size.height);
        parts.heading.place_at(&at, whole);
        // Under them, its mark (a check, its words), then its note.
        let mut y = top - row_h - PICK_LINES_GAP;
        if held {
            let middle = y - line / 2.0;
            let check = Icon::Check.layer(12.0, palette.rgb(Token::Accent));
            check.setPosition(CGPoint::new(PICK_PAD + 6.0, middle));
            glyphs.addSublayer(&check);
            parts.mark.place(PICK_PAD + 16.0, middle);
            y -= line;
        }
        let at: Vec<(f64, f64)> = (0..note_lines.len())
            .map(|i| (PICK_PAD, y - (i as f64 + 0.5) * line))
            .collect();
        parts.lines.place_at(&at, whole);
        drop(row);
        self.add_glyph(glyphs);
    }

    /// A ghost: its `paper2` pebble, its dashed edge, its words.
    fn draw_ghost(&self, palette: &Palette, size: NSSize) {
        let ivars = self.ivars();
        let rect = CGRect::new(CGPoint::ZERO, CGSize::new(size.width, size.height));
        let radii = ivars
            .radii
            .get()
            .unwrap_or_else(|| Radii::of(PebbleSize::L, Variant::A))
            .fitted(size.width, size.height);
        let path = pebble::path(pebble::inset(rect, PLUS_EDGE / 2.0), radii);
        let flags = ivars.flags.get();
        let edge = if ivars.marked.get() || flags.focused {
            palette.cg(Token::Accent)
        } else {
            palette.rgb(Token::Ink2).cg_alpha(PLUS_EDGE_ALPHA)
        };
        skin::quietly(|| {
            ivars.fill.setPath(Some(&path));
            ivars.fill.setFillColor(Some(&palette.cg(Token::Paper2)));
            ivars.fill.setHidden(false);
            ivars.edge.setPath(Some(&path));
            ivars.edge.setStrokeColor(Some(&edge));
            ivars.edge.setLineWidth(PLUS_EDGE);
            ivars.edge.setLineDashPattern(Some(&dashes()));
            ivars.edge.setHidden(false);
        });
        let mut row = ivars.row.borrow_mut();
        let Some(parts) = row.as_mut() else {
            return;
        };
        let pad = 16.0;
        let width = (size.width - 2.0 * pad).max(0.0);
        let content = parts.content.clone();
        parts.title.set(&content.title, palette, Token::Ink2);
        parts.title.limit(width);
        parts.note.set(&content.note, palette, Token::Ink2);
        parts.note.limit(width);
        let scale = skin::backing_scale(self);
        skin::quietly(|| {
            for line in [&parts.title, &parts.note] {
                line.layer.setHidden(false);
                line.layer.setContentsScale(scale);
            }
        });
        let middle = size.height / 2.0;
        if content.note.is_empty() {
            parts.title.place(pad, middle);
            parts.note.layer.setHidden(true);
        } else {
            parts.title.place(pad, middle + 10.0);
            parts.note.place(pad, middle - 10.0);
        }
    }

    fn add_glyph(&self, glyph: Retained<CALayer>) {
        if let Some(layer) = self.layer() {
            skin::set_scale(&glyph, skin::backing_scale(self));
            layer.addSublayer(&glyph);
        }
        self.ivars().glyph.replace(Some(glyph));
    }
}

fn dashes() -> Retained<NSArray<NSNumber>> {
    NSArray::from_retained_slice(&[NSNumber::new_f64(DASH.0), NSNumber::new_f64(DASH.1)])
}

/// A chip's dashes, finer than an edge's.
fn small_dashes() -> Retained<NSArray<NSNumber>> {
    NSArray::from_retained_slice(&[NSNumber::new_f64(3.0), NSNumber::new_f64(3.0)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ten points a letter.
    fn letters(text: &str) -> f64 {
        10.0 * text.chars().count() as f64
    }

    #[test]
    fn a_tiles_text_takes_two_lines_at_most_the_last_cut() {
        assert_eq!(lines_within("Battery", 100.0, 2, letters), ["Battery"]);
        assert_eq!(
            lines_within("Let Wibble pick", 100.0, 2, letters),
            ["Let Wibble", "pick"]
        );
        let cut = lines_within("one two three four five six", 100.0, 2, letters);
        assert_eq!(cut.len(), 2);
        assert!(cut[1].ends_with('…'), "{cut:?}");
        assert!(cut.iter().all(|line| letters(line) <= 100.0), "{cut:?}");
        assert!(lines_within("", 100.0, 2, letters).is_empty());
    }

    #[test]
    fn a_tile_is_as_tall_as_its_chip_or_its_title_and_its_lines() {
        let one = pick_height_of(1, false, 0, 21.0, 17.0);
        assert_eq!(one, 2.0 * PICK_PAD + PICK_CHIP);
        // A note under it; a title on two lines, taller than the chip.
        assert_eq!(
            pick_height_of(1, false, 1, 21.0, 17.0),
            one + PICK_LINES_GAP + 17.0
        );
        assert_eq!(
            pick_height_of(2, false, 1, 21.0, 17.0),
            2.0 * PICK_PAD + 42.0 + PICK_LINES_GAP + 17.0
        );
        // The mark of a card in the pocket is a line of its own.
        assert_eq!(
            pick_height_of(1, true, 1, 21.0, 17.0),
            pick_height_of(1, false, 2, 21.0, 17.0)
        );
    }
}
