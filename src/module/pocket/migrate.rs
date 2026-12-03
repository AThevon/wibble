//! A pocket saved before its tiles had places, read into the model of
//! now, data only (nothing of what the modules offer is known here): each
//! profile looks as it did, everything offered.
//!
//! Before, a profile kept its cards in order, without places; the solver
//! put each at the first place its span fit, the free cells took the other
//! cards in pocket order (`fill`), at most `limit` of them, and one cell
//! was kept for what matters now (`dynamic`); the chat, with the brain on,
//! went beside the cards as one of eight `arrangement`s shaping their
//! grid. Read now: the cards at the places that solver gave them (the
//! cell for what matters now kept, as it was with something urgent), each
//! free cell it filled a tile "Wibble's choice", the cell for what matters
//! now that tile kept for it ([`Slot::urgent`], and [`Slot::only_urgent`]
//! when nothing filled the free cells), the chat a tile of two columns
//! where its arrangement put it, the grid around them all. A card the old
//! grid had no room for (or past the limit) is left out, as it was not
//! shown. With the chat, what the pocket showed without the brain and the
//! arrangement had no room for (cards chosen, cells filled) is kept
//! without a place: without the brain it takes the room the chat gives
//! back. In a grid of two columns, a last card alone on its row is two
//! wide, as it was drawn. The profile is marked `"v": 2` and saved so
//! from then on; the old fields are never saved again.
//!
//! Known differences, with everything offered the same cards at the same
//! cells: a card chosen that its module does not offer now leaves its
//! cells empty, where the next card used to move up; the chat is two
//! columns wide (402 points comfortable, 336 compact) where it was 320 to
//! 420; a cell for what matters now put over the cards chosen keeps them
//! around it even while nothing presses; and with the brain off, a pocket
//! holding the chat shows the cards it showed then, but those beside the
//! chat stay where they were and the others come after them.
//!
//! Until the pocket's window lays the chat as a tile, [`arrangement_of`]
//! tells it which of the old arrangements the chat's tile makes.

use serde::{Deserialize, Deserializer};

use super::{At, CardId, Density, Grid, GridMode, Position, Profile, Size, Slot, Tile};

/// Where the chat goes, for [`Arrangement::ChatCenter`]'s cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sides {
    Left,
    Right,
    Both,
}

/// How the pocket shared its room between the cards and the chat before
/// the chat was a tile: saved by a pocket of then, and how the pocket's
/// window still places the chat ([`arrangement_of`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Arrangement {
    /// The cards in their grid.
    #[default]
    CardsOnly,
    /// The chat in the middle, the cards in a column on one side or both.
    ChatCenter { cards: Sides },
    /// The chat on top, a row of cards under it.
    ChatTop,
    /// The chat alone.
    ChatOnly,
    /// The cards on the left, the chat on the right.
    CardsLeftChatRight,
    /// The chat on the left, the cards on the right.
    ChatLeftCardsRight,
}

impl Arrangement {
    /// Every value, as they were saved.
    pub const ALL: [Arrangement; 8] = [
        Arrangement::CardsOnly,
        Arrangement::ChatCenter { cards: Sides::Left },
        Arrangement::ChatCenter {
            cards: Sides::Right,
        },
        Arrangement::ChatCenter { cards: Sides::Both },
        Arrangement::ChatTop,
        Arrangement::ChatOnly,
        Arrangement::CardsLeftChatRight,
        Arrangement::ChatLeftCardsRight,
    ];
    const CODES: [&'static str; 8] = [
        "cards_only",
        "chat_center_left",
        "chat_center_right",
        "chat_center_both",
        "chat_top",
        "chat_only",
        "cards_left_chat_right",
        "chat_left_cards_right",
    ];

    /// How it was saved.
    pub fn code(self) -> &'static str {
        let at = Self::ALL.iter().position(|a| *a == self).unwrap_or(0);
        Self::CODES[at]
    }

    /// The value saved as `code` (any case, spaces around).
    pub fn from_code(code: &str) -> Option<Arrangement> {
        let code = code.trim();
        Self::CODES
            .iter()
            .position(|each| each.eq_ignore_ascii_case(code))
            .map(|at| Self::ALL[at])
    }

    /// Whether it shows the chat.
    pub fn has_chat(self) -> bool {
        self != Arrangement::CardsOnly
    }
}

impl<'de> Deserialize<'de> for Arrangement {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(input)?;
        Ok(value
            .as_str()
            .and_then(Arrangement::from_code)
            .unwrap_or_default())
    }
}

