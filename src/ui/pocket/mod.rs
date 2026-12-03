//! The pocket: on a left click the creature pulls a few cards out of it,
//! with what matters at a glance, and a "See all" pebble that opens the
//! detail view.
//!
//! A key panel floating over everything, its case as big as the cards
//! (`layout`), above the creature's head. The cards come out of the head
//! one after the other, nearest first, on the habitat's emergence springs
//! (the terrarium's opening), and go back in together; with Reduce Motion
//! they fade. Clicks outside the case go through to what is under it.
//! Esc, a click elsewhere or a second click on the creature close it: the
//! panel tells its closures, the core decides.
//!
//! A card whose module has a panel opens it as a sheet when clicked
//! (`card`, `panel`): the card grows on a spring into a sheet at its own
//! size floating over the pocket, which stays still under a veil
//! (`grow`), its texts giving way to the panel's; the back chevron, Esc
//! or a click on the veiled pocket close it the same way back, a click
//! elsewhere closes the pocket with it, and the keyboard goes into it and
//! back to the card. The window grows once to hold the sheet before it
//! grows, never while it does. The panel's Settings link is the only way
//! from a card to Settings. The edit mode's picker floats over the pocket
//! edited the same way, out of the "+" it is open on and back into it
//! (`edit::picker`).
//!
//! The profile in use shapes it ([`PocketLook`]): compact or comfortable,
//! above the head or beside the creature (or wherever there is room),
//! and with the brain on, the Ask field under the cards (or over them)
//! or the chat itself (`chat`), a tile of the grid as a card is
//! ([`Board`]). Each card shows
//! as its slot says (`card::Look`), a card placed big or across the grid
//! with its module's blocks besides its reading (`more`). A cell no tile
//! covers is empty: the desktop shows through it and a click there goes
//! to what is under it. The keyboard: the
//! arrows move between the cards, Return opens one, Tab goes to the chat,
//! Esc closes, `?` shows the keys (`help`).

pub mod card;
pub mod chat;
pub mod clips;
pub mod cup;
pub mod daily;
pub mod edit;
pub mod flip;
pub mod gauge;
pub mod grow;
pub mod help;
pub mod layout;
pub mod mac_views;
pub mod monitor;
pub mod more;
pub mod note_sheet;
pub mod painted;
pub mod panel;
pub mod sentence;
pub mod stall;
pub mod switch;
pub mod text;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ptr::NonNull;
use std::rc::{Rc, Weak};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityGroupRole, NSAppearance, NSAppearanceCustomization, NSEvent,
    NSScreen, NSView, NSWindow, NSWindowOrderingMode,
};
use objc2_core_foundation::{CGFloat, CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGMutablePath;
use objc2_foundation::{
    NSArray, NSNumber, NSPoint, NSRect, NSRunLoop, NSRunLoopCommonModes, NSSize, NSString, NSTimer,
    NSValue,
};
use objc2_quartz_core::{
    CABasicAnimation, CACurrentMediaTime, CAKeyframeAnimation, CALayer, CAMediaTiming,
    CAShapeLayer, CATransaction, CATransform3D, NSValueCATransform3DAdditions,
    kCAFillModeBackwards,
};

use crate::i18n::Tr;
use crate::module::pocket::{self, Ask, AskAt, Direction, Grid, Position};
use crate::module::{Block, Card, ControlKey, Conversation, Panel};
use crate::ui::cursor;
use crate::ui::design::elevation::Elevation;
use crate::ui::design::habitat;
use crate::ui::design::icons::Icon;
use crate::ui::design::motion;
use crate::ui::design::palette::{self, Token};
use crate::ui::design::pebble::{self, PebbleSize, Radii, Variant};
use crate::ui::design::spring::REDUCED_FADE;
use crate::ui::design::views::{
    ButtonKind, ChatField, EmptyState, Pebble, PebbleButton, State, Surface, skin,
};
use crate::ui::floating::{self, FloatStyle};
use crate::ui::key_panel::KeyPanel;
use crate::ui::privacy;
use crate::ui::settings_page::SendInput;
use crate::ui::terrarium::click::ClickView;
use crate::ui::terrarium::opening::{self, FRAME_RATE, Placement};
use crate::ui::terrarium::scenery;
use crate::ui::top_down::TopDownView;
use crate::ui::window_watch::WindowWatch;
pub use card::Look as CardLook;
use card::{CardView, Open, Shape};
use chat::{ChatHandlers, ChatView};
use edit::frame::{EditCard, EditChat, EditField, TRAY_PAD};
use edit::picker::PickerView;
use edit::{EditData, EditFrame, EditHandlers, EditPose, EditWords};
use help::{HelpView, KeyLine};
use layout::{Arranged, Cells, Spot};
use panel::PanelView;

/// What the case keeps clear of the screen's visible edges.
const SCREEN_MARGIN: f64 = 8.0;
/// Between two cards coming out of the creature.
const STAGGER: f64 = 0.035;
/// Between two cards going back in, the farthest first, and the most
/// the last one waits: quicker than out, so a close never drags.
const CLOSE_STAGGER: f64 = 0.018;
const CLOSE_STAGGER_MOST: f64 = 0.09;
/// The empty state's card.
const EMPTY_WIDTH: f64 = 300.0;
/// Around the Ask field on its pebble.
const ASK_PAD: f64 = 8.0;
/// The least a card is tall, to tell how many rows a screen holds:
/// comfortable, compact.
const SHORTEST_CARD: f64 = 88.0;
const SHORTEST_COMPACT: f64 = 70.0;
/// The place of Tab among the keys the overlay lists.
const KEY_TAB: usize = 2;
/// The line of Cmd+N among the keys shown: only with the chat's tile.
const KEY_NEW: usize = 3;

/// Whether Cmd+N reaches the chat's tile: the chat in sight, so not under
/// a card's panel or the keys, nor while the pocket is edited. A
/// conversation never goes without the tile showing it go.
fn afresh_in_reach(chat: bool, panel: bool, keys: bool, editing: bool) -> bool {
    chat && !panel && !keys && !editing
}
/// The creature's body when nothing told it (snapshots): around the head.
const BODY: NSSize = NSSize::new(110.0, 120.0);
/// How long a card coming out of the creature takes to settle, about.
const OPENING_SETTLE: f64 = 0.4;

/// What the screen has room for where the pocket opens, in one look: the
/// columns (five at most) and rows of the shortest card, and the height
/// the tiles may take there (the footer and the Ask field left out).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub columns: u8,
    pub rows: u8,
    look: PocketLook,
    height: f64,
}

/// How the pocket shows, from the profile in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PocketLook {
    pub compact: bool,
    pub position: Position,
    /// Where the conversation goes: nowhere, the Ask field, or the chat's
    /// tile (where [`Board::chat`] says).
    pub ask: Ask,
    /// Where the Ask field sits: under the cards or over them.
    pub ask_at: AskAt,
}

impl Default for PocketLook {
    fn default() -> Self {
        Self {
            compact: false,
            position: Position::Above,
            ask: Ask::None,
            ask_at: AskAt::Bottom,
        }
    }
}

impl PocketLook {
    fn cells(self) -> Cells {
        Cells::of(self.compact)
    }

    /// The least a row is tall: the shortest card.
    fn shortest(self) -> f64 {
        if self.compact {
            SHORTEST_COMPACT
        } else {
            SHORTEST_CARD
        }
    }
}

/// The grid the core lays the tiles in, beyond the cards: the chat's
/// tile, the grid's size, and whether its empty rows keep their room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Board {
    /// The chat's tile, while the pocket shows it (the look says
    /// [`Ask::Chat`] and a conversation is held).
    pub chat: Option<Spot>,
    pub columns: usize,
    pub rows: usize,
    /// A fixed grid, and any grid while it is edited: its empty rows keep
    /// the shortest card's height and the case the grid's whole width.
    pub keep_empty: bool,
}

impl Board {
    fn shape(self, look: PocketLook) -> layout::Shape {
        layout::Shape {
            columns: self.columns,
            rows: self.rows,
            keep_empty: self.keep_empty,
            least: look.shortest(),
        }
    }
}

pub struct PocketHandlers {
    /// Esc in the panel.
    pub escape: Rc<dyn Fn()>,
    /// The panel lost the keyboard (a click elsewhere).
    pub resigned: Rc<dyn Fn()>,
    /// The "See all" pebble.
    pub see_all: Rc<dyn Fn()>,
    /// The Settings link of a card's panel: opens Settings on the page of
    /// the module it came from.
    pub settings: Rc<dyn Fn(&'static str)>,
    /// What the user wrote in the Ask field or the chat, sent with Return.
    pub ask: Rc<dyn Fn(String)>,
    /// A button of the question waiting in the chat (yes or no), pressed.
    pub press: Rc<dyn Fn(ControlKey)>,
    /// The chat's "History": the Talk place.
    pub talk: Rc<dyn Fn()>,
}

pub struct PocketWindow {
    shell: Rc<Shell>,
}

struct Words {
    see_all: String,
    /// What VoiceOver and the tooltip say of the Edit pencil.
    edit: String,
    /// The "Hide" pebble beside "See all", and what VoiceOver says of it.
    hide: String,
    hide_spoken: String,
    empty: String,
    label: String,
    /// What a click on a card that opens its panel does, to VoiceOver.
    opens: String,
    /// The panel's own controls.
    panel: panel::Words,
    chat: chat::Words,
    keys_title: String,
    keys: Vec<KeyLine>,
}

/// A sheet floating over the pocket (or on its way in or out): a card's
/// panel, or the edit mode's picker.
struct Opened {
    holds: Holds,
    /// A clear view over the whole pocket, under the sheet: a click on
    /// the pocket closes the sheet, nothing in it is pressed meanwhile.
    shield: Retained<NSView>,
    /// The veil that dims the pocket under the sheet, in the shapes of
    /// what the pocket shows (the desktop between them stays clear).
    veil: Retained<NSView>,
    veil_shape: Retained<CAShapeLayer>,
    /// What it grows out of (a card, a "+") and the sheet's frame, in
    /// the case, as last laid out.
    from: Cell<NSRect>,
    to: Cell<NSRect>,
    /// Where it stands: open, or on its way in or out since `at`.
    step: Cell<Step>,
}

/// What a sheet holds.
enum Holds {
    /// A card's panel, out of its card (`key`); `keyboard`: opened from
    /// the keyboard, which goes back to the card.
    Panel {
        view: Rc<PanelView>,
        key: ControlKey,
        keyboard: bool,
    },
    /// The edit mode's picker, out of the "+" it is open on.
    Picker(Rc<PickerView>),
}

impl Holds {
    /// Its pebble, which grows.
    fn sheet(&self) -> &Retained<Pebble> {
        match self {
            Holds::Panel { view, .. } => &view.sheet,
            Holds::Picker(picker) => &picker.sheet,
        }
    }

    fn panel(&self) -> Option<&Rc<PanelView>> {
        match self {
            Holds::Panel { view, .. } => Some(view),
            Holds::Picker(_) => None,
        }
    }

    fn picker(&self) -> Option<&Rc<PickerView>> {
        match self {
            Holds::Picker(picker) => Some(picker),
            Holds::Panel { .. } => None,
        }
    }

    /// The card a panel grew out of: its module and key.
    fn card(&self) -> Option<(&'static str, ControlKey)> {
        match self {
            Holds::Panel { view, key, .. } => Some((view.module(), *key)),
            Holds::Picker(_) => None,
        }
    }

    /// Where the motion stands, drawn.
    fn apply(&self, pose: &grow::Pose) {
        match self {
            Holds::Panel { view, .. } => view.apply(pose),
            Holds::Picker(picker) => picker.apply(pose),
        }
    }

