//! The keys of the pocket, over it while `?` holds it open: a floating
//! `paper` pebble covering the cards, with its title (medium weight,
//! sentence case) and one key a line, its cap on a small `paper2` pebble
//! in Martian Mono, what it does beside it in body type. `?` again, Esc or
//! a click on it put it away. Built when it shows (Tab only when there is a chat to go
//! to); never rebuilt per frame.

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::ui::design::elevation::Elevation;
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{Paragraph, Pebble};
use crate::ui::terrarium::click::ClickView;

/// Inside the pebble, between its lines, and between a cap and its words.
const PAD: f64 = space::L;
const LINE_GAP: f64 = space::S;
const CAP_GAP: f64 = space::M;
/// A cap's padding across, and its height.
const CAP_PAD: f64 = space::S;
const CAP_HEIGHT: f64 = space::HEIGHT_S;
/// The narrowest the overlay is, and the widest its lines run (about 62
/// characters of body type).
pub const WIDTH: f64 = 340.0;
const LINES_MOST: f64 = 460.0;

/// What a key does, and its cap ("Return", "← → ↑ ↓").
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyLine {
    pub cap: String,
    pub does: String,
}

pub struct HelpView {
    pub pebble: Retained<Pebble>,
    /// A click anywhere on it puts it away.
    click: Retained<ClickView>,
    title: Retained<Paragraph>,
    lines: Vec<(Retained<Pebble>, Retained<Paragraph>, Retained<Paragraph>)>,
}

impl HelpView {
    /// Hidden until shown; a click on it runs `dismiss`.
    pub fn new(
        mtm: MainThreadMarker,
        title: &str,
        keys: &[KeyLine],
        dismiss: impl Fn() + 'static,
    ) -> HelpView {
        let pebble = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, 100.0)),
            PebbleSize::L,
            Variant::C,
            Token::Paper,
            Elevation::Floating,
        );
        pebble.set_label(title);
        pebble.setHidden(true);
        let click = ClickView::new(mtm, NSRect::ZERO);
        click.set_action(dismiss, None);
        let heading = Paragraph::new(
            mtm,
            title,
            Role::Title.style().weight(500.0),
            Token::Ink,
            false,
        );
        pebble.addSubview(&heading);
        let lines = keys
            .iter()
            .enumerate()
            .map(|(index, key)| {
                let cap = Pebble::new(
                    mtm,
                    NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(40.0, CAP_HEIGHT)),
                    PebbleSize::S,
                    Variant::nth(index),
                    Token::Paper2,
                    Elevation::Flat,
                );
                let face = Paragraph::new(mtm, &key.cap, Role::Figure.style(), Token::Ink, false);
                cap.addSubview(&face);
                let does = Paragraph::new(mtm, &key.does, Role::Body.style(), Token::Ink, true);
                pebble.addSubview(&cap);
                pebble.addSubview(&does);
                (cap, face, does)
            })
            .collect();
        // Over its words: a click anywhere on it is the click's.
        pebble.addSubview(&click);
        HelpView {
            pebble,
            click,
            title: heading,
            lines,
        }
    }

    /// Lays it out over `cover` (the pocket's case): its lines wrapped at
    /// its own inner width (at most about 62 characters), the title and
    /// its lines together in the middle of its height; returns its size,
    /// `cover` at least, [`WIDTH`] wide at least (its frame's origin left
    /// as it is).
    pub fn fit(&self, cover: NSSize) -> NSSize {
        let width = cover.width.max(WIDTH);
        let inner = (width - 2.0 * PAD).min(LINES_MOST);
        // The caps' column as wide as the widest cap.
        let caps: Vec<f64> = self
            .lines
            .iter()
            .map(|(_, face, _)| face.natural_width() + 2.0 * CAP_PAD)
            .collect();
        let cap_width = caps.iter().copied().fold(0.0, f64::max).ceil();
        let words = (inner - cap_width - CAP_GAP).max(60.0);
        // Top down, then turned y-up.
        let title_height = self.title.fit(inner);
        let mut y = PAD + title_height + LINE_GAP + space::XS;
        let mut placed = Vec::with_capacity(self.lines.len());
        for (_, face, does) in &self.lines {
            let face_height = face.fit(cap_width - 2.0 * CAP_PAD);
            let does_height = does.fit(words);
            let line = does_height.max(CAP_HEIGHT);
            placed.push((y, line, face_height, does_height));
            y += line + LINE_GAP;
        }
        let content = (y - LINE_GAP + PAD).ceil();
        let height = content.max(cover.height);
        // What is left over goes above and below, half each: no empty
        // band under the last line.
        let shift = ((height - content) / 2.0).floor();
        let placed: Vec<_> = placed
            .into_iter()
            .map(|(top, line, face, does)| (top + shift, line, face, does))
            .collect();
        self.pebble.setFrameSize(NSSize::new(width, height));
        self.click.setFrame(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(width, height),
        ));
        self.title
            .setFrameOrigin(NSPoint::new(PAD, height - shift - PAD - title_height));
        for ((cap, face, does), (top, line, face_height, does_height)) in
            self.lines.iter().zip(placed)
        {
            let middle = height - top - line / 2.0;
            cap.setFrame(NSRect::new(
                NSPoint::new(PAD, (middle - CAP_HEIGHT / 2.0).round()),
                NSSize::new(cap_width, CAP_HEIGHT),
            ));
            let face_width = face.frame().size.width;
            face.setFrameOrigin(NSPoint::new(
                ((cap_width - face_width) / 2.0).round(),
                ((CAP_HEIGHT - face_height) / 2.0).round(),
            ));
            does.setFrameOrigin(NSPoint::new(
                PAD + cap_width + CAP_GAP,
                (middle - does_height / 2.0).round(),
            ));
        }
        NSSize::new(width, height)
    }
}
