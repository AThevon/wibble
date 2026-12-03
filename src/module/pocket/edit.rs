//! Every change a page or the edit mode can make to the pocket, as data,
//! and the `Input` that carries it to the `creature` module (which saves
//! the pocket and hands it to the core): a page builds the input with
//! [`PocketEdit::input`], the module reads it back with
//! [`PocketEdit::from_input`] and applies it with [`PocketEdit::apply`].
//! A profile is known by its place in [`Pocket::profiles`], a tile by its
//! place in [`Profile::slots`](super::Profile), both as the page last
//! drew them; an edit to a place that is not there changes nothing.
//!
//! The edit mode follows a gesture that grew the grid with a
//! [`PocketEdit::Fold`]: a row or a column it added for a tile and that is
//! empty again goes at once. Any other empty edge (a move emptied it, a
//! grid set by hand left it) waits for Done ([`PocketEdit::Trim`]). On a
//! screen smaller than the grid, the edit mode first brings the profile
//! into the grid it draws ([`PocketEdit::Fit`]), so the gestures and what
//! is drawn share their places.

use super::place::{self, Grow, Grown};
use super::template::Template;
use super::{
    AskAt, At, CardId, Density, Grid, GridMode, Keys, Lead, Pocket, Position, Profile, Size, Slot,
    Tile, Tint,
};
use crate::module::{ControlKey, Input, Value};

/// A change to the pocket. `profile` and `slot` are places in the lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PocketEdit {
    /// The profile used from now on (by hand).
    Activate(usize),
    Rename(usize, String),
    /// A new profile, a copy of the one in use, under this name.
    AddProfile(String),
    /// Never the last one.
    RemoveProfile(usize),
    /// Back as it came at first (its name kept).
    ResetProfile(usize),
    /// The grid set by hand: the tiles kept where they fit, else at the
    /// nearest free place, else lost ([`place::fit_into`]).
    Grid(usize, Grid),
    GridMode(usize, GridMode),
    /// Start from a template ([`super::template::TEMPLATES`], by id).
    Template(usize, &'static str),
    Density(usize, Density),
    Position(usize, Position),
    AskField(usize, bool),
    /// The small Ask bar in place of the chat's tile: the tile out, the
    /// field on, in one gesture (the reverse of the field's "A chat
    /// instead").
    BarForChat(usize),
    /// The conversation as the chat's tile `size` big: placed if it is
    /// not (where the cards leave room, else on rows the grid grows on
    /// top, within `room`), sized; the line then gives way to it.
    ChatAt {
        profile: usize,
        size: Size,
        room: Grid,
    },
    /// Where the Ask field sits: under the cards or over them.
    AskAt(usize, AskAt),
    /// A card without a place: the first free cell, else the place of the
    /// first tile "Wibble's choice" (not the one for what matters now),
    /// else a row more at the bottom in a free grid. Its module is turned
    /// on by the core if it is off.
    AddCard(usize, CardId, Size),
    /// A card, the chat or Wibble's choice put at `at` (in the grid grown
    /// as `grow` says, within `room`): [`place::put`]. A card already
    /// there moves. Its module is turned on by the core if it is off.
    Put {
        profile: usize,
        card: CardId,
        at: At,
        grow: Grow,
        room: Grid,
    },
    /// A tile taken out.
    RemoveCard {
        profile: usize,
        slot: usize,
    },
    /// A tile moved to `at`, `size` big, the others making room
    /// ([`place::push_place`]): a drag, a move with the keys.
    Place {
        profile: usize,
        slot: usize,
        at: At,
        size: Size,
    },
    /// A tile made `size` big where it is, the grid growing within
    /// `room` in a free grid ([`place::resize`]).
    SizeOf {
        profile: usize,
        slot: usize,
        size: Size,
        room: Grid,
    },
    LeadOf {
        profile: usize,
        slot: usize,
        lead: Lead,
    },
    IconOf {
        profile: usize,
        slot: usize,
        icon: bool,
    },
    TintOf {
        profile: usize,
        slot: usize,
        tint: Tint,
    },
    GaugeOf {
        profile: usize,
        slot: usize,
        gauge: bool,
    },
    /// A tile "Wibble's choice" kept for what matters now (the others
    /// then not), and whether it shows only that.
    ChoiceOf {
        profile: usize,
        slot: usize,
        urgent: bool,
        only_urgent: bool,
    },
    /// The least urgency the tile for what matters now takes.
    Urgency(usize, u8),
    /// Tidy: the holes closed in reading order ([`place::compact`]).
    Tidy(usize),
    /// Done: in a free grid, every empty edge given back.
    Trim(usize),
    /// The rows and columns a gesture of the edit mode added, given back
    /// if they are empty ([`place::fold`]).
    Fold {
        profile: usize,
        grown: Grown,
    },
    /// The profile brought into the grid a screen holding `room` draws it
    /// in ([`super::solve::fit_to`]): the tiles at the places drawn, one
    /// without room kept without a place.
    Fit {
        profile: usize,
        room: Grid,
    },
    /// The profiles and the one in use as they were (the edit mode's
    /// undo and "Tout remettre"); never turns a module on.
    Restore {
        profiles: Vec<Profile>,
        active: String,
    },
    /// Every profile's plain tiles "Wibble's choice" from an older Wibble
    /// made cards: the next of these (the helpers on, in pocket order)
    /// each profile does not hold yet ([`Pocket::pinned`]). Once.
    Pin(Vec<CardId>),
    /// The card whose panel opens with the pocket, or none.
    Open(usize, Option<CardId>),
    /// The macOS Focus names that make it the pocket in use.
    FocusNames(usize, Vec<String>),
    FollowFocus(bool),
    Shortcut(bool),
    ShortcutKeys(Keys),
}

