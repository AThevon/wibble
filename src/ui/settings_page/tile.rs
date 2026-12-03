//! A tile of the Services page (docs/design.md): an L pebble in `paper2`
//! on its crisp `cast` shadow, its module's icon on a small `paper` chip
//! at its top left, and beside it its name, the macOS permission it needs
//! in words, and a dot of its state with its words: full in `accent` on,
//! a hollow `ink2` ring off, full in `loop` while a permission waits. The
//! whole tile is a button that opens the module's page in place; a tile
//! turned off holds a small "Turn on" at the end of its state's line. In
//! the five states, keyboard focusable, a button to VoiceOver that reads
//! all of it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityButtonRole, NSAttributedStringNSStringDrawing, NSCursor,
    NSEvent, NSFocusRingType,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CALayer, CAShapeLayer, CATransaction};

use super::touches::{self, Looping};
use crate::module::Status;
use crate::ui::design::elevation::Elevation;
use crate::ui::design::icons::{self, Icon};
use crate::ui::design::keyframes;
use crate::ui::design::palette::{self, Mode, Palette, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::spring;
use crate::ui::design::typography::Role;
use crate::ui::design::views::skin::{self, Flags, Line, Motion, Skin, State};
use crate::ui::design::views::{ButtonKind, PebbleButton, Surface};
use crate::ui::pocket::flip::{self, Frame};

/// Inside the tile (more under its last line, for "Turn on"), the chip
/// and its icon, after the chip, between the permission and the state.
const PAD: f64 = space::M;
const PAD_BOTTOM: f64 = space::M + space::XXS;
const CHIP: f64 = 30.0;
const CHIP_ICON: f64 = 16.0;
const CHIP_GAP: f64 = space::S + space::XXS;
const STATE_GAP: f64 = space::S - space::XXS;
/// The dot of its state, its ring's width when off, and the gap after it.
const DOT: f64 = space::DOT;
const RING: f64 = 1.5;
const DOT_GAP: f64 = space::S - space::XXS;

/// A "Turn on": its words, and what it runs.
pub type TurnOn<'a> = (&'a str, Rc<dyn Fn()>);

/// What a tile shows.
#[derive(Clone, Debug, PartialEq)]
pub struct TileContent {
    pub icon: Icon,
    pub title: String,
    /// The permission in words, or the core's "No permission".
    pub permission: String,
    pub status: Status,
    /// The state in words ("On", "Waiting for a permission").
    pub state: String,
}

impl TileContent {
    /// What VoiceOver reads: its name, its state, its permission.
    pub fn spoken(&self) -> String {
        format!("{}, {}, {}", self.title, self.state, self.permission)
    }
}

pub struct ServiceTileIvars {
    content: RefCell<TileContent>,
    variant: Cell<Variant>,
    tilt: Cell<f64>,
    flags: Cell<Flags>,
    action: RefCell<Option<Rc<dyn Fn()>>>,
    skin: RefCell<Option<Skin>>,
    chip: Retained<CAShapeLayer>,
    icon: RefCell<Option<Retained<CALayer>>>,
    dot: Retained<CAShapeLayer>,
    title: RefCell<Line>,
    permission: RefCell<Line>,
    /// The permission's second line, and whether it takes two.
    permission_rest: RefCell<Line>,
    two: Cell<bool>,
    state: RefCell<Line>,
    /// "Turn on", on a tile turned off.
    turn_on: RefCell<Option<Retained<PebbleButton>>>,
    /// The ring a waiting dot sends out, and its loop while it plays.
    ring: Retained<CAShapeLayer>,
    pulse: RefCell<Option<Looping>>,
    /// The tint spreading as it turns on, in its pebble's shape.
    flood_clip: Retained<CALayer>,
    flood_mask: Retained<CAShapeLayer>,
    flood: Retained<CALayer>,
}

