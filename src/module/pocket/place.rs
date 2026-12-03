//! The geometry of the pocket's tiles, pure: which cells a tile covers,
//! where one fits, where one put on others sends them, how the grid grows
//! by a row or a column and gives back an edge left empty. The edit mode
//! works with these, and so does the solver for a screen smaller than the
//! grid. Every function takes the tiles and a grid and returns new ones;
//! none panics. A tile without a place ([`Slot::at`] `None`) covers
//! nothing until it is fitted ([`fit_into`]).

use super::{At, CardId, Grid, GridMode, Profile, Size, Slot, Tile};

/// The cells a tile covers: its top left cell and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub at: At,
    pub size: Size,
}

impl Span {
    pub fn new(at: At, size: Size) -> Span {
        Span { at, size }
    }

    /// Whether it covers the cell `at`.
    pub fn covers(&self, at: At) -> bool {
        (self.at.column..self.at.column + self.size.columns).contains(&at.column)
            && (self.at.row..self.at.row + self.size.rows).contains(&at.row)
    }

    /// Whether it shares a cell with `other`.
    pub fn overlaps(&self, other: &Span) -> bool {
        self.at.column < other.at.column + other.size.columns
            && other.at.column < self.at.column + self.size.columns
            && self.at.row < other.at.row + other.size.rows
            && other.at.row < self.at.row + self.size.rows
    }

    /// Whether it lies within `grid`.
    pub fn within(&self, grid: Grid) -> bool {
        u16::from(self.at.column) + u16::from(self.size.columns) <= u16::from(grid.columns)
            && u16::from(self.at.row) + u16::from(self.size.rows) <= u16::from(grid.rows)
    }

    /// Whether it covers some cell of the row `row`.
    fn in_row(&self, row: u8) -> bool {
        (self.at.row..self.at.row + self.size.rows).contains(&row)
    }

    /// Whether it covers some cell of the column `column`.
    fn in_column(&self, column: u8) -> bool {
        (self.at.column..self.at.column + self.size.columns).contains(&column)
    }
}

/// The cells `slot` covers, once it has a place.
pub fn covers(slot: &Slot) -> Option<Span> {
    slot.at.map(|at| Span::new(at, slot.size))
}

/// Whether `size` at `at` lies within `grid` and on no tile of `slots`
/// but the one at `except`.
pub fn free_at(slots: &[Slot], at: At, size: Size, grid: Grid, except: Option<usize>) -> bool {
    let span = Span::new(at, size);
    span.within(grid)
        && slots
            .iter()
            .enumerate()
            .filter(|(index, _)| Some(*index) != except)
            .filter_map(|(_, slot)| covers(slot))
            .all(|other| !other.overlaps(&span))
}

/// The cells of `grid` no tile of `slots` covers, row-major.
pub fn free_cells(slots: &[Slot], grid: Grid) -> Vec<At> {
    (0..grid.rows)
        .flat_map(|row| (0..grid.columns).map(move |column| At::new(column, row)))
        .filter(|at| free_at(slots, *at, Size::ONE, grid, None))
        .collect()
}

/// Whether `profile` has a cell no tile covers: Tidy has holes to close.
pub fn holes(profile: &Profile) -> bool {
    !free_cells(&profile.slots, profile.grid).is_empty()
}

/// The free place for `size` nearest `wanted` among `slots` in `grid`:
/// across and down counted alike (down a shade more), reading order
/// breaking a tie; `None` when there is none.
pub fn nearest_free(slots: &[Slot], wanted: At, size: Size, grid: Grid) -> Option<At> {
    let mut best: Option<(f64, At)> = None;
    for row in 0..=grid.rows.saturating_sub(size.rows) {
        for column in 0..=grid.columns.saturating_sub(size.columns) {
            let at = At::new(column, row);
            if !free_at(slots, at, size, grid, None) {
                continue;
            }
            let distance = f64::from(column.abs_diff(wanted.column))
                + f64::from(row.abs_diff(wanted.row)) * 1.05
                + at.index(grid.columns) as f64 * 0.001;
            if best.is_none_or(|(d, _)| distance < d) {
                best = Some((distance, at));
            }
        }
    }
    best.map(|(_, at)| at)
}

