//! The edit mode drawn in the pocket's case, around the cards the pocket
//! shows: two clear layers of views, one under the cards (the `paper2`
//! tray, the "+" cells, the crown, the ghosts, an empty pocket's start)
//! and one over them (each tile's shield and outline, its remove badge,
//! a choice's tag, the bar, the pop open, the keys). Neither takes a
//! click itself: what it holds does, and a click on nothing goes on. The
//! pocket lays the cards out through it ([`EditFrame::lay_out`]): the
//! grid kept whole (its empty rows too), the tray and the bar around it,
//! a pop beside what it is about, the case as big as all of it. The
//! picker is no pop of the case: the pocket floats it over itself as a
//! sheet out of its "+" ([`EditFrame::picker`]).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use objc2::rc::Retained;
use objc2::{MainThreadMarker, Message};
use objc2_app_kit::{NSAccessibility, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use objc2_quartz_core::CACurrentMediaTime;

mod hands;

use super::bar::{BarCalls, BarState, BarView, BarWords};
use super::bubble::{self, BubbleCalls, BubbleView, Page};
use super::cells::{self, Target};
use super::gesture::{self, CellMap};
use super::grid_pop::GridPop;
use super::look;
use super::picker::{Pick, PickerView};
use super::spot::{BADGE, EditSpot, GRIP, OUTLINE_OUT, SpotLook, SpotRow};
use super::{EditData, EditHandlers, EditPose, EditWords, Escape, Pop};
use crate::module::pocket::session::Session;
use crate::module::pocket::{
    AskAt, At, CardId, Grid, GridMode, PocketEdit, Profile, Size, Slot, Solved, Tile, place,
};
use crate::ui::design::elevation::Elevation;
use crate::ui::design::motion;
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::{PebbleSize, Radii, Variant};
use crate::ui::design::space;
use crate::ui::design::typography::Role;
use crate::ui::design::views::{Paragraph, Pebble, Surface};
use crate::ui::pocket::chat;
use crate::ui::pocket::help::HelpView;
use crate::ui::pocket::layout::{self, Cells, Shape, Spot};
use crate::ui::pocket_editor::options::{Opt, OptionList};
use crate::ui::pocket_editor::schematic::Glyph;
use crate::ui::settings_page::text_box::TextBox;

/// Inside the tray, around the grid (room for the outlines and badges).
pub const TRAY_PAD: f64 = space::M + space::XXS;
/// The crown's strip, across.
pub const CROWN: f64 = 30.0;
/// Between the tray and the bar.
pub const BAR_GAP: f64 = space::S;
/// A gesture sent waits this long at most for the pocket drawn again.
const WAIT: f64 = 0.4;
/// The empty pocket's big "+": as tall as this.
const BIG_PLUS: f64 = 112.0;
/// The note of a click elsewhere shows this long.
const STILL: f64 = 3.5;
/// macOS's question for an access comes this soon after the card put.
const ASKING: f64 = 30.0;
/// The templates an empty pocket starts from.
const STARTS: [&str; 4] = ["2x2", "3x2", "chat_right", "chat_alone"];

/// A card the pocket shows, as the edit mode lays it out (and moves it:
/// its view).
pub struct EditCard {
    pub card: CardId,
    pub spot: Spot,
    pub height: f64,
    pub radii: Radii,
    pub view: Retained<NSView>,
}

/// The chat's tile, as the edit mode lays it out.
pub struct EditChat {
    pub spot: Spot,
    pub radii: Radii,
    pub view: Retained<NSView>,
}

/// Where the pocket's own views go, in the case: its cards in their
/// order, the chat's tile; and the case's size.
pub struct EditLaid {
    pub cards: Vec<NSRect>,
    pub chat: Option<NSRect>,
    /// The Ask field's frame, when the profile keeps it (and no chat
    /// takes its place).
    pub field: Option<NSRect>,
    pub size: NSSize,
}

/// The pocket's Ask field, as the edit mode lays it out with the cards:
/// at its place, its marks over it, never typed in.
pub struct EditField {
    pub view: Retained<NSView>,
    pub height: f64,
    pub radii: Radii,
}

/// The Ask field's marks over it: the shield that opens its bubble, the
/// badge that takes it out.
struct FieldMarks {
    shield: Retained<EditSpot>,
    badge: Retained<EditSpot>,
}

/// A tile's marks over it.
struct Marks {
    slot: usize,
    shield: Retained<EditSpot>,
    badge: Retained<EditSpot>,
    grip: Retained<EditSpot>,
    tag: Option<Retained<EditSpot>>,
}

impl Marks {
    /// Every view of it, to move or hide with its tile.
    fn views(&self) -> Vec<Retained<NSView>> {
        let mut out = vec![
            Retained::into_super(self.shield.clone()),
            Retained::into_super(self.badge.clone()),
            Retained::into_super(self.grip.clone()),
        ];
        if let Some(tag) = &self.tag {
            out.push(Retained::into_super(tag.clone()));
        }
        out
    }
}

/// The tiles drawn where a gesture would leave them, before it is sent
/// (a tile dragged over a landing, a grip over a span), and after, until
/// the core draws the pocket again.
#[derive(Clone, Debug, PartialEq)]
struct Preview {
    slots: Vec<Slot>,
    grid: Grid,
}

impl Preview {
    fn of(profile: &Profile) -> Preview {
        Preview {
            slots: profile.slots.clone(),
            grid: profile.grid,
        }
    }
}

/// A tile dragged by the pointer.
struct Drag {
    slot: usize,
    /// Its tile's id: its views, its frame last laid.
    key: CardId,
    /// Where the pointer pressed, and where it holds the tile (from its
    /// bottom left).
    start: NSPoint,
    grab: (f64, f64),
    /// Its frame as it was pressed, its span.
    home: NSRect,
    size: Size,
    lifted: bool,
    /// Where it lands now, every landing it may take (and the middle of
    /// the tile there), the one waiting its dwell.
    landing: At,
    landings: Vec<(At, (f64, f64))>,
    dwell: super::drag::Dwell,
    /// The pointer last, when, how fast across.
    pointer: NSPoint,
    last: f64,
    speed: f64,
    away: bool,
}

/// A tile's grip dragged.
struct Grip {
    slot: usize,
    key: CardId,
    start: NSPoint,
    home: NSRect,
    at: At,
    from: Size,
    /// The span asked for and shown, the grid drawn when it began.
    size: Size,
    map: CellMap,
    lifted: bool,
    blocked: bool,
}

enum Gesture {
    Drag(Drag),
    Grip(Grip),
}

impl Gesture {
    fn slot(&self) -> usize {
        match self {
            Gesture::Drag(d) => d.slot,
            Gesture::Grip(g) => g.slot,
        }
    }

    fn lifted(&self) -> bool {
        match self {
            Gesture::Drag(d) => d.lifted,
            Gesture::Grip(g) => g.lifted,
        }
    }
}

/// The pop open, as drawn (the picker by the pocket, as a sheet).
enum Open {
    Picker(Rc<PickerView>),
    Bubble(Box<BubbleView>),
    Grid(Box<GridPop>),
    Help(Box<HelpView>),
}

impl Open {
    fn view(&self) -> &NSView {
        match self {
            Open::Picker(p) => &p.sheet,
            Open::Bubble(b) => &b.shell.pebble,
            Open::Grid(g) => &g.shell.pebble,
            Open::Help(h) => &h.pebble,
        }
    }
}

/// An empty pocket's start: the big "+" and the templates.
struct Start {
    plus: Retained<EditSpot>,
    title: Retained<Paragraph>,
    about: Retained<Paragraph>,
    templates: OptionList,
}

/// What a bubble or the grid's popover shows depends on.
#[derive(Clone, PartialEq)]
struct Built {
    pocket: crate::module::pocket::Pocket,
    grid: Grid,
    room: Grid,
    brain: bool,
}

impl Built {
    fn of(data: &EditData) -> Built {
        Built {
            pocket: data.pocket.clone(),
            grid: data.solved.grid,
            room: data.room,
            brain: data.brain,
        }
    }
}

struct State {
    data: EditData,
    session: Session,
    pop: Option<Pop>,
    page: Page,
    /// When the last gesture went: the pocket is drawn again before the
    /// next one (its places are the ones it was drawn with).
    sent: Option<f64>,
    /// A click elsewhere, when: the bar says it is still being edited
    /// for [`STILL`] seconds.
    still: Option<f64>,
    /// A card was put whose helper macOS asks an access for, when: the
    /// pocket losing the keyboard to macOS's question is no click
    /// elsewhere.
    asking: Option<f64>,
    /// What the pop open was made from, to make it again only when that
    /// changed (a card's reading changing is not).
    built: Option<(Pop, Page, Built)>,
    /// The helpers that were off and that a card put turned on: off
    /// again once Undo or "Put it all back" takes their last card out.
    turned: Vec<&'static str>,
    /// A drag or a grip under way.
    gesture: Option<Gesture>,
    /// The tiles where a gesture leaves them, until the core draws them.
    preview: Option<Preview>,
    /// The tile the keys took: the arrows move it.
    taken: Option<usize>,
    /// A tile let go: it settles where it lands (its id).
    settle: Option<CardId>,
    /// The pocket whose name is being written, in the bar.
    renaming: Option<usize>,
    /// The picker was opened from the keys (its "+" had them): they go
    /// back to it as it closes.
    picker_keys: bool,
    /// Drawn for a snapshot: nothing is sent, no time passes.
    posing: bool,
}

pub struct EditFrame {
    mtm: MainThreadMarker,
    me: Weak<EditFrame>,
    handlers: EditHandlers,
    words: Rc<EditWords>,
    /// The pocket laid out again.
    relayout: Rc<dyn Fn()>,
    /// "Done": the pocket ends the edit mode ([`EditFrame::end`]).
    finish: Rc<dyn Fn()>,
    /// Under the cards, and over them.
    pub under: Retained<EditSpot>,
    pub over: Retained<EditSpot>,
    tray: Retained<Pebble>,
    bar: RefCell<Option<BarView>>,
    plus: RefCell<Vec<(Target, Retained<EditSpot>)>>,
    marks: RefCell<Vec<Marks>>,
    /// The Ask field's, made as it first shows.
    field_marks: RefCell<Option<FieldMarks>>,
    /// The Ask field's frame as laid out: for its bubble's place.
    field_at: Cell<Option<NSRect>>,
    ghosts: RefCell<Vec<(usize, Retained<EditSpot>)>>,
    start: RefCell<Option<Start>>,
    open: RefCell<Option<Open>>,
    state: RefCell<State>,
    /// What it drew last, in the case: what takes the mouse.
    drawn: RefCell<Vec<NSRect>>,
    /// The tiles' frames as laid out, by slot: for a bubble's place.
    tiles: RefCell<Vec<(usize, NSRect)>>,
    /// The "+" frames as laid out, by target: for the picker's place.
    targets: RefCell<Vec<(Target, NSRect)>>,
    shown_at: Cell<f64>,
    /// Each tile's view by its id (cards, the chat, ghosts), and its
    /// frame as last laid: what moves on springs when it moves.
    views: RefCell<Vec<(CardId, Retained<NSView>)>>,
    last: RefCell<Vec<(CardId, NSRect)>>,
    /// Where the cells of the grid are drawn.
    map: RefCell<CellMap>,
    /// Where a tile dragged lands, or a grip's span.
    hollow: Retained<EditSpot>,
    /// The box a pocket's name is written in.
    rename: RefCell<Option<Retained<TextBox>>>,
    /// Waits for the tile dragged resting over a landing its dwell.
    due: RefCell<Option<Retained<objc2_foundation::NSTimer>>>,
    /// Where the keys were put last (a view may not have them: a
    /// snapshot's window is not the key one).
    focus: Cell<Option<gesture::Focus>>,
    /// The last box a name was written in, kept until the next (what it
    /// calls may still be running as it goes).
    retired: RefCell<Option<Retained<TextBox>>>,
}

impl EditFrame {
    /// The edit mode over `case`, starting from `data`'s pocket.
    pub fn new(
        mtm: MainThreadMarker,
        case: &NSView,
        data: EditData,
        handlers: EditHandlers,
        words: Rc<EditWords>,
        relayout: Rc<dyn Fn()>,
        finish: Rc<dyn Fn()>,
    ) -> Rc<EditFrame> {
        let under = EditSpot::new(mtm, SpotLook::Container);
        let over = EditSpot::new(mtm, SpotLook::Container);
        over.setAccessibilityElement(true);
        over.setAccessibilityLabel(Some(&objc2_foundation::NSString::from_str(&words.label)));
        // Under every card, and over them all.
        case.addSubview_positioned_relativeTo(
            &under,
            objc2_app_kit::NSWindowOrderingMode::Below,
            None,
        );
        case.addSubview(&over);
        let tray = Pebble::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(10.0, 10.0)),
            PebbleSize::L,
            Variant::B,
            Token::Paper2,
            Elevation::Floating,
        );
        under.addSubview(&tray);
        let hollow = EditSpot::new(mtm, SpotLook::Hollow { outline: false });
        hollow.setHidden(true);
        under.addSubview(&hollow);
        let session = Session::begin(&data.pocket);
        let frame = Rc::new_cyclic(|me: &Weak<EditFrame>| EditFrame {
            mtm,
            me: me.clone(),
            handlers,
            words,
            relayout,
            finish,
            under,
            over,
            tray,
            bar: RefCell::new(None),
            plus: RefCell::new(Vec::new()),
            marks: RefCell::new(Vec::new()),
            field_marks: RefCell::new(None),
            field_at: Cell::new(None),
            ghosts: RefCell::new(Vec::new()),
            start: RefCell::new(None),
            open: RefCell::new(None),
            state: RefCell::new(State {
                data,
                session,
                pop: None,
                page: Page::Main,
                sent: None,
                still: None,
                asking: None,
                turned: Vec::new(),
                built: None,
                gesture: None,
                preview: None,
                taken: None,
                settle: None,
                renaming: None,
                picker_keys: false,
                posing: false,
            }),
            drawn: RefCell::new(Vec::new()),
            tiles: RefCell::new(Vec::new()),
            targets: RefCell::new(Vec::new()),
            shown_at: Cell::new(CACurrentMediaTime()),
            views: RefCell::new(Vec::new()),
            last: RefCell::new(Vec::new()),
            map: RefCell::new(CellMap::default()),
            hollow,
            rename: RefCell::new(None),
            due: RefCell::new(None),
            focus: Cell::new(None),
            retired: RefCell::new(None),
        });
        frame.make_bar();
        frame
    }

    /// The pocket as the core drew it now.
    pub fn update(&self, data: EditData) {
        {
            let mut state = self.state.borrow_mut();
            // A gesture sent that the core has not drawn yet: the pocket
            // drawn before it would undo it here for a moment.
            if let Some(at) = state.sent
                && CACurrentMediaTime() - at <= WAIT
                && data.pocket != state.data.pocket
            {
                return;
            }
            state.sent = None;
            if state.data == data {
                return;
            }
            // The core drew what the preview held: it goes (not while a
            // gesture is under way: it keeps its own).
            if state.gesture.is_none() {
                state.preview = None;
            }
            // A tile gone: its bubble closes, the keys let go of it.
            let count = data.profile().slots.len();
            if let Some(Pop::Bubble(slot)) = state.pop
                && slot >= count
                && (slot != super::FIELD || !field_kept(data.profile()))
            {
                state.pop = None;
            }
            if state.taken.is_some_and(|slot| slot >= count) {
                state.taken = None;
            }
            state.data = data;
        }
        self.refresh_bar();
    }

    /// The data it draws from.
    pub fn data(&self) -> EditData {
        self.state.borrow().data.clone()
    }

    /// Whether a gesture may be made: none waits for the pocket to be
    /// drawn again.
    fn ready(&self) -> bool {
        let sent = self.state.borrow().sent;
        sent.is_none_or(|at| CACurrentMediaTime() - at > WAIT)
    }

    /// Sends `edit`, applied here at once too; recorded for Undo unless
    /// it is one.
    fn send(&self, edit: PocketEdit) {
        self.send_with(edit, true);
    }

    /// Sends `edit`, recorded for Undo when `record` says so (a tile the
    /// keys took is recorded once, as it is taken). A gesture that places
    /// tiles on a screen smaller than the grid first brings the profile
    /// into the grid drawn (`Fit`, with it in one undo); one that grew
    /// the grid is followed by a `Fold` of what the gestures added and
    /// is empty again.
    fn send_with(&self, edit: PocketEdit, record: bool) -> bool {
        let mut off: Vec<(&'static str, crate::module::Input)> = Vec::new();
        let sent = {
            let mut state = self.state.borrow_mut();
            let index = state.data.profile;
            let before = state.data.pocket.clone();
            let mut after = before.clone();
            let places = places_tiles(&edit);
            let fit = (places && state.data.fitted.is_some()).then(|| PocketEdit::Fit {
                profile: index,
                room: state.data.room,
            });
            if let Some(fit) = &fit {
                fit.apply(&mut after);
            }
            let base = after.profiles.get(index).cloned();
            if !edit.apply(&mut after) {
                None
            } else {
                if record && !matches!(edit, PocketEdit::Restore { .. }) {
                    state.session.record(&before);
                }
                let mut edits: Vec<PocketEdit> = fit.into_iter().collect();
                edits.push(edit.clone());
                // What the gesture added to the grid, and what of it is
                // empty again.
                match &edit {
                    PocketEdit::Grid(..)
                    | PocketEdit::GridMode(..)
                    | PocketEdit::Template(..)
                    | PocketEdit::Tidy(_)
                    | PocketEdit::Activate(_)
                    | PocketEdit::AddProfile(_)
                    | PocketEdit::ResetProfile(_) => {
                        state.session.set_grown(place::Grown::default());
                    }
                    _ if places => {
                        let top = match (&edit, &base) {
                            (
                                PocketEdit::Put {
                                    card,
                                    at,
                                    grow,
                                    room,
                                    ..
                                },
                                Some(base),
                            ) => place::put(base, card, *at, *grow, *room).map_or(0, |p| p.top),
                            _ => 0,
                        };
                        let grown = match (&base, after.profiles.get(index)) {
                            (Some(base), Some(now)) => {
                                state.session.grown().with(base.grid, now.grid, top)
                            }
                            _ => state.session.grown(),
                        };
                        let fold = PocketEdit::Fold {
                            profile: index,
                            grown,
                        };
                        let left = match after.profiles.get(index) {
                            Some(profile) => place::fold(&mut profile.clone(), grown),
                            None => grown,
                        };
                        if fold.apply(&mut after) {
                            edits.push(fold);
                        }
                        state.session.set_grown(left);
                    }
                    _ => {}
                }
                // A card put whose helper is off: the core turns it on
                // (and macOS may ask for its access).
                if let PocketEdit::Put { card, .. } | PocketEdit::AddCard(_, card, _) = &edit
                    && let Some(module) = state
                        .data
                        .available
                        .iter()
                        .find(|a| a.module == card.module() && !a.on)
                        .map(|a| a.module)
                {
                    if !state.turned.contains(&module) {
                        state.turned.push(module);
                    }
                    if state.data.permissions.iter().any(|(m, _)| *m == module) {
                        state.asking = Some(CACurrentMediaTime());
                    }
                }
                // Undone: a helper turned on for a card no pocket holds
                // now goes off again.
                if matches!(edit, PocketEdit::Restore { .. }) {
                    let held = |module: &str| {
                        after
                            .profiles
                            .iter()
                            .flat_map(|p| &p.slots)
                            .any(|s| s.card.module() == module)
                    };
                    let (gone, kept): (Vec<&'static str>, Vec<&'static str>) =
                        state.turned.iter().partition(|m| !held(m));
                    state.turned = kept;
                    for module in gone {
                        if let Some((_, key)) =
                            state.data.switches.iter().find(|(m, _)| *m == module)
                        {
                            off.push((
                                module,
                                crate::module::Input {
                                    key: *key,
                                    value: crate::module::Value::Set(false),
                                },
                            ));
                        }
                    }
                }
                // The names and the pocket in use follow at once (the
                // bar's pills), until the core names them.
                let names = named(&before, &after, &state.data.names, &self.words.new_name);
                if after.active != before.active {
                    state.data.profile = after.active_index();
                }
                state.data.names = names;
                state.data.pocket = after;
                state.data.refit();
                state.sent = Some(CACurrentMediaTime());
                state.still = None;
                Some(edits)
            }
        };
        let Some(edits) = sent else {
            return false;
        };
        for edit in edits {
            (self.handlers.edit)(edit);
        }
        for (module, input) in off {
            (self.handlers.input)(module, input);
        }
        self.refresh_bar();
        (self.relayout)();
        true
    }

    /// Undo: the pocket before the last gesture.
    pub fn undo(&self) -> bool {
        if self.state.borrow().gesture.is_some() {
            return false;
        }
        let snapshot = {
            let mut state = self.state.borrow_mut();
            state.taken = None;
            state.session.undo()
        };
        match snapshot {
            Some(snapshot) => {
                self.send(PocketEdit::Restore {
                    profiles: snapshot.profiles,
                    active: snapshot.active,
                });
                true
            }
            None => false,
        }
    }

    /// "Put it all back": the pocket as it was on entry (undoable).
    fn reset(&self) {
        let snapshot = {
            let mut state = self.state.borrow_mut();
            let pocket = state.data.pocket.clone();
            state.session.reset(&pocket)
        };
        let Some(snapshot) = snapshot else {
            return;
        };
        self.send(PocketEdit::Restore {
            profiles: snapshot.profiles,
            active: snapshot.active,
        });
    }

    /// Done: the empty edges given back in a free grid; the core told.
    pub fn end(&self) {
        self.cancel_gesture();
        self.end_rename(None);
        let (free, profile) = {
            let state = self.state.borrow();
            (
                state.data.profile().mode == GridMode::Free,
                state.data.profile,
            )
        };
        if free {
            let edit = PocketEdit::Trim(profile);
            let mut after = self.state.borrow().data.pocket.clone();
            if edit.apply(&mut after) {
                (self.handlers.edit)(edit);
            }
        }
        self.close_open();
        self.under.removeFromSuperview();
        self.over.removeFromSuperview();
        (self.handlers.done)();
    }

    /// Esc: a name being written kept as it was, the keys, a pop, a
    /// tile the keys took put back, else the end (true: the edit mode
    /// ended).
    pub fn escape(&self) -> bool {
        if self.state.borrow().renaming.is_some() {
            self.end_rename(None);
            return false;
        }
        if self.state.borrow().gesture.is_some() {
            self.cancel_gesture();
            return false;
        }
        let (pop, taken) = {
            let state = self.state.borrow();
            (state.pop, state.taken)
        };
        match super::escape(pop == Some(Pop::Help), pop.is_some(), taken.is_some()) {
            Escape::Help | Escape::Pop => {
                self.set_pop(None);
                false
            }
            Escape::Taken => {
                self.put_back();
                false
            }
            Escape::End => true,
        }
    }

    /// A click elsewhere: the bar says it is still being edited, a few
    /// seconds.
    pub fn still(&self) {
        let now = CACurrentMediaTime();
        self.state.borrow_mut().still = Some(now);
        self.refresh_bar();
    }

    /// Called each tick: the note of a click elsewhere goes once read.
    pub fn tick(&self) {
        let now = CACurrentMediaTime();
        let gone = {
            let mut state = self.state.borrow_mut();
            let gone = !state.posing && state.still.is_some_and(|at| now - at > STILL);
            if gone {
                state.still = None;
            }
            gone
        };
        if gone {
            self.refresh_bar();
        }
    }

    /// Whether the pocket just lost the keyboard to macOS asking for an
    /// access a card put needs (not a click elsewhere: no nudge). Asked
    /// once: the next loss is a click elsewhere again.
    pub fn asked(&self) -> bool {
        let now = CACurrentMediaTime();
        let mut state = self.state.borrow_mut();
        let asked = state.asking.is_some_and(|at| now - at < ASKING);
        state.asking = None;
        asked
    }

    /// "Done"'s pulse, or its ring's flash with Reduce Motion.
    pub fn pulse_done(&self) {
        let bar = self.bar.borrow();
        let Some(bar) = bar.as_ref() else {
            return;
        };
        if motion::reduced() {
            if let Some(layer) = bar.flash.layer() {
                look::play_flash(&layer);
            }
        } else if let Some(layer) = bar.done.layer() {
            look::play_pulse(&layer);
        }
    }

    /// Opens `pop` (or closes what is open with `None`).
    pub fn set_pop(&self, pop: Option<Pop>) {
        let leaving = {
            let mut state = self.state.borrow_mut();
            if state.pop == pop {
                return;
            }
            let was = state.pop;
            state.pop = pop;
            state.page = Page::Main;
            was
        };
        // As the picker goes, the keyboard in it (or let go by its
        // search, Esc) goes back to the "+" it came out of when the keys
        // opened it, else nowhere: a pointer's pick shows no ring.
        let picker = matches!(leaving, Some(Pop::Picker(_)));
        let in_picker = picker && self.keys_in_picker();
        let keys_back =
            picker && self.state.borrow().picker_keys && (in_picker || !self.keys_on_a_view());
        (self.relayout)();
        if keys_back {
            self.keys_back();
        } else if in_picker && let Some(window) = self.over.window() {
            window.makeFirstResponder(None);
        }
        match self.open.borrow().as_ref() {
            Some(Open::Picker(picker)) => picker.focus(),
            // A bubble or the grid's popover takes the keys on its first
            // control: Tab goes on in it.
            Some(open @ (Open::Bubble(_) | Open::Grid(_))) => {
                if let (Some(first), Some(window)) =
                    (first_key_view(open.view()), self.over.window())
                {
                    window.makeFirstResponder(Some(&first));
                }
            }
            _ => {}
        }
    }

    pub fn pop(&self) -> Option<Pop> {
        self.state.borrow().pop
    }

    /// Snapshots: a moment drawn still.
    pub fn pose(&self, pose: EditPose) {
        match pose {
            EditPose::Bubble(slot) => self.set_pop(Some(Pop::Bubble(slot))),
            EditPose::BubblePage(slot, page) => {
                self.set_pop(Some(Pop::Bubble(slot)));
                self.state.borrow_mut().page = page;
                (self.relayout)();
            }
            EditPose::Picker(target) => self.set_pop(Some(Pop::Picker(target))),
            EditPose::Grid => self.set_pop(Some(Pop::Grid)),
            EditPose::Help => self.set_pop(Some(Pop::Help)),
            EditPose::Nudge(_) => self.still(),
            EditPose::Shiver(_) | EditPose::Calm => {}
            EditPose::Lift(_)
            | EditPose::DragTo { .. }
            | EditPose::Drop
            | EditPose::Grip { .. }
            | EditPose::Keys(..)
            | EditPose::Rename(_) => self.pose_hands(pose),
        }
        if let EditPose::Nudge(t) = pose
            && let Some(bar) = self.bar.borrow().as_ref()
        {
            if motion::reduced() {
                if let Some(layer) = bar.flash.layer() {
                    layer.setOpacity(look::flash(t) as f32);
                }
            } else if let Some(layer) = bar.done.layer() {
                let frame = bar.done.frame();
                let middle = NSPoint::new(
                    frame.origin.x + frame.size.width / 2.0,
                    frame.origin.y + frame.size.height / 2.0,
                );
                let position = layer.position();
                let scale = look::pulse(t);
                layer.setTransform(crate::ui::terrarium::opening::transform(
                    (scale, scale),
                    middle,
                    NSPoint::new(position.x, position.y),
                ));
            }
        }
    }

    /// Snapshots: the picker's search typed.
    pub fn type_search(&self, text: &str) {
        if let Some(Open::Picker(picker)) = self.open.borrow().as_ref() {
            picker.type_search(text);
        }
        (self.relayout)();
    }

    /// The marks of the tile laid at `rect` (its outline, badge, grip,
    /// tag): they shiver with it.
    pub fn marks_over(&self, rect: NSRect) -> Vec<Retained<NSView>> {
        let near = |a: NSRect| {
            (a.origin.x - rect.origin.x).abs() < 1.0
                && (a.origin.y - rect.origin.y).abs() < 1.0
                && (a.size.width - rect.size.width).abs() < 1.0
        };
        let Some(slot) = self
            .tiles
            .borrow()
            .iter()
            .find(|(_, frame)| near(*frame))
            .map(|(slot, _)| *slot)
        else {
            return Vec::new();
        };
        self.marks
            .borrow()
            .iter()
            .filter(|m| m.slot == slot)
            .flat_map(Marks::views)
            .collect()
    }

    /// The ghosts' views: they shiver with the cards.
    pub fn ghost_views(&self) -> Vec<Retained<NSView>> {
        self.ghosts
            .borrow()
            .iter()
            .map(|(_, view)| Retained::into_super(view.clone()))
            .collect()
    }

    /// Whether the pointer at `point` (in the case) is over what it draws
    /// (anywhere while a gesture is under way).
    pub fn takes_mouse_at(&self, point: NSPoint) -> bool {
        self.in_gesture() || layout::over(&self.drawn.borrow(), point)
    }

    fn words(&self) -> &EditWords {
        &self.words
    }

    fn bar_state(&self) -> BarState {
        let state = self.state.borrow();
        let data = &state.data;
        let profile = data.profile();
        let words = self.words();
        let room = data.room;
        let most = Grid::MOST;
        BarState {
            pockets: data.names.clone(),
            active: data.profile,
            grid: words.grid_is(profile.mode, profile.grid),
            holes: !profile.slots.is_empty() && place::holes(profile),
            undo: state.session.count(),
            changed: state.session.changed(&data.pocket),
            room: (room.columns < most.columns || room.rows < most.rows)
                .then(|| super::words::fill(&words.room, &[("grid", &room.label())])),
            still: state.still.map(|_| words.still.clone()),
            off: {
                let off = data.off_screen();
                (!off.is_empty()).then(|| {
                    let slots: Vec<Slot> = off
                        .iter()
                        .filter_map(|i| profile.slots.get(*i).cloned())
                        .collect();
                    super::words::fill(
                        &words.off_screen,
                        &[
                            ("n", &off.len().to_string()),
                            ("names", &data.names_of(&slots, words)),
                        ],
                    )
                })
            },
        }
    }

    fn make_bar(&self) {
        let words = self.words();
        let bar_words = BarWords {
            pockets: words.pockets.clone(),
            new_pocket: words.new_pocket.clone(),
            done: words.done.clone(),
            grid: words.grid.clone(),
            tidy: words.tidy.clone(),
            tidy_about: words.tidy_about.clone(),
            undo: words.undo.clone(),
            reset: words.reset.clone(),
            keys: words.keys.clone(),
        };
        let me = self.me.clone();
        let call = |f: fn(&EditFrame)| -> Rc<dyn Fn()> {
            let me = me.clone();
            Rc::new(move || {
                if let Some(frame) = me.upgrade() {
                    f(&frame);
                }
            })
        };
        let calls = BarCalls {
            done: Rc::clone(&self.finish),
            grid: call(|f| {
                let open = f.pop() == Some(Pop::Grid);
                f.set_pop((!open).then_some(Pop::Grid));
            }),
            tidy: call(|f| {
                let p = f.state.borrow().data.profile;
                f.send(PocketEdit::Tidy(p));
            }),
            undo: call(|f| {
                f.undo();
            }),
            reset: call(EditFrame::reset),
            keys: call(|f| {
                let open = f.pop() == Some(Pop::Help);
                f.set_pop((!open).then_some(Pop::Help));
            }),
            pill: {
                let me = me.clone();
                Rc::new(move |index| {
                    if let Some(frame) = me.upgrade() {
                        frame.pill_pressed(index);
                    }
                })
            },
            rename: {
                let me = me.clone();
                Rc::new(move |index| {
                    if let Some(frame) = me.upgrade() {
                        frame.start_rename(index);
                    }
                })
            },
            new_pocket: call(EditFrame::new_pocket),
        };
        let bar = BarView::new(self.mtm, bar_words, self.bar_state(), calls);
        self.over.addSubview(&bar.pebble);
        if let Some(old) = self.bar.replace(Some(bar)) {
            old.pebble.removeFromSuperview();
        }
    }

    fn refresh_bar(&self) {
        let renaming = self.state.borrow().renaming;
        let state = self.bar_state();
        let same = self
            .bar
            .borrow()
            .as_ref()
            .is_some_and(|bar| bar.same_pockets(&state));
        if same {
            if let Some(bar) = self.bar.borrow_mut().as_mut() {
                bar.set(state);
            }
        } else {
            self.make_bar();
            // The box of a name being written goes with the bar it was in.
            if renaming.is_some() {
                self.end_rename(None);
            }
        }
    }

    /// A "+" pressed: the picker on it (or, in the row or column the
    /// crown shows, on that cell of it).
    fn plus_pressed(&self, target: Target) {
        if !self.ready() {
            return;
        }
        let pop = self.pop();
        if pop == Some(Pop::Picker(target)) {
            self.set_pop(None);
            return;
        }
        // Opened from the keys: its "+" has them.
        let from_keys = {
            let responder = self.over.window().and_then(|w| w.firstResponder());
            self.plus.borrow().iter().any(|(t, view)| {
                *t == target
                    && responder.as_ref().is_some_and(|r| {
                        std::ptr::eq(
                            Retained::as_ptr(r).cast::<u8>(),
                            Retained::as_ptr(view).cast::<u8>(),
                        )
                    })
            })
        };
        self.state.borrow_mut().picker_keys = from_keys;
        self.set_pop(Some(Pop::Picker(target)));
    }

    /// A tile pressed: its bubble, or closed when it shows.
    fn tile_pressed(&self, slot: usize) {
        if !self.ready() {
            return;
        }
        let open = self.pop() == Some(Pop::Bubble(slot));
        self.set_pop((!open).then_some(Pop::Bubble(slot)));
    }

    fn remove_pressed(&self, slot: usize) {
        if !self.ready() {
            return;
        }
        let profile = self.state.borrow().data.profile;
        self.set_pop(None);
        self.send(PocketEdit::RemoveCard { profile, slot });
    }

    /// What the picker picked, put at its target.
    fn picked(&self, pick: Pick) {
        let Some(Pop::Picker(target)) = self.pop() else {
            return;
        };
        // Its sheet closes into the card put: the keyboard leaves it.
        if self.keys_in_picker()
            && let Some(window) = self.over.window()
        {
            window.makeFirstResponder(None);
        }
        let (profile, grid, room, talks) = {
            let state = self.state.borrow();
            let data = &state.data;
            let shown = data.profile();
            let talks = shown.chat().is_some() || shown.ask_field;
            (data.profile, shown.grid, data.room, talks)
        };
        self.state.borrow_mut().pop = None;
        if pick == Pick::Chat && !talks {
            // No conversation shown: it comes back as the line.
            self.send(PocketEdit::AskField(profile, true));
        } else {
            self.send(PocketEdit::Put {
                profile,
                card: pick.card(),
                at: target.at(grid),
                grow: target.grow(),
                room,
            });
        }
        (self.relayout)();
    }

    /// The profile as it is drawn now: the preview's tiles while a
    /// gesture shows where it would leave them, else as the core drew
    /// them (the solver's places in the grid of the moment).
    fn shown(&self, data: &EditData) -> (Profile, Solved) {
        let preview = self.state.borrow().preview.clone();
        let mut profile = data.profile().clone();
        let mut solved = data.solved.clone();
        if let Some(preview) = preview {
            profile.slots = preview.slots;
            profile.grid = preview.grid;
            solved.grid = preview.grid;
            solved.empty = place::free_cells(&profile.slots, profile.grid);
            for ghost in solved.ghosts.iter_mut() {
                if let Some(slot) = profile.slots.get(ghost.source.slot())
                    && let Some(at) = slot.at
                {
                    ghost.column = at.column;
                    ghost.row = at.row;
                    ghost.size = slot.size;
                }
            }
        }
        (profile, solved)
    }

    /// The tiles of the grid, the "+" and the crown, the tray, the bar
    /// and the pop open laid out around `cards` (the pocket's, in order)
    /// and the chat's tile; the frames for the pocket's views and the
    /// case's size. A tile that moved goes there on a spring.
    pub fn lay_out(
        &self,
        cards: &[EditCard],
        chat: Option<EditChat>,
        field: Option<EditField>,
        cells: Cells,
        least: f64,
        compact: bool,
    ) -> EditLaid {
        let data = self.state.borrow().data.clone();
        let pop = self.pop();
        let (profile, solved) = self.shown(&data);
        let previewed = self.state.borrow().preview.is_some();
        let solved = &solved;
        let chrome = cells::chrome(&profile, solved, data.room);
        let pending = match pop {
            Some(Pop::Picker(target @ (Target::Top(_) | Target::Right(_)))) => Some(target),
            _ => None,
        };
        let (grid, shift, fresh) = cells::previewed(solved.grid, pending);
        let shifted = |spot: Spot| Spot {
            row: spot.row + usize::from(shift),
            ..spot
        };
        let at_spot = |at: At, size: Size| Spot {
            column: usize::from(at.column),
            row: usize::from(at.row),
            wide: usize::from(size.columns),
            tall: usize::from(size.rows),
        };
        // A tile's slot from the card it shows.
        let slot_of_card = |card: &CardId| {
            solved
                .placed
                .iter()
                .find(|p| p.card == *card)
                .map(|p| p.source.slot())
        };
        // Where a tile at `slot` goes: the preview's place, else `spot`.
        let spot_of = |slot: Option<usize>, spot: Spot| {
            if !previewed {
                return spot;
            }
            slot.and_then(|slot| profile.slots.get(slot))
                .and_then(|s| s.at.map(|at| at_spot(at, s.size)))
                .unwrap_or(spot)
        };
        let chat_slot = profile.chat();
        // Everything in the grid, as spots: the cards, the chat, the
        // ghosts, the "+"; and each tile's slot.
        let mut spots: Vec<Spot> = Vec::new();
        let mut heights: Vec<f64> = Vec::new();
        let mut slots_at: Vec<Option<usize>> = Vec::new();
        for card in cards {
            let slot = slot_of_card(&card.card);
            spots.push(shifted(spot_of(slot, card.spot)));
            heights.push(card.height);
            slots_at.push(slot);
        }
        let chat_index = chat.as_ref().map(|c| {
            let spot = spot_of(chat_slot, c.spot);
            spots.push(shifted(spot));
            heights.push(chat::least_tile(compact, spot.tall));
            slots_at.push(chat_slot);
            spots.len() - 1
        });
        // The chat without the brain: a ghost at its place.
        let chat_ghost = (chat.is_none() && !data.brain)
            .then_some(())
            .and(solved.chat)
            .and_then(|(at, size)| chat_slot.map(|slot| (slot, at, size)));
        let mut ghosts: Vec<(usize, usize, SpotRow)> = Vec::new();
        if let Some((slot, at, size)) = chat_ghost {
            let spot = spot_of(Some(slot), at_spot(at, size));
            spots.push(shifted(spot));
            heights.push(chat::least_tile(compact, spot.tall));
            slots_at.push(Some(slot));
            ghosts.push((
                spots.len() - 1,
                slot,
                SpotRow {
                    title: self.words.chat_ghost.clone(),
                    note: self.words.chat_brain.clone(),
                    ..SpotRow::default()
                },
            ));
        }
        for ghost in &solved.ghosts {
            spots.push(shifted(at_spot(ghost.at(), ghost.size)));
            heights.push(least);
            let slot = ghost.source.slot();
            slots_at.push(Some(slot));
            let choice = ghost.card.tile() == Tile::Choice;
            ghosts.push((
                spots.len() - 1,
                slot,
                SpotRow {
                    title: data.title_of(&ghost.card, &self.words),
                    // Its helper off, or on with nothing to show yet.
                    note: if choice {
                        self.words.ghost_choice.clone()
                    } else if data.is_on(ghost.card.module()) {
                        self.words.ghost_nothing.clone()
                    } else {
                        self.words.ghost_off.clone()
                    },
                    ..SpotRow::default()
                },
            ));
        }
        let tiles_end = spots.len();
        let mut targets: Vec<(usize, Target)> = Vec::new();
        if !chrome.empty {
            for at in &chrome.plus {
                let spot = shifted(Spot::cell(usize::from(at.column), usize::from(at.row)));
                spots.push(spot);
                heights.push(least);
                let shown = At::new(at.column, at.row + shift);
                targets.push((
                    spots.len() - 1,
                    cells::target_at(shown, solved.grid, pending),
                ));
            }
            for at in &fresh {
                spots.push(Spot::cell(usize::from(at.column), usize::from(at.row)));
                heights.push(least);
                targets.push((spots.len() - 1, cells::target_at(*at, solved.grid, pending)));
            }
        }
        let shape = Shape {
            columns: usize::from(grid.columns),
            rows: usize::from(grid.rows),
            keep_empty: true,
            least,
        };
        let arranged = if chrome.empty {
            None
        } else {
            Some(layout::arrange_grid(&spots, &heights, None, cells, shape))
        };
        let gap = cells.gap;
        // The grid, or an empty pocket's start.
        let grid_size = match &arranged {
            Some(arranged) => arranged.size,
            None => self.lay_start(cells, &data),
        };
        let crown_top = chrome.top && pending.is_none();
        let crown_right = chrome.right && pending.is_none();
        let group_w = grid_size.width + if crown_right { gap + CROWN } else { 0.0 };
        let group_h = grid_size.height + if crown_top { gap + CROWN } else { 0.0 };
        // The Ask field with the cards, in the tray: under them (the cards
        // over it) or over them, as wide as the cards.
        let field = field.filter(|_| field_kept(&profile));
        let field_w = grid_size.width.max(layout::COLUMN);
        let band = field.as_ref().map_or(0.0, |f| f.height + gap);
        let under_field = field.is_some() && profile.ask_at == AskAt::Bottom;
        let tray_w = group_w.max(field_w) + 2.0 * TRAY_PAD;
        let tray_h = group_h + band + 2.0 * TRAY_PAD;
        // The bar, as wide as the tray at least.
        let bar_least = self.bar.borrow().as_ref().map_or(0.0, BarView::least);
        let width = tray_w
            .max(bar_least)
            .max(cells.wide() + 2.0 * TRAY_PAD)
            .ceil();
        let bar_h = self.bar.borrow().as_ref().map_or(0.0, |bar| bar.fit(width));
        let origin = NSPoint::new(
            ((width - group_w) / 2.0).round(),
            TRAY_PAD + if under_field { band } else { 0.0 },
        );
        let field_frame = field.as_ref().map(|f| {
            let y = if under_field {
                TRAY_PAD
            } else {
                TRAY_PAD + group_h + gap
            };
            NSRect::new(NSPoint::new(origin.x, y), NSSize::new(field_w, f.height))
        });
        self.field_at.set(field_frame);
        self.lay_field(field_frame, field.as_ref().map(|f| f.radii), pop, &data);
        if chrome.empty
            && let Some(start) = self.start.borrow().as_ref()
        {
            for view in [
                &*start.plus as &NSView,
                &start.title,
                &start.about,
                &start.templates.view,
            ] {
                let at = view.frame().origin;
                view.setFrameOrigin(NSPoint::new(at.x + origin.x, at.y + origin.y));
            }
        }
        if !chrome.empty
            && let Some(start) = self.start.take()
        {
            for view in [
                &*start.plus as &NSView,
                &start.title,
                &start.about,
                &start.templates.view,
            ] {
                view.removeFromSuperview();
            }
        }
        let moved = |frame: NSRect| {
            NSRect::new(
                NSPoint::new(frame.origin.x + origin.x, frame.origin.y + origin.y),
                frame.size,
            )
        };
        self.tray.setFrame(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(width, tray_h),
        ));
        let bar_y = tray_h + BAR_GAP;
        if let Some(bar) = self.bar.borrow().as_ref() {
            bar.pebble.setFrameOrigin(NSPoint::new(0.0, bar_y));
        }
        self.place_rename();
        let mut drawn = vec![
            self.tray.frame(),
            NSRect::new(NSPoint::new(0.0, bar_y), NSSize::new(width, bar_h)),
        ];
        // Where each cell is drawn, for a gesture: the grid again with a
        // probe in each cell (as short as the shortest card, so no row
        // grows for it).
        if let Some(arranged) = &arranged {
            let mut probes = spots.clone();
            let mut probe_heights = heights.clone();
            for row in 0..grid.rows {
                for column in 0..grid.columns {
                    probes.push(Spot::cell(usize::from(column), usize::from(row)));
                    probe_heights.push(least);
                }
            }
            let probed = layout::arrange_grid(&probes, &probe_heights, None, cells, shape);
            let rects: Vec<NSRect> = probed.cards[spots.len()..]
                .iter()
                .map(|f| moved(*f))
                .collect();
            debug_assert_eq!(probed.size, arranged.size);
            // Only the grid drawn with no row pending is a gesture's.
            if pending.is_none() {
                self.map.replace(CellMap { grid, rects, gap });
            }
        }
        // The pocket's own views.
        let mut frames: Vec<NSRect> = arranged
            .as_ref()
            .map(|a| a.cards.iter().map(|f| moved(*f)).collect())
            .unwrap_or_default();
        // The tile a gesture holds: where it lands is the hollow; it is
        // drawn where the pointer holds it (dragged), or as big as it was
        // in the span asked for (its grip dragged).
        let laid = frames.clone();
        let held = self.held_frame(&slots_at, &mut frames);
        let card_frames: Vec<NSRect> = frames.iter().take(cards.len()).copied().collect();
        let chat_frame = chat_index.and_then(|i| frames.get(i).copied());
        // Each tile's slot and frame, for its marks.
        let mut tiles: Vec<(usize, NSRect, Radii)> = cards
            .iter()
            .zip(&card_frames)
            .zip(&slots_at)
            .filter_map(|((c, f), slot)| slot.map(|slot| (slot, *f, c.radii)))
            .collect();
        if let (Some(frame), Some(slot), Some(c)) = (chat_frame, chat_slot, chat.as_ref()) {
            tiles.push((slot, frame, c.radii));
        }
        // The ghosts.
        self.lay_ghosts(&ghosts, &frames);
        // The "+" cells and the crown.
        let mut plus: Vec<(Target, NSRect, bool)> = targets
            .iter()
            .filter_map(|(i, target)| frames.get(*i).map(|f| (*target, *f, false)))
            .collect();
        if crown_top {
            for column in 0..grid.columns {
                let x = origin.x + f64::from(column) * (cells.column + gap);
                plus.push((
                    Target::Top(column),
                    NSRect::new(
                        NSPoint::new(x, origin.y + grid_size.height + gap),
                        NSSize::new(cells.column, CROWN),
                    ),
                    true,
                ));
            }
        }
        if crown_right {
            // Each row's band, from the "+" and tiles laid out in it.
            let rows = row_bands(&spots, &laid, usize::from(grid.rows));
            for (row, band) in rows.iter().enumerate() {
                if let Some((y, h)) = band {
                    plus.push((
                        Target::Right(row as u8),
                        NSRect::new(
                            NSPoint::new(origin.x + grid_size.width + gap, *y),
                            NSSize::new(CROWN, *h),
                        ),
                        true,
                    ));
                }
            }
        }
        self.lay_plus(&plus, pop);
        let ghost_tiles: Vec<(usize, NSRect)> = ghosts
            .iter()
            .filter_map(|(i, slot, _)| frames.get(*i).map(|f| (*slot, *f)))
            .collect();
        self.lay_marks(&tiles, &ghost_tiles, pop, &data);
        let mut all_tiles: Vec<(usize, NSRect)> = tiles
            .iter()
            .map(|(slot, frame, _)| (*slot, *frame))
            .collect();
        all_tiles.extend(ghost_tiles.iter().copied());
        self.tiles.replace(all_tiles.clone());
        self.targets
            .replace(plus.iter().map(|(t, f, _)| (*t, *f)).collect());
        // Each tile's view by its id, and what moved goes on springs.
        let mut views: Vec<(usize, CardId, Retained<NSView>, NSRect)> = Vec::new();
        let key_of = |slot: usize| profile.slots.get(slot).map(|s| s.card.clone());
        for ((card, slot), frame) in cards.iter().zip(&slots_at).zip(&card_frames) {
            if let Some(slot) = *slot
                && let Some(key) = key_of(slot)
            {
                views.push((slot, key, card.view.clone(), *frame));
            }
        }
        if let (Some(c), Some(frame), Some(slot)) = (chat.as_ref(), chat_frame, chat_slot)
            && let Some(key) = key_of(slot)
        {
            views.push((slot, key, c.view.clone(), frame));
        }
        for ((_, view), (slot, frame)) in self.ghosts.borrow().iter().zip(&ghost_tiles) {
            if let Some(key) = key_of(*slot) {
                views.push((*slot, key, Retained::into_super(view.clone()), *frame));
            }
        }
        debug_assert!(tiles_end <= spots.len());
        self.spring_moves(&views, held);
        // The pop, beside what it is about.
        let mut height = bar_y + bar_h;
        if let Some(frame) = self.lay_pop(&data, width, height) {
            height = height.max(frame.origin.y + frame.size.height);
            drawn.push(frame);
        }
        let size = NSSize::new(width, height.ceil());
        let whole = NSRect::new(NSPoint::new(0.0, 0.0), size);
        self.under.setFrame(whole);
        self.over.setFrame(whole);
        // A tile dragged takes the mouse wherever it is carried.
        if let Some(frame) = self.lifted_frame() {
            drawn.push(frame);
        }
        self.drawn.replace(drawn);
        EditLaid {
            cards: card_frames,
            chat: chat_frame,
            field: field_frame,
            size,
        }
    }

    /// An empty pocket's start laid out (made the first time); its size.
    fn lay_start(&self, cells: Cells, data: &EditData) -> NSSize {
        if self.start.borrow().is_none() {
            let mtm = self.mtm;
            let plus = EditSpot::new(
                mtm,
                SpotLook::Plus {
                    small: false,
                    big: true,
                },
            );
            let me = self.me.clone();
            plus.set_action(move || {
                if let Some(frame) = me.upgrade() {
                    frame.plus_pressed(Target::Cell(At::new(0, 0)));
                }
            });
            plus.set_label(&super::words::fill(
                &self.words.add_to,
                &[("place", &self.words.place_of(At::new(0, 0)))],
            ));
            let title = Paragraph::new(
                mtm,
                &self.words.empty,
                Role::BodyStrong.style(),
                Token::Ink,
                true,
            );
            let about = Paragraph::new(
                mtm,
                &self.words.empty_about,
                Role::Small.style(),
                Token::Ink2,
                true,
            );
            let templates = OptionList::new(mtm, &self.words.templates, Surface::Paper2);
            for view in [&*plus as &NSView, &title, &about, &templates.view] {
                self.under.addSubview(view);
            }
            self.start.replace(Some(Start {
                plus,
                title,
                about,
                templates,
            }));
        }
        let mut start = self.start.borrow_mut();
        let Some(start) = start.as_mut() else {
            return NSSize::new(0.0, 0.0);
        };
        let opts: Vec<Opt> = STARTS
            .iter()
            .filter_map(|id| crate::module::pocket::template::Template::of(id))
            .map(|t| {
                let needs = t.chat.is_some() && !data.brain;
                Opt::new(self.words.template_name(t.id, t.grid))
                    .note(needs.then(|| self.words.chat_brain.clone()))
                    .glyph(Glyph::Grid {
                        columns: t.grid.columns,
                        rows: t.grid.rows,
                        chat: t
                            .chat
                            .map(|(at, size)| (at.column, at.row, size.columns, size.rows)),
                    })
                    .enabled(!needs && t.grid.columns <= data.room.columns)
            })
            .collect();
        start.templates.set_options(opts);
        let profile = data.profile;
        let me = self.me.clone();
        start.templates.set_action(move |index| {
            if let Some(id) = STARTS.get(index)
                && let Some(frame) = me.upgrade()
            {
                frame.send(PocketEdit::Template(profile, id));
            }
        });
        let width = cells.wide();
        let gap = cells.gap;
        // Top down, then turned y-up.
        let list_h = start.templates.fit(width);
        let about_h = start.about.fit(width);
        let title_h = start.title.fit(width);
        let height = BIG_PLUS + gap + title_h + 2.0 + about_h + gap + list_h;
        // Laid out from its top, where the grid would be.
        let left = 0.0;
        let mut top = height;
        let place = |view: &NSView, h: f64, top: &mut f64| {
            *top -= h;
            view.setFrameOrigin(NSPoint::new(left, *top));
        };
        start.plus.setFrame(NSRect::new(
            NSPoint::new(left, top - BIG_PLUS),
            NSSize::new(width, BIG_PLUS),
        ));
        top -= BIG_PLUS + gap;
        place(&start.title, title_h, &mut top);
        top -= 2.0;
        place(&start.about, about_h, &mut top);
        top -= gap;
        place(&start.templates.view, list_h, &mut top);
        NSSize::new(width, height)
    }

    fn lay_ghosts(&self, ghosts: &[(usize, usize, SpotRow)], frames: &[NSRect]) {
        let mut views = self.ghosts.borrow_mut();
        while views.len() > ghosts.len() {
            if let Some((_, view)) = views.pop() {
                view.removeFromSuperview();
            }
        }
        while views.len() < ghosts.len() {
            let view = EditSpot::new(self.mtm, SpotLook::Ghost);
            self.under.addSubview(&view);
            views.push((0, view));
        }
        for ((index, slot, row), (kept, view)) in ghosts.iter().zip(views.iter_mut()) {
            *kept = *slot;
            if let Some(frame) = frames.get(*index) {
                view.setFrame(*frame);
            }
            view.set_label(&format!("{}, {}", row.title, row.note));
            view.set_row(row.clone());
            let me = self.me.clone();
            let slot = *slot;
            view.set_action(move || {
                if let Some(frame) = me.upgrade() {
                    frame.tile_pressed(slot);
                }
            });
            view.set_drag(self.drag_call(slot, false));
            let open = self.state.borrow().pop == Some(Pop::Bubble(slot));
            view.set_marked(open);
        }
    }

    fn lay_plus(&self, plus: &[(Target, NSRect, bool)], pop: Option<Pop>) {
        let mut views = self.plus.borrow_mut();
        while views.len() > plus.len() {
            if let Some((_, view)) = views.pop() {
                view.removeFromSuperview();
            }
        }
        while views.len() < plus.len() {
            let view = EditSpot::new(
                self.mtm,
                SpotLook::Plus {
                    small: false,
                    big: false,
                },
            );
            self.under.addSubview(&view);
            views.push((Target::Cell(At::new(0, 0)), view));
        }
        let words = &self.words;
        for ((target, frame, crown), (kept, view)) in plus.iter().zip(views.iter_mut()) {
            *kept = *target;
            view.set_look(SpotLook::Plus {
                small: *crown,
                big: false,
            });
            view.setFrame(*frame);
            view.set_marked(pop == Some(Pop::Picker(*target)));
            let label = match target {
                Target::Cell(at) => {
                    super::words::fill(&words.add_to, &[("place", &words.place_of(*at))])
                }
                Target::Top(column) => super::words::fill(
                    &words.add_row,
                    &[("n", &(u32::from(*column) + 1).to_string())],
                ),
                Target::Right(row) => super::words::fill(
                    &words.add_column,
                    &[("n", &(u32::from(*row) + 1).to_string())],
                ),
            };
            view.set_label(&label);
            let me = self.me.clone();
            let target = *target;
            view.set_action(move || {
                if let Some(frame) = me.upgrade() {
                    frame.plus_pressed(target);
                }
            });
        }
    }

    /// The Ask field's marks at `frame` (none: put away): its shield,
    /// which opens its bubble and draws its outline, and the badge that
    /// takes it out.
    fn lay_field(
        &self,
        frame: Option<NSRect>,
        radii: Option<Radii>,
        pop: Option<Pop>,
        data: &EditData,
    ) {
        let Some(frame) = frame else {
            if let Some(marks) = self.field_marks.borrow().as_ref() {
                marks.shield.setHidden(true);
                marks.badge.setHidden(true);
            }
            return;
        };
        if self.field_marks.borrow().is_none() {
            let shield = EditSpot::new(self.mtm, SpotLook::Tile);
            let badge = EditSpot::new(self.mtm, SpotLook::Badge);
            self.over.addSubview(&shield);
            self.over.addSubview(&badge);
            let me = self.me.clone();
            shield.set_action(move || {
                if let Some(frame) = me.upgrade() {
                    frame.tile_pressed(super::FIELD);
                }
            });
            let me = self.me.clone();
            badge.set_action(move || {
                if let Some(frame) = me.upgrade()
                    && frame.ready()
                {
                    let profile = frame.state.borrow().data.profile;
                    frame.set_pop(None);
                    frame.send(PocketEdit::AskField(profile, false));
                }
            });
            self.field_marks.replace(Some(FieldMarks { shield, badge }));
        }
        let marks = self.field_marks.borrow();
        let Some(marks) = marks.as_ref() else {
            return;
        };
        let words = &self.words;
        let out = OUTLINE_OUT + 1.0;
        marks.shield.setHidden(false);
        marks.shield.setFrame(NSRect::new(
            NSPoint::new(frame.origin.x - out, frame.origin.y - out),
            NSSize::new(frame.size.width + 2.0 * out, frame.size.height + 2.0 * out),
        ));
        if let Some(radii) = radii {
            marks.shield.set_radii(radii);
        }
        marks
            .shield
            .set_marked(pop == Some(Pop::Bubble(super::FIELD)));
        let label = if data.brain {
            words.field.clone()
        } else {
            format!("{}, {}", words.field, words.field_brain)
        };
        marks.shield.set_label(&label);
        let top = frame.origin.y + frame.size.height;
        marks.badge.setHidden(false);
        marks.badge.setFrame(NSRect::new(
            NSPoint::new(frame.origin.x - 9.0, top - BADGE + 9.0),
            NSSize::new(BADGE, BADGE),
        ));
        marks.badge.set_label(&super::words::fill(
            &words.remove_card,
            &[("card", &words.field)],
        ));
    }

    fn lay_marks(
        &self,
        tiles: &[(usize, NSRect, Radii)],
        ghosts: &[(usize, NSRect)],
        pop: Option<Pop>,
        data: &EditData,
    ) {
        let words = &self.words;
        let mut all: Vec<(usize, NSRect, Option<Radii>)> =
            tiles.iter().map(|(s, f, r)| (*s, *f, Some(*r))).collect();
        all.extend(ghosts.iter().map(|(s, f)| (*s, *f, None)));
        let mut marks = self.marks.borrow_mut();
        while marks.len() > all.len() {
            if let Some(mark) = marks.pop() {
                for view in mark.views() {
                    view.removeFromSuperview();
                }
            }
        }
        let mut fresh = false;
        while marks.len() < all.len() {
            fresh = true;
            let shield = EditSpot::new(self.mtm, SpotLook::Tile);
            let badge = EditSpot::new(self.mtm, SpotLook::Badge);
            let grip = EditSpot::new(self.mtm, SpotLook::Grip);
            self.over.addSubview(&shield);
            self.over.addSubview(&badge);
            self.over.addSubview(&grip);
            marks.push(Marks {
                slot: 0,
                shield,
                badge,
                grip,
                tag: None,
            });
        }
        let grid = data.solved.grid;
        let (held, taken) = {
            let state = self.state.borrow();
            (
                state
                    .gesture
                    .as_ref()
                    .filter(|g| g.lifted())
                    .map(Gesture::slot),
                state.taken,
            )
        };
        for ((slot, frame, radii), mark) in all.iter().zip(marks.iter_mut()) {
            mark.slot = *slot;
            // The tile a gesture holds shows none of its marks but the
            // shield (which keeps the pointer), clear.
            let hidden = held == Some(*slot);
            for view in mark.views() {
                view.setAlphaValue(if hidden { 0.0 } else { 1.0 });
            }
            let tile = data.slot(*slot);
            let name = tile
                .map(|t| data.title_of(&t.card, words))
                .unwrap_or_default();
            let place = tile
                .and_then(|t| t.at)
                .map(|at| words.place_of(at))
                .unwrap_or_default();
            let size = tile
                .map(|t| words.size_name(t.size, grid))
                .unwrap_or_default();
            // The shield: over a tile with its card (a ghost takes its
            // own clicks), drawing its outline 4 points out.
            let ghost = radii.is_none();
            mark.shield.setHidden(ghost);
            if let Some(radii) = radii {
                let out = OUTLINE_OUT + 1.0;
                mark.shield.setFrame(NSRect::new(
                    NSPoint::new(frame.origin.x - out, frame.origin.y - out),
                    NSSize::new(frame.size.width + 2.0 * out, frame.size.height + 2.0 * out),
                ));
                mark.shield.set_radii(*radii);
            }
            mark.shield
                .set_marked(pop == Some(Pop::Bubble(*slot)) || taken == Some(*slot));
            mark.shield.set_label(&format!("{name}, {place}, {size}"));
            let me = self.me.clone();
            let s = *slot;
            mark.shield.set_action(move || {
                if let Some(frame) = me.upgrade() {
                    frame.tile_pressed(s);
                }
            });
            mark.shield.set_drag(self.drag_call(s, false));
            // The grip, on its bottom right corner (a ghost has none).
            mark.grip.setHidden(ghost);
            mark.grip.setFrame(NSRect::new(
                NSPoint::new(
                    frame.origin.x + frame.size.width - GRIP + 7.0,
                    frame.origin.y - 7.0,
                ),
                NSSize::new(GRIP, GRIP),
            ));
            mark.grip.set_label(&super::words::fill(
                &words.resize_card,
                &[("card", &name), ("size", &size)],
            ));
            mark.grip.set_drag(self.drag_call(s, true));
            // The remove badge, on the tile's top left corner.
            let top = frame.origin.y + frame.size.height;
            mark.badge.setFrame(NSRect::new(
                NSPoint::new(frame.origin.x - 9.0, top - BADGE + 9.0),
                NSSize::new(BADGE, BADGE),
            ));
            mark.badge
                .set_label(&super::words::fill(&words.remove_card, &[("card", &name)]));
            let me = self.me.clone();
            mark.badge.set_action(move || {
                if let Some(frame) = me.upgrade() {
                    frame.remove_pressed(s);
                }
            });
            // A choice's sign, on its top right corner as the badge is on
            // its left (a ghost says it already: none).
            let tag = tile
                .filter(|t| t.tile() == Tile::Choice && !ghost)
                .map(|t| {
                    if t.urgent {
                        words.tag_urgent.clone()
                    } else {
                        words.choice.clone()
                    }
                });
            match tag {
                Some(text) => {
                    let view = mark.tag.get_or_insert_with(|| {
                        fresh = true;
                        let view = EditSpot::new(self.mtm, SpotLook::Sign);
                        self.over.addSubview(&view);
                        view
                    });
                    view.set_label(&text);
                    view.setToolTip(Some(&objc2_foundation::NSString::from_str(&text)));
                    view.setFrame(NSRect::new(
                        NSPoint::new(
                            frame.origin.x + frame.size.width - BADGE + 9.0,
                            top - BADGE + 9.0,
                        ),
                        NSSize::new(BADGE, BADGE),
                    ));
                    let me = self.me.clone();
                    view.set_action(move || {
                        if let Some(frame) = me.upgrade() {
                            frame.tile_pressed(s);
                        }
                    });
                }
                None => {
                    if let Some(view) = mark.tag.take() {
                        view.removeFromSuperview();
                    }
                }
            }
        }
        // The badges over every shield, the bar over them all.
        if !fresh {
            return;
        }
        for mark in marks.iter() {
            mark.badge.removeFromSuperview();
            self.over.addSubview(&mark.badge);
            mark.grip.removeFromSuperview();
            self.over.addSubview(&mark.grip);
            if let Some(tag) = &mark.tag {
                tag.removeFromSuperview();
                self.over.addSubview(tag);
            }
        }
        if let Some(bar) = self.bar.borrow().as_ref() {
            bar.pebble.removeFromSuperview();
            self.over.addSubview(&bar.pebble);
        }
    }

    /// The pop open made (again when what it shows changed) and laid out
    /// in a case `width` wide whose chrome ends at `top`; its frame.
    fn lay_pop(&self, data: &EditData, width: f64, top: f64) -> Option<NSRect> {
        let (pop, page) = {
            let state = self.state.borrow();
            (state.pop, state.page)
        };
        let Some(pop) = pop else {
            self.close_open();
            return None;
        };
        let stale = {
            let state = self.state.borrow();
            match &state.built {
                Some((built, built_page, built_data)) => {
                    *built != pop
                        || *built_page != page
                        || (!matches!(pop, Pop::Picker(_)) && *built_data != Built::of(data))
                }
                None => true,
            }
        };
        if stale {
            self.close_open();
            let open = self.make_pop(pop, page, data);
            // The picker floats over the pocket, which shows it.
            if !matches!(open, Open::Picker(_)) {
                self.over.addSubview(open.view());
            }
            self.open.replace(Some(open));
            self.state.borrow_mut().built = Some((pop, page, Built::of(data)));
        } else if let Some(Open::Picker(picker)) = self.open.borrow().as_ref() {
            picker.update(data);
        }
        if matches!(pop, Pop::Picker(_)) {
            return None;
        }
        let pop_width = super::pop::WIDTH.min(width - 2.0 * space::S);
        let open = self.open.borrow();
        let open = open.as_ref()?;
        // Within the case as it is without the pop: it never grows for
        // one (the pocket would move), a pop too tall scrolls.
        let bounds = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, top));
        let gap = space::S;
        let about = |rect: Option<NSRect>, gap: f64| {
            let anchor = rect.unwrap_or(bounds);
            (
                bubble::spot_for(pop_width, anchor, bounds, gap),
                anchor,
                gap,
            )
        };
        let frame = match (open, pop) {
            (Open::Bubble(bubble_view), Pop::Bubble(slot)) => {
                let anchor = if slot == super::FIELD {
                    self.field_at.get()
                } else {
                    self.tiles
                        .borrow()
                        .iter()
                        .find(|(s, _)| *s == slot)
                        .map(|(_, f)| *f)
                };
                let (spot, anchor, gap) = about(anchor, gap + OUTLINE_OUT);
                let size = bubble_view.fit(spot.width, spot.most);
                bubble::frame_for(spot, size, anchor, bounds, gap)
            }
            (Open::Grid(grid), _) => {
                // As tall as the case at most (scrolling), over the bar
                // if it must.
                let size = grid.fit(pop_width, top);
                // Under the bar's "Grid", over the tray.
                let x = self
                    .bar
                    .borrow()
                    .as_ref()
                    .map_or(0.0, |bar| bar.grid.frame().origin.x)
                    .min(width - size.width)
                    .max(0.0);
                let tray_top = self.tray.frame().size.height;
                let y = (tray_top - size.height).min(top - size.height).max(0.0);
                NSRect::new(NSPoint::new(x.round(), y.round()), size)
            }
            (Open::Help(help), _) => {
                let size = help.fit(NSSize::new(width, top));
                NSRect::new(NSPoint::new(0.0, 0.0), size)
            }
            _ => return None,
        };
        open.view().setFrame(frame);
        // Over everything else of the edit mode (moved only when it is
        // not: a move takes the keyboard from what it holds).
        let view = open.view().retain();
        let last = self.over.subviews().lastObject();
        if last
            .as_deref()
            .is_none_or(|last| !std::ptr::eq(last, &*view))
        {
            view.removeFromSuperview();
            self.over.addSubview(&view);
        }
        Some(frame)
    }

    fn make_pop(&self, pop: Pop, page: Page, data: &EditData) -> Open {
        let mtm = self.mtm;
        let me = self.me.clone();
        let close: Rc<dyn Fn()> = Rc::new(move || {
            if let Some(frame) = me.upgrade() {
                frame.set_pop(None);
            }
        });
        let me = self.me.clone();
        let edit: Rc<dyn Fn(PocketEdit)> = Rc::new(move |change| {
            if let Some(frame) = me.upgrade() {
                frame.send(change);
            }
        });
        match pop {
            Pop::Picker(target) => {
                let words = &self.words;
                let place = words.place_of(target.at(data.profile().grid));
                let me = self.me.clone();
                let pick: Rc<dyn Fn(Pick)> = Rc::new(move |pick| {
                    if let Some(frame) = me.upgrade() {
                        frame.picked(pick);
                    }
                });
                Open::Picker(PickerView::new(
                    mtm,
                    target,
                    &place,
                    data,
                    Rc::clone(&self.words),
                    pick,
                    close,
                ))
            }
            Pop::Bubble(slot) => {
                let me = self.me.clone();
                let calls = BubbleCalls {
                    edit,
                    page: Rc::new(move |page| {
                        if let Some(frame) = me.upgrade() {
                            frame.state.borrow_mut().page = page;
                            (frame.relayout)();
                        }
                    }),
                    settings_of: Rc::clone(&self.handlers.settings_of),
                    close,
                };
                Open::Bubble(Box::new(BubbleView::new(
                    mtm,
                    data,
                    &self.words,
                    slot,
                    page,
                    calls,
                )))
            }
            Pop::Grid => Open::Grid(Box::new(GridPop::new(mtm, data, &self.words, edit, close))),
            Pop::Help => {
                let me = self.me.clone();
                let help = HelpView::new(
                    mtm,
                    &self.words.keys_title,
                    &self.words.key_lines,
                    move || {
                        if let Some(frame) = me.upgrade() {
                            frame.set_pop(None);
                        }
                    },
                );
                help.pebble.setHidden(false);
                Open::Help(Box::new(help))
            }
        }
    }

    fn close_open(&self) {
        if let Some(open) = self.open.take() {
            // The picker's sheet is the pocket's to close, back into its
            // "+".
            if !matches!(open, Open::Picker(_)) {
                open.view().removeFromSuperview();
            }
        }
        self.state.borrow_mut().built = None;
    }

    /// The picker open, if any: the pocket floats it over itself as a
    /// sheet out of its "+" ([`Self::picker_from`]), and closes it back
    /// into it once this lets it go.
    pub fn picker(&self) -> Option<Rc<PickerView>> {
        match self.open.borrow().as_ref() {
            Some(Open::Picker(picker)) => Some(Rc::clone(picker)),
            _ => None,
        }
    }

    /// The frame of the "+" the picker is open on, in the case, as last
    /// laid out (none once a card took its place).
    pub fn picker_from(&self) -> Option<NSRect> {
        let Some(Pop::Picker(target)) = self.pop() else {
            return None;
        };
        self.targets
            .borrow()
            .iter()
            .find(|(t, _)| *t == target)
            .map(|(_, frame)| *frame)
    }

    /// What a sheet over the pocket edited veils: the tray and the bar.
    pub fn veiled(&self) -> Vec<Retained<NSView>> {
        let mut views = vec![Retained::into_super(self.tray.clone())];
        if let Some(bar) = self.bar.borrow().as_ref() {
            views.push(Retained::into_super(bar.pebble.clone()));
        }
        views
    }

    /// Whether a view has the keyboard (not the window itself).
    fn keys_on_a_view(&self) -> bool {
        self.over
            .window()
            .and_then(|window| window.firstResponder())
            .is_some_and(|responder| responder.downcast::<NSView>().is_ok())
    }

    /// Whether the keyboard is in the picker.
    fn keys_in_picker(&self) -> bool {
        let Some(picker) = self.picker() else {
            return false;
        };
        self.over
            .window()
            .and_then(|window| window.firstResponder())
            .and_then(|responder| responder.downcast::<NSView>().ok())
            .is_some_and(|view| view.isDescendantOf(&picker.sheet))
    }

    /// What the Ask field says while the brain is off (no conversation
    /// gives it its own words).
    pub fn field_hint(&self) -> String {
        self.words.field_note.clone()
    }

    /// When it began, media time.
    pub fn shown_at(&self) -> f64 {
        self.shown_at.get()
    }
}

