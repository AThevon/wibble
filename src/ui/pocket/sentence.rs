//! Rules said as sentences ([`Block::Sentences`]) and a sentence to finish
//! ([`Block::Prompt`]), for the watches' sheet.
//!
//! A sentence runs its words and its pills on lines as wide as its pebble,
//! a pill never cut: a pill is a setting, its value on a small pebble
//! (lit, `chosen`, on the sentence being made), with `-` and `+` beside a
//! number being made. What it reads now goes under it, in the label face;
//! the small cross that takes it away sits at its top right. A sentence
//! set rests on a quiet `paper2` pebble; the one being made has a dashed
//! `chosen` outline instead, nothing under it.
//!
//! The sentence to finish is a dashed outline too: its start, a caret
//! that blinks after it (still with Reduce Motion), and the ways to go on,
//! a pill each, on lines under it.

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAccessibility, NSView};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGPath;
use objc2_foundation::{NSArray, NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CALayer, CAShapeLayer, CATransaction};

use crate::module::{CardAction, Piece, Sentence};
use crate::ui::design::elevation::Elevation;
use crate::ui::design::icons::Icon;
use crate::ui::design::palette::{self, Token};
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{
    ButtonContent, ButtonKind, Paragraph, Pebble, PebbleButton, Surface,
};
use crate::ui::design::{keyframes, motion};
use crate::ui::top_down::TopDownView;

/// Inside a sentence's pebble.
const PAD_X: f64 = space::M;
const PAD_Y: f64 = space::M;
/// Between two words (a text's own margins make the space), around a
/// pill, and between two lines.
const WORD_GAP: f64 = 0.0;
const PILL_GAP: f64 = 4.0;
const LINE_GAP: f64 = 4.0;
/// Between the words and the line under them, and two sentences.
const DETAIL_GAP: f64 = space::XS;
const GAP: f64 = space::S;
/// The dashed outline: its line, its dash, its corners.
const DASH_LINE: f64 = 1.5;
const DASH: [f64; 2] = [5.0, 4.0];
const RADIUS: f64 = 14.0;
/// The caret: its width, and how long a blink takes.
const CARET: f64 = 2.0;
const BLINK: f64 = 1.06;

pub struct DashIvars {
    outline: Retained<CAShapeLayer>,
}

define_class!(
    /// A dashed outline in `chosen`, flipped: what is being made.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleDashView"]
    #[ivars = DashIvars]
    pub struct DashView;

    impl DashView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.restyle();
        }

        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, size: NSSize) {
            // SAFETY: the superclass's own setter, with its own argument.
            let _: () = unsafe { msg_send![super(self), setFrameSize: size] };
            self.trace();
        }
    }
);

