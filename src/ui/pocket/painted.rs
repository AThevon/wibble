//! What the made-to-measure sheets share: a view whose layers are
//! painted from the palette again whenever the appearance or the theme
//! changes ([`Painted`]), and a word that is a link ([`TextLink`]): its
//! text, a hairline under it, and a clear switch over it that takes the
//! click, Space and Return, and VoiceOver's press.

use std::cell::RefCell;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use objc2_quartz_core::CALayer;

use super::switch::{CardSwitch, Kind};
use crate::ui::design::palette::{self, Palette, Token};
use crate::ui::design::typography::TextStyle;
use crate::ui::design::views::Paragraph;
use crate::ui::design::views::skin;

type Paint = dyn Fn(&Palette);

pub struct PaintedIvars {
    paint: RefCell<Option<Box<Paint>>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibblePaintedView"]
    #[ivars = PaintedIvars]
    /// A plain view (y-up) whose layers its owner paints, told again on
    /// each change of appearance or theme.
    pub struct Painted;

    impl Painted {
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.repaint();
        }
    }
);

impl Painted {
    pub fn new(mtm: MainThreadMarker) -> Retained<Painted> {
        let this = Self::alloc(mtm).set_ivars(PaintedIvars {
            paint: RefCell::new(None),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Painted> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        palette::watch(&*view, Self::repaint);
        view
    }

    /// Its layer, where the owner's layers go.
    pub fn layer_of(&self) -> Retained<CALayer> {
        self.layer().expect("a view that wants a layer has one")
    }

    /// `paint` colours its layers from the palette, now and after each
    /// change of appearance or theme.
    pub fn set_paint(&self, paint: impl Fn(&Palette) + 'static) {
        self.ivars().paint.replace(Some(Box::new(paint)));
        self.repaint();
    }

    pub fn repaint(&self) {
        let palette = palette::for_view(self);
        if let Some(paint) = self.ivars().paint.borrow().as_ref() {
            skin::quietly(|| paint(&palette));
        }
    }
}

/// A frame for a view `size` big, `top` from the top of a y-up parent
/// `height` tall.
pub fn from_top(height: f64, x: f64, top: f64, size: NSSize) -> NSRect {
    NSRect::new(NSPoint::new(x, (height - top - size.height).round()), size)
}

/// A word that is a link: its text in `ink`, a hairline under it, the
/// pointer's hand over it, a press runs its action.
pub struct TextLink {
    pub text: Retained<Paragraph>,
    line: Retained<Painted>,
    switch: Retained<CardSwitch>,
    ink: Token,
}

impl TextLink {
    pub fn new(mtm: MainThreadMarker, words: &str, style: TextStyle, ink: Token) -> TextLink {
        let text = Paragraph::new(mtm, words, style, ink, false);
        text.setAccessibilityElement(false);
        let line = Painted::new(mtm);
        let switch = CardSwitch::new(mtm, Kind::Button);
        switch.set_spoken(words, false);
        let link = TextLink {
            text,
            line,
            switch,
            ink,
        };
        paint_line(&link.line, ink, false);
        link
    }

    /// The views to add to its parent, the switch last (over the text).
    pub fn views(&self) -> [Retained<NSView>; 3] {
        [
            Retained::into_super(self.text.clone()),
            Retained::into_super(self.line.clone()),
            Retained::into_super(self.switch.clone()),
        ]
    }

    pub fn set_words(&self, words: &str) {
        self.text.set_text(words);
        self.switch.set_spoken(words, false);
    }

    /// What a press does.
    pub fn set_action(&self, action: Rc<dyn Fn()>) {
        let line = self.line.clone();
        let ink = self.ink;
        self.switch.set_handlers(
            // A hovered link's line darkens: it is there to press.
            move |flags| paint_line(&line, ink, flags.hovered || flags.focused || flags.pressed),
            move |_| action(),
        );
    }

    /// Its width as written.
    pub fn width(&self) -> f64 {
        self.text.natural_width().ceil()
    }

    /// Placed with its text's top left at `origin` in a y-up parent, the
    /// line under the text; returns its height.
    pub fn place(&self, origin: NSPoint) -> f64 {
        let height = self.text.fit(self.width() + 1.0);
        let width = self.text.frame().size.width;
        self.text
            .setFrameOrigin(NSPoint::new(origin.x, origin.y - height));
        self.line.setFrame(NSRect::new(
            NSPoint::new(origin.x, origin.y - height - 2.0),
            NSSize::new(width, 1.0),
        ));
        // The hit target: a little round the text.
        self.switch.setFrame(NSRect::new(
            NSPoint::new(origin.x - 4.0, origin.y - height - 6.0),
            NSSize::new(width + 8.0, height + 8.0),
        ));
        height + 3.0
    }
}

/// Paints `line` (a link's hairline) in `ink`, stronger under the
/// pointer.
fn paint_line(line: &Painted, ink: Token, strong: bool) {
    let layer = line.layer_of();
    line.set_paint(move |palette| {
        let alpha = if strong { 0.9 } else { 0.45 };
        layer.setBackgroundColor(Some(&palette.rgb(ink).cg_alpha(alpha)));
    });
}