/// Whether `profile` keeps the Ask field with its cards: kept, and no
/// chat placed (which takes its place).
pub fn field_kept(profile: &Profile) -> bool {
    profile.ask_field && profile.chat().is_none()
}

/// The first view in `view` (itself aside, depth first) that takes the
/// keys.
fn first_key_view(view: &NSView) -> Option<Retained<NSView>> {
    for sub in view.subviews().iter() {
        if !sub.isHidden() && sub.canBecomeKeyView() {
            return Some(sub);
        }
        if let Some(found) = first_key_view(&sub) {
            return Some(found);
        }
    }
    None
}

/// Whether `edit` places tiles (in the grid drawn, on a screen smaller
/// than the grid: the profile is fitted to it first).
fn places_tiles(edit: &PocketEdit) -> bool {
    matches!(
        edit,
        PocketEdit::Put { .. }
            | PocketEdit::Place { .. }
            | PocketEdit::SizeOf { .. }
            | PocketEdit::RemoveCard { .. }
            | PocketEdit::AddCard(..)
            | PocketEdit::Tidy(_)
            | PocketEdit::Grid(..)
            | PocketEdit::Template(..)
    )
}

/// Each profile's name in `after`, from `names` (those of `before`): one
/// renamed by its new name, a new one by its own (else `fresh`).
fn named(
    before: &crate::module::pocket::Pocket,
    after: &crate::module::pocket::Pocket,
    names: &[String],
    fresh: &str,
) -> Vec<String> {
    after
        .profiles
        .iter()
        .map(|profile| {
            let was = before.profiles.iter().position(|b| b.id == profile.id);
            let own = || {
                if profile.name.is_empty() {
                    fresh.to_string()
                } else {
                    profile.name.clone()
                }
            };
            match was {
                Some(index) if before.profiles[index].name == profile.name => {
                    names.get(index).cloned().unwrap_or_else(own)
                }
                _ => own(),
            }
        })
        .collect()
}

