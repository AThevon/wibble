//! A clickable pebble (docs/design.md): a nav entry, the primary and
//! secondary buttons, a tab or a small action on a sheet.
//! Drawn in layers, no AppKit bezel; keyboard focusable, pressed by Space
//! or Return, and a button to VoiceOver.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{
    AllocAnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityButtonRole, NSApplication, NSCursor, NSEvent, NSEventType,
    NSFocusRingType, NSTrackingArea, NSTrackingAreaOptions, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::CALayer;

use super::badge::BadgeLayers;
use super::skin::{self, Edge, Flags, Line, Motion, Skin, State, Surface};
use crate::ui::design::elevation::{Elevation, Shadow};
use crate::ui::design::icons::{self, Icon};
use crate::ui::design::palette::{self, Palette, Token};
use crate::ui::design::pebble::{PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::{Role, TextStyle};

/// Around a compact button's icon, on each side.
const COMPACT_PAD: f64 = 8.0;
/// A check's side, and its rim while empty.
pub const CHECK: f64 = 22.0;
const CHECK_RIM: Edge = Edge {
    color: Token::Ink2,
    gap: -2.0,
    width: 2.0,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ButtonKind {
    /// A nav entry: paper2 and ink, accent once selected.
    Nav,
    /// The page's main action: accent.
    Primary,
    /// The primary action inside the input (send): accent and flat, small
    /// enough to sit in the field with room around it.
    Send,
    /// A round box to tick (a to-do), [`CHECK`] across and flat: its
    /// surface's color with a 2 pt `ink2` rim inside while empty (3:1 on
    /// paper), `chosen` once selected.
    Check,
    /// Another action: paper2.
    Secondary,
    /// A page's tab on its sheet, or a small action beside them: paper2,
    /// accent once selected.
    Tab,
}

impl ButtonKind {
    pub const ALL: [ButtonKind; 6] = [
        ButtonKind::Nav,
        ButtonKind::Primary,
        ButtonKind::Send,
        ButtonKind::Check,
        ButtonKind::Secondary,
        ButtonKind::Tab,
    ];

    fn size(self) -> PebbleSize {
        match self {
            ButtonKind::Tab | ButtonKind::Send | ButtonKind::Check => PebbleSize::S,
            _ => PebbleSize::M,
        }
    }

    /// The pebble's drawn height; the view may be taller to make the hit
    /// target, the pebble then sits in its middle.
    pub fn height(self) -> f64 {
        match self {
            ButtonKind::Nav => space::HEIGHT_NAV,
            ButtonKind::Primary | ButtonKind::Secondary => space::HEIGHT_M,
            ButtonKind::Tab | ButtonKind::Send => space::HEIGHT_S,
            ButtonKind::Check => CHECK,
        }
    }

    /// The view's height: the pebble's, at least the minimum hit target.
    pub fn view_height(self) -> f64 {
        self.height().max(space::MIN_HIT)
    }

    /// The width a button of this kind takes with `label` alone (no icon,
    /// no badge), as [`PebbleButton::fitting_width`] gives it once made.
    pub fn fitting_width_of(self, label: &str) -> f64 {
        let (lead, trail) = self.padding();
        let text = if label.is_empty() {
            0.0
        } else {
            let string = self
                .style()
                .attributed(label, &objc2_app_kit::NSColor::blackColor());
            objc2_app_kit::NSAttributedStringNSStringDrawing::size(&*string)
                .width
                .ceil()
        };
        (lead + trail + text).ceil().max(self.height())
    }

    fn style(self) -> TextStyle {
        match self {
            ButtonKind::Nav => Role::Body.style().weight(500.0),
            ButtonKind::Primary | ButtonKind::Secondary | ButtonKind::Send | ButtonKind::Check => {
                Role::BodyStrong.style()
            }
            ButtonKind::Tab => Role::Small.style().weight(600.0),
        }
    }

    /// Fill, text and shadow, as `selected` (a nav entry) says, on
    /// `surface` (the paper under it).
    fn colors(self, selected: bool, surface: Surface) -> (Token, Token, Elevation, Token) {
        match self {
            ButtonKind::Check if selected => (
                Token::Chosen,
                Token::OnChosen,
                Elevation::Flat,
                Token::ChosenCast,
            ),
            ButtonKind::Nav | ButtonKind::Tab if selected => (
                Token::Chosen,
                Token::OnChosen,
                Elevation::Raised,
                Token::ChosenCast,
            ),
            // On the sky: its shadow follows the sky's phase.
            ButtonKind::Nav => (Token::Paper2, Token::Ink, Elevation::Raised, Token::SkyCast),
            ButtonKind::Secondary | ButtonKind::Tab => (
                surface.quiet_fill(),
                Token::Ink,
                Elevation::Raised,
                Token::Cast,
            ),
            ButtonKind::Check => (surface.token(), Token::Ink, Elevation::Flat, Token::Cast),
            ButtonKind::Primary => (
                Token::Accent,
                Token::OnAccent,
                Elevation::Raised,
                Token::AccentCast,
            ),
            // Inside its field, flat: part of it, not stuck on it.
            ButtonKind::Send => (
                Token::Accent,
                Token::OnAccent,
                Elevation::Flat,
                Token::AccentCast,
            ),
        }
    }

    /// Space before and after the content.
    fn padding(self) -> (f64, f64) {
        match self {
            ButtonKind::Nav => (12.0, 12.0),
            ButtonKind::Primary | ButtonKind::Secondary => (16.0, 16.0),
            ButtonKind::Send => (11.0, 11.0),
            ButtonKind::Check => (4.5, 4.5),
            ButtonKind::Tab => (11.0, 12.0),
        }
    }

    fn icon_size(self) -> f64 {
        match self {
            ButtonKind::Send => 15.0,
            ButtonKind::Check => 13.0,
            ButtonKind::Tab => 14.0,
            _ => 18.0,
        }
    }

    fn gap(self) -> f64 {
        match self {
            ButtonKind::Tab | ButtonKind::Send | ButtonKind::Check => 6.0,
            _ => 9.0,
        }
    }
}

/// A button's content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ButtonContent {
    pub label: String,
    pub icon: Option<Icon>,
    /// A counter after the label: hot when above 0.
    pub count: Option<u32>,
}

pub struct ButtonIvars {
    kind: Cell<ButtonKind>,
    /// An icon alone, in a pebble about as wide as it is high.
    compact: Cell<bool>,
    surface: Cell<Surface>,
    variant: Cell<Variant>,
    /// The tilt's sign on hover, alternating between neighbours.
    tilt: Cell<f64>,
    selected: Cell<bool>,
    /// Selected, its accent drawn by a pebble sliding behind it (the nav's).
    slid: Cell<bool>,
    flags: Cell<Flags>,
    content: RefCell<ButtonContent>,
    /// What VoiceOver reads when it is not the label.
    spoken: RefCell<Option<String>>,
    action: RefCell<Option<Rc<dyn Fn()>>>,
    skin: RefCell<Option<Skin>>,
    line: RefCell<Option<Line>>,
    icon: RefCell<Option<Retained<CALayer>>>,
    /// An icon after the label: where it leads (out of Wibble).
    after: Cell<Option<Icon>>,
    after_layer: RefCell<Option<Retained<CALayer>>>,
    badge: RefCell<Option<BadgeLayers>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibblePebbleButton"]
    #[ivars = ButtonIvars]
    pub struct PebbleButton;

    impl PebbleButton {
        // The keyboard's focus only: a click presses the button and leaves
        // the focus where it was (the input keeps the caret, no ring shows).
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            !self.ivars().flags.get().disabled && !clicking(self.mtm())
        }

        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            self.update(|flags| flags.focused = true);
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
            if !self.ivars().flags.get().disabled {
                self.addCursorRect_cursor(self.bounds(), &NSCursor::pointingHandCursor());
            }
        }

        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, size: NSSize) {
            // SAFETY: forwards the size to NSView.
            unsafe { msg_send![super(self), setFrameSize: size] }
            self.layout_skin();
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
            let enabled = !self.ivars().flags.get().disabled;
            if enabled {
                self.fire();
            }
            enabled
        }

        #[unsafe(method_id(accessibilityLabel))]
        fn accessibility_label(&self) -> Option<Retained<NSString>> {
            Some(NSString::from_str(&self.spoken()))
        }
    }
);

