//! A card's panel, open in place in the pocket, drawn from a module's
//! `Panel`: the card's `paper` pebble grown to the pocket's area, a
//! header (a back chevron, the module's name, a small Settings link at
//! its end), then the blocks top down, scrolling inside when long.
//!
//! The pebble is laid out at its final size and only its frame moves
//! while it grows (`grow`): what it holds stays pinned to its top left,
//! clipped by it, so it shows more of itself as it grows. A new render of
//! the same shapes updates the views in place (the timer's figure each
//! second keeps its buttons under the pointer, the note keeps its caret).
//! To VoiceOver the panel is a group named after the module.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityStaticTextRole, NSBorderType, NSScrollView, NSScrollerStyle,
    NSView,
};
use objc2_core_foundation::CGPoint;
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CACurrentMediaTime, CALayer, CATransaction};

use super::clips::ClipsView;
use super::cup::CupBlock;
use super::daily::{ChecksBlock, DayBlock, DialBlock, PaceBlock};
use super::grow::Pose;
use super::mac_views::{
    BarsBlock, BusiestBlock, CapacityBlock, ChargeBlock, ChipsBlock, FlowsBlock, PulseBlock,
};
use super::monitor::{GraphBlock, MetersBlock, SharesBlock};
use super::note_sheet::{self, NoteView};
use super::sentence::{PromptBlock, SentencesBlock};
use super::stall::StallView;
use crate::module::{Block, CardAction, ControlKey, Fact, Input, Panel, Row, Value};
use crate::ui::design::elevation::Elevation;
use crate::ui::design::icons::Icon;
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::{PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::{Role, TextStyle};
use crate::ui::design::views::skin;
use crate::ui::design::views::{
    ButtonContent, ButtonKind, Choice, ChoiceKind, ChoiceOption, Paragraph, Pebble, PebbleButton,
    Surface, Toggle,
};
use crate::ui::design::{flourish, keyframes, motion, spring};
use crate::ui::settings_page::SendInput;
use crate::ui::settings_page::text_box::TextBox;
use crate::ui::terrarium::click::ClickView;
use crate::ui::top_down::TopDownView;

/// From the panel's edge to what it holds, on the sides and at the bottom.
const PAD: f64 = space::CARD_PADDING;
/// Above the header, and the header's height (a small button's).
const TOP: f64 = space::M;
const HEADER: f64 = space::MIN_HIT;
/// Under the header, and between two blocks.
const HEADER_GAP: f64 = space::M;
pub(super) const BLOCK_GAP: f64 = space::M;
/// How much of what comes next shows under a panel cut short: the gap to
/// it and the top of it.
const PEEK: f64 = 34.0;
/// What shows of the first thing under a heading that comes next.
const PEEK_UNDER: f64 = 20.0;
/// Between the header's back pebble and the title.
const TITLE_GAP: f64 = space::XS;
/// Between two buttons, two rows of buttons, two rows of a list.
const BUTTON_GAP: f64 = 6.0;
const ROW_GAP: f64 = 6.0;
/// Inside a row of a list, on its sides and above and under its text.
const ROW_PAD_X: f64 = space::M;
pub(super) const ROW_PAD_Y: f64 = 9.0;
/// Between a row's text and its buttons.
const ROW_TEXT_GAP: f64 = space::L;
/// Between two readings of a block of facts, and between a reading's
/// name and its value on one line.
const FACT_GAP: f64 = 6.0;
const FACT_SPLIT: f64 = space::M;
/// Under a heading, before what it names.
const LABEL_GAP: f64 = space::XS;
/// Between "Saved" and the Settings link, in the header.
const SAVED_GAP: f64 = space::S;
/// The figure's line, its steppers' room from it, and the gap above the
/// main button.
const FIGURE_LINE: f64 = 40.0;
const STEPPER_GAP: f64 = space::L;
const MAIN_GAP: f64 = space::M;
/// Between the figure and its caption.
const CAPTION_GAP: f64 = space::XXS;

/// The figure of a timer: Bricolage's tabular figures (plain zeros, not
/// a code font's), large but not a poster.
fn figure_style() -> TextStyle {
    TextStyle {
        tabular: true,
        ..Role::Display.style().size(36.0, FIGURE_LINE)
    }
}

/// The widest figure a timer shows ("120:00"): its steppers keep their
/// place as it counts.
const WIDEST_FIGURE: &str = "000:00";

/// The header's title: sentence case, medium weight.
fn title_style() -> TextStyle {
    Role::Title.style().weight(500.0)
}

/// A heading inside the panel: small, sentence case, medium weight.
fn label_style() -> TextStyle {
    Role::Small.style().weight(500.0)
}

/// The words the panel's own controls say.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Words {
    /// The back pebble, to VoiceOver and in its tooltip.
    pub back: String,
    /// The link to the module's settings.
    pub settings: String,
    /// Under the editor once what was written is kept.
    pub saved: String,
}

/// What decides a block's views: the same shapes are updated in place.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum BlockShape {
    Editor(ControlKey),
    Rows(Vec<(ControlKey, bool, usize)>),
    Figure(bool, bool, bool),
    Buttons(usize),
    Facts(usize),
    Label,
    Say,
    Empty,
    Graph(bool),
    Meters(Vec<bool>),
    Shares(usize),
    Cup,
    Segments(Vec<String>),
    Switch(bool),
    Sentences(Vec<SentenceShape>),
    Prompt(usize),
    Pulse,
    Bars(usize),
    Busiest(usize),
    Charge,
    Chips(usize),
    Flows,
    Capacity,
    Checks(Vec<ControlKey>),
    Day(usize, usize),
    Dial(bool, bool, bool),
    Pace(usize, bool),
    Note(ControlKey),
    Clips(usize, bool),
    Stall(Vec<ControlKey>, usize),
}

/// What decides a sentence's views: its key, whether it is being made,
/// whether it has a cross, and its pieces (a run of words as its text, a
/// pill as whether it has its steppers).
pub(super) type SentenceShape = (ControlKey, bool, bool, Vec<PieceShape>);
pub(super) type PieceShape = Result<String, (bool, bool)>;

pub(super) fn shape(block: &Block) -> BlockShape {
    match block {
        Block::Editor { key, .. } => BlockShape::Editor(*key),
        Block::Rows(rows) => BlockShape::Rows(
            rows.iter()
                .map(|row| (row.key, row.detail.is_some(), shown_buttons(row).len()))
                .collect(),
        ),
        Block::Figure {
            less, more, main, ..
        } => BlockShape::Figure(less.is_some(), more.is_some(), main.is_some()),
        Block::Buttons(buttons) => BlockShape::Buttons(buttons.len()),
        Block::Facts(facts) => BlockShape::Facts(facts.len()),
        Block::Label(_) => BlockShape::Label,
        Block::Say(_) => BlockShape::Say,
        Block::Empty(_) => BlockShape::Empty,
        Block::Graph(graph) => BlockShape::Graph(graph.icon.is_some()),
        Block::Meters(meters) => {
            BlockShape::Meters(meters.iter().map(|meter| meter.icon.is_some()).collect())
        }
        Block::Shares(shares) => BlockShape::Shares(shares.len()),
        Block::Cup(_) => BlockShape::Cup,
        Block::Segments { options, .. } => BlockShape::Segments(options.clone()),
        Block::Switch { note, .. } => BlockShape::Switch(note.is_some()),
        Block::Sentences(sentences) => BlockShape::Sentences(
            sentences
                .iter()
                .map(|sentence| {
                    let pieces = sentence
                        .pieces
                        .iter()
                        .map(|piece| match piece {
                            crate::module::Piece::Words(text) => Ok(text.clone()),
                            crate::module::Piece::Pill { less, more, .. } => {
                                Err((less.is_some(), more.is_some()))
                            }
                        })
                        .collect();
                    (
                        sentence.key,
                        sentence.draft,
                        sentence.remove.is_some(),
                        pieces,
                    )
                })
                .collect(),
        ),
        Block::Prompt { suggestions, .. } => BlockShape::Prompt(suggestions.len()),
        Block::Pulse(_) => BlockShape::Pulse,
        Block::Bars(bars) => BlockShape::Bars(bars.len()),
        Block::Busiest(shares) => BlockShape::Busiest(shares.len()),
        Block::Charge(_) => BlockShape::Charge,
        Block::Chips(chips) => BlockShape::Chips(chips.len()),
        Block::Flows(_) => BlockShape::Flows,
        Block::Capacity(_) => BlockShape::Capacity,
        Block::Checks(checks) => BlockShape::Checks(checks.iter().map(|c| c.key).collect()),
        Block::Day(day) => BlockShape::Day(day.hours.len(), day.events.len()),
        Block::Dial(dial) => BlockShape::Dial(
            dial.less.is_some(),
            dial.more.is_some(),
            dial.main.is_some(),
        ),
        Block::Pace(pace) => BlockShape::Pace(pace.windows.len(), pace.legend.is_some()),
        Block::Note(note) => BlockShape::Note(note.key),
        Block::Clips(clips) => BlockShape::Clips(clips.others.len(), clips.note.is_some()),
        Block::Stall(stall) => BlockShape::Stall(
            stall.tiles.iter().map(|tile| tile.show.key).collect(),
            stall.actions.len(),
        ),
    }
}

