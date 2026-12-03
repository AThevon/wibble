//! One of a few, as pebbles side by side (docs/design.md): a segmented
//! choice in the settings ("Small, Medium, Large") or a page's sub-tabs
//! ("Today, This week"). Each option is a small pebble in its surface's
//! quiet fill; the accent pebble slides under the chosen one on
//! spring.select, as the nav's does. Tab reaches each option, the arrows
//! move the choice, Space or Return picks the one focused. VoiceOver reads
//! a radio group (segmented) or a tab group (tabs).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityRadioButtonRole, NSAccessibilityRadioGroupRole,
    NSAccessibilityTabGroupRole, NSEvent, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::button::{ButtonContent, ButtonKind, PebbleButton};
use super::pebble_view::Pebble;
use super::skin::{State, Surface};
use crate::ui::design::elevation::Elevation;
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::spring::{self, Spring};

/// Between two options.
const GAP: f64 = space::S;
/// macOS's key codes for the left and right arrows.
const LEFT_ARROW: u16 = 123;
const RIGHT_ARROW: u16 = 124;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChoiceKind {
    /// A value among a few, in the settings: a radio group.
    Segmented,
    /// A page's sub-pages: a tab group, with counts.
    Tabs,
}

/// An option: its label, and the count after it (tabs).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChoiceOption {
    pub label: String,
    pub count: Option<u32>,
}

impl ChoiceOption {
    pub fn new(label: impl Into<String>) -> ChoiceOption {
        ChoiceOption {
            label: label.into(),
            count: None,
        }
    }

    /// A hot counter after the label, shown above 0.
    pub fn count(mut self, count: u32) -> ChoiceOption {
        self.count = (count > 0).then_some(count);
        self
    }
}

type Picked = dyn Fn(usize);

pub struct ChoiceIvars {
    kind: Cell<ChoiceKind>,
    selected: Cell<usize>,
    options: RefCell<Vec<Retained<PebbleButton>>>,
    slider: RefCell<Option<Retained<Pebble>>>,
    action: RefCell<Option<Rc<Picked>>>,
    /// A click on the option already chosen tells the action again.
    repeats: Cell<bool>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleChoice"]
    #[ivars = ChoiceIvars]
    pub struct Choice;

    impl Choice {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        // An option focused passes the arrows up to here.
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
            let count = self.ivars().options.borrow().len();
            let at = self.ivars().selected.get() as isize + step;
            if at >= 0 && (at as usize) < count {
                self.pick(at as usize);
                let option = self.ivars().options.borrow()[at as usize].clone();
                if let Some(window) = self.window() {
                    window.makeFirstResponder(Some(&option));
                }
            }
        }
    }
);

/// Where an option's pebble is drawn in its frame: the view is the hit
/// target's height, the pebble sits in its middle.
fn drawn(frame: NSRect) -> NSRect {
    let height = ButtonKind::Tab.height();
    NSRect::new(
        NSPoint::new(
            frame.origin.x,
            frame.origin.y + ((frame.size.height - height) / 2.0).round(),
        ),
        NSSize::new(frame.size.width, height),
    )
}

