//! A speech bubble: a short text in a floating paper pebble whose tail
//! points down at a spot (the creature's head), in a window of its own over
//! the creature. Generic: whoever owns it feeds it the text and the spot (a
//! remark, what a module notices, the short answers of the brain), and may
//! add a row of buttons under the text (a question waiting for a yes or
//! no). While an answer is on its way it holds only three small dots
//! bouncing one after the other (`typing`), with what is being done beside
//! them when there is something to say (a web search); the answer then
//! grows out of it, on a spring, its words fading in whole once the
//! bubble has room for them (a crossfade with Reduce Motion). The paper,
//! its words and the dots are layers, set again only when what is said
//! changes; it comes out with a short fade and a little rise, and only
//! fades with Reduce Motion. A click on it calls its `dismiss` when it
//! takes clicks; otherwise the pointer goes through it.

use std::cell::{Cell, RefCell};
use std::ptr::NonNull;
use std::rc::Rc;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityAnnouncementKey,
    NSAccessibilityAnnouncementRequestedNotification, NSAccessibilityPostNotificationWithUserInfo,
    NSAccessibilityStaticTextRole, NSAnimatablePropertyContainer, NSAnimationContext, NSEvent,
    NSPanel, NSView,
};
use objc2_core_foundation::{CFRetained, CGFloat, CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGPath;
use objc2_foundation::{NSDictionary, NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{
    CABasicAnimation, CACurrentMediaTime, CALayer, CAMediaTiming, CAMediaTimingFunction,
    CAShapeLayer, CASpringAnimation, CATransaction, CATransform3D, kCAFillModeBackwards,
    kCAMediaTimingFunctionEaseInEaseOut,
};

use super::design::palette::{self, Token};
use super::design::pebble;
use super::design::spring::{self, Spring};
use super::design::thought::{self, TAIL};
use super::design::typography::{Role, TextStyle};
use super::design::views::skin;
use super::design::views::{ButtonContent, ButtonKind, PebbleButton, Surface};
use super::design::{elevation::Elevation, motion};
use super::design::{flourish, keyframes};
use super::floating::{self, FloatStyle};
use super::pocket::text;
use super::privacy;
use super::terrarium::opening;

/// The widest a line of a short text runs (a remark, a one-paragraph
/// answer of three lines at most).
pub const TEXT_WIDTH: f64 = 210.0;
/// The widest a line runs in a longer answer, or one with paragraphs or
/// a list: wider, so it reads as a few lines rather than a column.
pub const WIDE_WIDTH: f64 = 320.0;
/// The most lines a short text takes at [`TEXT_WIDTH`] before it gets
/// [`WIDE_WIDTH`].
const COMPACT_LINES: usize = 3;
/// The most lines the bubble holds whole: past that, the answer is long
/// for it (its start and "Read it all", or the big window).
pub const MOST_LINES: f64 = 10.0;
/// Between a list item's mark and its words.
const ITEM_GAP: f64 = 6.0;
/// Around the text inside the pebble.
const PAD_X: f64 = 14.0;
const PAD_Y: f64 = 9.0;
/// Around the pebble in the window: its shadow, its outline.
const MARGIN: f64 = 8.0;
/// Kept off the screen's edges.
const EDGE: f64 = 6.0;
/// Between the text and its buttons, and between two buttons.
const BUTTON_GAP: f64 = 8.0;
/// The fades in and out.
const FADE_IN: f64 = 0.18;
const FADE_OUT: f64 = 0.15;
/// The typing dots, as the chat's (`talk_page::dots_pebble`): their side,
/// the gap between two, how high each hops and how long a hop lasts, and
/// how far behind the one before it each starts.
const DOT: f64 = 4.5;
const DOT_GAP: f64 = 3.0;
const HOP: f64 = 3.5;
const HOP_TIME: f64 = 0.34;
const HOP_WAVE: f64 = 0.14;
/// Between the dots and what is being done beside them.
const NOTE_GAP: f64 = 8.0;
/// The widest what is being done runs beside the dots.
const NOTE_WIDTH: f64 = TEXT_WIDTH - 3.0 * DOT - 2.0 * DOT_GAP - NOTE_GAP;
/// The spring the bubble grows on, from its dots to the answer.
const GROWTH: Spring = flourish::GROW;
/// The answer's words fade in this long after the bubble starts growing.
const WORDS_AFTER: f64 = 0.08;

/// The bubble's text style.
fn style() -> TextStyle {
    Role::Body.style()
}

/// What is being done, beside the dots: smaller, quieter.
fn note_style() -> TextStyle {
    Role::Small.style()
}

/// The width of the three dots in a row.
fn dots_width() -> f64 {
    3.0 * DOT + 2.0 * DOT_GAP
}

/// The pebble around the typing dots, with `note` (what is being done,
/// `width` wide on `rows` lines of `note_line`) beside them, as tall as a
/// one-line answer (`line`) at least.
pub fn typing_body(width: f64, rows: usize, line: f64, note_line: f64) -> CGSize {
    let note = if rows == 0 { 0.0 } else { NOTE_GAP + width };
    let high = line.max(rows as f64 * note_line);
    CGSize::new(
        (dots_width() + note + 2.0 * PAD_X).ceil(),
        (high + 2.0 * PAD_Y).ceil(),
    )
}

/// What a text takes: its lines, where each starts, and the pebble's
/// size.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    /// Its lines, a list item's mark a line of its own beside the item's
    /// first.
    pub lines: Vec<String>,
    /// Where each line starts from the text's top left: across, and down
    /// to the line's top.
    pub at: Vec<(f64, f64)>,
    /// One line's height.
    pub line: f64,
    pub body: CGSize,
}

/// A piece of an answer as it was written: a paragraph's line, or a list
/// item with its mark ("•", "1."); `gap`: a blank line before it.
#[derive(Clone, Debug, PartialEq)]
enum Block {
    Line {
        words: String,
        gap: bool,
    },
    Item {
        mark: String,
        words: String,
        gap: bool,
    },
}

/// `line` without the light markdown a model writes: bold and code
/// marks, a heading's hashes, a link's address (its words kept).
fn unmarked(line: &str) -> String {
    let line = line.trim();
    let line = line.trim_start_matches('#').trim_start();
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while !rest.is_empty() {
        // A link: its words, not its address.
        if let Some(after) = rest.strip_prefix('[')
            && let Some(close) = after.find("](")
            && let Some(end) = after[close + 2..].find(')')
        {
            out.push_str(&after[..close]);
            rest = &after[close + 2 + end + 1..];
            continue;
        }
        if let Some(after) = rest.strip_prefix("**").or_else(|| rest.strip_prefix("__")) {
            rest = after;
            continue;
        }
        if let Some(after) = rest.strip_prefix('`') {
            rest = after;
            continue;
        }
        let mut chars = rest.chars();
        if let Some(c) = chars.next() {
            out.push(c);
        }
        rest = chars.as_str();
    }
    out
}

/// A list item's mark and words, if `line` is one ("- ", "* ", "• ",
/// "1. ", "1) ").
fn item(line: &str) -> Option<(String, &str)> {
    let line = line.trim_start();
    for bullet in ["- ", "* ", "• ", "+ "] {
        if let Some(words) = line.strip_prefix(bullet) {
            return Some(("•".to_string(), words));
        }
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if (1..=2).contains(&digits) {
        let (number, rest) = line.split_at(digits);
        for end in [". ", ") "] {
            if let Some(words) = rest.strip_prefix(end) {
                return Some((format!("{number}."), words));
            }
        }
    }
    None
}

/// `text` as it was written: its lines, its list items, and where a blank
/// line parts two paragraphs.
fn blocks(text: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut gap = false;
    for line in text.lines() {
        if line.trim().is_empty() {
            gap = !blocks.is_empty();
            continue;
        }
        let block = match item(line) {
            Some((mark, words)) => Block::Item {
                mark,
                words: unmarked(words),
                gap,
            },
            None => Block::Line {
                words: unmarked(line),
                gap,
            },
        };
        let empty = matches!(&block, Block::Line { words, .. } | Block::Item { words, .. } if words.is_empty());
        if !empty {
            blocks.push(block);
            gap = false;
        }
    }
    blocks
}

/// `blocks` laid out in lines at most `width` wide, each `line` high, a
/// blank line half a line high.
fn lay(blocks: &[Block], width: f64, line: f64, measure: &impl Fn(&str) -> f64) -> Layout {
    let mut lines = Vec::new();
    let mut at = Vec::new();
    let mut y: f64 = 0.0;
    let mut widest: f64 = 0.0;
    // Every item's words start at one edge, past the widest mark.
    let hang = blocks
        .iter()
        .filter_map(|block| match block {
            Block::Item { mark, .. } => Some(measure(mark) + ITEM_GAP),
            Block::Line { .. } => None,
        })
        .fold(0.0, f64::max);
    for (index, block) in blocks.iter().enumerate() {
        let (mark, words, gap) = match block {
            Block::Line { words, gap } => (None, words, *gap),
            Block::Item { mark, words, gap } => (Some(mark), words, *gap),
        };
        if gap && index > 0 {
            y += (line / 2.0).round();
        }
        let indent = if mark.is_some() { hang } else { 0.0 };
        if let Some(mark) = mark {
            lines.push(mark.clone());
            at.push((0.0, y));
        }
        for row in text::wrap(words, width - indent, measure) {
            widest = widest.max(indent + measure(&row));
            lines.push(row);
            at.push((indent, y));
            y += line;
        }
    }
    let body = CGSize::new((widest + 2.0 * PAD_X).ceil(), (y + 2.0 * PAD_Y).ceil());
    Layout {
        lines,
        at,
        line,
        body,
    }
}

/// `text` laid out as it was written (paragraphs, line breaks, list
/// items with a hanging mark; a wall of text parted first, `aired`), as `measure` measures it, each line `line`
/// high: at most [`TEXT_WIDTH`] wide for a short text of one paragraph,
/// else at most [`WIDE_WIDTH`].
pub fn layout(text: &str, line: f64, measure: impl Fn(&str) -> f64) -> Layout {
    // A wall of text parted into short paragraphs first.
    let blocks = blocks(&crate::module::talk::aired(text));
    let compact = lay(&blocks, TEXT_WIDTH, line, &measure);
    let one = matches!(blocks.as_slice(), [Block::Line { .. }]);
    if one && compact.lines.len() <= COMPACT_LINES {
        compact
    } else {
        lay(&blocks, WIDE_WIDTH, line, &measure)
    }
}

/// Whether `text`, as `measure` measures it, is too long for the bubble:
/// more than [`MOST_LINES`] lines (a blank line counting for half), or
/// code or a table, which read better wide.
pub fn too_long_with(text: &str, measure: impl Fn(&str) -> f64) -> bool {
    let wide = text.contains("```")
        || text
            .lines()
            .filter(|line| line.trim_start().starts_with('|') && line.matches('|').count() >= 3)
            .count()
            >= 2;
    if wide {
        return true;
    }
    // Twenty points a line: the height over twenty is the count of lines.
    let laid = layout(text, 20.0, measure);
    (laid.body.height - 2.0 * PAD_Y) / 20.0 > MOST_LINES + 0.01
}

/// Whether `text` is too long for the bubble, in the bubble's own words'
/// size: its start and a button then, or the big window.
pub fn too_long(text: &str) -> bool {
    too_long_with(text, text::measure(style()))
}

/// The window's frame for a pebble `body` big whose tail ends at `tip`
/// (screen points), kept inside `screen`, and the tail's tip in the
/// window (y up).
pub fn place(tip: NSPoint, body: CGSize, screen: NSRect) -> (NSRect, CGPoint) {
    let size = NSSize::new(body.width + 2.0 * MARGIN, body.height + TAIL + 2.0 * MARGIN);
    let low = screen.origin.x + EDGE - MARGIN;
    let high = screen.origin.x + screen.size.width - EDGE + MARGIN - size.width;
    let x = (tip.x - size.width / 2.0).max(low).min(high.max(low));
    let top = screen.origin.y + screen.size.height - EDGE + MARGIN - size.height;
    let y = (tip.y - MARGIN).min(top);
    let frame = NSRect::new(NSPoint::new(x.round(), y.round()), size);
    let inside = CGPoint::new(tip.x - frame.origin.x, tip.y - frame.origin.y);
    (frame, inside)
}

/// What the view shows.
#[derive(Default)]
struct Drawn {
    layout: Option<Layout>,
    /// The tail's tip in the view (y up).
    tip: CGPoint,
    /// Typing: the lines of what is being done beside the dots (none
    /// when there is nothing to say), instead of the layout's words.
    typing: Option<Vec<String>>,
}

/// The bubble as layers, under its buttons: its cast, the outline it gets
/// in the dark, its paper, its words, and the typing dots with what is
/// being done beside them.
struct Paper {
    cast: Retained<CAShapeLayer>,
    ring: Retained<CAShapeLayer>,
    fill: Retained<CAShapeLayer>,
    words: text::Text,
    note: text::Text,
    dots: [Retained<CALayer>; 3],
}

impl Paper {
    fn new(host: &CALayer) -> Paper {
        let paper = Paper {
            cast: CAShapeLayer::new(),
            ring: CAShapeLayer::new(),
            fill: CAShapeLayer::new(),
            words: text::Text::new(style()),
            note: text::Text::new(note_style()),
            dots: std::array::from_fn(|_| CALayer::new()),
        };
        let layers: [&CALayer; 5] = [
            &paper.cast,
            &paper.ring,
            &paper.fill,
            &paper.words.layer,
            &paper.note.layer,
        ];
        skin::quietly(|| {
            // At the bottom, in this order: the buttons' layers stay over them.
            for (index, layer) in layers.iter().enumerate() {
                host.insertSublayer_atIndex(layer, index as u32);
            }
            for (index, dot) in paper.dots.iter().enumerate() {
                dot.setCornerRadius(DOT / 2.0);
                host.insertSublayer_atIndex(dot, (layers.len() + index) as u32);
            }
        });
        paper
    }
}

/// `path` as the object Core Animation takes for a shape's path.
fn path_value(path: &CFRetained<CGPath>) -> Retained<AnyObject> {
    // SAFETY: a CGPath is an object Core Animation takes as a path value.
    unsafe { Retained::retain((&**path as *const CGPath).cast::<AnyObject>().cast_mut()) }
        .expect("a live path")
}

/// The bubble's outline for its `body` and `tip`, and the one around it
/// (its outline in the dark), as `thought::draw_paper` draws them.
fn shapes(body: CGRect, tip: CGPoint) -> (CFRetained<CGPath>, CFRetained<CGPath>) {
    let ring = thought::outline(
        pebble::inset(body, -1.0),
        thought::radii().grown(1.0),
        CGPoint::new(tip.x, tip.y - 1.0),
    );
    (thought::outline(body, thought::radii(), tip), ring)
}

/// Springs `layer`'s path from `from` to `to`.
fn grow_path(layer: &CAShapeLayer, from: &CFRetained<CGPath>, to: &CFRetained<CGPath>) {
    let key = NSString::from_str("path");
    let animation = CASpringAnimation::animationWithKeyPath(Some(&key));
    animation.setMass(1.0);
    animation.setStiffness(GROWTH.stiffness());
    animation.setDamping(GROWTH.damping_coefficient());
    // SAFETY: paths, as the path key path takes.
    unsafe {
        animation.setFromValue(Some(&path_value(from)));
        animation.setToValue(Some(&path_value(to)));
    }
    animation.setDuration(animation.settlingDuration());
    layer.addAnimation_forKey(&animation, Some(&key));
}

/// Fades `layer` in, `after` seconds from now, over [`FADE_IN`].
fn fade_in(layer: &CALayer, after: f64) {
    let key = NSString::from_str("opacity");
    let fade = CABasicAnimation::animationWithKeyPath(Some(&key));
    // SAFETY: numbers, as an opacity animation takes.
    unsafe {
        fade.setFromValue(Some(&NSNumber::new_f64(0.0)));
        fade.setToValue(Some(&NSNumber::new_f64(1.0)));
    }
    fade.setBeginTime(CACurrentMediaTime() + after);
    fade.setDuration(FADE_IN);
    // SAFETY: Core Animation's fill mode constants are immutable statics.
    fade.setFillMode(unsafe { kCAFillModeBackwards });
    layer.addAnimation_forKey(&fade, Some(&NSString::from_str("words-in")));
}

/// The dots hopping one after the other, a wave through the three.
fn hop(dots: &[Retained<CALayer>; 3]) {
    let key = NSString::from_str("hop");
    for (index, dot) in dots.iter().enumerate() {
        // SAFETY: the key names an animation added here, or none.
        if unsafe { dot.animationForKey(&key) }.is_some() {
            continue;
        }
        let hop = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str(
            "transform.translation.y",
        )));
        // SAFETY: numbers, as a translation animation takes.
        unsafe {
            hop.setFromValue(Some(&NSNumber::new_f64(0.0)));
            hop.setToValue(Some(&NSNumber::new_f64(HOP)));
        }
        hop.setDuration(HOP_TIME);
        hop.setAutoreverses(true);
        hop.setRepeatCount(f32::INFINITY);
        hop.setBeginTime(CACurrentMediaTime() + index as f64 * HOP_WAVE);
        // SAFETY: Core Animation's timing function names are immutable statics.
        hop.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(unsafe {
            kCAMediaTimingFunctionEaseInEaseOut
        })));
        dot.addAnimation_forKey(&hop, Some(&key));
    }
}