impl DashView {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(DashIvars {
            outline: CAShapeLayer::new(),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        let outline = &view.ivars().outline;
        outline.setFillColor(None);
        outline.setLineWidth(DASH_LINE);
        let dash: Vec<Retained<NSNumber>> = DASH.iter().map(|d| NSNumber::new_f64(*d)).collect();
        outline.setLineDashPattern(Some(&NSArray::from_retained_slice(&dash)));
        if let Some(host) = view.layer() {
            host.addSublayer(outline);
        }
        palette::watch(&*view, Self::restyle);
        view.restyle();
        view
    }

    fn restyle(&self) {
        let palette = palette::for_view(self);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.ivars()
            .outline
            .setStrokeColor(Some(&palette.rgb(Token::Chosen).cg_alpha(0.7)));
        CATransaction::commit();
    }

    fn trace(&self) {
        let size = self.frame().size;
        let inset = DASH_LINE / 2.0;
        let rect = CGRect::new(
            CGPoint::new(inset, inset),
            CGSize::new(
                (size.width - DASH_LINE).max(0.0),
                (size.height - DASH_LINE).max(0.0),
            ),
        );
        // SAFETY: a null transform is the identity.
        let path = unsafe { CGPath::with_rounded_rect(rect, RADIUS, RADIUS, std::ptr::null()) };
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.ivars().outline.setPath(Some(&path));
        CATransaction::commit();
    }
}

/// A word, or a pill with its steppers, as laid out on a line.
enum Item {
    Word(Retained<Paragraph>),
    Pill {
        less: Option<Retained<PebbleButton>>,
        pill: Retained<PebbleButton>,
        more: Option<Retained<PebbleButton>>,
    },
}

/// What the items of one sentence (or prompt) are built of: the words of
/// a run each a text of its own, so a line breaks between them.
fn words_of(text: &str) -> Vec<String> {
    let mut words: Vec<String> = text.split(' ').map(str::to_string).collect();
    words.retain(|word| !word.is_empty());
    words
}

fn pill_button(mtm: MainThreadMarker, text: &str, lit: bool) -> Retained<PebbleButton> {
    let button = PebbleButton::new(
        mtm,
        ButtonKind::Tab,
        ButtonContent {
            label: text.to_string(),
            icon: None,
            count: None,
        },
    );
    button.set_surface(Surface::Paper2);
    button.set_selected(lit);
    button.setFrameSize(NSSize::new(
        button.fitting_width(),
        ButtonKind::Tab.view_height(),
    ));
    button
}

fn stepper(mtm: MainThreadMarker, icon: Icon, title: &str) -> Retained<PebbleButton> {
    let button = PebbleButton::icon_only(mtm, icon, title);
    button.set_compact(true);
    button.set_surface(Surface::Paper2);
    button
}

/// Lays `items` out from the top left of `inner`, wrapping at `width`;
/// returns the height of their lines.
fn flow(items: &[Item], x: f64, y: f64, width: f64) -> f64 {
    let line = Role::Body
        .style()
        .line_height
        .max(ButtonKind::Tab.view_height());
    let mut left = x;
    let mut top = y;
    let mut started = false;
    for item in items {
        let (widths, gap): (Vec<f64>, f64) = match item {
            // A word that is a mark (": ", ", ") goes on right after a pill.
            Item::Word(word) => {
                let mark = word.text().starts_with([':', ',', '.', ';', '!', '?']);
                (
                    vec![word.natural_width().ceil()],
                    if mark { -3.0 } else { WORD_GAP },
                )
            }
            Item::Pill { less, pill, more } => {
                let mut w = Vec::new();
                if let Some(less) = less {
                    w.push(less.frame().size.width);
                }
                w.push(pill.frame().size.width);
                if let Some(more) = more {
                    w.push(more.frame().size.width);
                }
                (w, PILL_GAP)
            }
        };
        let whole: f64 = widths.iter().sum::<f64>() + (widths.len() - 1) as f64 * PILL_GAP;
        if started && left + gap + whole > x + width {
            left = x;
            top += line + LINE_GAP;
            started = false;
        }
        if started {
            left += gap;
        }
        match item {
            Item::Word(word) => {
                let h = word.fit(width);
                word.setFrameOrigin(NSPoint::new(left, top + ((line - h) / 2.0).round()));
            }
            Item::Pill { less, pill, more } => {
                let mut at = left;
                for button in [less.as_ref(), Some(pill), more.as_ref()]
                    .into_iter()
                    .flatten()
                {
                    let size = button.frame().size;
                    button.setFrameOrigin(NSPoint::new(
                        at,
                        top + ((line - size.height) / 2.0).round(),
                    ));
                    at += size.width + PILL_GAP;
                }
            }
        }
        left += whole;
        started = true;
    }
    if started || top > y {
        top - y + line
    } else {
        0.0
    }
}

/// One sentence's views.
struct SentenceView {
    /// The quiet pebble of a sentence set, or the dashed outline of the
    /// one being made: what holds the rest.
    frame: Retained<NSView>,
    /// Over the frame, top down.
    inner: Retained<TopDownView>,
    items: Vec<Item>,
    detail: Option<Retained<Paragraph>>,
    remove: Option<Retained<PebbleButton>>,
}

impl SentenceView {
    fn new(mtm: MainThreadMarker, sentence: &Sentence, index: usize) -> SentenceView {
        let frame: Retained<NSView> = if sentence.draft {
            Retained::into_super(DashView::new(mtm))
        } else {
            let pebble = Pebble::new(
                mtm,
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
                PebbleSize::M,
                Variant::nth(index),
                Token::Paper2,
                Elevation::Flat,
            );
            Retained::into_super(pebble)
        };
        let inner = TopDownView::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
        );
        frame.addSubview(&inner);
        let mut items = Vec::new();
        for piece in &sentence.pieces {
            match piece {
                Piece::Words(text) => {
                    for word in words_of(text) {
                        let view =
                            Paragraph::new(mtm, &word, Role::Body.style(), Token::Ink, false);
                        inner.addSubview(&view);
                        items.push(Item::Word(view));
                    }
                }
                Piece::Pill {
                    text, less, more, ..
                } => {
                    let pill = pill_button(mtm, text, sentence.draft);
                    let less = less
                        .as_ref()
                        .map(|action| stepper(mtm, Icon::Minus, &action.title));
                    let more = more
                        .as_ref()
                        .map(|action| stepper(mtm, Icon::Plus, &action.title));
                    for button in [less.as_ref(), Some(&pill), more.as_ref()]
                        .into_iter()
                        .flatten()
                    {
                        inner.addSubview(button);
                    }
                    items.push(Item::Pill { less, pill, more });
                }
            }
        }
        let detail = sentence.detail.as_ref().map(|text| {
            let view = Paragraph::new(
                mtm,
                text,
                Role::Label.style().uppercase(),
                Token::Ink2,
                true,
            );
            inner.addSubview(&view);
            view
        });
        let remove = sentence.remove.as_ref().map(|action| {
            let button = PebbleButton::icon_only(mtm, Icon::Close, &action.title);
            button.set_compact(true);
            button.set_surface(Surface::Paper2);
            inner.addSubview(&button);
            button
        });
        frame.setAccessibilityElement(false);
        SentenceView {
            frame,
            inner,
            items,
            detail,
            remove,
        }
    }

