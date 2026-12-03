//! The copies kept, as a pile ([`Block::Clips`]): the last one on a quiet
//! `paper2` pebble, its heading, its first lines large, "Copy again" and
//! when it was copied; under it the others, a line each led by an arrow
//! (a link) or a pilcrow (a text), "Copy" showing at its end under the
//! pointer, a press copying it; at the bottom how many are kept and
//! "Clear the history". The lines come in one after the other as the
//! sheet opens (not with Reduce Motion).

use std::cell::Cell;
use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSView};
use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{
    CABasicAnimation, CACurrentMediaTime, CAMediaTiming, CAMediaTimingFunction,
    kCAFillModeBackwards, kCAMediaTimingFunctionEaseOut,
};

use super::painted::{Painted, TextLink, from_top};
use super::panel::{button, dress};
use super::switch::{CardSwitch, Kind};
use crate::module::{Clip, Clips, ControlKey};
use crate::ui::design::elevation::Elevation;
use crate::ui::design::motion;
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{ButtonKind, Paragraph, Pebble, PebbleButton};

/// Inside the last copy's pebble.
const PAD_X: f64 = space::M;
const PAD_Y: f64 = space::M;
/// Between its heading and its text, its text and its button.
const LABEL_GAP: f64 = space::XS;
const TEXT_GAP: f64 = space::S;
/// The most lines of the last copy.
const LAST_LINES: f64 = 2.0;
/// A line of the others, and between two.
const LINE: f64 = 34.0;
const LINE_GAP: f64 = 2.0;
/// Between the last copy and the others, and the others and the bottom.
const GAP: f64 = space::S;
const FOOT_GAP: f64 = space::M;
/// The glyph leading a line.
const GLYPH: f64 = 22.0;
/// How long after one line the next comes in, and how long it takes.
const STAGGER: f64 = 0.04;
const COME_IN: f64 = 0.28;

/// One of the others.
struct Line {
    pebble: Retained<Pebble>,
    glyph: Retained<Paragraph>,
    text: Retained<Paragraph>,
    copy: Retained<Paragraph>,
    switch: Retained<CardSwitch>,
}

pub struct ClipsView {
    pub root: Retained<Painted>,
    note: Retained<Paragraph>,
    last: Retained<Pebble>,
    label: Retained<Paragraph>,
    text: Retained<Paragraph>,
    again: Retained<PebbleButton>,
    when: Retained<Paragraph>,
    lines: Vec<Line>,
    kept: Retained<Paragraph>,
    clear: TextLink,
    /// The lines have come in once: an update never plays it again.
    entered: Cell<bool>,
}

