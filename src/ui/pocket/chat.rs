//! The chat in the pocket, a tile of two by two cells at least: a floating
//! `paper` pebble like the cards, its label and, at the top's end, a
//! small "+" pebble (a new conversation, once there is one to start
//! afresh from; never while the pocket is edited) before the small "Big
//! window" one (the Talk place), the conversation's
//! last turns (the user's on the right, the creature's on the left, each
//! a `paper2` pebble; three bouncing dots while an answer comes; the question
//! waiting for a yes or no with its two buttons), and the field at the
//! bottom (`ChatField`), which grows up to four lines, the turns making
//! room. The turns are shown newest at the bottom, as many as the room
//! holds: the oldest one shown that does not fit whole shows its end, cut
//! by the top as a chat scrolled to its bottom; the newest one too long
//! for the room shows its start.
//!
//! A long answer (`module::talk::is_long`) too tall for the room left, that the conversation keeps
//! small (`Long::Offer`) shows its start with a "Read it all" button to
//! the big window under it; a note of trouble (offline, a key refused) is
//! led by a small `loop` pebble; a new turn settles in from a little
//! lower. A right-click (or a Control-click) on a turn offers "Copy
//! message": the whole turn on the pasteboard, all of a long answer
//! shown by its start.
//!
//! Built again only when the conversation, its words, the size or the
//! density change; never per frame.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::NSView;
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use crate::module::talk::{aired, is_long, preview};
use crate::module::{ControlKey, Conversation, Long, Speaker};
use crate::ui::design::elevation::Elevation;
use crate::ui::design::icons::Icon;
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::{Role, TextStyle};
use crate::ui::design::views::{
    ButtonContent, ButtonKind, ChatField, Paragraph, Pebble, PebbleButton, Surface,
};
use crate::ui::pasteboard;

/// Inside the chat's pebble.
const PAD: f64 = space::M;
/// Inside a turn's pebble.
const TURN_X: f64 = space::M;
const TURN_Y: f64 = space::S;
/// Between two turns, and between the turns and the field.
const TURN_GAP: f64 = space::S;
/// The share of the width a turn takes at most.
const TURN_SHARE: f64 = 0.86;
/// Between the header and the turns.
const HEADER_GAP: f64 = space::S;
/// The least of an older turn shown cut by the top: its padding and
/// most of its last line.
const SHOWN_AT_LEAST: f64 = TURN_Y + space::S;
/// The opacity of an older turn cut by the top (between two of its
/// lines): the whole pebble, flat, so it reads as the conversation going
/// on above, not as a turn broken off; the turns shown whole stay at full
/// strength.
const CUT_ALPHA: f64 = 0.4;

/// The least height the chat's tile takes, `rows` rows tall: its header,
/// a few turns and the field, 145 points a row (two rows: about what it
/// took alone before it was a tile); its rows grow when the cards beside
/// it are shorter. Comfortable, then compact (less). Its least width is
/// two columns.
pub fn least_tile(compact: bool, rows: usize) -> f64 {
    let row = if compact { 125.0 } else { 145.0 };
    (row * rows.max(2) as f64).round()
}

/// Between the two pebbles at the header's end.
const HEADER_BETWEEN: f64 = space::XS;

/// Whether the header shows its "+" (a new conversation): once the
/// conversation has `begun` (something said, an answer coming, a question
/// waiting), never while the pocket is `editing`, and only when it fits
/// whole before the "Big window" pebble (`whole` wide) in `inner`.
fn fresh_shown(begun: bool, editing: bool, inner: f64, whole: f64, fresh: f64) -> bool {
    begun && !editing && whole + HEADER_BETWEEN + fresh <= inner
}

/// The chat's words in the user's language.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Words {
    pub label: String,
    pub whole: String,
    /// "New conversation": the "+" pebble, to VoiceOver and in its tooltip.
    pub new: String,
    pub read_all: String,
    pub you: String,
    pub name: String,
    pub thinking: String,
    pub empty: String,
    pub send: String,
    /// "Copy message": a turn's right-click.
    pub copy: String,
    /// What leads an answer's sources ("Sources:").
    pub sources: String,
    /// Shorter ways to say the field's placeholder, for a field too
    /// narrow for the conversation's ("Ask Wibble", "Ask").
    pub shorter: Vec<String>,
}