/// Whether the event being handled is the mouse's: a control then takes
/// no keyboard focus.
pub(crate) fn clicking(mtm: MainThreadMarker) -> bool {
    NSApplication::sharedApplication(mtm)
        .currentEvent()
        .is_some_and(|event| {
            matches!(
                event.r#type(),
                NSEventType::LeftMouseDown
                    | NSEventType::LeftMouseUp
                    | NSEventType::LeftMouseDragged
                    | NSEventType::RightMouseDown
                    | NSEventType::OtherMouseDown
            )
        })
}

impl PebbleButton {
    /// A small action (a tab-style pebble): `label`, with `icon` before
    /// it when given; VoiceOver reads `spoken`, also its tooltip when the
    /// label says less. On a row or a card, say so with
    /// `set_surface(Surface::Paper2)`.
    pub fn small(
        mtm: MainThreadMarker,
        label: &str,
        icon: Option<Icon>,
        spoken: &str,
    ) -> Retained<PebbleButton> {
        let button = PebbleButton::new(
            mtm,
            ButtonKind::Tab,
            ButtonContent {
                label: label.to_string(),
                icon,
                count: None,
            },
        );
        button.set_spoken(Some(spoken));
        if label.is_empty() || label != spoken {
            button.setToolTip(Some(&NSString::from_str(spoken)));
        }
        button
    }

