//! A row of a list (docs/design.md): an M pebble the width of its
//! list, a leading icon, a title over an optional subtitle, a trailing
//! figure (a time, a count) after the way-out arrow of a row that opens
//! another app (Music), and the `loop` dot of something unread. The
//! whole row is a button; it may hold views of its own at either end (a
//! box to tick, a small action). In the five states, keyboard focusable,
//! a button to VoiceOver that reads all of it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityButtonRole, NSCursor, NSEvent, NSFocusRingType, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CALayer, CAShapeLayer};

use super::skin::{self, Flags, Line, Motion, Skin, State, Surface};
use crate::ui::design::elevation::{Elevation, Shadow};
use crate::ui::design::icons::{self, Icon};
use crate::ui::design::palette::{self, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;

/// What a row shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RowContent {
    pub title: String,
    /// Under the title, in small `ink2` type: who, where, what for.
    pub subtitle: Option<String>,
    /// At the end, in figures: "14:32", "3 open".
    pub trailing: Option<String>,
    pub icon: Option<Icon>,
    /// Something new in it: a `loop` dot at its end, its title strong.
    pub unread: bool,
    /// The row is in a list that marks what is unread: the dot's room is
    /// kept even when read, so the trailing figures of the list line up.
    pub dot_column: bool,
    /// The app it opens, outside Wibble ("Music"): an arrow out at its end,
    /// and VoiceOver says where it leads.
    pub opens_in: Option<String>,
}