/// A button to put under the text: its title, and what a click on it runs.
pub type Choice = (String, Rc<dyn Fn()>);

/// A button under the text: its view, and what a click on it runs.
struct Button {
    title: String,
    view: Retained<PebbleButton>,
    run: Rc<dyn Fn()>,
}

pub struct SpeechIvars {
    drawn: RefCell<Drawn>,
    /// Its layers, once the view has its own.
    paper: RefCell<Option<Paper>>,
    dismiss: Rc<dyn Fn()>,
    /// The buttons under the text, if any: the view takes their clicks
    /// itself, so the first click on the bubble counts.
    buttons: RefCell<Vec<Button>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleSpeechView"]
    #[ivars = SpeechIvars]
    pub struct SpeechView;

    impl SpeechView {
        #[unsafe(method(acceptsFirstMouse:))]
        fn first_click_counts(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, point: NSPoint) -> Option<Retained<NSView>> {
            // Every click is the bubble's: its buttons are drawn, not hit.
            // `point` is in the superview's space, as the frame is.
            let f = self.frame();
            let inside = point.x >= f.origin.x
                && point.y >= f.origin.y
                && point.x <= f.origin.x + f.size.width
                && point.y <= f.origin.y + f.size.height;
            inside.then(|| self.retain().into_super())
        }

