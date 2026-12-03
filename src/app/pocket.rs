//! Which cards the pocket shows and where, pure: the profile in use (the
//! one chosen, or the one the macOS Focus on names) solved by
//! `module::pocket::solve` in its grid (within what the screen holds),
//! from every module's cards in pocket order: the
//! [`RANK`] of their module, then registry order; how each card shows (its
//! slot's lead, icon and tint), and the module's icon; [`draw`] hands it
//! all to the pocket's window, the core's one way to draw it (and an
//! example's, to show what a change made on the pocket's page draws).
//! Also which module to turn on when the user adds one of its cards, and
//! the stand-in a card the pocket holds shows while its module offers
//! none: why, and the one button that fixes it ([`stand_in`]).

use crate::module::pocket::place;
use crate::module::pocket::{
    self, Ask, At, CardId, Density, Grid, GridMode, How, Lead, Offered, Pocket, Profile, Size,
    Solved, Source, Tint,
};
use objc2_foundation::{NSPoint, NSRect};

use crate::i18n::Tr;
use crate::module::{Block, Card, CardAction, ControlKey, Input, Panel, Section, Tone, Value};
use crate::ui::design::Icon;
use crate::ui::pocket::layout::Spot;
use crate::ui::pocket::{Board, CardLook, PocketLook, PocketWindow};
use crate::ui::pocket_editor::Offer;
use crate::ui::settings_page::SendInput;

/// The modules whose cards come first, most useful at a glance first: the
/// order the free cells take the cards in. Modules not listed follow, in
/// registry order.
const RANK: &[&str] = &[
    "timer",
    "agenda",
    "reminders",
    "agents",
    "keep_awake",
    "battery",
    "system",
    "note",
    "network",
    "disk",
    "clipboard",
    // Last: its card with no watch set says little, so it does not take
    // a free cell from the battery or the Mac. One that fired is urgent
    // and comes forward by that.
    "watches",
];

/// The icon a module's cards show before their title, when their slot
/// asks for it.
pub fn icon_of(module: &str) -> Icon {
    match module {
        "agenda" => Icon::Calendar,
        "agents" => Icon::Prompt,
        "battery" => Icon::Battery,
        "calls" => Icon::Call,
        "clipboard" => Icon::Clipboard,
        "disk" => Icon::Disk,
        "keep_awake" => Icon::Cup,
        "music" => Icon::Music,
        "network" => Icon::Globe,
        "note" => Icon::Note,
        "reminders" => Icon::Checklist,
        "shelf" => Icon::Attach,
        "system" => Icon::Chip,
        "timer" => Icon::Timer,
        "updates" => Icon::Bolt,
        "watches" => Icon::Bell,
        _ => Icon::Day,
    }
}

/// The icon a card shows before its title: its own (a battery as full as
/// it is, Codex's braces), else its module's.
pub fn icon_for(module: &str, card: &Card) -> Icon {
    card.art.icon.unwrap_or_else(|| icon_of(module))
}

/// A module's own colour, for its card's gauge while the card has no tint
/// of its own: each helper known by its colour as well as its shape.
pub fn hue_of(module: &str) -> Tint {
    match module {
        "battery" | "agenda" => Tint::Moss,
        "disk" | "clipboard" => Tint::Soil,
        _ => Tint::Accent,
    }
}

/// How one card shows: its slot's lead, whether its module's icon goes
/// before its title, its tint. A card the profile did not choose shows
/// as a new slot would: its figure first, its icon, no tint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shows {
    pub lead: Lead,
    pub icon: bool,
    pub tint: Tint,
    /// The cells it covers across and down: more than one, its figure
    /// bigger; two by two or across, its module's blocks besides it.
    pub span: (u8, u8),
    /// Its gauge, when its module draws one.
    pub gauge: bool,
    /// A tile "Wibble's choice" took it (the one for what matters now, or
    /// one "Let Wibble pick"): the sun of the day in place of its module's
    /// icon, so it reads as a card that changes.
    pub picked: bool,
    /// A stand-in for a card its module does not offer now: drawn
    /// quieter, within a dashed edge, its button the way to fix it.
    pub stand_in: bool,
}

impl Default for Shows {
    fn default() -> Self {
        Self {
            lead: Lead::default(),
            // Known at a glance, before a word is read.
            icon: true,
            tint: Tint::Plain,
            span: (1, 1),
            gauge: true,
            picked: false,
            stand_in: false,
        }
    }
}

/// Where `module` comes in the pocket: its place in [`RANK`], else after them.
fn rank(module: &str) -> usize {
    RANK.iter()
        .position(|each| *each == module)
        .unwrap_or(RANK.len())
}

/// A card and the module it came from (its action goes back there).
pub type Shown = (&'static str, Card);

/// A card the pocket holds that its module does not offer now, and the
/// stand-in drawn at its place ([`stand_in`]), with its module.
pub type StandIn = (CardId, &'static str, Card);

/// The keys of a stand-in's button, which the core acts on itself: they
/// never reach the module.
pub mod fix {
    /// Turns the module on by its main switch (a module that needs a
    /// permission asks macOS for it then).
    pub const ON: &str = "pocket_fix_on";
    /// Opens the module's page in Settings.
    pub const SETTINGS: &str = "pocket_fix_settings";
    /// Takes the card out of the pocket in use: its slot is the key's item.
    pub const REMOVE: &str = "pocket_fix_remove";

    /// Whether `id` is one of these.
    pub fn is_fix(id: &str) -> bool {
        [ON, SETTINGS, REMOVE].contains(&id)
    }
}

/// What a module whose card the pocket holds is like now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Missing {
    /// Its main switch is on.
    pub on: bool,
    /// It needs a permission of macOS.
    pub permission: bool,
    /// On, but macOS has not let it read what it needs.
    pub waiting: bool,
}

/// Why a card the pocket holds shows nothing of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Its helper is off.
    Off,
    /// Its helper is off and needs a permission: turning it on asks.
    Allow,
    /// Its helper is on, but macOS has not given it access.
    NoAccess,
    /// The coding agents, with no account connected.
    NoAccount,
    /// The shelf, with no file on it.
    NoFile,
    /// The battery, with none read on this Mac.
    NoBattery,
    /// On, with nothing to show yet (a first reading to come).
    Nothing,
}

/// What a stand-in's button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    /// "Turn on": its helper on, here.
    TurnOn,
    /// "Allow": its helper on, macOS asking for the permission.
    Allow,
    /// "Settings": its helper's page.
    Settings,
    /// "Connect": its helper's page, where accounts are connected.
    Connect,
    /// "Remove": out of the pocket.
    Remove,
}