/// The arrangement the chat's tile of `profile` makes, while a
/// conversation is held (`brain`): its cards alone without one; the chat
/// alone, across the top, at the left or the right edge (a column of
/// cards beside it, or a grid), else between the cards.
pub fn arrangement_of(profile: &Profile, brain: bool) -> Arrangement {
    let chat = profile
        .chat()
        .and_then(|i| profile.slots[i].at.map(|at| (at, profile.slots[i].size)));
    let Some((at, size)) = chat.filter(|_| brain) else {
        return Arrangement::CardsOnly;
    };
    let others = profile
        .slots
        .iter()
        .any(|s| s.tile() != Tile::Chat && s.at.is_some());
    let columns = profile.grid.columns;
    if !others {
        Arrangement::ChatOnly
    } else if at.column == 0 && size.columns >= columns {
        Arrangement::ChatTop
    } else if at.column == 0 {
        match columns - size.columns {
            1 => Arrangement::ChatCenter {
                cards: Sides::Right,
            },
            _ => Arrangement::ChatLeftCardsRight,
        }
    } else if at.column + size.columns >= columns {
        match at.column {
            1 => Arrangement::ChatCenter { cards: Sides::Left },
            _ => Arrangement::CardsLeftChatRight,
        }
    } else {
        Arrangement::ChatCenter { cards: Sides::Both }
    }
}

/// The cell kept for what matters now, as it was saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(default)]
struct Dynamic {
    on: bool,
    /// Row-major in the grid chosen; `None`: the last one.
    cell: Option<u8>,
    urgency: u8,
}

impl Default for Dynamic {
    fn default() -> Self {
        Self {
            on: true,
            cell: None,
            urgency: 1,
        }
    }
}

/// A grid as it was chosen then: 2 to 4 columns by 1 to 3 rows.
fn old_grid<'de, D: Deserializer<'de>>(input: D) -> Result<Grid, D::Error> {
    let value = serde_json::Value::deserialize(input)?;
    let read = value.as_str().and_then(|code| {
        let code = code.trim().to_ascii_lowercase().replace('×', "x");
        let (columns, rows) = code.split_once('x')?;
        let columns: u8 = columns.trim().parse().ok()?;
        let rows: u8 = rows.trim().parse().ok()?;
        Some(Grid::any(columns.clamp(2, 4), rows.clamp(1, 3)))
    });
    Ok(read.unwrap_or_default())
}

/// A profile as it was saved before tiles had places.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(default)]
struct Old {
    id: String,
    name: String,
    arrangement: Arrangement,
    #[serde(deserialize_with = "old_grid")]
    grid: Grid,
    density: Density,
    position: Position,
    slots: Vec<Slot>,
    fill: bool,
    limit: Option<u8>,
    ask_field: bool,
    dynamic: Dynamic,
    open: Option<CardId>,
    focus: Vec<String>,
}

impl Default for Old {
    /// The pocket as it always was: four cards in two rows of two, filled
    /// in pocket order, the last cell for what matters now.
    fn default() -> Self {
        Self {
            id: "everyday".to_string(),
            name: String::new(),
            arrangement: Arrangement::CardsOnly,
            grid: Grid::any(2, 2),
            density: Density::default(),
            position: Position::default(),
            slots: Vec::new(),
            fill: true,
            limit: None,
            ask_field: true,
            dynamic: Dynamic::default(),
            open: None,
            focus: Vec::new(),
        }
    }
}

/// A profile saved before tiles had places (no `"v"`), read now; `None`
/// when it cannot be read.
pub fn profile(value: serde_json::Value) -> Option<Profile> {
    let old: Old = serde_json::from_value(value).ok()?;
    Some(from_old(old))
}

/// The first profile of a user from before profiles: `cards` places (2
/// to 6) in two columns, an odd count kept as a limit, the last place for
/// what matters now when `suggest` was on.
pub fn before_profiles(cards: usize, suggest: bool) -> Profile {
    let cards = cards.clamp(2, 6) as u8;
    from_old(Old {
        grid: Grid::any(2, cards.div_ceil(2)),
        limit: (cards % 2 == 1).then_some(cards),
        dynamic: Dynamic {
            on: suggest,
            ..Dynamic::default()
        },
        ..Old::default()
    })
}

/// Where the cards went then, in the cards' own grid: the cards chosen
/// at their places, the cells the free cells' cards took, the cell for
/// what matters now.
#[derive(Debug, Default)]
struct Then {
    /// Each card chosen shown: its slot, its cell, its size.
    chosen: Vec<(usize, At, Size)>,
    filled: Vec<At>,
    urgent: Option<At>,
}

