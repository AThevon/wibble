//! A choice whose options are stacked one per line ([`OptionList`]), each
//! an [`OptionRow`]: a small drawing before its title when it has one
//! (`schematic`), or a kind of wibble's portrait (`ui::portraits`), a note under the title (what it needs, what it does), a
//! state at the end of the line. As a side list's entry: no fill of its
//! own; hovered the quiet fill of what it sits on, chosen an accent tint
//! with its title in `accent` (never a light fill on a dark page). An
//! option that cannot be chosen now keeps its note readable and its
//! drawing in `hint`, takes no click and no keyboard. To VoiceOver the
//! list is a radio group of radio buttons.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityPostNotification, NSAccessibilityRadioButtonRole,
    NSAccessibilityRadioGroupRole, NSAccessibilityValueChangedNotification, NSCursor, NSEvent,
    NSFocusRingType, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CALayer, CAShapeLayer};

use super::schematic::{self, BOX, Glyph, Mark, Rect};
use crate::module::pocket::Tint;
use crate::ui::design::palette::{self, Mode, Palette, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::skin::{self, Flags, Line, Motion, Skin, Surface};
use crate::ui::top_down::TopDownView;

/// From the row's edge to its drawing or text, and after the drawing.
const PADDING: f64 = space::M;
const GLYPH_GAP: f64 = space::M;
const STATE_GAP: f64 = space::S;
/// Between two rows.
const ROW_GAP: f64 = space::XXS;
/// The accent tint of the chosen option, in light and dark.
const TINT: [f64; 2] = [0.12, 0.2];
const TINT_MORE: f64 = 0.05;
/// Between the title's line and the note's.
const NOTE_GAP: f64 = 1.0;
/// A kind's portrait, square, and the room over and under it.
const PORTRAIT: f64 = 44.0;
const PORTRAIT_ROOM: f64 = space::XS;

/// The colour a tint's dot is drawn in.
pub fn tint_token(tint: Tint) -> Token {
    match tint {
        Tint::Plain => Token::Paper,
        Tint::Accent => Token::Accent,
        Tint::Loop => Token::Loop,
        Tint::Moss => Token::Moss,
        Tint::Soil => Token::Soil,
    }
}

/// One option, as data.
#[derive(Clone, Debug, PartialEq)]
pub struct Opt {
    pub title: String,
    pub note: Option<String>,
    pub state: Option<String>,
    pub glyph: Option<Glyph>,
    /// A kind of wibble's id: its portrait before the title, in place of a
    /// drawing (a quiet pebble until it is drawn).
    pub portrait: Option<&'static str>,
    pub enabled: bool,
}

impl Opt {
    pub fn new(title: impl Into<String>) -> Opt {
        Opt {
            title: title.into(),
            note: None,
            state: None,
            glyph: None,
            portrait: None,
            enabled: true,
        }
    }

    pub fn portrait(self, kind: &'static str) -> Opt {
        Opt {
            portrait: Some(kind),
            ..self
        }
    }

    pub fn glyph(self, glyph: Glyph) -> Opt {
        Opt {
            glyph: Some(glyph),
            ..self
        }
    }

    pub fn note(self, note: Option<String>) -> Opt {
        Opt { note, ..self }
    }

    pub fn state(self, state: Option<String>) -> Opt {
        Opt { state, ..self }
    }

    pub fn enabled(self, enabled: bool) -> Opt {
        Opt { enabled, ..self }
    }
}

pub struct OptionRowIvars {
    opt: RefCell<Opt>,
    selected: Cell<bool>,
    surface: Cell<Surface>,
    variant: Cell<Variant>,
    flags: Cell<Flags>,
    action: RefCell<Option<Rc<dyn Fn()>>>,
    skin: RefCell<Option<Skin>>,
    tint: Retained<CAShapeLayer>,
    glyph: Retained<CALayer>,
    title_line: RefCell<Line>,
    note_line: RefCell<Line>,
    state_line: RefCell<Line>,
    /// Room kept free at its end for what a page draws there (a colour's
    /// dot): its words and its state stop short of it.
    trailing: Cell<f64>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleOptionRow"]
    #[ivars = OptionRowIvars]
    pub struct OptionRow;

    impl OptionRow {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            self.ivars().opt.borrow().enabled
                && !crate::ui::design::views::button::clicking(self.mtm())
        }

        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            self.update(|flags| flags.focused = true);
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
            if matches!(keys.as_deref(), Some(" " | "\r")) {
                self.update(|flags| flags.pressed = true);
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
            if self.ivars().opt.borrow().enabled {
                self.addCursorRect_cursor(self.bounds(), &NSCursor::pointingHandCursor());
            }
        }

        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, size: NSSize) {
            // SAFETY: forwards the size to NSView.
            unsafe { msg_send![super(self), setFrameSize: size] }
            self.layout_row();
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
            let opt = self.ivars().opt.borrow();
            let mut label = opt.title.clone();
            for more in [&opt.state, &opt.note].into_iter().flatten() {
                label.push_str(", ");
                label.push_str(more);
            }
            Some(NSString::from_str(&label))
        }

        #[unsafe(method_id(accessibilityValue))]
        fn accessibility_value(&self) -> Option<Retained<AnyObject>> {
            let selected = NSNumber::new_bool(self.ivars().selected.get());
            Some(Retained::into_super(Retained::into_super(Retained::into_super(selected))))
        }

        #[unsafe(method(isAccessibilitySelected))]
        fn accessibility_selected(&self) -> bool {
            self.ivars().selected.get()
        }

        #[unsafe(method(isAccessibilityEnabled))]
        fn accessibility_enabled(&self) -> bool {
            self.ivars().opt.borrow().enabled
        }
    }
);

