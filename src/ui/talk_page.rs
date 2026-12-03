//! The Talk place of the detail view: the conversation with the brain,
//! as a transcript that scrolls, the question waiting for a yes or no at
//! its end, and a field to write in at the bottom; over the transcript, a
//! row with the past conversations and a new one.
//!
//! Drawn from a `module::Conversation`: each turn a `paper2` pebble on the
//! sheet, the user's on the right, the creature's on the left with its
//! name over it, a note of trouble (offline, a key refused) led by a small
//! `loop` pebble; three bouncing dots while an answer is on its way; the empty
//! state before the first question. A new turn settles in from a little
//! lower. A turn's words are selected with the mouse and copied (Cmd+C,
//! the right-click menu), or copied whole with "Copy message" from a
//! right-click on the turn; a key typed while words are selected goes on
//! into the field. The field (`ChatField`: a soft filled pebble, a hairline, its
//! send button at its end) sends on Return and keeps the keyboard, and
//! grows up to four lines, the transcript making room for it. The page is
//! built again only when the conversation changes, and scrolls to its end
//! then; while an answer comes, it scrolls no further than the answer's
//! start, so a long one never runs under the eyes.
//!
//! "Past conversations" turns the transcript into their list, newest
//! first (each opens it again, or is forgotten from its end): there only
//! while the conversations are kept. "New conversation" (Cmd+N) starts
//! afresh, an answer coming stopped: the one going on goes with the past
//! ones, or is dropped when they are not kept. It is there whenever the
//! conversation can start afresh, and dim before the first question.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSAutoresizingMaskOptions, NSEvent, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::i18n::Tr;
use std::cell::Cell;

use std::ops::Range;

