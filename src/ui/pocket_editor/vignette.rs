//! A pocket in small, on the Pockets page (docs/design.md): its grid of
//! cells, `paper` pebbles on their `cast` shadows on a `paper2` pebble,
//! its name under it; the one in use within an `accent` ring, its name in
//! `accent` with a check. "New" is the same, its pebble a dashed outline
//! with a plus. A radio button to VoiceOver, keyboard focusable, chosen
//! with a click, Space or Return.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityButtonRole, NSAccessibilityRadioButtonRole, NSCursor, NSEvent,
    NSFocusRingType, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CALayer, CAShapeLayer};

use crate::ui::design::icons::Icon;
use crate::ui::design::palette::{self, Mode, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::skin::{self, Line};

/// A vignette's width, its picture's height, and the gap to its name.
pub const WIDTH: f64 = 104.0;
const PICTURE: f64 = 64.0;
const NAME_GAP: f64 = space::XS + space::XXS;
/// Inside the picture, between its cells.
const INSET: f64 = 7.0;
const CELL_GAP: f64 = 3.0;
const CHECK: f64 = 12.0;
/// The ring of the one in use, and the room round it.
const RING: f64 = 2.0;
const ROOM: f64 = 4.0;

/// The vignette's height.
pub fn height() -> f64 {
    ROOM + PICTURE + NAME_GAP + Role::Small.style().line_height + ROOM
}

/// What a vignette shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Shows {
    /// A pocket: its name, its grid (columns, rows), whether it is in use.
    Pocket {
        name: String,
        columns: u8,
        rows: u8,
        chosen: bool,
    },
    /// "New".
    New(String),
}

pub struct VignetteIvars {
    shows: RefCell<Shows>,
    index: Cell<usize>,
    hovered: Cell<bool>,
    focused: Cell<bool>,
    pressed: Cell<bool>,
    action: RefCell<Option<Rc<dyn Fn()>>>,
    layer: Retained<CALayer>,
    name: RefCell<Line>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibblePocketVignette"]
    #[ivars = VignetteIvars]
    pub struct Vignette;

    impl Vignette {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            !crate::ui::design::views::button::clicking(self.mtm())
        }

        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            self.ivars().focused.set(true);
            self.redraw();
            true
        }

        #[unsafe(method(resignFirstResponder))]
        fn resign_first_responder(&self) -> bool {
            self.ivars().focused.set(false);
            self.redraw();
            true
        }

        #[unsafe(method(mouseEntered:))]
        fn mouse_entered(&self, _event: &NSEvent) {
            self.ivars().hovered.set(true);
            self.redraw();
        }

        #[unsafe(method(mouseExited:))]
        fn mouse_exited(&self, _event: &NSEvent) {
            self.ivars().hovered.set(false);
            self.redraw();
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, _event: &NSEvent) {
            self.ivars().pressed.set(true);
            self.redraw();
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            self.ivars().pressed.set(false);
            self.redraw();
            let at = self.convertPoint_fromView(event.locationInWindow(), None);
            if skin::inside(self.bounds(), at) {
                self.fire();
            }
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let keys = event.charactersIgnoringModifiers().map(|keys| keys.to_string());
            if matches!(keys.as_deref(), Some(" " | "\r")) {
                self.fire();
            } else {
                // SAFETY: forwards the event to NSView, up the responder chain.
                unsafe { msg_send![super(self), keyDown: event] }
            }
        }

        #[unsafe(method(resetCursorRects))]
        fn reset_cursor_rects(&self) {
            self.addCursorRect_cursor(self.bounds(), &NSCursor::pointingHandCursor());
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing_changed(&self) {
            skin::set_scale(&self.ivars().layer, skin::backing_scale(self));
        }

        #[unsafe(method(accessibilityPerformPress))]
        fn accessibility_press(&self) -> bool {
            self.fire();
            true
        }
    }
);

