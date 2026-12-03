//! The note as a sticky note ([`Block::Note`]): the sheet itself turns
//! into the note (the habitat's `loop` paper, small corners, a folded
//! corner), its small heading on top, the text written large in `loopink`
//! straight on the paper, and at the bottom a ring filling with the
//! characters used, their count, and "Clear". It lands a little turned
//! ([`TILT`]), as a note stuck on in passing.
//!
//! The text saves as the panel's editor does (`Value::Text`, Cmd and
//! Return, Esc, or leaving it); "Clear" empties it and saves.

use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSView};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGPath;
use objc2_foundation::{NSPoint, NSRect, NSSize};
use objc2_quartz_core::{
    CABasicAnimation, CAMediaTiming, CAMediaTimingFunction, CAShapeLayer, kCALineCapRound,
    kCAMediaTimingFunctionEaseOut,
};

use super::painted::{Painted, TextLink, from_top};
use crate::module::StickyNote;
use crate::ui::design::motion;
use crate::ui::design::palette::Token;
use crate::ui::design::space;
use crate::ui::design::typography::{Role, TextStyle};
use crate::ui::design::views::Paragraph;
use crate::ui::settings_page::text_box::{Bare, TextBox};

/// How far the note is turned once it has landed, in degrees (a little,
/// to the left).
pub const TILT: f64 = -1.2;
/// Inside the note, on every side.
const PAD: f64 = 20.0;
/// Between the heading and the text, and the text and the bottom line.
const HEAD_GAP: f64 = space::S;
/// The ring of characters, and its stroke.
const RING: f64 = 20.0;
const RING_LINE: f64 = 3.0;
/// The bottom line's height.
const FOOT: f64 = 24.0;
/// The folded corner's side.
const FOLD: f64 = 22.0;
/// The note's corners.
pub const CORNER: f64 = 6.0;

/// The text's style: large, as written with a marker.
fn written() -> TextStyle {
    Role::Display.style().size(21.0, 27.0).weight(600.0)
}

pub struct NoteView {
    /// Holds everything, y-up, filling the sheet.
    pub root: Retained<Painted>,
    label: Retained<Paragraph>,
    pub field: Retained<TextBox>,
    ring: Retained<CAShapeLayer>,
    track: Retained<CAShapeLayer>,
    fold: Retained<CAShapeLayer>,
    count: Retained<Paragraph>,
    clear: TextLink,
    max: std::cell::Cell<usize>,
}

impl NoteView {
    pub fn new(mtm: MainThreadMarker, note: &StickyNote) -> Rc<NoteView> {
        let root = Painted::new(mtm);
        let label = Paragraph::new(
            mtm,
            &note.label,
            Role::Label.style().uppercase(),
            Token::LoopInk,
            false,
        );
        label.setAccessibilityElement(false);
        let field = TextBox::tall(mtm, 200.0, &note.label, &note.hint, &note.value, 6);
        field.set_note_keys();
        field.set_max_chars(note.max);
        field.set_bare(Bare {
            style: written(),
            ink: Token::LoopInk,
            hint: Token::LoopInk,
        });
        let count = Paragraph::new(mtm, "", Role::Figure.style(), Token::LoopInk, false);
        count.setAccessibilityElement(false);
        let clear = TextLink::new(mtm, &note.clear, Role::BodyStrong.style(), Token::LoopInk);
        let ring = CAShapeLayer::new();
        let track = CAShapeLayer::new();
        let fold = CAShapeLayer::new();
        let layer = root.layer_of();
        layer.addSublayer(&fold);
        layer.addSublayer(&track);
        layer.addSublayer(&ring);
        root.addSubview(&label);
        root.addSubview(&field);
        root.addSubview(&count);
        for view in clear.views() {
            root.addSubview(&view);
        }
        {
            let (ring, track, fold) = (ring.clone(), track.clone(), fold.clone());
            root.set_paint(move |palette| {
                let ink = palette.rgb(Token::LoopInk);
                ring.setStrokeColor(Some(&ink.cg_alpha(0.85)));
                track.setStrokeColor(Some(&ink.cg_alpha(0.22)));
                fold.setFillColor(Some(&ink.cg_alpha(0.16)));
            });
        }
        for shape in [&ring, &track] {
            shape.setFillColor(None);
            shape.setLineWidth(RING_LINE);
        }
        // SAFETY: Core Animation's line cap constants are immutable statics.
        ring.setLineCap(unsafe { kCALineCapRound });
        let view = Rc::new(NoteView {
            root,
            label,
            field,
            ring,
            track,
            fold,
            count,
            clear,
            max: std::cell::Cell::new(note.max.max(1)),
        });
        view.update(note);
        follow_typing(&view);
        let weak = Rc::downgrade(&view);
        view.clear.set_action(Rc::new(move || {
            if let Some(view) = weak.upgrade() {
                view.field.write_and_save("");
                view.field.focus();
                view.show_count(true);
            }
        }));
        view
    }

    /// The views to add to the panel's document.
    pub fn views(&self) -> Vec<Retained<NSView>> {
        vec![Retained::into_super(self.root.clone())]
    }

