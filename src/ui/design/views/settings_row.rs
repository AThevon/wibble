//! A row of the settings (docs/design.md): its title (body
//! strong), one line saying what it does (small, `ink2`, wrapping when the
//! row is narrow), and its control at the end (a [`Toggle`](super::Toggle),
//! a [`Choice`](super::Choice), a button). No fill of its own: rows sit on
//! a card, stacked. VoiceOver reads the control with the title as its
//! label and the explanation as its help.

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSAccessibilityGroupRole, NSTextField, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use crate::ui::design::palette::{self, Token};
use crate::ui::design::space;
use crate::ui::design::typography::Role;

/// Above and below the row's text, and between the text and the control.
const PADDING: f64 = space::S + space::XXS;
const GAP: f64 = space::L;
/// Between the title and its explanation.
const LINE_GAP: f64 = space::XXS;

pub struct SettingsRowIvars {
    title: RefCell<String>,
    explanation: RefCell<String>,
    title_field: Retained<NSTextField>,
    explanation_field: Retained<NSTextField>,
    control: RefCell<Option<Retained<NSView>>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleSettingsRow"]
    #[ivars = SettingsRowIvars]
    pub struct SettingsRow;

    impl SettingsRow {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }
    }
);

impl SettingsRow {
    /// A row titled `title`, explained by `explanation`, with `control` at
    /// its end; lay it out with [`fit`](Self::fit).
    pub fn new(
        mtm: MainThreadMarker,
        title: &str,
        explanation: &str,
        control: Option<&NSView>,
    ) -> Retained<Self> {
        let title_field = NSTextField::wrappingLabelWithString(&NSString::from_str(""), mtm);
        title_field.setSelectable(false);
        let explanation_field = NSTextField::wrappingLabelWithString(&NSString::from_str(""), mtm);
        explanation_field.setSelectable(false);
        let this = Self::alloc(mtm).set_ivars(SettingsRowIvars {
            title: RefCell::new(title.to_string()),
            explanation: RefCell::new(explanation.to_string()),
            title_field,
            explanation_field,
            control: RefCell::new(None),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let row: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        row.addSubview(&row.ivars().title_field);
        row.addSubview(&row.ivars().explanation_field);
        // The texts are read through the control; the row only groups them.
        row.ivars().title_field.setAccessibilityElement(false);
        row.ivars().explanation_field.setAccessibilityElement(false);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        row.setAccessibilityRole(Some(unsafe { NSAccessibilityGroupRole }));
        row.set_control(control);
        palette::watch(&*row, Self::restyle);
        row.restyle();
        row
    }

    /// Another control at its end, or none.
    pub fn set_control(&self, control: Option<&NSView>) {
        let ivars = self.ivars();
        if let Some(old) = ivars.control.take() {
            old.removeFromSuperview();
        }
        if let Some(control) = control {
            self.addSubview(control);
            control.setAccessibilityLabel(Some(&NSString::from_str(&ivars.title.borrow())));
            control.setAccessibilityHelp(Some(&NSString::from_str(&ivars.explanation.borrow())));
            ivars.control.replace(Some(control.retain()));
        }
        self.setAccessibilityLabel(Some(&NSString::from_str(&ivars.title.borrow())));
    }

    /// Another title (a link's row saying where it goes).
    pub fn set_title(&self, title: &str) {
        if *self.ivars().title.borrow() == title {
            return;
        }
        self.ivars().title.replace(title.to_string());
        let label = NSString::from_str(title);
        if let Some(control) = self.ivars().control.borrow().as_ref() {
            control.setAccessibilityLabel(Some(&label));
        }
        self.setAccessibilityLabel(Some(&label));
        self.restyle();
        self.fit(self.frame().size.width);
    }

    pub fn set_explanation(&self, explanation: &str) {
        self.ivars().explanation.replace(explanation.to_string());
        if let Some(control) = self.ivars().control.borrow().as_ref() {
            control.setAccessibilityHelp(Some(&NSString::from_str(explanation)));
        }
        self.restyle();
        self.fit(self.frame().size.width);
    }

    /// Lays the row out `width` wide; returns its height, which it takes.
    pub fn fit(&self, width: f64) -> f64 {
        let ivars = self.ivars();
        let control = ivars
            .control
            .borrow()
            .as_ref()
            .map_or(NSSize::new(0.0, 0.0), |control| control.frame().size);
        let gap = if control.width > 0.0 { GAP } else { 0.0 };
        let text_width = (width - control.width - gap).max(0.0);
        // A long title wraps too (French runs long on a small screen).
        let title = wrapped(&ivars.title_field, text_width);
        let explanation = if ivars.explanation.borrow().is_empty() {
            NSSize::new(0.0, 0.0)
        } else {
            wrapped(&ivars.explanation_field, text_width)
        };
        let lines = title.height
            + if explanation.height > 0.0 {
                LINE_GAP + explanation.height
            } else {
                0.0
            };
        let height = (lines.max(control.height) + 2.0 * PADDING).ceil();
        let top = ((height - lines) / 2.0).round();
        ivars.title_field.setFrame(NSRect::new(
            NSPoint::new(0.0, top),
            NSSize::new(title.width.min(text_width), title.height),
        ));
        ivars.explanation_field.setFrame(NSRect::new(
            NSPoint::new(0.0, top + title.height + LINE_GAP),
            NSSize::new(text_width, explanation.height),
        ));
        if let Some(view) = ivars.control.borrow().as_ref() {
            view.setFrameOrigin(NSPoint::new(
                width - control.width,
                ((height - control.height) / 2.0).round(),
            ));
        }
        self.setFrameSize(NSSize::new(width, height));
        height
    }

    fn restyle(&self) {
        let ivars = self.ivars();
        let palette = palette::for_view(self);
        ivars.title_field.setAttributedStringValue(
            &Role::BodyStrong
                .style()
                .attributed(&ivars.title.borrow(), &palette.ns(Token::Ink)),
        );
        ivars.explanation_field.setAttributedStringValue(
            &Role::Small
                .style()
                .attributed(&ivars.explanation.borrow(), &palette.ns(Token::Ink2)),
        );
    }
}

/// The size of `field`'s text wrapped within `width`.
fn wrapped(field: &NSTextField, width: f64) -> NSSize {
    field.setPreferredMaxLayoutWidth(width);
    let mut size = field.fittingSize();
    // A text just over the width can come back on one line, wider than
    // asked: its cell wraps it within the width, on one more line that the
    // row must hold (else the next row covers it).
    if size.width > width
        && let Some(cell) = field.cell()
    {
        let bounds = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, 1.0e6));
        size = cell.cellSizeForBounds(bounds);
    }
    NSSize::new(size.width.min(width), size.height.ceil())
}