impl Why {
    /// The key of its words in the core strings.
    pub const fn words_key(self) -> &'static str {
        match self {
            Why::Off => "core.pocket.missing.off",
            Why::Allow => "core.pocket.missing.allow",
            Why::NoAccess => "core.pocket.missing.no_access",
            Why::NoAccount => "core.pocket.missing.no_account",
            Why::NoFile => "core.pocket.missing.no_file",
            Why::NoBattery => "core.pocket.missing.no_battery",
            Why::Nothing => "core.pocket.missing.nothing",
        }
    }
}

impl Fix {
    /// The key of its button's words in the core strings.
    pub const fn words_key(self) -> &'static str {
        match self {
            Fix::TurnOn => "core.pocket.fix.on",
            Fix::Allow => "core.pocket.fix.allow",
            Fix::Settings => "core.pocket.fix.settings",
            Fix::Connect => "core.pocket.fix.connect",
            Fix::Remove => "core.pocket.fix.remove",
        }
    }

    /// The key its button sends, for the card in `slot` of the profile in
    /// use.
    pub const fn key(self, slot: usize) -> ControlKey {
        match self {
            Fix::TurnOn | Fix::Allow => ControlKey::new(fix::ON),
            Fix::Settings | Fix::Connect => ControlKey::new(fix::SETTINGS),
            Fix::Remove => ControlKey::new(fix::REMOVE).item(slot as u32),
        }
    }
}

/// Why `module`'s card shows nothing while its module is as `state` says,
/// and what fixes it: never a card the user has to work out alone. Off,
/// its button turns it on (asking macOS when it needs a permission); on
/// without access, its page, where the permission is; on with nothing to
/// show, what fixes that for that helper: an account to connect, a
/// battery this Mac does not have (out of the pocket), else its page.
pub fn why_missing(module: &str, state: Missing) -> (Why, Fix) {
    match (state.on, state.permission, state.waiting) {
        (false, true, _) => (Why::Allow, Fix::Allow),
        (false, false, _) => (Why::Off, Fix::TurnOn),
        (true, _, true) => (Why::NoAccess, Fix::Settings),
        (true, _, false) => match module {
            "agents" => (Why::NoAccount, Fix::Connect),
            "shelf" => (Why::NoFile, Fix::Settings),
            "battery" => (Why::NoBattery, Fix::Remove),
            _ => (Why::Nothing, Fix::Settings),
        },
    }
}

/// The stand-in for `module`'s card `key`, titled `title`, in `slot` of
/// the profile in use, its module as `state` says: why it shows nothing,
/// in a line, and the one button that fixes it ([`why_missing`]). Calm:
/// nothing alarming, nothing urgent.
pub fn stand_in(
    module: &str,
    key: ControlKey,
    title: &str,
    state: Missing,
    slot: usize,
    tr: &Tr,
) -> Card {
    let (why, fix) = why_missing(module, state);
    Card {
        key,
        title: title.to_string(),
        reading: tr.with(why.words_key(), &[]),
        detail: None,
        tone: Tone::Calm,
        urgency: 0,
        actions: vec![CardAction::press(fix.key(slot), tr.get(fix.words_key()))],
        art: Default::default(),
    }
}

/// What the pocket shows now.
#[derive(Clone, Debug, PartialEq)]
pub struct Picked {
    /// The cards, row-major.
    pub shown: Vec<Shown>,
    /// Each card's place: column, row and size, in [`Picked::grid`].
    pub spots: Vec<(u8, u8, Size)>,
    /// The grid of the moment (the chat's rows and columns given to the
    /// cards while the brain is off).
    pub grid: Grid,
    /// The chat's tile, while the pocket shows it: its top left cell and
    /// its size.
    pub chat: Option<(u8, u8, Size)>,
    /// The cells nothing is drawn on, row-major.
    pub empty: Vec<At>,
    /// A fixed grid, or any grid while it is edited: its empty rows
    /// keep their room.
    pub keep_empty: bool,
    /// What the screen holds, as the pocket was drawn in it.
    pub room: Grid,
    /// Where the chat goes.
    pub ask: Ask,
    /// How each card of `shown` shows.
    pub looks: Vec<Shows>,
    /// The card whose panel opens with the pocket, among `shown`.
    pub open: Option<usize>,
    /// What [`pocket::solve`] said, for a page's preview.
    pub solved: Solved,
}