/// What its controls call.
pub struct ChatHandlers {
    pub send: Rc<dyn Fn(String)>,
    pub press: Rc<dyn Fn(ControlKey)>,
    /// The big window (the Talk place).
    pub whole: Rc<dyn Fn()>,
}

/// The most of a long answer the chat shows before its button.
const PREVIEW: usize = 200;
/// The dot that leads a note of trouble.
const DOT: f64 = 7.0;

/// Whether a long answer `height` tall shows whole in the `room` left for
/// it rather than its start and a button.
fn keeps_whole(height: f64, room: f64) -> bool {
    height <= room
}

/// What is drawn, to build it only when it changes.
#[derive(Clone, Debug, PartialEq)]
struct Drawn {
    conversation: Option<Conversation>,
    words: Words,
    size: (i64, i64),
    field: i64,
    compact: bool,
}

pub struct ChatView {
    mtm: MainThreadMarker,
    pub pebble: Retained<Pebble>,
    label: Retained<Paragraph>,
    whole: Retained<PebbleButton>,
    /// A new conversation: an icon alone, before `whole`.
    fresh: Retained<PebbleButton>,
    /// The pocket is edited: no new conversation from here meanwhile.
    editing: Cell<bool>,
    /// The turns, clipped to their room (y-up).
    turns: Retained<NSView>,
    pub field: Retained<ChatField>,
    press: Rc<dyn Fn(ControlKey)>,
    whole_action: Rc<dyn Fn()>,
    /// The turns drawn last, so only a new one settles in.
    turns_drawn: Cell<usize>,
    conversation: RefCell<Option<Conversation>>,
    words: RefCell<Words>,
    compact: Cell<bool>,
    drawn: RefCell<Option<Drawn>>,
}