/// The first free place for `size` in reading order.
fn first_free(slots: &[Slot], size: Size, grid: Grid) -> Option<At> {
    (0..grid.rows)
        .flat_map(|row| (0..grid.columns).map(move |column| At::new(column, row)))
        .find(|at| free_at(slots, *at, size, grid, None))
}

/// The smallest a tile gets: the chat two by two (room to write), any
/// other one cell.
pub fn least(tile: Tile) -> Size {
    match tile {
        Tile::Chat => Size::BIG,
        Tile::Card | Tile::Choice => Size::ONE,
    }
}

/// The sizes a tile may take in `grid`: a card one cell, wide, tall,
/// big or the grid's full width; Wibble's choice one cell or wide; the
/// chat any span from two by two to the whole grid.
pub fn allowed(tile: Tile, grid: Grid) -> Vec<Size> {
    let all = match tile {
        Tile::Card => vec![
            Size::ONE,
            Size::WIDE,
            Size::TALL,
            Size::BIG,
            Size::full(grid.columns),
        ],
        Tile::Choice => vec![Size::ONE, Size::WIDE],
        Tile::Chat => (2..=grid.columns)
            .flat_map(|columns| (2..=grid.rows).map(move |rows| Size::new(columns, rows)))
            .collect(),
    };
    let mut sizes: Vec<Size> = Vec::new();
    for size in all {
        if size.columns <= grid.columns && size.rows <= grid.rows && !sizes.contains(&size) {
            sizes.push(size);
        }
    }
    sizes
}

/// The size of [`allowed`] nearest `wanted` (a grip dragged), the first
/// of a tie; `wanted` when none is allowed.
pub fn snap(tile: Tile, grid: Grid, wanted: Size) -> Size {
    allowed(tile, grid)
        .into_iter()
        .min_by_key(|size| size.columns.abs_diff(wanted.columns) + size.rows.abs_diff(wanted.rows))
        .unwrap_or(wanted)
}

/// The tile at `index` put at `at`, `size` big, the others it lands on
/// moved to the free place nearest theirs, the biggest first, each down
/// to its least size when it fits no other way; `None` when one of them
/// finds no place, or the tile itself does not fit the grid.
pub fn push_place(
    slots: &[Slot],
    index: usize,
    at: At,
    size: Size,
    grid: Grid,
) -> Option<Vec<Slot>> {
    let mover = Span::new(at, size);
    if index >= slots.len() || !mover.within(grid) {
        return None;
    }
    let mut out = slots.to_vec();
    out[index].at = Some(at);
    out[index].size = size;
    // Those it lands on lose their places, the biggest first.
    let mut displaced: Vec<usize> = (0..out.len())
        .filter(|i| *i != index && covers(&out[*i]).is_some_and(|span| span.overlaps(&mover)))
        .collect();
    displaced.sort_by_key(|i| std::cmp::Reverse(out[*i].size.cells()));
    let mut fixed: Vec<Slot> = out
        .iter()
        .enumerate()
        .filter(|(i, _)| !displaced.contains(i))
        .map(|(_, slot)| slot.clone())
        .collect();
    for i in displaced {
        let slot = &out[i];
        let from = slot.at.unwrap_or_default();
        let mut size = slot.size;
        let mut spot = nearest_free(&fixed, from, size, grid);
        let least = least(slot.tile());
        if spot.is_none() && size != least {
            spot = nearest_free(&fixed, from, least, grid);
            size = least;
        }
        let spot = spot?;
        out[i].at = Some(spot);
        out[i].size = size;
        fixed.push(out[i].clone());
    }
    Some(out)
}

/// Where the grid grows: no row or column, a row on top, a column on the
/// right (the crown's "+" of the edit mode).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Grow {
    #[default]
    None,
    Top,
    Right,
}