        #[unsafe(method(mouseDown:))]
        fn pressed(&self, event: &NSEvent) {
            let at = self.convertPoint_fromView(event.locationInWindow(), None);
            let run = {
                let buttons = self.ivars().buttons.borrow();
                if buttons.is_empty() {
                    None
                } else {
                    // With buttons, only a button does something.
                    let hit = buttons.iter().find(|button| {
                        let f = button.view.frame();
                        at.x >= f.origin.x
                            && at.y >= f.origin.y
                            && at.x <= f.origin.x + f.size.width
                            && at.y <= f.origin.y + f.size.height
                    });
                    Some(hit.map(|button| Rc::clone(&button.run)))
                }
            };
            match run {
                None => (self.ivars().dismiss)(),
                Some(Some(run)) => run(),
                Some(None) => {}
            }
        }

        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.dress(None);
        }
    }
);

impl SpeechView {
    fn new(mtm: MainThreadMarker, dismiss: Rc<dyn Fn()>) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(SpeechIvars {
            drawn: RefCell::new(Drawn::default()),
            paper: RefCell::new(None),
            dismiss,
            buttons: RefCell::new(Vec::new()),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        unsafe { view.setAccessibilityRole(Some(NSAccessibilityStaticTextRole)) };
        view.setAccessibilityElement(true);
        view
    }

    /// Sets its layers to what it shows: the paper and its tail on their
    /// cast, then its words in `ink`, or the dots and what is being done
    /// in `ink2`. `from`: the body and the tail's tip it showed before, in
    /// the view, to grow from on a spring (a crossfade with Reduce Motion).
    fn dress(&self, from: Option<(CGRect, CGPoint)>) {
        let Some(host) = self.layer() else {
            return;
        };
        let drawn = self.ivars().drawn.borrow();
        let Some(layout) = drawn.layout.as_ref() else {
            return;
        };
        let mut paper = self.ivars().paper.borrow_mut();
        let paper = paper.get_or_insert_with(|| Paper::new(&host));
        let palette = palette::for_view(self);
        let bounds = self.bounds();
        let area = CGRect::new(
            CGPoint::new(0.0, 0.0),
            CGSize::new(bounds.size.width, bounds.size.height),
        );
        let body = CGRect::new(CGPoint::new(MARGIN, MARGIN + TAIL), layout.body);
        let tip = drawn.tip;
        let (shape, ring) = shapes(body, tip);
        let shadow = ELEVATION.shadow(palette.mode);
        let reduced = motion::reduced();
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        if from.is_some() && reduced {
            // A crossfade from what it showed, all of it at once.
            spring::fade(&host);
        }
        for layer in [&paper.cast, &paper.ring, &paper.fill] {
            layer.setFrame(area);
        }
        let cast = shadow.map_or(Token::Cast, |shadow| shadow.color);
        paper.cast.setFillColor(Some(&palette.cg(cast)));
        paper.ring.setFillColor(Some(&palette.cg(cast)));
        paper.fill.setFillColor(Some(&palette.cg(Token::Paper)));
        paper.cast.setPath(Some(&shape));
        paper.ring.setPath(Some(&ring));
        paper.fill.setPath(Some(&shape));
        paper.cast.setHidden(shadow.is_none());
        paper
            .ring
            .setHidden(!shadow.is_some_and(|shadow| shadow.outline));
        let fall = shadow.map_or(0.0, |shadow| shadow.offset);
        paper
            .cast
            .setFrame(CGRect::new(CGPoint::new(0.0, -fall), area.size));
        let typing = drawn.typing.as_ref();
        let top = body.origin.y + body.size.height - PAD_Y;
        let none: [String; 0] = [];
        // The words, or the dots and what is being done.
        paper.words.show(
            if typing.is_some() {
                &none
            } else {
                &layout.lines
            },
            palette.rgb(Token::Ink),
        );
        let at: Vec<(f64, f64)> = layout
            .at
            .iter()
            .map(|(x, y)| (body.origin.x + PAD_X + x, top - y - layout.line / 2.0))
            .collect();
        paper.words.place_at(&at, area.size);
        let mid = body.origin.y + body.size.height / 2.0;
        let rows = typing.map_or(&none[..], |rows| &rows[..]);
        paper.note.show(rows, palette.rgb(Token::Ink2));
        let note_top = mid + rows.len() as f64 * note_style().line_height / 2.0;
        paper.note.place(
            body.origin.x + PAD_X + dots_width() + NOTE_GAP,
            note_top,
            area.size,
        );
        for (index, dot) in paper.dots.iter().enumerate() {
            // A touch low, so the hop stays inside.
            dot.setFrame(CGRect::new(
                CGPoint::new(
                    body.origin.x + PAD_X + index as f64 * (DOT + DOT_GAP),
                    mid - 1.0 - DOT / 2.0,
                ),
                CGSize::new(DOT, DOT),
            ));
            dot.setBackgroundColor(Some(&palette.cg(Token::Ink2)));
            dot.setHidden(typing.is_none());
        }
        skin::set_scale(&host, skin::backing_scale(self));
        CATransaction::commit();
        if typing.is_some() && !reduced {
            hop(&paper.dots);
        }
        // Grown from what it showed: the paper springs to its new shape,
        // the words fade in once there is room for them.
        if let Some((was, at)) = from
            && !reduced
        {
            let (old, old_ring) = shapes(was, at);
            grow_path(&paper.cast, &old, &shape);
            grow_path(&paper.ring, &old_ring, &ring);
            grow_path(&paper.fill, &old, &shape);
            if typing.is_none() {
                fade_in(&paper.words.layer, WORDS_AFTER);
            }
        }
    }

    /// The body and the tail's tip it shows now, in the view, if any.
    fn shown_body(&self) -> Option<(CGRect, CGPoint)> {
        let drawn = self.ivars().drawn.borrow();
        let layout = drawn.layout.as_ref()?;
        let body = CGRect::new(CGPoint::new(MARGIN, MARGIN + TAIL), layout.body);
        Some((body, drawn.tip))
    }

    /// Whether it shows the typing dots.
    fn is_typing(&self) -> bool {
        self.ivars().drawn.borrow().typing.is_some()
    }
}

/// The bubble over the creature: hidden until it is given something to say.
pub struct SpeechBubble {
    panel: Retained<NSPanel>,
    view: Retained<SpeechView>,
    /// What it shows, to draw only what changed.
    text: RefCell<String>,
    /// Bumped by every show and hide: a fade out that finishes after a new
    /// show does not order the window out.
    generation: Rc<Cell<u64>>,
    shown: Cell<bool>,
}

impl SpeechBubble {
    /// A hidden bubble; a click on it calls `dismiss` while it takes clicks.
    pub fn new(mtm: MainThreadMarker, dismiss: Rc<dyn Fn()>) -> SpeechBubble {
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(40.0, 40.0));
        let panel = floating::panel(mtm, frame, FloatStyle::Creature);
        panel.setIgnoresMouseEvents(true);
        let view = SpeechView::new(mtm, dismiss);
        panel.setContentView(Some(&view));
        SpeechBubble {
            panel,
            view,
            text: RefCell::new(String::new()),
            generation: Rc::new(Cell::new(0)),
            shown: Cell::new(false),
        }
    }