fn shown_buttons(row: &Row) -> &[CardAction] {
    &row.buttons[..row.buttons.len().min(Row::MAX_BUTTONS)]
}

/// One row of a list: a quiet pebble with its texts and buttons.
pub(super) struct RowView {
    pub(super) pebble: Retained<Pebble>,
    pub(super) title: Retained<Paragraph>,
    pub(super) detail: Option<Retained<Paragraph>>,
    buttons: Vec<Retained<PebbleButton>>,
}

pub(super) enum BlockView {
    Editor(Retained<TextBox>),
    Rows(Vec<RowView>),
    Figure {
        figure: Retained<Paragraph>,
        /// The figure a roll takes away, under it, shown only while it
        /// goes.
        was: Retained<Paragraph>,
        caption: Retained<Paragraph>,
        less: Option<Retained<PebbleButton>>,
        more: Option<Retained<PebbleButton>>,
        main: Option<Retained<PebbleButton>>,
    },
    Buttons(Vec<Retained<PebbleButton>>),
    /// One quiet pebble, a name and a value a line.
    Facts {
        pebble: Retained<Pebble>,
        lines: Vec<(Retained<Paragraph>, Retained<Paragraph>)>,
    },
    Label(Retained<Paragraph>),
    Say(Retained<Paragraph>),
    Empty(Retained<Paragraph>),
    Graph(GraphBlock),
    Meters(MetersBlock),
    Shares(SharesBlock),
    Cup(CupBlock),
    Segments(Retained<Choice>),
    /// A line with its switch: the whole line flips it.
    Switch {
        pebble: Retained<Pebble>,
        title: Retained<Paragraph>,
        note: Option<Retained<Paragraph>>,
        toggle: Retained<Toggle>,
        click: Retained<ClickView>,
    },
    Sentences(SentencesBlock),
    Prompt(PromptBlock),
    Pulse(PulseBlock),
    Bars(BarsBlock),
    Busiest(BusiestBlock),
    Charge(ChargeBlock),
    Chips(ChipsBlock),
    Flows(FlowsBlock),
    Capacity(CapacityBlock),
    Checks(Rc<ChecksBlock>),
    Day(DayBlock),
    Dial(DialBlock),
    Pace(PaceBlock),
    Note(Rc<NoteView>),
    Clips(ClipsView),
    Stall(StallView),
}

impl BlockView {
    /// Every view of the block, to add or take away.
    pub(super) fn views(&self) -> Vec<Retained<NSView>> {
        let mut views: Vec<Retained<NSView>> = Vec::new();
        let push_button = |button: &Retained<PebbleButton>, views: &mut Vec<_>| {
            views.push(Retained::into_super(button.clone()));
        };
        match self {
            BlockView::Editor(field) => views.push(Retained::into_super(field.clone())),
            BlockView::Rows(rows) => {
                for row in rows {
                    views.push(Retained::into_super(row.pebble.clone()));
                }
            }
            BlockView::Figure {
                figure,
                was,
                caption,
                less,
                more,
                main,
            } => {
                views.push(Retained::into_super(was.clone()));
                views.push(Retained::into_super(figure.clone()));
                views.push(Retained::into_super(caption.clone()));
                for button in [less, more, main].into_iter().flatten() {
                    push_button(button, &mut views);
                }
            }
            BlockView::Buttons(buttons) => {
                for button in buttons {
                    push_button(button, &mut views);
                }
            }
            BlockView::Facts { pebble, .. } => views.push(Retained::into_super(pebble.clone())),
            BlockView::Label(text) | BlockView::Say(text) | BlockView::Empty(text) => {
                views.push(Retained::into_super(text.clone()));
            }
            BlockView::Graph(graph) => views.push(Retained::into_super(graph.pebble.clone())),
            BlockView::Meters(meters) => views.extend(meters.views()),
            BlockView::Shares(shares) => views.push(Retained::into_super(shares.pebble.clone())),
            BlockView::Cup(cup) => views.push(cup.view.clone()),
            BlockView::Segments(choice) => views.push(Retained::into_super(choice.clone())),
            BlockView::Switch { pebble, .. } => views.push(Retained::into_super(pebble.clone())),
            BlockView::Sentences(sentences) => views.extend(sentences.views()),
            BlockView::Prompt(prompt) => views.extend(prompt.views()),
            BlockView::Pulse(block) => views.push(Retained::into_super(block.holder.clone())),
            BlockView::Bars(block) => views.push(Retained::into_super(block.holder.clone())),
            BlockView::Busiest(block) => views.push(Retained::into_super(block.holder.clone())),
            BlockView::Charge(block) => views.push(Retained::into_super(block.holder.clone())),
            BlockView::Chips(block) => views.push(Retained::into_super(block.holder.clone())),
            BlockView::Flows(block) => views.push(Retained::into_super(block.holder.clone())),
            BlockView::Capacity(block) => views.push(Retained::into_super(block.holder.clone())),
            BlockView::Checks(checks) => views.push(Retained::into_super(checks.view.clone())),
            BlockView::Day(day) => views.push(Retained::into_super(day.view.clone())),
            BlockView::Dial(dial) => views.push(Retained::into_super(dial.view.clone())),
            BlockView::Pace(pace) => views.push(Retained::into_super(pace.view.clone())),
            BlockView::Note(note) => views.extend(note.views()),
            BlockView::Clips(clips) => views.extend(clips.views()),
            BlockView::Stall(stall) => views.extend(stall.views()),
        }
        views
    }
}

/// The last press of a panel's buttons: when, and whether it should send
/// its figure up (any press but `-`).
type Pressed = Rc<Cell<Option<(f64, bool)>>>;

/// Sends `action`'s press to `module`, while it can be used, and keeps
/// it in `pressed`.
fn wire(
    button: &PebbleButton,
    module: &'static str,
    action: &CardAction,
    send: &SendInput,
    pressed: &Pressed,
) {
    let (key, enabled, send) = (action.key, action.enabled, send.clone());
    let (pressed, up) = (Rc::clone(pressed), action.icon != Some(Icon::Minus));
    button.set_action(move || {
        if enabled {
            pressed.set(Some((CACurrentMediaTime(), up)));
            send(
                module,
                Input {
                    key,
                    value: Value::Press,
                },
            );
        }
    });
}

/// `figure` rolling in from below (`up`) or above, a press having
/// changed it (`flourish::roll_at`); nothing with Reduce Motion.
/// The old one, `was` (laid where it was, its text set), goes the other
/// way from `from`, its offset (top-down) and opacity as it was shown.
fn roll(figure: &Paragraph, was: &Paragraph, from: (f64, f64), up: bool) {
    let Some(layer) = figure.layer().filter(|_| !motion::reduced()) else {
        return;
    };
    let length = flourish::roll_length();
    // The panel is drawn top-down: below is further down.
    let mut dys = keyframes::sample(length, |t| -flourish::roll_at(up, t).0);
    let mut alphas = keyframes::sample(length, |t| flourish::roll_at(up, t).1);
    if let (Some(dy), Some(alpha)) = (dys.last_mut(), alphas.last_mut()) {
        (*dy, *alpha) = (0.0, 1.0);
    }
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    keyframes::play_numbers(&layer, "transform.translation.y", &dys, length);
    keyframes::play_numbers(&layer, "opacity", &alphas, length);
    if let Some(layer) = was.layer() {
        let out = flourish::ROLL_OUT;
        let from = (-from.0, from.1);
        let mut dys = keyframes::sample(out, |t| -flourish::leave_at(up, from, t).0);
        let alphas = keyframes::sample(out, |t| flourish::leave_at(up, from, t).1);
        if let Some(dy) = dys.last_mut() {
            *dy = 0.0;
        }
        keyframes::play_numbers(&layer, "transform.translation.y", &dys, out);
        keyframes::play_numbers(&layer, "opacity", &alphas, out);
    }
    CATransaction::commit();
}

/// Lays `was` where `figure` is, showing `figure`'s text as it is now: the
/// figure a roll takes away. Its offset (top-down) and opacity as shown.
fn keep_was(figure: &Paragraph, was: &Paragraph) -> (f64, f64) {
    let shown = figure.layer().map_or((0.0, 1.0), |layer| {
        (
            spring::current(&layer, "transform.translation.y").unwrap_or(0.0),
            spring::current(&layer, "opacity").unwrap_or(1.0),
        )
    });
    let frame = figure.frame();
    was.set_text(&figure.text());
    was.fit(frame.size.width);
    was.setFrame(frame);
    shown
}