impl ChatView {
    pub fn new(mtm: MainThreadMarker, handlers: ChatHandlers) -> ChatView {
        let pebble = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(320.0, 260.0)),
            PebbleSize::L,
            Variant::B,
            Token::Paper,
            Elevation::Floating,
        );
        pebble.setHidden(true);
        let label = Paragraph::new(mtm, "", Role::Label.style(), Token::Ink2, false);
        pebble.addSubview(&label);
        let whole = PebbleButton::small(mtm, "", None, "");
        whole.set_surface(Surface::Paper);
        whole.set_trailing_icon(Some(Icon::Chevron));
        let open = Rc::clone(&handlers.whole);
        whole.set_action(move || open());
        pebble.addSubview(&whole);
        let fresh = PebbleButton::icon_only(mtm, Icon::Plus, "");
        fresh.set_surface(Surface::Paper);
        fresh.set_index(1);
        fresh.setHidden(true);
        pebble.addSubview(&fresh);
        let turns = NSView::initWithFrame(NSView::alloc(mtm), NSRect::ZERO);
        turns.setWantsLayer(true);
        if let Some(layer) = turns.layer() {
            layer.setMasksToBounds(true);
        }
        pebble.addSubview(&turns);
        let field = ChatField::new(mtm, 280.0, "", "");
        field.set_surface(Surface::Paper);
        let send = Rc::clone(&handlers.send);
        field.set_submit(move |text| send(text));
        pebble.addSubview(&field);
        ChatView {
            mtm,
            pebble,
            label,
            whole,
            fresh,
            editing: Cell::new(false),
            turns,
            field,
            press: handlers.press,
            whole_action: handlers.whole,
            turns_drawn: Cell::new(0),
            conversation: RefCell::new(None),
            words: RefCell::new(Words::default()),
            compact: Cell::new(false),
            drawn: RefCell::new(None),
        }
    }

    /// The conversation to show, and the chat's words.
    pub fn set_conversation(&self, conversation: Option<&Conversation>, words: &Words) {
        if let Some(conversation) = conversation {
            self.field.set_placeholder(&conversation.hint);
        }
        self.field.set_placeholder_shorter(&words.shorter);
        self.field.set_send_words(&words.send);
        if *self.words.borrow() != *words {
            self.label.set_text(&words.label);
            self.whole.set_content(ButtonContent {
                label: words.whole.clone(),
                ..ButtonContent::default()
            });
            self.whole.set_spoken(Some(&words.whole));
            self.fresh.set_spoken(Some(&words.new));
            self.fresh.setToolTip(Some(&NSString::from_str(&words.new)));
            self.words.replace(words.clone());
        }
        self.conversation.replace(conversation.cloned());
        // The key of the conversation shown now, wherever it sends it.
        let key = conversation.and_then(Conversation::afresh);
        let press = Rc::clone(&self.press);
        let field = self.field.clone();
        self.fresh.set_action(move || {
            if let Some(key) = key {
                press(key);
                field.focus();
            }
        });
        self.layout();
    }

    /// The pocket is edited or not: edited, its "+" goes (nothing of a
    /// tile acts then).
    pub fn set_editing(&self, editing: bool) {
        if self.editing.replace(editing) != editing {
            self.layout();
        }
    }

    /// A new conversation, as the "+" starts one (Cmd+N): true when
    /// there was one to start afresh from.
    pub fn start_afresh(&self) -> bool {
        let key = self
            .conversation
            .borrow()
            .as_ref()
            .and_then(Conversation::afresh)
            .filter(|_| !self.editing.get());
        let Some(key) = key else {
            return false;
        };
        (self.press)(key);
        self.field.focus();
        true
    }

    /// Writes small in a compact pocket.
    pub fn set_compact(&self, compact: bool) {
        if self.compact.replace(compact) != compact {
            self.field.set_style(body(compact));
            self.layout();
        }
    }

    /// Lays it out at `frame` in the case.
    pub fn set_frame(&self, frame: NSRect) {
        self.pebble.setFrame(frame);
        self.layout();
    }

    /// The field's height now, which the chat makes room for.
    pub fn field_height(&self) -> f64 {
        self.field.fitting_height()
    }

    fn layout(&self) {
        let size = self.pebble.frame().size;
        let (w, h) = (size.width, size.height);
        let inner = (w - 2.0 * PAD).max(0.0);
        // The header (y-up): its label on the left, the pebble at its end.
        let header = ButtonKind::Tab.view_height();
        let whole_width = self.whole.fitting_width().min(inner);
        self.whole.setFrame(NSRect::new(
            NSPoint::new(w - PAD - whole_width, h - PAD - header),
            NSSize::new(whole_width, header),
        ));
        // Before it, the "+" of a new conversation: once there is one to
        // start afresh from, and only where it fits whole.
        let fresh_width = self.fresh.fitting_width();
        let begun = self
            .conversation
            .borrow()
            .as_ref()
            .is_some_and(|c| c.afresh().is_some());
        let fresh = fresh_shown(begun, self.editing.get(), inner, whole_width, fresh_width);
        self.fresh.setHidden(!fresh);
        self.fresh.setFrame(NSRect::new(
            NSPoint::new(
                w - PAD - whole_width - HEADER_BETWEEN - fresh_width,
                h - PAD - header,
            ),
            NSSize::new(fresh_width, header),
        ));
        let taken = if fresh {
            whole_width + HEADER_BETWEEN + fresh_width
        } else {
            whole_width
        };
        let label_room = (inner - taken - space::S).max(0.0);
        // Whole or not at all: a cut label says nothing.
        self.label
            .setHidden(self.label.natural_width() > label_room);
        let label_height = self.label.fit(label_room);
        self.label.setFrameOrigin(NSPoint::new(
            PAD,
            (h - PAD - header / 2.0 - label_height / 2.0).round(),
        ));
        let field_height = self.field.fitting_height();
        self.field.setFrame(NSRect::new(
            NSPoint::new(PAD, PAD),
            NSSize::new(inner, field_height),
        ));
        let turns_bottom = PAD + field_height + TURN_GAP;
        let turns_top = h - PAD - header - HEADER_GAP;
        let room = (turns_top - turns_bottom).max(0.0);
        self.turns.setFrame(NSRect::new(
            NSPoint::new(PAD, turns_bottom),
            NSSize::new(inner, room),
        ));
        let drawn = Drawn {
            conversation: self.conversation.borrow().clone(),
            words: self.words.borrow().clone(),
            size: (inner.round() as i64, room.round() as i64),
            field: field_height.round() as i64,
            compact: self.compact.get(),
        };
        if self.drawn.borrow().as_ref() == Some(&drawn) {
            return;
        }
        self.draw_turns(inner, room);
        self.drawn.replace(Some(drawn));
    }

    /// The turns that fit in `width` by `room`, newest at the bottom.
    fn draw_turns(&self, width: f64, room: f64) {
        for view in self.turns.subviews().iter() {
            view.removeFromSuperview();
        }
        let conversation = self.conversation.borrow();
        let Some(conversation) = conversation.as_ref() else {
            return;
        };
        let words = self.words.borrow();
        let mtm = self.mtm;
        let compact = self.compact.get();
        let style = body(compact);
        let most = (width * TURN_SHARE).floor();
        if conversation.turns.is_empty() && !conversation.thinking && conversation.confirm.is_none()
        {
            let empty = Paragraph::new(mtm, &words.empty, style, Token::Ink2, true);
            let height = empty.fit(width.min(280.0));
            let empty_width = empty.frame().size.width;
            empty.setFrameOrigin(NSPoint::new(
                ((width - empty_width) / 2.0).round(),
                ((room - height) / 2.0).max(0.0).round(),
            ));
            self.turns.addSubview(&empty);
            return;
        }
        // Newest first, placed from the bottom up while they fit.
        let mut items: Vec<Retained<Pebble>> = Vec::new();
        let mut sides: Vec<bool> = Vec::new();
        let mut lines: Vec<Option<Lines>> = Vec::new();
        if let Some(confirm) = &conversation.confirm {
            items.push(self.confirm_pebble(confirm, most, compact));
            sides.push(false);
            lines.push(None);
        }
        if conversation.thinking || conversation.activity.is_some() {
            let pebble = crate::ui::talk_page::dots_pebble(
                mtm,
                &format!("{}: {}", words.name, words.thinking),
                TURN_X,
                TURN_Y,
                style.line_height,
                Elevation::Flat,
                Token::Ink2,
            );
            // What it does meanwhile (a web search), beside the dots.
            if let Some(activity) = &conversation.activity {
                crate::ui::talk_page::say_beside_dots(
                    &pebble,
                    activity,
                    Role::Small.style(),
                    TURN_X,
                    most,
                );
            }
            items.push(pebble);
            sides.push(false);
            lines.push(None);
        }
        let count = conversation.turns.len();
        let settle = count > self.turns_drawn.get();
        self.turns_drawn.set(count);
        let newest_at = items.len();
        for (index, turn) in conversation.turns.iter().rev().enumerate() {
            let user = turn.who == Speaker::User;
            let name = if user { &words.you } else { &words.name };
            let build = |text: &str, offered: bool| {
                // The pages it drew on, by their hosts, on a small line
                // under it (all of a long answer's in the big window).
                let sources = (!turn.sources.is_empty() && !offered)
                    .then(|| crate::ui::talk_page::sources_line(&words.sources, &turn.sources).0);
                let button =
                    offered.then(|| (words.read_all.as_str(), Rc::clone(&self.whole_action)));
                turn_pebble(
                    mtm,
                    text,
                    name,
                    most,
                    style,
                    index,
                    turn.trouble,
                    button,
                    sources.as_deref(),
                )
            };
            // The newest answer kept small (its start, and the way on) only
            // when it would not fit whole in the room left: a long one that
            // fits shows all of it, never cut to save a line or two.
            let long =
                index == 0 && !user && conversation.long == Long::Offer && is_long(&turn.text);
            // The creature's words parted into short paragraphs when it
            // wrote a wall of them; the user's as typed.
            let shown = if user {
                turn.text.clone()
            } else {
                aired(&turn.text)
            };
            let whole = (!long || !turn.text.contains("```")).then(|| build(&shown, false));
            let above: f64 = items.iter().map(|p| p.frame().size.height + TURN_GAP).sum();
            let (pebble, its_lines) = match whole {
                Some(built) if !long || keeps_whole(built.0.frame().size.height, room - above) => {
                    built
                }
                _ => build(&preview(&shown, PREVIEW), true),
            };
            // A right-click (or a Ctrl-click) on it copies the whole turn,
            // all of a long answer shown by its start.
            let menu = pasteboard::copy_menu(mtm, &words.copy, &turn.copied());
            // SAFETY: a menu the pebble retains.
            unsafe { pebble.setMenu(Some(&menu)) };
            for view in pebble.subviews().iter() {
                if let Ok(paragraph) = view.downcast::<Paragraph>() {
                    paragraph.set_menu(Some(&menu));
                }
            }
            items.push(pebble);
            sides.push(user);
            lines.push(Some(its_lines));
            // Enough to fill the room: the older ones would not show.
            let used: f64 = items.iter().map(|p| p.frame().size.height + TURN_GAP).sum();
            if used > room {
                break;
            }
        }
        let mut y = 0.0;
        for (index, (pebble, user)) in items.iter().zip(sides).enumerate() {
            let size = pebble.frame().size;
            let fits = y + size.height <= room;
            let x = if user { width - size.width } else { 0.0 };
            if !fits && index > 0 {
                // An older turn that does not fit whole shows its end, cut
                // by the top as a chat scrolled to its bottom, between two
                // of its lines, quieter: the conversation goes on above.
                // Not a sliver.
                let shown = room - y;
                let cut = (shown >= SHOWN_AT_LEAST)
                    .then(|| cut_height(size.height, lines[index], shown))
                    .flatten();
                if let Some(cut) = cut {
                    let clip = NSView::initWithFrame(
                        NSView::alloc(mtm),
                        NSRect::new(
                            NSPoint::new(x.round(), y.round()),
                            NSSize::new(size.width, cut.round()),
                        ),
                    );
                    clip.setClipsToBounds(true);
                    clip.setAlphaValue(CUT_ALPHA);
                    pebble.setFrameOrigin(NSPoint::new(0.0, 0.0));
                    clip.addSubview(pebble);
                    self.turns.addSubview(&clip);
                }
                break;
            }
            // The newest one too long for the room: its start shows.
            let top = if fits { y } else { room - size.height };
            pebble.setFrameOrigin(NSPoint::new(x.round(), top.round()));
            self.turns.addSubview(pebble);
            if settle && index == newest_at && !crate::ui::design::motion::reduced() {
                settle_in(pebble);
            }
            if !fits {
                break;
            }
            y += size.height + TURN_GAP;
        }
    }

    /// The question waiting for a yes or no, its two buttons under it.
    fn confirm_pebble(
        &self,
        confirm: &crate::module::Confirm,
        most: f64,
        compact: bool,
    ) -> Retained<Pebble> {
        let mtm = self.mtm;
        let pebble = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(most, 10.0)),
            PebbleSize::L,
            Variant::A,
            Token::Paper2,
            Elevation::Flat,
        );
        let mut x = TURN_X;
        let mut tallest: f64 = 0.0;
        for (index, (key, title, kind)) in [
            (confirm.yes, &confirm.yes_title, ButtonKind::Primary),
            (confirm.no, &confirm.no_title, ButtonKind::Secondary),
        ]
        .into_iter()
        .enumerate()
        {
            let button = PebbleButton::new(
                mtm,
                kind,
                ButtonContent {
                    label: title.clone(),
                    ..ButtonContent::default()
                },
            );
            button.set_surface(Surface::Paper2);
            button.set_index(index);
            let press = Rc::clone(&self.press);
            button.set_action(move || press(key));
            let size = NSSize::new(button.fitting_width(), kind.view_height());
            button.setFrame(NSRect::new(NSPoint::new(x, TURN_Y), size));
            x += size.width + space::S;
            tallest = tallest.max(size.height);
            pebble.addSubview(&button);
        }
        let strong = if compact {
            Role::Small.style().weight(600.0)
        } else {
            Role::BodyStrong.style()
        };
        let question = Paragraph::new(mtm, &confirm.question, strong, Token::Ink, true);
        let text_height = question.fit(most - 2.0 * TURN_X);
        question.setFrameOrigin(NSPoint::new(TURN_X, TURN_Y + tallest + space::S));
        pebble.addSubview(&question);
        pebble.set_label(&confirm.question);
        let height = TURN_Y + tallest + space::S + text_height + TURN_Y;
        pebble.setFrameSize(NSSize::new(most, height.ceil()));
        pebble
    }
}