/// The cards' grid of then, its columns apart (`split`) with the chat
/// between them.
#[derive(Clone, Copy, Debug)]
struct Cards {
    grid: Grid,
    split: bool,
}

/// The cells taken, row-major, as the solver of then counted them.
struct Cells {
    grid: Grid,
    taken: Vec<bool>,
}

impl Cells {
    fn new(grid: Grid) -> Cells {
        Cells {
            grid,
            taken: vec![false; grid.cells()],
        }
    }

    fn free(&self, at: At, (wide, tall): (u8, u8)) -> bool {
        at.column + wide <= self.grid.columns
            && at.row + tall <= self.grid.rows
            && (at.row..at.row + tall).all(|r| {
                (at.column..at.column + wide)
                    .all(|c| !self.taken[At::new(c, r).index(self.grid.columns)])
            })
    }

    fn take(&mut self, at: At, (wide, tall): (u8, u8)) {
        for r in at.row..at.row + tall {
            for c in at.column..at.column + wide {
                let index = At::new(c, r).index(self.grid.columns);
                self.taken[index] = true;
            }
        }
    }

    /// The first place, row-major, where `span` fits; taken.
    fn place(&mut self, span: (u8, u8)) -> Option<At> {
        for row in 0..self.grid.rows {
            for column in 0..self.grid.columns {
                let at = At::new(column, row);
                if self.free(at, span) {
                    self.take(at, span);
                    return Some(at);
                }
            }
        }
        None
    }
}

/// A size of then in the cards' grid: a span past it cut to one cell (a
/// wide card in one column or across the chat, a tall one in one row).
fn fitted(size: Size, cards: Cards) -> Size {
    let size = match size.span() {
        (1, 1) | (2, 1) | (1, 2) => size,
        _ => Size::ONE,
    };
    match size.span() {
        (2, 1) if cards.grid.columns < 2 || cards.split => Size::ONE,
        (1, 2) if cards.grid.rows < 2 => Size::ONE,
        _ => size,
    }
}

/// One pass of the solver of then, everything offered: the cards chosen
/// in order at the first place their span fits, then the free cells
/// filled, `reserved` kept, at most `most`.
fn pass(old: &Old, cards: Cards, most: usize, reserved: Option<At>) -> Then {
    let mut cells = Cells::new(cards.grid);
    if let Some(at) = reserved {
        cells.take(at, (1, 1));
    }
    let mut then = Then::default();
    let count = |then: &Then| then.chosen.len() + then.filled.len();
    for (index, slot) in old.slots.iter().enumerate() {
        let size = fitted(slot.size, cards);
        let place = (count(&then) < most)
            .then(|| cells.place(size.span()))
            .flatten();
        if let Some(at) = place {
            then.chosen.push((index, at, size));
        }
    }
    if old.fill {
        while count(&then) < most {
            let Some(at) = cells.place((1, 1)) else {
                break;
            };
            then.filled.push(at);
        }
    }
    then
}

/// Where the cards went then, a card urgent enough there to take the
/// cell kept for what matters now (that cell never taken from a card
/// chosen: it went to the nearest that kept them all, or none).
fn then(old: &Old, cards: Cards) -> Then {
    let cells = cards.grid.cells();
    let most = old
        .limit
        .map_or(cells, |limit| usize::from(limit).min(cells));
    let first = pass(old, cards, most, None);
    if !old.dynamic.on || most == 0 {
        return first;
    }
    let last = most - 1;
    let wanted = wanted_cell(old, cards.grid, &first, last);
    let columns = usize::from(cards.grid.columns);
    let mut cells: Vec<usize> = (0..=last).collect();
    cells.sort_by_key(|cell| (cell.abs_diff(wanted), *cell < wanted));
    for cell in cells {
        let at = At::new((cell % columns) as u8, (cell / columns) as u8);
        let mut second = pass(old, cards, most - 1, Some(at));
        let keeps = first
            .chosen
            .iter()
            .all(|(slot, ..)| second.chosen.iter().any(|(s, ..)| s == slot));
        if keeps {
            second.urgent = Some(at);
            return second;
        }
    }
    first
}