/// Each row's band in the case (its bottom and height), from the views
/// laid out at `spots` (`frames`): what the crown's "+" beside the row
/// spans; `None` for a row nothing one row tall is in.
fn row_bands(spots: &[Spot], frames: &[NSRect], rows: usize) -> Vec<Option<(f64, f64)>> {
    let mut bands: Vec<Option<(f64, f64)>> = vec![None; rows];
    for (spot, frame) in spots.iter().zip(frames) {
        if spot.tall.max(1) != 1 || spot.row >= rows {
            continue;
        }
        let band = (frame.origin.y, frame.size.height);
        bands[spot.row] = Some(match bands[spot.row] {
            Some((y, h)) => {
                let bottom = y.min(band.0);
                let top = (y + h).max(band.0 + band.1);
                (bottom, top - bottom)
            }
            None => band,
        });
    }
    bands
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ask_field_is_edited_while_kept_and_no_chat_takes_its_place() {
        let mut profile = Profile::default();
        assert!(field_kept(&profile));
        profile.ask_field = false;
        assert!(!field_kept(&profile));
        profile.ask_field = true;
        profile
            .slots
            .push(Slot::at(CardId::chat(), At::new(0, 0), Size::BIG));
        assert!(!field_kept(&profile));
    }

    #[test]
    fn a_pocket_renamed_or_added_shows_its_name_at_once() {
        use crate::module::pocket::{Pocket, PocketEdit};
        let before = Pocket::default();
        let names: Vec<String> = before
            .profiles
            .iter()
            .map(|p| format!("shown {}", p.id))
            .collect();
        // A new one: its own name; the others as the core named them.
        let mut after = before.clone();
        assert!(PocketEdit::AddProfile("Mine".into()).apply(&mut after));
        let named_now = named(&before, &after, &names, "New pocket");
        assert_eq!(named_now.len(), names.len() + 1);
        assert_eq!(named_now[..names.len()], names[..]);
        assert_eq!(named_now.last().unwrap(), "Mine");
        // Renamed: its new name.
        let mut renamed = before.clone();
        assert!(PocketEdit::Rename(1, "Office".into()).apply(&mut renamed));
        let named_now = named(&before, &renamed, &names, "New pocket");
        assert_eq!(named_now[1], "Office");
        assert_eq!(named_now[0], names[0]);
    }

    #[test]
    fn the_crown_beside_a_row_spans_what_is_laid_in_it() {
        let spots = [
            Spot::cell(0, 0),
            Spot {
                tall: 2,
                ..Spot::cell(1, 0)
            },
            Spot::cell(0, 1),
        ];
        let frames = [
            NSRect::new(NSPoint::new(0.0, 100.0), NSSize::new(10.0, 90.0)),
            NSRect::new(NSPoint::new(20.0, 0.0), NSSize::new(10.0, 190.0)),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(10.0, 88.0)),
        ];
        let bands = row_bands(&spots, &frames, 3);
        assert_eq!(bands, vec![Some((100.0, 90.0)), Some((0.0, 88.0)), None]);
    }
}
