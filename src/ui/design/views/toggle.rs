//! A switch for the settings (docs/design.md): a pill track in `paper2`,
//! `chosen` once on, and a knob on its crisp `cast` shadow that slides
//! across on a spring: `paper`, `onchosen` once on (light on the deep
//! track in dark, never a dark knob on a light track). A switch to
//! VoiceOver.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{
    AllocAnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityCheckBoxRole, NSAccessibilitySwitchSubrole, NSCursor, NSEvent,
    NSFocusRingType, NSTrackingArea, NSTrackingAreaOptions, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CALayer, CAShapeLayer, CATransaction};

use super::skin::{self, Flags, Motion, Skin, State};
use crate::ui::design::elevation::HOVER_LIFT;
use crate::ui::design::palette::{self, Token};
use crate::ui::design::pebble::{self, Radii};
use crate::ui::design::space;
use crate::ui::design::spring::{self, SQUASH, Spring, SpringState};
use crate::ui::design::{flourish, keyframes, motion};

/// The track, and the knob inside it.
const TRACK: CGSize = CGSize::new(38.0, 22.0);
const KNOB: f64 = 16.0;
/// The share of the knob's way over which the track takes its new color:
/// as the knob passes its middle.
const TRACK_EASE: (f64, f64) = (0.1, 0.45);
const INSET: f64 = 3.0;
/// The knob's shadow, below it.
const KNOB_SHADOW: f64 = 2.0;

/// The knob's scales `t` seconds into its slide: a press let go from
/// `squashed` on `spring.press`, times the stretch of its speed.
fn knob_scale(squashed: (f64, f64), t: f64) -> (f64, f64) {
    let release = |from: f64| {
        let mut state = SpringState::new(Spring::PRESS, from, 1.0);
        state.advance(t);
        state.value
    };
    let (_, (sx, sy)) = flourish::knob_at(t);
    (release(squashed.0) * sx, release(squashed.1) * sy)
}

/// `values` with their last one exactly `rest`.
fn landed(mut values: Vec<f64>, rest: f64) -> Vec<f64> {
    if let Some(last) = values.last_mut() {
        *last = rest;
    }
    values
}

/// Told the new value when the user flips it.
type Flipped = dyn Fn(bool);

pub struct ToggleIvars {
    on: Cell<bool>,
    flags: Cell<Flags>,
    label: RefCell<String>,
    action: RefCell<Option<Box<Flipped>>>,
    skin: RefCell<Option<Skin>>,
    knob: Retained<CALayer>,
    knob_fill: Retained<CAShapeLayer>,
    knob_shadow: Retained<CAShapeLayer>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleToggle"]
    #[ivars = ToggleIvars]
    pub struct Toggle;

    impl Toggle {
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

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            let point = self.convertPoint_fromView(event.locationInWindow(), None);
            self.update(|flags| flags.pressed = false);
            if skin::inside(self.bounds(), point) {
                self.flip();
            }
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let keys = event.charactersIgnoringModifiers().map(|keys| keys.to_string());
            if matches!(keys.as_deref(), Some(" " | "\r")) {
                self.flip();
            } else {
                // SAFETY: forwards the event to NSView, which passes it up the responder chain.
                unsafe { msg_send![super(self), keyDown: event] }
            }
        }

        #[unsafe(method(resetCursorRects))]
        fn reset_cursor_rects(&self) {
            if !self.ivars().flags.get().disabled {
                self.addCursorRect_cursor(self.bounds(), &NSCursor::pointingHandCursor());
            }
        }

        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing_changed(&self) {
            self.restyle();
        }

        #[unsafe(method(accessibilityPerformPress))]
        fn accessibility_press(&self) -> bool {
            let enabled = !self.ivars().flags.get().disabled;
            if enabled {
                self.flip();
            }
            enabled
        }

        #[unsafe(method_id(accessibilityValue))]
        fn accessibility_value(&self) -> Option<Retained<AnyObject>> {
            let on = NSNumber::new_bool(self.ivars().on.get());
            Some(Retained::into_super(Retained::into_super(Retained::into_super(on))))
        }

        #[unsafe(method_id(accessibilityLabel))]
        fn accessibility_label(&self) -> Option<Retained<NSString>> {
            Some(NSString::from_str(&self.ivars().label.borrow()))
        }
    }
);

