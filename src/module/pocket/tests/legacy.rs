//! The solver from before tiles had places, verbatim but for its types
//! (its old profile, grid and sizes, here): what a pocket looked like
//! then, for the migration's tests to compare with what it looks like
//! now.

#![allow(dead_code)]

use crate::module::pocket::CardId;
use crate::module::pocket::migrate::{Arrangement, Sides};

/// The grid of then: 2 to 4 columns by 1 to 3 rows, its columns apart
/// with the chat between them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    pub columns: u8,
    pub rows: u8,
    pub split: bool,
}

impl Grid {
    pub const EMPTY: Grid = Grid::any(0, 0);

    pub const fn any(columns: u8, rows: u8) -> Grid {
        Grid {
            columns,
            rows,
            split: false,
        }
    }

    pub const fn apart(self) -> Grid {
        Grid {
            split: true,
            ..self
        }
    }

    pub fn chosen(columns: u8, rows: u8) -> Grid {
        Grid::any(columns.clamp(2, 4), rows.clamp(1, 3))
    }

    pub fn cells(self) -> usize {
        usize::from(self.columns) * usize::from(self.rows)
    }

    pub fn within(self, columns: u8, rows: u8) -> Grid {
        Grid {
            columns: self.columns.min(columns),
            rows: self.rows.min(rows),
            split: self.split,
        }
    }
}

/// The sizes of then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    One,
    Wide,
    Tall,
}

impl Size {
    pub fn span(self) -> (u8, u8) {
        match self {
            Size::One => (1, 1),
            Size::Wide => (2, 1),
            Size::Tall => (1, 2),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub card: CardId,
    pub size: Size,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dynamic {
    pub on: bool,
    pub cell: Option<u8>,
    pub urgency: u8,
}

/// A profile of then, what its solver read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub arrangement: Arrangement,
    pub grid: Grid,
    pub slots: Vec<Slot>,
    pub fill: bool,
    pub limit: Option<u8>,
    pub dynamic: Dynamic,
}

impl Profile {
    /// Read from a profile saved then, as it was read (leniently, tidied).
    pub fn from_json(value: &serde_json::Value) -> Profile {
        let text = |key: &str| value.get(key).and_then(serde_json::Value::as_str);
        let grid = text("grid")
            .and_then(|code| {
                let (c, r) = code.split_once('x')?;
                Some(Grid::chosen(c.trim().parse().ok()?, r.trim().parse().ok()?))
            })
            .unwrap_or(Grid::any(2, 2));
        let mut slots: Vec<Slot> = Vec::new();
        for slot in value
            .get("slots")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(card) = slot.get("card").and_then(serde_json::Value::as_str) else {
                continue;
            };
            let size = match slot.get("size").and_then(serde_json::Value::as_str) {
                Some("2x1") => Size::Wide,
                Some("1x2") => Size::Tall,
                _ => Size::One,
            };
            let card = CardId(card.to_string());
            if !card.0.is_empty() && slots.iter().all(|s| s.card != card) {
                slots.push(Slot { card, size });
            }
        }
        let dynamic = value.get("dynamic");
        let flag = |key: &str, default: bool| {
            value
                .get(key)
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(default)
        };
        Profile {
            arrangement: text("arrangement")
                .and_then(Arrangement::from_code)
                .unwrap_or_default(),
            grid,
            slots,
            fill: flag("fill", true),
            limit: value
                .get("limit")
                .and_then(serde_json::Value::as_u64)
                .and_then(|n| u8::try_from(n).ok())
                .filter(|n| *n > 0),
            dynamic: Dynamic {
                on: dynamic
                    .and_then(|d| d.get("on"))
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(true),
                cell: dynamic
                    .and_then(|d| d.get("cell"))
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|n| u8::try_from(n).ok()),
                urgency: dynamic
                    .and_then(|d| d.get("urgency"))
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|n| u8::try_from(n).ok())
                    .unwrap_or(1)
                    .max(1),
            },
        }
    }

    pub fn slot_of(&self, card: &CardId) -> Option<usize> {
        self.slots.iter().position(|slot| slot.card == *card)
    }

    /// The grid its cards got then (verbatim).
    pub fn cards_grid(&self, chat: bool, room: Grid) -> Grid {
        let chosen = Grid::chosen(self.grid.columns, self.grid.rows);
        let arrangement = effective(self.arrangement, chat);
        let shaped = arrangement_cards_grid(arrangement, chosen);
        let within = shaped.within(room.columns, room.rows);
        if arrangement == Arrangement::ChatTop || within.columns == 0 {
            return within;
        }
        let rows = shaped
            .cells()
            .div_ceil(usize::from(within.columns))
            .min(usize::from(room.rows));
        Grid {
            rows: within.rows.max(rows as u8),
            ..within
        }
    }
}