/// The keys of the inputs, one per kind of edit.
pub mod key {
    use crate::module::ControlId;
    pub const ACTIVATE: ControlId = "pocket_profile";
    pub const RENAME: ControlId = "pocket_rename";
    pub const ADD_PROFILE: ControlId = "pocket_add_profile";
    pub const REMOVE_PROFILE: ControlId = "pocket_remove_profile";
    pub const RESET_PROFILE: ControlId = "pocket_reset";
    pub const GRID: ControlId = "pocket_grid";
    pub const GRID_MODE: ControlId = "pocket_grid_mode";
    pub const TEMPLATE: ControlId = "pocket_template";
    pub const DENSITY: ControlId = "pocket_density";
    pub const POSITION: ControlId = "pocket_position";
    pub const ASK_FIELD: ControlId = "pocket_ask_field";
    pub const ASK_AT: ControlId = "pocket_ask_at";
    pub const BAR_FOR_CHAT: ControlId = "pocket_bar_for_chat";
    pub const CHAT_AT: ControlId = "pocket_chat_at";
    pub const ADD_CARD: ControlId = "pocket_add";
    pub const PUT: ControlId = "pocket_put";
    pub const REMOVE_CARD: ControlId = "pocket_remove";
    pub const PLACE: ControlId = "pocket_place";
    pub const SIZE: ControlId = "pocket_size";
    pub const LEAD: ControlId = "pocket_lead";
    pub const ICON: ControlId = "pocket_icon";
    pub const TINT: ControlId = "pocket_tint";
    pub const GAUGE: ControlId = "pocket_gauge";
    pub const CHOICE: ControlId = "pocket_choice";
    pub const URGENCY: ControlId = "pocket_urgency";
    pub const TIDY: ControlId = "pocket_tidy";
    pub const TRIM: ControlId = "pocket_trim";
    pub const FOLD: ControlId = "pocket_fold";
    pub const FIT: ControlId = "pocket_fit";
    pub const RESTORE: ControlId = "pocket_restore";
    pub const PIN: ControlId = "pocket_pin";
    pub const OPEN: ControlId = "pocket_open";
    pub const FOCUS_NAMES: ControlId = "pocket_focus";
    pub const FOLLOW_FOCUS: ControlId = "pocket_follow_focus";
    pub const SHORTCUT: ControlId = "pocket_shortcut";
    pub const SHORTCUT_KEYS: ControlId = "pocket_shortcut_keys";
    /// Not an edit: the pocket comes out in its edit mode (the creature's
    /// menu, the button of Settings › Pocket), on the `creature` module's
    /// key, which the core takes (`Value::Press`); the pocket says the
    /// edit mode ended with `Value::Set(false)` (drawn as it shows again).
    pub const EDIT_MODE: ControlId = "pocket_edit_mode";
}