impl Toggle {
    /// A switch read as `label` by VoiceOver (its row's title).
    pub fn new(mtm: MainThreadMarker, label: &str, on: bool) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ToggleIvars {
            on: Cell::new(on),
            flags: Cell::new(Flags::default()),
            label: RefCell::new(label.to_string()),
            action: RefCell::new(None),
            skin: RefCell::new(None),
            knob: CALayer::new(),
            knob_fill: CAShapeLayer::new(),
            knob_shadow: CAShapeLayer::new(),
        });
        let size = NSSize::new(TRACK.width, TRACK.height.max(space::MIN_HIT));
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), size);
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let toggle: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        toggle.setFocusRingType(NSFocusRingType::None);
        let skin = Skin::new(&toggle);
        let ivars = toggle.ivars();
        skin.body.addSublayer(&ivars.knob_shadow);
        skin.body.addSublayer(&ivars.knob);
        ivars.knob.addSublayer(&ivars.knob_fill);
        ivars.skin.replace(Some(skin));
        toggle.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        unsafe {
            toggle.setAccessibilityRole(Some(NSAccessibilityCheckBoxRole));
            toggle.setAccessibilitySubrole(Some(NSAccessibilitySwitchSubrole));
        }
        let options = NSTrackingAreaOptions::MouseEnteredAndExited
            | NSTrackingAreaOptions::ActiveInKeyWindow
            | NSTrackingAreaOptions::InVisibleRect;
        let owner: &AnyObject = &toggle;
        // SAFETY: the toggle owns the area and outlives it; no user info is attached.
        let area = unsafe {
            NSTrackingArea::initWithRect_options_owner_userInfo(
                NSTrackingArea::alloc(),
                frame,
                options,
                Some(owner),
                None,
            )
        };
        toggle.addTrackingArea(&area);
        palette::watch(&*toggle, Self::restyle);
        toggle.restyle();
        let y = TRACK.height / 2.0;
        skin::quietly(|| {
            ivars.knob.setPosition(CGPoint::new(toggle.knob_x(), y));
            ivars
                .knob_shadow
                .setPosition(CGPoint::new(toggle.knob_x(), y - KNOB_SHADOW));
        });
        toggle
    }

    /// Runs `action` with the new value each time the user flips it.
    pub fn set_action(&self, action: impl Fn(bool) + 'static) {
        self.ivars().action.replace(Some(Box::new(action)));
    }

    pub fn is_on(&self) -> bool {
        self.ivars().on.get()
    }

    /// Sets the value without telling the action, the knob sliding over.
    pub fn set_on(&self, on: bool) {
        if self.ivars().on.replace(on) != on {
            // From the color on screen: a flip back halfway through the
            // last one eases on from there, at once, never a flash of the
            // color it was heading to.
            let (was, easing) = self
                .ivars()
                .skin
                .borrow()
                .as_ref()
                .map_or((None, false), Skin::shown_fill_color);
            self.restyle();
            self.slide(true);
            // The track takes its color as the knob passes its middle.
            if let (Some(was), Some(skin)) = (was, self.ivars().skin.borrow().as_ref())
                && !motion::reduced()
                && let Some(now) = skin.fill_color()
            {
                let (start, end) = if easing { (0.0, 0.35) } else { TRACK_EASE };
                skin.ease_fill(&was, &now, start, end, flourish::knob_length());
            }
        }
    }

    /// Flips it as a click on it would, telling the action: for a row
    /// whose whole width flips its switch. Nothing while it is disabled.
    pub fn press(&self) {
        self.flip();
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.update(|flags| flags.disabled = !enabled);
        self.setAccessibilityEnabled(enabled);
    }

    /// Shows `state` at once and keeps it: for snapshots.
    pub fn show(&self, state: State) {
        self.ivars().flags.set(Flags::showing(state));
        self.apply(false);
    }

    fn flip(&self) {
        if self.ivars().flags.get().disabled {
            return;
        }
        let on = !self.ivars().on.get();
        self.set_on(on);
        if let Some(action) = self.ivars().action.borrow().as_ref() {
            action(on);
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

    /// The track does not move; the knob lifts on hover and squashes on a
    /// press, and the track takes the focus ring.
    fn apply(&self, animated: bool) {
        let flags = self.ivars().flags.get();
        let palette = palette::for_view(self);
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin.show(flags, Motion::STILL, palette.mode, animated);
        }
        let active = !flags.disabled;
        let pressed = active && flags.pressed;
        let lift = if active && flags.hovered && !pressed {
            HOVER_LIFT / 2.0
        } else {
            0.0
        };
        let (sx, sy) = if pressed { SQUASH } else { (1.0, 1.0) };
        let knob = &self.ivars().knob;
        for (key, to) in [
            ("transform.translation.y", lift),
            ("transform.scale.x", sx),
            ("transform.scale.y", sy),
        ] {
            if animated {
                spring::animate(knob, key, to, Spring::PRESS);
            } else {
                spring::set(knob, key, to);
            }
        }
    }

    fn track_rect(&self) -> CGRect {
        let bounds = self.bounds();
        CGRect::new(
            CGPoint::new(0.0, ((bounds.size.height - TRACK.height) / 2.0).round()),
            TRACK,
        )
    }

    fn knob_x(&self) -> f64 {
        let left = INSET + KNOB / 2.0;
        if self.ivars().on.get() {
            TRACK.width - left
        } else {
            left
        }
    }

    /// Moves the knob to its side, on the selection spring, stretching
    /// with its speed and landing round (`flourish::knob_at`), out of a
    /// press if it was in one.
    fn slide(&self, animated: bool) {
        let ivars = self.ivars();
        let x = self.knob_x();
        let from = spring::current(&ivars.knob, "position.x").unwrap_or(x);
        if animated && !motion::reduced() && (from - x).abs() > 0.5 {
            let squashed = (
                spring::current(&ivars.knob, "transform.scale.x").unwrap_or(1.0),
                spring::current(&ivars.knob, "transform.scale.y").unwrap_or(1.0),
            );
            let length = flourish::knob_length();
            let along = keyframes::sample(length, |t| from + (x - from) * flourish::knob_at(t).0);
            let wide = keyframes::sample(length, |t| knob_scale(squashed, t).0);
            let high = keyframes::sample(length, |t| knob_scale(squashed, t).1);
            // Exactly at rest at the end.
            let (along, wide, high) = (landed(along, x), landed(wide, 1.0), landed(high, 1.0));
            CATransaction::begin();
            CATransaction::setDisableActions(true);
            keyframes::play_numbers(&ivars.knob, "position.x", &along, length);
            keyframes::play_numbers(&ivars.knob_shadow, "position.x", &along, length);
            keyframes::play_numbers(&ivars.knob, "transform.scale.x", &wide, length);
            keyframes::play_numbers(&ivars.knob, "transform.scale.y", &high, length);
            // Its shadow stretches with it (never pressed: it stays down).
            let wide = landed(
                keyframes::sample(length, |t| knob_scale((1.0, 1.0), t).0),
                1.0,
            );
            let high = landed(
                keyframes::sample(length, |t| knob_scale((1.0, 1.0), t).1),
                1.0,
            );
            keyframes::play_numbers(&ivars.knob_shadow, "transform.scale.x", &wide, length);
            keyframes::play_numbers(&ivars.knob_shadow, "transform.scale.y", &high, length);
            CATransaction::commit();
            return;
        }
        if animated {
            spring::animate(&ivars.knob, "position.x", x, Spring::SELECT);
            spring::animate(&ivars.knob_shadow, "position.x", x, Spring::SELECT);
        } else {
            spring::set(&ivars.knob, "position.x", x);
            spring::set(&ivars.knob_shadow, "position.x", x);
        }
    }

    /// Snapshots: the knob `t` seconds into its way to the side it is
    /// on now (`None`: there).
    pub fn show_slide_at(&self, t: Option<f64>) {
        let ivars = self.ivars();
        let x = self.knob_x();
        let other = TRACK.width - x;
        let (along, (sx, sy)) = t.map_or((1.0, (1.0, 1.0)), flourish::knob_at);
        let at = other + (x - other) * along;
        // The track's color as `ease_fill` plays it: the other side's
        // until the knob is under way, this side's past its middle.
        let palette = palette::for_view(self);
        let (to, from) = if ivars.on.get() {
            (Token::Chosen, Token::Paper2)
        } else {
            (Token::Paper2, Token::Chosen)
        };
        let share = t.map_or(1.0, |t| {
            let (start, end) = TRACK_EASE;
            (t / flourish::knob_length() - start) / (end - start)
        });
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            let color = palette.rgb(from).mix(palette.rgb(to), share);
            skin.set_fill_color(&color.cg());
        }
        spring::set(&ivars.knob, "position.x", at);
        spring::set(&ivars.knob_shadow, "position.x", at);
        for layer in [&*ivars.knob, &*ivars.knob_shadow] {
            spring::set(layer, "transform.scale.x", sx);
            spring::set(layer, "transform.scale.y", sy);
        }
    }

    fn restyle(&self) {
        let palette = palette::for_view(self);
        let ivars = self.ivars();
        let (track, knob_fill) = if ivars.on.get() {
            (Token::Chosen, Token::OnChosen)
        } else {
            (Token::Paper2, Token::Paper)
        };
        // A paper2 track all but vanishes on paper: off, an ink2 rim keeps
        // it 3:1 from what it sits on.
        let edge = (!ivars.on.get()).then_some(skin::RIM);
        let radii = Radii::uniform(TRACK.height / 2.0);
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            skin.shape(self.bounds(), self.track_rect(), radii, None, edge);
            skin.paint(&palette, track, None, edge);
        }
        let knob = CGRect::new(CGPoint::ZERO, CGSize::new(KNOB, KNOB));
        let path = pebble::path(knob, Radii::uniform(KNOB / 2.0));
        skin::quietly(|| {
            for layer in [&ivars.knob_fill, &ivars.knob_shadow] {
                layer.setPath(Some(&path));
                layer.setBounds(knob);
            }
            ivars.knob_fill.setFrame(knob);
            ivars.knob.setBounds(knob);
            ivars.knob_fill.setFillColor(Some(&palette.cg(knob_fill)));
            ivars
                .knob_shadow
                .setFillColor(Some(&palette.cg(Token::Cast)));
        });
        self.apply(false);
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            skin::set_scale(&skin.body, skin::backing_scale(self));
        }
    }
}
