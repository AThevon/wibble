//! The menu bar icon: an `NSStatusItem` with a template image (macOS
//! tints it for a light or a dark bar, and when it is pressed) and a
//! plain menu whose rows run closures. It knows nothing of the app: the
//! core gives it its icon, its name and its rows.

use std::cell::RefCell;
use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSImage, NSMenu, NSMenuItem, NSStatusBar, NSStatusItem};
use objc2_foundation::NSString;

use crate::ui::design::Icon;
use crate::ui::design::color::Rgb;
use crate::ui::target::ClosureTarget;

/// The icon's side in the bar, in points.
pub const SIDE: f64 = 18.0;
/// `NSSquareStatusItemLength`: as wide as the bar is thick.
const SQUARE: f64 = -2.0;
/// Under which macOS remembers where the user dragged it in the bar.
const AUTOSAVE: &str = "WibbleMenuBar";

/// One row of the menu.
pub enum Row {
    Do { title: String, run: Rc<dyn Fn()> },
    Gap,
}

/// `icon` as a template image for the menu bar: only its shape counts,
/// macOS draws it dark on a light bar and light on a dark one.
pub fn template(icon: Icon) -> Retained<NSImage> {
    template_at(icon, SIDE)
}

/// The same, `side` points square (the snapshots draw it larger too).
pub fn template_at(icon: Icon, side: f64) -> Retained<NSImage> {
    let image = icon.image(side, Rgb::hex(0x000000));
    image.setTemplate(true);
    image
}

pub struct StatusItem {
    mtm: MainThreadMarker,
    item: Retained<NSStatusItem>,
    /// The rows' targets: a menu item holds its target weakly.
    targets: RefCell<Vec<Retained<ClosureTarget>>>,
}

impl StatusItem {
    /// A new icon in the menu bar, without image or menu yet.
    pub fn new(mtm: MainThreadMarker) -> StatusItem {
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(SQUARE);
        item.setAutosaveName(Some(&NSString::from_str(AUTOSAVE)));
        // Taking an item with an autosave name out of the bar is kept by
        // macOS as "not visible" under that name, and the next item made
        // with it would come back unseen: it is shown, whatever was kept.
        item.setVisible(true);
        StatusItem {
            mtm,
            item,
            targets: RefCell::new(Vec::new()),
        }
    }

    pub fn set_icon(&self, icon: Icon) {
        if let Some(button) = self.item.button(self.mtm) {
            button.setImage(Some(&template(icon)));
        }
    }

    /// Its name, for VoiceOver and its tooltip.
    pub fn set_label(&self, label: &str) {
        if let Some(button) = self.item.button(self.mtm) {
            let label = NSString::from_str(label);
            button.setToolTip(Some(&label));
            button.setAccessibilityLabel(Some(&label));
        }
    }

    /// Its menu, made anew from `rows`.
    pub fn set_rows(&self, rows: Vec<Row>) {
        let menu = NSMenu::new(self.mtm);
        // Every row can always be chosen: nothing here follows the
        // responder chain.
        menu.setAutoenablesItems(false);
        let mut targets = Vec::with_capacity(rows.len());
        for row in rows {
            match row {
                Row::Gap => menu.addItem(&NSMenuItem::separatorItem(self.mtm)),
                Row::Do { title, run } => {
                    let item = NSMenuItem::new(self.mtm);
                    item.setTitle(&NSString::from_str(&title));
                    let target = ClosureTarget::new(self.mtm, move || run());
                    target.wire(&item);
                    menu.addItem(&item);
                    targets.push(target);
                }
            }
        }
        self.item.setMenu(Some(&menu));
        *self.targets.borrow_mut() = targets;
    }
}

impl Drop for StatusItem {
    /// Out of the menu bar.
    fn drop(&mut self) {
        NSStatusBar::systemStatusBar().removeStatusItem(&self.item);
    }
}
