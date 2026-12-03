//! The top band, always on screen: the creature's name on the sky and the
//! close pebble at the far end.

use std::rc::Rc;

use objc2::{MainThreadMarker, rc::Retained};
use objc2_app_kit::{NSTextField, NSView};
use objc2_foundation::{NSRect, NSString};

use super::layout::{BAND, rect};
use crate::ui::design::icons::Icon;
use crate::ui::design::palette::Palette;
use crate::ui::design::sky::SkyPhase;
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{ButtonContent, ButtonKind, PebbleButton};
use crate::ui::top_down::TopDownView;

pub struct Band {
    root: Retained<TopDownView>,
    label: Retained<NSTextField>,
    close: Retained<PebbleButton>,
    /// The name as last set, drawn again on each paint.
    name: std::cell::RefCell<String>,
}

impl Band {
    pub fn new(mtm: MainThreadMarker, frame: NSRect, on_close: Rc<dyn Fn()>) -> Band {
        let root = TopDownView::new(mtm, frame);
        root.setWantsLayer(true);
        let label = NSTextField::labelWithString(&NSString::new(), mtm);
        root.addSubview(&label);
        let only_icon = ButtonContent {
            icon: Some(Icon::Close),
            ..ButtonContent::default()
        };
        let close = PebbleButton::new(mtm, ButtonKind::Tab, only_icon);
        close.set_action(move || on_close());
        root.addSubview(&close);
        Band {
            root,
            label,
            close,
            name: std::cell::RefCell::new(String::new()),
        }
    }

    /// The name written on the sky (the creature's).
    pub fn set_name(&self, name: &str) {
        self.name.replace(name.to_string());
    }

    /// What VoiceOver and the tooltip say of the close pebble.
    pub fn set_close_hint(&self, hint: &str) {
        self.close.set_spoken(Some(hint));
        self.close.setToolTip(Some(&NSString::from_str(hint)));
    }

    /// The name on the left, the close pebble on the right, both in the
    /// band's middle.
    pub fn layout(&self) {
        let width = self.root.frame().size.width;
        let close_width = self.close.fitting_width().max(space::MIN_HIT + 4.0);
        let close_height = ButtonKind::Tab.view_height();
        let top = ((BAND - close_height) / 2.0).round();
        self.close
            .setFrame(rect(width - close_width, top, close_width, close_height));
        let fits = self.label.fittingSize();
        let room = (width - close_width - space::PEBBLE_GAP).max(0.0);
        let label_top = ((BAND - fits.height) / 2.0).round();
        self.label.setFrame(rect(
            0.0,
            label_top,
            fits.width.ceil().min(room),
            fits.height,
        ));
    }

    /// Recolors the name for `palette` on the sky's `phase`.
    pub fn paint(&self, palette: &Palette, phase: SkyPhase) {
        let ink = palette.on_sky(phase).ns();
        let name = self.name.borrow();
        self.label
            .setAttributedStringValue(&Role::Label.style().attributed(&name, &ink));
        drop(name);
        self.layout();
    }

    /// Nothing in the band moves by itself yet; kept so the window can
    /// follow Reduce Motion the same way for every part.
    pub fn animate(&self) {}

    pub fn view(&self) -> &NSView {
        &self.root
    }
}