    fn views(&self) -> Retained<NSView> {
        self.frame.clone()
    }

    /// Lays it out `width` wide at `y` (top down), from `x`; its height.
    fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let inner_w = (width - 2.0 * PAD_X).max(0.0);
        let remove_w = self
            .remove
            .as_ref()
            .map_or(0.0, |button| button.frame().size.width + space::S);
        let mut h = flow(&self.items, 0.0, 0.0, (inner_w - remove_w).max(0.0));
        if let Some(remove) = &self.remove {
            let size = remove.frame().size;
            remove.setFrameOrigin(NSPoint::new(inner_w - size.width, 0.0));
            h = h.max(size.height);
        }
        if let Some(detail) = &self.detail {
            let dh = detail.fit(inner_w - remove_w);
            detail.setFrameOrigin(NSPoint::new(0.0, h + DETAIL_GAP));
            h += DETAIL_GAP + dh;
        }
        let height = (h + 2.0 * PAD_Y).ceil();
        self.frame
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        self.inner.setFrame(NSRect::new(
            NSPoint::new(PAD_X, PAD_Y),
            NSSize::new(inner_w, h),
        ));
        height
    }

    /// Shows `sentence`'s values; `wire` gives each button its action.
    fn update(&self, sentence: &Sentence, wire: &dyn Fn(&PebbleButton, &CardAction)) {
        let mut pills = sentence.pieces.iter().filter_map(|piece| match piece {
            Piece::Pill {
                text,
                press,
                less,
                more,
            } => Some((text, press, less, more)),
            Piece::Words(_) => None,
        });
        for item in &self.items {
            let Item::Pill { less, pill, more } = item else {
                continue;
            };
            let Some((text, press, less_action, more_action)) = pills.next() else {
                break;
            };
            pill.set_content(ButtonContent {
                label: text.clone(),
                icon: None,
                count: None,
            });
            pill.setFrameSize(NSSize::new(
                pill.fitting_width(),
                ButtonKind::Tab.view_height(),
            ));
            match press {
                Some(action) => {
                    pill.set_spoken(Some(&format!("{text}, {}", action.title)));
                    pill.set_enabled(action.enabled);
                    wire(pill, action);
                }
                // A number being made: its steppers change it.
                None => pill.set_spoken(Some(text)),
            }
            for (button, action) in [(less, less_action), (more, more_action)] {
                if let (Some(button), Some(action)) = (button, action) {
                    button.set_enabled(action.enabled);
                    wire(button, action);
                }
            }
        }
        if let (Some(view), Some(text)) = (&self.detail, &sentence.detail) {
            view.set_text(text);
        }
        if let (Some(button), Some(action)) = (&self.remove, &sentence.remove) {
            wire(button, action);
        }
        self.inner
            .setAccessibilityLabel(Some(&NSString::from_str(&sentence.spoken)));
    }
}

/// The sentences of a panel, one under the other.
pub struct SentencesBlock {
    sentences: Vec<SentenceView>,
}

impl SentencesBlock {
    pub fn new(mtm: MainThreadMarker, sentences: &[Sentence]) -> SentencesBlock {
        SentencesBlock {
            sentences: sentences
                .iter()
                .enumerate()
                .map(|(i, sentence)| SentenceView::new(mtm, sentence, i))
                .collect(),
        }
    }

    pub fn views(&self) -> Vec<Retained<NSView>> {
        self.sentences.iter().map(SentenceView::views).collect()
    }

    pub fn update(&self, sentences: &[Sentence], wire: &dyn Fn(&PebbleButton, &CardAction)) {
        for (view, sentence) in self.sentences.iter().zip(sentences) {
            view.update(sentence, wire);
        }
    }

    /// Laid out at `y` (top down), `width` wide; their height.
    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let mut top = y;
        for (i, sentence) in self.sentences.iter().enumerate() {
            if i > 0 {
                top += GAP;
            }
            top += sentence.place(x, top, width);
        }
        top - y
    }

    /// Where the panel may be cut: under each sentence.
    pub fn line_ends(&self) -> Vec<f64> {
        self.sentences
            .iter()
            .map(|sentence| {
                let frame = sentence.frame.frame();
                frame.origin.y + frame.size.height
            })
            .collect()
    }
}

