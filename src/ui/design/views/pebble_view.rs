//! A pebble holding other views: a sheet, a card, a popover
//! (docs/design.md). It does not move; what is put in it draws over
//! it.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSAccessibilityGroupRole, NSView};
use objc2_foundation::{NSRect, NSSize, NSString};

use super::skin::{self, Edge, Flags, Motion, Skin};
use crate::ui::design::elevation::{self, Elevation};
use crate::ui::design::palette::{self, Token};
use crate::ui::design::pebble::{PebbleSize, Radii, Variant};

pub struct PebbleIvars {
    size: Cell<PebbleSize>,
    variant: Cell<Variant>,
    fill: Cell<Token>,
    elevation: Cell<Elevation>,
    /// Corners of its own, in place of its size's (a message's).
    radii: Cell<Option<Radii>>,
    /// Its shadow's color, in place of its elevation's (accent's cast).
    cast: Cell<Option<Token>>,
    /// A shadow on its way to `cast` from another color, and how far.
    cast_from: Cell<Option<(Token, f64)>>,
    /// Another pebble's fill and corners it is drawn on its way from,
    /// and how far (0 that pebble, 1 itself): a sheet leaving its card.
    from: Cell<Option<(Token, Radii, f64)>>,
    skin: RefCell<Option<Skin>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibblePebble"]
    #[ivars = PebbleIvars]
    pub struct Pebble;

    impl Pebble {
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

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing_changed(&self) {
            self.restyle();
        }
    }
);

impl Pebble {
    /// A pebble of `size` filled with `fill` at `elevation`; `variant`
    /// picks its corners (rotate it between neighbours).
    pub fn new(
        mtm: MainThreadMarker,
        frame: NSRect,
        size: PebbleSize,
        variant: Variant,
        fill: Token,
        elevation: Elevation,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(PebbleIvars {
            size: Cell::new(size),
            variant: Cell::new(variant),
            fill: Cell::new(fill),
            elevation: Cell::new(elevation),
            radii: Cell::new(None),
            cast: Cell::new(None),
            cast_from: Cell::new(None),
            from: Cell::new(None),
            skin: RefCell::new(None),
        });
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let pebble: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        pebble.ivars().skin.replace(Some(Skin::new(&pebble)));
        pebble.setAccessibilityElement(false);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        pebble.setAccessibilityRole(Some(unsafe { NSAccessibilityGroupRole }));
        palette::watch(&*pebble, Self::restyle);
        pebble.restyle();
        pebble
    }

    /// What VoiceOver calls the group, e.g. "Conversation".
    pub fn set_label(&self, label: &str) {
        self.setAccessibilityElement(true);
        self.setAccessibilityLabel(Some(&NSString::from_str(label)));
    }

    /// What it is filled with, its own (not a [`Self::set_from`] mix).
    pub fn fill(&self) -> Token {
        self.ivars().fill.get()
    }

    /// Drawn `mix` of the way from another pebble's `fill` and corners
    /// (0 that pebble, 1 itself), or as itself with `None`: a sheet that
    /// leaves its card in the card's look and takes its own on the way.
    pub fn set_from(&self, from: Option<(Token, Radii, f64)>) {
        if self.ivars().from.get() == from {
            return;
        }
        self.ivars().from.set(from);
        self.restyle();
    }

    pub fn set_fill(&self, fill: Token) {
        self.ivars().fill.set(fill);
        self.restyle();
    }

    pub fn set_variant(&self, variant: Variant) {
        self.ivars().variant.set(variant);
        self.restyle();
    }

    /// Which of its size's corners it has.
    pub fn variant(&self) -> Variant {
        self.ivars().variant.get()
    }

    /// Corners of its own, or back to its size's with `None`.
    pub fn set_radii(&self, radii: Option<Radii>) {
        self.ivars().radii.set(radii);
        self.restyle();
    }

    /// Its shadow in `cast` rather than its elevation's color.
    pub fn set_cast(&self, cast: Token) {
        self.ivars().cast.set(Some(cast));
        self.restyle();
    }

    /// Snapshots: its shadow `mix` of the way from `from`'s color to its
    /// cast's (a card turning), or its cast's alone with `None`.
    pub fn set_cast_from(&self, from: Option<(Token, f64)>) {
        self.ivars().cast_from.set(from);
        self.restyle();
    }

    /// Eases its shadow (and its outline) from `from`'s color to its
    /// cast's: `from` until `start`, its cast from `end` (fractions of
    /// `duration`), in the transaction open around it.
    pub fn ease_cast(&self, from: Token, start: f64, end: f64, duration: f64) {
        let palette = palette::for_view(self);
        let to = self.ivars().cast.get().unwrap_or(Token::Cast);
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin.ease_cast(&palette.cg(from), &palette.cg(to), start, end, duration);
        }
    }

    /// The shadow and the body together, to scale the whole pebble (a
    /// card that pops) without what hover and press move on its body.
    pub fn whole(&self) -> Option<Retained<objc2_quartz_core::CALayer>> {
        self.ivars()
            .skin
            .borrow()
            .as_ref()
            .map(|skin| skin.root.clone())
    }

    /// The skin, to add content layers to its body.
    pub fn body(&self) -> Option<Retained<objc2_quartz_core::CALayer>> {
        self.ivars()
            .skin
            .borrow()
            .as_ref()
            .map(|skin| skin.body.clone())
    }

    /// Shows what the pointer and the keyboard do to it (a card that is
    /// a control): hover lift and tilt as `motion` says, the focus ring.
    pub fn show(&self, flags: Flags, motion: Motion, animated: bool) {
        let mode = palette::for_view(self).mode;
        if let Some(skin) = self.ivars().skin.borrow().as_ref() {
            skin.show(flags, motion, mode, animated);
        }
    }

    /// Its corners as drawn.
    pub fn radii(&self) -> Radii {
        let ivars = self.ivars();
        let own = ivars
            .radii
            .get()
            .unwrap_or_else(|| Radii::of(ivars.size.get(), ivars.variant.get()));
        match ivars.from.get() {
            Some((_, radii, mix)) => radii.toward(own, mix),
            None => own,
        }
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        let shadow =
            ivars
                .elevation
                .get()
                .shadow(palette.mode)
                .map(|shadow| match ivars.cast.get() {
                    Some(color) => elevation::Shadow { color, ..shadow },
                    None => shadow,
                });
        // A floating pebble's dark outline, in its shadow's color.
        let edge = shadow.filter(|shadow| shadow.outline).map(|shadow| Edge {
            color: shadow.color,
            gap: 0.0,
            width: 1.0,
        });
        let radii = self.radii();
        let bounds = self.bounds();
        if let Some(skin) = ivars.skin.borrow().as_ref() {
            skin.shape(bounds, bounds, radii, shadow, edge);
            skin.paint(&palette, ivars.fill.get(), shadow, edge);
            if let Some((from, _, mix)) = ivars.from.get() {
                let color = palette.rgb(from).mix(palette.rgb(ivars.fill.get()), mix);
                skin.set_fill_color(&color.cg());
            }
            if let (Some(shadow), Some((from, mix))) = (shadow, ivars.cast_from.get()) {
                let color = palette.rgb(from).mix(palette.rgb(shadow.color), mix);
                skin.paint_cast(&color.cg());
            }
            skin::set_scale(&skin.body, skin::backing_scale(self));
        }
    }
}
