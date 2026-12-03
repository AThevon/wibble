//! A card on the sheet (docs/design.md): an L pebble in `paper2` on its
//! crisp `cast` shadow, holding a group of things (a day's meetings, a job,
//! a group of settings). What goes in it lays out downward in
//! [`Card::content`], inset by the card's padding; what sits on it takes
//! `Surface::Paper2` so it never melts into it.

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, define_class};
use objc2_app_kit::{NSAutoresizingMaskOptions, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::pebble_view::Pebble;
use crate::ui::design::elevation::Elevation;
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;

define_class!(
    /// A card's content: laid out downward, as the pages are.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleCardContent"]
    pub struct CardContent;

    impl CardContent {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }
    }
);

pub struct Card {
    /// The pebble: place and size it with `setFrame`.
    pub view: Retained<Pebble>,
    /// Where its content goes, flipped, inset by the padding; it follows
    /// the card's size.
    pub content: Retained<CardContent>,
}

impl Card {
    /// A card filling `frame` (in its parent's coordinates); give each
    /// card of a page its `index`, so no two neighbours share a shape.
    pub fn new(mtm: MainThreadMarker, frame: NSRect, index: usize) -> Card {
        let view = Pebble::new(
            mtm,
            frame,
            PebbleSize::L,
            Variant::nth(index),
            Token::Paper2,
            Elevation::Raised,
        );
        let pad = space::CARD_PADDING;
        let inner = NSRect::new(
            NSPoint::new(pad, pad),
            NSSize::new(
                (frame.size.width - 2.0 * pad).max(0.0),
                (frame.size.height - 2.0 * pad).max(0.0),
            ),
        );
        // SAFETY: NSView's designated initializer, on a fresh allocation.
        let content: Retained<CardContent> =
            unsafe { objc2::msg_send![CardContent::alloc(mtm), initWithFrame: inner] };
        // It grows and shrinks with the card.
        use NSAutoresizingMaskOptions as Follow;
        content.setAutoresizingMask(Follow::ViewWidthSizable | Follow::ViewHeightSizable);
        view.addSubview(&content);
        Card { view, content }
    }

    /// The card's height for content `height` high.
    pub fn height_for(content: f64) -> f64 {
        content + 2.0 * space::CARD_PADDING
    }

    /// What VoiceOver calls the group, e.g. "Today's meetings".
    pub fn set_label(&self, label: &str) {
        self.view.set_label(label);
    }
}