/// `figure` `t` seconds into a roll (`up` or down), or at rest with `None`;
/// the figure it shows on the first pose goes as the old one, `was`. Its
/// opacity is set on the view as well: an offscreen drawing leaves its
/// layer's out.
fn pose_roll(figure: &Paragraph, was: &Paragraph, up: bool, t: Option<f64>) {
    let (dy, alpha) = t.map_or((0.0, 1.0), |t| flourish::roll_at(up, t));
    let (gone, faded) = match t {
        Some(t) => {
            if was.text().is_empty() {
                keep_was(figure, was);
            }
            flourish::leave_at(up, (0.0, 1.0), t)
        }
        None => {
            was.set_text("");
            (0.0, 0.0)
        }
    };
    for (view, dy, alpha) in [(figure, dy, alpha), (was, gone, faded)] {
        if let Some(layer) = view.layer() {
            spring::set(&layer, "transform.translation.y", -dy);
            spring::set(&layer, "opacity", alpha);
        }
        view.setAlphaValue(alpha);
    }
}

/// `button` showing `action` (its title, or its icon alone), sized to it.
pub(super) fn dress(button: &PebbleButton, action: &CardAction) {
    let content = ButtonContent {
        label: if action.icon.is_some() {
            String::new()
        } else {
            action.title.clone()
        },
        icon: action.icon,
        count: None,
    };
    button.set_content(content);
    button.set_spoken(Some(&action.title));
    button.setToolTip(
        action
            .icon
            .is_some()
            .then(|| NSString::from_str(&action.title))
            .as_deref(),
    );
    button.set_enabled(action.enabled);
    let height = button.frame().size.height;
    button.setFrameSize(NSSize::new(button.fitting_width(), height));
}

/// A button of `kind` for `action`; an icon shows alone, in a pebble about
/// as wide as it is high.
pub(super) fn button(
    mtm: MainThreadMarker,
    kind: ButtonKind,
    action: &CardAction,
) -> Retained<PebbleButton> {
    let button = PebbleButton::new(mtm, kind, ButtonContent::default());
    if action.icon.is_some() {
        button.set_compact(true);
    }
    button.setFrameSize(NSSize::new(80.0, kind.view_height()));
    dress(&button, action);
    button
}

fn paragraph(
    mtm: MainThreadMarker,
    text: &str,
    style: TextStyle,
    color: Token,
) -> Retained<Paragraph> {
    Paragraph::new(mtm, text, style, color, true)
}

pub struct PanelView {
    mtm: MainThreadMarker,
    module: &'static str,
    /// The pebble, in the case (y-up): what grows.
    pub sheet: Retained<Pebble>,
    /// Clips what it holds to the pebble while it grows.
    clip: Retained<NSView>,
    /// The header and the blocks, at the panel's final size, pinned to
    /// the pebble's top left.
    content: Retained<TopDownView>,
    back: Retained<PebbleButton>,
    title: Retained<Paragraph>,
    /// "Saved", in the header before the Settings link, once the editor
    /// kept what was written.
    saved: Retained<Paragraph>,
    settings: Retained<PebbleButton>,
    scroll: Retained<NSScrollView>,
    document: Retained<TopDownView>,
    blocks: RefCell<Vec<BlockView>>,
    panel: RefCell<Panel>,
    send: RefCell<SendInput>,
    words: RefCell<Words>,
    /// Its size once open, and the size it is laid out for now.
    size: Cell<NSSize>,
    laid: Cell<NSSize>,
    /// Where the blocks may be cut by the bottom of a panel too short for
    /// them: between two blocks or two rows, never under a heading.
    cuts: RefCell<Vec<f64>>,
    /// Where each heading ends, from the top of the blocks.
    headings: RefCell<Vec<f64>>,
    /// The card's texts it grows out of, carried in its top corner.
    ghost: RefCell<Option<Retained<CALayer>>>,
    /// The fill and corners of the card it grows out of.
    card: Cell<Option<(Token, Radii)>>,
    /// The last press of its buttons, until a new figure rolls in for it.
    pressed: Pressed,
}

