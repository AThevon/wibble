//! A choice's sheet (`PickStyle::Row`): pressed, the row's value opens
//! this over the page, in place, under the row when there is room: a
//! floating pebble with the row's title and its options stacked one per
//! line, the one chosen tinted, with their drawings. Choosing one, a
//! click outside it or Esc closes it; the page under it never scrolls.
//!
//! The keyboard goes to the option chosen (else the first) as it opens;
//! the arrows and Tab move between the options and stay in the sheet,
//! Space or Return chooses one. VoiceOver hears the sheet as a dialog
//! named by its title.

use std::cell::RefCell;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityDialogSubrole, NSAccessibilityGroupRole, NSEvent,
    NSEventModifierFlags, NSView,
};
use objc2_core_foundation::CGFloat;
use objc2_foundation::{NSPoint, NSRect, NSSize};
use objc2_quartz_core::{CALayer, CATransaction, CATransform3D};

use crate::ui::design::elevation::Elevation;
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::skin;
use crate::ui::design::views::{Paragraph, Pebble, Surface};
use crate::ui::design::{flourish, keyframes, motion, spring};
use crate::ui::pocket_editor::options::{Opt, OptionList, OptionRow};
use crate::ui::terrarium::opening;
use crate::ui::top_down::TopDownView;

/// The virtual key codes of Esc, Tab and the up and down arrows.
const ESCAPE: u16 = 0x35;
const TAB: u16 = 0x30;
const UP: u16 = 0x7E;
const DOWN: u16 = 0x7D;
/// The sheet at its widest, its padding, the gap under its title, and
/// the least room it keeps from the page's edges.
const WIDTH: f64 = 360.0;
const PAD: f64 = space::M;
const TITLE_GAP: f64 = space::S;
const EDGE: f64 = space::L;

pub struct BackdropIvars {
    close: RefCell<Option<Rc<dyn Fn()>>>,
    /// The options, which the arrows and Tab go through.
    rows: RefCell<Vec<Retained<OptionRow>>>,
}

define_class!(
    /// Over the whole page while a sheet is open: a click on it, outside
    /// the sheet, closes the sheet; so does Esc while it has the keyboard.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleSheetBackdrop"]
    #[ivars = BackdropIvars]
    pub struct SheetBackdrop;

    impl SheetBackdrop {
        #[unsafe(method(isFlipped))]
        fn y_grows_down(&self) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, _event: &NSEvent) {
            self.close();
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let back = event
                .modifierFlags()
                .contains(NSEventModifierFlags::Shift);
            match event.keyCode() {
                ESCAPE => self.close(),
                // The options' own keys (the rows send theirs up here):
                // the keyboard stays in the sheet.
                DOWN => self.step(1),
                UP => self.step(-1),
                TAB => self.step(if back { -1 } else { 1 }),
                _ => {
                    // SAFETY: forwards the event to NSView, up the responder chain.
                    unsafe { msg_send![super(self), keyDown: event] }
                }
            }
        }

        #[unsafe(method(cancelOperation:))]
        fn cancel_operation(&self, _sender: Option<&objc2::runtime::AnyObject>) {
            self.close();
        }
    }
);

impl SheetBackdrop {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(BackdropIvars {
            close: RefCell::new(None),
            rows: RefCell::new(Vec::new()),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }

    fn close(&self) {
        let close = self.ivars().close.borrow().clone();
        if let Some(close) = close {
            close();
        }
    }

    /// The keyboard `by` options on from the one that has it, round the
    /// list, past those that cannot be chosen.
    fn step(&self, by: isize) {
        let rows = self.ivars().rows.borrow();
        let Some(window) = self.window() else {
            return;
        };
        let first = window.firstResponder();
        let at = first.and_then(|first| {
            rows.iter().position(|row| {
                let row: &objc2_app_kit::NSResponder = row;
                std::ptr::eq(row, &*first)
            })
        });
        if let Some(next) = step_to(rows.len(), at, by, |i| rows[i].opt().enabled) {
            let view: &NSView = &rows[next];
            window.makeFirstResponder(Some(view));
        }
    }
}

/// Where the keyboard goes among `count` options from `at` (none: before
/// the first) moving `by`, round the list, skipping those not `usable`.
pub(crate) fn step_to(
    count: usize,
    at: Option<usize>,
    by: isize,
    usable: impl Fn(usize) -> bool,
) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let n = count as isize;
    let mut i = at.map_or(if by > 0 { -1 } else { n }, |at| at as isize);
    for _ in 0..count {
        i = (i + by).rem_euclid(n);
        if usable(i as usize) {
            return Some(i as usize);
        }
    }
    None
}