impl ClipsView {
    pub fn new(mtm: MainThreadMarker, clips: &Clips) -> ClipsView {
        let root = Painted::new(mtm);
        let note = Paragraph::new(mtm, "", Role::Small.style(), Token::Ink2, true);
        let last = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
            PebbleSize::L,
            Variant::B,
            Token::Paper2,
            Elevation::Flat,
        );
        let label = Paragraph::new(
            mtm,
            &clips.label,
            Role::Label.style().uppercase(),
            Token::Ink2,
            false,
        );
        let text = Paragraph::new(
            mtm,
            "",
            Role::Body.style().size(15.0, 21.0),
            Token::Ink,
            true,
        );
        let again = button(mtm, ButtonKind::Primary, &clips.again);
        let when = Paragraph::new(mtm, "", Role::Figure.style(), Token::Ink2, false);
        for view in [&label, &text, &when] {
            last.addSubview(view);
        }
        last.addSubview(&again);
        root.addSubview(&note);
        root.addSubview(&last);
        let lines = clips
            .others
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let pebble = Pebble::new(
                    mtm,
                    NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
                    PebbleSize::M,
                    Variant::nth(i),
                    Token::Paper,
                    Elevation::Flat,
                );
                let glyph = Paragraph::new(mtm, "", Role::Body.style(), Token::Ink2, false);
                glyph.setAccessibilityElement(false);
                let text = Paragraph::new(mtm, "", Role::Body.style(), Token::Ink, false);
                text.setAccessibilityElement(false);
                let copy =
                    Paragraph::new(mtm, &clips.copy, Role::Small.style(), Token::Accent, false);
                copy.setAccessibilityElement(false);
                copy.setHidden(true);
                let switch = CardSwitch::new(mtm, Kind::Button);
                pebble.addSubview(&glyph);
                pebble.addSubview(&text);
                pebble.addSubview(&copy);
                pebble.addSubview(&switch);
                root.addSubview(&pebble);
                Line {
                    pebble,
                    glyph,
                    text,
                    copy,
                    switch,
                }
            })
            .collect();
        let kept = Paragraph::new(mtm, "", Role::Figure.style(), Token::Ink2, false);
        let clear = TextLink::new(mtm, &clips.clear.title, Role::Body.style(), Token::Ink);
        root.addSubview(&kept);
        for view in clear.views() {
            root.addSubview(&view);
        }
        let view = ClipsView {
            root,
            note,
            last,
            label,
            text,
            again,
            when,
            lines,
            kept,
            clear,
            entered: Cell::new(false),
        };
        let none: Rc<dyn Fn(ControlKey)> = Rc::new(|_| {});
        view.update(clips, &none);
        view
    }

    pub fn views(&self) -> Vec<Retained<NSView>> {
        vec![Retained::into_super(self.root.clone())]
    }

    /// What it shows now; a press sends its key through `press`.
    pub fn update(&self, clips: &Clips, press: &Rc<dyn Fn(ControlKey)>) {
        self.note.set_text(clips.note.as_deref().unwrap_or(""));
        self.note.setHidden(clips.note.is_none());
        self.label.set_text(&clips.label);
        self.text.set_text(&clips.last.text);
        self.text
            .setAccessibilityLabel(Some(&NSString::from_str(&clips.last.spoken)));
        dress(&self.again, &clips.again);
        let (key, enabled, sent) = (clips.again.key, clips.again.enabled, Rc::clone(press));
        self.again.set_action(move || {
            if enabled {
                sent(key);
            }
        });
        self.when.set_text(&clips.when);
        self.when.setHidden(clips.when.is_empty());
        for (line, clip) in self.lines.iter().zip(&clips.others) {
            self.dress_line(line, clip, &clips.copy, press);
        }
        self.kept.set_text(&clips.kept);
        self.clear.set_words(&clips.clear.title);
        let (key, sent) = (clips.clear.key, Rc::clone(press));
        self.clear.set_action(Rc::new(move || sent(key)));
    }

    fn dress_line(&self, line: &Line, clip: &Clip, copy: &str, press: &Rc<dyn Fn(ControlKey)>) {
        line.glyph
            .set_text(if clip.link { "\u{2197}" } else { "\u{b6}" });
        line.text.set_text(&clip.text);
        line.copy.set_text(copy);
        line.switch
            .set_spoken(&format!("{copy}: {}", clip.spoken), false);
        let (pebble, text, label) = (line.pebble.clone(), line.text.clone(), line.copy.clone());
        let (key, sent) = (clip.key, Rc::clone(press));
        line.switch.set_handlers(
            move |flags| {
                // Under the pointer or the keyboard: lifted a little, in
                // accent, "Copy" at its end.
                let lit = flags.hovered || flags.focused;
                pebble.set_fill(if lit { Token::Paper2 } else { Token::Paper });
                text.set_color(if lit { Token::Accent } else { Token::Ink });
                label.setHidden(!lit);
            },
            move |_| sent(key),
        );
    }

    /// Lays it out at `y` (top down), `width` wide; returns its height.
    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let height = self.height(width);
        self.root
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        let mut top = 0.0;
        if !self.note.isHidden() {
            let h = self.note.fit(width);
            self.note
                .setFrameOrigin(from_top(height, 0.0, top, NSSize::new(0.0, h)).origin);
            top += h + GAP;
        }
        // The last copy.
        let inner = (width - 2.0 * PAD_X).max(0.0);
        let last_h = self.last_height(width);
        self.last
            .setFrame(from_top(height, 0.0, top, NSSize::new(width, last_h)));
        let label_h = self.label.fit(inner);
        self.label
            .setFrameOrigin(from_top(last_h, PAD_X, PAD_Y, NSSize::new(0.0, label_h)).origin);
        let text_h = self.text_height(inner);
        self.text.fit(inner);
        self.text.setFrame(from_top(
            last_h,
            PAD_X,
            PAD_Y + label_h + LABEL_GAP,
            NSSize::new(inner, text_h),
        ));
        let button_h = ButtonKind::Primary.view_height();
        let button_w = self.again.fitting_width();
        let button_top = PAD_Y + label_h + LABEL_GAP + text_h + TEXT_GAP;
        self.again.setFrame(from_top(
            last_h,
            PAD_X,
            button_top,
            NSSize::new(button_w, button_h),
        ));
        let when_h = self.when.fit(inner);
        self.when.setFrameOrigin(
            from_top(
                last_h,
                PAD_X + button_w + space::M,
                button_top + (button_h - when_h) / 2.0,
                NSSize::new(0.0, when_h),
            )
            .origin,
        );
        top += last_h + GAP;
        // The others.
        for line in &self.lines {
            line.pebble
                .setFrame(from_top(height, 0.0, top, NSSize::new(width, LINE)));
            let glyph_h = line.glyph.fit(GLYPH);
            line.glyph
                .setFrameOrigin(NSPoint::new(space::S, ((LINE - glyph_h) / 2.0).round()));
            let copy_w = line.copy.natural_width().ceil();
            let copy_h = line.copy.fit(copy_w + 1.0);
            line.copy.setFrameOrigin(NSPoint::new(
                width - space::S - copy_w,
                ((LINE - copy_h) / 2.0).round(),
            ));
            let text_x = space::S + GLYPH + space::XS;
            let text_w = (width - text_x - space::S - copy_w - space::S).max(0.0);
            let text_h = line.text.fit(text_w);
            line.text.setFrame(NSRect::new(
                NSPoint::new(text_x, ((LINE - text_h) / 2.0).round()),
                NSSize::new(text_w, text_h),
            ));
            line.switch.setFrame(NSRect::new(
                NSPoint::new(0.0, 0.0),
                NSSize::new(width, LINE),
            ));
            top += LINE + LINE_GAP;
        }
        top += FOOT_GAP - LINE_GAP;
        // How many are kept, and "Clear the history" at the end.
        let kept_h = self.kept.fit(width);
        let link_h = self.clear.text.fit(self.clear.width() + 1.0);
        let foot_h = kept_h.max(link_h);
        self.kept.setFrameOrigin(
            from_top(
                height,
                0.0,
                top + (foot_h - kept_h) / 2.0,
                NSSize::new(0.0, kept_h),
            )
            .origin,
        );
        let link_w = self.clear.width();
        self.clear.place(NSPoint::new(
            (width - link_w).round(),
            (height - top - (foot_h - link_h) / 2.0).round(),
        ));
        self.come_in();
        height
    }

    /// The last copy's text, two lines at most.
    fn text_height(&self, inner: f64) -> f64 {
        let line = Role::Body.style().size(15.0, 21.0).line_height;
        self.text.fit(inner).min(LAST_LINES * line)
    }

    fn last_height(&self, width: f64) -> f64 {
        let inner = (width - 2.0 * PAD_X).max(0.0);
        let label_h = self.label.fit(inner);
        (PAD_Y
            + label_h
            + LABEL_GAP
            + self.text_height(inner)
            + TEXT_GAP
            + ButtonKind::Primary.view_height()
            + PAD_Y)
            .ceil()
    }

    fn height(&self, width: f64) -> f64 {
        let note = if self.note.isHidden() {
            0.0
        } else {
            self.note.fit(width) + GAP
        };
        let count = self.lines.len() as f64;
        let lines = count * LINE + (count - 1.0).max(0.0) * LINE_GAP;
        let foot = self
            .kept
            .fit(width)
            .max(self.clear.text.fit(self.clear.width() + 1.0));
        (note + self.last_height(width) + GAP + lines + FOOT_GAP + foot + 3.0).ceil()
    }

    /// The lines come in, one after the other, once.
    fn come_in(&self) {
        if self.entered.replace(true) || motion::reduced() {
            return;
        }
        let now = CACurrentMediaTime();
        for (i, line) in self.lines.iter().enumerate() {
            let Some(layer) = line.pebble.layer() else {
                continue;
            };
            let fade = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
            // SAFETY: the values are numbers, the property a layer's scalar.
            unsafe {
                fade.setFromValue(Some(&NSNumber::new_f64(0.0)));
                fade.setToValue(Some(&NSNumber::new_f64(1.0)));
            }
            fade.setDuration(COME_IN);
            fade.setBeginTime(now + 0.12 + i as f64 * STAGGER);
            // SAFETY: Core Animation's constants are immutable statics.
            unsafe {
                fade.setFillMode(kCAFillModeBackwards);
                fade.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(
                    kCAMediaTimingFunctionEaseOut,
                )));
            }
            layer.addAnimation_forKey(&fade, Some(&NSString::from_str("come-in")));
        }
    }
}
