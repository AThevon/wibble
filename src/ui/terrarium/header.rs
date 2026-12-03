//! The sheet's top row: the page's title, and its status on the right.

use std::cell::RefCell;

use objc2::{MainThreadMarker, rc::Retained};
use objc2_app_kit::{NSLineBreakMode, NSTextField, NSView};
use objc2_foundation::{NSRect, NSString};

use super::layout::rect;
use crate::ui::design::palette::{Palette, Token};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::top_down::TopDownView;

/// The row's height: a tab's hit target.
pub const HEIGHT: f64 = space::MIN_HIT;

pub struct Header {
    root: Retained<TopDownView>,
    heading: Retained<NSTextField>,
    note: Retained<NSTextField>,
    /// The title and the status shown.
    shown: RefCell<(String, String)>,
}

fn label(mtm: MainThreadMarker, cut: NSLineBreakMode) -> Retained<NSTextField> {
    let field = NSTextField::labelWithString(&NSString::new(), mtm);
    field.setLineBreakMode(cut);
    field
}

impl Header {
    pub fn new(mtm: MainThreadMarker, frame: NSRect) -> Header {
        let root = TopDownView::new(mtm, frame);
        let heading = label(mtm, NSLineBreakMode::ByTruncatingTail);
        root.addSubview(&heading);
        let note = label(mtm, NSLineBreakMode::ByTruncatingHead);
        root.addSubview(&note);
        Header {
            root,
            heading,
            note,
            shown: RefCell::new((String::new(), String::new())),
        }
    }

    /// Shows `title`, and `status` after it if any, in `palette`.
    pub fn show(&self, title: &str, status: Option<&str>, palette: &Palette) {
        self.shown
            .replace((title.to_string(), status.unwrap_or_default().to_string()));
        self.paint(palette);
    }

    /// Recolors the texts and lays the row out.
    pub fn paint(&self, palette: &Palette) {
        let shown = self.shown.borrow();
        let (title, status) = (&shown.0, &shown.1);
        let ink = palette.ns(Token::Ink);
        self.heading
            .setAttributedStringValue(&Role::Title.style().weight(500.0).attributed(title, &ink));
        let quiet = palette.ns(Token::Ink2);
        self.note
            .setAttributedStringValue(&Role::Small.style().attributed(status, &quiet));
        self.note.setHidden(status.is_empty());
        drop(shown);
        self.layout();
    }

    /// The title from the left, up to half the row; the status in what is
    /// left, against the right edge.
    pub fn layout(&self) {
        let width = self.root.frame().size.width;
        let middle = |height: f64| ((HEIGHT - height) / 2.0).round();
        let title = self.heading.fittingSize();
        let title_width = title.width.ceil().min(width / 2.0);
        self.heading
            .setFrame(rect(0.0, middle(title.height), title_width, title.height));
        let status = self.note.fittingSize();
        let room = (width - title_width - space::S).max(0.0);
        let status_width = status.width.ceil().min(room);
        self.note.setFrame(rect(
            width - status_width,
            middle(status.height),
            status_width,
            status.height,
        ));
    }

    pub fn view(&self) -> &NSView {
        &self.root
    }
}