define_class!(
    /// The sheet itself: takes its clicks, so they never reach the
    /// backdrop under it.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleSheetBody"]
    pub struct SheetBody;

    impl SheetBody {
        #[unsafe(method(isFlipped))]
        fn y_grows_down(&self) -> bool {
            true
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, _event: &NSEvent) {}
    }
);

impl SheetBody {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }
}

/// An open sheet: its views, until it is closed.
pub struct Sheet {
    pub backdrop: Retained<SheetBackdrop>,
    body: Retained<SheetBody>,
    card: Retained<Pebble>,
    content: Retained<TopDownView>,
    title: Retained<Paragraph>,
    list: OptionList,
}

impl Sheet {
    /// A sheet titled `title` over `opts`, `chosen` tinted: `pick` hears
    /// the option chosen, `close` that it should close (a click outside,
    /// Esc). Nothing shows before [`Sheet::place`].
    pub fn new(
        mtm: MainThreadMarker,
        title: &str,
        opts: Vec<Opt>,
        chosen: Option<usize>,
        pick: impl Fn(usize) + 'static,
        close: impl Fn() + 'static,
    ) -> Sheet {
        let backdrop = SheetBackdrop::new(mtm);
        backdrop.ivars().close.replace(Some(Rc::new(close)));
        let body = SheetBody::new(mtm);
        // A dialog named by its title, to VoiceOver.
        body.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        unsafe {
            body.setAccessibilityRole(Some(NSAccessibilityGroupRole));
            body.setAccessibilitySubrole(Some(NSAccessibilityDialogSubrole));
        }
        body.setAccessibilityLabel(Some(&objc2_foundation::NSString::from_str(title)));
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        let card = Pebble::new(
            mtm,
            frame,
            PebbleSize::L,
            Variant::B,
            Token::Paper,
            Elevation::Floating,
        );
        card.set_label(title);
        let content = TopDownView::new(mtm, frame);
        let title_view = Paragraph::new(mtm, title, Role::BodyStrong.style(), Token::Ink, true);
        let mut list = OptionList::new(mtm, title, Surface::Paper);
        list.set_options(opts);
        list.select(chosen);
        list.set_action(pick);
        backdrop.ivars().rows.replace(list.rows().to_vec());
        content.addSubview(&title_view);
        content.addSubview(&list.view);
        body.addSubview(&card);
        body.addSubview(&content);
        backdrop.addSubview(&body);
        Sheet {
            backdrop,
            body,
            card,
            content,
            title: title_view,
            list,
        }
    }

    /// Lays it over `bounds` (the page's), `left` and `width` the room of
    /// the page's column, under `below` (the row's bottom) when it fits,
    /// else above `above` (the row's top), else as high as it must.
    pub fn place(&self, bounds: NSRect, left: f64, width: f64, above: f64, below: f64) {
        self.backdrop.setFrame(bounds);
        let width = width.clamp(1.0, WIDTH);
        let inner = (width - 2.0 * PAD).max(1.0);
        let title = self.title.fit(inner);
        self.title.setFrameOrigin(NSPoint::new(0.0, 0.0));
        let list = self.list.fit(inner);
        self.list
            .view
            .setFrameOrigin(NSPoint::new(0.0, title + TITLE_GAP));
        let height = title + TITLE_GAP + list + 2.0 * PAD;
        let room = bounds.size.height;
        let y = sheet_top(room, height, above, below);
        let x = (left + width.min(WIDTH)).min(bounds.size.width) - width;
        let frame = NSRect::new(NSPoint::new(x.max(0.0), y), NSSize::new(width, height));
        self.body.setFrame(frame);
        let local = NSRect::new(NSPoint::new(0.0, 0.0), frame.size);
        self.card.setFrame(local);
        self.content.setFrame(NSRect::new(
            NSPoint::new(PAD, PAD),
            NSSize::new(inner, height - 2.0 * PAD),
        ));
    }