/// A profile and a slot in one item number.
fn pack(profile: usize, slot: usize) -> u32 {
    ((profile as u32) << 16) | (slot as u32 & 0xffff)
}

fn unpack(item: u32) -> (usize, usize) {
    ((item >> 16) as usize, (item & 0xffff) as usize)
}

fn input(id: &'static str, item: usize, value: Value) -> Input {
    Input {
        key: ControlKey::new(id).item(item as u32),
        value,
    }
}

fn slot_input(id: &'static str, profile: usize, slot: usize, value: Value) -> Input {
    Input {
        key: ControlKey::new(id).item(pack(profile, slot)),
        value,
    }
}

/// "Work, Travail" as names.
fn names(text: &str) -> Vec<String> {
    text.split([',', '\n'])
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .collect()
}

/// The room an input carries, the most a grid may be when it carries none.
fn room_of(code: Option<&str>) -> Grid {
    code.and_then(Grid::from_code).unwrap_or(Grid::MOST)
}

/// What a [`PocketEdit::Restore`] carries, as JSON.
#[derive(serde::Serialize, serde::Deserialize)]
struct Restored {
    profiles: Vec<serde_json::Value>,
    active: String,
}

impl PocketEdit {
    /// The input that carries it, as a page sends it.
    pub fn input(&self) -> Input {
        use PocketEdit as E;
        use key::*;
        match self {
            E::Activate(p) => input(ACTIVATE, 0, Value::Pick(*p)),
            E::Rename(p, name) => input(RENAME, *p, Value::Text(name.clone())),
            E::AddProfile(name) => input(ADD_PROFILE, 0, Value::Text(name.clone())),
            E::RemoveProfile(p) => input(REMOVE_PROFILE, *p, Value::Press),
            E::ResetProfile(p) => input(RESET_PROFILE, *p, Value::Press),
            E::Grid(p, g) => input(GRID, *p, Value::Text(g.code())),
            E::GridMode(p, mode) => input(GRID_MODE, *p, Value::Pick(mode.index())),
            E::Template(p, id) => input(TEMPLATE, *p, Value::Text(id.to_string())),
            E::Density(p, d) => input(DENSITY, *p, Value::Pick(d.index())),
            E::Position(p, at) => input(POSITION, *p, Value::Pick(at.index())),
            E::AskField(p, on) => input(ASK_FIELD, *p, Value::Set(*on)),
            E::BarForChat(p) => input(BAR_FOR_CHAT, *p, Value::Press),
            E::ChatAt {
                profile,
                size,
                room,
            } => input(
                CHAT_AT,
                *profile,
                Value::Text(format!("{} {}", size.code(), room.code())),
            ),
            E::AskAt(p, at) => input(ASK_AT, *p, Value::Pick(at.index())),
            E::AddCard(p, card, size) => input(
                ADD_CARD,
                *p,
                Value::Text(format!("{} {}", card.as_str(), size.code())),
            ),
            E::Put {
                profile,
                card,
                at,
                grow,
                room,
            } => input(
                PUT,
                *profile,
                Value::Text(format!(
                    "{} {} {} {}",
                    card.as_str(),
                    at.code(),
                    room.code(),
                    grow.code()
                )),
            ),
            E::RemoveCard { profile, slot } => {
                slot_input(REMOVE_CARD, *profile, *slot, Value::Press)
            }
            E::Place {
                profile,
                slot,
                at,
                size,
            } => slot_input(
                PLACE,
                *profile,
                *slot,
                Value::Text(format!("{} {}", at.code(), size.code())),
            ),
            E::SizeOf {
                profile,
                slot,
                size,
                room,
            } => slot_input(
                SIZE,
                *profile,
                *slot,
                Value::Text(format!("{} {}", size.code(), room.code())),
            ),
            E::LeadOf {
                profile,
                slot,
                lead,
            } => slot_input(LEAD, *profile, *slot, Value::Pick(lead.index())),
            E::IconOf {
                profile,
                slot,
                icon,
            } => slot_input(ICON, *profile, *slot, Value::Set(*icon)),
            E::TintOf {
                profile,
                slot,
                tint,
            } => slot_input(TINT, *profile, *slot, Value::Pick(tint.index())),
            E::GaugeOf {
                profile,
                slot,
                gauge,
            } => slot_input(GAUGE, *profile, *slot, Value::Set(*gauge)),
            E::ChoiceOf {
                profile,
                slot,
                urgent,
                only_urgent,
            } => slot_input(
                CHOICE,
                *profile,
                *slot,
                Value::Pick(usize::from(*urgent) | usize::from(*only_urgent) << 1),
            ),
            E::Urgency(p, n) => input(URGENCY, *p, Value::Pick(usize::from(*n))),
            E::Tidy(p) => input(TIDY, *p, Value::Press),
            E::Trim(p) => input(TRIM, *p, Value::Press),
            E::Fold { profile, grown } => input(FOLD, *profile, Value::Text(grown.code())),
            E::Fit { profile, room } => input(FIT, *profile, Value::Text(room.code())),
            E::Restore { profiles, active } => {
                let restored = Restored {
                    profiles: profiles
                        .iter()
                        .filter_map(|p| serde_json::to_value(p).ok())
                        .collect(),
                    active: active.clone(),
                };
                let text = serde_json::to_string(&restored).unwrap_or_default();
                input(RESTORE, 0, Value::Text(text))
            }
            E::Pin(cards) => {
                let ids: Vec<&str> = cards.iter().map(CardId::as_str).collect();
                input(PIN, 0, Value::Text(ids.join("\n")))
            }
            E::Open(p, card) => input(
                OPEN,
                *p,
                Value::Text(card.as_ref().map_or("", |c| c.as_str()).to_string()),
            ),
            E::FocusNames(p, list) => input(FOCUS_NAMES, *p, Value::Text(list.join(", "))),
            E::FollowFocus(on) => input(FOLLOW_FOCUS, 0, Value::Set(*on)),
            E::Shortcut(on) => input(SHORTCUT, 0, Value::Set(*on)),
            E::ShortcutKeys(keys) => input(SHORTCUT_KEYS, 0, Value::Text(keys.code())),
        }
    }