pub fn effective(arrangement: Arrangement, chat: bool) -> Arrangement {
    if chat {
        arrangement
    } else {
        Arrangement::CardsOnly
    }
}

/// The cards' grid of an arrangement then (verbatim).
pub fn arrangement_cards_grid(arrangement: Arrangement, chosen: Grid) -> Grid {
    match arrangement {
        Arrangement::CardsOnly => chosen,
        Arrangement::ChatCenter { cards: Sides::Both } => Grid::any(2, chosen.rows).apart(),
        Arrangement::ChatCenter { .. } => Grid::any(1, chosen.rows),
        Arrangement::ChatTop => Grid::any(chosen.columns, 1),
        Arrangement::ChatOnly => Grid::EMPTY,
        Arrangement::CardsLeftChatRight | Arrangement::ChatLeftCardsRight => {
            Grid::any(chosen.columns.min(2), chosen.rows)
        }
    }
}

/// A card a module offers now, in pocket order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offered<'a> {
    pub card: &'a CardId,
    /// 0 for an ordinary card; higher wants the dynamic cell.
    pub urgency: u8,
}

/// Why a card chosen is not in the pocket now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeftOut {
    /// Its module offers no such card now (off, or nothing to show yet).
    NotOffered,
    /// No room for it in the grid (or past the profile's limit).
    NoRoom,
}

/// Why a card is where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The user chose it: its slot in the profile.
    Chosen(usize),
    /// A free cell took it, in pocket order.
    Filled,
    /// The dynamic cell, for what matters now.
    Dynamic,
}

/// A card in its place: the top left cell of its span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub card: CardId,
    pub column: u8,
    pub row: u8,
    pub size: Size,
    pub source: Source,
}

impl Placed {
    /// Columns and rows it covers.
    pub fn span(&self) -> (u8, u8) {
        self.size.span()
    }
}

/// What [`solve`] made of a profile.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Solved {
    /// The grid it filled.
    pub grid: Grid,
    /// The cards placed, row-major by their top left cell.
    pub placed: Vec<Placed>,
    /// The cards chosen that are not shown, with their slot and why.
    pub left_out: Vec<(usize, CardId, LeftOut)>,
}

impl Solved {
    /// Each card's top left cell and size as the pocket draws it: in a
    /// grid of two columns, a card of one cell alone on the last row goes
    /// across both, as the pocket always drew it (a lone card stays in one;
    /// never across columns apart, the chat between them).
    pub fn spots(&self) -> Vec<(u8, u8, Size)> {
        let mut spots: Vec<(u8, u8, Size)> = self
            .placed
            .iter()
            .map(|p| (p.column, p.row, p.size))
            .collect();
        let many = spots.len() > 1;
        if let [.., last] = spots.as_mut_slice() {
            let row = last.1;
            let alone = many
                && self.grid.columns == 2
                && !self.grid.split
                && last.0 == 0
                && last.2 == Size::One
                && self
                    .placed
                    .iter()
                    .filter(|p| p.row <= row && row < p.row + p.span().1)
                    .count()
                    == 1;
            if alone {
                last.2 = Size::Wide;
            }
        }
        spots
    }
}

/// The cells taken, row-major.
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

    fn at(&self, column: u8, row: u8) -> usize {
        usize::from(row) * usize::from(self.grid.columns) + usize::from(column)
    }

    fn free(&self, column: u8, row: u8, (wide, tall): (u8, u8)) -> bool {
        column + wide <= self.grid.columns
            && row + tall <= self.grid.rows
            && (row..row + tall)
                .all(|r| (column..column + wide).all(|c| !self.taken[self.at(c, r)]))
    }

    fn take(&mut self, column: u8, row: u8, (wide, tall): (u8, u8)) {
        for r in row..row + tall {
            for c in column..column + wide {
                let at = self.at(c, r);
                self.taken[at] = true;
            }
        }
    }

    /// The first place, row-major, where `span` fits; taken.
    fn place(&mut self, span: (u8, u8)) -> Option<(u8, u8)> {
        for row in 0..self.grid.rows {
            for column in 0..self.grid.columns {
                if self.free(column, row, span) {
                    self.take(column, row, span);
                    return Some((column, row));
                }
            }
        }
        None
    }
}