define_class!(
    #[unsafe(super(objc2_app_kit::NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleServiceTile"]
    #[ivars = ServiceTileIvars]
    pub struct ServiceTile;

    impl ServiceTile {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            !crate::ui::design::views::button::clicking(self.mtm())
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
            self.addCursorRect_cursor(self.bounds(), &NSCursor::pointingHandCursor());
        }

        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, size: NSSize) {
            // SAFETY: forwards the size to NSView.
            unsafe { msg_send![super(self), setFrameSize: size] }
            // The permission breaks where the new width says.
            self.restyle();
        }

        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing_changed(&self) {
            self.rescale();
        }

        #[unsafe(method(viewDidMoveToWindow))]
        fn moved_to_window(&self) {
            self.sync_pulse();
        }

        #[unsafe(method(accessibilityPerformPress))]
        fn accessibility_press(&self) -> bool {
            self.fire();
            true
        }

        #[unsafe(method_id(accessibilityLabel))]
        fn accessibility_label(&self) -> Option<Retained<NSString>> {
            Some(NSString::from_str(&self.ivars().content.borrow().spoken()))
        }
    }
);

impl ServiceTile {
    /// A tile showing `content`, `width` wide, [`ServiceTile::height`] high.
    pub fn new(mtm: MainThreadMarker, content: TileContent, width: f64) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ServiceTileIvars {
            content: RefCell::new(content),
            variant: Cell::new(Variant::A),
            tilt: Cell::new(1.0),
            flags: Cell::new(Flags::default()),
            action: RefCell::new(None),
            skin: RefCell::new(None),
            chip: CAShapeLayer::new(),
            icon: RefCell::new(None),
            dot: CAShapeLayer::new(),
            title: RefCell::new(Line::new(Role::BodyStrong.style())),
            permission: RefCell::new(Line::new(Role::Small.style())),
            permission_rest: RefCell::new(Line::new(Role::Small.style())),
            two: Cell::new(false),
            state: RefCell::new(Line::new(Role::Small.style())),
            turn_on: RefCell::new(None),
            ring: CAShapeLayer::new(),
            pulse: RefCell::new(None),
            flood_clip: CALayer::new(),
            flood_mask: CAShapeLayer::new(),
            flood: CALayer::new(),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, Self::height()));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let tile: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        tile.setFocusRingType(NSFocusRingType::None);
        let skin = Skin::new(&tile);
        let ivars = tile.ivars();
        // Over its paper, under all it says.
        // SAFETY: the mask is a layer of its own, in no layer tree.
        unsafe { ivars.flood_clip.setMask(Some(&ivars.flood_mask)) };
        ivars.flood_clip.addSublayer(&ivars.flood);
        ivars.flood.setOpacity(0.0);
        skin.body.addSublayer(&ivars.flood_clip);
        skin.body.addSublayer(&ivars.chip);
        for line in [
            &ivars.title,
            &ivars.permission,
            &ivars.permission_rest,
            &ivars.state,
        ] {
            skin.body.addSublayer(&line.borrow().layer);
        }
        let dot = CGRect::new(CGPoint::ZERO, CGSize::new(DOT, DOT));
        ivars.dot.setBounds(dot);
        // SAFETY: Core Animation's fill rule constants are immutable statics.
        ivars
            .dot
            .setFillRule(unsafe { objc2_quartz_core::kCAFillRuleEvenOdd });
        ivars.ring.setBounds(dot);
        ivars
            .ring
            .setPath(Some(&pebble::path(dot, Radii::uniform(DOT / 2.0))));
        ivars.ring.setOpacity(0.0);
        skin.body.addSublayer(&ivars.ring);
        skin.body.addSublayer(&ivars.dot);
        ivars.skin.replace(Some(skin));
        tile.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        tile.setAccessibilityRole(Some(unsafe { NSAccessibilityButtonRole }));
        skin::track_pointer(&tile, false);
        palette::watch(&*tile, Self::restyle);
        tile.make_icon();
        tile
    }

    /// A tile's height, its permission on one line.
    pub fn height() -> f64 {
        let lines = Role::Body.style().line_height + 2.0 * Role::Small.style().line_height;
        PAD + lines + STATE_GAP + PAD_BOTTOM
    }

    /// The height it needs `width` wide: a line more when its permission
    /// takes two.
    pub fn height_for(&self, width: f64) -> f64 {
        let (_, rest) = self.split(width);
        Self::height() + rest.map_or(0.0, |_| Role::Small.style().line_height)
    }

    /// The permission on a first line, and the rest on a second when it
    /// does not fit, broken between words.
    fn split(&self, width: f64) -> (String, Option<String>) {
        let room = (width - PAD - CHIP - CHIP_GAP - PAD).max(0.0);
        let style = Role::Small.style();
        let measure = |text: &str| {
            let color = objc2_app_kit::NSColor::blackColor();
            style.attributed(text, &color).size().width.ceil()
        };
        let permission = self.ivars().content.borrow().permission.clone();
        crate::ui::design::views::side_entry::split_title(&permission, room, measure)
    }

    /// Runs `action` on a click, Space, Return or VoiceOver's press: the
    /// module's page opens.
    pub fn set_action(&self, action: impl Fn() + 'static) {
        self.ivars().action.replace(Some(Rc::new(action)));
    }

    /// A small "Turn on" at the end of its state's line, running
    /// `turn_on` (a tile off with a main switch), or none.
    pub fn set_turn_on(&self, turn_on: Option<TurnOn<'_>>) {
        let ivars = self.ivars();
        match turn_on {
            Some((label, run)) => {
                let existing = ivars.turn_on.borrow().clone();
                let button = existing.unwrap_or_else(|| {
                    let made = PebbleButton::small(self.mtm(), label, None, label);
                    made.set_surface(Surface::Paper2);
                    self.addSubview(&made);
                    ivars.turn_on.replace(Some(made.clone()));
                    made
                });
                let title = ivars.content.borrow().title.clone();
                button.set_spoken(Some(&format!("{label}: {title}")));
                button.setFrameSize(NSSize::new(
                    button.fitting_width(),
                    ButtonKind::Tab.view_height(),
                ));
                button.set_action(move || run());
            }
            None => {
                if let Some(old) = ivars.turn_on.take() {
                    old.removeFromSuperview();
                }
            }
        }
        self.layout_tile();
    }

    /// New content: its words, its state; its icon made anew if it
    /// changed. Turned on while it shows, it turns as a switch card does,
    /// from its "Turn on" (else from its dot).
    pub fn set_content(&self, content: TileContent) {
        let ivars = self.ivars();
        let was = ivars.content.borrow().clone();
        if was == content {
            return;
        }
        let icon = was.icon != content.icon;
        let turned_on = was.status == Status::Off && content.status != Status::Off;
        let origin = ivars
            .turn_on
            .borrow()
            .as_ref()
            .map(|button| {
                let frame = button.frame();
                CGPoint::new(
                    frame.origin.x + frame.size.width / 2.0,
                    frame.origin.y + frame.size.height / 2.0,
                )
            })
            .unwrap_or_else(|| ivars.dot.position());
        ivars.content.replace(content);
        if icon {
            self.make_icon();
        } else {
            self.restyle();
        }
        if turned_on && self.window().is_some_and(|w| w.isVisible()) {
            self.turn(origin);
        }
    }

    /// Plays its turn on from `origin` (y up), as a switch card's.
    fn turn(&self, origin: CGPoint) {
        if touches::still() {
            return;
        }
        let ivars = self.ivars();
        let Some(skin) = ivars.skin.borrow().as_ref().map(|skin| skin.root.clone()) else {
            return;
        };
        let size = self.bounds().size;
        let reach = flip::reach((size.width, size.height), (origin.x, origin.y));
        let frames = touches::tile_turn();
        let duration = (frames.len() - 1) as f64 / flip::FRAME_RATE;
        let rects: Vec<CGRect> = frames
            .iter()
            .map(|(frame, _)| circle(origin, frame.flood * reach))
            .collect();
        let radii: Vec<f64> = frames.iter().map(|(f, _)| f.flood * reach).collect();
        let tints: Vec<f64> = frames.iter().map(|(_, tint)| *tint).collect();
        let xs: Vec<f64> = frames.iter().map(|(f, _)| f.scale.0).collect();
        let ys: Vec<f64> = frames.iter().map(|(f, _)| f.scale.1).collect();
        let dots: Vec<f64> = frames.iter().map(|(f, _)| f.dot).collect();
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        ivars.flood.setPosition(origin);
        keyframes::play_rects(&ivars.flood, "bounds", &rects, duration);
        keyframes::play_numbers(&ivars.flood, "cornerRadius", &radii, duration);
        keyframes::play_numbers(&ivars.flood, "opacity", &tints, duration);
        keyframes::play_numbers(&skin, "transform.scale.x", &xs, duration);
        keyframes::play_numbers(&skin, "transform.scale.y", &ys, duration);
        keyframes::play_numbers(&ivars.dot, "transform.scale", &dots, duration);
        CATransaction::commit();
    }

    /// For snapshots: `t` seconds into its turn on from its "Turn on"'s
    /// place (`origin`, y up), or at rest (`None`).
    pub fn pose_turn(&self, t: Option<f64>, origin: CGPoint) {
        let ivars = self.ivars();
        let Some(root) = ivars.skin.borrow().as_ref().map(|skin| skin.root.clone()) else {
            return;
        };
        let (frame, tint) = match t {
            Some(t) => touches::tile_turn_at(t),
            None => (Frame::rest(true), 0.0),
        };
        let size = self.bounds().size;
        let reach = flip::reach((size.width, size.height), (origin.x, origin.y));
        skin::quietly(|| {
            ivars.flood.setPosition(origin);
            ivars.flood.setBounds(circle(origin, frame.flood * reach));
            ivars.flood.setCornerRadius(frame.flood * reach);
            ivars.flood.setOpacity(tint as f32);
        });
        spring::set(&root, "transform.scale.x", frame.scale.0);
        spring::set(&root, "transform.scale.y", frame.scale.1);
        touches::set_scale(&ivars.dot, frame.dot);
    }

    /// For snapshots: the waiting dot's ring `t` seconds in.
    pub fn pose_pulse(&self, t: f64) {
        // Its loop off, or it is what a snapshot draws.
        if let Some(looping) = self.ivars().pulse.take() {
            looping.stop();
        }
        let (scale, alpha) = touches::pulse(t);
        let ring = &self.ivars().ring;
        touches::set_scale(ring, scale);
        spring::set(ring, "opacity", alpha);
    }

    /// The ring goes out of the dot while a permission waits and the tile
    /// is in a window; nothing moves otherwise.
    fn sync_pulse(&self) {
        let ivars = self.ivars();
        let waiting = ivars.content.borrow().status == Status::Waiting && self.window().is_some();
        let pulsing = ivars.pulse.borrow().is_some();
        if waiting && !pulsing {
            let looping = touches::keep_pulsing(self.mtm(), &ivars.ring);
            ivars.pulse.replace(Some(looping));
        } else if !waiting && let Some(looping) = ivars.pulse.take() {
            looping.stop();
        }
    }

    /// Its place among the tiles, so no two neighbours share a shape.
    pub fn set_index(&self, index: usize) {
        self.ivars().variant.set(Variant::nth(index));
        self.ivars()
            .tilt
            .set(if index.is_multiple_of(2) { 1.0 } else { -1.0 });
        self.layout_tile();
    }

    /// Shows `state` at once and keeps it: for snapshots.
    pub fn show(&self, state: State) {
        self.ivars().flags.set(Flags::showing(state));
        self.apply(false);
    }

    fn contains(&self, event: &NSEvent) -> bool {
        let point = self.convertPoint_fromView(event.locationInWindow(), None);
        skin::inside(self.bounds(), point)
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

    fn make_icon(&self) {
        let ivars = self.ivars();
        if let Some(old) = ivars.icon.take() {
            old.removeFromSuperlayer();
        }
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            let palette = palette::for_view(self);
            let icon = ivars.content.borrow().icon;
            let layer = icon.layer(CHIP_ICON, palette.rgb(Token::Accent));
            skin.body.addSublayer(&layer);
            ivars.icon.replace(Some(layer));
        }
        self.restyle();
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        let content = ivars.content.borrow().clone();
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            skin.paint(
                &palette,
                Token::Paper2,
                Elevation::Raised.shadow(palette.mode),
                None,
            );
        }
        ivars
            .title
            .borrow_mut()
            .set(&content.title, &palette, Token::Ink);
        let (first, rest) = self.split(self.bounds().size.width);
        ivars.two.set(rest.is_some());
        ivars
            .permission
            .borrow_mut()
            .set(&first, &palette, Token::Ink2);
        ivars.permission_rest.borrow_mut().set(
            rest.as_deref().unwrap_or_default(),
            &palette,
            Token::Ink2,
        );
        ivars
            .state
            .borrow_mut()
            .set(&content.state, &palette, Token::Ink2);
        skin::quietly(|| {
            ivars.chip.setFillColor(Some(&palette.cg(Token::Paper)));
            if let Some(icon) = ivars.icon.borrow().as_ref() {
                icons::recolor(icon, palette.rgb(Token::Accent));
            }
            paint_dot(&ivars.dot, &ivars.ring, content.status, &palette);
            ivars
                .flood
                .setBackgroundColor(Some(&palette.cg(Token::Accent)));
            // A tint of accent, as a side list's entry chosen.
            ivars.flood_clip.setOpacity(match palette.mode {
                Mode::Light => 0.14,
                Mode::Dark => 0.22,
            });
        });
        self.sync_pulse();
        self.layout_tile();
        self.rescale();
    }

    fn rescale(&self) {
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin::set_scale(&skin.body, skin::backing_scale(self));
        }
    }

    /// The chip at the top left, the name, the permission and the state
    /// down beside it, "Turn on" at the end of the state's line (y up).
    fn layout_tile(&self) {
        let ivars = self.ivars();
        let bounds = self.bounds();
        let (width, height) = (bounds.size.width, bounds.size.height);
        let palette = palette::for_view(self);
        let radii = Radii::of(PebbleSize::L, ivars.variant.get());
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            skin.shape(
                bounds,
                bounds,
                radii,
                Elevation::Raised.shadow(palette.mode),
                None,
            );
        }
        let top = height - PAD;
        let chip = CGRect::new(CGPoint::new(PAD, top - CHIP), CGSize::new(CHIP, CHIP));
        let left = PAD + CHIP + CHIP_GAP;
        let room = (width - left - PAD).max(0.0);
        let body = Role::Body.style().line_height;
        let small = Role::Small.style().line_height;
        let title_mid = top - body / 2.0;
        let permission_mid = title_mid - body / 2.0 - small / 2.0;
        let two = ivars.two.get();
        let rest_mid = permission_mid - small;
        let last = if two { rest_mid } else { permission_mid };
        let state_mid = last - small - STATE_GAP;
        let mut state_room = (room - DOT - DOT_GAP).max(0.0);
        if let Some(button) = ivars.turn_on.borrow().as_ref() {
            let size = button.frame().size;
            button.setFrameOrigin(NSPoint::new(
                width - PAD - size.width,
                (state_mid - size.height / 2.0).round(),
            ));
            state_room = (state_room - size.width - space::S).max(0.0);
        }
        skin::quietly(|| {
            let local = CGRect::new(CGPoint::ZERO, bounds.size);
            ivars.flood_clip.setFrame(local);
            ivars.flood_mask.setPath(Some(&pebble::path(local, radii)));
            ivars.chip.setPath(Some(&pebble::path(
                chip,
                Radii::of(PebbleSize::S, Variant::B),
            )));
            if let Some(icon) = ivars.icon.borrow().as_ref() {
                icon.setFrame(CGRect::new(
                    CGPoint::new(
                        PAD + (CHIP - CHIP_ICON) / 2.0,
                        top - CHIP + (CHIP - CHIP_ICON) / 2.0,
                    ),
                    CGSize::new(CHIP_ICON, CHIP_ICON),
                ));
            }
            let dot = CGPoint::new(left + DOT / 2.0, state_mid.round());
            ivars.dot.setPosition(dot);
            ivars.ring.setPosition(dot);
        });
        let mut title = ivars.title.borrow_mut();
        title.limit(room);
        title.place(left, title_mid);
        let mut permission = ivars.permission.borrow_mut();
        permission.limit(room);
        permission.place(left, permission_mid);
        let mut rest = ivars.permission_rest.borrow_mut();
        rest.limit(room);
        rest.place(left, rest_mid);
        let mut state = ivars.state.borrow_mut();
        state.limit(state_room);
        state.place(left + DOT + DOT_GAP, state_mid);
        drop((title, permission, rest, state));
        self.apply(false);
    }
}