impl Choice {
    /// A choice among `options` labelled `label` for VoiceOver (its
    /// setting's title, or "Sections"), `selected` chosen; sized to fit.
    pub fn new(
        mtm: MainThreadMarker,
        kind: ChoiceKind,
        label: &str,
        options: &[ChoiceOption],
        selected: usize,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ChoiceIvars {
            kind: Cell::new(kind),
            selected: Cell::new(selected.min(options.len().saturating_sub(1))),
            options: RefCell::new(Vec::new()),
            slider: RefCell::new(None),
            action: RefCell::new(None),
            repeats: Cell::new(false),
        });
        let height = ButtonKind::Tab.view_height();
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, height));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let choice: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        let slider = Pebble::new(
            mtm,
            frame,
            PebbleSize::S,
            Variant::A,
            Token::Chosen,
            Elevation::Raised,
        );
        slider.set_cast(Token::ChosenCast);
        choice.addSubview(&slider);
        choice.ivars().slider.replace(Some(slider));
        let buttons = options
            .iter()
            .enumerate()
            .map(|(index, option)| {
                let button = PebbleButton::new(
                    mtm,
                    ButtonKind::Tab,
                    ButtonContent {
                        label: option.label.clone(),
                        icon: None,
                        count: option.count,
                    },
                );
                button.set_index(index);
                button.set_slid(true);
                if kind == ChoiceKind::Segmented {
                    // SAFETY: AppKit's accessibility role constants are immutable statics.
                    button.setAccessibilityRole(Some(unsafe { NSAccessibilityRadioButtonRole }));
                }
                let weak = objc2::rc::Weak::from_retained(&choice);
                button.set_action(move || {
                    if let Some(choice) = weak.load() {
                        choice.click(index);
                    }
                });
                choice.addSubview(&button);
                button
            })
            .collect();
        choice.ivars().options.replace(buttons);
        choice.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        choice.setAccessibilityRole(Some(unsafe {
            match kind {
                ChoiceKind::Segmented => NSAccessibilityRadioGroupRole,
                ChoiceKind::Tabs => NSAccessibilityTabGroupRole,
            }
        }));
        choice.setAccessibilityLabel(Some(&NSString::from_str(label)));
        choice.layout_options();
        choice.select(choice.ivars().selected.get(), false);
        choice
    }

    /// Runs `action` with the option the user picks (a click, an arrow,
    /// VoiceOver), once it is chosen.
    pub fn set_action(&self, action: impl Fn(usize) + 'static) {
        self.ivars().action.replace(Some(Rc::new(action)));
    }

    /// A click on the option already chosen tells the action again: a
    /// setting that is also changed elsewhere (the window's size, after a
    /// resize by hand) is set back to it.
    pub fn set_repeats(&self, repeats: bool) {
        self.ivars().repeats.set(repeats);
    }

    pub fn selected(&self) -> usize {
        self.ivars().selected.get()
    }

    /// Segments or tabs, as it was made.
    pub fn kind(&self) -> ChoiceKind {
        self.ivars().kind.get()
    }

    /// Chooses option `index` without telling the action; the accent
    /// slides there on its spring when `animated`.
    pub fn select(&self, index: usize, animated: bool) {
        let options = self.ivars().options.borrow();
        let Some(target) = options.get(index) else {
            return;
        };
        let previous = self.ivars().selected.replace(index);
        for (at, option) in options.iter().enumerate() {
            option.set_selected(at == index);
        }
        let Some(slider) = self.ivars().slider.borrow().clone() else {
            return;
        };
        let from = slider.frame();
        let to = drawn(target.frame());
        slider.setFrame(to);
        slider.set_variant(Variant::nth(index));
        let Some(layer) = slider.layer() else {
            return;
        };
        if animated && previous != index && to.size.width > 0.0 {
            spring::set(
                &layer,
                "transform.translation.x",
                from.origin.x - to.origin.x,
            );
            spring::set(&layer, "transform.scale.x", from.size.width / to.size.width);
            spring::animate(&layer, "transform.translation.x", 0.0, Spring::SELECT);
            spring::animate(&layer, "transform.scale.x", 1.0, Spring::SELECT);
        } else {
            spring::set(&layer, "transform.translation.x", 0.0);
            spring::set(&layer, "transform.scale.x", 1.0);
        }
    }

    /// New counts on the options (tabs), in order; `None` or 0 for none.
    pub fn set_counts(&self, counts: &[Option<u32>]) {
        for (option, count) in self.ivars().options.borrow().iter().zip(counts) {
            option.set_count(count.filter(|count| *count > 0));
        }
        self.layout_options();
        self.select(self.ivars().selected.get(), false);
    }

    /// The paper it sits on (see [`Surface`]).
    pub fn set_surface(&self, surface: Surface) {
        for option in self.ivars().options.borrow().iter() {
            option.set_surface(surface);
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        for option in self.ivars().options.borrow().iter() {
            option.set_enabled(enabled);
        }
        if let Some(slider) = self.ivars().slider.borrow().as_ref() {
            slider.setAlphaValue(if enabled { 1.0 } else { 0.5 });
        }
    }

    /// Shows option `index` in `state` at once and keeps it: for snapshots.
    pub fn show(&self, index: usize, state: State) {
        if let Some(option) = self.ivars().options.borrow().get(index) {
            option.show(state);
        }
        if state == State::Disabled {
            self.set_enabled(false);
        }
    }

    /// The width its options take side by side.
    pub fn fitting_width(&self) -> f64 {
        let options = self.ivars().options.borrow();
        let widths: f64 = options.iter().map(|option| option.fitting_width()).sum();
        widths + GAP * options.len().saturating_sub(1) as f64
    }

    /// A click on option `index`: picked, or told again when it repeats.
    fn click(&self, index: usize) {
        if index == self.ivars().selected.get() && self.ivars().repeats.get() {
            let action = self.ivars().action.borrow().clone();
            if let Some(action) = action {
                action(index);
            }
            return;
        }
        self.pick(index);
    }

    fn pick(&self, index: usize) {
        if index == self.ivars().selected.get() {
            return;
        }
        self.select(index, true);
        let action = self.ivars().action.borrow().clone();
        if let Some(action) = action {
            action(index);
        }
    }

    fn layout_options(&self) {
        let height = ButtonKind::Tab.view_height();
        let mut x = 0.0;
        for option in self.ivars().options.borrow().iter() {
            let width = option.fitting_width();
            option.setFrame(NSRect::new(
                NSPoint::new(x, 0.0),
                NSSize::new(width, height),
            ));
            x += width + GAP;
        }
        self.setFrameSize(NSSize::new(self.fitting_width(), height));
    }
}