/// The size `size` can have in `grid`: a span wider or taller than the
/// grid itself is cut to it (a wide card in a single column, or across
/// columns apart, is one cell), so only a lack of room ever leaves a card
/// out.
fn fitted(size: Size, grid: Grid) -> Size {
    match size {
        Size::Wide if grid.columns < 2 || grid.split => Size::One,
        Size::Tall if grid.rows < 2 => Size::One,
        size => size,
    }
}

/// One pass: the cards chosen, then the others when the profile fills,
/// `reserved` kept free and `skipped` left aside; at most `most` cards.
fn pass(
    profile: &Profile,
    grid: Grid,
    offered: &[Offered],
    most: usize,
    reserved: Option<(u8, u8)>,
    skipped: Option<&CardId>,
) -> Solved {
    let mut cells = Cells::new(grid);
    if let Some((column, row)) = reserved {
        cells.take(column, row, (1, 1));
    }
    let mut solved = Solved {
        grid,
        ..Solved::default()
    };
    let is_offered = |card: &CardId| offered.iter().any(|o| o.card == card);
    for (index, slot) in profile.slots.iter().enumerate() {
        if Some(&slot.card) == skipped {
            continue;
        }
        if !is_offered(&slot.card) {
            solved
                .left_out
                .push((index, slot.card.clone(), LeftOut::NotOffered));
            continue;
        }
        let size = fitted(slot.size, grid);
        let place = (solved.placed.len() < most)
            .then(|| cells.place(size.span()))
            .flatten();
        match place {
            Some((column, row)) => solved.placed.push(Placed {
                card: slot.card.clone(),
                column,
                row,
                size,
                source: Source::Chosen(index),
            }),
            None => solved
                .left_out
                .push((index, slot.card.clone(), LeftOut::NoRoom)),
        }
    }
    if profile.fill {
        for each in offered {
            if solved.placed.len() >= most {
                break;
            }
            let chosen = profile.slot_of(each.card).is_some();
            if chosen || Some(each.card) == skipped {
                continue;
            }
            let Some((column, row)) = cells.place((1, 1)) else {
                break;
            };
            solved.placed.push(Placed {
                card: each.card.clone(),
                column,
                row,
                size: Size::One,
                source: Source::Filled,
            });
        }
    }
    solved
}

/// Where `profile`'s cards go in `grid` (the one it gets now, see
/// [`Profile::cards_grid`]), from what the modules offer now in pocket
/// order (`offered`, each card once).
///
/// The cards chosen go first, in their order, each at the first place
/// (row-major from the top left) where its span fits, cut to the grid
/// when the grid is smaller than the span; a card not offered, or with no
/// room left, is reported and the next one tried. With [`Profile::fill`],
/// the free cells then take the other cards offered, in order, one cell
/// each. At most [`Profile::limit`] cards. When the dynamic cell is on
/// and a card of urgency [`Dynamic::urgency`](super::Dynamic) or more would
/// not show, the most urgent of them (the first of a tie) takes that cell
/// (the last one by default; right after the cards chosen when the free
/// cells are not filled) and the others are placed around it. It never
/// takes the place of a card chosen: when keeping that cell would leave
/// one out, it takes the nearest cell that does not, or waits.
pub fn solve(profile: &Profile, grid: Grid, offered: &[Offered]) -> Solved {
    let most = profile
        .limit
        .map_or(grid.cells(), |limit| usize::from(limit).min(grid.cells()));
    let first = pass(profile, grid, offered, most, None, None);
    if !profile.dynamic.on || most == 0 {
        return sorted(first);
    }
    let least = profile.dynamic.urgency.max(1);
    let mut urgent: Option<&Offered> = None;
    for each in offered {
        let shown = first.placed.iter().any(|p| p.card == *each.card);
        if shown || each.urgency < least {
            continue;
        }
        if urgent.is_none_or(|best| each.urgency > best.urgency) {
            urgent = Some(each);
        }
    }
    let Some(urgent) = urgent else {
        return sorted(first);
    };
    match reserve(profile, grid, offered, most, &first, Some(urgent.card)) {
        Some((at, mut solved)) => {
            solved.placed.push(Placed {
                card: urgent.card.clone(),
                column: at.0,
                row: at.1,
                size: Size::One,
                source: Source::Dynamic,
            });
            sorted(solved)
        }
        // No cell but one a card chosen holds: it waits.
        None => sorted(first),
    }
}