    /// The pose `p` of the way out of `from` to `to`: a card's texts
    /// carried by its panel, a "+" with nothing to carry.
    fn pose(&self, from: NSRect, to: NSRect, p: f64) -> grow::Pose {
        match self {
            Holds::Panel { .. } => grow::pose(from, to, p),
            Holds::Picker(_) => grow::pose_from_place(from, to, p),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Open,
    Opening { at: f64 },
    Closing { at: f64 },
}

/// A card the pocket holds the height of: its module and key, and its
/// width in points.
type HeldCard = ((&'static str, ControlKey), i64);

/// The empty state and the card it sits on.
struct Empty {
    pebble: Retained<Pebble>,
    state: Retained<EmptyState>,
}

struct Shell {
    mtm: MainThreadMarker,
    panel: Retained<KeyPanel>,
    _watch: Retained<WindowWatch>,
    /// The panel's content.
    stage: Retained<NSView>,
    /// What fades with Reduce Motion.
    whole: Retained<NSView>,
    /// The cards' box (y-up), the only part that takes the mouse.
    case: Retained<NSView>,
    cards: RefCell<Vec<CardView>>,
    /// Where each card goes, from the core; `None`: two columns in order.
    spots: RefCell<Option<Vec<Spot>>>,
    /// How each card shows, from the core.
    looks: RefCell<Vec<CardLook>>,
    /// Each card's module's blocks, for a card placed big or across.
    more: RefCell<Vec<Vec<Block>>>,
    /// The grid the core laid them in: the chat's tile, the empty rows.
    board: Cell<Board>,
    /// How the pocket shows.
    look: Cell<PocketLook>,
    /// The creature's body on screen, for a pocket beside it.
    body: Cell<Option<NSRect>>,
    /// The conversation held, if any.
    conversation: RefCell<Option<Conversation>>,
    /// The chat in the pocket, shown on its tile.
    chat: ChatView,
    /// The keys, over the pocket while shown.
    help: RefCell<Option<HelpView>>,
    empty: RefCell<Option<Empty>>,
    footer: Retained<PebbleButton>,
    /// "Hide", on the left of the footer's row, while the core gave it
    /// something to do (`PocketWindow::set_hide`).
    hide: Retained<PebbleButton>,
    hides: Cell<bool>,
    /// It fits on the footer's row beside "See all", as last laid out.
    hide_fits: Cell<bool>,
    /// The Edit pencil, right of "Hide" and beside "See all", while the
    /// core gave it something to do (`PocketWindow::set_edit`): the
    /// pocket's edit mode, as the creature's menu opens it.
    edit: Retained<PebbleButton>,
    edits: Cell<bool>,
    /// It fits on the footer's row, as last laid out.
    edit_fits: Cell<bool>,
    /// The Ask field at the top, on its pebble, shown while the brain is on.
    ask: Retained<Pebble>,
    ask_field: Retained<ChatField>,
    see_all: Rc<dyn Fn()>,
    settings: Rc<dyn Fn(&'static str)>,
    /// What a card that opens its panel calls (the shell, weakly).
    open: Open,
    words: RefCell<Words>,
    /// The panels of the modules shown, and what their controls send through.
    panels: RefCell<Vec<(&'static str, Panel)>>,
    send: RefCell<Option<SendInput>>,
    /// The panel open, if any, and the timer stepping its motion.
    opened: RefCell<Option<Opened>>,
    stepper: RefCell<Option<Retained<NSTimer>>>,
    /// How tall the case may be above the head, on its screen.
    room: Cell<f64>,
    /// How tall the cards may be where the pocket opens, the footer, the
    /// Ask field and the chat on top left out: as the last
    /// [`PocketWindow::grid_room_in`] counted it.
    cards_room: Cell<f64>,
    /// The creature's head on screen, and in the case.
    head: Cell<NSPoint>,
    anchor: Cell<NSPoint>,
    /// Counts openings and closings: a closing only finishes if nothing
    /// started since.
    motion: Cell<u64>,
    closing: Cell<bool>,
    mark: RefCell<Option<Retained<TopDownView>>>,
    /// The edit mode, while the pocket is edited in place.
    editing: RefCell<Option<Rc<EditFrame>>>,
    edit_words: RefCell<Rc<EditWords>>,
    /// When the cards last came out of the creature, media time.
    opened_at: Cell<f64>,
    /// The tallest each card has been since the pocket came out, by card
    /// and width (`layout::steady`).
    held: RefCell<HashMap<HeldCard, f64>>,
    /// While it is edited: what sees a click in another app (a nudge).
    clicks: RefCell<Option<Retained<objc2::runtime::AnyObject>>>,
    /// The last nudge, media time: a click both seen elsewhere and taking
    /// the keyboard away nudges once.
    nudged_at: Cell<f64>,
    /// Itself, weakly: for the closures it hands out after it is made.
    me: Weak<Shell>,
}

impl PocketWindow {
    pub fn new(mtm: MainThreadMarker, tr: &Tr, handlers: PocketHandlers) -> Self {
        let shell = Rc::new_cyclic(|me: &Weak<Shell>| {
            let weak = me.clone();
            let open: Open = Rc::new(move |module, key, keyboard| {
                if let Some(shell) = weak.upgrade() {
                    Shell::open_panel(&shell, module, key, keyboard);
                }
            });
            Shell::new(mtm, handlers, open, me.clone())
        });
        shell.restring(tr);
        Shell::watch(&shell);
        let weak = Rc::downgrade(&shell);
        shell.panel.set_on_key(Rc::new(move |event| {
            weak.upgrade()
                .is_some_and(|shell| Shell::key(&shell, event))
        }));
        // Cmd-Z while it is edited: the last gesture undone.
        let can = Rc::downgrade(&shell);
        let run = Rc::downgrade(&shell);
        shell.panel.set_on_undo((
            Rc::new(move || {
                can.upgrade()
                    .is_some_and(|shell| shell.editing.borrow().is_some())
            }),
            Rc::new(move || {
                let frame = run
                    .upgrade()
                    .and_then(|shell| shell.editing.borrow().clone());
                if let Some(frame) = frame {
                    frame.undo();
                }
            }),
        ));
        shell.layout();
        Self { shell }
    }

    /// Shows `cards` (the module each came from, and the card), in order,
    /// or the empty state without any; `panels` are what the cards of
    /// those modules open; their actions send through `send`. Cards of the
    /// same shapes as before are updated in place, and so is the panel
    /// open.
    pub fn render(
        &self,
        cards: &[(&'static str, Card)],
        panels: &[(&'static str, Panel)],
        send: &SendInput,
    ) {
        Shell::render(
            &self.shell,
            cards,
            None,
            &[],
            &[],
            Board::default(),
            panels,
            send,
        );
    }

    /// As [`PocketWindow::render`], each card at its spot in the grid
    /// (`spots`, one per card, else two columns in order) and shown as
    /// its look says (`looks`, one per card, else as cards always were).
    pub fn render_at(
        &self,
        cards: &[(&'static str, Card)],
        spots: &[Spot],
        looks: &[CardLook],
        panels: &[(&'static str, Panel)],
        send: &SendInput,
    ) {
        self.render_in(cards, spots, looks, &[], Board::default(), panels, send);
    }

    /// As [`PocketWindow::render_at`], in the grid `board` says (the
    /// chat's tile, the grid's empty rows kept or not), each card placed
    /// big or across with its module's blocks (`more`, one list per card,
    /// else none).
    #[allow(clippy::too_many_arguments)]
    pub fn render_in(
        &self,
        cards: &[(&'static str, Card)],
        spots: &[Spot],
        looks: &[CardLook],
        more: &[Vec<Block>],
        board: Board,
        panels: &[(&'static str, Panel)],
        send: &SendInput,
    ) {
        let spots = (spots.len() == cards.len()).then(|| spots.to_vec());
        Shell::render(&self.shell, cards, spots, looks, more, board, panels, send);
    }

    /// How the pocket shows (from the profile in use): the cards follow at
    /// the next render.
    pub fn set_look(&self, look: PocketLook) {
        let shell = &self.shell;
        if shell.look.replace(look) == look {
            return;
        }
        shell.chat.set_compact(look.compact);
        shell.show_talk();
        shell.relayout();
    }

    /// The creature's body on screen: a pocket beside it opens clear of it.
    pub fn set_body(&self, body: Option<NSRect>) {
        self.shell.body.set(body);
    }

    /// The conversation a module holds, if any: the Ask field's hint, the
    /// chat's turns, its question waiting. Shown as the look says.
    pub fn set_conversation(&self, conversation: Option<&Conversation>) {
        let shell = &self.shell;
        let same = shell.conversation.borrow().as_ref() == conversation;
        if same {
            return;
        }
        shell.conversation.replace(conversation.cloned());
        let words = shell.words.borrow().chat.clone();
        if let Some(conversation) = conversation {
            shell.ask_field.set_placeholder(&conversation.hint);
            shell.ask_field.set_placeholder_shorter(&words.shorter);
        }
        shell.chat.set_conversation(conversation, &words);
        shell.show_talk();
        shell.relayout();
    }

    /// How many columns and rows of cards the screen holds where the
    /// pocket opens from the head at `head` (on screen), the Ask field
    /// left out.
    pub fn grid_room(&self, head: NSPoint) -> (u8, u8) {
        self.grid_room_in(head, self.shell.visible_at(head))
    }

    /// As [`PocketWindow::grid_room`], on a screen whose visible frame is
    /// `visible`.
    pub fn grid_room_in(&self, head: NSPoint, visible: NSRect) -> (u8, u8) {
        let room = self.room_in(self.shell.look.get(), head, visible);
        self.shell.cards_room.set(room.height);
        (room.columns, room.rows)
    }

    /// What the screen holds where the pocket opens from the head at
    /// `head` (on screen) in `look`, whatever look it shows now.
    pub fn room(&self, look: PocketLook, head: NSPoint) -> Room {
        self.room_in(look, head, self.shell.visible_at(head))
    }

    /// As [`PocketWindow::room`], on a screen whose visible frame is
    /// `visible`.
    pub fn room_in(&self, look: PocketLook, head: NSPoint, visible: NSRect) -> Room {
        let shell = &self.shell;
        let body = shell.body_at(head);
        let gap = habitat::current().emergence.gap;
        let cells = look.cells();
        let editing = shell.editing.borrow().is_some();
        // While it is edited the rows are the ones it shows outside the
        // edit mode (none is cut for the bar: the case comes down over
        // the head for the time of it), its columns within the tray.
        let footer = ButtonKind::Tab.view_height() + cells.gap;
        let ask = if look.ask == Ask::Field {
            space_m() + 2.0 * ASK_PAD + cells.gap
        } else {
            0.0
        };
        let mut rooms = Rooms::of(head, body, visible, gap);
        if editing {
            let aside = 2.0 * TRAY_PAD;
            rooms.wide -= aside;
            rooms.left -= aside;
            rooms.right -= aside;
        }
        let tall = rooms.tall - footer - ask;
        let high = rooms.above - footer - ask;
        let row = look.shortest();
        let most = *Grid::COLUMNS.end();
        let fit = |width: f64, height: f64| {
            let (columns, rows) = layout::room_in(width, height, row, cells);
            (columns.min(most), rows)
        };
        let above = (fit(rooms.wide, high), high);
        let left = (fit(rooms.left, tall), tall);
        let right = (fit(rooms.right, tall), tall);
        let cells_of = |((c, r), _): ((u8, u8), f64)| usize::from(c) * usize::from(r);
        // A side that cannot hold a column gives the other side, then
        // above, as `layout::side` will place it.
        let holds = |room: f64| room >= cells.column;
        let (holds_left, holds_right) = (holds(rooms.left), holds(rooms.right));
        let (room, height) = match look.position {
            Position::Above => above,
            Position::Left if holds_left => left,
            Position::Right if holds_right => right,
            Position::Left | Position::Right if holds_left || holds_right => {
                if holds_left {
                    left
                } else {
                    right
                }
            }
            Position::Left | Position::Right => above,
            Position::Auto => [left, right].into_iter().fold(above, |best, each| {
                if cells_of(each) > cells_of(best) {
                    each
                } else {
                    best
                }
            }),
        };
        Room {
            columns: room.0,
            rows: room.1,
            look,
            height: height.max(0.0),
        }
    }

    /// Whether `cards` at their `spots`, each shown as its `looks` says,
    /// in the grid `board` says (the chat's tile at its least height),
    /// fit the height the last [`PocketWindow::grid_room_in`] counted: that
    /// count takes the shortest card for a row, and a real card is often
    /// taller (its buttons, a second line), so the pocket may hold a row
    /// less than it says. Measured as the cards will be drawn.
    pub fn holds(
        &self,
        cards: &[(&'static str, Card)],
        spots: &[Spot],
        looks: &[CardLook],
        more: &[Vec<Block>],
        board: Board,
    ) -> bool {
        let room = Room {
            columns: 0,
            rows: 0,
            look: self.shell.look.get(),
            height: self.shell.cards_room.get(),
        };
        self.holds_in(&room, cards, spots, looks, more, board)
    }

    /// As [`PocketWindow::holds`], in `room`. A card placed big or across
    /// the grid counts the blocks it shows (`more`, by card; none past
    /// its end).
    pub fn holds_in(
        &self,
        room: &Room,
        cards: &[(&'static str, Card)],
        spots: &[Spot],
        looks: &[CardLook],
        more: &[Vec<Block>],
        board: Board,
    ) -> bool {
        let look = room.look;
        let cells = look.cells();
        let mtm = self.shell.mtm;
        let mut heights: Vec<f64> = cards
            .iter()
            .zip(spots)
            .zip(looks)
            .enumerate()
            .map(|(index, (((_, card), spot), shows))| {
                let shows = CardLook {
                    compact: look.compact,
                    ..*shows
                };
                let blocks = more.get(index).map_or(&[][..], Vec::as_slice);
                card::height_with(card, spot.width_in(cells), shows, |width, columns| {
                    if blocks.is_empty() {
                        0.0
                    } else {
                        more::wanted(mtm, blocks, width, columns)
                    }
                })
            })
            .collect();
        let mut spots = spots[..heights.len().min(spots.len())].to_vec();
        if let Some(chat) = board.chat {
            spots.push(chat);
            heights.push(chat::least_tile(look.compact, chat.tall));
        }
        layout::holds(&spots, &heights, cells, board.shape(look), room.height)
    }

    /// The keyboard on the `index`th card, if it takes it (a switch, or a
    /// card that opens its panel), else on the first card that does.
    /// With a panel open over the cards, the panel takes it.
    pub fn focus_card(&self, index: usize) {
        let shell = &self.shell;
        if self.focus_edit() {
            return;
        }
        if shell.focus_panel() {
            return;
        }
        let cards = shell.cards.borrow();
        let shown = |view: &&CardView| !view.pebble.isHidden();
        let hit = cards
            .get(index)
            .filter(shown)
            .and_then(|view| view.hit())
            .or_else(|| cards.iter().filter(shown).find_map(|view| view.hit()));
        if let Some(hit) = hit {
            shell.panel.makeFirstResponder(Some(hit));
        }
    }

    /// Esc: puts the keys away, else closes the panel open, if any
    /// (true), else does nothing. In the edit mode: the keys, then a pop,
    /// else the edit mode ends, the pocket staying out (always true).
    pub fn escape(&self) -> bool {
        let frame = self.shell.editing.borrow().clone();
        if let Some(frame) = frame {
            if frame.escape() {
                self.end_edit();
            }
            return true;
        }
        if self.shell.help_shown() {
            self.shell.show_help(false);
            return true;
        }
        Shell::close_panel(&self.shell)
    }

    /// Shows the keys over the pocket, or puts them away: `?`, and for
    /// snapshots.
    pub fn show_help(&self, shown: bool) {
        self.shell.show_help(shown);
    }

    /// Comes out of the creature whose head is at `head` (on screen).
    pub fn show(&self, head: NSPoint) {
        let shell = &self.shell;
        let reopening = self.is_visible();
        shell.head.set(head);
        if !reopening {
            // Out afresh: each card measured as it is now.
            shell.held.borrow_mut().clear();
        }
        shell.place_over(head, shell.visible_at(head));
        shell.closing.set(false);
        if !reopening {
            shell.play_opening();
            CATransaction::flush();
        }
        shell.panel.makeKeyAndOrderFront(None);
    }

    /// A new conversation from the chat's tile, as its "+" starts one
    /// (Cmd+N): true when the chat is in sight (no panel or keys over
    /// it, the pocket not edited) and had one to start afresh from.
    pub fn start_afresh(&self) -> bool {
        let shell = &self.shell;
        afresh_in_reach(
            shell.chat_shown(),
            shell.opened.borrow().is_some(),
            shell.help_shown(),
            shell.editing.borrow().is_some(),
        ) && shell.chat.start_afresh()
    }

    /// Puts the caret in the chat's field or the Ask field, whichever
    /// shows; with a panel open over them, the panel takes the keyboard.
    pub fn focus_ask(&self) {
        if self.focus_edit() {
            return;
        }
        if self.shell.focus_panel() {
            return;
        }
        self.shell.focus_field();
    }

    /// While it is edited (the cards and the chat inert): the keyboard
    /// back to the pocket, on the edit mode's grid (true). Nothing
    /// outside the edit mode (false).
    pub fn focus_edit(&self) -> bool {
        let frame = self.shell.editing.borrow().clone();
        let Some(frame) = frame else {
            return false;
        };
        if self.shell.panel.isVisible() {
            self.shell.panel.makeKeyWindow();
        }
        frame.focus_grid();
        true
    }

    /// Writes `text` in the field that shows as if typed: for snapshots.
    pub fn type_ask(&self, text: &str) {
        let shell = &self.shell;
        if shell.chat_shown() {
            shell.chat.field.type_text(text);
        } else {
            shell.ask_field.type_text(text);
        }
    }

    /// Draws the field that shows focused or not, whatever has the
    /// keyboard: for snapshots.
    pub fn show_ask_focused(&self, focused: Option<bool>) {
        self.shell.chat.field.show_focused(focused);
        self.shell.ask_field.show_focused(focused);
    }

    /// Back into the creature, generation-guarded; the edit mode ends
    /// first (what was done is kept).
    pub fn hide(&self) {
        self.end_edit();
        if self.is_visible() {
            Shell::play_closing(&self.shell);
        }
    }

    /// On screen and not on its way back in.
    pub fn is_visible(&self) -> bool {
        self.shell.panel.isVisible() && !self.shell.closing.get()
    }

    pub fn is_key(&self) -> bool {
        self.shell.panel.isKeyWindow()
    }

    /// The edit mode begins, from `data` (the pocket as it is: Undo and
    /// "Put it all back" go back to it); every change goes to
    /// `handlers`. A card's panel open closes, the keys go; the cards stay
    /// live, their buttons off. Nothing when it is being edited already.
    pub fn begin_edit(&self, data: EditData, handlers: EditHandlers) {
        let shell = &self.shell;
        if shell.editing.borrow().is_some() {
            return;
        }
        shell.close_now();
        shell.show_help(false);
        let relayout: Rc<dyn Fn()> = {
            let me = shell.me.clone();
            Rc::new(move || {
                if let Some(shell) = me.upgrade() {
                    shell.relayout();
                }
            })
        };
        let finish: Rc<dyn Fn()> = {
            let me = shell.me.clone();
            Rc::new(move || {
                if let Some(shell) = me.upgrade() {
                    Shell::end_edit(&shell);
                }
            })
        };
        let words = Rc::clone(&shell.edit_words.borrow());
        let frame = EditFrame::new(
            shell.mtm,
            &shell.case,
            data,
            handlers,
            words,
            relayout,
            finish,
        );
        shell.editing.replace(Some(frame));
        for card in shell.cards.borrow().iter() {
            card.set_inert(true);
        }
        shell.chat.set_editing(true);
        shell.show_talk();
        shell.relayout();
        Shell::watch_clicks(shell);
    }

    /// VoiceOver told the edit mode began, in the pocket of its name:
    /// once the pocket shows.
    pub fn announce_edit(&self) {
        let shell = &self.shell;
        let label = {
            let words = shell.edit_words.borrow();
            let data = shell.editing.borrow().as_ref().map(|f| f.data());
            let Some(data) = data else {
                return;
            };
            let name = data.names.get(data.profile).cloned().unwrap_or_default();
            edit::words::fill(&words.entered, &[("pocket", &name)])
        };
        crate::ui::speech::announce(&shell.case, &label);
    }

    /// The pocket as the core drew it now, while it is edited.
    pub fn update_edit(&self, data: EditData) {
        let frame = self.shell.editing.borrow().clone();
        if let Some(frame) = frame {
            frame.update(data);
            self.shell.relayout();
        }
    }

    /// The edit mode ends (Done, Esc, the pocket put away): in a free
    /// grid its empty edges are given back, the cards settle and take
    /// their clicks again. Nothing outside the edit mode.
    pub fn end_edit(&self) {
        Shell::end_edit(&self.shell);
    }

    pub fn is_editing(&self) -> bool {
        self.shell.editing.borrow().is_some()
    }

    /// A click elsewhere while it is edited (or on the creature, or the
    /// pocket losing the keyboard): the pocket jumps a little and
    /// settles, "Done" pulses (its ring flashes with Reduce Motion), and
    /// the bar says it is still being edited. Once for a click that both
    /// takes the keyboard away and is seen elsewhere; not when the
    /// keyboard went to macOS asking for the access of a card just put.
    pub fn nudge(&self) {
        Shell::nudge(&self.shell, false);
    }

    /// The pocket lost the keyboard while it is edited: a nudge, unless
    /// macOS took it to ask for an access a card put needs.
    pub fn focus_lost(&self) {
        Shell::nudge(&self.shell, true);
    }

    /// The tiles shiver as the edit mode begins (after they came out of
    /// the creature, if they are coming out), their marks with them;
    /// nothing with Reduce Motion. How long from now they start, for the
    /// creature to shiver with them.
    pub fn shiver(&self) -> f64 {
        if motion::reduced() || !self.is_editing() {
            return 0.0;
        }
        let shell = &self.shell;
        let layers = shell.tile_layers();
        let frames: Vec<NSRect> = layers.iter().map(|(_, f)| *f).collect();
        let ranks = layout::ranks(&frames, shell.anchor.get());
        // Out of the creature first: the last card's spring settled.
        let since = CACurrentMediaTime() - shell.opened_at.get();
        let wait = (OPENING_SETTLE + layers.len() as f64 * STAGGER - since).max(0.0);
        let frame = shell.editing.borrow().clone();
        for (((layer, rect), delay), index) in layers
            .iter()
            .zip(edit::look::shiver_delays(&ranks))
            .zip(0..)
        {
            edit::look::play_shiver(layer, wait + delay);
            // Its outline, badge, grip and tag turn with it, about its
            // middle.
            if let Some(frame) = &frame {
                for mark in frame.marks_over(*rect) {
                    if let Some(mark_layer) = mark.layer() {
                        let about = about_middle_of(&mark, *rect);
                        edit::look::play_shiver_about(&mark_layer, about, wait + delay);
                    }
                }
            }
            let _ = index;
        }
        wait
    }

    /// Undo in the edit mode (Cmd-Z): true when it undid a gesture.
    pub fn undo(&self) -> bool {
        let frame = self.shell.editing.borrow().clone();
        frame.is_some_and(|frame| frame.undo())
    }

    /// Snapshots: the edit mode at a moment, its motion still.
    pub fn pose_edit(&self, pose: EditPose) {
        let shell = &self.shell;
        let frame = shell.editing.borrow().clone();
        let Some(frame) = frame else {
            return;
        };
        frame.pose(pose);
        shell.relayout();
        let layers = shell.tile_layers();
        let frames: Vec<NSRect> = layers.iter().map(|(_, f)| *f).collect();
        let ranks = layout::ranks(&frames, shell.anchor.get());
        let delays = edit::look::shiver_delays(&ranks);
        for ((layer, rect), delay) in layers.iter().zip(delays) {
            let angle = match pose {
                EditPose::Shiver(t) => edit::look::shiver(t - delay),
                _ => 0.0,
            };
            skin::quietly(|| layer.setTransform(edit::look::turned_about_middle(layer, angle)));
            for mark in frame.marks_over(*rect) {
                if let Some(mark_layer) = mark.layer() {
                    let about = about_middle_of(&mark, *rect);
                    let turned = edit::look::turned_about(&mark_layer, about, angle);
                    skin::quietly(|| mark_layer.setTransform(turned));
                }
            }
        }
        if let Some(whole) = shell.whole.layer() {
            let lift = match pose {
                EditPose::Nudge(t) if !motion::reduced() => edit::look::nudge(t),
                _ => 0.0,
            };
            let mut transform = identity();
            transform.m42 = lift as CGFloat;
            skin::quietly(|| whole.setTransform(transform));
        }
        frame.after_layout();
    }

    /// Snapshots: `text` typed in the picker's search.
    pub fn type_edit_search(&self, text: &str) {
        let frame = self.shell.editing.borrow().clone();
        if let Some(frame) = frame {
            frame.type_search(text);
        }
    }

    /// Lets the clicks outside what it draws through (around the case,
    /// and in a cell no tile covers): called each tick.
    pub fn follow_pointer(&self) {
        let shell = &self.shell;
        if !shell.panel.isVisible() {
            return;
        }
        let frame = shell.editing.borrow().clone();
        if let Some(frame) = frame {
            frame.tick();
        }
        let corner = shell.panel.frame().origin;
        let case = shell.case.frame();
        let at = cursor::location();
        let point = NSPoint::new(
            at.x - corner.x - case.origin.x,
            at.y - corner.y - case.origin.y,
        );
        let over_case = !shell.closing.get() && shell.takes_mouse_at(point);
        let passes = shell.panel.ignoresMouseEvents();
        // A drag that began on a card keeps the window until it ends.
        if !passes && NSEvent::pressedMouseButtons() != 0 {
            return;
        }
        if over_case == passes {
            shell.panel.setIgnoresMouseEvents(!over_case);
        }
    }

    pub fn set_shielded(&self, on: bool) {
        privacy::shield(&self.shell.panel, on);
    }

    /// The "Hide" pebble beside "See all", and what it does (the creature
    /// out of the way for a while); without it, no pebble.
    pub fn set_hide(&self, action: Rc<dyn Fn()>) {
        self.shell.hide.set_action(move || action());
        self.shell.hides.set(true);
    }

    /// The Edit pencil beside "See all", and what it does (the pocket's
    /// edit mode); without it, no pencil.
    pub fn set_edit(&self, action: Rc<dyn Fn()>) {
        self.shell.edit.set_action(move || action());
        self.shell.edits.set(true);
    }

    /// "See all", the empty state's line, VoiceOver's name for the pocket.
    pub fn restring(&self, tr: &Tr) {
        self.shell.restring(tr);
        self.shell.layout();
    }

    /// The habitat on screen changed (`habitat::set_current`): the pocket
    /// takes it, cross-fading when `fade` (its cards are drawn anew at the
    /// next `draw`).
    pub fn take_habitat(&self, fade: bool) {
        if fade && let Some(view) = self.shell.panel.contentView() {
            crate::ui::design::motion::crossfade(&view, crate::ui::design::motion::HABITAT_FADE);
        }
        self.shell.layout();
    }

    pub fn panel(&self) -> &NSWindow {
        &self.shell.panel
    }
}

/// What `examples/window_snapshot.rs` asks of the pocket.
impl PocketWindow {
    /// Draws it in `appearance` rather than the system's.
    pub fn set_appearance(&self, appearance: Option<&NSAppearance>) {
        self.shell.panel.setAppearance(appearance);
        self.shell.restyle();
    }

    /// Lays it out for a creature whose head is at `head` on a screen whose
    /// visible frame is `visible`, without showing it.
    pub fn present_at(&self, head: NSPoint, visible: NSRect) {
        self.shell.head.set(head);
        self.shell.place_over(head, visible);
    }

    /// Draws it `t` seconds into its opening, or open with `None`.
    pub fn show_opening_at(&self, t: Option<f64>) {
        self.shell.show_opening_at(t);
    }

    /// Draws it `t` seconds into going back into the creature, or open
    /// with `None`.
    pub fn show_closing_at(&self, t: Option<f64>) {
        self.shell.show_closing_at(t);
    }

    /// Draws its switch cards `t` seconds into their last turn, as if
    /// clicked, or at rest with `None`.
    pub fn pose_switches(&self, t: Option<f64>) {
        for card in self.shell.cards.borrow().iter() {
            card.pose(t);
        }
    }

    /// Draws the `index`th card's figure `t` seconds into a roll after a
    /// press of `+` (`up`) or `-`, or at rest with `None`.
    pub fn pose_roll(&self, index: usize, up: bool, t: Option<f64>) {
        if let Some(card) = self.shell.cards.borrow().get(index) {
            card.pose_roll(up, t);
        }
    }

    /// Draws its switch cards in `state` (hover, pressed, focus).
    pub fn show_switch_state(&self, state: State) {
        for card in self.shell.cards.borrow().iter() {
            card.show_state(state);
        }
    }

    /// Draws the `index`th card in `state` (the keyboard on it: focus).
    pub fn show_card_state(&self, index: usize, state: State) {
        if let Some(card) = self.shell.cards.borrow().get(index) {
            card.show_state(state);
        }
    }

    /// Marks the creature's head (snapshots of the opening), or takes the
    /// mark away.
    pub fn mark_creature(&self, shown: bool) {
        self.shell.mark_creature(shown);
    }

    /// The panel's content: the cards and their shadows.
    pub fn view(&self) -> &NSView {
        &self.shell.stage
    }

    /// Opens the panel of the `index`th card, at once (no motion), as a
    /// click would: then [`PocketWindow::pose_panel`] draws its frames.
    pub fn open_card(&self, index: usize) {
        let card = self
            .shell
            .cards
            .borrow()
            .get(index)
            .map(|view| (view.shape.module, view.shape.key));
        if let Some((module, key)) = card {
            Shell::open_panel(&self.shell, module, key, false);
            self.shell.stop_stepping();
            self.shell.relayout();
            self.pose_panel(None);
        }
    }

    /// The module whose panel is open (or opening) in the pocket while it
    /// shows, if any: a module may read more often then.
    pub fn open_panel(&self) -> Option<&'static str> {
        if !self.is_visible() {
            return None;
        }
        let opened = self.shell.opened.borrow();
        let opened = opened.as_ref()?;
        let (module, _) = opened.holds.card()?;
        (!matches!(opened.step.get(), Step::Closing { .. })).then_some(module)
    }

    /// Draws the sheet open (a card's panel, the edit mode's picker) `t`
    /// seconds into its opening, or open with `None`.
    pub fn pose_panel(&self, t: Option<f64>) {
        let shell = &self.shell;
        let step = match t {
            Some(t) => Step::Opening {
                at: CACurrentMediaTime() - t,
            },
            None => Step::Open,
        };
        if let Some(opened) = shell.opened.borrow().as_ref() {
            opened.step.set(step);
        }
        shell.apply_panel(CACurrentMediaTime());
    }

    /// Snapshots: the open panel's figure `t` seconds into a roll after a
    /// press of `+` (`up`) or `-`, or at rest with `None`.
    pub fn pose_panel_roll(&self, up: bool, t: Option<f64>) {
        if let Some(view) = self
            .shell
            .opened
            .borrow()
            .as_ref()
            .and_then(|o| o.holds.panel())
        {
            view.pose_roll(up, t);
        }
    }

    /// Snapshots: the sheet `t` seconds into closing back into its card
    /// (or the picker's into its "+"), the card in its place once it is
    /// in. Open it first ([`Self::open_card`]).
    pub fn pose_panel_closing(&self, t: f64) {
        let shell = &self.shell;
        if let Some(opened) = shell.opened.borrow().as_ref() {
            opened.step.set(Step::Closing {
                at: CACurrentMediaTime() - t,
            });
        }
        shell.apply_panel(CACurrentMediaTime());
    }

    /// Snapshots: the open panel scrolled to its end.
    pub fn scroll_panel_to_end(&self) {
        if let Some(view) = self
            .shell
            .opened
            .borrow()
            .as_ref()
            .and_then(|o| o.holds.panel())
        {
            view.scroll_to_end();
        }
    }

    /// Snapshots: "Saved" under the panel's editor, and `text` typed in it.
    pub fn write_in_panel(&self, text: Option<&str>, saved: bool) {
        if let Some(view) = self
            .shell
            .opened
            .borrow()
            .as_ref()
            .and_then(|o| o.holds.panel())
        {
            if let Some(text) = text {
                view.type_text(text);
            }
            if saved {
                view.show_saved();
            }
        }
    }
}

/// The room around the creature on its screen, in points: above its head,
/// on its left and its right, the screen's width and height.
struct Rooms {
    above: f64,
    left: f64,
    right: f64,
    wide: f64,
    tall: f64,
}

impl Rooms {
    fn of(head: NSPoint, body: NSRect, visible: NSRect, gap: f64) -> Rooms {
        let m = SCREEN_MARGIN;
        // Beside the body, never closer than this.
        let side_gap = opening::side_gap(gap);
        let top = visible.origin.y + visible.size.height - m;
        Rooms {
            above: top - head.y - gap,
            left: body.origin.x - visible.origin.x - m - side_gap,
            right: visible.origin.x + visible.size.width
                - m
                - (body.origin.x + body.size.width)
                - side_gap,
            wide: visible.size.width - 2.0 * m,
            tall: visible.size.height - 2.0 * m,
        }
    }
}

/// An arrow key, from its key code.
fn arrow(code: u16) -> Option<Direction> {
    match code {
        123 => Some(Direction::Left),
        124 => Some(Direction::Right),
        125 => Some(Direction::Down),
        126 => Some(Direction::Up),
        _ => None,
    }
}

/// A view that only hosts layers, y-up.
fn layer_host(mtm: MainThreadMarker, frame: NSRect) -> Retained<NSView> {
    let host = NSView::initWithFrame(NSView::alloc(mtm), frame);
    host.setWantsLayer(true);
    host
}

/// The Ask field's height: a button's.
fn space_m() -> f64 {
    crate::ui::design::space::HEIGHT_M
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
}

impl Shell {
    fn new(mtm: MainThreadMarker, handlers: PocketHandlers, open: Open, me: Weak<Shell>) -> Shell {
        let frame = rect(0.0, 0.0, layout::WIDE, 200.0);
        let panel = KeyPanel::new(mtm, frame, Rc::clone(&handlers.escape));
        floating::dress(&panel, FloatStyle::Detail);
        panel.setAutorecalculatesKeyViewLoop(true);
        let watch = WindowWatch::watch(&panel, Rc::clone(&handlers.resigned));
        let stage = layer_host(mtm, frame);
        panel.setContentView(Some(&stage));
        let whole = layer_host(mtm, stage.bounds());
        stage.addSubview(&whole);
        let case = layer_host(mtm, frame);
        case.setAccessibilityElement(true);
        // SAFETY: AppKit's accessibility role constants are immutable statics.
        case.setAccessibilityRole(Some(unsafe { NSAccessibilityGroupRole }));
        whole.addSubview(&case);

        let footer = PebbleButton::small(mtm, "", None, "");
        footer.set_surface(Surface::Paper2);
        footer.set_trailing_icon(Some(Icon::Chevron));
        let see_all = Rc::clone(&handlers.see_all);
        footer.set_action(move || see_all());
        case.addSubview(&footer);
        let hide = PebbleButton::small(mtm, "", None, "");
        hide.set_surface(Surface::Paper2);
        hide.setHidden(true);
        case.addSubview(&hide);
        let edit = PebbleButton::icon_only(mtm, Icon::Pencil, "");
        edit.set_surface(Surface::Paper2);
        edit.setHidden(true);
        case.addSubview(&edit);

        let ask = Pebble::new(
            mtm,
            rect(0.0, 0.0, layout::WIDE, space_m() + 2.0 * ASK_PAD),
            PebbleSize::L,
            Variant::B,
            Token::Paper,
            Elevation::Floating,
        );
        let ask_field = ChatField::new(mtm, layout::WIDE - 2.0 * ASK_PAD, "", "");
        ask_field.set_surface(Surface::Paper);
        // The pebble is its frame: no hairline inside it at rest.
        ask_field.set_rest_edge(false);
        ask_field.setFrameOrigin(NSPoint::new(ASK_PAD, ASK_PAD));
        let send = Rc::clone(&handlers.ask);
        ask_field.set_submit(move |text| send(text));
        let grown = me.clone();
        ask_field.set_grown(move |_| {
            if let Some(shell) = grown.upgrade() {
                shell.relayout();
            }
        });
        ask.addSubview(&ask_field);
        ask.setHidden(true);
        case.addSubview(&ask);

        let chat = ChatView::new(
            mtm,
            ChatHandlers {
                send: Rc::clone(&handlers.ask),
                press: Rc::clone(&handlers.press),
                whole: Rc::clone(&handlers.talk),
            },
        );
        let grown = me.clone();
        chat.field.set_grown(move |_| {
            if let Some(shell) = grown.upgrade() {
                shell.relayout();
            }
        });
        case.addSubview(&chat.pebble);

        Shell {
            mtm,
            panel,
            _watch: watch,
            stage,
            whole,
            case,
            cards: RefCell::new(Vec::new()),
            empty: RefCell::new(None),
            footer,
            hide,
            hides: Cell::new(false),
            hide_fits: Cell::new(false),
            edit,
            edits: Cell::new(false),
            edit_fits: Cell::new(false),
            ask,
            ask_field,
            see_all: handlers.see_all,
            settings: handlers.settings,
            open,
            words: RefCell::new(Words {
                see_all: String::new(),
                edit: String::new(),
                hide: String::new(),
                hide_spoken: String::new(),
                empty: String::new(),
                label: String::new(),
                opens: String::new(),
                panel: panel::Words::default(),
                chat: chat::Words::default(),
                keys_title: String::new(),
                keys: Vec::new(),
            }),
            panels: RefCell::new(Vec::new()),
            spots: RefCell::new(None),
            looks: RefCell::new(Vec::new()),
            more: RefCell::new(Vec::new()),
            board: Cell::new(Board::default()),
            look: Cell::new(PocketLook::default()),
            body: Cell::new(None),
            conversation: RefCell::new(None),
            chat,
            help: RefCell::new(None),
            send: RefCell::new(None),
            opened: RefCell::new(None),
            stepper: RefCell::new(None),
            room: Cell::new(grow::TALLEST),
            cards_room: Cell::new(f64::INFINITY),
            head: Cell::new(NSPoint::new(0.0, 0.0)),
            anchor: Cell::new(NSPoint::new(0.0, 0.0)),
            motion: Cell::new(0),
            closing: Cell::new(false),
            mark: RefCell::new(None),
            editing: RefCell::new(None),
            edit_words: RefCell::new(Rc::new(EditWords::default())),
            opened_at: Cell::new(f64::NEG_INFINITY),
            held: RefCell::new(HashMap::new()),
            clicks: RefCell::new(None),
            nudged_at: Cell::new(f64::NEG_INFINITY),
            me,
        }
    }

    /// Follows the palette (theme, light and dark).
    fn watch(shell: &Rc<Shell>) {
        let weak = Rc::downgrade(shell);
        palette::on_change(shell.mtm, move || match weak.upgrade() {
            Some(shell) => {
                shell.restyle();
                true
            }
            None => false,
        });
    }

    fn restring(&self, tr: &Tr) {
        let words = Words {
            see_all: tr.get("core.pocket.see_all").to_string(),
            edit: tr.get("core.editor.edit_pocket").to_string(),
            hide: tr.get("core.pocket.hide").to_string(),
            hide_spoken: tr.get("core.menu.hide").to_string(),
            empty: tr.with("core.pocket.empty", &[]),
            label: tr.with("core.pocket.label", &[]),
            opens: tr.get("core.pocket.opens").to_string(),
            panel: panel::Words {
                back: tr.get("core.pocket.back").to_string(),
                settings: tr.get("core.pocket.settings").to_string(),
                saved: tr.get("core.pocket.saved").to_string(),
            },
            chat: chat::Words {
                label: tr.get("core.pocket.chat.label").to_string(),
                whole: tr.get("core.pocket.chat.whole").to_string(),
                new: tr.get("core.talk.new").to_string(),
                read_all: tr.get("core.talk.read_all").to_string(),
                you: tr.get("core.talk.you").to_string(),
                name: tr.name().to_string(),
                thinking: tr.get("core.talk.thinking").to_string(),
                empty: tr.get("core.pocket.chat.empty").to_string(),
                send: tr.get("core.talk.send").to_string(),
                copy: tr.get("core.talk.copy").to_string(),
                sources: tr.get("core.talk.sources").to_string(),
                shorter: vec![
                    tr.with("core.pocket.chat.ask", &[]),
                    tr.get("core.pocket.chat.ask_short").to_string(),
                ],
            },
            keys_title: tr.get("core.pocket.keys.title").to_string(),
            keys: [
                ("core.pocket.key.arrows", "core.pocket.keys.arrows"),
                ("core.pocket.key.return", "core.pocket.keys.return"),
                ("core.pocket.key.tab", "core.pocket.keys.tab"),
                ("core.pocket.key.new", "core.pocket.keys.new"),
                ("core.pocket.key.escape", "core.pocket.keys.escape"),
                ("core.pocket.key.help", "core.pocket.keys.help"),
            ]
            .iter()
            .map(|(cap, does)| KeyLine {
                cap: tr.get(cap).to_string(),
                does: tr.get(does).to_string(),
            })
            .collect(),
        };
        self.ask_field.set_send_words(&words.chat.send);
        self.chat
            .set_conversation(self.conversation.borrow().as_ref(), &words.chat);
        // The keys shown are made again in the new language.
        let shown = self.help_shown();
        if let Some(old) = self.help.take() {
            old.pebble.removeFromSuperview();
        }
        self.footer
            .set_content(crate::ui::design::views::ButtonContent {
                label: words.see_all.clone(),
                ..Default::default()
            });
        self.footer.set_spoken(Some(&words.see_all));
        self.footer.setFrameSize(NSSize::new(
            self.footer.fitting_width(),
            ButtonKind::Tab.view_height(),
        ));
        self.hide
            .set_content(crate::ui::design::views::ButtonContent {
                label: words.hide.clone(),
                ..Default::default()
            });
        self.hide.set_spoken(Some(&words.hide_spoken));
        self.edit.set_spoken(Some(&words.edit));
        self.edit.setToolTip(Some(&NSString::from_str(&words.edit)));
        self.hide.setFrameSize(NSSize::new(
            self.hide.fitting_width(),
            ButtonKind::Tab.view_height(),
        ));
        self.case
            .setAccessibilityLabel(Some(&NSString::from_str(&words.label)));
        if let Some(empty) = self.empty.borrow().as_ref() {
            self.dress_empty(empty, &words);
        }
        for card in self.cards.borrow().iter() {
            card.set_hint(&words.opens);
        }
        if let Some(view) = self.opened.borrow().as_ref().and_then(|o| o.holds.panel()) {
            view.restring(&words.panel);
        }
        self.words.replace(words);
        self.edit_words.replace(Rc::new(EditWords::new(tr)));
        if shown {
            self.show_help(true);
        }
    }

    fn restyle(&self) {
        for card in self.cards.borrow().iter() {
            card.restyle();
        }
        redraw(&self.case);
    }

    #[allow(clippy::too_many_arguments)]
    fn render(
        this: &Rc<Shell>,
        cards: &[(&'static str, Card)],
        spots: Option<Vec<Spot>>,
        looks: &[CardLook],
        more: &[Vec<Block>],
        board: Board,
        panels: &[(&'static str, Panel)],
        send: &SendInput,
    ) {
        let more: Vec<Vec<Block>> = (0..cards.len())
            .map(|index| more.get(index).cloned().unwrap_or_default())
            .collect();
        let reboarded = this.board.replace(board) != board;
        let moved = reboarded || *this.spots.borrow() != spots || *this.more.borrow() != more;
        this.spots.replace(spots);
        this.show_talk();
        this.panels.replace(panels.to_vec());
        this.send.replace(Some(send.clone()));
        let compact = this.look.get().compact;
        let look_of = |index: usize| CardLook {
            compact,
            ..looks.get(index).copied().unwrap_or_default()
        };
        let has_panel = |module: &str| panels.iter().any(|(each, _)| *each == module);
        let shapes: Vec<Shape> = cards
            .iter()
            .enumerate()
            .map(|(index, (module, card))| {
                let look = look_of(index);
                // A stand-in opens nothing: its button is what it offers.
                Shape {
                    look,
                    ..Shape::of(module, card, has_panel(module) && !look.stand_in)
                }
            })
            .collect();
        this.looks.replace((0..cards.len()).map(look_of).collect());
        let same = {
            let shown = this.cards.borrow();
            shown.len() == shapes.len()
                && shown
                    .iter()
                    .zip(&shapes)
                    .all(|(view, shape)| view.shape == *shape)
        };
        let panel_moved = this.render_panel(send);
        if same && !(cards.is_empty() && this.empty.borrow().is_none()) {
            let mut relaid = panel_moved || moved;
            for ((view, (_, card)), blocks) in this.cards.borrow().iter().zip(cards).zip(&more) {
                relaid |= view.update(card, send);
                view.set_more(blocks);
            }
            this.more.replace(more);
            if relaid {
                this.relayout();
                // A panel open follows its new size.
                this.apply_panel(CACurrentMediaTime());
            }
            this.refresh_ghost();
            return;
        }
        for view in this.cards.take() {
            view.pebble.removeFromSuperview();
        }
        if let Some(empty) = this.empty.take() {
            empty.pebble.removeFromSuperview();
        }
        // Under the edit mode's marks while it is edited (under the veil
        // of its picker too), else under a panel open, if any.
        let under = this
            .editing
            .borrow()
            .as_ref()
            .map(|frame| Retained::into_super(frame.over.clone()))
            .or_else(|| {
                this.opened
                    .borrow()
                    .as_ref()
                    .map(|opened| opened.shield.clone())
            });
        let add = |view: &NSView| match &under {
            Some(shield) => this.case.addSubview_positioned_relativeTo(
                view,
                NSWindowOrderingMode::Below,
                Some(shield),
            ),
            None => this.case.addSubview(view),
        };
        if cards.is_empty() {
            let empty = this.make_empty();
            add(&empty.pebble);
            this.empty.replace(Some(empty));
        } else {
            let hint = this.words.borrow().opens.clone();
            let made: Vec<CardView> = cards
                .iter()
                .zip(&shapes)
                .enumerate()
                .map(|(index, ((module, card), shape))| {
                    CardView::new(
                        this.mtm,
                        module,
                        card,
                        shape.opens,
                        shape.look,
                        index,
                        send,
                        &this.open,
                        &hint,
                    )
                })
                .collect();
            let inert = this.editing.borrow().is_some();
            for (view, blocks) in made.iter().zip(&more) {
                view.set_more(blocks);
                view.set_inert(inert);
                add(&view.pebble);
            }
            this.cards.replace(made);
        }
        this.more.replace(more);
        let footer = this.footer_shown() && this.editing.borrow().is_none();
        this.footer.setHidden(!footer);
        this.hide.setHidden(!footer || !this.hides.get());
        this.edit.setHidden(!footer || !this.edits.get());
        // New cards under a panel that stays open stay behind it.
        this.relayout();
        this.apply_panel(CACurrentMediaTime());
        this.refresh_ghost();
    }

    /// The panel open drawn again from its module's panel now, or closed
    /// at once when the module has none any more. True when its size may
    /// have changed.
    fn render_panel(&self, send: &SendInput) -> bool {
        let (module, key) = match self.opened.borrow().as_ref().and_then(|o| o.holds.card()) {
            Some(card) => card,
            None => return false,
        };
        let fresh = self
            .panels
            .borrow()
            .iter()
            .find(|(each, _)| *each == module)
            .map(|(_, panel)| panel.for_card(key));
        match fresh {
            Some(panel) => self
                .opened
                .borrow()
                .as_ref()
                .and_then(|o| o.holds.panel())
                .is_some_and(|view| view.update(&panel, send)),
            None => {
                self.close_now();
                true
            }
        }
    }

    /// The cards laid out again, the case fitted to them if it is shown.
    fn relayout(&self) {
        self.layout();
        if self.panel.isVisible() {
            let head = self.head.get();
            self.place_over(head, self.visible_at(head));
        }
        // Laid out, the tiles are straight again: one dragged is lifted.
        let editing = self.editing.borrow().clone();
        if let Some(frame) = editing {
            frame.after_layout();
        }
    }

    fn make_empty(&self) -> Empty {
        let pebble = Pebble::new(
            self.mtm,
            rect(0.0, 0.0, EMPTY_WIDTH, 100.0),
            PebbleSize::L,
            Variant::A,
            Token::Paper,
            Elevation::Floating,
        );
        let state = EmptyState::new(self.mtm, Icon::Day, "");
        pebble.addSubview(&state);
        let empty = Empty { pebble, state };
        self.dress_empty(&empty, &self.words.borrow());
        empty
    }

    fn dress_empty(&self, empty: &Empty, words: &Words) {
        empty.state.set_text(&words.empty);
        let see_all = Rc::clone(&self.see_all);
        empty.state.set_action(&words.see_all, move || see_all());
        empty.state.set_surface(Surface::Paper);
    }

    /// The cards' frames in the case, the chat among them, the Ask field
    /// over them, and the case's size (the keys over it all, if shown).
    fn layout(&self) -> NSSize {
        let size = self.layout_cards();
        let gap = self.look.get().cells().gap;
        let size = if self.field_shown() {
            let width = size.width.max(layout::COLUMN);
            let field = self.ask_field.fitting_height();
            let height = field + 2.0 * ASK_PAD;
            // Under the cards (they were laid out over it) and over the row
            // of "Hide" and "See all" when it shows, else over the cards.
            let y = match self.look.get().ask_at {
                AskAt::Bottom if !self.footer.isHidden() => {
                    let row = self.footer.frame();
                    row.origin.y + row.size.height + gap
                }
                AskAt::Bottom => 0.0,
                AskAt::Top => size.height + gap,
            };
            self.ask.setFrame(rect(0.0, y, width, height));
            // Dim no more once the edit mode, which shows it without the
            // brain, has ended.
            self.ask.setAlphaValue(1.0);
            self.ask_field
                .setFrame(rect(ASK_PAD, ASK_PAD, width - 2.0 * ASK_PAD, field));
            NSSize::new(width, size.height + gap + height)
        } else {
            size
        };
        let help = self.help.borrow();
        let Some(help) = help.as_ref().filter(|_| self.help_shown()) else {
            return size;
        };
        let fitted = help.fit(size);
        help.pebble
            .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), fitted));
        fitted
    }

    /// Where the conversation shows now: nowhere without one, else as the
    /// look says; the chat with no tile laid for it (a screen too small
    /// for it), the Ask field.
    fn talk(&self) -> Ask {
        if self.conversation.borrow().is_none() {
            return Ask::None;
        }
        match self.look.get().ask {
            Ask::Chat if self.board.get().chat.is_none() => Ask::Field,
            ask => ask,
        }
    }

    fn chat_shown(&self) -> bool {
        self.talk() == Ask::Chat
    }

    /// The Ask field with the cards (in the edit mode, the edit mode
    /// lays it out with them).
    fn field_shown(&self) -> bool {
        self.talk() == Ask::Field && self.editing.borrow().is_none()
    }

    /// How far up the cards go for the Ask field under them: none when it
    /// is over them or not shown.
    fn under_field(&self) -> f64 {
        if !self.field_shown() || self.look.get().ask_at != AskAt::Bottom {
            return 0.0;
        }
        self.ask_field.fitting_height() + 2.0 * ASK_PAD + self.look.get().cells().gap
    }

    /// "Hide" and "See all" under the cards, or under the chat alone; not
    /// under the empty state, which leads to Settings itself.
    fn footer_shown(&self) -> bool {
        layout::has_footer(self.cards.borrow().len(), self.chat_shown())
    }

    /// The Ask field and the chat shown or hidden as [`Shell::talk`] says.
    fn show_talk(&self) {
        let talk = self.talk();
        // Edited, the edit mode lays the field out with the cards.
        if self.editing.borrow().is_none() {
            self.ask.setHidden(!self.field_shown());
        }
        self.chat.pebble.setHidden(talk != Ask::Chat);
    }

    /// The caret in the chat's field or the Ask field, whichever shows.
    fn focus_field(&self) {
        match self.talk() {
            Ask::Chat => self.chat.field.focus(),
            Ask::Field => self.ask_field.focus(),
            Ask::None => {}
        }
    }

    fn help_shown(&self) -> bool {
        self.help.borrow().is_some()
    }

    /// The keys over the pocket, fading in, or put away. Made as they show:
    /// Tab only with a chat to go to, Cmd+N only with the chat's tile.
    fn show_help(&self, shown: bool) {
        if self.help_shown() == shown {
            return;
        }
        if let Some(old) = self.help.take() {
            old.pebble.removeFromSuperview();
        }
        if shown {
            let words = self.words.borrow();
            let talk = self.talk() != Ask::None;
            let chat = self.chat_shown();
            let keys: Vec<KeyLine> = words
                .keys
                .iter()
                .enumerate()
                .filter(|(index, _)| talk || *index != KEY_TAB)
                .filter(|(index, _)| chat || *index != KEY_NEW)
                .map(|(_, key)| key.clone())
                .collect();
            let me = self.me.clone();
            let help = HelpView::new(self.mtm, &words.keys_title, &keys, move || {
                if let Some(shell) = me.upgrade() {
                    shell.show_help(false);
                }
            });
            help.pebble.setHidden(false);
            // Over everything in the case.
            self.case.addSubview(&help.pebble);
            self.help.replace(Some(help));
        }
        self.relayout();
        if shown && let Some(layer) = self.help.borrow().as_ref().and_then(|h| h.pebble.layer()) {
            skin::quietly(|| layer.setOpacity(0.0));
            fade(&layer, 1.0, None);
        }
        // What it covers goes as it comes, so no corner or shadow of a card
        // shows past its edge, and comes back as it goes.
        for view in self.covered() {
            if let Some(layer) = view.layer() {
                fade(&layer, if shown { 0.0 } else { 1.0 }, None);
            }
        }
        if let Some(layer) = self.ask.layer() {
            fade(&layer, if shown { 0.0 } else { 1.0 }, None);
        }
    }

    /// The creature's body on screen, or a box under the head.
    fn body_at(&self, head: NSPoint) -> NSRect {
        self.body.get().unwrap_or(rect(
            head.x - BODY.width / 2.0,
            head.y - BODY.height,
            BODY.width,
            BODY.height,
        ))
    }

    /// A key no view took: `?` shows the keys, the arrows move between
    /// the cards, Tab goes to the chat. True when it used it.
    fn key(this: &Rc<Shell>, event: &NSEvent) -> bool {
        let typed = event.characters().map(|keys| keys.to_string());
        let editing = this.editing.borrow().clone();
        if let Some(frame) = editing {
            // The edit mode's keys: `?`, then its own.
            if typed.as_deref() == Some("?") {
                let open = frame.pop() == Some(edit::Pop::Help);
                frame.set_pop((!open).then_some(edit::Pop::Help));
                return true;
            }
            return frame.key(event);
        }
        if typed.as_deref() == Some("?") {
            this.show_help(!this.help_shown());
            return true;
        }
        if this.opened.borrow().is_some() {
            return false;
        }
        let code = event.keyCode();
        let shift = event
            .modifierFlags()
            .contains(objc2_app_kit::NSEventModifierFlags::Shift);
        if code == 48 && !shift && this.talk() != Ask::None {
            this.focus_field();
            return true;
        }
        match arrow(code) {
            Some(direction) => {
                this.step_focus(direction);
                true
            }
            None => false,
        }
    }

    /// The keyboard from the card that has it to the next one `direction`
    /// that takes it (`module::pocket::step`), or onto the first card.
    fn step_focus(&self, direction: Direction) {
        let cards = self.cards.borrow();
        let responder = self.panel.firstResponder();
        let has = |view: &CardView| {
            view.hit().is_some_and(|hit| {
                responder.as_ref().is_some_and(|r| {
                    std::ptr::eq(
                        Retained::as_ptr(r).cast::<u8>(),
                        (hit as *const NSView).cast::<u8>(),
                    )
                })
            })
        };
        let Some(from) = cards.iter().position(has) else {
            if let Some(hit) = cards
                .iter()
                .filter(|view| !view.pebble.isHidden())
                .find_map(|view| view.hit())
            {
                self.panel.makeFirstResponder(Some(hit));
            }
            return;
        };
        let spots = self
            .spots
            .borrow()
            .clone()
            .filter(|spots| spots.len() == cards.len())
            .unwrap_or_else(|| layout::flow(cards.len()));
        let spans: Vec<(u8, u8, u8, u8)> = spots
            .iter()
            .map(|spot| {
                let small = |n: usize| u8::try_from(n).unwrap_or(u8::MAX);
                (
                    small(spot.column),
                    small(spot.row),
                    small(spot.wide),
                    small(spot.tall),
                )
            })
            .collect();
        let mut at = from;
        for _ in 0..spans.len() {
            let Some(next) = pocket::step_spans(&spans, at, direction) else {
                return;
            };
            if let Some(hit) = cards[next].hit() {
                self.panel.makeFirstResponder(Some(hit));
                return;
            }
            at = next;
        }
    }

    /// The keyboard in the panel open, if any (true): what it covers
    /// never takes it.
    fn focus_panel(&self) -> bool {
        let (panel, picker) = match self.opened.borrow().as_ref() {
            Some(o) => (o.holds.panel().cloned(), o.holds.picker().cloned()),
            None => return false,
        };
        if let Some(view) = panel {
            view.focus(true);
        }
        if let Some(picker) = picker {
            picker.focus();
        }
        true
    }

    /// The cards' frames in the case, the chat among them, and their size
    /// (the pocket's area while a panel is open).
    fn layout_cards(&self) -> NSSize {
        let editing = self.editing.borrow().clone();
        if let Some(frame) = editing {
            return self.layout_editing(&frame);
        }
        let look = self.look.get();
        let cells = look.cells();
        let board = self.board.get();
        let chat = board.chat.filter(|_| self.chat_shown());
        // Over the Ask field when it sits under them.
        let dy = self.under_field();
        if let Some(empty) = self.empty.borrow().as_ref() {
            // The chat says what to do without cards.
            empty.pebble.setHidden(chat.is_some());
            if chat.is_none() {
                let pad = card::PAD;
                let height = empty.state.fit(EMPTY_WIDTH - 2.0 * pad);
                let size = NSSize::new(EMPTY_WIDTH, height + 2.0 * pad);
                empty
                    .pebble
                    .setFrame(NSRect::new(NSPoint::new(0.0, dy), size));
                empty.state.setFrameOrigin(NSPoint::new(pad, pad));
                return size;
            }
        }
        let cards = self.cards.borrow();
        let mut spots = self
            .spots
            .borrow()
            .clone()
            .filter(|spots| spots.len() == cards.len())
            .unwrap_or_else(|| layout::flow(cards.len()));
        let mut heights: Vec<f64> = cards
            .iter()
            .zip(&spots)
            .map(|(view, spot)| view.fit(spot.width_in(cells)))
            .collect();
        // Open, a card never shrinks: a reading that changes its lines at
        // each tick (a rate, the busiest app) does not shake the pocket.
        let idents: Vec<_> = cards
            .iter()
            .zip(&spots)
            .map(|(view, spot)| (view.ident(), spot.width_in(cells).round() as i64))
            .collect();
        layout::steady(&mut heights, &idents, &mut self.held.borrow_mut());
        // The chat a tile as a card is, its least height its own.
        if let Some(chat) = chat {
            spots.push(chat);
            heights.push(chat::least_tile(look.compact, chat.tall));
        }
        let shown = layout::has_footer(cards.len(), chat.is_some());
        self.footer.setHidden(!shown);
        let footer = shown.then(|| self.footer.frame().size);
        let Arranged {
            cards: mut frames,
            footer: footer_frame,
            size,
        } = layout::arrange_grid(&spots, &heights, footer, cells, board.shape(look));
        let chat_frame = chat.and_then(|_| frames.pop());
        // A sheet open leaves the pocket as it is: it floats over it.
        let (area, shift) = (size, 0.0);
        let moved = |frame: NSRect| {
            NSRect::new(
                NSPoint::new(frame.origin.x + shift, frame.origin.y + dy),
                frame.size,
            )
        };
        // The row of "Hide", the pencil and "See all" stays at the bottom:
        // the Ask field under the cards sits between them and it.
        let kept_down = |frame: NSRect| {
            NSRect::new(
                NSPoint::new(frame.origin.x + shift, frame.origin.y),
                frame.size,
            )
        };
        // A sheet open leaves the pocket whole under its veil.
        for (view, frame) in cards.iter().zip(frames) {
            view.pebble.setFrame(moved(frame));
            view.place();
            view.pebble.setHidden(false);
        }
        if let Some(frame) = footer_frame {
            self.footer.setFrame(kept_down(frame));
            // The pencil beside "See all", "Hide" on the left of the same
            // row, each when it fits.
            let hide = self.hide.frame().size;
            let pencil = self.edit.frame().size;
            let (edit_x, fits) = layout::footer_row(
                frame.origin.x,
                self.edits.get().then_some(pencil.width),
                hide.width,
            );
            self.hide.setFrame(kept_down(NSRect::new(
                NSPoint::new(0.0, frame.origin.y),
                NSSize::new(hide.width, frame.size.height),
            )));
            self.hide_fits.set(fits);
            let shown = fits && self.hides.get();
            self.hide.setHidden(!shown);
            if let Some(x) = edit_x {
                self.edit.setFrame(kept_down(NSRect::new(
                    NSPoint::new(x, frame.origin.y),
                    NSSize::new(pencil.width, frame.size.height),
                )));
            }
            self.edit_fits.set(edit_x.is_some());
            self.edit.setHidden(edit_x.is_none());
        } else {
            self.hide_fits.set(false);
            self.hide.setHidden(true);
            self.edit_fits.set(false);
            self.edit.setHidden(true);
        }
        if let Some(frame) = chat_frame {
            self.chat.set_frame(moved(frame));
        }
        if let Some(opened) = self.opened.borrow().as_ref() {
            // The veil over the whole pocket; the sheet's own frame comes
            // once the pocket is placed on the screen (`fit_sheet`).
            let bounds = rect(0.0, 0.0, area.width, area.height + dy);
            opened.shield.setFrame(bounds);
            opened.veil.setFrame(bounds);
            self.shape_veil(&opened.veil_shape, bounds, self.covered());
            let card = opened.holds.card();
            let from = cards
                .iter()
                .find(|view| card == Some((view.shape.module, view.shape.key)))
                .map(|view| view.pebble.frame());
            // A card gone meanwhile: back into the middle of the pocket.
            opened.from.set(from.unwrap_or_else(|| {
                NSRect::new(
                    NSPoint::new(area.width / 2.0 - 1.0, dy + area.height / 2.0 - 1.0),
                    NSSize::new(2.0, 2.0),
                )
            }));
        }
        area
    }

    /// Everything that comes out of the creature, in drawing order.
    fn items(&self) -> Vec<Retained<NSView>> {
        let mut items: Vec<Retained<NSView>> = Vec::new();
        if let Some(frame) = self.editing.borrow().as_ref() {
            // The tray first, out of the head with the cards, then the
            // marks and the bar over them.
            items.push(Retained::into_super(frame.under.clone()));
            if !self.ask.isHidden() {
                items.push(Retained::into_super(self.ask.clone()));
            }
            if self.chat_shown() {
                items.push(Retained::into_super(self.chat.pebble.clone()));
            }
            items.extend(
                self.cards
                    .borrow()
                    .iter()
                    .filter(|view| !view.pebble.isHidden())
                    .map(|view| Retained::into_super(view.pebble.clone())),
            );
            items.push(Retained::into_super(frame.over.clone()));
            return items;
        }
        if self.field_shown() {
            items.push(Retained::into_super(self.ask.clone()));
        }
        if let Some(opened) = self.opened.borrow().as_ref() {
            items.push(Retained::into_super(opened.holds.sheet().clone()));
        }
        if self.chat_shown() {
            items.push(Retained::into_super(self.chat.pebble.clone()));
        }
        if let Some(empty) = self.empty.borrow().as_ref()
            && !self.chat_shown()
        {
            items.push(Retained::into_super(empty.pebble.clone()));
            return items;
        }
        items.extend(
            self.cards
                .borrow()
                .iter()
                .filter(|view| !view.pebble.isHidden())
                .map(|view| Retained::into_super(view.pebble.clone())),
        );
        if !self.hide.isHidden() {
            items.push(Retained::into_super(self.hide.clone()));
        }
        if !self.edit.isHidden() {
            items.push(Retained::into_super(self.edit.clone()));
        }
        items.push(Retained::into_super(self.footer.clone()));
        items
    }

    /// Whether the pointer at `point` (in the case) is over something it
    /// draws: a tile, the footer, the Ask field (the whole case while a
    /// panel or the keys are over it). A hole lets it through.
    fn takes_mouse_at(&self, point: NSPoint) -> bool {
        let case = self.case.frame();
        let whole = NSRect::new(NSPoint::new(0.0, 0.0), case.size);
        if let Some(opened) = self.opened.borrow().as_ref() {
            // The sheet, and the pocket under its veil (a click there
            // closes the sheet); around them, clicks go through. So too
            // with the edit mode's picker.
            let sheet = opened.holds.sheet().frame();
            let sheet = NSRect::new(
                NSPoint::new(
                    sheet.origin.x - case.origin.x,
                    sheet.origin.y - case.origin.y,
                ),
                sheet.size,
            );
            return grow::hit(point, whole, sheet) != grow::Hit::Outside;
        }
        if let Some(frame) = self.editing.borrow().as_ref() {
            return frame.takes_mouse_at(point);
        }
        if self.help_shown() {
            return layout::over(&[whole], point);
        }
        let frames: Vec<NSRect> = self
            .items()
            .iter()
            .filter(|view| !view.isHidden())
            .map(|view| view.frame())
            .collect();
        layout::over(&frames, point)
    }

    /// The case fitted to `visible`, above the head at `head` or beside
    /// the creature, as the look says and the room allows.
    fn place_over(&self, head: NSPoint, visible: NSRect) {
        let emergence = &habitat::current().emergence;
        let body = self.body_at(head);
        let rooms = Rooms::of(head, body, visible, emergence.gap);
        // What a panel may take: the screen above the head (or its whole
        // height beside the creature), the Ask field left out.
        let ask = if self.field_shown() {
            self.ask_field.fitting_height() + 2.0 * ASK_PAD + layout::GAP
        } else {
            0.0
        };
        self.room.set((rooms.above - ask).max(0.0));
        let mut size = self.layout();
        let side = layout::side(
            self.look.get().position,
            size,
            rooms.above,
            rooms.left,
            rooms.right,
        );
        if side != Position::Above {
            self.room.set((rooms.tall - ask).max(0.0));
            size = self.layout();
        }
        let inner = NSRect::new(
            NSPoint::new(
                visible.origin.x + SCREEN_MARGIN,
                visible.origin.y + SCREEN_MARGIN,
            ),
            NSSize::new(
                (visible.size.width - 2.0 * SCREEN_MARGIN).max(0.0),
                (visible.size.height - 2.0 * SCREEN_MARGIN).max(0.0),
            ),
        );
        let placement = match side {
            Position::Left | Position::Right => {
                opening::place_beside(size, head, body, inner, emergence, side == Position::Left)
            }
            _ => opening::place(size, head, inner, emergence),
        };
        self.arrange(&placement);
        self.fit_sheet(inner);
        // The sheet drawn where it now goes, as the motion stands.
        if self.opened.borrow().is_some() {
            self.apply_panel(CACurrentMediaTime());
        }
    }

    /// A card's sheet open: its frame at its own size out of its card,
    /// over the pocket as it now stands on the screen (`inner`, the
    /// screen less its margin), and the window grown once to hold it and
    /// its shadow, the pocket left where it is on the screen. Called as
    /// the pocket is placed, never while the motion runs.
    fn fit_sheet(&self, inner: NSRect) {
        let opened = self.opened.borrow();
        let Some(opened) = opened.as_ref() else {
            return;
        };
        let window = self.panel.frame();
        let case = self.case.frame();
        let origin = NSPoint::new(
            window.origin.x + case.origin.x,
            window.origin.y + case.origin.y,
        );
        let on_screen = |frame: NSRect| {
            NSRect::new(
                NSPoint::new(frame.origin.x + origin.x, frame.origin.y + origin.y),
                frame.size,
            )
        };
        let card = on_screen(opened.from.get());
        let pocket = on_screen(rect(0.0, 0.0, case.size.width, case.size.height));
        // A panel at the size its module asks (two columns wide and as
        // tall as its blocks by default), the picker at its own.
        let preferred = match &opened.holds {
            Holds::Panel { view, .. } => view.preferred(),
            Holds::Picker(_) => crate::module::SheetSize::wide(edit::picker::WIDTH),
        };
        let width = preferred
            .width
            .unwrap_or_else(|| self.look.get().cells().wide())
            .min(inner.size.width);
        // The screen's visible frame, and within it room for the sheet's
        // shadow all round: the window holding them never goes past it,
        // or macOS would move it, and the pocket with it.
        let visible = NSRect::new(
            NSPoint::new(
                inner.origin.x - SCREEN_MARGIN,
                inner.origin.y - SCREEN_MARGIN,
            ),
            NSSize::new(
                inner.size.width + 2.0 * SCREEN_MARGIN,
                inner.size.height + 2.0 * SCREEN_MARGIN,
            ),
        );
        let shade = grow::SHADOW_ROOM;
        let inner = NSRect::new(
            NSPoint::new(visible.origin.x + shade, visible.origin.y + shade),
            NSSize::new(
                (visible.size.width - 2.0 * shade).max(1.0),
                (visible.size.height - 2.0 * shade).max(1.0),
            ),
        );
        let room = grow::sheet_room(pocket, inner);
        let height = preferred.height.unwrap_or_else(|| match &opened.holds {
            Holds::Panel { view, .. } => view.fitted(width, room),
            Holds::Picker(picker) => picker.fitted(width, room),
        });
        let sheet = grow::sheet_frame(card, pocket, inner, NSSize::new(width, height));
        let held = grow::holding(window, sheet, visible);
        if held != window {
            self.panel.setFrame_display(held, false);
            let bounds = rect(0.0, 0.0, held.size.width, held.size.height);
            self.stage.setFrame(bounds);
            self.whole.setFrame(bounds);
            // The case where it was on the screen: nothing moves.
            self.case.setFrameOrigin(NSPoint::new(
                origin.x - held.origin.x,
                origin.y - held.origin.y,
            ));
        }
        match &opened.holds {
            Holds::Panel { view, .. } => view.set_size(sheet.size),
            Holds::Picker(picker) => picker.set_size(sheet.size),
        }
        opened.to.set(NSRect::new(
            NSPoint::new(sheet.origin.x - origin.x, sheet.origin.y - origin.y),
            sheet.size,
        ));
    }

    fn arrange(&self, placement: &Placement) {
        // Shown, a window grown for a sheet stays as it is while the
        // pocket fits in it: moving the window and the cards back in it
        // at once can show them shifted for a frame. It goes back to its
        // own size when the pocket next comes out.
        let window = self.panel.frame();
        let keep = self.panel.isVisible() && grow::contains(window, placement.panel);
        let frame = if keep { window } else { placement.panel };
        if !keep {
            self.panel.setFrame_display(frame, false);
        }
        let size = frame.size;
        let bounds = rect(0.0, 0.0, size.width, size.height);
        self.stage.setFrame(bounds);
        self.whole.setFrame(bounds);
        self.case.setFrame(NSRect::new(
            NSPoint::new(
                placement.case.origin.x + placement.panel.origin.x - frame.origin.x,
                placement.case.origin.y + placement.panel.origin.y - frame.origin.y,
            ),
            placement.case.size,
        ));
        let case = placement.case.origin;
        self.anchor.set(NSPoint::new(
            placement.anchor.x - case.x,
            placement.anchor.y - case.y,
        ));
        for item in self.items() {
            if let Some(layer) = item.layer() {
                skin::quietly(|| layer.setTransform(identity()));
            }
        }
    }

    /// The visible frame of the display showing `point`, else the first.
    fn visible_at(&self, point: NSPoint) -> NSRect {
        let screens = NSScreen::screens(self.mtm);
        let inside = |frame: NSRect| {
            point.x >= frame.origin.x
                && point.x < frame.origin.x + frame.size.width
                && point.y >= frame.origin.y
                && point.y < frame.origin.y + frame.size.height
        };
        let showing = screens.iter().find(|screen| inside(screen.frame()));
        showing
            .or_else(|| screens.iter().next())
            .map_or(rect(0.0, 0.0, 1440.0, 900.0), |screen| {
                screen.visibleFrame()
            })
    }

    /// Each item's delay out of the creature: nearest the head first.
    fn delays(&self, items: &[Retained<NSView>]) -> Vec<f64> {
        let frames: Vec<NSRect> = items.iter().map(|item| item.frame()).collect();
        layout::ranks(&frames, self.anchor.get())
            .into_iter()
            .map(|rank| rank as f64 * STAGGER)
            .collect()
    }

    /// Each item's delay back into the creature: farthest first, the
    /// whole wait no longer than [`CLOSE_STAGGER_MOST`].
    fn closing_delays(&self, items: &[Retained<NSView>]) -> Vec<f64> {
        let frames: Vec<NSRect> = items.iter().map(|item| item.frame()).collect();
        let ranks = layout::ranks(&frames, self.anchor.get());
        let last = ranks.iter().copied().max().unwrap_or(0);
        let step = if last == 0 {
            0.0
        } else {
            CLOSE_STAGGER.min(CLOSE_STAGGER_MOST / last as f64)
        };
        ranks
            .into_iter()
            .map(|rank| (last - rank) as f64 * step)
            .collect()
    }

    /// Snapshots: the cards `t` seconds into going back into the
    /// creature, or open with `None`.
    fn show_closing_at(&self, t: Option<f64>) {
        let emergence = &habitat::current().emergence;
        let frames = opening::closing(emergence);
        let items = self.items();
        let delays = self.closing_delays(&items);
        let anchor = self.anchor.get();
        for (item, delay) in items.iter().zip(delays) {
            let scale = t.map_or((1.0, 1.0), |t| {
                let at = ((t - delay).max(0.0) * FRAME_RATE).round() as usize;
                frames[at.min(frames.len() - 1)]
            });
            if let Some(layer) = item.layer() {
                let transform = opening::emerging(emergence, scale, anchor, pivot(&layer));
                skin::quietly(|| layer.setTransform(transform));
            }
        }
    }

    fn show_opening_at(&self, t: Option<f64>) {
        let emergence = &habitat::current().emergence;
        let items = self.items();
        let delays = self.delays(&items);
        let anchor = self.anchor.get();
        for (item, delay) in items.iter().zip(delays) {
            let scale = t.map_or((1.0, 1.0), |t| {
                if t < delay {
                    emergence.from
                } else {
                    opening::opening_at(emergence, t - delay)
                }
            });
            if let Some(layer) = item.layer() {
                let transform = opening::emerging(emergence, scale, anchor, pivot(&layer));
                skin::quietly(|| layer.setTransform(transform));
            }
        }
    }

    /// The cards stretch out of the creature one after the other, or the
    /// pocket fades in.
    fn play_opening(&self) {
        self.motion.set(self.motion.get() + 1);
        self.opened_at.set(CACurrentMediaTime());
        let Some(whole) = self.whole.layer() else {
            return;
        };
        whole.removeAllAnimations();
        let items = self.items();
        if motion::reduced() {
            skin::quietly(|| whole.setOpacity(0.0));
            fade(&whole, 1.0, None);
            return;
        }
        skin::quietly(|| whole.setOpacity(1.0));
        let frames = opening::opening(&habitat::current().emergence);
        let delays = self.delays(&items);
        let now = CACurrentMediaTime();
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        for (item, delay) in items.iter().zip(delays) {
            if let Some(layer) = item.layer() {
                layer.removeAllAnimations();
                self.play(&layer, &frames, Some(now + delay));
            }
        }
        CATransaction::commit();
    }

    /// Back into the creature together (or a fade), then the panel goes.
    fn play_closing(shell: &Rc<Shell>) {
        // What is being written in a panel is saved before it goes.
        shell.release_panel_keyboard();
        let generation = shell.motion.get() + 1;
        shell.motion.set(generation);
        shell.closing.set(true);
        let Some(whole) = shell.whole.layer() else {
            shell.panel.orderOut(None);
            return;
        };
        let weak = Rc::downgrade(shell);
        let done: Box<dyn Fn()> = Box::new(move || {
            let Some(shell) = weak.upgrade() else {
                return;
            };
            // Opened again meanwhile: it stays.
            if shell.motion.get() != generation {
                return;
            }
            shell.panel.orderOut(None);
            shell.closing.set(false);
            // It opens on its cards next time.
            shell.close_now();
            shell.layout();
            skin::quietly(|| {
                if let Some(whole) = shell.whole.layer() {
                    whole.removeAllAnimations();
                    whole.setOpacity(1.0);
                }
                for item in shell.items() {
                    if let Some(layer) = item.layer() {
                        layer.removeAllAnimations();
                        layer.setTransform(identity());
                    }
                }
            });
        });
        if motion::reduced() {
            fade(&whole, 0.0, Some(done));
            return;
        }
        let frames = opening::closing(&habitat::current().emergence);
        let block = RcBlock::new(done);
        let items = shell.items();
        let delays = shell.closing_delays(&items);
        let now = CACurrentMediaTime();
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        // SAFETY: the block runs once on the main thread, when the animations end.
        unsafe { CATransaction::setCompletionBlock(Some(&block)) };
        for (item, delay) in items.iter().zip(delays) {
            if let Some(layer) = item.layer() {
                layer.removeAllAnimations();
                // The farthest first; the others hold until their turn.
                shell.play(&layer, &frames, (delay > 0.0).then_some(now + delay));
            }
        }
        CATransaction::commit();
    }

    /// Plays `frames` (width and height scales, 60 a second) on `layer`
    /// about the creature's head, from `begin` (media time) if given, in
    /// the transaction open around it.
    fn play(&self, layer: &CALayer, frames: &[(f64, f64)], begin: Option<f64>) {
        let anchor = self.anchor.get();
        let pivot = pivot(layer);
        let emergence = &habitat::current().emergence;
        let values: Vec<Retained<NSValue>> = frames
            .iter()
            // SAFETY: a plain struct boxed in an NSValue.
            .map(|scale| unsafe {
                NSValue::valueWithCATransform3D(opening::emerging(emergence, *scale, anchor, pivot))
            })
            .collect();
        let last = frames.last().copied().unwrap_or((1.0, 1.0));
        let animation =
            CAKeyframeAnimation::animationWithKeyPath(Some(&NSString::from_str("transform")));
        let values = scenery::any(NSArray::from_retained_slice(&values));
        // SAFETY: an array of NSValue-wrapped transforms, as the key path expects.
        unsafe { animation.setValues(Some(&values)) };
        animation.setDuration(frames.len().saturating_sub(1) as f64 / FRAME_RATE);
        if let Some(begin) = begin {
            animation.setBeginTime(begin);
            // Small and waiting in the head until its turn comes.
            // SAFETY: Core Animation's fill mode constants are immutable statics.
            animation.setFillMode(unsafe { kCAFillModeBackwards });
        }
        layer.setTransform(opening::emerging(emergence, last, anchor, pivot));
        layer.addAnimation_forKey(&animation, Some(&NSString::from_str("emerge")));
    }

    fn mark_creature(&self, shown: bool) {
        if let Some(old) = self.mark.take() {
            old.removeFromSuperview();
        }
        if !shown {
            return;
        }
        let colors = palette::for_view(&self.case);
        let case = self.case.frame().origin;
        let anchor = self.anchor.get();
        let (x, y) = (case.x + anchor.x, case.y + anchor.y);
        let size = 22.0;
        // The stage is y-up: the mark's top at the head.
        let mark = TopDownView::new(self.mtm, rect(x - size / 2.0, y - size, size, size));
        mark.setWantsLayer(true);
        if let Some(layer) = mark.layer() {
            let ring = CAShapeLayer::new();
            let bounds = CGRect::new(CGPoint::new(2.0, 2.0), CGSize::new(size - 4.0, size - 4.0));
            ring.setPath(Some(&pebble::path(
                bounds,
                Radii::uniform(size / 2.0 - 2.0),
            )));
            ring.setFillColor(Some(&colors.cg(Token::Moss)));
            ring.setStrokeColor(Some(&colors.cg(Token::Ink)));
            ring.setLineWidth(2.0);
            layer.addSublayer(&ring);
        }
        self.stage.addSubview(&mark);
        self.mark.replace(Some(mark));
    }
}

/// The middle of `rect` (in the case) as a share of `view`'s frame (in
/// the case too): what a tile's mark turns about to turn with its tile.
fn about_middle_of(view: &NSView, rect: NSRect) -> (f64, f64) {
    let frame = view.frame();
    let share = |middle: f64, origin: f64, length: f64| {
        if length > 0.0 {
            (middle - origin) / length
        } else {
            0.5
        }
    };
    (
        share(
            rect.origin.x + rect.size.width / 2.0,
            frame.origin.x,
            frame.size.width,
        ),
        share(
            rect.origin.y + rect.size.height / 2.0,
            frame.origin.y,
            frame.size.height,
        ),
    )
}

/// The edit mode in the case.
impl Shell {
    /// The edit mode ends: its views go, the cards take their clicks
    /// again and settle (as a card dropped does), the footer and the Ask
    /// field come back.
    fn end_edit(this: &Rc<Shell>) {
        let Some(frame) = this.editing.take() else {
            return;
        };
        if let Some(monitor) = this.clicks.take() {
            // SAFETY: added by `watch_clicks`, removed once.
            unsafe { NSEvent::removeMonitor(&monitor) };
        }
        frame.end();
        // Its picker goes with it, at once.
        if this
            .opened
            .borrow()
            .as_ref()
            .is_some_and(|o| o.holds.picker().is_some())
        {
            this.close_now();
        }
        for card in this.cards.borrow().iter() {
            card.set_inert(false);
        }
        this.chat.set_editing(false);
        this.show_talk();
        this.relayout();
        if !motion::reduced() {
            let key = NSString::from_str("transform.translation.y");
            for (layer, _) in this.tile_layers() {
                let settle = crate::ui::design::spring::Spring::SETTLE.animation(
                    &key,
                    -crate::ui::design::spring::SETTLE_FROM_Y,
                    0.0,
                );
                settle.setAdditive(true);
                layer.addAnimation_forKey(&settle, Some(&NSString::from_str("edit-settle")));
            }
        }
        let saved = this.edit_words.borrow().saved.clone();
        crate::ui::speech::announce(&this.case, &saved);
    }

    /// While it is edited, every click in another app's window (the
    /// pocket lets the clicks around its tiles through) nudges it: each
    /// one, not only the one that took the keyboard away.
    fn watch_clicks(this: &Rc<Shell>) {
        if this.clicks.borrow().is_some() {
            return;
        }
        let mask = objc2_app_kit::NSEventMask::LeftMouseDown
            | objc2_app_kit::NSEventMask::RightMouseDown
            | objc2_app_kit::NSEventMask::OtherMouseDown;
        let me = this.me.clone();
        let seen = RcBlock::new(move |_event: NonNull<NSEvent>| {
            if let Some(shell) = me.upgrade() {
                Shell::nudge(&shell, true);
            }
        });
        let monitor = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &seen);
        this.clicks.replace(monitor);
    }

    /// The nudge of a click elsewhere, once for a click seen twice (in
    /// another app, and as the keyboard taken away). `elsewhere`: from
    /// outside the app, which macOS asking for an access the edit mode
    /// set off is not (it gets the keyboard back after).
    fn nudge(this: &Rc<Shell>, elsewhere: bool) {
        let frame = this.editing.borrow().clone();
        let Some(frame) = frame else {
            return;
        };
        if elsewhere && frame.asked() {
            Shell::take_keys_back(this);
            return;
        }
        let now = CACurrentMediaTime();
        if now - this.nudged_at.get() < edit::look::NUDGE {
            return;
        }
        this.nudged_at.set(now);
        frame.still();
        if !motion::reduced()
            && let Some(layer) = this.whole.layer()
        {
            edit::look::play_nudge(&layer);
        }
        frame.pulse_done();
        let still = this.edit_words.borrow().still.clone();
        crate::ui::speech::announce(&this.case, &still);
    }

    /// Once macOS's question for an access is answered (a click on it),
    /// the keyboard comes back to the pocket edited.
    fn take_keys_back(this: &Rc<Shell>) {
        let me = this.me.clone();
        let block = RcBlock::new(move |_: NonNull<NSTimer>| {
            if let Some(shell) = me.upgrade()
                && shell.editing.borrow().is_some()
                && shell.panel.isVisible()
            {
                shell.panel.makeKeyWindow();
            }
        });
        // SAFETY: the block only runs on the main thread, from the run
        // loop, once; it holds the shell weakly.
        let timer = unsafe { NSTimer::timerWithTimeInterval_repeats_block(0.6, false, &block) };
        // SAFETY: the main thread's run loop takes a new timer in the
        // common modes, a constant Foundation defines.
        unsafe { NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
    }

    /// The tiles' layers and frames: the cards shown, the chat on its
    /// tile, the edit mode's ghosts.
    fn tile_layers(&self) -> Vec<(Retained<CALayer>, NSRect)> {
        let mut views: Vec<Retained<NSView>> = self
            .cards
            .borrow()
            .iter()
            .filter(|view| !view.pebble.isHidden())
            .map(|view| Retained::into_super(view.pebble.clone()))
            .collect();
        if self.chat_shown() {
            views.push(Retained::into_super(self.chat.pebble.clone()));
        }
        if let Some(frame) = self.editing.borrow().as_ref() {
            views.extend(frame.ghost_views());
        }
        views
            .iter()
            .filter_map(|view| {
                let layer = view.layer()?;
                let frame = view.convertRect_toView(view.bounds(), Some(&self.case));
                Some((layer, frame))
            })
            .collect()
    }

    /// The cards, the chat and the edit mode laid out together: the grid
    /// whole, the tray and the bar around it; the case's size.
    fn layout_editing(&self, frame: &Rc<EditFrame>) -> NSSize {
        let look = self.look.get();
        let cells = look.cells();
        let board = self.board.get();
        let chat = board.chat.filter(|_| self.chat_shown());
        if let Some(empty) = self.empty.borrow().as_ref() {
            empty.pebble.setHidden(true);
        }
        let cards = self.cards.borrow();
        let spots = self
            .spots
            .borrow()
            .clone()
            .filter(|spots| spots.len() == cards.len())
            .unwrap_or_else(|| layout::flow(cards.len()));
        let edit_cards: Vec<EditCard> = cards
            .iter()
            .zip(&spots)
            .map(|(view, spot)| EditCard {
                card: pocket::CardId::new(view.shape.module, view.shape.key),
                spot: *spot,
                height: view.fit(spot.width_in(cells)),
                radii: view.pebble.radii(),
                view: Retained::into_super(view.pebble.clone()),
            })
            .collect();
        // The Ask field at its place among them, never typed in here: dim
        // without the brain, which it shows with.
        let field = self.ask_field.fitting_height() + 2.0 * ASK_PAD;
        let brain = self.conversation.borrow().is_some();
        if !brain {
            self.ask_field.set_placeholder(&frame.field_hint());
        }
        let laid = frame.lay_out(
            &edit_cards,
            chat.map(|spot| EditChat {
                spot,
                radii: self.chat.pebble.radii(),
                view: Retained::into_super(self.chat.pebble.clone()),
            }),
            Some(EditField {
                view: Retained::into_super(self.ask.clone()),
                height: field,
                radii: self.ask.radii(),
            }),
            cells,
            look.shortest(),
            look.compact,
        );
        self.sync_picker(frame, rect(0.0, 0.0, laid.size.width, laid.size.height));
        for (view, rect) in cards.iter().zip(&laid.cards) {
            view.pebble.setFrame(*rect);
            view.place();
            view.pebble.setHidden(false);
        }
        if let Some(rect) = laid.chat {
            self.chat.set_frame(rect);
        }
        match laid.field {
            Some(at) => {
                self.ask.setFrame(at);
                self.ask_field.setFrame(rect(
                    ASK_PAD,
                    ASK_PAD,
                    at.size.width - 2.0 * ASK_PAD,
                    at.size.height - 2.0 * ASK_PAD,
                ));
                self.ask.setAlphaValue(if brain { 1.0 } else { 0.45 });
                self.ask.setHidden(false);
            }
            None => self.ask.setHidden(true),
        }
        self.footer.setHidden(true);
        self.hide.setHidden(true);
        self.hide_fits.set(false);
        self.edit.setHidden(true);
        self.edit_fits.set(false);
        laid.size
    }
}

/// A sheet over the pocket (a card's panel, the edit mode's picker):
/// opening it, closing it, and the motion between.
impl Shell {
    /// Opens `module`'s panel from its card `key`, growing out of it.
    fn open_panel(this: &Rc<Shell>, module: &'static str, key: ControlKey, keyboard: bool) {
        // Edited, the cards' buttons are off: a press selects.
        if this.opened.borrow().is_some() || this.closing.get() || this.editing.borrow().is_some() {
            return;
        }
        let Some(panel) = this
            .panels
            .borrow()
            .iter()
            .find(|(each, _)| *each == module)
            .map(|(_, panel)| panel.for_card(key))
        else {
            return;
        };
        let Some(send) = this.send.borrow().clone() else {
            return;
        };
        let weak = Rc::downgrade(this);
        let back: Rc<dyn Fn()> = Rc::new(move || {
            if let Some(shell) = weak.upgrade() {
                Shell::close_panel(&shell);
            }
        });
        let settings = Rc::clone(&this.settings);
        let view = PanelView::new(
            this.mtm,
            module,
            &panel,
            &this.words.borrow().panel,
            &send,
            back,
            Rc::new(move || settings(module)),
        );
        // Over every card, its own one too: the pebble starts on it, its
        // corners, carrying its texts, and the others slide away under it.
        if let Some(card) = this
            .cards
            .borrow()
            .iter()
            .find(|view| view.shape.module == module && view.shape.key == key)
        {
            card.settle();
            view.sheet.set_variant(card.pebble.variant());
            view.set_card_look(card.pebble.fill(), card.pebble.radii());
            view.set_ghost(card.ghost());
        }
        // The keys go away: the panel has its own.
        this.show_help(false);
        let weak = Rc::downgrade(this);
        this.open_sheet(
            Holds::Panel {
                view: Rc::clone(&view),
                key,
                keyboard,
            },
            move || {
                if let Some(shell) = weak.upgrade() {
                    Shell::close_panel(&shell);
                }
            },
        );
        this.relayout();
        this.apply_panel(CACurrentMediaTime());
        Shell::start_stepping(this);
        view.focus(keyboard);
    }

    /// `holds` floating over the pocket, opening from now, the pocket
    /// under a veil whose click runs `close`; the caller lays it out and
    /// steps its motion.
    fn open_sheet(&self, holds: Holds, close: impl Fn() + 'static) {
        // The veil over the pocket: a click on it closes the sheet.
        let shield = ClickView::new(self.mtm, NSRect::ZERO);
        shield.set_action(close, None);
        let shield: Retained<NSView> = Retained::into_super(shield);
        let veil = NSView::initWithFrame(NSView::alloc(self.mtm), NSRect::ZERO);
        veil.setWantsLayer(true);
        let veil_shape = CAShapeLayer::new();
        let dark = crate::ui::design::color::Rgb::hex(0x000000).cg();
        skin::quietly(|| veil_shape.setFillColor(Some(&dark)));
        if let Some(layer) = veil.layer() {
            layer.addSublayer(&veil_shape);
        }
        veil.setAlphaValue(0.0);
        self.case.addSubview(&veil);
        self.case.addSubview(&shield);
        // The sheet floats over the pocket, out of the case: it may go
        // past it.
        self.whole.addSubview(holds.sheet());
        self.opened.replace(Some(Opened {
            holds,
            shield,
            veil,
            veil_shape,
            from: Cell::new(NSRect::ZERO),
            to: Cell::new(NSRect::ZERO),
            step: Cell::new(Step::Opening {
                at: CACurrentMediaTime(),
            }),
        }));
    }

    /// The edit mode's picker as a sheet over the pocket edited: opened
    /// out of its "+" as the edit mode opens it, closed back into it as
    /// the edit mode lets it go (a pick, Esc, its close pebble, a click
    /// on the veiled pocket). Its veil over the tray and the bar and the
    /// "+" it grows out of follow the pocket as laid out (`bounds`, the
    /// case).
    fn sync_picker(&self, frame: &Rc<EditFrame>, bounds: NSRect) {
        let wanted = frame.picker();
        let held = self
            .opened
            .borrow()
            .as_ref()
            .and_then(|o| o.holds.picker().cloned());
        let same = matches!((&wanted, &held), (Some(w), Some(h)) if Rc::ptr_eq(w, h));
        if !same {
            match wanted {
                Some(picker) => {
                    self.close_now();
                    let weak = Rc::downgrade(frame);
                    self.open_sheet(Holds::Picker(picker), move || {
                        if let Some(frame) = weak.upgrade() {
                            frame.set_pop(None);
                        }
                    });
                }
                None if held.is_some() => {
                    if let Some(opened) = self.opened.borrow().as_ref() {
                        closing_from_now(opened);
                    }
                }
                None => {}
            }
            if let Some(shell) = self.me.upgrade() {
                Shell::start_stepping(&shell);
            }
        }
        let opened = self.opened.borrow();
        let Some(opened) = opened.as_ref().filter(|o| o.holds.picker().is_some()) else {
            return;
        };
        opened.shield.setFrame(bounds);
        opened.veil.setFrame(bounds);
        self.shape_veil(&opened.veil_shape, bounds, frame.veiled());
        // Its "+" gone (a card put there), it closes where it was.
        if let Some(from) = frame.picker_from() {
            opened.from.set(from);
        }
    }

    /// Back to the cards, the panel shrinking into its card. False when
    /// no panel is open (the picker is the edit mode's to close).
    fn close_panel(this: &Rc<Shell>) -> bool {
        let keyboard = {
            let opened = this.opened.borrow();
            let Some(opened) = opened.as_ref() else {
                return false;
            };
            let Holds::Panel { keyboard, .. } = opened.holds else {
                return false;
            };
            if !closing_from_now(opened) {
                return true;
            }
            keyboard
        };
        // Leaving the editor saves it.
        if let Some(window) = this.case.window() {
            window.makeFirstResponder(None);
        }
        this.refresh_ghost();
        this.apply_panel(CACurrentMediaTime());
        Shell::start_stepping(this);
        if keyboard {
            this.focus_card();
        }
        true
    }

    /// The keyboard back on the card the panel came from.
    fn focus_card(&self) {
        let Some(key) = self.opened.borrow().as_ref().and_then(|o| o.holds.card()) else {
            return;
        };
        let cards = self.cards.borrow();
        let hit = cards
            .iter()
            .find(|view| (view.shape.module, view.shape.key) == key)
            .and_then(|view| view.hit());
        if let (Some(window), Some(hit)) = (self.panel.isVisible().then_some(&self.panel), hit) {
            window.makeFirstResponder(Some(hit));
        }
    }

    /// The sheet gone at once, the cards back as they were.
    fn close_now(&self) {
        self.stop_stepping();
        self.release_panel_keyboard();
        let Some(opened) = self.opened.take() else {
            return;
        };
        opened.holds.sheet().removeFromSuperview();
        opened.shield.removeFromSuperview();
        opened.veil.removeFromSuperview();
        // The picker leaves the pocket as it found it: nothing to show
        // again.
        if opened.holds.panel().is_none() {
            return;
        }
        for view in self.covered() {
            view.setHidden(false);
            view.setAlphaValue(1.0);
            if let Some(layer) = view.layer() {
                skin::quietly(|| layer.setTransform(identity()));
            }
        }
    }

    /// A panel open gives the keyboard up, so its editor saves (AppKit
    /// does not tell a text view it lost the keyboard when it is taken
    /// out of its window); the picker, if it still has it.
    fn release_panel_keyboard(&self) {
        let picker = match self.opened.borrow().as_ref() {
            Some(opened) => opened.holds.picker().map(|p| p.sheet.clone()),
            None => return,
        };
        let holds_keys = picker.is_none_or(|sheet| {
            self.panel
                .firstResponder()
                .and_then(|r| r.downcast::<NSView>().ok())
                .is_some_and(|view| view.isDescendantOf(&sheet))
        });
        if holds_keys {
            self.panel.makeFirstResponder(None);
        }
    }

    /// The card's texts the panel carries, drawn again as the card is
    /// now (its note just written), while the panel is on its way back.
    fn refresh_ghost(&self) {
        let opened = self.opened.borrow();
        let Some(opened) = opened.as_ref() else {
            return;
        };
        if !matches!(opened.step.get(), Step::Closing { .. }) {
            return;
        }
        let (Some(view), Some(key)) = (opened.holds.panel(), opened.holds.card()) else {
            return;
        };
        if let Some(card) = self
            .cards
            .borrow()
            .iter()
            .find(|card| (card.shape.module, card.shape.key) == key)
        {
            view.set_ghost(card.ghost());
        }
    }

    /// The veil's shape: each of `views` (what the pocket shows, or the
    /// edit mode's tray and bar) as it is drawn (a pebble with its own
    /// corners), so the desktop between them is not darkened.
    fn shape_veil(&self, shape: &CAShapeLayer, bounds: NSRect, mut views: Vec<Retained<NSView>>) {
        let path = CGMutablePath::new();
        if self.field_shown() {
            views.push(Retained::into_super(self.ask.clone()));
        }
        for view in views.iter().filter(|view| !view.isHidden()) {
            let frame = view.frame();
            let radii = view
                .clone()
                .downcast::<Pebble>()
                .map(|pebble| pebble.radii())
                .unwrap_or_else(|_| Radii::of(PebbleSize::S, Variant::A))
                .fitted(frame.size.width, frame.size.height);
            let rect = CGRect::new(
                CGPoint::new(frame.origin.x, frame.origin.y),
                CGSize::new(frame.size.width, frame.size.height),
            );
            pebble::add_segments(&path, &pebble::outline(rect, radii));
        }
        skin::quietly(|| {
            shape.setFrame(CGRect::new(
                CGPoint::new(0.0, 0.0),
                CGSize::new(bounds.size.width, bounds.size.height),
            ));
            shape.setPath(Some(&path));
        });
    }

    /// What a panel covers: every card and the "See all" pebble.
    fn covered(&self) -> Vec<Retained<NSView>> {
        let mut views: Vec<Retained<NSView>> = self
            .cards
            .borrow()
            .iter()
            .map(|view| Retained::into_super(view.pebble.clone()))
            .collect();
        if let Some(empty) = self.empty.borrow().as_ref()
            && !self.chat_shown()
        {
            views.push(Retained::into_super(empty.pebble.clone()));
        }
        if self.chat_shown() {
            views.push(Retained::into_super(self.chat.pebble.clone()));
        }
        views.push(Retained::into_super(self.hide.clone()));
        views.push(Retained::into_super(self.edit.clone()));
        views.push(Retained::into_super(self.footer.clone()));
        views
    }

    /// Draws the sheet and the cards as the motion stands at `now` (media
    /// time); once it is over, the sheet stays open, or goes.
    fn apply_panel(&self, now: f64) {
        let reduced = motion::reduced();
        let scale = self.panel.backingScaleFactor();
        let (pose, done, closing, from) = {
            let opened = self.opened.borrow();
            let Some(opened) = opened.as_ref() else {
                return;
            };
            let (from, to) = (opened.from.get(), opened.to.get());
            let (p, done, closing) = match opened.step.get() {
                Step::Open => (1.0, true, false),
                Step::Opening { at } | Step::Closing { at } => {
                    let opening = matches!(opened.step.get(), Step::Opening { .. });
                    let t = now - at;
                    // Over once within a tenth of a point of its end: its
                    // last frame on the screen's pixels is its end's, so
                    // nothing snaps as it lands, open or closed.
                    let length = grow::length(opening, reduced, grow::reach(from, to));
                    let p = if reduced {
                        let p = (t / length).clamp(0.0, 1.0);
                        if opening { p } else { 1.0 - p }
                    } else {
                        grow::progress(opening, t)
                    };
                    let done = t >= length;
                    let p = if done {
                        if opening { 1.0 } else { 0.0 }
                    } else {
                        p
                    };
                    (p, done, !opening)
                }
            };
            if done && !closing && opened.step.get() != Step::Open {
                opened.step.set(Step::Open);
                if let Some(view) = opened.holds.panel() {
                    view.flash_scroller();
                }
            }
            let mut pose = if reduced {
                grow::crossfade(to, p)
            } else {
                opened.holds.pose(from, to, p)
            };
            pose.frame = grow::snap(pose.frame, scale);
            // Its frames are in the case; the sheet floats over it.
            let case = self.case.frame().origin;
            let mut shown = pose;
            shown.frame.origin.x += case.x;
            shown.frame.origin.y += case.y;
            opened.holds.apply(&shown);
            opened.veil.setAlphaValue(grow::VEIL * pose.veil);
            (pose, done, closing, opened.holds.card())
        };
        // Closed, its pebble is on its card (or its "+") to the pixel:
        // the card shows in its place, nothing moves.
        if done && closing {
            self.close_now();
            self.relayout();
            return;
        }
        // The pocket stays as it is under the veil: only the card the
        // sheet grows out of fades with it under Reduce Motion.
        let Some(from) = from else {
            return;
        };
        let cards = self.cards.borrow();
        for view in cards.iter() {
            let own = (view.shape.module, view.shape.key) == from;
            view.pebble.setAlphaValue(if own { pose.own } else { 1.0 });
        }
    }

    /// Steps the motion 60 times a second until it is over.
    fn start_stepping(this: &Rc<Shell>) {
        if this.stepper.borrow().is_some() {
            return;
        }
        let weak = Rc::downgrade(this);
        let on_fire = RcBlock::new(move |_: NonNull<NSTimer>| {
            let Some(shell) = weak.upgrade() else {
                return;
            };
            shell.apply_panel(CACurrentMediaTime());
            let moving = shell.opened.borrow().as_ref().is_some_and(|opened| {
                matches!(
                    opened.step.get(),
                    Step::Opening { .. } | Step::Closing { .. }
                )
            });
            if !moving {
                shell.stop_stepping();
            }
        });
        // SAFETY: the block only runs on the main thread, from the run loop.
        let timer = unsafe {
            NSTimer::timerWithTimeInterval_repeats_block(1.0 / grow::FRAME_RATE, true, &on_fire)
        };
        // SAFETY: the main thread's run loop takes a new timer in the
        // common modes, a constant Foundation defines.
        unsafe { NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
        this.stepper.replace(Some(timer));
    }

    fn stop_stepping(&self) {
        if let Some(timer) = self.stepper.take() {
            timer.invalidate();
        }
    }
}

/// `opened` on its way back from where it stands now (from as far as it
/// had come, if it was still opening). False when it was on its way back
/// already.
fn closing_from_now(opened: &Opened) -> bool {
    let now = CACurrentMediaTime();
    let at = match opened.step.get() {
        Step::Closing { .. } => return false,
        Step::Opening { at } => {
            let reduced = motion::reduced();
            let gone = now - at;
            let way = grow::reach(opened.from.get(), opened.to.get());
            let length = grow::length(false, reduced, way);
            let open_length = grow::length(true, reduced, way);
            now - (length * (1.0 - (gone / open_length).min(1.0)))
        }
        Step::Open => now,
    };
    opened.step.set(Step::Closing { at });
    true
}

/// Where Core Animation scales `layer` about, in its superlayer's points.
fn pivot(layer: &CALayer) -> NSPoint {
    let position = layer.position();
    NSPoint::new(position.x, position.y)
}

fn identity() -> CATransform3D {
    opening::transform((1.0, 1.0), NSPoint::new(0.0, 0.0), NSPoint::new(0.0, 0.0))
}

/// Fades `layer` to `opacity` in the Reduce Motion fade, then runs `done`.
fn fade(layer: &CALayer, opacity: f64, done: Option<Box<dyn Fn()>>) {
    let animation = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
    // SAFETY: NSNumber is a valid value for a scalar key path.
    unsafe {
        animation.setFromValue(Some(&NSNumber::new_f64(f64::from(layer.opacity()))));
        animation.setToValue(Some(&NSNumber::new_f64(opacity)));
    }
    animation.setDuration(REDUCED_FADE);
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    if let Some(done) = done {
        let block = RcBlock::new(done);
        // SAFETY: the block runs once on the main thread, when the fade ends.
        unsafe { CATransaction::setCompletionBlock(Some(&block)) };
    }
    layer.setOpacity(opacity as f32);
    layer.addAnimation_forKey(&animation, Some(&NSString::from_str("fade")));
    CATransaction::commit();
}

/// Has `view` and everything in it drawn again.
fn redraw(view: &NSView) {
    view.setNeedsDisplay(true);
    for subview in view.subviews().iter() {
        redraw(&subview);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmd_n_reaches_the_chat_only_in_sight() {
        assert!(afresh_in_reach(true, false, false, false));
        // The Ask field, or no brain: no conversation shows.
        assert!(!afresh_in_reach(false, false, false, false));
        // Under a card's panel or the keys, the chat is hidden: a
        // conversation never goes unseen, nor the keyboard to its field.
        assert!(!afresh_in_reach(true, true, false, false));
        assert!(!afresh_in_reach(true, false, true, false));
        // The pocket edited: its chat is inert.
        assert!(!afresh_in_reach(true, false, false, true));
    }

    #[test]
    fn the_arrows_are_their_key_codes() {
        assert_eq!(arrow(123), Some(Direction::Left));
        assert_eq!(arrow(124), Some(Direction::Right));
        assert_eq!(arrow(125), Some(Direction::Down));
        assert_eq!(arrow(126), Some(Direction::Up));
        assert_eq!(arrow(48), None);
    }

    #[test]
    fn the_room_around_the_creature_is_what_the_screen_leaves() {
        let visible = rect(0.0, 0.0, 1000.0, 800.0);
        let body = rect(400.0, 0.0, 100.0, 120.0);
        let rooms = Rooms::of(NSPoint::new(450.0, 120.0), body, visible, 6.0);
        assert_eq!(rooms.above, 800.0 - SCREEN_MARGIN - 120.0 - 6.0);
        // Beside the body, a medium space clear of it at least.
        let side = crate::ui::design::space::M;
        assert_eq!(rooms.left, 400.0 - SCREEN_MARGIN - side);
        assert_eq!(rooms.right, 1000.0 - SCREEN_MARGIN - 500.0 - side);
        assert_eq!(rooms.wide, 1000.0 - 2.0 * SCREEN_MARGIN);
    }
}