/// Paints `dot` as `status` says: full in `accent` on, a hollow `neutral`
/// grey ring off, full in amber `waiting` while a permission waits (with a
/// `waitingink` line in light, where amber alone would not stand out on
/// paper); `ring`, the disc it sends out waiting, in `waiting`.
fn paint_dot(dot: &CAShapeLayer, ring: &CAShapeLayer, status: Status, palette: &Palette) {
    let rect = CGRect::new(CGPoint::ZERO, CGSize::new(DOT, DOT));
    let round = Radii::uniform(DOT / 2.0);
    match status {
        Status::Off => {
            dot.setPath(Some(&pebble::ring(rect, round, -RING, RING)));
            dot.setFillColor(Some(&palette.cg(Token::Neutral)));
        }
        Status::On | Status::Waiting => {
            dot.setPath(Some(&pebble::path(rect, round)));
            let fill = if status == Status::On {
                Token::Accent
            } else {
                Token::Waiting
            };
            dot.setFillColor(Some(&palette.cg(fill)));
        }
    }
    let edged = status == Status::Waiting && palette.mode == Mode::Light;
    dot.setStrokeColor(
        if edged {
            Some(palette.cg(Token::WaitingInk))
        } else {
            None
        }
        .as_deref(),
    );
    dot.setLineWidth(1.0);
    ring.setFillColor(Some(&palette.cg(Token::Waiting)));
}