    /// Says `text` with its tail at `tip` (screen points) inside `screen`;
    /// `clicks` whether a click on it dismisses it (else the pointer goes
    /// through); `announce` tells VoiceOver at once.
    pub fn say(&self, text: &str, tip: NSPoint, screen: NSRect, clicks: bool, announce: bool) {
        let fresh = self.set(text, tip, screen);
        if self.panel.ignoresMouseEvents() == clicks {
            self.panel.setIgnoresMouseEvents(!clicks);
        }
        if announce && fresh {
            self.announce(text);
        }
        if !self.shown.get() {
            self.come_out();
        }
    }

    /// Lays `text` out with its tail at `tip`, without showing it (a
    /// snapshot shows its view); true when the text is new.
    pub fn set(&self, text: &str, tip: NSPoint, screen: NSRect) -> bool {
        let had_buttons = self.clear_buttons();
        let typing = self.view.is_typing();
        let fresh = *self.text.borrow() != text || had_buttons || typing;
        let from = self.growth_from(false).filter(|_| fresh);
        if fresh {
            let measure = text::measure(style());
            let laid = layout(text, style().line_height, measure);
            self.ivars_set(laid, None);
            *self.text.borrow_mut() = text.to_string();
            let value = NSString::from_str(text);
            // SAFETY: a static text's value is a string.
            unsafe { self.view.setAccessibilityValue(Some(&value as &AnyObject)) };
        }
        self.follow(tip, screen);
        if fresh {
            self.view.dress(self.in_view(from));
        }
        fresh
    }