impl OptionRow {
    pub fn new(mtm: MainThreadMarker, opt: Opt, surface: Surface) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(OptionRowIvars {
            opt: RefCell::new(opt),
            selected: Cell::new(false),
            surface: Cell::new(surface),
            variant: Cell::new(Variant::A),
            flags: Cell::new(Flags::default()),
            action: RefCell::new(None),
            skin: RefCell::new(None),
            tint: CAShapeLayer::new(),
            glyph: CALayer::new(),
            title_line: RefCell::new(Line::new(Role::Body.style())),
            note_line: RefCell::new(Line::new(Role::Small.style())),
            state_line: RefCell::new(Line::new(Role::Small.style())),
            trailing: Cell::new(0.0),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(200.0, space::HEIGHT_M));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let row: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        row.setFocusRingType(NSFocusRingType::None);
        let skin = Skin::new(&row);
        skin.set_bare(true);
        let ivars = row.ivars();
        skin.body.insertSublayer_atIndex(&ivars.tint, 1);
        skin.body.addSublayer(&ivars.glyph);
        skin.body.addSublayer(&ivars.title_line.borrow().layer);
        skin.body.addSublayer(&ivars.note_line.borrow().layer);
        skin.body.addSublayer(&ivars.state_line.borrow().layer);
        ivars.skin.replace(Some(skin));
        row.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        row.setAccessibilityRole(Some(unsafe { NSAccessibilityRadioButtonRole }));
        skin::track_pointer(&row, false);
        palette::watch(&*row, Self::restyle);
        row.restyle();
        row
    }

    /// Its height: one line, or two with a note; a portrait's room at least.
    pub fn height(&self) -> f64 {
        let opt = self.ivars().opt.borrow();
        let lines = if opt.note.is_some() {
            space::HEIGHT_M + Role::Small.style().line_height
        } else {
            space::HEIGHT_M
        };
        if opt.portrait.is_some() {
            lines.max(PORTRAIT + 2.0 * PORTRAIT_ROOM)
        } else {
            lines
        }
    }

    pub fn set_action(&self, action: impl Fn() + 'static) {
        self.ivars().action.replace(Some(Rc::new(action)));
    }

    /// Keeps `room` free at its end, for something the page draws there.
    pub fn set_trailing(&self, room: f64) {
        if (self.ivars().trailing.replace(room) - room).abs() > f64::EPSILON {
            self.layout_row();
        }
    }

    pub fn set_index(&self, index: usize) {
        self.ivars().variant.set(Variant::nth(index));
        self.layout_row();
    }

    pub fn set_opt(&self, opt: Opt) {
        if *self.ivars().opt.borrow() != opt {
            self.ivars().opt.replace(opt);
            self.restyle();
            if let Some(window) = self.window() {
                window.invalidateCursorRectsForView(self);
            }
        }
    }

    pub fn opt(&self) -> Opt {
        self.ivars().opt.borrow().clone()
    }