/// A dot of a state alone, as a tile has it: on a service's page, before
/// its state in words. Its ring goes out while a permission waits.
pub struct StateDotIvars {
    status: Cell<Status>,
    dot: Retained<CAShapeLayer>,
    ring: Retained<CAShapeLayer>,
    pulse: RefCell<Option<Looping>>,
}

define_class!(
    #[unsafe(super(objc2_app_kit::NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleStateDot"]
    #[ivars = StateDotIvars]
    pub struct StateDot;

    impl StateDot {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }

        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, _point: NSPoint) -> Option<Retained<objc2_app_kit::NSView>> {
            None
        }

        #[unsafe(method(viewDidMoveToWindow))]
        fn moved_to_window(&self) {
            self.sync();
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing_changed(&self) {
            if let Some(layer) = self.layer() {
                skin::set_scale(&layer, skin::backing_scale(self));
            }
        }
    }
);

impl StateDot {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let root = CALayer::new();
        let this = Self::alloc(mtm).set_ivars(StateDotIvars {
            status: Cell::new(Status::Off),
            dot: CAShapeLayer::new(),
            ring: CAShapeLayer::new(),
            pulse: RefCell::new(None),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(DOT, DOT));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setLayer(Some(&root));
        view.setWantsLayer(true);
        let ivars = view.ivars();
        let rect = CGRect::new(CGPoint::ZERO, CGSize::new(DOT, DOT));
        for layer in [&ivars.ring, &ivars.dot] {
            layer.setFrame(rect);
            root.addSublayer(layer);
        }
        // SAFETY: Core Animation's fill rule constants are immutable statics.
        ivars
            .dot
            .setFillRule(unsafe { objc2_quartz_core::kCAFillRuleEvenOdd });
        ivars
            .ring
            .setPath(Some(&pebble::path(rect, Radii::uniform(DOT / 2.0))));
        ivars.ring.setOpacity(0.0);
        view.setAccessibilityElement(false);
        palette::watch(&*view, Self::restyle);
        view.restyle();
        view
    }