impl RowContent {
    pub fn new(title: impl Into<String>) -> RowContent {
        RowContent {
            title: title.into(),
            ..RowContent::default()
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> RowContent {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn trailing(mut self, trailing: impl Into<String>) -> RowContent {
        self.trailing = Some(trailing.into());
        self
    }

    pub fn icon(mut self, icon: Icon) -> RowContent {
        self.icon = Some(icon);
        self
    }

    /// Read or not, in a list that marks it (see `dot_column`).
    pub fn unread(mut self, unread: bool) -> RowContent {
        self.unread = unread;
        self.dot_column = true;
        self
    }

    /// It opens `app` rather than something in Wibble.
    pub fn opens_in(mut self, app: impl Into<String>) -> RowContent {
        self.opens_in = Some(app.into());
        self
    }

    /// The row's height for this content.
    pub fn height(&self) -> f64 {
        if self.subtitle.is_some() {
            space::HEIGHT_ROW_TALL
        } else {
            space::HEIGHT_ROW
        }
    }

    /// What VoiceOver reads: every part, in reading order.
    pub fn spoken(&self) -> String {
        let mut parts = vec![self.title.clone()];
        parts.extend(self.subtitle.clone());
        parts.extend(self.trailing.clone());
        if self.unread {
            parts.push("unread".to_string());
        }
        if let Some(app) = &self.opens_in {
            parts.push(format!("open in {app}"));
        }
        parts.join(", ")
    }
}

/// From the row's edge to its content, and between its parts.
const PADDING: f64 = space::M;
const GAP: f64 = space::S + space::XXS;

pub struct ListRowIvars {
    content: RefCell<RowContent>,
    surface: Cell<Surface>,
    variant: Cell<Variant>,
    tilt: Cell<f64>,
    flags: Cell<Flags>,
    /// Over (a past event): flat, its title in `ink2`, still read in full.
    quiet: Cell<bool>,
    action: RefCell<Option<Rc<dyn Fn()>>>,
    leading: RefCell<Option<Retained<NSView>>>,
    accessory: RefCell<Option<Retained<NSView>>>,
    skin: RefCell<Option<Skin>>,
    title: RefCell<Line>,
    subtitle: RefCell<Line>,
    trailing: RefCell<Line>,
    icon: RefCell<Option<Retained<CALayer>>>,
    /// The arrow out, on a row opening another app.
    out: RefCell<Option<Retained<CALayer>>>,
    dot: Retained<CAShapeLayer>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleListRow"]
    #[ivars = ListRowIvars]
    pub struct ListRow;

    impl ListRow {
        // The keyboard's focus only, as a pebble button's.
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            !self.ivars().flags.get().disabled && !super::button::clicking(self.mtm())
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
            let enabled = !self.ivars().flags.get().disabled;
            if enabled {
                self.fire();
            }
            enabled
        }

        #[unsafe(method_id(accessibilityLabel))]
        fn accessibility_label(&self) -> Option<Retained<NSString>> {
            Some(NSString::from_str(&self.ivars().content.borrow().spoken()))
        }
    }
);

impl ListRow {
    /// A row showing `content`, `width` wide, on the sheet's paper (see
    /// [`set_surface`](Self::set_surface) for a row on a card).
    pub fn new(mtm: MainThreadMarker, content: RowContent, width: f64) -> Retained<Self> {
        let height = content.height();
        let this = Self::alloc(mtm).set_ivars(ListRowIvars {
            content: RefCell::new(content),
            surface: Cell::new(Surface::Paper),
            variant: Cell::new(Variant::A),
            tilt: Cell::new(1.0),
            flags: Cell::new(Flags::default()),
            quiet: Cell::new(false),
            action: RefCell::new(None),
            leading: RefCell::new(None),
            accessory: RefCell::new(None),
            skin: RefCell::new(None),
            title: RefCell::new(Line::new(Role::Body.style())),
            subtitle: RefCell::new(Line::new(Role::Small.style())),
            trailing: RefCell::new(Line::new(Role::Figure.style())),
            icon: RefCell::new(None),
            out: RefCell::new(None),
            dot: CAShapeLayer::new(),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, height));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let row: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        row.setFocusRingType(NSFocusRingType::None);
        let skin = Skin::new(&row);
        let ivars = row.ivars();
        for line in [&ivars.title, &ivars.subtitle, &ivars.trailing] {
            skin.body.addSublayer(&line.borrow().layer);
        }
        let dot = CGRect::new(CGPoint::ZERO, CGSize::new(space::DOT, space::DOT));
        ivars.dot.setBounds(dot);
        ivars
            .dot
            .setPath(Some(&pebble::path(dot, Radii::uniform(space::DOT / 2.0))));
        skin.body.addSublayer(&ivars.dot);
        ivars.skin.replace(Some(skin));
        row.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        row.setAccessibilityRole(Some(unsafe { NSAccessibilityButtonRole }));
        skin::track_pointer(&row, false);
        palette::watch(&*row, Self::restyle);
        row.rebuild();
        row
    }

    /// Runs `action` on a click, Space, Return or VoiceOver's press.
    pub fn set_action(&self, action: impl Fn() + 'static) {
        self.ivars().action.replace(Some(Rc::new(action)));
    }

    /// New content; the height follows it.
    pub fn set_content(&self, content: RowContent) {
        if *self.ivars().content.borrow() == content {
            return;
        }
        let height = content.height();
        self.ivars().content.replace(content);
        self.rebuild();
        let width = self.frame().size.width;
        self.setFrameSize(NSSize::new(width, height));
    }

    /// Its place among its siblings, so no two neighbours share a shape.
    pub fn set_index(&self, index: usize) {
        self.ivars().variant.set(Variant::nth(index));
        self.ivars()
            .tilt
            .set(if index.is_multiple_of(2) { 1.0 } else { -1.0 });
        self.layout_row();
    }

    /// The paper the row sits on: `paper2` rows on the sheet, `paper`
    /// ones on a card.
    pub fn set_surface(&self, surface: Surface) {
        self.ivars().surface.set(surface);
        self.restyle();
    }

    /// A view before the icon and title (a box to tick), or none.
    pub fn set_leading(&self, view: Option<&NSView>) {
        Self::swap(self, &self.ivars().leading, view);
    }

    /// A view before the trailing figure (a small action), or none.
    pub fn set_accessory(&self, view: Option<&NSView>) {
        Self::swap(self, &self.ivars().accessory, view);
    }

    /// Over and done with (a past event): no shadow, its title in `ink2`.
    /// Unlike a disabled row it is not faded: its text stays 4.5:1.
    pub fn set_quiet(&self, quiet: bool) {
        self.ivars().quiet.set(quiet);
        self.restyle();
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.update(|flags| flags.disabled = !enabled);
        self.setAccessibilityEnabled(enabled);
        if let Some(window) = self.window() {
            window.invalidateCursorRectsForView(self);
        }
    }

    /// Shows `state` at once and keeps it: for snapshots.
    pub fn show(&self, state: State) {
        self.ivars().flags.set(Flags::showing(state));
        self.apply(false);
    }

    fn swap(&self, slot: &RefCell<Option<Retained<NSView>>>, view: Option<&NSView>) {
        if let Some(old) = slot.take() {
            old.removeFromSuperview();
        }
        if let Some(view) = view {
            self.addSubview(view);
            slot.replace(Some(view.retain()));
        }
        self.layout_row();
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

    /// Makes the icon layer the content asks for, then restyles.
    fn rebuild(&self) {
        let (icon, out) = {
            let content = self.ivars().content.borrow();
            (content.icon, content.opens_in.is_some())
        };
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin::quietly(|| {
                let palette = palette::for_view(self);
                for slot in [&self.ivars().icon, &self.ivars().out] {
                    if let Some(old) = slot.take() {
                        old.removeFromSuperlayer();
                    }
                }
                if let Some(icon) = icon {
                    let layer = icon.layer(space::ICON_M, palette.rgb(Token::Ink));
                    skin.body.addSublayer(&layer);
                    self.ivars().icon.replace(Some(layer));
                }
                if out {
                    let layer = Icon::External.layer(space::ICON_S, palette.rgb(Token::Ink2));
                    skin.body.addSublayer(&layer);
                    self.ivars().out.replace(Some(layer));
                }
            });
        }
        self.restyle();
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        let content = ivars.content.borrow().clone();
        let shadow = self.shadow(&palette);
        let title_ink = if ivars.quiet.get() {
            Token::Ink2
        } else {
            Token::Ink
        };
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            skin.paint(&palette, ivars.surface.get().quiet_fill(), shadow, None);
        }
        {
            let mut title = ivars.title.borrow_mut();
            title.style = if content.unread {
                Role::BodyStrong.style()
            } else {
                Role::Body.style()
            };
            title.set(&content.title, &palette, title_ink);
        }
        ivars.subtitle.borrow_mut().set(
            content.subtitle.as_deref().unwrap_or_default(),
            &palette,
            Token::Ink2,
        );
        ivars.trailing.borrow_mut().set(
            content.trailing.as_deref().unwrap_or_default(),
            &palette,
            Token::Ink2,
        );
        skin::quietly(|| {
            ivars.dot.setFillColor(Some(&palette.cg(Token::Loop)));
            ivars.dot.setHidden(!content.unread);
            if let Some(icon) = ivars.icon.borrow().as_ref() {
                icons::recolor(icon, palette.rgb(title_ink));
            }
            if let Some(out) = ivars.out.borrow().as_ref() {
                icons::recolor(out, palette.rgb(Token::Ink2));
            }
        });
        self.layout_row();
        self.rescale();
    }

    fn shadow(&self, palette: &crate::ui::design::palette::Palette) -> Option<Shadow> {
        if self.ivars().quiet.get() {
            None
        } else {
            Elevation::Raised.shadow(palette.mode)
        }
    }

    fn rescale(&self) {
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin::set_scale(&skin.body, skin::backing_scale(self));
        }
    }