/// The turns' type: body, small in a compact pocket.
fn body(compact: bool) -> TextStyle {
    if compact {
        Role::Small.style()
    } else {
        Role::Body.style()
    }
}

/// A button in a turn: its title, and what it runs.
type Button<'a> = (&'a str, Rc<dyn Fn()>);

/// A new turn settles in from a little lower, on `spring.settle`.
fn settle_in(pebble: &Pebble) {
    use crate::ui::design::spring;
    let Some(layer) = pebble.layer() else {
        return;
    };
    spring::set(&layer, "transform.translation.y", -spring::SETTLE_FROM_Y);
    spring::animate(
        &layer,
        "transform.translation.y",
        0.0,
        spring::Spring::SETTLE,
    );
}

/// A turn's pebble holding `text`, at most `most` wide, sized to it; a
/// note of `trouble` led by a small `loop` pebble; a `button` (its title
/// and what it runs) under the text.
#[allow(clippy::too_many_arguments)]
fn turn_pebble(
    mtm: MainThreadMarker,
    text: &str,
    name: &str,
    most: f64,
    style: TextStyle,
    index: usize,
    trouble: bool,
    button: Option<Button<'_>>,
    sources: Option<&str>,
) -> (Retained<Pebble>, Lines) {
    let color = Token::Ink;
    let lead = if trouble { DOT + space::S } else { 0.0 };
    let paragraph = Paragraph::new(mtm, text, style, color, true);
    let text_height = paragraph.fit(most - 2.0 * TURN_X - lead);
    let mut text_width = paragraph.frame().size.width;
    // y up: the button at the bottom, the sources over it, the text over
    // them.
    let line = sources.map(|words| {
        let view = Paragraph::new(mtm, words, Role::Small.style(), Token::Ink2, false);
        let height = view.fit(most - 2.0 * TURN_X - lead);
        text_width = text_width.max(view.frame().size.width);
        (view, height)
    });
    let made = button.map(|(title, run)| {
        let view = PebbleButton::small(mtm, title, None, title);
        view.set_trailing_icon(Some(Icon::Chevron));
        view.set_surface(Surface::Paper2);
        view.set_action(move || run());
        let size = NSSize::new(view.fitting_width(), ButtonKind::Tab.view_height());
        (view, size)
    });
    let button_under = made
        .as_ref()
        .map_or(0.0, |(_, size)| size.height + space::S);
    let under = button_under + line.as_ref().map_or(0.0, |(_, height)| height + space::XXS);
    let wide = made
        .as_ref()
        .map_or(0.0, |(_, size)| size.width - text_width - lead);
    let size = NSSize::new(
        (text_width + lead + wide.max(0.0) + 2.0 * TURN_X).ceil(),
        (text_height + under + 2.0 * TURN_Y).ceil(),
    );
    let variants = [Variant::A, Variant::B, Variant::C];
    let pebble = Pebble::new(
        mtm,
        NSRect::new(NSPoint::new(0.0, 0.0), size),
        PebbleSize::L,
        variants[index % variants.len()],
        Token::Paper2,
        Elevation::Flat,
    );
    paragraph.setFrameOrigin(NSPoint::new(TURN_X + lead, TURN_Y + under));
    pebble.addSubview(&paragraph);
    if let Some((view, _)) = &line {
        view.setFrameOrigin(NSPoint::new(TURN_X + lead, TURN_Y + button_under));
        pebble.addSubview(view);
    }
    if let Some((view, button_size)) = made {
        view.setFrame(NSRect::new(NSPoint::new(TURN_X, TURN_Y), button_size));
        pebble.addSubview(&view);
    }
    if trouble {
        let line = style.line_height;
        let dot = Pebble::new(
            mtm,
            NSRect::new(
                NSPoint::new(TURN_X, size.height - TURN_Y - line / 2.0 - DOT / 2.0),
                NSSize::new(DOT, DOT),
            ),
            PebbleSize::S,
            Variant::A,
            // The accent: visible on the bubble, calm, never alarming.
            Token::Accent,
            Elevation::Flat,
        );
        pebble.addSubview(&dot);
    }
    pebble.set_label(&format!("{name}: {text}"));
    // A line's height as the paragraph lays it, measured on one line.
    let one = Paragraph::new(mtm, "Ag", style, color, false).fit(most);
    let lines = (text_height / one).round().max(1.0);
    let lines = Lines {
        bottom: TURN_Y + under,
        pitch: text_height / lines,
    };
    (pebble, lines)
}

