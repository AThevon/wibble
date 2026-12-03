//! The report's sheet ("Report a problem"): a small floating window of
//! its own, in the middle of the screen, that shows the whole report for
//! the user to read before anything leaves the Mac by their hand. A
//! `paper` pebble with its title, a line that says nothing is sent, the
//! report in the fixed-width face on a `paper2` pebble that scrolls, what
//! it never holds, where to send it, and three buttons: copy the report
//! (the main one), show the log in Finder, close. Esc closes it too.
//!
//! It is made when it opens, from words and a text it is handed, and
//! knows nothing of where they come from.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use objc2::rc::{Retained, Weak};
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAccessibility, NSAppearance, NSAppearanceCustomization, NSView, NSWindow, NSWorkspace,
};
use objc2_foundation::{NSArray, NSPoint, NSRect, NSSize, NSString, NSURL};

use super::floating::{self, FloatStyle};
use super::key_panel::KeyPanel;
use super::privacy;
use crate::ui::design::elevation::Elevation;
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{
    ButtonContent, ButtonKind, PageScroll, Paragraph, Pebble, PebbleButton, Surface,
};

/// The sheet's width, and the room around it for its shadow.
pub const WIDTH: f64 = 560.0;
const MARGIN: f64 = space::L;
/// Inside the sheet, between its parts, and inside the report's pebble.
const PAD: f64 = space::XL;
const GAP: f64 = space::M;
const BOX_PAD: f64 = space::M;
/// The report's pebble: as tall as its text, between these.
const BOX_LEAST: f64 = 120.0;
const BOX_MOST: f64 = 300.0;
/// Between two buttons.
const BUTTON_GAP: f64 = space::S;

/// The sheet's words, in the user's language.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    pub title: String,
    /// Read it, copy it, send it yourself.
    pub intro: String,
    /// What it never holds.
    pub none: String,
    /// Where to send it.
    pub to: String,
    pub copy: String,
    /// The copy button's label once pressed.
    pub copied: String,
    pub show_log: String,
    pub close: String,
    /// What VoiceOver calls the text.
    pub text_label: String,
}

/// Puts `text` on the pasteboard; whether it took it.
pub fn copy(text: &str) -> bool {
    super::pasteboard::copy(text)
}

/// Shows `file` selected in Finder, or opens its folder when the file is
/// not there yet.
pub fn reveal(file: &Path) {
    let url = |path: &Path| NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    let workspace = NSWorkspace::sharedWorkspace();
    if file.exists() {
        workspace.activateFileViewerSelectingURLs(&NSArray::from_retained_slice(&[url(file)]));
    } else if let Some(folder) = file.parent() {
        workspace.openURL(&url(folder));
    }
}

pub struct ReportSheet {
    panel: Retained<KeyPanel>,
    view: Retained<NSView>,
}