    /// The edit `input` carries, if it is one.
    pub fn from_input(input: &Input) -> Option<PocketEdit> {
        use PocketEdit as E;
        use key::*;
        let item = input.key.item as usize;
        let (profile, slot) = unpack(input.key.item);
        let small = |n: usize| u8::try_from(n).ok();
        let edit = match (input.key.id, &input.value) {
            (ACTIVATE, Value::Pick(p)) => E::Activate(*p),
            (RENAME, Value::Text(name)) => E::Rename(item, name.clone()),
            (ADD_PROFILE, Value::Text(name)) => E::AddProfile(name.clone()),
            (REMOVE_PROFILE, Value::Press) => E::RemoveProfile(item),
            (RESET_PROFILE, Value::Press) => E::ResetProfile(item),
            (GRID, Value::Pick(i)) => E::Grid(item, *Grid::CHOICES.get(*i)?),
            (GRID, Value::Text(code)) => E::Grid(item, Grid::from_code(code)?),
            (GRID_MODE, Value::Pick(i)) => E::GridMode(item, GridMode::at(*i)?),
            (TEMPLATE, Value::Text(id)) => E::Template(item, Template::of(id)?.id),
            (DENSITY, Value::Pick(i)) => E::Density(item, Density::at(*i)?),
            (POSITION, Value::Pick(i)) => E::Position(item, Position::at(*i)?),
            (ASK_FIELD, Value::Set(on)) => E::AskField(item, *on),
            (BAR_FOR_CHAT, Value::Press) => E::BarForChat(item),
            (CHAT_AT, Value::Text(text)) => {
                let mut words = text.split_whitespace();
                let size = Size::from_code(words.next()?)?;
                E::ChatAt {
                    profile: item,
                    size,
                    room: room_of(words.next()),
                }
            }
            (ASK_AT, Value::Pick(i)) => E::AskAt(item, AskAt::at(*i)?),
            (ADD_CARD, Value::Text(text)) => {
                let mut words = text.split_whitespace();
                let card = CardId::parse(words.next()?)?;
                let size = words.next().and_then(Size::from_code).unwrap_or_default();
                E::AddCard(item, card, size)
            }
            (PUT, Value::Text(text)) => {
                let mut words = text.split_whitespace();
                let card = CardId::parse(words.next()?)?;
                let at = At::from_code(words.next()?)?;
                let room = room_of(words.next());
                let grow = Grow::from_code(words.next().unwrap_or(""));
                E::Put {
                    profile: item,
                    card,
                    at,
                    grow,
                    room,
                }
            }
            (REMOVE_CARD, Value::Press) => E::RemoveCard { profile, slot },
            (PLACE, Value::Text(text)) => {
                let mut words = text.split_whitespace();
                let at = At::from_code(words.next()?)?;
                let size = words.next().and_then(Size::from_code)?;
                E::Place {
                    profile,
                    slot,
                    at,
                    size,
                }
            }
            (SIZE, Value::Text(text)) => {
                let mut words = text.split_whitespace();
                let size = Size::from_code(words.next()?)?;
                E::SizeOf {
                    profile,
                    slot,
                    size,
                    room: room_of(words.next()),
                }
            }
            (LEAD, Value::Pick(i)) => E::LeadOf {
                profile,
                slot,
                lead: Lead::at(*i)?,
            },
            (ICON, Value::Set(icon)) => E::IconOf {
                profile,
                slot,
                icon: *icon,
            },
            (TINT, Value::Pick(i)) => E::TintOf {
                profile,
                slot,
                tint: Tint::at(*i)?,
            },
            (GAUGE, Value::Set(gauge)) => E::GaugeOf {
                profile,
                slot,
                gauge: *gauge,
            },
            (CHOICE, Value::Pick(bits)) if *bits < 4 => E::ChoiceOf {
                profile,
                slot,
                urgent: bits & 1 == 1,
                only_urgent: bits & 2 == 2,
            },
            (URGENCY, Value::Pick(n)) => E::Urgency(item, small(*n)?),
            (TIDY, Value::Press) => E::Tidy(item),
            (TRIM, Value::Press) => E::Trim(item),
            (FOLD, Value::Text(code)) => E::Fold {
                profile: item,
                grown: Grown::from_code(code)?,
            },
            (FIT, Value::Text(code)) => E::Fit {
                profile: item,
                room: Grid::from_code(code)?,
            },
            (RESTORE, Value::Text(text)) => {
                let restored: Restored = serde_json::from_str(text).ok()?;
                let profiles: Vec<Profile> = restored
                    .profiles
                    .into_iter()
                    .filter_map(Profile::from_saved)
                    .collect();
                if profiles.is_empty() {
                    return None;
                }
                E::Restore {
                    profiles,
                    active: restored.active,
                }
            }
            (PIN, Value::Text(text)) => E::Pin(text.lines().filter_map(CardId::parse).collect()),
            (OPEN, Value::Text(text)) => E::Open(item, CardId::parse(text)),
            (FOCUS_NAMES, Value::Text(text)) => E::FocusNames(item, names(text)),
            (FOLLOW_FOCUS, Value::Set(on)) => E::FollowFocus(*on),
            (SHORTCUT, Value::Set(on)) => E::Shortcut(*on),
            (SHORTCUT_KEYS, Value::Text(text)) => E::ShortcutKeys(Keys::from_code(text)?),
            _ => return None,
        };
        Some(edit)
    }