impl PanelView {
    /// `panel` of `module`: its controls send through `send`, the back
    /// pebble calls `back`, the Settings link `settings`.
    pub fn new(
        mtm: MainThreadMarker,
        module: &'static str,
        panel: &Panel,
        words: &Words,
        send: &SendInput,
        back: Rc<dyn Fn()>,
        settings: Rc<dyn Fn()>,
    ) -> Rc<PanelView> {
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        let sheet = Pebble::new(
            mtm,
            frame,
            PebbleSize::L,
            Variant::A,
            Token::Paper,
            Elevation::Floating,
        );
        sheet.set_label(&panel.title);
        let clip = NSView::initWithFrame(NSView::alloc(mtm), frame);
        clip.setWantsLayer(true);
        if let Some(layer) = clip.layer() {
            layer.setMasksToBounds(true);
        }
        sheet.addSubview(&clip);
        let content = TopDownView::new(mtm, frame);
        content.setWantsLayer(true);
        clip.addSubview(&content);

        let back_button = PebbleButton::icon_only(mtm, Icon::Back, &words.back);
        back_button.set_action(move || back());
        content.addSubview(&back_button);
        let title = Paragraph::new(mtm, &panel.title, title_style(), Token::Ink, false);
        content.addSubview(&title);
        let saved = Paragraph::new(mtm, &words.saved, Role::Small.style(), Token::Ink2, false);
        saved.setHidden(true);
        content.addSubview(&saved);
        let settings_link = PebbleButton::small(mtm, &words.settings, None, &words.settings);
        settings_link.set_action(move || settings());
        content.addSubview(&settings_link);

        let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), frame);
        scroll.setDrawsBackground(false);
        scroll.setBorderType(NSBorderType::NoBorder);
        scroll.setHasVerticalScroller(true);
        scroll.setAutohidesScrollers(true);
        scroll.setScrollerStyle(NSScrollerStyle::Overlay);
        let document = TopDownView::new(mtm, frame);
        scroll.setDocumentView(Some(&document));
        content.addSubview(&scroll);

        let view = Rc::new(PanelView {
            mtm,
            module,
            sheet,
            clip,
            content,
            back: back_button,
            title,
            saved,
            settings: settings_link,
            scroll,
            document,
            blocks: RefCell::new(Vec::new()),
            panel: RefCell::new(panel.clone()),
            send: RefCell::new(send.clone()),
            words: RefCell::new(words.clone()),
            size: Cell::new(NSSize::new(0.0, 0.0)),
            laid: Cell::new(NSSize::new(0.0, 0.0)),
            cuts: RefCell::new(Vec::new()),
            headings: RefCell::new(Vec::new()),
            ghost: RefCell::new(None),
            card: Cell::new(None),
            pressed: Rc::new(Cell::new(None)),
        });
        view.build();
        view
    }

    /// The module whose panel it is.
    pub fn module(&self) -> &'static str {
        self.module
    }

    /// The same panel again with what it says now: in place when its
    /// blocks have the same shapes, else built anew. True when its height
    /// may have changed.
    pub fn update(&self, panel: &Panel, send: &SendInput) -> bool {
        self.send.replace(send.clone());
        if *self.panel.borrow() == *panel {
            return false;
        }
        let same = {
            let old = self.panel.borrow();
            old.blocks.len() == panel.blocks.len()
                && old
                    .blocks
                    .iter()
                    .zip(&panel.blocks)
                    .all(|(a, b)| shape(a) == shape(b))
        };
        let old_shapes: Vec<BlockShape> = self.panel.borrow().blocks.iter().map(shape).collect();
        self.title.set_text(&panel.title);
        self.sheet.set_label(&panel.title);
        self.panel.replace(panel.clone());
        if same {
            self.refresh();
        } else {
            self.dress_sheet();
            self.rebuild(&old_shapes);
        }
        true
    }

    /// Built again after a change of shape, keeping the views of every
    /// block whose shape held (in order): a graph already drawn does not
    /// play its entry again because a block came or went beside it (the
    /// apps busy now, a word about the heat).
    fn rebuild(&self, old_shapes: &[BlockShape]) {
        let keyboard = self.keyboard_at();
        let mut old: Vec<Option<BlockView>> = self.blocks.take().into_iter().map(Some).collect();
        let panel = self.panel.borrow().clone();
        let mut cursor = 0;
        let mut made = Vec::with_capacity(panel.blocks.len());
        for block in &panel.blocks {
            let wanted = shape(block);
            let found = (cursor..old_shapes.len().min(old.len()))
                .find(|&at| old_shapes[at] == wanted && old[at].is_some());
            match found.and_then(|at| {
                cursor = at + 1;
                old[at].take()
            }) {
                Some(view) => made.push(view),
                None => {
                    let view = self.make(block);
                    for each in view.views() {
                        self.document.addSubview(&each);
                    }
                    made.push(view);
                }
            }
        }
        for view in old.into_iter().flatten() {
            for each in view.views() {
                each.removeFromSuperview();
            }
        }
        self.blocks.replace(made);
        self.refresh();
        if let Some(at) = keyboard {
            self.keyboard_back(at);
        }
    }

    /// New words for its own controls (a new language).
    pub fn restring(&self, words: &Words) {
        self.words.replace(words.clone());
        self.back.set_spoken(Some(&words.back));
        self.back.setToolTip(Some(&NSString::from_str(&words.back)));
        self.settings.set_content(ButtonContent {
            label: words.settings.clone(),
            ..ButtonContent::default()
        });
        self.settings.set_spoken(Some(&words.settings));
        let height = self.settings.frame().size.height;
        self.settings
            .setFrameSize(NSSize::new(self.settings.fitting_width(), height));
        self.saved.set_text(&words.saved);
        self.lay_out(self.laid.get());
    }

    /// The views of every block, made anew; the keyboard, if it was on
    /// one of their buttons, stays about where it was.
    fn build(&self) {
        let keyboard = self.keyboard_at();
        // The things a stall showed: made again, only new ones fall in.
        let mut shown = None;
        for block in self.blocks.take() {
            if let BlockView::Stall(stall) = &block {
                shown = Some(stall.keys().to_vec());
            }
            for view in block.views() {
                view.removeFromSuperview();
            }
        }
        self.dress_sheet();
        let panel = self.panel.borrow().clone();
        let made: Vec<BlockView> = panel.blocks.iter().map(|block| self.make(block)).collect();
        if let Some(shown) = shown {
            for block in &made {
                if let BlockView::Stall(stall) = block {
                    stall.follow(shown.clone());
                }
            }
        }
        for block in &made {
            for view in block.views() {
                self.document.addSubview(&view);
            }
        }
        self.blocks.replace(made);
        self.refresh();
        if let Some(at) = keyboard {
            self.keyboard_back(at);
        }
    }

    fn make(&self, block: &Block) -> BlockView {
        make_block(self.mtm, block)
    }

    /// What every block's views show and send, from the panel as it is.
    fn refresh(&self) {
        let panel = self.panel.borrow();
        let send = self.send.borrow().clone();
        let module = self.module;
        for (view, block) in self.blocks.borrow().iter().zip(&panel.blocks) {
            match (view, block) {
                (
                    BlockView::Editor(field),
                    Block::Editor {
                        key, value, hint, ..
                    },
                ) => {
                    field.set_value(value);
                    field.set_placeholder(hint);
                    let (key, send) = (*key, send.clone());
                    let shown = self.saved.clone();
                    field.set_save(move |text| {
                        shown.setHidden(false);
                        send(
                            module,
                            Input {
                                key,
                                value: Value::Text(text),
                            },
                        );
                    });
                    let hidden = self.saved.clone();
                    field.set_edited(move || hidden.setHidden(true));
                }
                (BlockView::Rows(rows), Block::Rows(data)) => {
                    for (row, data) in rows.iter().zip(data) {
                        row.title.set_text(&data.title);
                        if let (Some(view), Some(text)) = (&row.detail, &data.detail) {
                            view.set_text(text);
                        }
                        for (button, action) in row.buttons.iter().zip(shown_buttons(data)) {
                            dress(button, action);
                            wire(button, module, action, &send, &self.pressed);
                        }
                        let mut spoken = data.title.clone();
                        if let Some(detail) = &data.detail {
                            spoken.push_str(", ");
                            spoken.push_str(detail);
                        }
                        row.pebble.set_label(&spoken);
                    }
                }
                (
                    BlockView::Figure {
                        figure,
                        was,
                        caption,
                        less,
                        more,
                        main,
                    },
                    Block::Figure {
                        figure: text,
                        words,
                        caption: caption_text,
                        less: less_action,
                        more: more_action,
                        main: main_action,
                    },
                ) => {
                    if figure.text() != *text {
                        let rolls = self
                            .pressed
                            .take()
                            .filter(|(at, _)| CACurrentMediaTime() - at < flourish::ROLL_AFTER);
                        let from = rolls
                            .filter(|_| !motion::reduced())
                            .map(|_| keep_was(figure, was));
                        figure.set_text(text);
                        if let (Some((_, up)), Some(from)) = (rolls, from) {
                            roll(figure, was, from, up);
                        }
                    }
                    figure.setAccessibilityLabel(Some(&NSString::from_str(words)));
                    caption.set_text(caption_text);
                    for (button, action) in [
                        (less, less_action),
                        (more, more_action),
                        (main, main_action),
                    ] {
                        if let (Some(button), Some(action)) = (button, action) {
                            dress(button, action);
                            wire(button, module, action, &send, &self.pressed);
                        }
                    }
                }
                (BlockView::Buttons(buttons), Block::Buttons(actions)) => {
                    for (button, action) in buttons.iter().zip(actions) {
                        dress(button, action);
                        wire(button, module, action, &send, &self.pressed);
                    }
                }
                (BlockView::Facts { lines, .. }, Block::Facts(facts)) => {
                    for ((label, value), fact) in lines.iter().zip(facts) {
                        label.set_text(&fact.label);
                        value.set_text(&fact.value);
                        value.setAccessibilityLabel(Some(&NSString::from_str(&spoken(fact))));
                    }
                }
                (BlockView::Label(view), Block::Label(text))
                | (BlockView::Say(view), Block::Say(text))
                | (BlockView::Empty(view), Block::Empty(text)) => view.set_text(text),
                (BlockView::Graph(view), Block::Graph(graph)) => view.update(graph),
                (BlockView::Meters(view), Block::Meters(meters)) => view.update(meters),
                (BlockView::Shares(view), Block::Shares(shares)) => view.update(shares),
                (BlockView::Cup(view), Block::Cup(cup)) => {
                    view.update(cup);
                    let (key, send) = (cup.toggle.key, send.clone());
                    let on = matches!(cup.toggle.kind, crate::module::MenuKind::Switch(true));
                    view.set_action(move || {
                        send(
                            module,
                            Input {
                                key,
                                value: Value::Set(!on),
                            },
                        );
                    });
                }
                (BlockView::Segments(choice), Block::Segments { key, chosen, .. }) => {
                    if choice.selected() != *chosen {
                        choice.select(*chosen, true);
                    }
                    let (key, send) = (*key, send.clone());
                    choice.set_action(move |i| {
                        send(
                            module,
                            Input {
                                key,
                                value: Value::Pick(i),
                            },
                        );
                    });
                }
                (
                    BlockView::Switch {
                        pebble,
                        title,
                        note,
                        toggle,
                        ..
                    },
                    Block::Switch {
                        key,
                        title: text,
                        note: note_text,
                        on,
                    },
                ) => {
                    title.set_text(text);
                    if let (Some(view), Some(text)) = (note, note_text) {
                        view.set_text(text);
                    }
                    toggle.set_on(*on);
                    pebble.set_label(text);
                    let (key, send) = (*key, send.clone());
                    toggle.set_action(move |on| {
                        send(
                            module,
                            Input {
                                key,
                                value: Value::Set(on),
                            },
                        );
                    });
                }
                (BlockView::Sentences(view), Block::Sentences(sentences)) => {
                    let (send, pressed) = (send.clone(), Rc::clone(&self.pressed));
                    view.update(sentences, &|button, action| {
                        wire(button, module, action, &send, &pressed);
                    });
                }
                (BlockView::Prompt(view), Block::Prompt { lead, suggestions }) => {
                    let (send, pressed) = (send.clone(), Rc::clone(&self.pressed));
                    view.update(lead, suggestions, &|button, action| {
                        wire(button, module, action, &send, &pressed);
                    });
                }
                (BlockView::Pulse(view), Block::Pulse(pulse)) => view.update(pulse),
                (BlockView::Bars(view), Block::Bars(bars)) => view.update(bars),
                (BlockView::Busiest(view), Block::Busiest(shares)) => view.update(shares),
                (BlockView::Charge(view), Block::Charge(charge)) => view.update(charge),
                (BlockView::Chips(view), Block::Chips(facts)) => view.update(facts),
                (BlockView::Flows(view), Block::Flows(flows)) => view.update(flows),
                (BlockView::Capacity(view), Block::Capacity(capacity)) => view.update(capacity),
                (BlockView::Checks(view), Block::Checks(checks)) => {
                    let send = send.clone();
                    let press: Rc<dyn Fn(ControlKey)> = Rc::new(move |key| {
                        send(
                            module,
                            Input {
                                key,
                                value: Value::Press,
                            },
                        )
                    });
                    view.update(checks, Some(press));
                }
                (BlockView::Day(view), Block::Day(day)) => view.update(day),
                (BlockView::Dial(view), Block::Dial(dial)) => {
                    if view.figure.text() != dial.figure {
                        self.pressed.take();
                    }
                    view.update(dial);
                    for (button, action) in [
                        (&view.less, &dial.less),
                        (&view.more, &dial.more),
                        (&view.main, &dial.main),
                    ] {
                        if let (Some(button), Some(action)) = (button, action) {
                            dress(button, action);
                            wire(button, module, action, &send, &self.pressed);
                        }
                    }
                }
                (BlockView::Pace(view), Block::Pace(pace)) => view.update(pace),
                (BlockView::Note(view), Block::Note(note)) => {
                    view.update(note);
                    let (key, send) = (note.key, send.clone());
                    view.set_save(move |text| {
                        send(
                            module,
                            Input {
                                key,
                                value: Value::Text(text),
                            },
                        );
                    });
                }
                (BlockView::Clips(view), Block::Clips(clips)) => {
                    view.update(clips, &presser(module, &send));
                }
                (BlockView::Stall(view), Block::Stall(stall)) => {
                    view.update(stall, &presser(module, &send));
                }
                _ => {}
            }
        }
    }

    /// The height the header and every block need in a panel `width` wide.
    pub fn needed(&self, width: f64) -> f64 {
        if self.bare() {
            // A sticky note is the size it asks for.
            return self.panel.borrow().size.height.unwrap_or(width);
        }
        TOP + HEADER + HEADER_GAP + self.place_blocks(width, 0.0, 0.0) + PAD
    }

    /// The sheet is the block itself (a sticky note): no header, no
    /// padding, its own paper.
    fn bare(&self) -> bool {
        matches!(self.panel.borrow().blocks.as_slice(), [Block::Note(_)])
    }

    /// The sheet's paper and corners for what it holds.
    fn dress_sheet(&self) {
        if self.bare() {
            self.sheet.set_fill(Token::Loop);
            self.sheet
                .set_radii(Some(Radii::uniform(note_sheet::CORNER)));
        } else {
            self.sheet.set_fill(Token::Paper);
            self.sheet.set_radii(None);
        }
    }

    /// The height of a panel `width` wide at most `limit` high: all it
    /// needs, or, when its blocks scroll, what shows is whole down to a
    /// block or a row (never right under a heading), and the top of the
    /// next one peeks out under it, cut by the panel's bottom edge: there
    /// is more below.
    pub fn fitted(&self, width: f64, limit: f64) -> f64 {
        let needed = self.needed(width);
        if needed <= limit {
            return needed;
        }
        let base = TOP + HEADER + HEADER_GAP;
        let headings = self.headings.borrow();
        let fits = self
            .cuts
            .borrow()
            .iter()
            .map(|&cut| (cut, peek(cut, &headings)))
            .filter(|(cut, peek)| base + cut + peek <= limit)
            .fold(None, |best: Option<(f64, f64)>, each| {
                Some(best.map_or(each, |best| if each.0 > best.0 { each } else { best }))
            });
        fits.map_or(limit, |(cut, peek)| base + cut + peek)
    }

    /// Lays the blocks out in the document, `width` wide, from `top`, an
    /// editor `taller` than its lines; returns their height.
    fn place_blocks(&self, width: f64, top: f64, taller: f64) -> f64 {
        let inner = (width - 2.0 * PAD).max(0.0);
        let mut y = top;
        let mut cuts = Vec::new();
        let mut headings = Vec::new();
        let blocks = self.blocks.borrow();
        for (i, block) in blocks.iter().enumerate() {
            if i > 0 {
                // A heading stays close to what it names.
                let heading = matches!(blocks[i - 1], BlockView::Label(_));
                y += if heading { LABEL_GAP } else { BLOCK_GAP };
            }
            y += place_block(block, PAD, y, inner, taller);
            match block {
                BlockView::Rows(rows) => cuts.extend(rows.iter().map(|row| {
                    let frame = row.pebble.frame();
                    frame.origin.y + frame.size.height - top
                })),
                BlockView::Meters(meters) => {
                    cuts.extend(meters.line_ends().into_iter().map(|end| end - top));
                }
                BlockView::Shares(shares) => {
                    cuts.extend(shares.line_ends().into_iter().map(|end| end - top));
                }
                BlockView::Sentences(sentences) => {
                    cuts.extend(sentences.line_ends().into_iter().map(|end| end - top));
                }
                BlockView::Busiest(busiest) => {
                    cuts.extend(busiest.line_ends().into_iter().map(|end| end - top));
                }
                BlockView::Checks(checks) => {
                    cuts.extend(checks.line_ends().into_iter().map(|end| end - top));
                }
                BlockView::Label(_) => headings.push(y - top),
                _ => cuts.push(y - top),
            }
        }
        if top == 0.0 && taller == 0.0 {
            self.cuts.replace(cuts);
            self.headings.replace(headings);
        }
        y - top
    }

    fn has_editor(&self) -> bool {
        self.blocks
            .borrow()
            .iter()
            .any(|block| matches!(block, BlockView::Editor(_)))
    }

    /// How the blocks take room to spare: an editor grows into it, a list
    /// stays at the top, the rest (a figure, a few readings) sits in its
    /// middle.
    fn spare(&self) -> Spare {
        let blocks = self.blocks.borrow();
        if blocks.iter().any(|b| matches!(b, BlockView::Editor(_))) {
            Spare::Grow
        } else if blocks.iter().any(|b| {
            matches!(
                b,
                BlockView::Rows(_)
                    | BlockView::Graph(_)
                    | BlockView::Shares(_)
                    | BlockView::Sentences(_)
                    | BlockView::Pulse(_)
                    | BlockView::Busiest(_)
                    | BlockView::Flows(_)
            )
        }) {
            Spare::Top
        } else {
            Spare::Middle
        }
    }

    /// Its size once open: the header and the blocks laid out for it, the
    /// blocks scrolling when they need more.
    pub fn set_size(&self, size: NSSize) {
        self.size.set(size);
        self.lay_out(size);
    }

    /// The header and the blocks laid out for a pebble of `size`.
    fn lay_out(&self, size: NSSize) {
        self.laid.set(size);
        let (w, h) = (size.width, size.height);
        self.content
            .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
        let bare = self.bare();
        for view in [&self.back, &self.settings] {
            view.setHidden(bare);
        }
        self.title.setHidden(bare);
        if bare {
            self.saved.setHidden(true);
            self.scroll
                .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
            self.document.setFrameSize(size);
            self.scroll.setHasVerticalScroller(false);
            for block in self.blocks.borrow().iter() {
                if let BlockView::Note(note) = block {
                    note.place(size);
                }
            }
            return;
        }
        // The header: the back pebble on the padding, its edge on the
        // blocks' edge, the title, "Saved" and the Settings link at the end.
        let back = self.back.frame().size;
        let back_x = PAD;
        self.back
            .setFrame(NSRect::new(NSPoint::new(back_x, TOP), back));
        let link = NSSize::new(self.settings.fitting_width(), ButtonKind::Tab.view_height());
        let link_x = w - PAD - link.width;
        self.settings
            .setFrame(NSRect::new(NSPoint::new(link_x, TOP), link));
        let saved_h = self.saved.fit(w);
        let saved_w = self.saved.frame().size.width;
        let saved_x = link_x - SAVED_GAP - saved_w;
        self.saved.setFrameOrigin(NSPoint::new(
            saved_x,
            TOP + ((HEADER - saved_h) / 2.0).round(),
        ));
        let title_end = if self.has_editor() { saved_x } else { link_x };
        let title_x = back_x + back.width + TITLE_GAP;
        let title_h = self.title.fit((title_end - space::S - title_x).max(0.0));
        self.title.setFrameOrigin(NSPoint::new(
            title_x,
            TOP + ((HEADER - title_h) / 2.0).round(),
        ));
        let body_y = TOP + HEADER + HEADER_GAP;
        let natural = self.place_blocks(w, 0.0, 0.0);
        // Scrolling, the blocks run to the bottom edge, the next one
        // peeking out under it.
        let scrolls = natural > h - body_y - PAD + 0.5;
        let body_h = (h - body_y - if scrolls { 0.0 } else { PAD }).max(0.0);
        let spare = (body_h - natural).max(0.0);
        let blocks = match self.spare() {
            Spare::Grow => self.place_blocks(w, 0.0, spare),
            Spare::Middle => {
                self.place_blocks(w, (spare / 2.0).round(), 0.0) + (spare / 2.0).round()
            }
            Spare::Top => natural,
        };
        self.scroll.setFrame(NSRect::new(
            NSPoint::new(0.0, body_y),
            NSSize::new(w, body_h),
        ));
        self.document
            .setFrameSize(NSSize::new(w, blocks.max(body_h)));
        self.scroll.setHasVerticalScroller(blocks > body_h + 0.5);
    }

    /// The size its module asks its sheet to open at.
    pub fn preferred(&self) -> crate::module::SheetSize {
        self.panel.borrow().size
    }

    /// Where the motion stands: the pebble's frame, what it holds laid
    /// out for it (nothing cut on a side while it grows) and faded as
    /// `pose` says.
    pub fn apply(&self, pose: &Pose) {
        // A sticky note leaves its card as the card (its paper, its
        // corners) and turns into the note as its writing comes, and
        // back: it lands on the card in the card's look, nothing snaps.
        let from = self
            .card
            .get()
            .filter(|_| self.bare() && pose.content < 1.0)
            .map(|(fill, radii)| (fill, radii, pose.content));
        self.sheet.set_from(from);
        // A sticky note lands turned a little, as its content comes.
        self.sheet.setFrameCenterRotation(0.0);
        self.sheet.setFrame(pose.frame);
        if self.bare() && !motion::reduced() {
            self.sheet
                .setFrameCenterRotation(note_sheet::TILT * pose.content);
        }
        let size = pose.frame.size;
        self.clip
            .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
        // Laid out once at its final size, pinned to the pebble's top
        // corner and clipped by it as it grows: nothing in it moves or is
        // wrapped again while the frame does, so no text settles at the end.
        let full = self.size.get();
        if self.laid.get() != full {
            self.lay_out(full);
        }
        self.content
            .setFrameOrigin(NSPoint::new(0.0, size.height - self.laid.get().height));
        self.content.setAlphaValue(pose.content);
        self.sheet.setAlphaValue(pose.sheet);
        if let Some(ghost) = self.ghost.borrow().as_ref() {
            let height = ghost.bounds().size.height;
            skin::quietly(|| {
                ghost.setPosition(CGPoint::new(0.0, size.height - height));
                ghost.setOpacity(pose.card as f32);
            });
        }
    }

    /// The card it grows out of draws in `fill` with `radii`: a sticky
    /// note leaves it in that look.
    pub fn set_card_look(&self, fill: Token, radii: Radii) {
        self.card.set(Some((fill, radii)));
    }

    /// The card's texts (`ghost`, from [`super::card::CardView::ghost`])
    /// carried in its top corner as it grows, in place of the last.
    pub fn set_ghost(&self, ghost: Retained<CALayer>) {
        if let Some(old) = self.ghost.take() {
            old.removeFromSuperlayer();
        }
        skin::quietly(|| {
            ghost.setAnchorPoint(CGPoint::new(0.0, 0.0));
            ghost.setOpacity(0.0);
        });
        if let Some(layer) = self.clip.layer() {
            layer.addSublayer(&ghost);
        }
        self.ghost.replace(Some(ghost));
    }

    /// Puts the keyboard in the panel: in its editor, else on its first
    /// button when the keyboard opened it.
    pub fn focus(&self, keyboard: bool) {
        for block in self.blocks.borrow().iter() {
            if let BlockView::Editor(field) = block {
                field.focus();
                return;
            }
            if let BlockView::Note(note) = block {
                note.focus();
                return;
            }
        }
        if !keyboard {
            return;
        }
        let first = self.blocks.borrow().iter().find_map(|block| match block {
            BlockView::Figure { main, less, .. } => main.clone().or_else(|| less.clone()),
            BlockView::Buttons(buttons) => buttons.first().cloned(),
            BlockView::Rows(rows) => rows.iter().find_map(|row| row.buttons.first().cloned()),
            _ => None,
        });
        // Nothing to press (readings alone): the way back, never the
        // card hidden under the panel.
        let first = first.unwrap_or_else(|| self.back.clone());
        if let Some(window) = self.sheet.window() {
            window.makeFirstResponder(Some(&first));
        }
    }

    /// Where the keyboard is among the blocks' buttons: the block and the
    /// row (or button) it is on.
    fn keyboard_at(&self) -> Option<(usize, usize)> {
        let responder = self.sheet.window()?.firstResponder()?;
        let at: *const NSView = Retained::as_ptr(&responder).cast();
        let is = |button: &Retained<PebbleButton>| Retained::as_ptr(button).cast() == at;
        self.blocks
            .borrow()
            .iter()
            .enumerate()
            .find_map(|(b, block)| match block {
                BlockView::Rows(rows) => rows
                    .iter()
                    .position(|row| row.buttons.iter().any(is))
                    .map(|r| (b, r)),
                BlockView::Buttons(buttons) => buttons.iter().position(is).map(|i| (b, i)),
                BlockView::Figure {
                    less, more, main, ..
                } => [less, more, main]
                    .into_iter()
                    .flatten()
                    .any(is)
                    .then_some((b, 0)),
                _ => None,
            })
    }

    /// The keyboard back after the blocks were made anew, on the button
    /// in the place it was (a row gone: the one after it, else the one
    /// before), else on the way back.
    fn keyboard_back(&self, (b, i): (usize, usize)) {
        let button = match self.blocks.borrow().get(b) {
            Some(BlockView::Rows(rows)) => rows
                .get(i)
                .or(rows.last())
                .and_then(|row| row.buttons.first().cloned()),
            Some(BlockView::Buttons(buttons)) => buttons.get(i).or(buttons.last()).cloned(),
            Some(BlockView::Figure { main, less, .. }) => main.clone().or_else(|| less.clone()),
            _ => None,
        };
        let button = button.unwrap_or_else(|| self.back.clone());
        if let Some(window) = self.sheet.window() {
            window.makeFirstResponder(Some(&button));
        }
    }

    /// Snapshots: its figure `t` seconds into a roll after a press of
    /// `+` (`up`) or `-`, or at rest with `None`.
    pub fn pose_roll(&self, up: bool, t: Option<f64>) {
        for block in self.blocks.borrow().iter() {
            if let BlockView::Figure { figure, was, .. } = block {
                pose_roll(figure, was, up, t);
            }
        }
    }

    /// Shows its scroller a moment when its blocks scroll: there is more.
    pub fn flash_scroller(&self) {
        if self.scroll.hasVerticalScroller() {
            self.scroll.flashScrollers();
        }
    }

    /// Snapshots: its blocks scrolled to their end.
    pub fn scroll_to_end(&self) {
        let height = self.document.frame().size.height;
        let shown = self.scroll.contentView().bounds().size.height;
        let y = (height - shown).max(0.0);
        self.scroll
            .contentView()
            .scrollToPoint(NSPoint::new(0.0, y));
        self.scroll
            .reflectScrolledClipView(&self.scroll.contentView());
    }

    /// Snapshots: "Saved" under the editor, as after a save.
    pub fn show_saved(&self) {
        self.saved.setHidden(false);
    }

    /// Snapshots: `text` in the editor as if typed.
    pub fn type_text(&self, text: &str) {
        for block in self.blocks.borrow().iter() {
            if let BlockView::Editor(field) = block {
                field.type_text(text);
            }
        }
    }
}