    pub fn set_selected(&self, selected: bool) {
        if self.ivars().selected.replace(selected) != selected {
            self.restyle();
            let element: &AnyObject = self.as_ref();
            // SAFETY: the row is an accessibility element; the
            // notification is one of AppKit's constants.
            unsafe {
                NSAccessibilityPostNotification(element, NSAccessibilityValueChangedNotification)
            };
        }
    }

    pub fn is_selected(&self) -> bool {
        self.ivars().selected.get()
    }

    /// Chooses it, as a click on it would.
    pub fn press(&self) {
        self.fire();
    }

    fn contains(&self, event: &NSEvent) -> bool {
        let point = self.convertPoint_fromView(event.locationInWindow(), None);
        skin::inside(self.bounds(), point)
    }

    fn fire(&self) {
        if !self.ivars().opt.borrow().enabled {
            return;
        }
        let action = self.ivars().action.borrow().clone();
        if let Some(action) = action {
            action();
        }
    }

    fn update(&self, change: impl FnOnce(&mut Flags)) {
        let mut flags = self.ivars().flags.get();
        change(&mut flags);
        if !self.ivars().opt.borrow().enabled {
            flags.hovered = false;
            flags.pressed = false;
        }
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
        let alpha = TINT[usize::from(palette.mode == Mode::Dark)];
        let tint = if selected {
            Some(
                palette
                    .rgb(Token::Accent)
                    .cg_alpha(if busy { alpha + TINT_MORE } else { alpha }),
            )
        } else if flags.pressed {
            Some(palette.rgb(Token::Accent).cg_alpha(alpha / 2.0))
        } else if flags.hovered {
            Some(palette.cg(ivars.surface.get().quiet_fill()))
        } else {
            None
        };
        skin::quietly(|| ivars.tint.setFillColor(tint.as_deref()));
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            skin.paint(&palette, ivars.surface.get().token(), None, None);
        }
        let opt = ivars.opt.borrow();
        // The accent for what is chosen, unless it is too dark to read on
        // its surface (a deep theme at night): then the ink, in bold.
        let surface = palette.rgb(ivars.surface.get().token());
        let chosen = if palette.rgb(Token::Accent).contrast(surface) >= 3.0 {
            Token::Accent
        } else {
            Token::Ink
        };
        let ink = match (opt.enabled, selected) {
            (false, _) => Token::Ink2,
            (true, true) => chosen,
            (true, false) => Token::Ink,
        };
        {
            let mut title = ivars.title_line.borrow_mut();
            title.style = if selected {
                Role::BodyStrong.style()
            } else {
                Role::Body.style()
            };
            title.set(&opt.title, &palette, ink);
        }
        ivars.note_line.borrow_mut().set(
            opt.note.as_deref().unwrap_or_default(),
            &palette,
            Token::Ink2,
        );
        ivars.state_line.borrow_mut().set(
            opt.state.as_deref().unwrap_or_default(),
            &palette,
            if selected { chosen } else { Token::Ink2 },
        );
        drop(opt);
        self.draw_glyph(&palette);
        self.layout_row();
        self.rescale();
    }

    /// The drawing before the title, in `ink2`, `accent` once chosen,
    /// `hint` while it cannot be chosen.
    fn draw_glyph(&self, palette: &Palette) {
        let ivars = self.ivars();
        let opt = ivars.opt.borrow();
        let color = match (opt.enabled, ivars.selected.get()) {
            (false, _) => Token::Hint,
            (true, true) => Token::Accent,
            (true, false) => Token::Ink2,
        };
        skin::quietly(|| {
            // SAFETY: no sublayer is read while they are let go.
            unsafe { ivars.glyph.setSublayers(None) };
            // SAFETY: a layer's contents may be any CGImage, or none.
            unsafe { ivars.glyph.setContents(None) };
            ivars.glyph.setBackgroundColor(None);
            ivars.glyph.setCornerRadius(0.0);
            if let Some(kind) = opt.portrait {
                match crate::ui::portraits::get(kind) {
                    Some(image) => {
                        let image: &objc2_core_graphics::CGImage = &image;
                        // SAFETY: a CGImage is a valid layer contents.
                        unsafe {
                            ivars.glyph.setContents(Some(
                                &*(image as *const objc2_core_graphics::CGImage)
                                    .cast::<AnyObject>(),
                            ))
                        };
                        // SAFETY: a constant Core Animation exports.
                        ivars.glyph.setContentsGravity(unsafe {
                            objc2_quartz_core::kCAGravityResizeAspect
                        });
                        ivars.glyph.setOpacity(if opt.enabled { 1.0 } else { 0.5 });
                    }
                    None => {
                        // A quiet pebble holds its place until it is drawn.
                        ivars.glyph.setBackgroundColor(Some(
                            &palette.cg(ivars.surface.get().quiet_fill()),
                        ));
                        ivars.glyph.setCornerRadius(PORTRAIT / 2.0);
                    }
                }
            } else if let Some(glyph) = opt.glyph {
                ivars.glyph.setOpacity(1.0);
                draw_marks(&ivars.glyph, &schematic::marks(glyph), palette, color);
            }
        });
    }

    fn rescale(&self) {
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin::set_scale(&skin.body, skin::backing_scale(self));
        }
    }

    fn layout_row(&self) {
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
        let opt = ivars.opt.borrow();
        let line = Role::Body.style().line_height;
        let small = Role::Small.style().line_height;
        // The title's middle, with the note's line under it when there is one.
        let block = if opt.note.is_some() {
            line + NOTE_GAP + small
        } else {
            line
        };
        let top = (height - block) / 2.0;
        let title_mid = height - top - line / 2.0;
        let note_mid = title_mid - line / 2.0 - NOTE_GAP - small / 2.0;
        let glyph_box = if opt.portrait.is_some() {
            (PORTRAIT, PORTRAIT)
        } else {
            BOX
        };
        let glyph_w = if opt.glyph.is_some() || opt.portrait.is_some() {
            glyph_box.0 + GLYPH_GAP
        } else {
            0.0
        };
        skin::quietly(|| {
            ivars.tint.setFrame(local);
            ivars.tint.setPath(Some(&pebble::path(local, radii)));
            ivars.glyph.setFrame(CGRect::new(
                CGPoint::new(PADDING, ((height - glyph_box.1) / 2.0).round()),
                CGSize::new(glyph_box.0, glyph_box.1),
            ));
        });
        let text_x = PADDING + glyph_w;
        let end = width - PADDING - ivars.trailing.get();
        let room = (end - text_x).max(0.0);
        // The state at the end of the row, in its middle, the title and
        // the note stopping short of it: never one over the other.
        let mut state = ivars.state_line.borrow_mut();
        state.limit(room / 2.0);
        let state_w = if opt.state.is_some() {
            state.size.width + STATE_GAP
        } else {
            0.0
        };
        state.place(end - state.size.width, height / 2.0);
        let words = (room - state_w).max(0.0);
        let mut title = ivars.title_line.borrow_mut();
        title.limit(words);
        title.place(text_x, title_mid);
        let mut note = ivars.note_line.borrow_mut();
        note.limit(words);
        note.place(text_x, note_mid);
        skin::quietly(|| note.layer.setHidden(opt.note.is_none()));
    }
}