    pub fn set_status(&self, status: Status) {
        if self.ivars().status.replace(status) != status {
            self.restyle();
        }
    }

    /// For snapshots: its ring `t` seconds in.
    pub fn pose_pulse(&self, t: f64) {
        // Its loop off, or it is what a snapshot draws.
        if let Some(looping) = self.ivars().pulse.take() {
            looping.stop();
        }
        let (scale, alpha) = touches::pulse(t);
        let ring = &self.ivars().ring;
        touches::set_scale(ring, scale);
        spring::set(ring, "opacity", alpha);
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        skin::quietly(|| paint_dot(&ivars.dot, &ivars.ring, ivars.status.get(), &palette));
        self.sync();
    }

    fn sync(&self) {
        let ivars = self.ivars();
        let waiting = ivars.status.get() == Status::Waiting && self.window().is_some();
        let pulsing = ivars.pulse.borrow().is_some();
        if waiting && !pulsing {
            let looping = touches::keep_pulsing(self.mtm(), &ivars.ring);
            ivars.pulse.replace(Some(looping));
        } else if !waiting && let Some(looping) = ivars.pulse.take() {
            looping.stop();
        }
    }
}

/// A service's icon on its small `paper` chip, as its tile has it: beside
/// the title of its page.
pub struct IconChipIvars {
    icon: Cell<Icon>,
    chip: Retained<CAShapeLayer>,
    glyph: RefCell<Option<Retained<CALayer>>>,
}