/// Where a turn's lines sit in its pebble: the last one's bottom, from
/// the pebble's bottom, and the height of each.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lines {
    bottom: f64,
    pitch: f64,
}

/// How much of a turn `height` tall, its lines as `lines` says, shows
/// under a cut `shown` from its bottom: whole lines only, never one
/// sliced through its letters (a line counts whole with the top of its
/// box cut, above its letters: [`LINE_KEPT`] of it showing); `None`: not
/// a line. Pure.
fn cut_height(height: f64, lines: Option<Lines>, shown: f64) -> Option<f64> {
    if shown >= height {
        return Some(height);
    }
    let Some(lines) = lines else {
        return Some(shown);
    };
    let whole = ((shown - lines.bottom) / lines.pitch + 1.0 - LINE_KEPT).floor();
    if whole < 1.0 {
        return None;
    }
    Some((lines.bottom + whole * lines.pitch).min(shown))
}

/// The share of a line's box that shows its letters whole: the rest, at
/// its top, is air over them.
const LINE_KEPT: f64 = 0.75;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plus_shows_once_begun_where_it_fits_never_while_edited() {
        // A header 288 wide, "Big window" 120, the "+" 44.
        assert!(fresh_shown(true, false, 288.0, 120.0, 44.0));
        // Nothing said yet: nothing to start afresh from.
        assert!(!fresh_shown(false, false, 288.0, 120.0, 44.0));
        // The pocket edited: nothing of a tile acts.
        assert!(!fresh_shown(true, true, 288.0, 120.0, 44.0));
        // It fits to the point, then not: whole or not at all.
        assert!(fresh_shown(true, false, 168.0, 120.0, 44.0));
        assert!(!fresh_shown(true, false, 167.0, 120.0, 44.0));
    }

    #[test]
    fn an_older_turn_is_cut_between_two_of_its_lines() {
        // Three lines of 17 over 8 points of padding, 75 tall.
        let lines = Some(Lines {
            bottom: 8.0,
            pitch: 17.0,
        });
        // Whole, it shows whole.
        assert_eq!(cut_height(75.0, lines, 80.0), Some(75.0));
        // 50 shown: two lines whole (8 + 34), not the third's bottom.
        assert_eq!(cut_height(75.0, lines, 50.0), Some(42.0));
        // The top of a line's box cut, over its letters: it stays.
        assert_eq!(cut_height(75.0, lines, 39.0), Some(39.0));
        // Not a line whole: nothing.
        assert_eq!(cut_height(75.0, lines, 20.0), None);
        // A pebble without lines (a question waiting) is cut where it is.
        assert_eq!(cut_height(75.0, None, 30.0), Some(30.0));
    }
}