impl Grow {
    /// How it is saved in an input: "", "top", "right".
    pub fn code(self) -> &'static str {
        match self {
            Grow::None => "",
            Grow::Top => "top",
            Grow::Right => "right",
        }
    }

    pub fn from_code(code: &str) -> Grow {
        match code.trim() {
            "top" => Grow::Top,
            "right" => Grow::Right,
            _ => Grow::None,
        }
    }
}

/// Whether `grid` may grow by `columns` and `rows` within `room` (never
/// past [`Grid::MOST`]).
fn may_grow(grid: Grid, columns: u8, rows: u8, room: Grid) -> bool {
    let room = room.within(Grid::MOST.columns, Grid::MOST.rows);
    grid.columns + columns <= room.columns && grid.rows + rows <= room.rows
}

/// `profile` grown by a row on top (every tile a row down) or a column
/// on the right, within `room`; `None` when the room holds no more.
pub fn grow(profile: &Profile, grow: Grow, room: Grid) -> Option<Profile> {
    let mut grown = profile.clone();
    match grow {
        Grow::None => {}
        Grow::Top => {
            may_grow(profile.grid, 0, 1, room).then_some(())?;
            grown.grid.rows += 1;
            for slot in &mut grown.slots {
                if let Some(at) = &mut slot.at {
                    at.row += 1;
                }
            }
        }
        Grow::Right => {
            may_grow(profile.grid, 1, 0, room).then_some(())?;
            grown.grid.columns += 1;
        }
    }
    Some(grown)
}

/// What [`put`] made: the tiles, the grid, whether a tile already there
/// moved (rather than one added), how many rows the grid grew by on top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PutResult {
    pub slots: Vec<Slot>,
    pub grid: Grid,
    pub moved: bool,
    pub top: u8,
}

/// `card` put at `at` in `profile`, after the grid grows as `grow` says
/// (`at` in the grown grid): a card or the chat already there moves
/// rather than shows twice; Wibble's choice is a new tile each time (or
/// one without a place, off this screen, comes back). A new card takes
/// one cell, the chat two by two; put on the crown's top row, a tile
/// two rows tall has the grid grow by as many rows on top (within
/// `room`). It goes at `at`, else
/// the cell to its left, above, above left, or the one its span ends at;
/// else, in a free grid, the grid grows (a column when it is past the
/// right edge, else a row at the bottom, within `room`); else it lands
/// there and the others make room ([`push_place`]). `None` when there is
/// no place (the chat needs two by two).
pub fn put(profile: &Profile, card: &CardId, at: At, grow: Grow, room: Grid) -> Option<PutResult> {
    let free = profile.mode == GridMode::Free;
    let mut p = profile.clone();
    let mut top = 0u8;
    if free && grow != Grow::None {
        p = self::grow(&p, grow, room)?;
        top += u8::from(grow == Grow::Top);
    }
    let tile = card.tile();
    let existing = match tile {
        Tile::Choice => p
            .slots
            .iter()
            .position(|s| s.tile() == Tile::Choice && s.at.is_none()),
        Tile::Card | Tile::Chat => p.slot_of(card),
    };
    // A tile taller than the row the crown added: more rows on top, as
    // the room holds them.
    if free && grow == Grow::Top {
        let rows = existing.map_or(least(tile), |i| p.slots[i].size).rows;
        while top < rows {
            match self::grow(&p, Grow::Top, room) {
                Some(grown) => {
                    p = grown;
                    top += 1;
                }
                None => break,
            }
        }
    }
    let index = match existing {
        Some(index) => index,
        None => {
            let card = if tile == Tile::Choice {
                p.fresh_choice()
            } else {
                card.clone()
            };
            p.slots.push(Slot {
                size: least(tile),
                ..Slot::new(card)
            });
            p.slots.len() - 1
        }
    };
    let size = p.slots[index].size;
    let (x, y) = (i16::from(at.column), i16::from(at.row));
    let (w, h) = (i16::from(size.columns), i16::from(size.rows));
    let tries = [
        (x, y),
        (x - 1, y),
        (x, y - 1),
        (x - 1, y - 1),
        (x - w + 1, y - h + 1),
    ];
    let try_place = |p: &Profile| {
        tries.iter().find_map(|&(ax, ay)| {
            let at = At::new(u8::try_from(ax).ok()?, u8::try_from(ay).ok()?);
            free_at(&p.slots, at, size, p.grid, Some(index)).then_some(at)
        })
    };
    let mut spot = try_place(&p);
    // Grown only when that gives it a place.
    let unchanged = p.grid;
    let mut grew = 0;
    while spot.is_none() && free && grew < 4 {
        let columns = (x + w > i16::from(p.grid.columns) || p.grid.columns < size.columns)
            && may_grow(p.grid, 1, 0, room);
        if columns {
            p.grid.columns += 1;
        } else if may_grow(p.grid, 0, 1, room) {
            p.grid.rows += 1;
        } else {
            break;
        }
        grew += 1;
        spot = try_place(&p);
    }
    if spot.is_none() {
        p.grid = unchanged;
    }
    let slots = match spot {
        Some(at) => {
            p.slots[index].at = Some(at);
            p.slots
        }
        None => {
            if p.grid.columns < size.columns || p.grid.rows < size.rows {
                return None;
            }
            let clamp = |v: u8, size: u8, room: u8| v.min(room - size);
            let at = At::new(
                clamp(at.column, size.columns, p.grid.columns),
                clamp(at.row, size.rows, p.grid.rows),
            );
            push_place(&p.slots, index, at, size, p.grid)?
        }
    };
    Some(PutResult {
        slots,
        grid: p.grid,
        moved: existing.is_some() && tile != Tile::Choice,
        top,
    })
}