impl Vignette {
    pub fn new(mtm: MainThreadMarker, shows: Shows, index: usize) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(VignetteIvars {
            shows: RefCell::new(shows),
            index: Cell::new(index),
            hovered: Cell::new(false),
            focused: Cell::new(false),
            pressed: Cell::new(false),
            action: RefCell::new(None),
            layer: CALayer::new(),
            name: RefCell::new(Line::new(Role::Small.style().weight(600.0))),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, height()));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        view.setFocusRingType(NSFocusRingType::None);
        if let Some(layer) = view.layer() {
            layer.addSublayer(&view.ivars().layer);
        }
        view.setAccessibilityElement(true);
        skin::track_pointer(&view, false);
        palette::watch(&*view, Self::redraw);
        let shows = view.ivars().shows.borrow().clone();
        view.set_shows(shows);
        view
    }

    pub fn set_action(&self, action: impl Fn() + 'static) {
        self.ivars().action.replace(Some(Rc::new(action)));
    }

    pub fn set_shows(&self, shows: Shows) {
        let (role, label, chosen) = match &shows {
            // SAFETY: AppKit's accessibility role constants are immutable statics.
            Shows::Pocket { name, chosen, .. } => (
                unsafe { NSAccessibilityRadioButtonRole },
                name.clone(),
                *chosen,
            ),
            // SAFETY: as above.
            Shows::New(name) => (unsafe { NSAccessibilityButtonRole }, name.clone(), false),
        };
        self.setAccessibilityRole(Some(role));
        self.setAccessibilityLabel(Some(&NSString::from_str(&label)));
        if matches!(shows, Shows::Pocket { .. }) {
            let value = NSNumber::new_bool(chosen);
            let value: &objc2::runtime::AnyObject = &value;
            // SAFETY: a number is a valid accessibility value for a radio button.
            unsafe { self.setAccessibilityValue(Some(value)) };
        }
        self.ivars().shows.replace(shows);
        self.redraw();
    }

    fn fire(&self) {
        let action = self.ivars().action.borrow().clone();
        if let Some(action) = action {
            action();
        }
    }

    fn redraw(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        let shows = ivars.shows.borrow().clone();
        let bounds = self.bounds();
        let height = bounds.size.height;
        let small = Role::Small.style();
        // The picture, y up.
        let picture = CGRect::new(
            CGPoint::new(ROOM, height - ROOM - PICTURE),
            CGSize::new(bounds.size.width - 2.0 * ROOM, PICTURE),
        );
        let radii = Radii::of(PebbleSize::M, Variant::nth(ivars.index.get()));
        let busy = ivars.hovered.get() || ivars.pressed.get();
        let (name, chosen) = match &shows {
            Shows::Pocket { name, chosen, .. } => (name.clone(), *chosen),
            Shows::New(name) => (name.clone(), false),
        };
        skin::quietly(|| {
            ivars.layer.setFrame(bounds);
            // SAFETY: no sublayer is read while they are let go.
            unsafe { ivars.layer.setSublayers(None) };
            let body = CAShapeLayer::new();
            body.setPath(Some(&pebble::path(picture, radii)));
            match &shows {
                Shows::Pocket { columns, rows, .. } => {
                    let fill = if busy { Token::Field } else { Token::Paper2 };
                    body.setFillColor(Some(&palette.cg(fill)));
                    ivars.layer.addSublayer(&body);
                    draw_cells(&ivars.layer, picture, *columns, *rows, &palette);
                }
                Shows::New(_) => {
                    body.setFillColor(
                        if busy {
                            Some(palette.cg(Token::Paper2))
                        } else {
                            None
                        }
                        .as_deref(),
                    );
                    body.setStrokeColor(Some(&palette.cg(Token::Ink2)));
                    body.setLineWidth(1.5);
                    let dash = NSArray::from_retained_slice(&[
                        NSNumber::new_f64(4.0),
                        NSNumber::new_f64(3.0),
                    ]);
                    body.setLineDashPattern(Some(&dash));
                    ivars.layer.addSublayer(&body);
                    let size = space::ICON_M;
                    let plus = Icon::Plus.layer(size, palette.rgb(Token::Ink2));
                    plus.setFrame(CGRect::new(
                        CGPoint::new(
                            (picture.origin.x + (picture.size.width - size) / 2.0).round(),
                            (picture.origin.y + (picture.size.height - size) / 2.0).round(),
                        ),
                        CGSize::new(size, size),
                    ));
                    ivars.layer.addSublayer(&plus);
                }
            }
            if chosen {
                let ring = CAShapeLayer::new();
                ring.setPath(Some(&pebble::ring(
                    picture,
                    radii,
                    space::FOCUS_OFFSET,
                    RING,
                )));
                // SAFETY: Core Animation's fill rule constants are immutable statics.
                ring.setFillRule(unsafe { objc2_quartz_core::kCAFillRuleEvenOdd });
                ring.setFillColor(Some(&palette.cg(Token::Accent)));
                ivars.layer.addSublayer(&ring);
            }
            if ivars.focused.get() {
                let offset = space::FOCUS_OFFSET + if chosen { RING } else { 0.0 };
                let ring = CAShapeLayer::new();
                ring.setPath(Some(&pebble::ring(
                    picture,
                    radii,
                    offset,
                    space::FOCUS_WIDTH,
                )));
                // SAFETY: as above.
                ring.setFillRule(unsafe { objc2_quartz_core::kCAFillRuleEvenOdd });
                ring.setFillColor(Some(&palette.cg(Token::Loop)));
                ivars.layer.addSublayer(&ring);
                if palette.mode == Mode::Light {
                    let edge = CAShapeLayer::new();
                    edge.setPath(Some(&pebble::ring(
                        picture,
                        radii,
                        offset + space::FOCUS_WIDTH,
                        1.0,
                    )));
                    // SAFETY: as above.
                    edge.setFillRule(unsafe { objc2_quartz_core::kCAFillRuleEvenOdd });
                    edge.setFillColor(Some(&palette.cg(Token::LoopInk)));
                    ivars.layer.addSublayer(&edge);
                }
            }
            // The name, a check after it when in use.
            let ink = if chosen { Token::Accent } else { Token::Ink };
            let mid = ROOM + small.line_height / 2.0;
            let mut line = ivars.name.borrow_mut();
            line.set(&name, &palette, ink);
            let room = picture.size.width - if chosen { CHECK + space::XS } else { 0.0 };
            line.limit(room.max(1.0));
            line.place(ROOM, mid);
            ivars.layer.addSublayer(&line.layer);
            if chosen {
                let check = Icon::Check.layer(CHECK, palette.rgb(Token::Accent));
                check.setFrame(CGRect::new(
                    CGPoint::new(
                        (ROOM + line.size.width + space::XS).round(),
                        (mid - CHECK / 2.0).round(),
                    ),
                    CGSize::new(CHECK, CHECK),
                ));
                ivars.layer.addSublayer(&check);
            }
        });
        skin::set_scale(&ivars.layer, skin::backing_scale(self));
    }
}

