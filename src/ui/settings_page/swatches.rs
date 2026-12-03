//! The themes as swatches, for the settings' Theme row: one small pebble
//! per theme of the habitat, in that theme's accent on its own accent
//! shadow, all the same size, the one worn with a check (no ring: the page
//! draws no hairline). A radio group, as a
//! segmented choice: Tab reaches each swatch, the arrows move the choice,
//! Space or Return picks the one focused; each is read by its theme's name.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityRadioButtonRole, NSAccessibilityRadioGroupRole, NSCursor,
    NSEvent, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::CALayer;

use crate::ui::design::elevation::{Elevation, Shadow};
use crate::ui::design::habitat;
use crate::ui::design::icons::{self, Icon};
use crate::ui::design::palette::{self, Palette, Token};
use crate::ui::design::pebble::{PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::views::skin::{self, Flags, Motion, Skin, State};

/// A swatch's pebble: an S pebble a little wider than high.
const WIDTH: f64 = space::HEIGHT_S + space::S;
const HEIGHT: f64 = space::HEIGHT_S;
/// Between two swatches.
const GAP: f64 = space::S;
/// macOS's key codes for the left and right arrows.
const LEFT_ARROW: u16 = 123;
const RIGHT_ARROW: u16 = 124;

pub struct SwatchIvars {
    theme: Cell<usize>,
    selected: Cell<bool>,
    flags: Cell<Flags>,
    skin: RefCell<Option<Skin>>,
    check: RefCell<Option<Retained<CALayer>>>,
    action: RefCell<Option<Rc<dyn Fn()>>>,
}

define_class!(
    /// One theme's swatch.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleThemeSwatch"]
    #[ivars = SwatchIvars]
    pub struct Swatch;

    impl Swatch {
        // The keyboard's focus only, as a pebble button's.
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            !self.ivars().flags.get().disabled
                && !crate::ui::design::views::button::clicking(self.mtm())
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
                self.fire();
            } else {
                // SAFETY: forwards the event to NSView, up to the group (the arrows).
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
                self.fire();
            }
            enabled
        }

        #[unsafe(method_id(accessibilityValue))]
        fn accessibility_value(&self) -> Option<Retained<AnyObject>> {
            let chosen = NSNumber::new_bool(self.ivars().selected.get());
            Some(Retained::into_super(Retained::into_super(Retained::into_super(chosen))))
        }
    }
);

impl Swatch {
    fn new(mtm: MainThreadMarker, theme: usize) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(SwatchIvars {
            theme: Cell::new(theme),
            selected: Cell::new(false),
            flags: Cell::new(Flags::default()),
            skin: RefCell::new(None),
            check: RefCell::new(None),
            action: RefCell::new(None),
        });
        let frame = NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(WIDTH, HEIGHT.max(space::MIN_HIT)),
        );
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let swatch: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        let skin = Skin::new(&swatch);
        let check = Icon::Check.layer(space::ICON_S, palette::for_view(&swatch).rgb(Token::Ink));
        skin.body.addSublayer(&check);
        swatch.ivars().check.replace(Some(check));
        swatch.ivars().skin.replace(Some(skin));
        swatch.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        swatch.setAccessibilityRole(Some(unsafe { NSAccessibilityRadioButtonRole }));
        let name = habitat::current().themes[theme].name;
        swatch.setAccessibilityLabel(Some(&NSString::from_str(name)));
        swatch.setToolTip(Some(&NSString::from_str(name)));
        skin::track_pointer(&swatch, false);
        palette::watch(&*swatch, Self::restyle);
        swatch.restyle();
        swatch
    }

    /// The palette of the theme it shows, in the view's own mode.
    fn palette(&self) -> Palette {
        let mode = palette::for_view(self).mode;
        Palette::new(habitat::current(), self.ivars().theme.get(), mode)
    }

    fn set_selected(&self, selected: bool) {
        if self.ivars().selected.replace(selected) != selected {
            self.restyle();
        }
    }

    fn contains(&self, event: &NSEvent) -> bool {
        let point = self.convertPoint_fromView(event.locationInWindow(), None);
        skin::inside(self.bounds(), point)
    }

    fn fire(&self) {
        if self.ivars().flags.get().disabled {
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
        if flags != self.ivars().flags.get() {
            self.ivars().flags.set(flags);
            self.apply(true);
        }
    }

    fn apply(&self, animated: bool) {
        let mode = self.palette().mode;
        let sign = if self.ivars().theme.get().is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin.show(
                self.ivars().flags.get(),
                Motion::pebble(sign),
                mode,
                animated,
            );
        }
    }

    /// Its own accent shadow, as an accent pebble's.
    fn shadow(&self, palette: &Palette) -> Option<Shadow> {
        Elevation::Raised.shadow(palette.mode).map(|shadow| Shadow {
            color: Token::AccentCast,
            ..shadow
        })
    }

    fn restyle(&self) {
        let worn = self.palette();
        let bounds = self.bounds();
        let selected = self.ivars().selected.get();
        let (width, height) = (WIDTH, HEIGHT);
        let rect = CGRect::new(
            CGPoint::new(0.0, ((bounds.size.height - height) / 2.0).round()),
            CGSize::new(width, height),
        );
        let radii =
            Radii::of(PebbleSize::S, Variant::nth(self.ivars().theme.get())).fitted(width, height);
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin.shape(bounds, rect, radii, self.shadow(&worn), None);
            skin.paint(&worn, Token::Accent, self.shadow(&worn), None);
        }
        if let Some(check) = self.ivars().check.borrow().as_ref() {
            skin::quietly(|| {
                check.setHidden(!selected);
                check.setFrame(CGRect::new(
                    CGPoint::new(
                        ((WIDTH - space::ICON_S) / 2.0).round(),
                        ((HEIGHT - space::ICON_S) / 2.0).round(),
                    ),
                    CGSize::new(space::ICON_S, space::ICON_S),
                ));
                icons::recolor(check, worn.rgb(Token::OnAccent));
            });
        }
        self.apply(false);
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin::set_scale(&skin.body, skin::backing_scale(self));
        }
    }
}