/// The tile at `index` of `profile` made `size` big from where it is
/// (kept within the grid), the others making room; in a free grid, a span
/// past the edge grows the grid within `room` (by what it passes, else a
/// row more, else a column more). The tiles and the grid, or `None` when
/// there is no room for that size.
pub fn resize(
    profile: &Profile,
    index: usize,
    size: Size,
    room: Grid,
) -> Option<(Vec<Slot>, Grid)> {
    let slot = profile.slots.get(index)?;
    let here = slot.at.unwrap_or_default();
    let grid = profile.grid;
    let fits = size.columns <= grid.columns && size.rows <= grid.rows;
    if fits {
        let at = At::new(
            here.column.min(grid.columns - size.columns),
            here.row.min(grid.rows - size.rows),
        );
        if let Some(slots) = push_place(&profile.slots, index, at, size, grid) {
            return Some((slots, grid));
        }
    }
    if profile.mode != GridMode::Free {
        return None;
    }
    let past_columns = (here.column + size.columns).saturating_sub(grid.columns);
    let past_rows = (here.row + size.rows).saturating_sub(grid.rows);
    for (columns, rows) in [
        (past_columns, past_rows),
        (past_columns, past_rows + 1),
        (past_columns + 1, past_rows),
    ] {
        if (columns == 0 && rows == 0) || !may_grow(grid, columns, rows, room) {
            continue;
        }
        let grown = Grid::any(grid.columns + columns, grid.rows + rows);
        if let Some(slots) = push_place(&profile.slots, index, here, size, grown) {
            return Some((slots, grown));
        }
    }
    None
}

/// `slots` in `grid` (a smaller one, or one the steppers chose): each
/// kept where it fits, else at the free place nearest `wanted` (its own
/// place), else there at its least size, else lost. A tile without a
/// place takes the first free one. The tiles kept and the tiles lost.
pub fn fit_with(
    slots: &[Slot],
    grid: Grid,
    wanted: impl Fn(&Slot) -> At,
) -> (Vec<Slot>, Vec<Slot>) {
    let mut out = Vec::new();
    let mut lost = Vec::new();
    for (i, slot) in fit_places(slots, grid, wanted).into_iter().enumerate() {
        match slot {
            Some(slot) => out.push(slot),
            None => lost.push(slots[i].clone()),
        }
    }
    (out, lost)
}