define_class!(
    #[unsafe(super(objc2_app_kit::NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleIconChip"]
    #[ivars = IconChipIvars]
    pub struct IconChip;

    impl IconChip {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing_changed(&self) {
            if let Some(layer) = self.layer() {
                skin::set_scale(&layer, skin::backing_scale(self));
            }
        }
    }
);

impl IconChip {
    /// The chip's side.
    pub const SIDE: f64 = CHIP;

    pub fn new(mtm: MainThreadMarker, icon: Icon) -> Retained<Self> {
        let root = CALayer::new();
        let this = Self::alloc(mtm).set_ivars(IconChipIvars {
            icon: Cell::new(icon),
            chip: CAShapeLayer::new(),
            glyph: RefCell::new(None),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(CHIP, CHIP));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setLayer(Some(&root));
        view.setWantsLayer(true);
        let rect = CGRect::new(CGPoint::ZERO, CGSize::new(CHIP, CHIP));
        view.ivars().chip.setPath(Some(&pebble::path(
            rect,
            Radii::of(PebbleSize::S, Variant::B),
        )));
        root.addSublayer(&view.ivars().chip);
        view.setAccessibilityElement(false);
        palette::watch(&*view, Self::restyle);
        view.restyle();
        view
    }

    pub fn set_icon(&self, icon: Icon) {
        if self.ivars().icon.replace(icon) != icon {
            self.restyle();
        }
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        skin::quietly(|| {
            // On the sheet: the sheet's quiet pebble.
            ivars.chip.setFillColor(Some(&palette.cg(Token::Paper2)));
            if let Some(old) = ivars.glyph.take() {
                old.removeFromSuperlayer();
            }
            let glyph = ivars
                .icon
                .get()
                .layer(CHIP_ICON, palette.rgb(Token::Accent));
            glyph.setPosition(CGPoint::new(CHIP / 2.0, CHIP / 2.0));
            if let Some(layer) = self.layer() {
                layer.addSublayer(&glyph);
            }
            ivars.glyph.replace(Some(glyph));
        });
        if let Some(layer) = self.layer() {
            skin::set_scale(&layer, skin::backing_scale(self));
        }
    }
}

/// The square round a circle of `radius` about `center`.
fn circle(center: CGPoint, radius: f64) -> CGRect {
    let r = radius.max(0.0);
    CGRect::new(
        CGPoint::new(center.x - r, center.y - r),
        CGSize::new(2.0 * r, 2.0 * r),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_reads_its_name_its_state_and_its_permission() {
        let content = TileContent {
            icon: Icon::Calendar,
            title: "Agenda".into(),
            permission: "Your calendar".into(),
            status: Status::Waiting,
            state: "Waiting for a permission".into(),
        };
        assert_eq!(
            content.spoken(),
            "Agenda, Waiting for a permission, Your calendar"
        );
        // Room for the name, the permission and the state beside the chip.
        assert!(ServiceTile::height() >= CHIP + 2.0 * Role::Small.style().line_height);
    }
}