use crate::module::{ControlKey, Conversation, Source, Speaker, Turn};
use crate::ui::design::elevation::Elevation;
use crate::ui::design::icons::Icon;
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::{PebbleSize, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{
    ButtonContent, ButtonKind, ChatField, EmptyState, ListRow, PageScroll, Paragraph, Pebble,
    PebbleButton, RowContent, Surface,
};
use crate::ui::design::{motion, spring};
use crate::ui::pasteboard;
use crate::ui::top_down::TopDownView;

/// The widest a turn's pebble runs.
const TURN_WIDTH: f64 = 440.0;
/// Inside a turn's pebble.
const PAD_X: f64 = space::M + space::XXS;
const PAD_Y: f64 = space::S + space::XXS;
/// Between turns, and between a name and its turn.
const TURN_GAP: f64 = space::M;
const NAME_GAP: f64 = space::XS;
/// Above and below the field, at the bottom.
const BAR_PAD: f64 = space::M;

/// What the page's controls call.
pub struct TalkHandlers {
    /// What the user wrote, sent.
    pub send: Rc<dyn Fn(String)>,
    /// A button of the question waiting (yes or no), pressed.
    pub press: Rc<dyn Fn(ControlKey)>,
}

/// The page's words in the user's language.
#[derive(Clone, Debug, Default, PartialEq)]
struct Words {
    you: String,
    name: String,
    thinking: String,
    empty: String,
    send: String,
    new: String,
    past: String,
    back: String,
    forget: String,
    no_past: String,
    /// "Copy message": a turn's right-click.
    copy: String,
    /// What leads a turn's sources ("Sources:").
    sources: String,
}

/// The size of the dot that leads a note of trouble.
const DOT: f64 = 8.0;

struct Inner {
    mtm: MainThreadMarker,
    /// Itself, for the rows of the past conversations built on the way.
    me: Weak<Inner>,
    root: Retained<TopDownView>,
    scroll: PageScroll,
    field: Retained<ChatField>,
    /// Over the transcript: the past conversations, a new one.
    past: Retained<PebbleButton>,
    fresh: Retained<PebbleButton>,
    press: Rc<dyn Fn(ControlKey)>,
    /// What is drawn, to build the page only when it changes.
    drawn: RefCell<Option<(Conversation, Words)>>,
    /// The past conversations show instead of the transcript.
    browsing: Cell<bool>,
    /// A past one was picked in the list: the next conversation drawn is
    /// that one, shown instead of the list.
    picked: Cell<bool>,
    /// Where the answer coming starts in the transcript, from its top.
    anchor: Cell<Option<f64>>,
    /// The turns drawn last, so only a new one settles in.
    turns_drawn: Cell<usize>,
}

/// The page; [`TalkPage::view`] goes in the detail view.
pub struct TalkPage(Rc<Inner>);

impl TalkPage {
    pub fn new(mtm: MainThreadMarker, frame: NSRect, handlers: TalkHandlers) -> TalkPage {
        let root = TopDownView::new(mtm, frame);
        let scroll = PageScroll::new(mtm, frame);
        scroll
            .view
            .setAutoresizingMask(NSAutoresizingMaskOptions::empty());
        // A turn going on past the title or the field fades out, never
        // cut flat into a sliver.
        scroll.set_edge_fade(space::XL);
        root.addSubview(&scroll.view);
        let field = ChatField::new(mtm, 200.0, "", "");
        field.set_surface(Surface::Paper);
        root.addSubview(&field);
        let past = PebbleButton::small(mtm, "", Some(Icon::Chat), "");
        past.set_surface(Surface::Paper);
        root.addSubview(&past);
        let fresh = PebbleButton::small(mtm, "", Some(Icon::Plus), "");
        fresh.set_surface(Surface::Paper);
        fresh.set_index(1);
        root.addSubview(&fresh);
        let inner = Rc::new_cyclic(|me| Inner {
            mtm,
            me: me.clone(),
            root,
            scroll,
            field,
            past,
            fresh,
            press: handlers.press,
            drawn: RefCell::new(None),
            browsing: Cell::new(false),
            picked: Cell::new(false),
            anchor: Cell::new(None),
            turns_drawn: Cell::new(0),
        });
        let weak = Rc::downgrade(&inner);
        let send = Rc::clone(&handlers.send);
        inner.field.set_submit(move |text| {
            // Asked while the list shows: back to the conversation.
            if let Some(inner) = weak.upgrade()
                && inner.browsing.replace(false)
            {
                inner.show_browsing();
            }
            send(text)
        });
        let weak = Rc::downgrade(&inner);
        inner.past.set_action(move || {
            if let Some(inner) = weak.upgrade() {
                inner.browsing.set(!inner.browsing.get());
                inner.show_browsing();
            }
        });
        let weak = Rc::downgrade(&inner);
        inner.fresh.set_action(move || {
            if let Some(inner) = weak.upgrade() {
                inner.start_afresh();
            }
        });
        let weak = Rc::downgrade(&inner);
        inner.field.set_grown(move |_| {
            if let Some(inner) = weak.upgrade() {
                let frame = inner.root.frame();
                inner.set_frame(frame);
            }
        });
        let weak = Rc::downgrade(&inner);
        inner.scroll.set_changed(move || {
            if let Some(inner) = weak.upgrade() {
                inner.layout_transcript();
            }
        });
        inner.set_frame(frame);
        TalkPage(inner)
    }

    pub fn view(&self) -> &NSView {
        &self.0.root
    }

    pub fn set_frame(&self, frame: NSRect) {
        self.0.set_frame(frame);
    }

    /// Shows `conversation`, built anew only when it changed.
    pub fn render(&self, conversation: &Conversation, tr: &Tr) {
        let words = Words {
            you: tr.get("core.talk.you").to_string(),
            name: tr.name().to_string(),
            thinking: tr.get("core.talk.thinking").to_string(),
            empty: tr.with("core.talk.empty", &[]),
            send: tr.get("core.talk.send").to_string(),
            new: tr.get("core.talk.new").to_string(),
            past: tr.get("core.talk.past").to_string(),
            back: tr.get("core.talk.back").to_string(),
            forget: tr.get("core.talk.forget").to_string(),
            no_past: tr.with("core.talk.no_past", &[]),
            copy: tr.get("core.talk.copy").to_string(),
            sources: tr.get("core.talk.sources").to_string(),
        };
        let picked = self.0.picked.take();
        let same = self
            .0
            .drawn
            .borrow()
            .as_ref()
            .is_some_and(|(c, w)| c == conversation && *w == words);
        if same {
            if picked && self.0.browsing.replace(false) {
                self.0.show_browsing();
            }
            return;
        }
        self.0.field.set_placeholder(&conversation.hint);
        self.0.field.set_send_words(&words.send);
        let before = self.0.drawn.borrow().as_ref().map(|(c, _)| past_count(c));
        if ends_browsing(picked, before, past_count(conversation)) {
            self.0.browsing.set(false);
        }
        self.0.drawn.replace(Some((conversation.clone(), words)));
        self.0.dress_toolbar();
        // Laid out again, the transcript with it.
        self.0.set_frame(self.0.root.frame());
        self.0.scroll_to_news();
    }

    /// Shows the past conversations instead of the transcript, or back:
    /// for snapshots.
    pub fn show_past(&self, shown: bool) {
        self.0.browsing.set(shown);
        self.0.show_browsing();
    }

    /// A new conversation, as its button starts one (Cmd+N): true when
    /// there was one to start afresh from.
    pub fn start_afresh(&self) -> bool {
        self.0.start_afresh()
    }

    /// Puts the caret in the field.
    pub fn focus(&self) {
        self.0.field.focus();
    }

    /// The user is typing in the field.
    pub fn is_editing(&self) -> bool {
        self.0.field.is_editing()
    }

    /// Shows `text` in the field as if typed: for snapshots.
    pub fn type_text(&self, text: &str) {
        self.0.field.type_text(text);
    }

    /// Draws the field focused or not, whatever has the keyboard: for
    /// snapshots.
    pub fn show_field_focused(&self, focused: Option<bool>) {
        self.0.field.show_focused(focused);
    }
}

impl Inner {
    /// A new conversation asked for: back from the past ones, the caret
    /// in the field. True when there was one to start afresh from.
    fn start_afresh(&self) -> bool {
        let key = self
            .drawn
            .borrow()
            .as_ref()
            .and_then(|(conversation, _)| conversation.afresh());
        let Some(key) = key else {
            return false;
        };
        if self.browsing.replace(false) {
            self.show_browsing();
        }
        (self.press)(key);
        self.field.focus();
        true
    }

    fn set_frame(&self, frame: NSRect) {
        self.root.setFrame(frame);
        let width = frame.size.width;
        let height = frame.size.height;
        let field_width = (width - 2.0 * space::PAGE_SIDE).max(40.0);
        // Its width first: how many lines it takes follows from it.
        let old = self.field.frame().size;
        if old.width != field_width {
            self.field
                .setFrameSize(NSSize::new(field_width, old.height));
        }
        let field_height = self.field.fitting_height();
        // Under the field, the page's side margin: it does not sit wedged
        // against the sheet's edge.
        let bar = field_height + BAR_PAD + space::PAGE_SIDE;
        // Over the transcript, the row of the past ones and a new one.
        let tools = ButtonKind::Tab.view_height();
        let past_width = self.past.fitting_width().min(width / 2.0);
        self.past.setFrame(NSRect::new(
            NSPoint::new(space::PAGE_SIDE, 0.0),
            NSSize::new(past_width, tools),
        ));
        let fresh_width = self.fresh.fitting_width().min(width / 2.0);
        self.fresh.setFrame(NSRect::new(
            NSPoint::new(width - space::PAGE_SIDE - fresh_width, 0.0),
            NSSize::new(fresh_width, tools),
        ));
        // Room under the row: a turn cut by the top never touches the
        // pebble over it.
        let top = tools + space::M;
        let scroll_height = (height - bar - top).max(0.0);
        let grew = (self.scroll.view.frame().size.height - scroll_height).abs() > 0.5;
        self.scroll.view.setFrame(NSRect::new(
            NSPoint::new(0.0, top),
            NSSize::new(width, scroll_height),
        ));
        // Top down: the field under the transcript.
        self.field.setFrame(NSRect::new(
            NSPoint::new(space::PAGE_SIDE, height - bar + BAR_PAD),
            NSSize::new(field_width, field_height),
        ));
        self.layout_transcript();
        if grew {
            // The end of the conversation stays in sight over the field.
            self.scroll_to_news();
        }
    }

    /// The row over the transcript in the words drawn, as it browses.
    fn dress_toolbar(&self) {
        let drawn = self.drawn.borrow();
        let Some((conversation, words)) = drawn.as_ref() else {
            return;
        };
        let browsing = self.browsing.get();
        let (label, icon) = if browsing {
            (&words.back, Icon::Back)
        } else {
            (&words.past, Icon::Chat)
        };
        self.past.set_content(ButtonContent {
            label: label.clone(),
            icon: Some(icon),
            count: None,
        });
        self.past.set_spoken(Some(label));
        self.fresh.set_content(ButtonContent {
            label: words.new.clone(),
            icon: Some(Icon::Plus),
            count: None,
        });
        self.fresh.set_spoken(Some(&words.new));
        // The past ones only where they are kept; a new one wherever the
        // conversation can start afresh, kept or not.
        self.past.setHidden(conversation.history.is_none());
        self.fresh.setHidden(conversation.fresh.is_none());
        // Nothing said yet: nothing to start afresh from.
        self.fresh.set_enabled(conversation.afresh().is_some());
    }

    /// Browsing turned on or off: the row and the transcript follow.
    fn show_browsing(&self) {
        self.dress_toolbar();
        self.set_frame(self.root.frame());
        self.turns_drawn.set(usize::MAX);
        self.layout_transcript();
        if self.browsing.get() {
            self.scroll.scroll_to(0.0);
        } else {
            self.scroll_to_news();
        }
    }

    /// The end of the transcript in sight; while an answer comes, no
    /// further than its start.
    fn scroll_to_news(&self) {
        if self.browsing.get() {
            return;
        }
        let end = self.scroll.document.frame().size.height;
        let to = self.anchor.get().map_or(end, |at| at.min(end));
        self.scroll.scroll_to(to);
    }

    /// The transcript built again from what is drawn, top down.
    fn layout_transcript(&self) {
        self.scroll.clear();
        let drawn = self.drawn.borrow();
        let Some((conversation, words)) = drawn.as_ref() else {
            self.scroll.finish(0.0);
            return;
        };
        let mtm = self.mtm;
        let width = self.scroll.width();
        let room = (width - 2.0 * space::PAGE_SIDE).max(80.0);
        let most = room.min(TURN_WIDTH);
        let document = &self.scroll.document;
        self.anchor.set(None);
        if self.browsing.get() {
            self.layout_past(conversation, words, room);
            return;
        }
        if conversation.turns.is_empty() && !conversation.thinking {
            let empty = EmptyState::new(mtm, Icon::Chat, &words.empty);
            document.addSubview(&empty);
            let height = empty.fit(room);
            let top = ((self.scroll.visible_height() - height) / 2.0).max(space::XL);
            empty.setFrameOrigin(NSPoint::new(space::PAGE_SIDE, top.round()));
            self.scroll.finish(top + height + space::XL);
            return;
        }
        let mut y = space::M;
        let mut creature_turns = 0;
        let count = conversation.turns.len();
        let settle = count > self.turns_drawn.get() && self.turns_drawn.get() != usize::MAX;
        self.turns_drawn.set(count);
        // A key typed while a turn's text has the keyboard (it was being
        // selected) goes on into the field, as if typed there.
        let field = self.field.clone();
        let typed: Typed = Rc::new(move |event: &NSEvent| {
            field.focus();
            if let Some(text) = field.text_view() {
                text.keyDown(event);
            }
        });
        for (at, turn) in conversation.turns.iter().enumerate() {
            let user = turn.who == Speaker::User;
            let name = if user { &words.you } else { &words.name };
            let (pebble, height) = turn_pebble(mtm, turn, most, creature_turns, words, &typed);
            if !user {
                creature_turns += 1;
            }
            let last = at + 1 == count;
            if last && conversation.streaming {
                self.anchor.set(Some((y - space::S).max(0.0)));
            }
            y = place_turn(document, mtm, name, &pebble, height, user, y, width);
            if last && settle {
                settle_in(&pebble);
            }
        }
        // The dots, with what it does meanwhile (a web search) beside
        // them, under an answer coming too.
        if conversation.thinking || conversation.activity.is_some() {
            let pebble = dots_pebble(
                mtm,
                &format!("{}: {}", words.name, words.thinking),
                PAD_X,
                PAD_Y,
                Role::Body.style().line_height,
                Elevation::Raised,
                Token::Ink2,
            );
            if let Some(activity) = &conversation.activity {
                say_beside_dots(&pebble, activity, Role::Small.style(), PAD_X, most);
            }
            let height = pebble.frame().size.height;
            y = place_turn(document, mtm, &words.name, &pebble, height, false, y, width);
        }
        if let Some(confirm) = &conversation.confirm {
            let pebble = Pebble::new(
                mtm,
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(most, 10.0)),
                PebbleSize::L,
                Variant::B,
                Token::Paper2,
                Elevation::Raised,
            );
            // y up in the pebble: the buttons at the bottom, the question over them.
            let mut x = PAD_X;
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
                button.setFrame(NSRect::new(NSPoint::new(x, PAD_Y), size));
                x += size.width + space::S;
                tallest = tallest.max(size.height);
                pebble.addSubview(&button);
            }
            let question = Paragraph::new(
                mtm,
                &confirm.question,
                Role::BodyStrong.style(),
                Token::Ink,
                true,
            );
            let text_height = question.fit(most - 2.0 * PAD_X);
            question.setFrameOrigin(NSPoint::new(PAD_X, PAD_Y + tallest + space::S));
            pebble.addSubview(&question);
            pebble.set_label(&confirm.question);
            let buttons_y = PAD_Y + text_height + space::S;
            let height = buttons_y + tallest + PAD_Y;
            y = place_turn(document, mtm, &words.name, &pebble, height, false, y, width);
        }
        self.scroll.finish(y + space::S);
    }

    /// The past conversations, newest first: each a row that opens it
    /// again, with a small button at its end that forgets it.
    fn layout_past(&self, conversation: &Conversation, words: &Words, room: f64) {
        let mtm = self.mtm;
        let document = &self.scroll.document;
        let Some(history) = conversation.history.as_ref() else {
            self.scroll.finish(0.0);
            return;
        };
        if history.past.is_empty() {
            let empty = EmptyState::new(mtm, Icon::Chat, &words.no_past);
            document.addSubview(&empty);
            let height = empty.fit(room);
            let top = ((self.scroll.visible_height() - height) / 2.0).max(space::XL);
            empty.setFrameOrigin(NSPoint::new(space::PAGE_SIDE, top.round()));
            self.scroll.finish(top + height + space::XL);
            return;
        }
        let mut y = space::S;
        for (at, past) in history.past.iter().enumerate() {
            let content = RowContent::new(past.title.clone())
                .subtitle(past.when.clone())
                .icon(Icon::Chat);
            let height = content.height();
            let row = ListRow::new(mtm, content, room);
            row.set_index(at);
            row.set_surface(Surface::Paper);
            let key = history.reopen.item(at as u32);
            let press = Rc::clone(&self.press);
            let me = self.me.clone();
            row.set_action(move || {
                if let Some(inner) = me.upgrade() {
                    inner.picked.set(true);
                }
                press(key)
            });
            let forget = PebbleButton::icon_only(mtm, Icon::Close, &words.forget);
            forget.set_surface(Surface::Paper2);
            let key = history.forget.item(at as u32);
            let press = Rc::clone(&self.press);
            forget.set_action(move || press(key));
            row.set_accessory(Some(&forget));
            row.setFrame(NSRect::new(
                NSPoint::new(space::PAGE_SIDE, y),
                NSSize::new(room, height),
            ));
            document.addSubview(&row);
            y += height + space::S;
        }
        self.scroll.finish(y + space::S);
    }
}