impl ReportSheet {
    /// The sheet for `report`, laid out and hidden. `log` is the file its
    /// second button shows in Finder; without one the button is dimmed.
    pub fn new(
        mtm: MainThreadMarker,
        words: &Words,
        report: &str,
        log: Option<PathBuf>,
    ) -> ReportSheet {
        let inner = WIDTH - 2.0 * PAD;
        let title = Paragraph::new(
            mtm,
            &words.title,
            Role::Title.style().weight(500.0),
            Token::Ink,
            false,
        );
        let intro = Paragraph::new(mtm, &words.intro, Role::Body.style(), Token::Ink, true);
        let none = Paragraph::new(mtm, &words.none, Role::Small.style(), Token::Ink2, true);
        let to = Paragraph::new(mtm, &words.to, Role::Small.style(), Token::Ink2, true);
        let text = Paragraph::new(
            mtm,
            report,
            Role::Code.style().size(11.0, 16.0),
            Token::Ink,
            true,
        );
        text.setAccessibilityLabel(Some(&NSString::from_str(&words.text_label)));

        let button = |kind: ButtonKind, label: &str| {
            PebbleButton::new(
                mtm,
                kind,
                ButtonContent {
                    label: label.to_string(),
                    icon: None,
                    count: None,
                },
            )
        };
        let copy_button = button(ButtonKind::Primary, &words.copy);
        let log_button = button(ButtonKind::Secondary, &words.show_log);
        let close_button = button(ButtonKind::Secondary, &words.close);

        // Top down, then turned y-up as the pebble is laid out.
        let title_height = title.fit(inner);
        let intro_height = intro.fit(inner);
        let text_height = text.fit(inner - 2.0 * BOX_PAD);
        let box_height = (text_height + 2.0 * BOX_PAD).clamp(BOX_LEAST, BOX_MOST);
        let none_height = none.fit(inner);
        let to_height = to.fit(inner);
        let sizes = [
            copy_button.frame().size,
            log_button.frame().size,
            close_button.frame().size,
        ];
        let button_height = sizes.iter().map(|size| size.height).fold(0.0, f64::max);
        // On one row when they fit (close at its end), else one a line.
        let in_a_row = sizes.iter().map(|size| size.width).sum::<f64>() + 2.0 * BUTTON_GAP <= inner;
        let buttons_height = if in_a_row {
            button_height
        } else {
            3.0 * button_height + 2.0 * BUTTON_GAP
        };
        let tops = {
            let title_top = PAD;
            let intro_top = title_top + title_height + space::S;
            let box_top = intro_top + intro_height + GAP;
            let none_top = box_top + box_height + GAP;
            let to_top = none_top + none_height + space::XS;
            let buttons_top = to_top + to_height + space::L;
            [title_top, intro_top, box_top, none_top, to_top, buttons_top]
        };
        let height = (tops[5] + buttons_height + PAD).ceil();
        let up = |top: f64, tall: f64| (height - top - tall).round();

        let sheet = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(MARGIN, MARGIN), NSSize::new(WIDTH, height)),
            PebbleSize::L,
            Variant::C,
            Token::Paper,
            Elevation::Floating,
        );
        sheet.set_label(&words.title);
        title.setFrameOrigin(NSPoint::new(PAD, up(tops[0], title_height)));
        intro.setFrameOrigin(NSPoint::new(PAD, up(tops[1], intro_height)));
        none.setFrameOrigin(NSPoint::new(PAD, up(tops[3], none_height)));
        to.setFrameOrigin(NSPoint::new(PAD, up(tops[4], to_height)));

        // The report on its own pebble, scrolling when it is long.
        let box_frame = NSRect::new(
            NSPoint::new(PAD, up(tops[2], box_height)),
            NSSize::new(inner, box_height),
        );
        let boxed = Pebble::new(
            mtm,
            box_frame,
            PebbleSize::M,
            Variant::A,
            Token::Paper2,
            Elevation::Flat,
        );
        let scroll = PageScroll::new(
            mtm,
            NSRect::new(
                NSPoint::new(0.0, BOX_PAD / 2.0),
                NSSize::new(inner, box_height - BOX_PAD),
            ),
        );
        text.setFrameOrigin(NSPoint::new(BOX_PAD, BOX_PAD / 2.0));
        scroll.document.addSubview(&text);
        scroll.finish(text_height + BOX_PAD);
        boxed.addSubview(&scroll.view);

        // The buttons.
        if in_a_row {
            let y = up(tops[5], button_height);
            copy_button.setFrameOrigin(NSPoint::new(PAD, y));
            log_button.setFrameOrigin(NSPoint::new(PAD + sizes[0].width + BUTTON_GAP, y));
            close_button.setFrameOrigin(NSPoint::new(WIDTH - PAD - sizes[2].width, y));
        } else {
            for (line, button) in [&copy_button, &log_button, &close_button]
                .into_iter()
                .enumerate()
            {
                let top = tops[5] + line as f64 * (button_height + BUTTON_GAP);
                button.setFrameOrigin(NSPoint::new(PAD, up(top, button_height)));
            }
        }
        log_button.set_surface(Surface::Paper);
        close_button.set_surface(Surface::Paper);

        for part in [&title, &intro, &none, &to] {
            sheet.addSubview(part);
        }
        sheet.addSubview(&boxed);
        sheet.addSubview(&copy_button);
        sheet.addSubview(&log_button);
        sheet.addSubview(&close_button);

        let frame = NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(WIDTH + 2.0 * MARGIN, height + 2.0 * MARGIN),
        );
        let view = NSView::initWithFrame(NSView::alloc(mtm), frame);
        view.setWantsLayer(true);
        view.addSubview(&sheet);

        // Esc and Close put it away; the panel is told once it exists.
        let held: Rc<std::cell::OnceCell<Weak<KeyPanel>>> = Rc::default();
        let close: Rc<dyn Fn()> = {
            let held = Rc::clone(&held);
            Rc::new(move || {
                if let Some(panel) = held.get().and_then(Weak::load) {
                    panel.orderOut(None);
                }
            })
        };
        let panel = KeyPanel::new(mtm, frame, Rc::clone(&close));
        floating::dress(&panel, FloatStyle::Detail);
        panel.setContentView(Some(&view));
        let _ = held.set(Weak::from_retained(&panel));

        close_button.set_action(move || close());
        {
            let report = report.to_string();
            let copied = words.copied.clone();
            let weak = Weak::from_retained(&copy_button);
            copy_button.set_action(move || {
                if copy(&report)
                    && let Some(button) = weak.load()
                {
                    button.set_content(ButtonContent {
                        label: copied.clone(),
                        icon: None,
                        count: None,
                    });
                }
            });
        }
        match log {
            Some(log) => log_button.set_action(move || reveal(&log)),
            None => log_button.set_enabled(false),
        }

        ReportSheet { panel, view }
    }

    /// Shows it in the middle of `visible` (a screen's visible frame),
    /// a little above its middle, with the keyboard.
    pub fn show(&self, visible: NSRect) {
        self.panel
            .setFrameOrigin(Self::origin(self.panel.frame().size, visible));
        self.panel.makeKeyAndOrderFront(None);
        self.panel.orderFrontRegardless();
    }

    /// Where a sheet of `size` goes on `visible`: centered across, its
    /// middle a tenth of the height above the screen's, whole on it.
    pub fn origin(size: NSSize, visible: NSRect) -> NSPoint {
        let x = visible.origin.x + (visible.size.width - size.width) / 2.0;
        let middle = visible.origin.y + visible.size.height * 0.55;
        let highest = visible.origin.y + visible.size.height - size.height;
        let y = (middle - size.height / 2.0)
            .min(highest)
            .max(visible.origin.y);
        NSPoint::new(x.max(visible.origin.x).round(), y.round())
    }

    pub fn hide(&self) {
        self.panel.orderOut(None);
    }

    pub fn is_visible(&self) -> bool {
        self.panel.isVisible()
    }

    /// In screenshots and sharing or not, as the other windows.
    pub fn set_shielded(&self, on: bool) {
        let window: &NSWindow = &self.panel;
        privacy::shield(window, on);
    }

    /// Draws it in `appearance` rather than the system's (snapshots).
    pub fn set_appearance(&self, appearance: Option<&NSAppearance>) {
        self.panel.setAppearance(appearance);
    }

    /// Its content view, for snapshots.
    pub fn view(&self) -> &NSView {
        &self.view
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_opens_in_the_middle_a_little_high_and_whole_on_the_screen() {
        let visible = NSRect::new(NSPoint::new(100.0, 50.0), NSSize::new(1400.0, 800.0));
        let at = ReportSheet::origin(NSSize::new(600.0, 500.0), visible);
        assert_eq!(at.x, 500.0);
        // Its middle at 55% of the height.
        assert_eq!(at.y, 50.0 + 440.0 - 250.0);
        // Taller than what is left above: kept under the top.
        let tall = ReportSheet::origin(NSSize::new(600.0, 780.0), visible);
        assert_eq!(tall.y + 780.0, 850.0);
        // Larger than the screen: from its bottom left.
        let huge = ReportSheet::origin(NSSize::new(2_000.0, 1_000.0), visible);
        assert_eq!((huge.x, huge.y), (100.0, 50.0));
    }
}