/// Every module's cards (`offered`, in registry order) in pocket order,
/// each card once, with its id.
fn ordered<'a>(offered: &'a [(&'static str, Vec<Card>)]) -> Vec<(CardId, &'static str, &'a Card)> {
    let mut modules: Vec<&(&'static str, Vec<Card>)> = offered.iter().collect();
    // Stable: modules of the same rank keep their registry order.
    modules.sort_by_key(|(module, _)| rank(module));
    let mut all: Vec<(CardId, &'static str, &'a Card)> = Vec::new();
    for (module, cards) in modules {
        for card in cards {
            let id = CardId::new(module, card.key);
            if all.iter().all(|(each, ..)| *each != id) {
                all.push((id, module, card));
            }
        }
    }
    all
}

/// What the pocket shows from `offered` (each module's cards, in registry
/// order) with `pocket`: the profile in use with `focus` on, the brain on
/// or off (`chat`), its grid within `room` (what the screen holds). In a
/// grid of two columns a card alone on the last row goes across both, as
/// the pocket always drew it (a lone card stays in one).
pub fn pick(
    offered: &[(&'static str, Vec<Card>)],
    pocket: &Pocket,
    chat: bool,
    focus: Option<&str>,
    room: Grid,
) -> Picked {
    let how = How {
        brain: chat,
        editing: false,
    };
    pick_how(offered, &[], pocket, how, focus, room)
}

/// As [`pick`], drawn `how` says: in the edit mode, the chat kept at its
/// place without the brain (a ghost there), a card not offered and a
/// choice with nothing to show at theirs, every row of the grid kept.
/// Outside it, a card not offered that has a stand-in among `stand_ins`
/// shows it at its place (it keeps its row); without one, its cells stay
/// empty.
pub fn pick_how(
    offered: &[(&'static str, Vec<Card>)],
    stand_ins: &[StandIn],
    pocket: &Pocket,
    how: How,
    focus: Option<&str>,
    room: Grid,
) -> Picked {
    let chat = how.brain;
    let profile = pocket.profile(focus);
    let mut all = ordered(offered);
    let offers: Vec<Offered> = all
        .iter()
        .map(|(id, _, card)| Offered {
            card: id,
            urgency: card.urgency,
        })
        .collect();
    let mut solved = pocket::solve(profile, room, &offers, how);
    // Outside the edit mode, each card not offered that has a stand-in
    // shows it at its place, as a card (its cells no longer empty).
    let standing = |card: &CardId| stand_ins.iter().find(|(id, ..)| id == card);
    if !how.editing {
        let (shown, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut solved.ghosts)
            .into_iter()
            .partition(|ghost| {
                matches!(ghost.source, Source::Chosen(_)) && standing(&ghost.card).is_some()
            });
        solved.ghosts = kept;
        for ghost in &shown {
            let span = place::Span::new(ghost.at(), ghost.size);
            solved.empty.retain(|at| !span.covers(*at));
        }
        solved.placed.extend(shown);
        solved.placed.sort_by_key(|p| (p.row, p.column));
        for (id, module, card) in stand_ins {
            all.push((id.clone(), module, card));
        }
    }
    let is_stand_in = |card: &CardId| !how.editing && standing(card).is_some();
    let placed = &solved.placed;
    let spots = solved.spots();
    let shown: Vec<Shown> = placed
        .iter()
        .filter_map(|p| {
            all.iter()
                .find(|(id, ..)| *id == p.card)
                .map(|(_, module, card)| (*module, (*card).clone()))
        })
        .collect();
    let open = profile
        .open
        .as_ref()
        .filter(|card| !is_stand_in(card))
        .and_then(|card| placed.iter().position(|p| p.card == *card));
    let looks = placed
        .iter()
        .filter(|p| all.iter().any(|(id, ..)| *id == p.card))
        .map(|p| {
            // Its own span: a card alone on the last row of two columns,
            // drawn across both, keeps the look of one cell, as always.
            let span = p.size.span();
            let stand_in = is_stand_in(&p.card);
            match p.source {
                Source::Chosen(slot) => {
                    profile
                        .slots
                        .get(slot)
                        .map_or_else(Shows::default, |slot| Shows {
                            lead: slot.lead,
                            icon: slot.icon,
                            // Quiet: no colour of its own.
                            tint: if stand_in { Tint::Plain } else { slot.tint },
                            span,
                            gauge: slot.gauge,
                            picked: false,
                            stand_in,
                        })
                }
                Source::Choice(_) => Shows {
                    span,
                    picked: true,
                    ..Shows::default()
                },
            }
        })
        .collect();
    let ask = profile.ask(chat);
    let tile = solved
        .chat
        .filter(|_| ask == Ask::Chat)
        .map(|(at, size)| (at.column, at.row, size));
    Picked {
        shown,
        spots,
        grid: solved.grid,
        chat: tile,
        empty: solved.empty.clone(),
        keep_empty: profile.mode == GridMode::Fixed || how.editing,
        room,
        ask,
        looks,
        open,
        solved,
    }
}

/// How the pocket shows with `profile` in use, a conversation held or
/// not (`chat`): its density, where it opens, where the chat goes.
pub fn look_of(profile: &Profile, chat: bool) -> PocketLook {
    PocketLook {
        compact: profile.density == Density::Compact,
        position: profile.position,
        ask: profile.ask(chat),
        ask_at: profile.ask_at,
    }
}

/// What the screen holds for the profile in use with `focus` on: the
/// columns of `room` (counted with the shortest card for a row) and as
/// many of its rows as the cards fit at their real heights (`holds`): a
/// row less while they would not, so the pocket never comes down over the
/// creature's head. Rows past the profile's own grid are measured with
/// cards in them (Wibble's choice in each free cell), so the pocket's
/// page and its edit mode say what growing it would draw. Never fewer than a row. The one count of the
/// screen's room: the pocket is drawn in it ([`draw`]) and its page says it.
pub fn room_held(
    offered: &[(&'static str, Vec<Card>)],
    pocket: &Pocket,
    chat: bool,
    focus: Option<&str>,
    room: Grid,
    holds: impl Fn(&Picked) -> bool,
) -> Grid {
    let how = How {
        brain: chat,
        editing: false,
    };
    room_held_how(offered, &[], pocket, how, focus, room, holds)
}

/// As [`room_held`], the pocket drawn `how` says (in the edit mode: its
/// ghosts and its empty rows counted), with `stand_ins` (measured as the
/// cards they are).
pub fn room_held_how(
    offered: &[(&'static str, Vec<Card>)],
    stand_ins: &[StandIn],
    pocket: &Pocket,
    how: How,
    focus: Option<&str>,
    room: Grid,
    holds: impl Fn(&Picked) -> bool,
) -> Grid {
    let pick = |pocket: &Pocket, grid: Grid| pick_how(offered, stand_ins, pocket, how, focus, grid);
    let own = pocket.profile(focus).grid.rows;
    let index = pocket.in_use(focus);
    let fits = |rows: u8| {
        let grid = Grid::any(room.columns, rows);
        if !holds(&pick(pocket, grid)) {
            return false;
        }
        if rows <= own {
            return true;
        }
        let mut taller = pocket.clone();
        let profile = &mut taller.profiles[index];
        profile.grid = Grid::chosen(profile.grid.columns, rows);
        place::fill_with_choices(profile);
        holds(&pick(&taller, grid))
    };
    // Four rows at most, or what a grid cut to the screen's columns
    // gives back as rows beside the creature.
    let given = pocket
        .profile(focus)
        .grid
        .cells()
        .div_ceil(usize::from(room.columns.max(1)));
    let most = room.rows.min(
        u8::try_from(given)
            .unwrap_or(u8::MAX)
            .max(*Grid::ROWS.end()),
    );
    let rows = (2..=most).rev().find(|&rows| fits(rows)).unwrap_or(1);
    Grid::any(room.columns, rows.min(room.rows))
}

/// Whether the cards `picked` fit the room the window last counted, at
/// their real heights (a card placed big or across with its module's
/// blocks, from `more`).
fn holds(
    window: &PocketWindow,
    picked: &Picked,
    more: &impl Fn(&'static str, ControlKey) -> Vec<Block>,
) -> bool {
    let looks = looks_of(picked);
    window.holds(
        &picked.shown,
        &spots_of(picked),
        &looks,
        &blocks_of(picked, &looks, more),
        board_of(picked),
    )
}

/// The blocks of each card `picked` shows placed big or across the grid
/// (`more`, asked of those only), none for the others.
fn blocks_of(
    picked: &Picked,
    looks: &[CardLook],
    more: &impl Fn(&'static str, ControlKey) -> Vec<Block>,
) -> Vec<Vec<Block>> {
    picked
        .shown
        .iter()
        .zip(looks)
        .map(|((module, card), look)| {
            if look.holds_more() && !look.stand_in {
                more(module, card.key)
            } else {
                Vec::new()
            }
        })
        .collect()
}

/// What the screen holds for the profile in use with `focus` on, the
/// pocket opening from the head at `head` in that profile's look (on the
/// screen in `visible`, else the head's): [`room_held`] as [`draw`] counts
/// it, for the pocket's page to say what the pocket will draw.
pub fn screen_room(
    window: &PocketWindow,
    offered: &[(&'static str, Vec<Card>)],
    pocket: &Pocket,
    chat: bool,
    focus: Option<&str>,
    head: NSPoint,
    visible: Option<NSRect>,
) -> Grid {
    let look = look_of(pocket.profile(focus), chat);
    let room = match visible {
        Some(visible) => window.room_in(look, head, visible),
        None => window.room(look, head),
    };
    room_held(
        offered,
        pocket,
        chat,
        focus,
        Grid::any(room.columns, room.rows),
        |picked| {
            window.holds_in(
                &room,
                &picked.shown,
                &spots_of(picked),
                &looks_of(picked),
                &[],
                board_of(picked),
            )
        },
    )
}

/// A tile's spot in the window's grid.
fn spot((column, row, size): (u8, u8, Size)) -> Spot {
    let (wide, tall) = size.span();
    Spot {
        column: usize::from(column),
        row: usize::from(row),
        wide: usize::from(wide),
        tall: usize::from(tall),
    }
}

/// Each card's spot in the window's grid.
fn spots_of(picked: &Picked) -> Vec<Spot> {
    picked.spots.iter().copied().map(spot).collect()
}

/// The grid the window lays the cards in: the chat's tile, the grid's
/// size, its empty rows kept in a fixed grid.
pub fn board_of(picked: &Picked) -> Board {
    Board {
        chat: picked.chat.map(spot),
        columns: usize::from(picked.grid.columns),
        rows: usize::from(picked.grid.rows),
        keep_empty: picked.keep_empty,
    }
}

/// Each card's look, from the slot that chose it and its module.
fn looks_of(picked: &Picked) -> Vec<CardLook> {
    picked
        .looks
        .iter()
        .zip(&picked.shown)
        .map(|(shows, (module, card))| CardLook {
            // The window sets it from its look.
            compact: false,
            lead: shows.lead,
            icon: if shows.picked {
                Some(Icon::Day)
            } else {
                shows.icon.then(|| icon_for(module, card))
            },
            tint: shows.tint,
            span: shows.span,
            hue: hue_of(module),
            no_gauge: !shows.gauge,
            stand_in: shows.stand_in,
        })
        .collect()
}

/// The pocket's window drawn from `offered` (each module's cards, in
/// registry order) with `pocket`, the brain on or off (`chat`), in what
/// the screen holds ([`room_held`]): its look first, then the room it has
/// (`room`, asked of the window once it has its look) and the rows its
/// cards hold there at their real heights, then the cards at their spots
/// and the chat's tile, each card with its look and its module's icon, a
/// card placed big or across the grid with its module's blocks (`more`,
/// asked of those only), and the panels of the modules shown (`panels`).
/// What it showed, for the card to open with it.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    window: &PocketWindow,
    offered: &[(&'static str, Vec<Card>)],
    pocket: &Pocket,
    chat: bool,
    focus: Option<&str>,
    room: impl FnOnce(&PocketWindow) -> (u8, u8),
    panels: impl FnOnce(&[Shown]) -> Vec<(&'static str, Panel)>,
    more: impl Fn(&'static str, ControlKey) -> Vec<Block>,
    send: &SendInput,
) -> Picked {
    draw_with(
        window,
        offered,
        &[],
        pocket,
        chat,
        focus,
        room,
        panels,
        more,
        send,
    )
}

/// As [`draw`], a card the pocket holds that its module does not offer
/// shown by its stand-in among `stand_ins` ([`stand_in`]), outside the
/// edit mode.
#[allow(clippy::too_many_arguments)]
pub fn draw_with(
    window: &PocketWindow,
    offered: &[(&'static str, Vec<Card>)],
    stand_ins: &[StandIn],
    pocket: &Pocket,
    chat: bool,
    focus: Option<&str>,
    room: impl FnOnce(&PocketWindow) -> (u8, u8),
    panels: impl FnOnce(&[Shown]) -> Vec<(&'static str, Panel)>,
    more: impl Fn(&'static str, ControlKey) -> Vec<Block>,
    send: &SendInput,
) -> Picked {
    window.set_look(look_of(pocket.profile(focus), chat));
    let (columns, rows) = room(window);
    let how = How {
        brain: chat,
        editing: window.is_editing(),
    };
    let held = room_held_how(
        offered,
        stand_ins,
        pocket,
        how,
        focus,
        Grid::any(columns, rows),
        |picked| holds(window, picked, &more),
    );
    let picked = pick_how(offered, stand_ins, pocket, how, focus, held);
    // A stand-in has no panel: its button is what it offers.
    let panels: Vec<(&'static str, Panel)> = {
        let real: Vec<Shown> = picked
            .shown
            .iter()
            .zip(&picked.looks)
            .filter(|(_, shows)| !shows.stand_in)
            .map(|(shown, _)| shown.clone())
            .collect();
        panels(&real)
    };
    let looks = looks_of(&picked);
    let blocks = blocks_of(&picked, &looks, &more);
    // A text first among the blocks reads in full what the detail line
    // says in short: no line twice.
    let shown: Vec<Shown> = picked
        .shown
        .iter()
        .zip(&blocks)
        .map(|((module, card), blocks)| {
            let mut card = card.clone();
            if matches!(blocks.first(), Some(Block::Say(_))) {
                card.detail = None;
            }
            (*module, card)
        })
        .collect();
    window.render_in(
        &shown,
        &spots_of(&picked),
        &looks,
        &blocks,
        board_of(&picked),
        &panels,
        send,
    );
    picked
}

/// Every card offered now (`offered`, each module's cards in registry
/// order), in pocket order, for the pocket's editor.
pub(crate) fn offers(offered: &[(&'static str, Vec<Card>)]) -> Vec<Offer> {
    ordered(offered)
        .into_iter()
        .map(|(card, _, given)| Offer {
            card,
            title: given.title.clone(),
            reading: given.reading.clone(),
            urgency: given.urgency,
        })
        .collect()
}

/// `modules` (in registry order) in pocket order: the [`RANK`] first.
pub(crate) fn in_pocket_order<T>(mut modules: Vec<(&'static str, T)>) -> Vec<(&'static str, T)> {
    modules.sort_by_key(|(module, _)| rank(module));
    modules
}

/// Whether a module whose sections are `sections` is on: its first main
/// switch, or on when it has none.
pub(crate) fn is_on(sections: &[Section]) -> bool {
    sections
        .iter()
        .find_map(Section::main_switch)
        .is_none_or(|(_, on)| on)
}

/// The cards `inputs` add to a pocket one by one ([`pocket::PocketEdit::AddCard`],
/// [`pocket::PocketEdit::Put`]): the only ones whose module a new setup turns on.
/// A pocket copied, reset or restored brings cards too, but the user did
/// not ask for them.
pub(crate) fn cards_asked<'a>(inputs: impl IntoIterator<Item = &'a Input>) -> Vec<CardId> {
    use pocket::PocketEdit as E;
    inputs
        .into_iter()
        .filter_map(|input| match E::from_input(input) {
            Some(E::AddCard(_, card, _) | E::Put { card, .. }) => Some(card),
            _ => None,
        })
        .filter(|card| card.tile() == pocket::Tile::Card)
        .collect()
}

/// Whether the pocket's shortcut starts off, from the settings saved
/// (`creature`'s and `brain`'s values): while the pocket was never saved,
/// the keys were the brain's, registered only with the brain on and its
/// shortcut on; anyone else keeps them free (`Some(false)`). `None` once
/// the pocket is saved, or when the brain held them.
pub(crate) fn first_shortcut(
    creature: &serde_json::Value,
    brain: &serde_json::Value,
) -> Option<bool> {
    let saved = creature.get("pocket").is_some_and(|p| !p.is_null());
    if saved {
        return None;
    }
    let flag = |key: &str, default: bool| {
        brain
            .get(key)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(default)
    };
    let held = flag("on", false) && flag("shortcut", true);
    (!held).then_some(false)
}

/// What turns a module on, from its sections: its first main switch, when
/// it is off.
pub(crate) fn switch_on(sections: &[Section]) -> Option<Input> {
    let (key, on) = sections.iter().find_map(Section::main_switch)?;
    (!on).then_some(Input {
        key,
        value: Value::Set(true),
    })
}

#[cfg(test)]
mod tests {
    /// The pocket of three tiles "Wibble's choice" and the one for what
    /// matters now, as an older Wibble had it (in today's shape).
    fn of_choices() -> Pocket {
        let mut pocket = Pocket::default();
        pocket.profiles[0] = crate::module::pocket::Profile {
            v: crate::module::pocket::Profile::VERSION,
            ..crate::module::pocket::Profile::first_then("everyday")
        };
        pocket
    }

    use super::*;
    use crate::module::pocket::{PocketEdit, Profile};
    use crate::module::{CardAction, Control, ControlKey, Page, Tone};

    fn card(key: &'static str, urgency: u8) -> Card {
        Card {
            art: Default::default(),
            key: ControlKey::new(key),
            title: key.to_string(),
            reading: String::new(),
            detail: None,
            tone: Tone::Calm,
            urgency,
            actions: Vec::new(),
        }
    }

    /// "module/key" of each card shown.
    fn names(picked: &Picked) -> Vec<String> {
        picked
            .shown
            .iter()
            .map(|(module, card)| format!("{module}/{}", card.key.id))
            .collect()
    }

    /// Three modules, seven cards; `cpu`, `timer` and `alarm` want the free place.
    fn offered() -> Vec<(&'static str, Vec<Card>)> {
        vec![
            ("creature", Vec::new()),
            ("battery", vec![card("battery", 0)]),
            (
                "system",
                vec![
                    card("cpu", 1),
                    card("memory", 0),
                    card("disk", 0),
                    card("fans", 0),
                ],
            ),
            ("alarms", vec![card("timer", 3), card("alarm", 3)]),
        ]
    }

    /// The pocket of a user from before profiles: `count` cards, `suggest`.
    fn old(count: usize, suggest: bool) -> Pocket {
        Pocket::migrated(count, suggest)
    }

    const ROOMY: Grid = Grid::any(9, 9);

    fn pick_old(offered: &[(&'static str, Vec<Card>)], count: usize, suggest: bool) -> Picked {
        pick(offered, &old(count, suggest), false, None, ROOMY)
    }

    #[test]
    fn edited_the_pocket_keeps_every_row_its_ghosts_and_the_chat_without_the_brain() {
        use crate::module::pocket::{At, Slot};
        let profile = Profile {
            id: "p".into(),
            grid: Grid::any(3, 2),
            slots: vec![
                Slot::at(
                    CardId::parse("battery/battery").unwrap(),
                    At::new(0, 0),
                    Size::ONE,
                ),
                Slot::at(
                    CardId::parse("music/music").unwrap(),
                    At::new(1, 0),
                    Size::ONE,
                ),
                Slot::at(CardId::chat(), At::new(0, 1), Size::new(2, 1)),
            ],
            ..Profile::default()
        };
        let pocket = Pocket {
            active: "p".into(),
            profiles: vec![profile],
            ..of_choices()
        };
        let how = |editing| How {
            brain: false,
            editing,
        };
        let shown = pick_how(&offered(), &[], &pocket, how(false), None, ROOMY);
        assert!(!shown.keep_empty);
        // Without a stand-in, the card not offered leaves its cell empty.
        assert_eq!(names(&shown), ["battery/battery"]);
        assert!(shown.solved.empty.contains(&At::new(1, 0)));
        let edited = pick_how(&offered(), &[], &pocket, how(true), None, ROOMY);
        assert!(edited.keep_empty, "every row kept while it is edited");
        assert_eq!(edited.room, ROOMY);
        assert_eq!(names(&edited), ["battery/battery"]);
        // The card whose module is not there, a ghost at its place.
        assert_eq!(edited.solved.ghosts.len(), 1);
        assert_eq!(edited.solved.ghosts[0].at(), At::new(1, 0));
        // The chat without the brain: kept at its place, not drawn.
        assert_eq!(edited.solved.chat, Some((At::new(0, 1), Size::new(2, 1))));
        assert_eq!(edited.chat, None);
        assert_eq!(edited.solved.grid, Grid::any(3, 2));
    }

    #[test]
    fn the_cards_come_in_registry_order_up_to_the_count() {
        let shown = pick_old(&offered(), 4, false);
        assert_eq!(
            names(&shown),
            [
                "battery/battery",
                "system/cpu",
                "system/memory",
                "system/disk"
            ]
        );
        assert_eq!(pick_old(&offered(), 2, false).shown.len(), 2);
        assert_eq!(pick_old(&offered(), 3, false).shown.len(), 3);
        assert_eq!(pick_old(&offered(), 6, false).shown.len(), 6);
    }

    #[test]
    fn the_last_place_goes_to_the_most_urgent_card_not_shown() {
        let shown = pick_old(&offered(), 4, true);
        // `cpu` is shown already; `timer` and `alarm` tie, the first wins.
        assert_eq!(
            names(&shown),
            [
                "battery/battery",
                "system/cpu",
                "system/memory",
                "alarms/timer"
            ]
        );
        let shown = pick_old(&offered(), 2, true);
        assert_eq!(names(&shown), ["battery/battery", "alarms/timer"]);
        let shown = pick_old(&offered(), 3, true);
        assert_eq!(
            names(&shown),
            ["battery/battery", "system/cpu", "alarms/timer"]
        );
    }

    #[test]
    fn with_nothing_urgent_left_the_last_place_follows_the_order() {
        let mut calm = offered();
        calm.pop();
        let shown = pick_old(&calm, 3, true);
        // `cpu` is urgent but would be shown anyway: the order stands.
        assert_eq!(
            names(&shown),
            ["battery/battery", "system/cpu", "system/memory"]
        );
        assert_eq!(
            names(&pick_old(&calm, 3, true)),
            names(&pick_old(&calm, 3, false))
        );
    }

    #[test]
    fn fewer_cards_than_places_are_all_shown_in_order() {
        let few = vec![
            ("battery", vec![card("battery", 0)]),
            ("alarms", vec![card("timer", 9)]),
        ];
        for suggest in [true, false] {
            assert_eq!(
                names(&pick_old(&few, 4, suggest)),
                ["battery/battery", "alarms/timer"]
            );
        }
        assert!(
            pick_old(&[("creature", Vec::new())], 4, true)
                .shown
                .is_empty()
        );
        assert!(pick_old(&[], 4, true).shown.is_empty());
    }

    #[test]
    fn a_card_keeps_what_its_module_said() {
        let action = CardAction::switch(ControlKey::new("awake"), "Keep awake".to_string(), true);
        let mine = Card {
            reading: "On".to_string(),
            detail: Some("until you turn it off".to_string()),
            tone: Tone::Active,
            actions: vec![action],
            ..card("awake", 0)
        };
        let picked = pick(
            &[("keep_awake", vec![mine.clone()])],
            &of_choices(),
            false,
            None,
            ROOMY,
        );
        assert_eq!(picked.shown, vec![("keep_awake", mine)]);
    }

    #[test]
    fn ranked_modules_come_first_whatever_the_registry_order() {
        let offered = vec![
            ("battery", vec![card("battery", 0)]),
            ("music", vec![card("song", 0)]),
            ("timer", vec![card("timer", 0)]),
            ("system", vec![card("cpu", 0)]),
        ];
        assert_eq!(
            names(&pick_old(&offered, 4, false)),
            ["timer/timer", "battery/battery", "system/cpu", "music/song"]
        );
    }

    #[test]
    fn the_default_pocket_is_the_one_it_always_was() {
        let picked = pick(&offered(), &of_choices(), false, None, ROOMY);
        assert_eq!(names(&picked), names(&pick_old(&offered(), 4, true)));
        assert_eq!(picked.grid, Grid::any(2, 2));
        assert_eq!(
            picked.spots,
            [
                (0, 0, Size::ONE),
                (1, 0, Size::ONE),
                (0, 1, Size::ONE),
                (1, 1, Size::ONE)
            ]
        );
        assert_eq!((picked.ask, picked.open), (Ask::None, None));
        assert_eq!(
            pick(&offered(), &of_choices(), true, None, ROOMY).ask,
            Ask::Field
        );
    }

    #[test]
    fn a_lone_last_card_of_two_columns_goes_across_both() {
        let picked = pick_old(&offered(), 3, false);
        assert_eq!(picked.spots[2], (0, 1, Size::WIDE));
        let one = pick_old(&[("battery", vec![card("battery", 0)])], 4, false);
        // A lone card, as it always was, takes one column.
        assert_eq!(one.spots, [(0, 0, Size::ONE)]);
    }

    #[test]
    fn the_cards_chosen_come_first_and_the_card_to_open_is_found() {
        let mut pocket = of_choices();
        for edit in [
            PocketEdit::AddCard(0, CardId("alarms/alarm".into()), Size::ONE),
            PocketEdit::AddCard(0, CardId("system/fans".into()), Size::ONE),
            PocketEdit::Open(0, CardId::parse("system/fans")),
        ] {
            assert!(edit.apply(&mut pocket));
        }
        let picked = pick(&offered(), &pocket, false, None, ROOMY);
        assert_eq!(
            names(&picked),
            [
                "alarms/alarm",
                "system/fans",
                "battery/battery",
                "alarms/timer"
            ]
        );
        assert_eq!(picked.open, Some(1));
    }

    /// The everyday pocket in a grid `columns` by `rows`, each cell
    /// Wibble's choice, as the pocket used to fill them.
    fn filled(columns: u8, rows: u8) -> Pocket {
        let mut pocket = of_choices();
        PocketEdit::Grid(0, Grid::any(columns, rows)).apply(&mut pocket);
        place::fill_with_choices(&mut pocket.profiles[0]);
        pocket
    }

    #[test]
    fn the_screen_and_the_chat_shape_the_grid() {
        let mut pocket = filled(4, 3);
        assert_eq!(pick(&offered(), &pocket, false, None, ROOMY).shown.len(), 7);
        let small = pick(&offered(), &pocket, false, None, Grid::any(2, 1));
        assert_eq!((small.grid, small.shown.len()), (Grid::any(2, 1), 2));
        // The chat on top: a tile three by two, the cards in the row
        // under it, all in one grid.
        PocketEdit::Template(0, "chat_top").apply(&mut pocket);
        let top = pick(&offered(), &pocket, true, None, ROOMY);
        assert_eq!((top.grid, top.ask), (Grid::any(3, 3), Ask::Chat));
        assert_eq!(top.chat, Some((0, 0, Size::new(3, 2))));
        assert!(top.spots.iter().all(|&(_, row, _)| row == 2));
        let board = board_of(&top);
        assert_eq!((board.columns, board.rows), (3, 3));
        assert_eq!(
            board.chat,
            Some(Spot {
                column: 0,
                row: 0,
                wide: 3,
                tall: 2
            })
        );
        assert_eq!(look_of(&pocket.profiles[0], true).ask, Ask::Chat);
        // Without the brain, the chat's rows given back to the cards.
        let off = pick(&offered(), &pocket, false, None, ROOMY);
        assert_eq!((off.grid, off.ask), (Grid::any(3, 1), Ask::None));
        assert_eq!((off.shown.len(), off.chat), (3, None));
        assert_eq!(look_of(&pocket.profiles[0], false).ask, Ask::None);
    }

    #[test]
    fn real_cards_taller_than_the_room_counts_take_a_row_less() {
        use crate::ui::pocket::layout::{self, Cells};
        // The atlas's small screen: a 4 x 3 pocket where the screen was
        // said to hold 3 x 2 cards of the shortest height (88 points),
        // 260 points for the cards. Real cards are about 135 tall.
        let mut pocket = filled(4, 3);
        let fits = |tall: f64| {
            move |picked: &Picked| {
                let spots = spots_of(picked);
                let heights = vec![tall; spots.len()];
                layout::holds(
                    &spots,
                    &heights,
                    Cells::COMFORTABLE,
                    layout::Shape::default(),
                    260.0,
                )
            }
        };
        let held = |tall: f64, pocket: &Pocket| {
            room_held(&offered(), pocket, false, None, Grid::any(3, 2), fits(tall))
        };
        assert_eq!(held(88.0, &pocket), Grid::any(3, 2));
        assert_eq!(
            pick(&offered(), &pocket, false, None, held(88.0, &pocket))
                .shown
                .len(),
            6
        );
        let real = held(135.0, &pocket);
        assert_eq!(real, Grid::any(3, 1));
        assert_eq!(
            pick(&offered(), &pocket, false, None, real).grid,
            Grid::any(3, 1)
        );
        // Never fewer than a row, however tall.
        assert_eq!(held(900.0, &pocket).rows, 1);
        // A grid of one row says what two would hold: the page tells the
        // screen holds one, as the pocket would draw a grid of two.
        PocketEdit::Grid(0, Grid::any(3, 1)).apply(&mut pocket);
        assert_eq!(held(135.0, &pocket), Grid::any(3, 1));
        assert_eq!(held(88.0, &pocket), Grid::any(3, 2));
    }

    #[test]
    fn a_chosen_card_shows_as_its_slot_says_and_the_others_as_always() {
        let mut pocket = of_choices();
        for edit in [
            PocketEdit::AddCard(0, CardId("alarms/alarm".into()), Size::ONE),
            PocketEdit::LeadOf {
                profile: 0,
                slot: 0,
                lead: Lead::Words,
            },
            PocketEdit::IconOf {
                profile: 0,
                slot: 0,
                icon: false,
            },
            PocketEdit::TintOf {
                profile: 0,
                slot: 0,
                tint: Tint::Moss,
            },
        ] {
            assert!(edit.apply(&mut pocket), "{edit:?}");
        }
        let picked = pick(&offered(), &pocket, false, None, ROOMY);
        assert_eq!(picked.looks.len(), picked.shown.len());
        assert_eq!(
            picked.looks[0],
            Shows {
                lead: Lead::Words,
                icon: false,
                tint: Tint::Moss,
                span: (1, 1),
                gauge: true,
                picked: false,
                stand_in: false,
            }
        );
        assert!(picked.looks[1..].iter().all(|look| *look
            == Shows {
                picked: true,
                ..Shows::default()
            }));
        assert_eq!(icon_of("battery"), Icon::Battery);
        assert_eq!(icon_of("unknown"), Icon::Day);
    }

    #[test]
    fn the_focus_on_picks_the_profile_it_names() {
        let mut pocket = of_choices();
        PocketEdit::FollowFocus(true).apply(&mut pocket);
        let work: &Profile = &pocket.profiles[1];
        assert_eq!(work.id, "work");
        let picked = pick(&offered(), &pocket, false, Some("work"), ROOMY);
        assert_eq!(picked.grid, Grid::any(3, 2));
    }

    #[test]
    fn a_module_off_is_turned_on_by_its_main_switch() {
        let on = ControlKey::new("on");
        let section = |state: bool| {
            Section::new(
                Page::Services,
                "",
                vec![Control::Switch {
                    key: on,
                    title: String::new(),
                    on: state,
                    about: None,
                }],
            )
            .with_main(on)
        };
        assert_eq!(
            switch_on(&[section(false)]),
            Some(Input {
                key: on,
                value: Value::Set(true)
            })
        );
        assert_eq!(switch_on(&[section(true)]), None);
        assert_eq!(switch_on(&[]), None);
    }

    #[test]
    fn a_pocket_never_saved_takes_the_keys_only_from_the_brain_that_had_them() {
        use serde_json::json;
        let fresh = json!({});
        assert_eq!(first_shortcut(&fresh, &json!(null)), Some(false));
        assert_eq!(first_shortcut(&fresh, &json!({"on": false})), Some(false));
        let cut = json!({"on": true, "shortcut": false});
        assert_eq!(first_shortcut(&fresh, &cut), Some(false));
        // The brain on with its shortcut (on by default): kept.
        assert_eq!(first_shortcut(&fresh, &json!({"on": true})), None);
        // Saved once: the user's own choice.
        let saved = json!({"pocket": {"shortcut": {"on": true}}});
        assert_eq!(first_shortcut(&saved, &fresh), None);
        assert_eq!(
            first_shortcut(&json!({"pocket": null}), &fresh),
            Some(false)
        );
    }

    #[test]
    fn only_a_card_added_by_hand_turns_its_module_on() {
        let agenda = CardId::new("agenda", ControlKey::new("agenda"));
        let inputs = [
            PocketEdit::AddProfile("Desk".to_string()).input(),
            PocketEdit::ResetProfile(1).input(),
            PocketEdit::AddCard(0, agenda.clone(), Size::ONE).input(),
            PocketEdit::Activate(2).input(),
        ];
        assert_eq!(cards_asked(&inputs), [agenda]);
        assert!(cards_asked(&inputs[..2]).is_empty());
    }

    fn tr(lang: crate::i18n::Lang) -> Tr {
        Tr::new(lang, &[&crate::i18n::core::STRINGS])
    }

    /// A pocket of `battery/battery`, then `music/music` beside it, then
    /// `disk/disk` alone on a row of its own, in a grid of two by two.
    fn three_cards() -> Pocket {
        use crate::module::pocket::{At, Slot};
        let profile = Profile {
            id: "p".into(),
            grid: Grid::any(2, 2),
            slots: vec![
                Slot::at(
                    CardId::parse("battery/battery").unwrap(),
                    At::new(0, 0),
                    Size::ONE,
                ),
                Slot::at(
                    CardId::parse("music/music").unwrap(),
                    At::new(1, 0),
                    Size::ONE,
                ),
                Slot::at(
                    CardId::parse("disk/disk").unwrap(),
                    At::new(0, 1),
                    Size::ONE,
                ),
            ],
            ..Profile::default()
        };
        Pocket {
            active: "p".into(),
            profiles: vec![profile],
            ..Pocket::default()
        }
    }

    fn standing(id: &str, module: &'static str, key: &'static str, slot: usize) -> StandIn {
        let card = stand_in(
            module,
            ControlKey::new(key),
            key,
            Missing::default(),
            slot,
            &tr(crate::i18n::Lang::En),
        );
        (CardId::parse(id).unwrap(), module, card)
    }

    #[test]
    fn a_card_not_offered_shows_its_stand_in_at_its_place_and_keeps_its_row() {
        use crate::module::pocket::At;
        let pocket = three_cards();
        let how = How {
            brain: false,
            editing: false,
        };
        let offered = vec![("battery", vec![card("battery", 0)])];
        // Without stand-ins: the disk's row holds nothing.
        let bare = pick_how(&offered, &[], &pocket, how, None, ROOMY);
        assert_eq!(names(&bare), ["battery/battery"]);
        // With them: each at its place, its row kept, its look quiet.
        let stand_ins = [
            standing("music/music", "music", "music", 1),
            standing("disk/disk", "disk", "disk", 2),
        ];
        let picked = pick_how(&offered, &stand_ins, &pocket, how, None, ROOMY);
        assert_eq!(
            names(&picked),
            ["battery/battery", "music/music", "disk/disk"]
        );
        let places: Vec<(u8, u8)> = picked.spots.iter().map(|&(c, r, _)| (c, r)).collect();
        assert_eq!(places, [(0, 0), (1, 0), (0, 1)]);
        let quiet: Vec<bool> = picked.looks.iter().map(|l| l.stand_in).collect();
        assert_eq!(quiet, [false, true, true]);
        assert_eq!(picked.solved.empty, [At::new(1, 1)]);
        // In the edit mode the editor draws its own ghosts instead.
        let editing = How {
            brain: false,
            editing: true,
        };
        let edited = pick_how(&offered, &stand_ins, &pocket, editing, None, ROOMY);
        assert_eq!(names(&edited), ["battery/battery"]);
        assert_eq!(edited.solved.ghosts.len(), 2);
    }

    #[test]
    fn a_stand_in_never_takes_the_place_of_wibbles_choice() {
        // Only choices: a stand-in is for a card the pocket holds, never
        // a card for a choice to pick.
        let pocket = filled(2, 2);
        let offered = vec![("battery", vec![card("battery", 0)])];
        let stand_ins = [standing("disk/disk", "disk", "disk", 0)];
        let how = How {
            brain: false,
            editing: false,
        };
        let picked = pick_how(&offered, &stand_ins, &pocket, how, None, ROOMY);
        assert_eq!(names(&picked), ["battery/battery"]);
        assert!(picked.looks.iter().all(|l| !l.stand_in));
    }

    #[test]
    fn why_a_card_shows_nothing_and_what_fixes_it() {
        let off = Missing::default();
        let asks = Missing {
            permission: true,
            ..off
        };
        let on = Missing { on: true, ..off };
        let refused = Missing {
            waiting: true,
            permission: true,
            ..on
        };
        assert_eq!(why_missing("disk", off), (Why::Off, Fix::TurnOn));
        assert_eq!(why_missing("agenda", asks), (Why::Allow, Fix::Allow));
        assert_eq!(
            why_missing("agenda", refused),
            (Why::NoAccess, Fix::Settings)
        );
        assert_eq!(why_missing("agents", on), (Why::NoAccount, Fix::Connect));
        assert_eq!(why_missing("shelf", on), (Why::NoFile, Fix::Settings));
        assert_eq!(why_missing("battery", on), (Why::NoBattery, Fix::Remove));
        for module in ["network", "system", "disk"] {
            assert_eq!(why_missing(module, on), (Why::Nothing, Fix::Settings));
        }
        // Off comes first, whatever the module would have to show.
        assert_eq!(why_missing("agents", off), (Why::Off, Fix::TurnOn));
    }

    #[test]
    fn every_stand_in_has_one_button_that_fixes_it_in_both_languages() {
        use crate::i18n::Lang;
        let states = [
            Missing::default(),
            Missing {
                permission: true,
                ..Missing::default()
            },
            Missing {
                on: true,
                ..Missing::default()
            },
            Missing {
                on: true,
                permission: true,
                waiting: true,
            },
        ];
        for lang in [Lang::En, Lang::Fr] {
            let tr = tr(lang);
            for module in ["agents", "battery", "disk", "shelf", "agenda", "network"] {
                for state in states {
                    let card = stand_in(module, ControlKey::new("k"), "T", state, 3, &tr);
                    assert_eq!(card.actions.len(), 1, "{module} {state:?}");
                    let action = &card.actions[0];
                    assert!(fix::is_fix(action.key.id), "{module} {state:?}");
                    for text in [action.title.as_str(), card.reading.as_str()] {
                        assert!(!text.starts_with("core."), "{lang:?}: {text}");
                        assert!(!text.contains('\u{2014}'), "{text}");
                    }
                    assert_eq!((card.tone, card.urgency), (Tone::Calm, 0));
                }
            }
        }
        // Remove names the slot it takes out.
        let on = Missing {
            on: true,
            ..Missing::default()
        };
        let battery = stand_in("battery", ControlKey::new("k"), "T", on, 3, &tr(Lang::En));
        assert_eq!(battery.actions[0].key, ControlKey::new(fix::REMOVE).item(3));
    }
}