/// How many past conversations `conversation` lists.
fn past_count(conversation: &Conversation) -> usize {
    conversation.history.as_ref().map_or(0, |h| h.past.len())
}

/// Whether the list of the past conversations gives way to the one drawn
/// now: one was picked in it, or one was begun afresh elsewhere (the one
/// going on went with the past ones). A past one reopened swaps places
/// with the one going on, so the count alone cannot tell; one forgotten
/// leaves the list where it is.
fn ends_browsing(picked: bool, before: Option<usize>, now: usize) -> bool {
    picked || before.is_some_and(|before| now > before)
}

/// A new turn settles in from a little lower and a little smaller, on
/// `spring.settle`; still with Reduce Motion.
fn settle_in(pebble: &Pebble) {
    if motion::reduced() {
        return;
    }
    let Some(layer) = pebble.layer() else {
        return;
    };
    spring::set(&layer, "transform.translation.y", spring::SETTLE_FROM_Y);
    spring::animate(
        &layer,
        "transform.translation.y",
        0.0,
        spring::Spring::SETTLE,
    );
}

/// What a key typed into a turn's text does.
type Typed = Rc<dyn Fn(&NSEvent)>;

/// A turn's pebble holding its text, at most `most` wide, and its height
/// (its frame is set to it, at the origin); a note of trouble is led by a
/// small `loop` pebble, the pages an answer drew on in a small line under
/// it, each a link. Its text is selected with the mouse, a key typed then
/// going to `typed`; its right-click copies it, or the whole turn with
/// "Copy message", on its text as around it.
fn turn_pebble(
    mtm: MainThreadMarker,
    turn: &Turn,
    most: f64,
    index: usize,
    words: &Words,
    typed: &Typed,
) -> (Retained<Pebble>, f64) {
    let trouble = turn.trouble;
    // The creature's words parted into short paragraphs when it wrote a
    // wall of them; the user's as typed. Copied, a turn stays as it came.
    let shown = if turn.who == crate::module::Speaker::Creature && !trouble {
        crate::module::talk::aired(&turn.text)
    } else {
        turn.text.clone()
    };
    let text = shown.as_str();
    let copied = turn.copied();
    let whole = Some((words.copy.as_str(), copied.as_str()));
    let lead = if trouble { DOT + space::S } else { 0.0 };
    let paragraph = Paragraph::selectable(mtm, text, Role::Body.style(), Token::Ink, whole);
    let typed_here = Rc::clone(typed);
    paragraph.set_typed(move |event| typed_here(event));
    let room = most - 2.0 * PAD_X - lead;
    let text_height = paragraph.fit(room);
    let mut text_width = paragraph.frame().size.width;
    // Under the words, the pages they drew on.
    let sources = (!turn.sources.is_empty()).then(|| {
        let (line, links) = sources_line(&words.sources, &turn.sources);
        let view = Paragraph::selectable(mtm, &line, Role::Small.style(), Token::Ink2, whole);
        view.set_links(links);
        let typed_here = Rc::clone(typed);
        view.set_typed(move |event| typed_here(event));
        let height = view.fit(room);
        text_width = text_width.max(view.frame().size.width);
        (view, height)
    });
    let under = sources
        .as_ref()
        .map_or(0.0, |(_, height)| height + space::XS);
    let size = NSSize::new(
        (text_width + 2.0 * PAD_X + lead).ceil(),
        (text_height + under + 2.0 * PAD_Y).ceil(),
    );
    let variants = [Variant::A, Variant::B, Variant::C];
    let pebble = Pebble::new(
        mtm,
        NSRect::new(NSPoint::new(0.0, 0.0), size),
        PebbleSize::L,
        variants[index % variants.len()],
        Token::Paper2,
        Elevation::Raised,
    );
    // y up in the pebble: the sources at the bottom, the words over them.
    paragraph.setFrameOrigin(NSPoint::new(PAD_X + lead, PAD_Y + under));
    pebble.addSubview(&paragraph);
    if let Some((view, _)) = &sources {
        view.setFrameOrigin(NSPoint::new(PAD_X + lead, PAD_Y));
        pebble.addSubview(view);
    }
    if trouble {
        let line = Role::Body.style().line_height;
        // y up in the pebble: the dot in the middle of the first line.
        let dot = Pebble::new(
            mtm,
            NSRect::new(
                NSPoint::new(PAD_X, size.height - PAD_Y - line / 2.0 - DOT / 2.0),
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
    pebble.set_label(text);
    // On the pebble's padding, around the text: the whole turn.
    let menu = pasteboard::copy_menu(mtm, &words.copy, &copied);
    // SAFETY: a menu the pebble retains.
    unsafe { pebble.setMenu(Some(&menu)) };
    (pebble, size.height)
}

/// The line under an answer that drew on pages: `label` ("Sources:"), then
/// each page by its host, a dot between two; and where each host is in
/// it (bytes) with its address, for its link. Pure.
pub(crate) fn sources_line(
    label: &str,
    sources: &[Source],
) -> (String, Vec<(Range<usize>, String)>) {
    let mut line = label.to_string();
    let mut links = Vec::new();
    for (at, source) in sources.iter().enumerate() {
        line.push_str(if at == 0 { " " } else { " \u{b7} " });
        let start = line.len();
        line.push_str(&source.host());
        links.push((start..line.len(), source.url.clone()));
    }
    (line, links)
}

/// `words` beside the dots of `pebble` ([`dots_pebble`]'s, `pad` its
/// padding), on one line cut at its end, the pebble widened for them, at
/// most `most` wide; VoiceOver hears them as its name.
pub(crate) fn say_beside_dots(
    pebble: &Pebble,
    words: &str,
    style: crate::ui::design::typography::TextStyle,
    pad: f64,
    most: f64,
) {
    let mtm = pebble.mtm();
    let size = pebble.frame().size;
    // Where the three dots end: as `dots_pebble` lays them.
    let dots_end = pad + 3.0 * 4.5 + 2.0 * 3.0;
    let x = dots_end + space::S;
    let line = Paragraph::new(mtm, words, style, Token::Ink2, false);
    let height = line.fit((most - x - pad).max(20.0));
    let width = line.frame().size.width;
    // y up in the pebble: in the middle, as the dots.
    line.setFrameOrigin(NSPoint::new(x, ((size.height - height) / 2.0).round()));
    pebble.addSubview(&line);
    pebble.setFrameSize(NSSize::new((x + width + pad).ceil(), size.height));
    pebble.set_label(words);
}

/// A bubble holding only three small dots, bouncing one after the other
/// like jelly while an answer is on its way (still under Reduce Motion):
/// no words, `label` ("Thinking...") is for VoiceOver. `pad` and `pad_y`:
/// the bubble's padding, `line`: one line of its words, so it stands as
/// tall as a one-line answer.
pub(crate) fn dots_pebble(
    mtm: MainThreadMarker,
    label: &str,
    pad: f64,
    pad_y: f64,
    line: f64,
    elevation: Elevation,
    color: Token,
) -> Retained<Pebble> {
    use objc2_core_foundation::{CGPoint, CGRect, CGSize};
    use objc2_foundation::{NSNumber, NSString};
    use objc2_quartz_core::{CABasicAnimation, CALayer, CAMediaTiming, CAMediaTimingFunction};
    const SIDE: f64 = 4.5;
    const GAP: f64 = 3.0;
    let size = NSSize::new(
        (3.0 * SIDE + 2.0 * GAP + 2.0 * pad).ceil(),
        (line + 2.0 * pad_y).ceil(),
    );
    let pebble = Pebble::new(
        mtm,
        NSRect::new(NSPoint::new(0.0, 0.0), size),
        PebbleSize::L,
        Variant::B,
        Token::Paper2,
        elevation,
    );
    pebble.set_label(label);
    let Some(layer) = pebble.layer() else {
        return pebble;
    };
    let palette = crate::ui::design::palette::for_view(&pebble);
    // y up in the pebble: in the middle, a touch low so the hop stays inside.
    let mid = size.height / 2.0 - 1.0;
    let x0 = pad;
    let still = motion::reduced();
    for i in 0..3 {
        let dot = CALayer::new();
        dot.setFrame(CGRect::new(
            CGPoint::new(x0 + i as f64 * (SIDE + GAP), mid - SIDE / 2.0),
            CGSize::new(SIDE, SIDE),
        ));
        dot.setCornerRadius(SIDE / 2.0);
        dot.setBackgroundColor(Some(&palette.cg(color)));
        layer.addSublayer(&dot);
        if still {
            continue;
        }
        let hop = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str(
            "transform.translation.y",
        )));
        // SAFETY: numbers, as a translation animation takes.
        unsafe {
            hop.setFromValue(Some(&NSNumber::new_f64(0.0)));
            hop.setToValue(Some(&NSNumber::new_f64(3.5)));
        }
        hop.setDuration(0.34);
        hop.setAutoreverses(true);
        hop.setRepeatCount(f32::INFINITY);
        // One after the other, a wave through the three.
        hop.setBeginTime(objc2_quartz_core::CACurrentMediaTime() + i as f64 * 0.14);
        hop.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(unsafe {
            objc2_quartz_core::kCAMediaTimingFunctionEaseInEaseOut
        })));
        dot.addAnimation_forKey(&hop, Some(&NSString::from_str("hop")));
    }
    pebble
}