    /// Grows out of `from` (the row's value, in the backdrop's points):
    /// from the edge of the sheet nearest it, on `flourish::grow_at`, its
    /// paper whole from the first frame and only what it holds fading in
    /// (never the rows under it showing through); a fade alone with
    /// Reduce Motion.
    pub fn grow(&self, from: NSPoint) {
        let Some(layer) = self.body.layer() else {
            return;
        };
        if motion::reduced() {
            spring::fade(&layer);
            return;
        }
        let length = flourish::grow_length();
        let frames = (length * keyframes::RATE).ceil().max(1.0) as usize;
        let at = |i: usize| length * i as f64 / frames as f64;
        let mut transforms: Vec<CATransform3D> = (0..=frames)
            .map(|i| self.grown(&layer, from, Some(at(i))).0)
            .collect();
        let mut alphas: Vec<f64> = (0..=frames)
            .map(|i| self.grown(&layer, from, Some(at(i))).1)
            .collect();
        if let (Some(transform), Some(alpha)) = (transforms.last_mut(), alphas.last_mut()) {
            (*transform, *alpha) = self.grown(&layer, from, None);
        }
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        keyframes::play_transforms(&layer, &transforms, length);
        if let Some(content) = self.content.layer() {
            keyframes::play_numbers(&content, "opacity", &alphas, length);
        }
        CATransaction::commit();
    }

    /// Snapshots: `t` seconds into growing out of `from`, or open with
    /// `None`.
    pub fn pose_grow(&self, from: NSPoint, t: Option<f64>) {
        let Some(layer) = self.body.layer() else {
            return;
        };
        let (transform, alpha) = self.grown(&layer, from, t);
        skin::quietly(|| layer.setTransform(transform));
        // On the view too: an offscreen drawing leaves its layer's out.
        self.content.setAlphaValue(alpha);
    }

    /// The body's transform and opacity `t` seconds into growing out of
    /// `from`: scaled about the point of its edge nearest `from`, that
    /// far toward it.
    fn grown(&self, layer: &CALayer, from: NSPoint, t: Option<f64>) -> (CATransform3D, f64) {
        let (scale, rise, alpha) = t.map_or((1.0, 0.0, 1.0), flourish::grow_at);
        let frame = self.body.frame();
        let (top, bottom) = (frame.origin.y, frame.origin.y + frame.size.height);
        // Top-down: under its row, it grows from its top edge.
        let under = from.y <= top;
        let edge = NSPoint::new(
            from.x
                .clamp(frame.origin.x, frame.origin.x + frame.size.width),
            if under { top } else { bottom },
        );
        let position = layer.position();
        let mut transform =
            opening::transform((scale, scale), edge, NSPoint::new(position.x, position.y));
        let toward = if under { -rise } else { rise };
        transform.m42 += toward as CGFloat;
        (transform, alpha)
    }

    /// Gives the keyboard to the option chosen, else the first one (the
    /// sheet itself when none can be chosen, for Esc).
    pub fn focus(&self) {
        let Some(window) = self.backdrop.window() else {
            return;
        };
        let rows = self.list.rows();
        let chosen = rows
            .iter()
            .position(|row| row.is_selected() && row.opt().enabled);
        let at = chosen.or_else(|| step_to(rows.len(), None, 1, |i| rows[i].opt().enabled));
        match at {
            Some(at) => {
                let view: &NSView = &rows[at];
                window.makeFirstResponder(Some(view));
            }
            None => {
                let view: &NSView = &self.backdrop;
                window.makeFirstResponder(Some(view));
            }
        }
    }
}

/// Where a sheet `height` high goes on a page `room` high, for a row from
/// `above` to `below`: under the row when it fits, else above it, else
/// as low as it fits, never off the page's top.
pub(crate) fn sheet_top(room: f64, height: f64, above: f64, below: f64) -> f64 {
    if below + space::XS + height <= room - EDGE {
        below + space::XS
    } else if above - space::XS - height >= EDGE {
        above - space::XS - height
    } else {
        (room - EDGE - height).max(EDGE.min(room - height).max(0.0))
    }
}