/// The cell kept for what matters now then, row-major in the cards'
/// grid, at most `last`: the one chosen (in the grid chosen, brought in
/// by its column and row), else the last one, or right after the cards
/// chosen when the free cells were not filled.
fn wanted_cell(old: &Old, grid: Grid, first: &Then, last: usize) -> usize {
    let chosen = old.grid;
    let columns = usize::from(grid.columns);
    if let Some(cell) = old
        .dynamic
        .cell
        .filter(|cell| usize::from(*cell) < chosen.cells())
    {
        let (column, row) = (cell % chosen.columns, cell / chosen.columns);
        let column = usize::from(column.min(grid.columns.saturating_sub(1)));
        let row = usize::from(row.min(grid.rows.saturating_sub(1)));
        return (row * columns + column).min(last);
    }
    if old.fill {
        return last;
    }
    let covered = |cell: usize| {
        let at = At::new((cell % columns) as u8, (cell / columns) as u8);
        first.chosen.iter().any(|(_, from, size)| {
            (from.column..from.column + size.columns).contains(&at.column)
                && (from.row..from.row + size.rows).contains(&at.row)
        })
    };
    // Without filling, only the cards chosen are placed.
    let from = first
        .chosen
        .iter()
        .map(|(_, at, _)| at.index(grid.columns))
        .max()
        .map_or(0, |cell| cell + 1);
    (from..=last).find(|cell| !covered(*cell)).unwrap_or(last)
}

/// Where the chat and the cards went in an arrangement, from the grid
/// chosen (`columns` by `rows`): the whole grid, the chat's place, the
/// cards' grid, and where a cell of the cards' grid is in the whole.
struct Shape {
    grid: Grid,
    chat: Option<(At, Size)>,
    cards: Cards,
    offset: fn(At) -> At,
}

fn shape(arrangement: Arrangement, chosen: Grid) -> Shape {
    let (columns, rows) = (chosen.columns, chosen.rows);
    let tall = rows.max(2);
    let same = |at: At| at;
    let cards = |columns: u8, rows: u8| Cards {
        grid: Grid::any(columns, rows),
        split: false,
    };
    match arrangement {
        Arrangement::CardsOnly => Shape {
            grid: chosen,
            chat: None,
            cards: cards(columns, rows),
            offset: same,
        },
        Arrangement::ChatCenter { cards: Sides::Left } => Shape {
            grid: Grid::any(3, tall),
            chat: Some((At::new(1, 0), Size::new(2, tall))),
            cards: cards(1, rows),
            offset: same,
        },
        Arrangement::ChatCenter {
            cards: Sides::Right,
        } => Shape {
            grid: Grid::any(3, tall),
            chat: Some((At::new(0, 0), Size::new(2, tall))),
            cards: cards(1, rows),
            offset: |at| At::new(at.column + 2, at.row),
        },
        Arrangement::ChatCenter { cards: Sides::Both } => Shape {
            grid: Grid::any(4, tall),
            chat: Some((At::new(1, 0), Size::new(2, tall))),
            cards: Cards {
                grid: Grid::any(2, rows),
                split: true,
            },
            offset: |at| At::new(if at.column == 0 { 0 } else { 3 }, at.row),
        },
        Arrangement::ChatTop => Shape {
            grid: Grid::any(columns, 3),
            chat: Some((At::new(0, 0), Size::new(columns, 2))),
            cards: cards(columns, 1),
            offset: |at| At::new(at.column, at.row + 2),
        },
        Arrangement::ChatOnly => Shape {
            grid: Grid::any(2, 2),
            chat: Some((At::new(0, 0), Size::BIG)),
            cards: cards(0, 0),
            offset: same,
        },
        Arrangement::CardsLeftChatRight => {
            let wide = columns.min(2);
            Shape {
                grid: Grid::any(wide + 2, tall),
                chat: Some((At::new(wide, 0), Size::new(2, tall))),
                cards: cards(wide, rows),
                offset: same,
            }
        }
        Arrangement::ChatLeftCardsRight => {
            let wide = columns.min(2);
            Shape {
                grid: Grid::any(wide + 2, tall),
                chat: Some((At::new(0, 0), Size::new(2, tall))),
                cards: cards(wide, rows),
                offset: |at| At::new(at.column + 2, at.row),
            }
        }
    }
}