/// As [`fit_with`], every tile kept in its turn: one that finds no room
/// left without a place ([`Slot::at`] `None`), so the places of the list
/// stay the same.
pub fn fit_keeping(slots: &[Slot], grid: Grid, wanted: impl Fn(&Slot) -> At) -> Vec<Slot> {
    fit_places(slots, grid, wanted)
        .into_iter()
        .zip(slots)
        .map(|(fitted, slot)| {
            fitted.unwrap_or_else(|| Slot {
                at: None,
                ..slot.clone()
            })
        })
        .collect()
}

/// Each tile of `slots` in `grid` as [`fit_with`] places it, `None` for
/// one that finds no room, in the list's order.
fn fit_places(slots: &[Slot], grid: Grid, wanted: impl Fn(&Slot) -> At) -> Vec<Option<Slot>> {
    // Those with a place first, then those without; each keeps its turn
    // in the list.
    let mut order: Vec<usize> = (0..slots.len())
        .filter(|i| slots[*i].at.is_some())
        .collect();
    order.extend((0..slots.len()).filter(|i| slots[*i].at.is_none()));
    let mut placed: Vec<Option<Slot>> = vec![None; slots.len()];
    let mut kept: Vec<Slot> = Vec::new();
    for i in order {
        let mut slot = slots[i].clone();
        if let Some(at) = slot.at
            && free_at(&kept, at, slot.size, grid, None)
        {
            kept.push(slot.clone());
            placed[i] = Some(slot);
            continue;
        }
        let least = least(slot.tile());
        let spot = match slot.at {
            Some(_) => {
                let to = wanted(&slot);
                nearest_free(&kept, to, slot.size, grid)
                    .map(|at| (at, slot.size))
                    .or_else(|| nearest_free(&kept, to, least, grid).map(|at| (at, least)))
            }
            None => first_free(&kept, slot.size, grid)
                .map(|at| (at, slot.size))
                .or_else(|| first_free(&kept, least, grid).map(|at| (at, least))),
        };
        if let Some((at, size)) = spot {
            slot.at = Some(at);
            slot.size = size;
            kept.push(slot.clone());
            placed[i] = Some(slot);
        }
    }
    placed
}

/// [`fit_with`], each tile wanting its own place.
pub fn fit_into(slots: &[Slot], grid: Grid) -> (Vec<Slot>, Vec<Slot>) {
    fit_with(slots, grid, |slot| slot.at.unwrap_or_default())
}

/// Tidy: the tiles in reading order, each to the first free place, the
/// holes closed; then, in a free grid, the empty edges given back.
pub fn compact(profile: &mut Profile) {
    let mut order: Vec<usize> = (0..profile.slots.len()).collect();
    order.sort_by_key(|i| {
        let at = profile.slots[*i].at.unwrap_or(At::new(u8::MAX, u8::MAX));
        (at.row, at.column)
    });
    let mut placed: Vec<Slot> = Vec::new();
    for i in order {
        let slot = &mut profile.slots[i];
        if let Some(at) = first_free(&placed, slot.size, profile.grid) {
            slot.at = Some(at);
        }
        placed.push(slot.clone());
    }
    trim_all(profile);
}

/// Whether some tile of `slots` covers a cell of the row `row` or the
/// column `column`.
fn row_used(slots: &[Slot], row: u8) -> bool {
    slots.iter().filter_map(covers).any(|span| span.in_row(row))
}

fn column_used(slots: &[Slot], column: u8) -> bool {
    slots
        .iter()
        .filter_map(covers)
        .any(|span| span.in_column(column))
}

/// One of the four edges of a grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

const EDGES: [Edge; 4] = [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right];

/// Whether the row or column at `edge` of `grid` holds a tile of `slots`.
fn edge_used(slots: &[Slot], grid: Grid, edge: Edge) -> bool {
    match edge {
        Edge::Top => row_used(slots, 0),
        Edge::Bottom => row_used(slots, grid.rows.saturating_sub(1)),
        Edge::Left => column_used(slots, 0),
        Edge::Right => column_used(slots, grid.columns.saturating_sub(1)),
    }
}