/// Draws `marks` (top down, in a box of [`BOX`]) as sublayers of `layer`
/// in `color`: cards filled, the chat outlined with two lines of words,
/// empty cells outlined, a tint's dot in its colour.
pub fn draw_marks(layer: &CALayer, marks: &[Mark], palette: &Palette, color: Token) {
    let flip = |r: Rect| {
        CGRect::new(
            CGPoint::new(r.x, BOX.1 - r.y - r.h),
            CGSize::new(r.w.max(0.0), r.h.max(0.0)),
        )
    };
    let shape = |rect: CGRect, radius: f64| {
        let shape = CAShapeLayer::new();
        shape.setPath(Some(&pebble::path(rect, Radii::uniform(radius))));
        shape
    };
    let ink = palette.cg(color);
    for mark in marks {
        match *mark {
            Mark::Card(r) => {
                let s = shape(flip(r), 2.0);
                s.setFillColor(Some(&ink));
                layer.addSublayer(&s);
            }
            Mark::Creature(r) => {
                let s = shape(flip(r), r.w / 2.0);
                s.setFillColor(Some(&ink));
                layer.addSublayer(&s);
            }
            Mark::Silhouette(r) => {
                let kind = crate::ui::design::habitat::current().creature;
                let icon = crate::ui::design::Icon::kind(kind).layer(r.w, palette.rgb(color));
                icon.setFrame(flip(r));
                layer.addSublayer(&icon);
            }
            Mark::Cell(r) | Mark::Chat(r) => {
                let s = shape(pebble::inset(flip(r), 0.75), 2.5);
                s.setFillColor(None);
                s.setStrokeColor(Some(&ink));
                s.setLineWidth(if matches!(mark, Mark::Chat(_)) {
                    1.5
                } else {
                    1.0
                });
                layer.addSublayer(&s);
                if matches!(mark, Mark::Chat(_)) {
                    // Two lines of words, the second shorter.
                    for (i, share) in [0.6, 0.4].into_iter().enumerate() {
                        let w = (r.w - 6.0) * share;
                        let y = r.y + r.h / 2.0 - 2.5 + i as f64 * 3.5;
                        let line = shape(flip(Rect::new(r.x + 3.0, y, w, 1.5)), 0.75);
                        line.setFillColor(Some(&ink));
                        layer.addSublayer(&line);
                    }
                }
            }
            Mark::Swatch(r, tint) => {
                let s = shape(flip(r), r.w / 2.0);
                s.setFillColor(Some(&palette.cg(tint_token(tint))));
                // A rim keeps the plain one (the card's own paper) visible.
                s.setStrokeColor(Some(&palette.cg(Token::Ink2)));
                s.setLineWidth(if tint == Tint::Plain { 1.5 } else { 0.0 });
                layer.addSublayer(&s);
            }
        }
    }
}