/// `old` read now: the cards where the solver of then put them, Wibble's
/// choice in the cells it filled and the cell it kept, the chat a tile.
fn from_old(old: Old) -> Profile {
    // As then: no card twice, an empty id left out, a limit of none.
    let mut seen = std::collections::HashSet::new();
    let mut old = old;
    old.slots
        .retain(|slot| !slot.card.0.is_empty() && seen.insert(slot.card.clone()));
    old.slots.retain(|slot| slot.tile() == Tile::Card);
    old.limit = old.limit.filter(|limit| *limit > 0);
    let shape = shape(old.arrangement, old.grid);
    let then = then(&old, shape.cards);
    let into = |at: At| (shape.offset)(at);
    let mut slots: Vec<Slot> = Vec::new();
    if let Some((at, size)) = shape.chat {
        slots.push(Slot::at(CardId::chat(), at, size));
    }
    let mut chosen = then.chosen.clone();
    chosen.sort_by_key(|(slot, ..)| *slot);
    for (index, at, size) in chosen {
        slots.push(Slot {
            at: Some(into(at)),
            size,
            ..old.slots[index].clone()
        });
    }
    // Wibble's choice in every cell filled and the cell kept, in reading
    // order.
    let mut choices: Vec<(At, bool)> = then.filled.iter().map(|at| (*at, false)).collect();
    if let Some(at) = then.urgent {
        choices.push((at, true));
    }
    choices.sort_by_key(|(at, _)| (at.row, at.column));
    let mut named = 0;
    for (at, urgent) in choices {
        slots.push(Slot {
            urgent,
            only_urgent: urgent && !old.fill,
            ..Slot::at(CardId::choice(named), into(at), Size::ONE)
        });
        named += 1;
    }
    let grid = shape.grid;
    if shape.chat.is_some() {
        add_unseen(&old, &then, &mut slots, named);
    } else {
        widen_lone_last(&mut slots, grid);
    }
    Profile {
        id: old.id,
        name: old.name,
        // Its tiles "Wibble's choice" made cards once the helpers on are
        // known (`Profile::pinned`).
        v: Profile::UNPINNED,
        mode: GridMode::Free,
        grid,
        density: old.density,
        position: old.position,
        slots,
        urgency: old.dynamic.urgency.max(1),
        ask_field: old.ask_field,
        ask_at: super::AskAt::default(),
        open: old.open,
        focus: old.focus,
    }
}

/// With the chat: what the pocket showed without the brain (the cards
/// alone in the whole grid chosen) that the chat's arrangement had no
/// room for, kept without a place: the cards chosen it left out, then as
/// many tiles "Wibble's choice" as it showed more cells (the one for what
/// matters now among them, when the chat's grid had none). With the
/// brain the pocket looks as it did; without it the chat gives its room
/// back and these take it ([`super::solve`]). Tiles "Wibble's choice"
/// are named from `named` on.
fn add_unseen(old: &Old, with_chat: &Then, slots: &mut Vec<Slot>, named: usize) {
    let alone = then(
        old,
        Cards {
            grid: old.grid,
            split: false,
        },
    );
    let shown = |index: usize| with_chat.chosen.iter().any(|(i, ..)| *i == index);
    // Each tile it showed alone and not with the chat, at its cell then.
    let mut unseen: Vec<(At, Slot)> = alone
        .chosen
        .iter()
        .filter(|(index, ..)| !shown(*index))
        .map(|(index, at, size)| {
            (
                *at,
                Slot {
                    at: None,
                    size: *size,
                    ..old.slots[*index].clone()
                },
            )
        })
        .collect();
    let count =
        |then: &Then| then.chosen.len() + then.filled.len() + usize::from(then.urgent.is_some());
    let more = count(&alone).saturating_sub(count(with_chat) + unseen.len());
    let urgent_now = with_chat.urgent.is_none() && alone.urgent.is_some();
    let mut cells: Vec<(At, bool)> = alone.filled.iter().map(|at| (*at, false)).collect();
    if let Some(at) = alone.urgent.filter(|_| urgent_now) {
        // The one for what matters now first: it is kept if any is.
        cells.insert(0, (at, true));
    }
    for (n, (at, urgent)) in cells.into_iter().take(more).enumerate() {
        unseen.push((
            at,
            Slot {
                urgent,
                only_urgent: urgent && !old.fill,
                ..Slot::new(CardId::choice(named + n))
            },
        ));
    }
    unseen.sort_by_key(|(at, _)| (at.row, at.column));
    slots.extend(unseen.into_iter().map(|(_, slot)| slot));
}

/// In a grid of two columns, the last tile alone on the last row, one
/// cell at the left, made two wide: the pocket of then drew it across
/// both (a lone tile stayed in one).
fn widen_lone_last(slots: &mut [Slot], grid: Grid) {
    if grid.columns != 2 || slots.len() < 2 {
        return;
    }
    let Some(last) = (0..slots.len()).max_by_key(|i| {
        let at = slots[*i].at.unwrap_or_default();
        (at.row, at.column)
    }) else {
        return;
    };
    let Some(at) = slots[last].at else {
        return;
    };
    let alone = slots
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != last)
        .filter_map(|(_, s)| s.at.map(|a| (a, s.size)))
        .all(|(a, size)| !(a.row..a.row + size.rows).contains(&at.row));
    if alone && at.column == 0 && slots[last].size == Size::ONE {
        slots[last].size = Size::WIDE;
    }
}