/// The row or column at `edge` taken off `slots` and `grid` (the tiles
/// after it moved back one), unless the grid has only one there.
fn cut_edge(slots: &mut [Slot], grid: &mut Grid, edge: Edge) -> bool {
    match edge {
        Edge::Top | Edge::Bottom if grid.rows <= 1 => return false,
        Edge::Left | Edge::Right if grid.columns <= 1 => return false,
        _ => {}
    }
    match edge {
        Edge::Top => {
            grid.rows -= 1;
            for at in slots.iter_mut().filter_map(|s| s.at.as_mut()) {
                at.row = at.row.saturating_sub(1);
            }
        }
        Edge::Bottom => grid.rows -= 1,
        Edge::Left => {
            grid.columns -= 1;
            for at in slots.iter_mut().filter_map(|s| s.at.as_mut()) {
                at.column = at.column.saturating_sub(1);
            }
        }
        Edge::Right => grid.columns -= 1,
    }
    true
}

/// In a free grid, every empty row and column at an edge given back (the
/// tiles kept where they are to one another), never below one cell; an
/// empty pocket keeps its grid (Done).
pub fn trim_all(profile: &mut Profile) {
    if profile.mode != GridMode::Free || !profile.slots.iter().any(|s| s.at.is_some()) {
        return;
    }
    let mut changed = true;
    while changed {
        changed = false;
        for edge in EDGES {
            if !edge_used(&profile.slots, profile.grid, edge)
                && cut_edge(&mut profile.slots, &mut profile.grid, edge)
            {
                changed = true;
            }
        }
    }
}

/// The rows and columns the edit mode added to the grid for a tile since
/// it began (the crown's, a tile put or made bigger past an edge): on
/// top, at the bottom, on the right. Those only go back as soon as they
/// are empty again ([`fold`]); an edge emptied by a move, or one a grid
/// set by hand left empty, waits for Done ([`trim_all`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Grown {
    pub top: u8,
    pub bottom: u8,
    pub right: u8,
}

impl Grown {
    /// Nothing added.
    pub fn none(self) -> bool {
        self == Grown::default()
    }

    /// How it is saved in an input: "top bottom right".
    pub fn code(self) -> String {
        format!("{} {} {}", self.top, self.bottom, self.right)
    }

    pub fn from_code(code: &str) -> Option<Grown> {
        let mut numbers = code.split_whitespace().map(|n| n.parse::<u8>().ok());
        Some(Grown {
            top: numbers.next()??,
            bottom: numbers.next()??,
            right: numbers.next()??,
        })
    }

    /// Added to by a gesture that took the grid from `before` to `after`,
    /// `top` of its new rows on top (the others at the bottom).
    pub fn with(self, before: Grid, after: Grid, top: u8) -> Grown {
        let rows = after.rows.saturating_sub(before.rows);
        let top = top.min(rows);
        Grown {
            top: self.top.saturating_add(top),
            bottom: self.bottom.saturating_add(rows - top),
            right: self
                .right
                .saturating_add(after.columns.saturating_sub(before.columns)),
        }
    }
}

/// In a free grid, the rows and columns of `grown` that are empty now
/// given back at once, from the edge in (the tiles kept where they are
/// to one another), never below one cell; an empty pocket keeps its
/// grid. What is left of `grown`.
pub fn fold(profile: &mut Profile, grown: Grown) -> Grown {
    let mut left = grown;
    if profile.mode != GridMode::Free || !profile.slots.iter().any(|s| s.at.is_some()) {
        return left;
    }
    let cuts = [
        (Edge::Top, &mut left.top),
        (Edge::Bottom, &mut left.bottom),
        (Edge::Right, &mut left.right),
    ];
    for (edge, count) in cuts {
        while *count > 0
            && !edge_used(&profile.slots, profile.grid, edge)
            && cut_edge(&mut profile.slots, &mut profile.grid, edge)
        {
            *count -= 1;
        }
    }
    left
}