/// The cell, row-major in `grid`, that what matters now takes in
/// `profile` with the cards `offered`, or would take as soon as a card
/// urgent enough comes, as [`solve`] chooses it; none while the place is
/// off, or when every cell left would push out a card chosen.
pub fn reserved_cell(profile: &Profile, grid: Grid, offered: &[Offered]) -> Option<usize> {
    let most = profile
        .limit
        .map_or(grid.cells(), |limit| usize::from(limit).min(grid.cells()));
    if !profile.dynamic.on || most == 0 || grid.columns == 0 {
        return None;
    }
    let solved = solve(profile, grid, offered);
    let columns = usize::from(grid.columns);
    if let Some(now) = solved.placed.iter().find(|p| p.source == Source::Dynamic) {
        return Some(usize::from(now.row) * columns + usize::from(now.column));
    }
    let first = pass(profile, grid, offered, most, None, None);
    reserve(profile, grid, offered, most, &first, None)
        .map(|(at, _)| usize::from(at.1) * columns + usize::from(at.0))
}

/// The cell kept for what matters now, nearest the one wanted, that keeps
/// every card chosen `first` shows, with the cards placed around it
/// (`skipped` left aside): its column and row.
fn reserve(
    profile: &Profile,
    grid: Grid,
    offered: &[Offered],
    most: usize,
    first: &Solved,
    skipped: Option<&CardId>,
) -> Option<((u8, u8), Solved)> {
    let last = most - 1;
    let wanted = wanted_cell(profile, grid, first, last);
    let chosen_shown: Vec<usize> = first
        .placed
        .iter()
        .filter_map(|p| match p.source {
            Source::Chosen(slot) => Some(slot),
            _ => None,
        })
        .collect();
    let columns = usize::from(grid.columns);
    nearest_first(wanted, last).into_iter().find_map(|cell| {
        let at = ((cell % columns) as u8, (cell / columns) as u8);
        let solved = pass(profile, grid, offered, most - 1, Some(at), skipped);
        let keeps_chosen = chosen_shown.iter().all(|slot| {
            solved
                .placed
                .iter()
                .any(|p| p.source == Source::Chosen(*slot))
        });
        keeps_chosen.then_some((at, solved))
    })
}

/// The cell kept for what matters now, row-major in `grid`, at most
/// `last`: the one chosen, else the last one, or right after the cards
/// chosen when the free cells are not filled (not far from them across
/// empty rows). The cell chosen was chosen in the profile's own grid
/// (row-major there): its column and row are brought into this one, so it
/// stays where the user put it as the screen or the arrangement narrows
/// the grid.
fn wanted_cell(profile: &Profile, grid: Grid, first: &Solved, last: usize) -> usize {
    let chosen = Grid::chosen(profile.grid.columns, profile.grid.rows);
    let past = |cell: &u8| usize::from(*cell) >= chosen.cells();
    let columns = usize::from(grid.columns);
    if let Some(cell) = profile.dynamic.cell.filter(|c| !past(c)) {
        let (column, row) = (cell % chosen.columns, cell / chosen.columns);
        let column = usize::from(column.min(grid.columns.saturating_sub(1)));
        let row = usize::from(row.min(grid.rows.saturating_sub(1)));
        return (row * columns + column).min(last);
    }
    if profile.fill {
        return last;
    }
    let covered = |cell: usize| {
        let (column, row) = ((cell % columns) as u8, (cell / columns) as u8);
        first.placed.iter().any(|p| {
            let (wide, tall) = p.span();
            (p.column..p.column + wide).contains(&column) && (p.row..p.row + tall).contains(&row)
        })
    };
    let from = first
        .placed
        .iter()
        .map(|p| usize::from(p.row) * columns + usize::from(p.column))
        .max()
        .map_or(0, |cell| cell + 1);
    (from..=last).find(|cell| !covered(*cell)).unwrap_or(last)
}

/// The cells from 0 to `last`, `wanted` first, then the nearest to it (the
/// one after it before the one before it).
fn nearest_first(wanted: usize, last: usize) -> Vec<usize> {
    let mut cells: Vec<usize> = (0..=last).collect();
    cells.sort_by_key(|cell| (cell.abs_diff(wanted), *cell < wanted));
    cells
}

fn sorted(mut solved: Solved) -> Solved {
    solved.placed.sort_by_key(|p| (p.row, p.column));
    solved
}