    /// What it says now: the text unless the user is typing in it.
    pub fn update(&self, note: &StickyNote) {
        self.label.set_text(&note.label);
        self.field.set_value(&note.value);
        self.field.set_placeholder(&note.hint);
        self.field.set_max_chars(note.max);
        self.max.set(note.max.max(1));
        self.clear.set_words(&note.clear);
        self.show_count(false);
    }

    /// The count and the ring, from the text in the box; `animated` eases
    /// the ring there.
    pub fn show_count(&self, animated: bool) {
        let used = self.field.text().chars().count();
        let max = self.max.get();
        self.count.set_text(&format!("{used} / {max}"));
        let fill = (used as f64 / max as f64).clamp(0.0, 1.0);
        let was = self.ring.strokeEnd();
        crate::ui::design::views::skin::quietly(|| self.ring.setStrokeEnd(fill));
        if animated && !motion::reduced() && (was - fill).abs() > 0.001 {
            let ease = CABasicAnimation::animationWithKeyPath(Some(
                &objc2_foundation::NSString::from_str("strokeEnd"),
            ));
            // SAFETY: the values are numbers, the property a layer's scalar.
            unsafe {
                ease.setFromValue(Some(&objc2_foundation::NSNumber::new_f64(was)));
                ease.setToValue(Some(&objc2_foundation::NSNumber::new_f64(fill)));
            }
            ease.setDuration(0.25);
            // SAFETY: Core Animation's timing function names are immutable statics.
            ease.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(unsafe {
                kCAMediaTimingFunctionEaseOut
            })));
            self.ring.addAnimation_forKey(&ease, None);
        }
    }

    /// Fills `size` (the whole sheet); returns its height.
    pub fn place(&self, size: NSSize) -> f64 {
        let (w, h) = (size.width, size.height);
        self.root
            .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
        let inner = (w - 2.0 * PAD).max(0.0);
        let label_h = self.label.fit(inner);
        self.label
            .setFrameOrigin(from_top(h, PAD, PAD, NSSize::new(0.0, label_h)).origin);
        // The text from under the heading down to the bottom line.
        let text_top = PAD + label_h + HEAD_GAP;
        let text_h = (h - text_top - PAD - FOOT - HEAD_GAP).max(0.0);
        self.field
            .setFrame(from_top(h, PAD, text_top, NSSize::new(inner, text_h)));
        // The bottom line: the ring and the count, "Clear" at the end.
        let foot_mid = PAD + FOOT / 2.0;
        let ring_rect = CGRect::new(
            CGPoint::new(
                PAD + RING_LINE / 2.0,
                foot_mid - RING / 2.0 + RING_LINE / 2.0,
            ),
            CGSize::new(RING - RING_LINE, RING - RING_LINE),
        );
        let center = CGPoint::new(
            ring_rect.origin.x + ring_rect.size.width / 2.0,
            ring_rect.origin.y + ring_rect.size.height / 2.0,
        );
        let radius = ring_rect.size.width / 2.0;
        // From the top, clockwise.
        let path = objc2_core_graphics::CGMutablePath::new();
        // SAFETY: a fresh path, drawn on once.
        unsafe {
            objc2_core_graphics::CGMutablePath::add_arc(
                Some(&path),
                std::ptr::null(),
                center.x,
                center.y,
                radius,
                std::f64::consts::FRAC_PI_2,
                std::f64::consts::FRAC_PI_2 - std::f64::consts::TAU,
                true,
            );
        }
        let path: &CGPath = &path;
        crate::ui::design::views::skin::quietly(|| {
            self.ring.setPath(Some(path));
            self.track.setPath(Some(path));
        });
        let count_h = self.count.fit(inner);
        self.count.setFrameOrigin(NSPoint::new(
            PAD + RING + space::S,
            (foot_mid - count_h / 2.0).round(),
        ));
        let link_w = self.clear.width();
        let link_h = self.clear.text.fit(link_w + 1.0);
        self.clear.place(NSPoint::new(
            (w - PAD - link_w).round(),
            (foot_mid + link_h / 2.0).round(),
        ));
        // The folded corner, top right.
        let fold = objc2_core_graphics::CGMutablePath::new();
        // SAFETY: a fresh path, drawn on once.
        unsafe {
            objc2_core_graphics::CGMutablePath::move_to_point(
                Some(&fold),
                std::ptr::null(),
                w - FOLD,
                h,
            );
            objc2_core_graphics::CGMutablePath::add_line_to_point(
                Some(&fold),
                std::ptr::null(),
                w,
                h - FOLD,
            );
            objc2_core_graphics::CGMutablePath::add_line_to_point(
                Some(&fold),
                std::ptr::null(),
                w - FOLD,
                h - FOLD,
            );
            objc2_core_graphics::CGMutablePath::close_subpath(Some(&fold));
        }
        let fold: &CGPath = &fold;
        crate::ui::design::views::skin::quietly(|| self.fold.setPath(Some(fold)));
        h
    }

    /// The caret in the note.
    pub fn focus(&self) {
        self.field.focus();
    }

    /// `save` hears the text each time the user is done with a change.
    pub fn set_save(&self, save: impl Fn(String) + 'static) {
        self.field.set_save(save);
    }
}

/// Keeps the ring in step with what is typed.
fn follow_typing(view: &Rc<NoteView>) {
    let weak = Rc::downgrade(view);
    view.field.set_edited(move || {
        if let Some(view) = weak.upgrade() {
            view.show_count(false);
        }
    });
}