/// Without the brain, outside the edit mode: the chat is not there, and
/// its rows and columns that hold no other tile go with it (the cards
/// draw closer, no hole where it was); then, in a free grid, the empty
/// edges go. With no other tile, nothing is left.
pub fn collapse_chat(slots: &[Slot], grid: Grid, mode: GridMode) -> (Vec<Slot>, Grid) {
    let Some(chat) = slots
        .iter()
        .find(|s| s.tile() == Tile::Chat)
        .and_then(covers)
    else {
        return (slots.to_vec(), grid);
    };
    let mut others: Vec<Slot> = slots
        .iter()
        .filter(|s| s.tile() != Tile::Chat)
        .cloned()
        .collect();
    if !others.iter().any(|s| s.at.is_some()) {
        return (Vec::new(), Grid::any(grid.columns.min(2), grid.rows.min(2)));
    }
    let keep_column = |column: u8| column_used(&others, column) || !chat.in_column(column);
    let keep_row = |row: u8| row_used(&others, row) || !chat.in_row(row);
    let columns: Vec<u8> = (0..grid.columns).filter(|c| keep_column(*c)).collect();
    let rows: Vec<u8> = (0..grid.rows).filter(|r| keep_row(*r)).collect();
    let new_column = |c: u8| columns.iter().filter(|kept| **kept < c).count() as u8;
    let new_row = |r: u8| rows.iter().filter(|kept| **kept < r).count() as u8;
    for at in others.iter_mut().filter_map(|s| s.at.as_mut()) {
        *at = At::new(new_column(at.column), new_row(at.row));
    }
    let mut shaped = Profile {
        mode,
        grid: Grid::any(columns.len() as u8, rows.len() as u8),
        slots: others,
        ..Profile::default()
    };
    // What is left of its place, where other tiles kept its rows and
    // columns: the others close up over it in reading order, so no hole
    // shows where it was.
    let kept_columns: Vec<u8> = (chat.at.column..chat.at.column + chat.size.columns)
        .filter(|c| columns.contains(c))
        .collect();
    let kept_rows: Vec<u8> = (chat.at.row..chat.at.row + chat.size.rows)
        .filter(|r| rows.contains(r))
        .collect();
    let left_empty = kept_rows.iter().any(|row| {
        kept_columns.iter().any(|column| {
            let at = At::new(new_column(*column), new_row(*row));
            free_at(&shaped.slots, at, Size::ONE, shaped.grid, None)
        })
    });
    if left_empty {
        compact(&mut shaped);
    } else {
        trim_all(&mut shaped);
    }
    (shaped.slots, shaped.grid)
}

/// `waiting` (tiles that found no room) put in `slots`, each in its turn
/// at the first free place for its size (else one cell); when none is
/// free the grid grows: a column while it has fewer than `back`, else a
/// row, else a column, up to `most`. The tiles, the grid and those still
/// without room.
pub fn take_room(
    slots: &[Slot],
    grid: Grid,
    back: Grid,
    most: Grid,
    waiting: &[Slot],
) -> (Vec<Slot>, Grid, Vec<Slot>) {
    let mut out = slots.to_vec();
    let mut grid = grid;
    let mut lost = Vec::new();
    for slot in waiting {
        loop {
            let spot = [slot.size, least(slot.tile())]
                .into_iter()
                .find_map(|size| first_free(&out, size, grid).map(|at| (at, size)));
            if let Some((at, size)) = spot {
                out.push(Slot {
                    at: Some(at),
                    size,
                    ..slot.clone()
                });
                break;
            }
            if grid.columns < back.columns.min(most.columns) {
                grid.columns += 1;
            } else if grid.rows < most.rows {
                grid.rows += 1;
            } else if grid.columns < most.columns {
                grid.columns += 1;
            } else {
                lost.push(slot.clone());
                break;
            }
        }
    }
    (out, grid, lost)
}

/// Every free cell of `profile` a tile "Wibble's choice", in reading
/// order: the pocket as it used to fill its free places.
pub fn fill_with_choices(profile: &mut Profile) {
    for at in free_cells(&profile.slots, profile.grid) {
        let card = profile.fresh_choice();
        profile.slots.push(Slot::at(card, at, Size::ONE));
    }
}