/// The grid's cells in `picture`, `paper` on their `cast` shadows.
fn draw_cells(layer: &CALayer, picture: CGRect, columns: u8, rows: u8, palette: &palette::Palette) {
    if columns == 0 || rows == 0 {
        return;
    }
    let (c, r) = (f64::from(columns), f64::from(rows));
    let inner_w = picture.size.width - 2.0 * INSET;
    let inner_h = picture.size.height - 2.0 * INSET - 1.5;
    let w = (inner_w - (c - 1.0) * CELL_GAP) / c;
    let h = (inner_h - (r - 1.0) * CELL_GAP) / r;
    for row in 0..rows {
        for column in 0..columns {
            let x = picture.origin.x + INSET + f64::from(column) * (w + CELL_GAP);
            // Row 0 at the top: y up.
            let y = picture.origin.y + picture.size.height
                - INSET
                - h
                - f64::from(row) * (h + CELL_GAP);
            let radii = Radii::uniform(3.5);
            let shadow = CAShapeLayer::new();
            shadow.setPath(Some(&pebble::path(
                CGRect::new(CGPoint::new(x, y - 1.5), CGSize::new(w, h)),
                radii,
            )));
            shadow.setFillColor(Some(&palette.cg(Token::Cast)));
            layer.addSublayer(&shadow);
            let cell = CAShapeLayer::new();
            cell.setPath(Some(&pebble::path(
                CGRect::new(CGPoint::new(x, y), CGSize::new(w, h)),
                radii,
            )));
            cell.setFillColor(Some(&palette.cg(Token::Paper)));
            layer.addSublayer(&cell);
        }
    }
}

/// The views of a row of vignettes laid out from `x`, `y` in `width`,
/// wrapping: their height.
pub fn lay_out(views: &[Retained<Vignette>], x: f64, y: f64, width: f64) -> f64 {
    let gap = space::S;
    let mut at = (x, y);
    let h = height();
    for view in views {
        if at.0 > x && at.0 + WIDTH > x + width {
            at = (x, at.1 + h + gap);
        }
        let v: &NSView = view;
        v.setFrame(NSRect::new(NSPoint::new(at.0, at.1), NSSize::new(WIDTH, h)));
        at.0 += WIDTH + gap;
    }
    if views.is_empty() { 0.0 } else { at.1 + h - y }
}