type Picked = dyn Fn(usize);

pub struct ThemeSwatchesIvars {
    selected: Cell<usize>,
    swatches: RefCell<Vec<Retained<Swatch>>>,
    action: RefCell<Option<Rc<Picked>>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleThemeSwatches"]
    #[ivars = ThemeSwatchesIvars]
    pub struct ThemeSwatches;

    impl ThemeSwatches {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        // A swatch focused passes the arrows up to here.
        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let step = match event.keyCode() {
                LEFT_ARROW => -1,
                RIGHT_ARROW => 1,
                _ => {
                    // SAFETY: forwards the event to NSView, up the responder chain.
                    unsafe { msg_send![super(self), keyDown: event] }
                    return;
                }
            };
            let count = self.ivars().swatches.borrow().len();
            let at = self.ivars().selected.get() as isize + step;
            if at >= 0 && (at as usize) < count {
                self.pick(at as usize);
                let swatch = self.ivars().swatches.borrow()[at as usize].clone();
                if let Some(window) = self.window() {
                    window.makeFirstResponder(Some(&swatch));
                }
            }
        }
    }
);

impl ThemeSwatches {
    /// The habitat's themes, `selected` worn, read as `label` (its row's
    /// title); sized to fit.
    pub fn new(mtm: MainThreadMarker, label: &str, selected: usize) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ThemeSwatchesIvars {
            selected: Cell::new(selected),
            swatches: RefCell::new(Vec::new()),
            action: RefCell::new(None),
        });
        let count = habitat::current().themes.len();
        let height = HEIGHT.max(space::MIN_HIT);
        let width = count as f64 * WIDTH + count.saturating_sub(1) as f64 * GAP;
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, height));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let group: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        let swatches: Vec<_> = (0..count)
            .map(|theme| {
                let swatch = Swatch::new(mtm, theme);
                swatch.setFrameOrigin(NSPoint::new(theme as f64 * (WIDTH + GAP), 0.0));
                let weak = objc2::rc::Weak::from_retained(&group);
                swatch.ivars().action.replace(Some(Rc::new(move || {
                    if let Some(group) = weak.load() {
                        group.pick(theme);
                    }
                })));
                group.addSubview(&swatch);
                swatch
            })
            .collect();
        group.ivars().swatches.replace(swatches);
        group.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        group.setAccessibilityRole(Some(unsafe { NSAccessibilityRadioGroupRole }));
        group.setAccessibilityLabel(Some(&NSString::from_str(label)));
        group.select(selected);
        group
    }

    /// Runs `action` with the theme the user picks.
    pub fn set_action(&self, action: impl Fn(usize) + 'static) {
        self.ivars().action.replace(Some(Rc::new(action)));
    }

    /// Rings theme `index` without telling the action.
    pub fn select(&self, index: usize) {
        self.ivars().selected.set(index);
        for (at, swatch) in self.ivars().swatches.borrow().iter().enumerate() {
            swatch.set_selected(at == index);
        }
    }

    /// Shows swatch `index` in `state` at once and keeps it: for snapshots.
    #[allow(dead_code)]
    pub fn show(&self, index: usize, state: State) {
        if let Some(swatch) = self.ivars().swatches.borrow().get(index) {
            swatch.ivars().flags.set(Flags::showing(state));
            swatch.apply(false);
        }
    }

    fn pick(&self, index: usize) {
        if index == self.ivars().selected.get() {
            return;
        }
        self.select(index);
        let action = self.ivars().action.borrow().clone();
        if let Some(action) = action {
            action(index);
        }
    }
}