    /// A small action that is an icon alone (a stepper's − and +), in a
    /// pebble about as wide as it is high: VoiceOver and its tooltip say
    /// `spoken`.
    pub fn icon_only(mtm: MainThreadMarker, icon: Icon, spoken: &str) -> Retained<PebbleButton> {
        let button = PebbleButton::small(mtm, "", Some(icon), spoken);
        button.set_compact(true);
        button
    }

    /// An icon alone in a pebble about as wide as it is high, or back to
    /// its padding; its width follows.
    pub fn set_compact(&self, compact: bool) {
        self.ivars().compact.set(compact);
        self.rebuild();
        let height = self.frame().size.height;
        self.setFrameSize(NSSize::new(self.fitting_width(), height));
    }

    /// A button of `kind`, sized to its content, at the origin.
    pub fn new(mtm: MainThreadMarker, kind: ButtonKind, content: ButtonContent) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ButtonIvars {
            kind: Cell::new(kind),
            compact: Cell::new(false),
            surface: Cell::new(Surface::Paper),
            variant: Cell::new(Variant::A),
            tilt: Cell::new(1.0),
            selected: Cell::new(false),
            slid: Cell::new(false),
            flags: Cell::new(Flags::default()),
            content: RefCell::new(content),
            spoken: RefCell::new(None),
            action: RefCell::new(None),
            skin: RefCell::new(None),
            line: RefCell::new(None),
            icon: RefCell::new(None),
            after: Cell::new(None),
            after_layer: RefCell::new(None),
            badge: RefCell::new(None),
        });
        let frame = NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(80.0, kind.view_height()),
        );
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let button: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        button.setFocusRingType(NSFocusRingType::None);
        button.ivars().skin.replace(Some(Skin::new(&button)));
        let line = Line::new(kind.style());
        button
            .ivars()
            .skin
            .borrow()
            .as_ref()
            .unwrap()
            .body
            .addSublayer(&line.layer);
        button.ivars().line.replace(Some(line));
        button.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        button.setAccessibilityRole(Some(unsafe { NSAccessibilityButtonRole }));

        let options = NSTrackingAreaOptions::MouseEnteredAndExited
            | NSTrackingAreaOptions::ActiveInKeyWindow
            | NSTrackingAreaOptions::InVisibleRect;
        let owner: &AnyObject = &button;
        // SAFETY: the area belongs to the button, which outlives it, and carries no user info.
        let area = unsafe {
            NSTrackingArea::initWithRect_options_owner_userInfo(
                NSTrackingArea::alloc(),
                frame,
                options,
                Some(owner),
                None,
            )
        };
        button.addTrackingArea(&area);
        palette::watch(&*button, Self::restyle);
        button.rebuild();
        button.setFrameSize(NSSize::new(button.fitting_width(), kind.view_height()));
        button
    }

    /// Another kind (the main button of a page turning secondary while
    /// another action leads); its height and width follow.
    pub fn set_kind(&self, kind: ButtonKind) {
        if self.ivars().kind.replace(kind) == kind {
            return;
        }
        self.rebuild();
        self.restyle();
        self.setFrameSize(NSSize::new(self.fitting_width(), kind.view_height()));
    }

    /// Runs `action` on a click, Space, Return or VoiceOver's press. It
    /// should only send to a feature's mailbox.
    pub fn set_action(&self, action: impl Fn() + 'static) {
        self.ivars().action.replace(Some(Rc::new(action)));
    }

    /// The variant of its shape and the sign of its hover tilt: give
    /// neighbours their index so no two match.
    pub fn set_index(&self, index: usize) {
        self.ivars().variant.set(Variant::nth(index));
        self.ivars()
            .tilt
            .set(if index.is_multiple_of(2) { 1.0 } else { -1.0 });
        self.layout_skin();
    }

    /// The paper it sits on, so a quiet button never melts into it: on a
    /// card (`Surface::Paper2`), a secondary button or a tab is `paper`.
    pub fn set_surface(&self, surface: Surface) {
        self.ivars().surface.set(surface);
        self.restyle();
    }

    /// A nav entry's selection: accent when selected.
    pub fn set_selected(&self, selected: bool) {
        self.ivars().selected.set(selected);
        self.setAccessibilitySelected(selected);
        self.restyle();
    }

    /// Whether its selection is drawn by a pebble sliding behind it: then
    /// it draws no fill or shadow of its own once selected.
    pub fn set_slid(&self, slid: bool) {
        self.ivars().slid.set(slid);
        self.restyle();
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.update(|flags| flags.disabled = !enabled);
        self.setAccessibilityEnabled(enabled);
        if let Some(window) = self.window() {
            window.invalidateCursorRectsForView(self);
        }
    }

    /// An icon after the label, e.g. [`Icon::External`] on a button that
    /// opens another app; its width follows.
    pub fn set_trailing_icon(&self, icon: Option<Icon>) {
        if self.ivars().after.replace(icon) == icon {
            return;
        }
        self.rebuild();
        let height = self.frame().size.height;
        self.setFrameSize(NSSize::new(self.fitting_width(), height));
    }

    /// New content; the width is left to the caller ([`fitting_width`]).
    pub fn set_content(&self, content: ButtonContent) {
        if *self.ivars().content.borrow() == content {
            return;
        }
        self.ivars().content.replace(content);
        self.rebuild();
    }

    /// A new counter after the label, or none.
    pub fn set_count(&self, count: Option<u32>) {
        let content = ButtonContent {
            count,
            ..self.ivars().content.borrow().clone()
        };
        self.set_content(content);
    }

    /// What VoiceOver reads instead of the label, e.g. "Reminders, 3 due".
    pub fn set_spoken(&self, spoken: Option<&str>) {
        self.ivars().spoken.replace(spoken.map(str::to_string));
    }

    /// Shows `state` at once and keeps it: for snapshots.
    pub fn show(&self, state: State) {
        self.ivars().flags.set(Flags::showing(state));
        self.apply(false);
    }

    /// The width its content needs.
    pub fn fitting_width(&self) -> f64 {
        let text = self
            .ivars()
            .line
            .borrow()
            .as_ref()
            .map_or(0.0, |line| line.size.width);
        self.width_with(text)
    }

    /// The width it would need with `label` in place of its own (a source
    /// pebble going compact in a narrow band).
    pub fn fitting_width_with(&self, label: &str) -> f64 {
        let text = if label.is_empty() {
            0.0
        } else {
            let style = self.ivars().kind.get().style();
            let ink = palette::for_view(self).ns(Token::Ink);
            let string = style.attributed(label, &ink);
            objc2_app_kit::NSAttributedStringNSStringDrawing::size(&*string)
                .width
                .ceil()
        };
        self.width_with(text)
    }

    fn width_with(&self, text: f64) -> f64 {
        let kind = self.ivars().kind.get();
        if self.ivars().compact.get() {
            return (kind.icon_size() + 2.0 * COMPACT_PAD)
                .max(space::MIN_HIT)
                .ceil();
        }
        let (lead, trail) = kind.padding();
        let mut width = lead + trail;
        let content = self.ivars().content.borrow();
        if content.icon.is_some() {
            width += kind.icon_size();
        }
        if text > 0.0 {
            width += text
                + if content.icon.is_some() {
                    kind.gap()
                } else {
                    0.0
                };
        }
        if self.ivars().after.get().is_some() {
            width += kind.gap() + kind.icon_size();
        }
        if let Some(badge) = self.ivars().badge.borrow().as_ref() {
            width += kind.gap() + badge.width();
        }
        width.ceil().max(kind.height())
    }

    fn spoken(&self) -> String {
        if let Some(spoken) = self.ivars().spoken.borrow().as_ref() {
            return spoken.clone();
        }
        let content = self.ivars().content.borrow();
        let mut spoken = if content.label.is_empty() {
            content.icon.map_or("", Icon::label).to_string()
        } else {
            content.label.clone()
        };
        if let Some(count) = content.count.filter(|count| *count > 0) {
            spoken.push_str(&format!(", {count}"));
        }
        spoken
    }

    fn contains(&self, event: &NSEvent) -> bool {
        let point = self.convertPoint_fromView(event.locationInWindow(), None);
        skin::inside(self.bounds(), point)
    }

    fn fire(&self) {
        if self.ivars().flags.get().disabled {
            return;
        }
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
            self.apply(true);
        }
    }

    fn apply(&self, animated: bool) {
        let palette = palette::for_view(self);
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            let motion = Motion::pebble(self.ivars().tilt.get());
            skin.show(self.ivars().flags.get(), motion, palette.mode, animated);
        }
    }

    fn shadow(&self, palette: &Palette) -> Option<Shadow> {
        if self.ivars().selected.get() && self.ivars().slid.get() {
            return None;
        }
        let ivars = self.ivars();
        let (_, _, elevation, cast) = ivars
            .kind
            .get()
            .colors(ivars.selected.get(), ivars.surface.get());
        elevation.shadow(palette.mode).map(|shadow| Shadow {
            color: cast,
            ..shadow
        })
    }

    /// The rim an empty box draws inside, so it shows on its own color.
    fn rim(&self) -> Option<Edge> {
        let empty = self.ivars().kind.get() == ButtonKind::Check && !self.ivars().selected.get();
        empty.then_some(CHECK_RIM)
    }

    /// Makes the icon and badge layers the content asks for.
    fn rebuild(&self) {
        let kind = self.ivars().kind.get();
        let content = self.ivars().content.borrow().clone();
        let guard = self.ivars().skin.borrow();
        let Some(skin) = guard.as_ref() else {
            return;
        };
        skin::quietly(|| {
            if let Some(old) = self.ivars().icon.take() {
                old.removeFromSuperlayer();
            }
            if let Some(icon) = content.icon {
                let layer = icon.layer(kind.icon_size(), palette::for_view(self).rgb(Token::Ink));
                skin.body.addSublayer(&layer);
                self.ivars().icon.replace(Some(layer));
            }
            if let Some(old) = self.ivars().after_layer.take() {
                old.removeFromSuperlayer();
            }
            if let Some(icon) = self.ivars().after.get() {
                let layer = icon.layer(kind.icon_size(), palette::for_view(self).rgb(Token::Ink));
                skin.body.addSublayer(&layer);
                self.ivars().after_layer.replace(Some(layer));
            }
            if let Some(old) = self.ivars().badge.take() {
                old.remove();
            }
            if let Some(count) = content.count {
                let badge = BadgeLayers::new(count);
                skin.body.addSublayer(&badge.root);
                self.ivars().badge.replace(Some(badge));
            }
        });
        drop(guard);
        self.restyle();
    }

    /// Recolors everything from the palette, then lays it out again.
    fn restyle(&self) {
        let palette = palette::for_view(self);
        let kind = self.ivars().kind.get();
        let (fill, text, _, _) =
            kind.colors(self.ivars().selected.get(), self.ivars().surface.get());
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin.paint(&palette, fill, self.shadow(&palette), self.rim());
            skin.set_bare(self.ivars().selected.get() && self.ivars().slid.get());
        }
        let label = self.ivars().content.borrow().label.clone();
        if let Some(line) = self.ivars().line.borrow_mut().as_mut() {
            line.set(&label, &palette, text);
        }
        for slot in [&self.ivars().icon, &self.ivars().after_layer] {
            if let Some(icon) = slot.borrow().as_ref() {
                skin::quietly(|| icons::recolor(icon, palette.rgb(text)));
            }
        }
        if let Some(badge) = self.ivars().badge.borrow().as_ref() {
            badge.paint(&palette);
        }
        self.layout_skin();
        self.rescale();
    }

    fn rescale(&self) {
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin::set_scale(&skin.body, skin::backing_scale(self));
        }
    }

    /// Shapes the skin to the frame and places the content in it.
    fn layout_skin(&self) {
        let kind = self.ivars().kind.get();
        let bounds = self.bounds();
        let height = kind.height().min(bounds.size.height);
        // A check is a circle in the middle of its hit area.
        let (x, width, radii) = match kind {
            ButtonKind::Check => (
                ((bounds.size.width - height) / 2.0).round(),
                height,
                Radii::uniform(height / 2.0),
            ),
            _ => (
                0.0,
                bounds.size.width,
                Radii::of(kind.size(), self.ivars().variant.get()),
            ),
        };
        let rect = CGRect::new(
            CGPoint::new(x, ((bounds.size.height - height) / 2.0).round()),
            CGSize::new(width, height),
        );
        let palette = palette::for_view(self);
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin.shape(bounds, rect, radii, self.shadow(&palette), self.rim());
        }
        let (lead, trail) = kind.padding();
        // Content sits in the body, whose origin is the pebble's corner.
        let mid = height / 2.0;
        let compact = self.ivars().compact.get();
        let content_width = if compact {
            kind.icon_size()
        } else {
            self.fitting_width() - lead - trail
        };
        let lead = if compact { 0.0 } else { lead };
        // Nav entries read from the left; the others center their content.
        let mut x = match kind {
            ButtonKind::Nav => lead,
            _ => ((rect.size.width - content_width) / 2.0).max(lead),
        };
        skin::quietly(|| {
            if let Some(icon) = self.ivars().icon.borrow().as_ref() {
                let size = kind.icon_size();
                icon.setFrame(CGRect::new(
                    CGPoint::new(x.round(), (mid - size / 2.0).round()),
                    CGSize::new(size, size),
                ));
                x += size + kind.gap();
            }
        });
        if let Some(line) = self.ivars().line.borrow().as_ref() {
            line.place(x, mid);
            x += line.size.width;
        }
        if let Some(icon) = self.ivars().after_layer.borrow().as_ref() {
            let size = kind.icon_size();
            x += kind.gap();
            skin::quietly(|| {
                icon.setFrame(CGRect::new(
                    CGPoint::new(x.round(), (mid - size / 2.0).round()),
                    CGSize::new(size, size),
                ));
            });
            x += size;
        }
        if let Some(badge) = self.ivars().badge.borrow().as_ref() {
            badge.place(x + kind.gap(), mid);
        }
        self.apply(false);
    }
}