    /// Makes the change; `false` when it changed nothing (a place that is
    /// not there, the value it had, the last profile removed, no room).
    pub fn apply(&self, pocket: &mut Pocket) -> bool {
        let before = pocket.clone();
        self.change(pocket);
        *pocket = std::mem::take(pocket).tidied();
        *pocket != before
    }

    fn change(&self, pocket: &mut Pocket) {
        use PocketEdit as E;
        match self {
            E::Activate(p) => {
                if let Some(id) = pocket.profiles.get(*p).map(|p| p.id.clone()) {
                    pocket.active = id;
                }
            }
            E::AddProfile(name) => {
                let mut copy = pocket.profile(None).clone();
                copy.id = pocket.fresh_id();
                copy.name = name.trim().to_string();
                copy.focus.clear();
                pocket.profiles.push(copy);
            }
            E::RemoveProfile(p) => {
                if pocket.profiles.len() > 1 && *p < pocket.profiles.len() {
                    pocket.profiles.remove(*p);
                }
            }
            E::Restore { profiles, active } => {
                if !profiles.is_empty() {
                    pocket.profiles = profiles.clone();
                    pocket.active = active.clone();
                }
            }
            E::Pin(cards) => *pocket = std::mem::take(pocket).pinned(cards),
            E::FollowFocus(on) => pocket.follow_focus = *on,
            E::Shortcut(on) => pocket.shortcut.on = *on,
            E::ShortcutKeys(keys) => {
                if keys.valid() {
                    pocket.shortcut.keys = *keys;
                }
            }
            _ => {
                let Some(p) = self.profile() else { return };
                if let Some(profile) = pocket.profiles.get_mut(p) {
                    self.change_profile(profile);
                }
            }
        }
    }