/// `pebble` placed at `y` under its speaker's name (the user's on the
/// right), in a document `width` wide; returns where the next turn starts.
#[allow(clippy::too_many_arguments)]
fn place_turn(
    document: &NSView,
    mtm: MainThreadMarker,
    name: &str,
    pebble: &Pebble,
    height: f64,
    user: bool,
    y: f64,
    width: f64,
) -> f64 {
    let label = Paragraph::new(mtm, name, Role::Label.style(), Token::Ink2, false);
    let label_height = label.fit(TURN_WIDTH);
    let label_width = label.frame().size.width;
    let pebble_width = pebble.frame().size.width;
    let (label_x, pebble_x) = if user {
        (
            width - space::PAGE_SIDE - label_width,
            width - space::PAGE_SIDE - pebble_width,
        )
    } else {
        (space::PAGE_SIDE, space::PAGE_SIDE)
    };
    label.setFrameOrigin(NSPoint::new(label_x.round(), y));
    document.addSubview(&label);
    let top = y + label_height + NAME_GAP;
    pebble.setFrame(NSRect::new(
        NSPoint::new(pebble_x.round(), top),
        NSSize::new(pebble_width, height),
    ));
    document.addSubview(pebble);
    top + height + TURN_GAP
}

#[cfg(test)]
mod tests {
    use super::ends_browsing;

    #[test]
    fn a_past_one_picked_shows_it_though_the_count_stays() {
        assert!(ends_browsing(true, Some(3), 3), "reopened, swapped places");
        assert!(
            ends_browsing(true, Some(3), 2),
            "reopened from an empty one"
        );
    }

    #[test]
    fn a_fresh_one_begun_elsewhere_shows_it() {
        assert!(ends_browsing(false, Some(2), 3));
    }

    #[test]
    fn a_past_one_forgotten_keeps_the_list() {
        assert!(!ends_browsing(false, Some(3), 2));
        assert!(!ends_browsing(false, Some(3), 3), "nothing new");
        assert!(!ends_browsing(false, None, 4), "first drawing");
    }
}