/// How a panel's blocks take the room it has to spare.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spare {
    Grow,
    Top,
    Middle,
}

/// The views of `block`, as a panel draws it (a card placed big draws its
/// read-only blocks so too, `more`).
pub(super) fn make_block(mtm: MainThreadMarker, block: &Block) -> BlockView {
    match block {
        Block::Editor {
            label,
            hint,
            value,
            lines,
            max,
            ..
        } => {
            let field = TextBox::tall(mtm, 200.0, label, hint, value, usize::from(*lines));
            field.set_surface(Surface::Paper);
            field.set_on_card();
            field.set_note_keys();
            field.set_max_chars(*max);
            BlockView::Editor(field)
        }
        Block::Rows(rows) => BlockView::Rows(
            rows.iter()
                .enumerate()
                .map(|(i, row)| {
                    let pebble = Pebble::new(
                        mtm,
                        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
                        PebbleSize::M,
                        Variant::nth(i),
                        Token::Paper2,
                        Elevation::Flat,
                    );
                    let title =
                        Paragraph::new(mtm, &row.title, Role::Body.style(), Token::Ink, false);
                    pebble.addSubview(&title);
                    let detail = row.detail.as_ref().map(|detail| {
                        let detail =
                            Paragraph::new(mtm, detail, Role::Small.style(), Token::Ink2, false);
                        pebble.addSubview(&detail);
                        detail
                    });
                    let buttons = shown_buttons(row)
                        .iter()
                        .map(|action| {
                            let button = button(mtm, ButtonKind::Tab, action);
                            button.set_surface(Surface::Paper2);
                            pebble.addSubview(&button);
                            button
                        })
                        .collect();
                    RowView {
                        pebble,
                        title,
                        detail,
                        buttons,
                    }
                })
                .collect(),
        ),
        Block::Figure {
            figure,
            words,
            caption,
            less,
            more,
            main,
        } => {
            let caption = Paragraph::new(mtm, caption, Role::Small.style(), Token::Ink2, false);
            // Said with the figure, as its words.
            caption.setAccessibilityElement(false);
            let text = Paragraph::new(mtm, figure, figure_style(), Token::Ink, false);
            text.setAccessibilityElement(true);
            // SAFETY: AppKit's accessibility role constants are immutable statics.
            text.setAccessibilityRole(Some(unsafe { NSAccessibilityStaticTextRole }));
            text.setAccessibilityLabel(Some(&NSString::from_str(words)));
            // Never said: the figure says what it is now.
            let was = Paragraph::new(mtm, "", figure_style(), Token::Ink, false);
            was.setAccessibilityElement(false);
            was.setAlphaValue(0.0);
            let stepper = |action: &CardAction| button(mtm, ButtonKind::Secondary, action);
            BlockView::Figure {
                figure: text,
                was,
                caption,
                less: less.as_ref().map(stepper),
                more: more.as_ref().map(stepper),
                main: main
                    .as_ref()
                    .map(|action| button(mtm, ButtonKind::Primary, action)),
            }
        }
        Block::Buttons(actions) => BlockView::Buttons(
            actions
                .iter()
                .enumerate()
                .map(|(i, action)| {
                    let button = button(mtm, ButtonKind::Tab, action);
                    button.set_index(i);
                    button
                })
                .collect(),
        ),
        Block::Facts(facts) => {
            let pebble = Pebble::new(
                mtm,
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
                PebbleSize::L,
                Variant::B,
                Token::Paper2,
                Elevation::Flat,
            );
            let lines = facts
                .iter()
                .map(|fact| {
                    let label =
                        Paragraph::new(mtm, &fact.label, Role::Body.style(), Token::Ink2, true);
                    // Read with its value, as one line.
                    label.setAccessibilityElement(false);
                    let value = paragraph(mtm, &fact.value, Role::Body.style(), Token::Ink);
                    value.setAccessibilityElement(true);
                    // SAFETY: AppKit's accessibility role constants are immutable statics.
                    value.setAccessibilityRole(Some(unsafe { NSAccessibilityStaticTextRole }));
                    pebble.addSubview(&label);
                    pebble.addSubview(&value);
                    (label, value)
                })
                .collect();
            BlockView::Facts { pebble, lines }
        }
        Block::Label(text) => BlockView::Label(paragraph(mtm, text, label_style(), Token::Ink2)),
        Block::Say(text) => BlockView::Say(paragraph(mtm, text, Role::Body.style(), Token::Ink)),
        Block::Empty(text) => {
            BlockView::Empty(paragraph(mtm, text, Role::Body.style(), Token::Ink2))
        }
        Block::Graph(graph) => BlockView::Graph(GraphBlock::new(mtm, graph)),
        Block::Meters(meters) => BlockView::Meters(MetersBlock::new(mtm, meters)),
        Block::Shares(shares) => BlockView::Shares(SharesBlock::new(mtm, shares)),
        Block::Cup(cup) => BlockView::Cup(CupBlock::new(mtm, cup)),
        Block::Segments {
            label,
            options,
            chosen,
            ..
        } => {
            let options: Vec<ChoiceOption> = options.iter().map(ChoiceOption::new).collect();
            let choice = Choice::new(mtm, ChoiceKind::Segmented, label, &options, *chosen);
            choice.set_surface(Surface::Paper);
            BlockView::Segments(choice)
        }
        Block::Switch {
            title, note, on, ..
        } => {
            let pebble = Pebble::new(
                mtm,
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
                PebbleSize::M,
                Variant::A,
                Token::Paper2,
                Elevation::Flat,
            );
            let title_view = Paragraph::new(mtm, title, Role::BodyStrong.style(), Token::Ink, true);
            pebble.addSubview(&title_view);
            let note = note.as_ref().map(|note| {
                let view = Paragraph::new(mtm, note, Role::Small.style(), Token::Ink2, true);
                pebble.addSubview(&view);
                view
            });
            let click = ClickView::new(
                mtm,
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
            );
            pebble.addSubview(&click);
            let toggle = Toggle::new(mtm, title, *on);
            pebble.addSubview(&toggle);
            let flip = toggle.clone();
            click.set_action(move || flip.press(), None);
            BlockView::Switch {
                pebble,
                title: title_view,
                note,
                toggle,
                click,
            }
        }
        Block::Sentences(sentences) => BlockView::Sentences(SentencesBlock::new(mtm, sentences)),
        Block::Prompt { lead, suggestions } => {
            BlockView::Prompt(PromptBlock::new(mtm, lead, suggestions))
        }
        Block::Pulse(pulse) => BlockView::Pulse(PulseBlock::new(mtm, pulse)),
        Block::Bars(bars) => BlockView::Bars(BarsBlock::new(mtm, bars)),
        Block::Busiest(shares) => BlockView::Busiest(BusiestBlock::new(mtm, shares)),
        Block::Charge(charge) => BlockView::Charge(ChargeBlock::new(mtm, charge)),
        Block::Chips(facts) => BlockView::Chips(ChipsBlock::new(mtm, facts)),
        Block::Flows(flows) => BlockView::Flows(FlowsBlock::new(mtm, flows)),
        Block::Capacity(capacity) => BlockView::Capacity(CapacityBlock::new(mtm, capacity)),
        Block::Checks(checks) => BlockView::Checks(ChecksBlock::new(mtm, checks)),
        Block::Day(day) => BlockView::Day(DayBlock::new(mtm, day)),
        Block::Dial(dial) => BlockView::Dial(DialBlock::new(mtm, dial, &|kind, action| {
            button(mtm, kind, action)
        })),
        Block::Pace(pace) => BlockView::Pace(PaceBlock::new(mtm, pace)),
        Block::Note(note) => BlockView::Note(NoteView::new(mtm, note)),
        Block::Clips(clips) => BlockView::Clips(ClipsView::new(mtm, clips)),
        Block::Stall(stall) => BlockView::Stall(StallView::new(mtm, stall)),
    }
}