    /// The profile it changes, for the edits of one profile.
    fn profile(&self) -> Option<usize> {
        use PocketEdit as E;
        match self {
            E::Rename(p, _)
            | E::ResetProfile(p)
            | E::Grid(p, _)
            | E::GridMode(p, _)
            | E::Template(p, _)
            | E::Density(p, _)
            | E::Position(p, _)
            | E::AskField(p, _)
            | E::BarForChat(p)
            | E::ChatAt { profile: p, .. }
            | E::AskAt(p, _)
            | E::AddCard(p, ..)
            | E::Urgency(p, _)
            | E::Tidy(p)
            | E::Trim(p)
            | E::Fold { profile: p, .. }
            | E::Fit { profile: p, .. }
            | E::Open(p, _)
            | E::FocusNames(p, _) => Some(*p),
            E::Put { profile, .. }
            | E::RemoveCard { profile, .. }
            | E::Place { profile, .. }
            | E::SizeOf { profile, .. }
            | E::LeadOf { profile, .. }
            | E::IconOf { profile, .. }
            | E::TintOf { profile, .. }
            | E::GaugeOf { profile, .. }
            | E::ChoiceOf { profile, .. } => Some(*profile),
            E::Activate(_)
            | E::AddProfile(_)
            | E::RemoveProfile(_)
            | E::Restore { .. }
            | E::Pin(_)
            | E::FollowFocus(_)
            | E::Shortcut(_)
            | E::ShortcutKeys(_) => None,
        }
    }