    /// Three dots bouncing one after the other while an answer is on its
    /// way, with `note` beside them (what is being done, a web search)
    /// when there is something to say; `label` is what VoiceOver reads of
    /// it ("Thinking..."). Its tail at `tip` inside `screen`; it takes no
    /// click, the pointer goes through (it only says an answer comes, and
    /// a click meant for what is under it never loses that answer). The
    /// answer, said next, grows out of it.
    pub fn typing(&self, note: Option<&str>, label: &str, tip: NSPoint, screen: NSRect) {
        self.set_typing(note, label, tip, screen);
        if !self.panel.ignoresMouseEvents() {
            self.panel.setIgnoresMouseEvents(true);
        }
        if !self.shown.get() {
            self.come_out();
        }
    }

    /// Lays its typing dots out with `note`, without showing them (a
    /// snapshot shows its view).
    pub fn set_typing(&self, note: Option<&str>, label: &str, tip: NSPoint, screen: NSRect) {
        let measure = text::measure(note_style());
        let rows = note.map_or_else(Vec::new, |note| text::wrap(note, NOTE_WIDTH, &measure));
        let same = self.view.ivars().drawn.borrow().typing.as_ref() == Some(&rows)
            && self.view.ivars().buttons.borrow().is_empty();
        if same {
            self.follow(tip, screen);
        } else {
            let from = self.growth_from(true);
            self.clear_buttons();
            let widest = rows.iter().map(|row| measure(row)).fold(0.0, f64::max);
            let line = style().line_height;
            let body = typing_body(widest, rows.len(), line, note_style().line_height);
            let laid = Layout {
                lines: Vec::new(),
                at: Vec::new(),
                line,
                body,
            };
            self.ivars_set(laid, Some(rows));
            self.text.borrow_mut().clear();
            let value = NSString::from_str(label);
            // SAFETY: a static text's value is a string.
            unsafe { self.view.setAccessibilityValue(Some(&value as &AnyObject)) };
            self.follow(tip, screen);
            self.view.dress(self.in_view(from));
        }
    }

    /// Whether it is out with its typing dots.
    pub fn is_typing(&self) -> bool {
        self.shown.get() && self.view.is_typing()
    }