/// What sends a press of `key` to `module`: the made-to-measure blocks'
/// own controls.
fn presser(module: &'static str, send: &SendInput) -> Rc<dyn Fn(ControlKey)> {
    let send = send.clone();
    Rc::new(move |key| {
        send(
            module,
            Input {
                key,
                value: Value::Press,
            },
        );
    })
}

/// Lays `block` out at `y` (top down) in a column `x` from the edge and
/// `width` wide, an editor `taller` than its lines; returns its height.
pub(super) fn place_block(block: &BlockView, x: f64, y: f64, width: f64, taller: f64) -> f64 {
    match block {
        BlockView::Editor(field) => {
            let height = field.box_height() + taller;
            field.setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
            height
        }
        BlockView::Rows(rows) => {
            let mut top = y;
            for (i, row) in rows.iter().enumerate() {
                if i > 0 {
                    top += ROW_GAP;
                }
                top += place_row(row, x, top, width);
            }
            top - y
        }
        BlockView::Figure {
            figure,
            caption,
            less,
            more,
            main,
            ..
        } => {
            let center = x + width / 2.0;
            let text_h = figure.fit(width);
            let text_w = figure.frame().size.width;
            // Room for the widest figure, so the steppers stay put as it counts.
            let slot = text_w.max(measure_figure(WIDEST_FIGURE));
            figure.setFrameOrigin(NSPoint::new(
                (center - text_w / 2.0).round(),
                y + ((FIGURE_LINE - text_h) / 2.0).round(),
            ));
            let mid = y + FIGURE_LINE / 2.0;
            if let Some(less) = less {
                let size = less.frame().size;
                less.setFrameOrigin(NSPoint::new(
                    (center - slot / 2.0 - STEPPER_GAP - size.width).round(),
                    (mid - size.height / 2.0).round(),
                ));
            }
            if let Some(more) = more {
                let size = more.frame().size;
                more.setFrameOrigin(NSPoint::new(
                    (center + slot / 2.0 + STEPPER_GAP).round(),
                    (mid - size.height / 2.0).round(),
                ));
            }
            let mut height = FIGURE_LINE;
            // The caption under the figure, in the middle, when it says
            // something.
            let caption_h = caption.fit(width);
            let says = !caption.text().is_empty();
            caption.setHidden(!says);
            if says {
                let caption_w = caption.frame().size.width;
                caption.setFrameOrigin(NSPoint::new(
                    (center - caption_w / 2.0).round(),
                    y + height + CAPTION_GAP,
                ));
                height += CAPTION_GAP + caption_h;
            }
            if let Some(main) = main {
                let size = NSSize::new(main.fitting_width(), ButtonKind::Primary.view_height());
                main.setFrame(NSRect::new(
                    NSPoint::new((center - size.width / 2.0).round(), y + height + MAIN_GAP),
                    size,
                ));
                height += MAIN_GAP + size.height;
            }
            height
        }
        BlockView::Buttons(buttons) => {
            let sizes: Vec<f64> = buttons.iter().map(|b| b.fitting_width()).collect();
            let lines = flow(&sizes, width);
            let line_h = ButtonKind::Tab.view_height();
            for (row, line) in lines.iter().enumerate() {
                let used: f64 = line.iter().map(|&i| sizes[i]).sum::<f64>()
                    + line.len().saturating_sub(1) as f64 * BUTTON_GAP;
                let mut left = x + ((width - used) / 2.0).round();
                let top = y + row as f64 * (line_h + BUTTON_GAP);
                for &i in line {
                    buttons[i].setFrame(NSRect::new(
                        NSPoint::new(left, top),
                        NSSize::new(sizes[i], line_h),
                    ));
                    left += sizes[i] + BUTTON_GAP;
                }
            }
            let count = lines.len() as f64;
            (count * line_h + (count - 1.0).max(0.0) * BUTTON_GAP).max(0.0)
        }
        BlockView::Facts { pebble, lines } => {
            let text_w = (width - 2.0 * ROW_PAD_X).max(0.0);
            // Top down first, then turned over: the pebble is y-up inside.
            let mut placed = Vec::with_capacity(lines.len());
            let mut top = ROW_PAD_Y;
            for (i, (label, value)) in lines.iter().enumerate() {
                if i > 0 {
                    top += FACT_GAP;
                }
                let one_line = label.natural_width() + FACT_SPLIT + value.natural_width() <= text_w;
                let label_h = label.fit(text_w);
                let value_h = value.fit(text_w);
                if one_line {
                    let line_h = label_h.max(value_h);
                    let value_x = ROW_PAD_X + text_w - value.frame().size.width;
                    placed.push((top + (line_h - label_h) / 2.0, ROW_PAD_X, label));
                    placed.push((top + (line_h - value_h) / 2.0, value_x, value));
                    top += line_h;
                } else {
                    placed.push((top, ROW_PAD_X, label));
                    placed.push((top + label_h, ROW_PAD_X, value));
                    top += label_h + value_h;
                }
            }
            let height = (top + ROW_PAD_Y).max(space::HEIGHT_ROW).ceil();
            pebble.setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
            for (top, left, text) in placed {
                let h = text.frame().size.height;
                text.setFrameOrigin(NSPoint::new(left, (height - top - h).round()));
            }
            height
        }
        BlockView::Label(text) | BlockView::Say(text) | BlockView::Empty(text) => {
            let height = text.fit(width);
            text.setFrameOrigin(NSPoint::new(x, y));
            height
        }
        BlockView::Graph(graph) => graph.place(x, y, width),
        BlockView::Meters(meters) => meters.place(x, y, width),
        BlockView::Shares(shares) => shares.place(x, y, width),
        BlockView::Cup(cup) => cup.place(x, y, width),
        BlockView::Segments(choice) => {
            let w = choice.fitting_width().min(width);
            let h = ButtonKind::Tab.view_height();
            choice.setFrame(NSRect::new(
                NSPoint::new((x + (width - w) / 2.0).round(), y),
                NSSize::new(w, h),
            ));
            h
        }
        BlockView::Switch {
            pebble,
            title,
            note,
            toggle,
            click,
        } => {
            let knob = toggle.frame().size;
            let text_w = (width - 2.0 * ROW_PAD_X - ROW_TEXT_GAP - knob.width).max(0.0);
            let title_h = title.fit(text_w);
            let note_h = note.as_ref().map_or(0.0, |note| note.fit(text_w));
            let text_h = title_h + note_h;
            let height = (text_h + 2.0 * ROW_PAD_Y)
                .max(knob.height + 2.0 * ROW_PAD_Y / 2.0)
                .ceil();
            pebble.setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
            // The pebble is y-up inside.
            let top = ((height - text_h) / 2.0).round();
            title.setFrameOrigin(NSPoint::new(ROW_PAD_X, height - top - title_h));
            if let Some(note) = note {
                note.setFrameOrigin(NSPoint::new(ROW_PAD_X, height - top - title_h - note_h));
            }
            toggle.setFrameOrigin(NSPoint::new(
                width - ROW_PAD_X - knob.width,
                ((height - knob.height) / 2.0).round(),
            ));
            click.setFrame(NSRect::new(
                NSPoint::new(0.0, 0.0),
                NSSize::new(width, height),
            ));
            height
        }
        BlockView::Sentences(sentences) => sentences.place(x, y, width),
        BlockView::Prompt(prompt) => prompt.place(x, y, width),
        BlockView::Pulse(block) => block.place(x, y, width),
        BlockView::Bars(block) => block.place(x, y, width),
        BlockView::Busiest(block) => block.place(x, y, width),
        BlockView::Charge(block) => block.place(x, y, width),
        BlockView::Chips(block) => block.place(x, y, width),
        BlockView::Flows(block) => block.place(x, y, width),
        BlockView::Capacity(block) => block.place(x, y, width),
        BlockView::Checks(checks) => checks.place(x, y, width),
        BlockView::Day(day) => day.place(x, y, width),
        BlockView::Dial(dial) => dial.place(x, y, width),
        BlockView::Pace(pace) => pace.place(x, y, width),
        // The note fills its sheet ([`PanelView::lay_out`]): here, as tall
        // as it was laid.
        BlockView::Note(note) => {
            let height = note.root.frame().size.height.max(1.0);
            note.place(NSSize::new(width, height))
        }
        BlockView::Clips(clips) => clips.place(x, y, width),
        BlockView::Stall(stall) => stall.place(x, y, width),
    }
}