    fn change_profile(&self, profile: &mut Profile) {
        use PocketEdit as E;
        // Every tile at a place first: one read without one takes the
        // first free cell (none is lost: one without room keeps none, in
        // its turn, so the places of the list stay those drawn).
        profile.slots = place::fit_keeping(&profile.slots, profile.grid, |slot| {
            slot.at.unwrap_or_default()
        });
        match self {
            E::Rename(_, name) => profile.name = name.trim().to_string(),
            E::ResetProfile(_) => {
                let name = std::mem::take(&mut profile.name);
                *profile = Profile {
                    name,
                    ..Profile::first(&profile.id)
                };
            }
            E::Grid(_, g) => {
                let grid = Grid::chosen(g.columns, g.rows);
                let (kept, _) = place::fit_into(&profile.slots, grid);
                profile.grid = grid;
                profile.slots = kept;
            }
            E::GridMode(_, mode) => profile.mode = *mode,
            E::Template(_, id) => {
                if let Some(template) = Template::of(id) {
                    let empty = profile.slots.is_empty();
                    let (kept, _) = super::template::plan(profile, &template);
                    profile.grid = template.grid;
                    profile.slots = kept;
                    // An empty pocket starts from it: Wibble's choice in
                    // each of its cells, to put cards over.
                    if empty {
                        place::fill_with_choices(profile);
                    }
                }
            }
            E::Density(_, d) => profile.density = *d,
            E::Position(_, at) => profile.position = *at,
            E::AskField(_, on) => profile.ask_field = *on,
            E::BarForChat(_) => {
                let chat = CardId::chat();
                profile.slots.retain(|slot| slot.card != chat);
                if profile.open.as_ref() == Some(&chat) {
                    profile.open = None;
                }
                profile.ask_field = true;
            }
            E::ChatAt { size, room, .. } => chat_at(profile, *size, *room),
            E::AskAt(_, at) => profile.ask_at = *at,
            E::AddCard(_, card, size) => add_card(profile, card, *size),
            E::Put {
                card,
                at,
                grow,
                room,
                ..
            } => {
                if let Some(put) = place::put(profile, card, *at, *grow, *room) {
                    profile.slots = put.slots;
                    profile.grid = put.grid;
                }
            }
            E::RemoveCard { slot, .. } => {
                if *slot < profile.slots.len() {
                    let gone = profile.slots.remove(*slot);
                    if profile.open.as_ref() == Some(&gone.card) {
                        profile.open = None;
                    }
                }
            }
            E::Place { slot, at, size, .. } => {
                let tile = profile.slots.get(*slot).map(Slot::tile);
                let fits = tile.is_some_and(|tile| takes(tile, *size));
                if fits
                    && let Some(slots) =
                        place::push_place(&profile.slots, *slot, *at, *size, profile.grid)
                {
                    profile.slots = slots;
                }
            }
            E::SizeOf {
                slot, size, room, ..
            } => {
                let tile = profile.slots.get(*slot).map(Slot::tile);
                let allowed = tile.is_some_and(|tile| takes(tile, *size));
                if allowed && let Some((slots, grid)) = place::resize(profile, *slot, *size, *room)
                {
                    profile.slots = slots;
                    profile.grid = grid;
                }
            }
            E::LeadOf { slot, lead, .. } => {
                if let Some(slot) = profile.slots.get_mut(*slot) {
                    slot.lead = *lead;
                }
            }
            E::IconOf { slot, icon, .. } => {
                if let Some(slot) = profile.slots.get_mut(*slot) {
                    slot.icon = *icon;
                }
            }
            E::TintOf { slot, tint, .. } => {
                if let Some(slot) = profile.slots.get_mut(*slot) {
                    slot.tint = *tint;
                }
            }
            E::GaugeOf { slot, gauge, .. } => {
                if let Some(slot) = profile.slots.get_mut(*slot) {
                    slot.gauge = *gauge;
                }
            }
            E::ChoiceOf {
                slot,
                urgent,
                only_urgent,
                ..
            } => {
                let choice = profile
                    .slots
                    .get(*slot)
                    .is_some_and(|s| s.tile() == Tile::Choice);
                if choice {
                    for (i, each) in profile.slots.iter_mut().enumerate() {
                        if i == *slot {
                            each.urgent = *urgent;
                            each.only_urgent = *urgent && *only_urgent;
                        } else if *urgent {
                            each.urgent = false;
                            each.only_urgent = false;
                        }
                    }
                }
            }
            E::Urgency(_, n) => profile.urgency = *n,
            E::Tidy(_) => place::compact(profile),
            E::Trim(_) => place::trim_all(profile),
            E::Fold { grown, .. } => {
                place::fold(profile, *grown);
            }
            E::Fit { room, .. } => {
                if let Some(fitted) = super::solve::fit_to(profile, *room) {
                    *profile = fitted;
                }
            }
            E::Open(_, card) => profile.open = card.clone(),
            E::FocusNames(_, list) => profile.focus = list.clone(),
            _ => {}
        }
    }
}