    /// Where it shows now, on screen, to grow from what it says next:
    /// only while it is out, and when its dots come or go (`typing_next`:
    /// they come).
    fn growth_from(&self, typing_next: bool) -> Option<(CGRect, CGPoint)> {
        if !self.shown.get() || !(typing_next || self.view.is_typing()) {
            return None;
        }
        let (body, tip) = self.view.shown_body()?;
        let origin = self.panel.frame().origin;
        Some((
            CGRect::new(
                CGPoint::new(body.origin.x + origin.x, body.origin.y + origin.y),
                body.size,
            ),
            CGPoint::new(tip.x + origin.x, tip.y + origin.y),
        ))
    }

    /// `from` (on screen) in the view, as its window stands now.
    fn in_view(&self, from: Option<(CGRect, CGPoint)>) -> Option<(CGRect, CGPoint)> {
        let (body, tip) = from?;
        let origin = self.panel.frame().origin;
        Some((
            CGRect::new(
                CGPoint::new(body.origin.x - origin.x, body.origin.y - origin.y),
                body.size,
            ),
            CGPoint::new(tip.x - origin.x, tip.y - origin.y),
        ))
    }

    /// Asks `text` with a row of `buttons` under it (their titles, and
    /// what a click on each runs), its tail at `tip` inside `screen`; it
    /// takes clicks only on its buttons, and tells VoiceOver at once.
    pub fn ask(&self, text: &str, tip: NSPoint, screen: NSRect, buttons: &[Choice]) {
        let set = self.set_asking(text, tip, screen, buttons);
        if self.panel.ignoresMouseEvents() {
            self.panel.setIgnoresMouseEvents(false);
        }
        if set {
            self.announce(text);
        }
        if !self.shown.get() {
            self.come_out();
        }
    }

    /// Lays out `text` with its `buttons`, without showing it (a snapshot
    /// shows its view); true when it is new.
    pub fn set_asking(&self, text: &str, tip: NSPoint, screen: NSRect, buttons: &[Choice]) -> bool {
        let titles: Vec<String> = self
            .view
            .ivars()
            .buttons
            .borrow()
            .iter()
            .map(|button| button.title.clone())
            .collect();
        let wanted: Vec<String> = buttons.iter().map(|(title, _)| title.clone()).collect();
        let fresh = *self.text.borrow() != text || titles != wanted || self.view.is_typing();
        let from = self.growth_from(false).filter(|_| fresh);
        if fresh {
            self.clear_buttons();
            let measure = text::measure(style());
            let mut laid = layout(text, style().line_height, measure);
            let mtm = self.view.mtm();
            let mut row = 0.0;
            let mut tallest: f64 = 0.0;
            let mut made = Vec::new();
            for (index, (title, run)) in buttons.iter().enumerate() {
                let kind = if index == 0 {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Secondary
                };
                let view = PebbleButton::new(
                    mtm,
                    kind,
                    ButtonContent {
                        label: title.clone(),
                        ..ButtonContent::default()
                    },
                );
                view.set_surface(Surface::Paper);
                view.set_index(index);
                let size = NSSize::new(view.fitting_width(), kind.view_height());
                if index > 0 {
                    row += BUTTON_GAP;
                }
                view.setFrame(NSRect::new(
                    NSPoint::new(MARGIN + PAD_X + row, MARGIN + TAIL + PAD_Y),
                    size,
                ));
                row += size.width;
                tallest = tallest.max(size.height);
                self.view.addSubview(&view);
                made.push(Button {
                    title: title.clone(),
                    view,
                    run: Rc::clone(run),
                });
            }
            if !made.is_empty() {
                laid.body.width = laid.body.width.max((row + 2.0 * PAD_X).ceil());
                laid.body.height += (tallest + BUTTON_GAP).ceil();
            }
            self.view.ivars().buttons.replace(made);
            self.ivars_set(laid, None);
            *self.text.borrow_mut() = text.to_string();
            let value = NSString::from_str(text);
            // SAFETY: a static text's value is a string.
            unsafe { self.view.setAccessibilityValue(Some(&value as &AnyObject)) };
        }
        self.follow(tip, screen);
        if fresh {
            self.view.dress(self.in_view(from));
            // The buttons come with the words.
            if from.is_some() && !motion::reduced() {
                for button in self.view.ivars().buttons.borrow().iter() {
                    if let Some(layer) = button.view.layer() {
                        fade_in(&layer, WORDS_AFTER);
                    }
                }
            }
        }
        fresh
    }

    /// Takes its buttons away; true when it had some.
    fn clear_buttons(&self) -> bool {
        let buttons = self.view.ivars().buttons.take();
        let had = !buttons.is_empty();
        for button in buttons {
            button.view.removeFromSuperview();
        }
        had
    }

    /// Says `text` with a row of `buttons` under it (an answer's start
    /// and its way to the big window): only the buttons take a click;
    /// `announce` tells VoiceOver now.
    pub fn offer(
        &self,
        text: &str,
        tip: NSPoint,
        screen: NSRect,
        buttons: &[Choice],
        announce: bool,
    ) {
        self.set_asking(text, tip, screen, buttons);
        if self.panel.ignoresMouseEvents() {
            self.panel.setIgnoresMouseEvents(false);
        }
        if announce {
            self.announce(text);
        }
        if !self.shown.get() {
            self.come_out();
        }
    }

    /// Tells VoiceOver `text` now, whatever is shown.
    pub fn tell(&self, text: &str) {
        self.announce(text);
    }

