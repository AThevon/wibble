//! What the edit mode's pops are drawn on: a `paper` pebble over the
//! pocket, its heading (what it is about and, quieter, where), a close
//! pebble at its end, and what it holds laid out from the top under them.

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::ui::design::elevation::Elevation;
use crate::ui::design::icons::Icon;
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{Paragraph, Pebble, PebbleButton, Surface};
use crate::ui::top_down::TopDownView;

/// Inside the pebble, around what it holds.
pub const PAD: f64 = space::M;
/// Between two parts of a pop.
pub const GAP: f64 = space::S;
/// A pop's width, at most (less when the pocket is narrower).
pub const WIDTH: f64 = 320.0;

pub struct PopShell {
    pub pebble: Retained<Pebble>,
    /// What it holds, laid out from the top.
    pub body: Retained<TopDownView>,
    title: Retained<Paragraph>,
    place: Retained<Paragraph>,
    close: Retained<PebbleButton>,
}

impl PopShell {
    /// A pop whose close pebble (said `close_words`) runs `close`.
    pub fn new(mtm: MainThreadMarker, close_words: &str, close: impl Fn() + 'static) -> PopShell {
        let pebble = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, 100.0)),
            PebbleSize::L,
            Variant::C,
            Token::Paper,
            Elevation::Floating,
        );
        let body = TopDownView::new(mtm, pebble.bounds());
        pebble.addSubview(&body);
        let title = Paragraph::new(
            mtm,
            "",
            Role::Title.style().weight(500.0),
            Token::Ink,
            false,
        );
        let place = Paragraph::new(mtm, "", Role::Label.style(), Token::Ink2, false);
        let button = PebbleButton::icon_only(mtm, Icon::Close, close_words);
        button.set_surface(Surface::Paper);
        button.set_action(close);
        for view in [&*title as &objc2_app_kit::NSView, &place, &button] {
            body.addSubview(view);
        }
        PopShell {
            pebble,
            body,
            title,
            place,
            close: button,
        }
    }

    /// Its heading, and where it is about ("row 2, column 3"), quieter.
    pub fn set_title(&self, title: &str, place: &str) {
        self.title.set_text(title);
        self.place.set_text(place);
        self.pebble.set_label(title);
    }

    /// Lays its heading out `width` wide: its title beside the close
    /// pebble, where it is about on its own line under it; returns where
    /// what it holds starts, from its top.
    pub fn head(&self, width: f64) -> f64 {
        let close = self.close.frame().size;
        let room = (width - 2.0 * PAD - close.width - GAP).max(80.0);
        let title_h = self.title.fit(room);
        let line = title_h.max(close.height);
        self.title
            .setFrameOrigin(NSPoint::new(PAD, PAD + ((line - title_h) / 2.0).round()));
        self.close.setFrameOrigin(NSPoint::new(
            width - PAD - close.width,
            PAD + ((line - close.height) / 2.0).round(),
        ));
        let shown = !self.place.text().is_empty();
        self.place.setHidden(!shown);
        let mut bottom = PAD + line;
        if shown {
            let place_h = self.place.fit(width - 2.0 * PAD);
            self.place.setFrameOrigin(NSPoint::new(PAD, bottom - 2.0));
            bottom += place_h - 2.0;
        }
        bottom + GAP
    }

    /// Its size: `width` by `height` (what it holds ending there, its
    /// padding under it included).
    pub fn finish(&self, width: f64, height: f64) -> NSSize {
        let size = NSSize::new(width, height.ceil());
        self.pebble.setFrameSize(size);
        self.body
            .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
        size
    }
}