/// The sentence to finish.
pub struct PromptBlock {
    frame: Retained<DashView>,
    lead: Retained<Paragraph>,
    caret: Retained<CALayer>,
    suggestions: Vec<Retained<PebbleButton>>,
    caret_color: RefCell<Option<Token>>,
}

impl PromptBlock {
    pub fn new(mtm: MainThreadMarker, lead: &str, suggestions: &[CardAction]) -> PromptBlock {
        let frame = DashView::new(mtm);
        let text = Paragraph::new(mtm, lead, Role::Body.style(), Token::Ink2, false);
        frame.addSubview(&text);
        let caret = CALayer::new();
        if let Some(host) = frame.layer() {
            host.addSublayer(&caret);
        }
        let palette = palette::for_view(&frame);
        caret.setBackgroundColor(Some(&palette.cg(Token::Chosen)));
        caret.setCornerRadius(CARET / 2.0);
        if !motion::reduced() {
            keyframes::repeat_numbers(&caret, "opacity", &[1.0, 1.0, 0.0, 0.0], BLINK);
        }
        let suggestions = suggestions
            .iter()
            .map(|action| {
                let button = pill_button(mtm, &action.title, false);
                frame.addSubview(&button);
                button
            })
            .collect();
        PromptBlock {
            frame,
            lead: text,
            caret,
            suggestions,
            caret_color: RefCell::new(Some(Token::Chosen)),
        }
    }

    pub fn views(&self) -> Vec<Retained<NSView>> {
        vec![Retained::into_super(self.frame.clone())]
    }

    pub fn update(
        &self,
        lead: &str,
        suggestions: &[CardAction],
        wire: &dyn Fn(&PebbleButton, &CardAction),
    ) {
        self.lead.set_text(lead);
        for (button, action) in self.suggestions.iter().zip(suggestions) {
            button.set_content(ButtonContent {
                label: action.title.clone(),
                icon: None,
                count: None,
            });
            button.setFrameSize(NSSize::new(
                button.fitting_width(),
                ButtonKind::Tab.view_height(),
            ));
            button.set_spoken(Some(&action.title));
            wire(button, action);
        }
        if let Some(token) = *self.caret_color.borrow() {
            let palette = palette::for_view(&self.frame);
            self.caret.setBackgroundColor(Some(&palette.cg(token)));
        }
    }

    /// Laid out at `y` (top down), `width` wide; its height.
    pub fn place(&self, x: f64, y: f64, width: f64) -> f64 {
        let inner = (width - 2.0 * PAD_X).max(0.0);
        let lead_h = self.lead.fit(inner - CARET - 2.0);
        let lead_w = self.lead.frame().size.width;
        self.lead.setFrameOrigin(NSPoint::new(PAD_X, PAD_Y));
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.caret.setFrame(CGRect::new(
            CGPoint::new(PAD_X + lead_w + 2.0, PAD_Y + 2.0),
            CGSize::new(CARET, (lead_h - 4.0).max(0.0)),
        ));
        CATransaction::commit();
        let mut top = PAD_Y + lead_h;
        if !self.suggestions.is_empty() {
            top += space::S;
            let line = ButtonKind::Tab.view_height();
            let mut left = PAD_X;
            for button in &self.suggestions {
                let w = button.frame().size.width;
                if left > PAD_X && left + w > PAD_X + inner {
                    left = PAD_X;
                    top += line + LINE_GAP;
                }
                button.setFrameOrigin(NSPoint::new(left, top));
                left += w + PILL_GAP + 2.0;
            }
            top += line;
        }
        let height = (top + PAD_Y).ceil();
        self.frame
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
        height
    }
}

#[cfg(test)]
mod tests {
    use objc2::{ClassType, sel};

    use super::*;

    #[test]
    fn a_run_of_words_breaks_between_them_only() {
        assert_eq!(
            words_of("la batterie  chargée à"),
            ["la", "batterie", "chargée", "à"]
        );
        assert!(words_of("  ").is_empty());
        // A no-break space keeps "80 %" whole.
        assert_eq!(words_of("à 80\u{a0}%"), ["à", "80\u{a0}%"]);
    }

    #[test]
    fn the_dash_class_registers_with_its_overrides() {
        let class = DashView::class();
        assert_eq!(class.name().to_str(), Ok("WibbleDashView"));
        for name in [sel!(isFlipped), sel!(setFrameSize:)] {
            assert!(class.instance_method(name).is_some(), "{name:?}");
        }
    }
}