/// A reading as VoiceOver says it: "Memory: 11 GB of 16 GB".
fn spoken(fact: &Fact) -> String {
    format!("{}: {}", fact.label, fact.value)
}

/// A row of a list at `y`, `width` wide; returns its height.
fn place_row(row: &RowView, x: f64, y: f64, width: f64) -> f64 {
    let buttons: Vec<f64> = row.buttons.iter().map(|b| b.fitting_width()).collect();
    // The buttons, the gaps between them, and room between them and a
    // text cut short.
    let buttons_w: f64 = if buttons.is_empty() {
        0.0
    } else {
        buttons.iter().sum::<f64>() + (buttons.len() - 1) as f64 * BUTTON_GAP + ROW_TEXT_GAP
    };
    let text_w = (width - 2.0 * ROW_PAD_X - buttons_w).max(0.0);
    let title_h = row.title.fit(text_w);
    let detail_h = row.detail.as_ref().map_or(0.0, |detail| detail.fit(text_w));
    let height = (2.0 * ROW_PAD_Y + title_h + detail_h)
        .max(space::HEIGHT_ROW)
        .ceil();
    row.pebble
        .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
    // The pebble is y-up inside: its texts from the top.
    let text_top = height - ((height - title_h - detail_h) / 2.0).round();
    row.title
        .setFrameOrigin(NSPoint::new(ROW_PAD_X, text_top - title_h));
    if let Some(detail) = &row.detail {
        detail.setFrameOrigin(NSPoint::new(ROW_PAD_X, text_top - title_h - detail_h));
    }
    let view_h = ButtonKind::Tab.view_height();
    let mut right = width - ROW_PAD_X + BUTTON_GAP;
    for (button, w) in row.buttons.iter().zip(&buttons).rev() {
        right -= w + BUTTON_GAP;
        button.setFrame(NSRect::new(
            NSPoint::new(right, ((height - view_h) / 2.0).round()),
            NSSize::new(*w, view_h),
        ));
    }
    height
}