/// Whether a tile `tile` may be `size` big: its least size at least
/// ([`place::least`]), Wibble's choice one row of two cells at most.
fn takes(tile: Tile, size: Size) -> bool {
    let least = place::least(tile);
    let most = match tile {
        Tile::Choice => Size::WIDE,
        Tile::Card | Tile::Chat => Size::new(Grid::MOST.columns, Grid::MOST.rows),
    };
    (least.columns..=most.columns).contains(&size.columns)
        && (least.rows..=most.rows).contains(&size.rows)
}

/// `card` added to `profile` without a place (once): at the first free
/// cell, else at the place of the first tile "Wibble's choice" that is
/// not kept for what matters now (that tile goes), else, in a free grid,
/// on a row more at the bottom.
/// The chat's tile in `profile`, `size` big: placed first if it is not
/// (where the cards leave room for it, else on rows the grid grows on
/// top in a free grid, else at the top left, the cards it lands on
/// moved), then sized as the grid and `room` let it.
fn chat_at(profile: &mut Profile, size: Size, room: Grid) {
    let chat = CardId::chat();
    if profile.slot_of(&chat).is_none() {
        let least = place::least(Tile::Chat);
        let grid = profile.grid;
        let spot = (0..grid.rows)
            .flat_map(|row| (0..grid.columns).map(move |column| At::new(column, row)))
            .find(|at| place::free_at(&profile.slots, *at, least, grid, None));
        let put = match spot {
            Some(at) => place::put(profile, &chat, at, Grow::None, room),
            None if profile.mode == GridMode::Free => {
                place::put(profile, &chat, At::new(0, 0), Grow::Top, room)
                    .or_else(|| place::put(profile, &chat, At::new(0, 0), Grow::None, room))
            }
            None => place::put(profile, &chat, At::new(0, 0), Grow::None, room),
        };
        let Some(put) = put else {
            return;
        };
        profile.slots = put.slots;
        profile.grid = put.grid;
    }
    if let Some(index) = profile.slot_of(&chat)
        && profile.slots[index].size != size
        && takes(Tile::Chat, size)
        && let Some((slots, grid)) = place::resize(profile, index, size, room)
    {
        profile.slots = slots;
        profile.grid = grid;
    }
}

fn add_card(profile: &mut Profile, card: &CardId, size: Size) {
    if card.tile() != Tile::Card || profile.slot_of(card).is_some() {
        return;
    }
    let grid = profile.grid;
    let size = Size::new(size.columns.min(grid.columns), size.rows.min(grid.rows));
    let free = |slots: &[Slot], grid: Grid, size: Size| {
        (0..grid.rows)
            .flat_map(|row| (0..grid.columns).map(move |column| At::new(column, row)))
            .find(|at| place::free_at(slots, *at, size, grid, None))
    };
    if let Some(at) = free(&profile.slots, grid, size).or_else(|| {
        // One cell at least.
        free(&profile.slots, grid, Size::ONE)
    }) {
        let size = if place::free_at(&profile.slots, at, size, grid, None) {
            size
        } else {
            Size::ONE
        };
        profile.slots.push(Slot::at(card.clone(), at, size));
        return;
    }
    let choice = profile
        .slots
        .iter()
        .filter(|s| s.tile() == Tile::Choice && !s.urgent && s.at.is_some())
        .min_by_key(|s| {
            let at = s.at.unwrap_or_default();
            (at.row, at.column)
        })
        .and_then(|s| profile.slot_of(&s.card));
    if let Some(index) = choice {
        let taken = &profile.slots[index];
        profile.slots[index] = Slot {
            at: taken.at,
            size: taken.size,
            ..Slot::new(card.clone())
        };
        return;
    }
    if profile.mode == GridMode::Free && grid.rows < Grid::MOST.rows {
        profile.grid.rows += 1;
        let at = At::new(0, grid.rows);
        profile.slots.push(Slot::at(card.clone(), at, Size::ONE));
    }
}