    /// Keeps the tail at `tip` as the creature moves.
    pub fn follow(&self, tip: NSPoint, screen: NSRect) {
        let size = match self.view.ivars().drawn.borrow().layout.as_ref() {
            Some(layout) => layout.body,
            None => return,
        };
        let (frame, inside) = place(tip, size, screen);
        let old = self.panel.frame();
        let resized = old.size != frame.size;
        if resized {
            self.panel.setFrame_display(frame, false);
            self.view
                .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), frame.size));
        } else if (old.origin.x - frame.origin.x).abs() >= 0.5
            || (old.origin.y - frame.origin.y).abs() >= 0.5
        {
            self.panel.setFrameOrigin(frame.origin);
        }
        let mut drawn = self.view.ivars().drawn.borrow_mut();
        let moved = (drawn.tip.x - inside.x).abs() >= 0.5 || (drawn.tip.y - inside.y).abs() >= 0.5;
        if moved {
            drawn.tip = inside;
        }
        drop(drawn);
        if moved || resized {
            self.view.dress(None);
        }
    }

    /// Fades out, then leaves the screen.
    pub fn hide(&self) {
        if !self.shown.replace(false) {
            return;
        }
        let generation = self.generation.get() + 1;
        self.generation.set(generation);
        let duration = if motion::reduced() {
            spring::REDUCED_FADE
        } else {
            FADE_OUT
        };
        let panel = self.panel.clone();
        let fading = panel.clone();
        let changes = RcBlock::new(move |context: NonNull<NSAnimationContext>| {
            // SAFETY: AppKit passes the live context of this group.
            unsafe { context.as_ref() }.setDuration(duration);
            fading.animator().setAlphaValue(0.0);
        });
        let current = Rc::clone(&self.generation);
        let done = RcBlock::new(move || {
            if current.get() == generation {
                panel.orderOut(None);
            }
        });
        NSAnimationContext::runAnimationGroup_completionHandler(&changes, Some(&done));
    }

    /// Its window's frame on screen.
    pub fn frame(&self) -> NSRect {
        self.panel.frame()
    }

    /// Whether it is out (or coming out).
    pub fn is_shown(&self) -> bool {
        self.shown.get()
    }

    /// What it says now ("" before the first time).
    pub fn text(&self) -> String {
        self.text.borrow().clone()
    }

    /// Hidden from screen sharing, as every Wibble window.
    pub fn set_shielded(&self, on: bool) {
        privacy::shield(&self.panel, on);
    }

    /// Its content view, for snapshots.
    pub fn view(&self) -> &NSView {
        &self.view
    }

    /// What it shows next: `laid`, as its words, or as the room for the
    /// dots and the lines of what is being done (`typing`).
    fn ivars_set(&self, laid: Layout, typing: Option<Vec<String>>) {
        let mut drawn = self.view.ivars().drawn.borrow_mut();
        drawn.layout = Some(laid);
        drawn.typing = typing;
    }

    fn come_out(&self) {
        self.shown.set(true);
        self.generation.set(self.generation.get() + 1);
        let reduced = motion::reduced();
        self.panel.setAlphaValue(0.0);
        self.panel.orderFrontRegardless();
        let duration = if reduced {
            spring::REDUCED_FADE
        } else {
            FADE_IN
        };
        let panel = self.panel.clone();
        let changes = RcBlock::new(move |context: NonNull<NSAnimationContext>| {
            // SAFETY: AppKit passes the live context of this group.
            unsafe { context.as_ref() }.setDuration(duration);
            panel.animator().setAlphaValue(1.0);
        });
        NSAnimationContext::runAnimationGroup_completionHandler(&changes, None);
        // It grows out of its tail, rising from it, a little past its size.
        if !reduced && let Some(layer) = self.view.layer() {
            let length = flourish::grow_length();
            let mut transforms = keyframes::sample_with(length, |t| self.grown(&layer, Some(t)));
            if let Some(last) = transforms.last_mut() {
                *last = self.grown(&layer, None);
            }
            CATransaction::begin();
            CATransaction::setDisableActions(true);
            keyframes::play_transforms(&layer, &transforms, length);
            CATransaction::commit();
        }
    }

    /// Its transform `t` seconds into coming out (`flourish::grow_at`):
    /// scaled about its tail's tip, that far below where it rests.
    fn grown(&self, layer: &CALayer, t: Option<f64>) -> CATransform3D {
        let (scale, rise, _) = t.map_or((1.0, 0.0, 1.0), flourish::grow_at);
        let frame = self.view.frame();
        let tip = self.view.ivars().drawn.borrow().tip;
        let anchor = NSPoint::new(frame.origin.x + tip.x, frame.origin.y + tip.y);
        let position = layer.position();
        let mut transform =
            opening::transform((scale, scale), anchor, NSPoint::new(position.x, position.y));
        transform.m42 -= rise as CGFloat;
        transform
    }

    /// Tells VoiceOver `text` now, without moving its cursor.
    fn announce(&self, text: &str) {
        let words = NSString::from_str(text);
        // SAFETY: AppKit's notification and key constants are immutable statics.
        let (note, key) = unsafe {
            (
                NSAccessibilityAnnouncementRequestedNotification,
                NSAccessibilityAnnouncementKey,
            )
        };
        let info: Retained<NSDictionary<NSString, AnyObject>> =
            NSDictionary::from_slices(&[key], &[&*words as &AnyObject]);
        // SAFETY: the element is a live view; the user info holds a string
        // under the announcement key, as AppKit wants.
        unsafe {
            NSAccessibilityPostNotificationWithUserInfo(&self.view, note, Some(&info));
        }
    }
}

/// Has VoiceOver say `text` now, from `view` (an answer shown in Talk or
/// in the pocket's chat, which VoiceOver would not read by itself).
pub fn announce(view: &NSView, text: &str) {
    let words = NSString::from_str(text);
    // SAFETY: AppKit's notification and key constants are immutable statics.
    let (note, key) = unsafe {
        (
            NSAccessibilityAnnouncementRequestedNotification,
            NSAccessibilityAnnouncementKey,
        )
    };
    let info: Retained<NSDictionary<NSString, AnyObject>> =
        NSDictionary::from_slices(&[key], &[&*words as &AnyObject]);
    // SAFETY: the element is a live view; the user info holds a string
    // under the announcement key, as AppKit wants.
    unsafe {
        NSAccessibilityPostNotificationWithUserInfo(view, note, Some(&info));
    }
}