/// The width `text` takes in the figure's style.
fn measure_figure(text: &str) -> f64 {
    super::text::measure(figure_style())(text)
}

/// How much shows under a panel cut at `cut` (`headings`: where each
/// ends): [`PEEK`], or a heading next and the top of what it names, never
/// a heading alone over a sliver.
fn peek(cut: f64, headings: &[f64]) -> f64 {
    headings
        .iter()
        .find(|&&end| end > cut && end < cut + PEEK + LABEL_GAP)
        .map_or(PEEK, |end| end - cut + LABEL_GAP + PEEK_UNDER)
}

/// Buttons `widths` wide in lines at most `width` wide, in order: the
/// indexes on each line. Pure.
pub fn flow(widths: &[f64], width: f64) -> Vec<Vec<usize>> {
    let mut lines: Vec<Vec<usize>> = Vec::new();
    let mut used = 0.0;
    for (i, w) in widths.iter().enumerate() {
        match lines.last_mut() {
            Some(line) if used + BUTTON_GAP + w <= width => {
                line.push(i);
                used += BUTTON_GAP + w;
            }
            _ => {
                lines.push(vec![i]);
                used = *w;
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_flow_onto_lines_that_hold_them() {
        assert_eq!(flow(&[60.0, 60.0, 60.0], 200.0), [vec![0, 1, 2]]);
        assert_eq!(
            flow(&[60.0, 60.0, 60.0, 60.0], 200.0),
            [vec![0, 1, 2], vec![3]]
        );
        assert_eq!(flow(&[250.0, 60.0], 200.0), [vec![0], vec![1]]);
        assert!(flow(&[], 200.0).is_empty());
    }

    #[test]
    fn a_short_panel_shows_the_top_of_what_comes_next() {
        assert_eq!(peek(100.0, &[]), PEEK);
        // A heading next: it and the top of what it names.
        assert_eq!(peek(100.0, &[130.0]), 30.0 + LABEL_GAP + PEEK_UNDER);
        // A heading further down is not in the way.
        assert_eq!(peek(100.0, &[200.0]), PEEK);
    }

    #[test]
    fn a_block_keeps_its_shape_while_it_reads_anew() {
        let figure = |figure: &str, enabled: bool| Block::Figure {
            figure: figure.to_string(),
            words: String::new(),
            caption: String::new(),
            less: Some(CardAction::press(ControlKey::new("less"), "Less").enabled(enabled)),
            more: None,
            main: Some(CardAction::press(ControlKey::new("start"), "Start")),
        };
        assert_eq!(
            shape(&figure("25:00", true)),
            shape(&figure("24:59", false))
        );
        let editor = |value: &str| Block::Editor {
            key: ControlKey::new("text"),
            label: String::new(),
            hint: String::new(),
            value: value.to_string(),
            lines: 6,
            max: 0,
        };
        assert_eq!(shape(&editor("a")), shape(&editor("b")));
        assert_ne!(shape(&editor("a")), shape(&figure("25:00", true)));
        let row = |detail: Option<&str>| Row {
            key: ControlKey::new("row"),
            title: "Call the bank".to_string(),
            detail: detail.map(str::to_string),
            buttons: vec![CardAction::press(ControlKey::new("done"), "Done"); 3],
        };
        // Two buttons at most; a detail that comes is a new shape.
        assert_eq!(shown_buttons(&row(None)).len(), Row::MAX_BUTTONS);
        assert_ne!(
            shape(&Block::Rows(vec![row(None)])),
            shape(&Block::Rows(vec![row(Some("15:00"))]))
        );
    }
}