/// A closure that may be set later, shared with the views that call it.
pub type Shared<T> = Rc<RefCell<Option<Rc<dyn Fn(T)>>>>;

/// Stacked options, one per line: the chosen one tinted. Lay it out with
/// [`OptionList::fit`].
pub struct OptionList {
    pub view: Retained<TopDownView>,
    rows: Vec<Retained<OptionRow>>,
    surface: Surface,
    mtm: MainThreadMarker,
    action: Shared<usize>,
    /// The rows taken off when the options were built again, kept until
    /// the next time: the one clicked may still be running.
    retired: Vec<Retained<OptionRow>>,
}

impl OptionList {
    pub fn new(mtm: MainThreadMarker, label: &str, surface: Surface) -> OptionList {
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        let view = TopDownView::new(mtm, frame);
        view.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        view.setAccessibilityRole(Some(unsafe { NSAccessibilityRadioGroupRole }));
        view.setAccessibilityLabel(Some(&NSString::from_str(label)));
        OptionList {
            view,
            rows: Vec::new(),
            surface,
            mtm,
            action: Rc::new(RefCell::new(None)),
            retired: Vec::new(),
        }
    }

    /// The options, built anew when their count changes, else updated.
    pub fn set_options(&mut self, opts: Vec<Opt>) {
        if opts.len() != self.rows.len() {
            for row in &self.rows {
                row.removeFromSuperview();
            }
            self.retired = std::mem::take(&mut self.rows);
            for (index, opt) in opts.into_iter().enumerate() {
                let row = OptionRow::new(self.mtm, opt, self.surface);
                row.set_index(index);
                let action = self.action.clone();
                row.set_action(move || {
                    let action = action.borrow().clone();
                    if let Some(action) = action {
                        action(index);
                    }
                });
                self.view.addSubview(&row);
                self.rows.push(row);
            }
        } else {
            for (row, opt) in self.rows.iter().zip(opts) {
                row.set_opt(opt);
            }
        }
    }

    pub fn set_label(&self, label: &str) {
        self.view
            .setAccessibilityLabel(Some(&NSString::from_str(label)));
    }

    /// Runs `action` with the option's place when one is chosen.
    pub fn set_action(&self, action: impl Fn(usize) + 'static) {
        self.action.replace(Some(Rc::new(action)));
    }

    pub fn select(&self, chosen: Option<usize>) {
        for (index, row) in self.rows.iter().enumerate() {
            row.set_selected(Some(index) == chosen);
        }
    }

    pub fn rows(&self) -> &[Retained<OptionRow>] {
        &self.rows
    }

    /// Stacks the rows `width` wide; returns the height, which it takes.
    pub fn fit(&self, width: f64) -> f64 {
        let mut y = 0.0;
        for row in &self.rows {
            let height = row.height();
            row.setFrame(NSRect::new(
                NSPoint::new(0.0, y),
                NSSize::new(width, height),
            ));
            y += height + ROW_GAP;
        }
        let height = (y - ROW_GAP).max(0.0);
        self.view.setFrameSize(NSSize::new(width, height));
        height
    }
}