/// The floating elevation the bubble sits at, for the docs and tests.
pub const ELEVATION: Elevation = Elevation::Floating;

#[cfg(test)]
mod tests {
    use super::*;

    /// Seven points a letter.
    fn letters(text: &str) -> f64 {
        text.chars().count() as f64 * 7.0
    }

    #[test]
    fn a_short_text_fits_on_one_line_a_long_one_wraps() {
        let short = layout("Back online!", 21.0, letters);
        assert_eq!(short.lines, ["Back online!"]);
        assert_eq!(
            short.body,
            CGSize::new(12.0 * 7.0 + 2.0 * PAD_X, 21.0 + 2.0 * PAD_Y)
        );
        let long = layout(
            "Your Mac has been sprinting for a while. A little break, maybe?",
            21.0,
            letters,
        );
        assert!(long.lines.len() >= 2, "{:?}", long.lines);
        assert!(long.body.width <= TEXT_WIDTH + 2.0 * PAD_X);
    }

    #[test]
    fn an_answer_keeps_its_paragraphs_line_breaks_and_lists() {
        let text = "Two things.\n\nFirst **this**, then `that`.\nAnd a [link](https://x.y).\n\n- One\n- Two\n3. Three";
        let laid = layout(text, 20.0, letters);
        assert_eq!(
            laid.lines,
            [
                "Two things.",
                "First this, then that.",
                "And a link.",
                "•",
                "One",
                "•",
                "Two",
                "3.",
                "Three"
            ]
        );
        // A blank line: half a line more; a single line break: none.
        let tops: Vec<f64> = laid.at.iter().map(|(_, y)| *y).collect();
        assert_eq!(
            tops,
            [0.0, 30.0, 50.0, 80.0, 80.0, 100.0, 100.0, 120.0, 120.0]
        );
        // A list item's words hang past the widest mark, its mark at 0.
        let hang = letters("3.") + ITEM_GAP;
        assert_eq!(laid.at[3].0, 0.0);
        assert_eq!(laid.at[4].0, hang);
        assert_eq!(laid.at[8].0, hang);
        assert_eq!(laid.body.height, (140.0 + 2.0 * PAD_Y).ceil());
        // Several paragraphs: the wide bubble.
        assert!(laid.body.width <= WIDE_WIDTH + 2.0 * PAD_X);
    }

    #[test]
    fn a_short_text_stays_compact_a_longer_one_gets_wider() {
        let short = layout("Back online!", 21.0, letters);
        assert!(short.body.width <= TEXT_WIDTH + 2.0 * PAD_X);
        // Four lines or more at the compact width: the wide one.
        let long = "Your Mac has been sprinting for a while now, the fans are up and the battery goes down fast. A little break, maybe, before the next build?";
        let compact = lay(&blocks(long), TEXT_WIDTH, 21.0, &letters);
        assert!(compact.lines.len() > COMPACT_LINES);
        let laid = layout(long, 21.0, letters);
        assert!(laid.lines.len() < compact.lines.len());
        assert!(laid.body.width > TEXT_WIDTH + 2.0 * PAD_X);
        assert!(laid.body.width <= WIDE_WIDTH + 2.0 * PAD_X);
        // A long item wraps under its own words, not under its mark.
        let list = layout(&format!("- {}", "word ".repeat(30)), 20.0, letters);
        assert!(list.lines.len() > 2);
        assert!(
            list.at[1..]
                .iter()
                .all(|(x, _)| *x == letters("•") + ITEM_GAP)
        );
    }

    #[test]
    fn the_bubble_holds_ten_lines_and_never_code_or_a_table() {
        assert!(!too_long_with(
            "Here you go.\n\n- One\n- Two\n- Three",
            letters
        ));
        assert!(too_long_with(&"word ".repeat(200), letters));
        assert!(too_long_with("Run this:\n```\nls\n```", letters));
        assert!(too_long_with("| a | b |\n| 1 | 2 |", letters));
        // Ten lines hold, eleven do not.
        let ten = ["Line"; 10].join("\n");
        assert!(!too_long_with(&ten, letters));
        assert!(too_long_with(&format!("{ten}\nLine"), letters));
    }

    #[test]
    fn the_typing_dots_sit_in_a_bubble_as_tall_as_one_line_and_make_room_for_a_note() {
        let alone = typing_body(0.0, 0, 21.0, 17.0);
        assert_eq!(
            alone,
            CGSize::new((dots_width() + 2.0 * PAD_X).ceil(), 21.0 + 2.0 * PAD_Y)
        );
        // A one-line answer is no shorter: the answer grows out of it.
        assert_eq!(alone.height, layout("Hi!", 21.0, letters).body.height);
        let note = typing_body(120.0, 1, 21.0, 17.0);
        assert_eq!(note.width, alone.width + NOTE_GAP + 120.0);
        assert_eq!(note.height, alone.height);
        // A note on two lines makes it taller.
        assert!(typing_body(120.0, 2, 21.0, 17.0).height > alone.height);
    }

    #[test]
    fn the_bubble_points_at_its_tip_and_stays_on_screen() {
        let screen = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1000.0, 800.0));
        let body = CGSize::new(120.0, 40.0);
        let (frame, inside) = place(NSPoint::new(500.0, 300.0), body, screen);
        assert_eq!(frame.origin.x + inside.x, 500.0);
        assert_eq!(frame.origin.y + inside.y, 300.0);
        assert_eq!(inside.y, MARGIN);
        assert_eq!(frame.origin.x + frame.size.width / 2.0, 500.0);
        // Near the left edge it slides right, its tail still on the head.
        let (frame, inside) = place(NSPoint::new(20.0, 300.0), body, screen);
        assert!(frame.origin.x + MARGIN >= EDGE);
        assert_eq!(frame.origin.x + inside.x, 20.0);
        // Under the top edge it stays below it.
        let (frame, _) = place(NSPoint::new(500.0, 790.0), body, screen);
        assert!(frame.origin.y + frame.size.height - MARGIN <= 800.0 - EDGE + 0.5);
    }
}