    /// Lays the parts out across the row: leading view, icon, the title
    /// and subtitle (cut at their end), accessory, figure, dot.
    fn layout_row(&self) {
        let ivars = self.ivars();
        let bounds = self.bounds();
        let (width, height) = (bounds.size.width, bounds.size.height);
        let palette = palette::for_view(self);
        let radii = Radii::of(PebbleSize::M, ivars.variant.get());
        let shadow = self.shadow(&palette);
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            skin.shape(bounds, bounds, radii, shadow, None);
        }
        let content = ivars.content.borrow();
        let mid = height / 2.0;
        // From the left.
        let mut left = PADDING;
        if let Some(view) = ivars.leading.borrow().as_ref() {
            let size = view.frame().size;
            // The view is placed in the row's (unflipped) coordinates.
            view.setFrameOrigin(NSPoint::new(left, (mid - size.height / 2.0).round()));
            left += size.width + GAP;
        }
        skin::quietly(|| {
            if let Some(icon) = ivars.icon.borrow().as_ref() {
                let size = space::ICON_M;
                icon.setFrame(CGRect::new(
                    CGPoint::new(left, (mid - size / 2.0).round()),
                    CGSize::new(size, size),
                ));
                left += size + GAP;
            }
        });
        // Title over subtitle, the pair centered; what sits at the end
        // (figure, action, arrow, dot) is on the title's line.
        let (title_line, subtitle_line) = (
            Role::Body.style().line_height,
            Role::Small.style().line_height,
        );
        let (title_mid, subtitle_mid) = if content.subtitle.is_some() {
            let top = (height - title_line - subtitle_line) / 2.0;
            (height - top - title_line / 2.0, top + subtitle_line / 2.0)
        } else {
            (mid, mid)
        };
        // From the right.
        let mut right = width - PADDING;
        if content.unread || content.dot_column {
            right -= space::DOT;
            skin::quietly(|| {
                ivars
                    .dot
                    .setPosition(CGPoint::new(right + space::DOT / 2.0, title_mid))
            });
            right -= GAP;
        }
        {
            let trailing = ivars.trailing.borrow();
            if trailing.size.width > 0.0 {
                right -= trailing.size.width;
                trailing.place(right, title_mid);
                right -= GAP;
            }
        }
        // Before the figure, so the figures of a list line up.
        if let Some(out) = ivars.out.borrow().as_ref() {
            let size = space::ICON_S;
            right -= size;
            skin::quietly(|| {
                out.setFrame(CGRect::new(
                    CGPoint::new(right, (title_mid - size / 2.0).round()),
                    CGSize::new(size, size),
                ));
            });
            right -= GAP;
        }
        if let Some(view) = ivars.accessory.borrow().as_ref() {
            let size = view.frame().size;
            right -= size.width;
            view.setFrameOrigin(NSPoint::new(right, (title_mid - size.height / 2.0).round()));
            right -= GAP;
        }
        let room = (right - left).max(0.0);
        let mut title = ivars.title.borrow_mut();
        title.limit(room);
        title.place(left, title_mid);
        let mut subtitle = ivars.subtitle.borrow_mut();
        subtitle.limit(room);
        subtitle.place(left, subtitle_mid);
        drop(content);
        self.apply(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_grows_for_its_subtitle_and_reads_all_of_it() {
        let plain = RowContent::new("Squad sync").trailing("14:30");
        assert_eq!(plain.height(), space::HEIGHT_ROW);
        assert_eq!(plain.spoken(), "Squad sync, 14:30");
        let full = RowContent::new("Mikhail")
            .subtitle("direct message")
            .trailing("17:02")
            .icon(Icon::Music)
            .unread(true);
        assert_eq!(full.height(), space::HEIGHT_ROW_TALL);
        assert_eq!(full.spoken(), "Mikhail, direct message, 17:02, unread");
        // Read in a list of unread rows: nothing said, the dot's room kept.
        let read = RowContent::new("Julie").unread(false);
        assert_eq!(read.spoken(), "Julie");
        assert!(read.dot_column && !plain.dot_column);
    }

    #[test]
    fn a_quiet_pebble_never_takes_its_surfaces_color() {
        for surface in [Surface::Paper, Surface::Paper2] {
            assert_ne!(surface.quiet_fill(), surface.token());
        }
    }
}
