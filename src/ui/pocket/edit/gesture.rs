//! The edit mode's gestures, pure: where the cells of the grid are drawn
//! (so a tile dragged knows where it would land, and a grip what span
//! the pointer asks for), the landings a tile may take, the span a grip
//! dragged asks for, the next size a key asks for, and what a key does
//! with the tile or the "+" it is on (the keyboard's map: moving among
//! tiles and "+", taking a tile and moving it, resizing, taking out).

use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::cells::Target;
use crate::module::pocket::{self, At, Direction, Grid, GridMode, Profile, Size, Tile, place};

/// How far past a cell's edge the pointer must go for a grip to take it:
/// a share of the cell.
const TAKES: f64 = 0.35;

/// Where each cell of a grid is drawn (in the case, y-up), row-major.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CellMap {
    pub grid: Grid,
    pub rects: Vec<NSRect>,
    /// Between two cells.
    pub gap: f64,
}

impl CellMap {
    /// The cell at `at`, when it is in the grid.
    pub fn rect(&self, at: At) -> Option<NSRect> {
        if at.column >= self.grid.columns || at.row >= self.grid.rows {
            return None;
        }
        self.rects.get(at.index(self.grid.columns)).copied()
    }

    /// What a tile `size` big at `at` covers: its first cell to its last.
    pub fn span(&self, at: At, size: Size) -> Option<NSRect> {
        let first = self.rect(at)?;
        let last = self.rect(At::new(
            at.column + size.columns.max(1) - 1,
            at.row + size.rows.max(1) - 1,
        ))?;
        Some(union(first, last))
    }

    /// The left edge and width of `column`, the top edge (y-up) and
    /// height of `row`.
    fn column(&self, column: u8) -> Option<(f64, f64)> {
        self.rect(At::new(column, 0))
            .map(|r| (r.origin.x, r.size.width))
    }

    fn row(&self, row: u8) -> Option<(f64, f64)> {
        self.rect(At::new(0, row))
            .map(|r| (r.origin.y + r.size.height, r.size.height))
    }
}

/// The smallest rectangle holding `a` and `b`.
pub fn union(a: NSRect, b: NSRect) -> NSRect {
    let left = a.origin.x.min(b.origin.x);
    let bottom = a.origin.y.min(b.origin.y);
    let right = (a.origin.x + a.size.width).max(b.origin.x + b.size.width);
    let top = (a.origin.y + a.size.height).max(b.origin.y + b.size.height);
    NSRect::new(
        NSPoint::new(left, bottom),
        NSSize::new(right - left, top - bottom),
    )
}

/// The middle of `rect`.
pub fn middle(rect: NSRect) -> (f64, f64) {
    (
        rect.origin.x + rect.size.width / 2.0,
        rect.origin.y + rect.size.height / 2.0,
    )
}

/// Every place the tile at `slot` of `profile` may be put down, `size`
/// big, in `grid`: where it fits and the others it lands on find room
/// ([`place::push_place`]), reading order.
pub fn landings(profile: &Profile, slot: usize, size: Size, grid: Grid) -> Vec<At> {
    let mut out = Vec::new();
    for row in 0..=grid.rows.saturating_sub(size.rows) {
        for column in 0..=grid.columns.saturating_sub(size.columns) {
            let at = At::new(column, row);
            if place::push_place(&profile.slots, slot, at, size, grid).is_some() {
                out.push(at);
            }
        }
    }
    out
}

/// The span a grip dragged to `pointer` asks for, the tile's first cell
/// at `at` in the grid drawn as `map`: every column whose cell the
/// pointer passes a third of (and in a free grid one column past the
/// grid, one row under it, while `room` holds one more), at least one.
pub fn wanted_span(map: &CellMap, at: At, pointer: NSPoint, free: bool, room: Grid) -> Size {
    let grid = map.grid;
    let mut columns = 1u8;
    for column in at.column + 1..grid.columns {
        match map.column(column) {
            Some((left, width)) if pointer.x > left + width * TAKES => columns += 1,
            _ => break,
        }
    }
    let mut rows = 1u8;
    for row in at.row + 1..grid.rows {
        match map.row(row) {
            Some((top, height)) if pointer.y < top - height * TAKES => rows += 1,
            _ => break,
        }
    }
    if free {
        let most = room.within(Grid::MOST.columns, Grid::MOST.rows);
        // Past the last column, as far as one more would reach.
        if at.column + columns == grid.columns
            && grid.columns < most.columns
            && let Some((left, width)) = map.column(grid.columns - 1)
        {
            let next = left + width + map.gap;
            if pointer.x > next + width * TAKES {
                columns += 1;
            }
        }
        if at.row + rows == grid.rows
            && grid.rows < most.rows
            && let Some((top, height)) = map.row(grid.rows - 1)
        {
            let next = top - height - map.gap;
            if pointer.y < next - height * TAKES {
                rows += 1;
            }
        }
    }
    Size::new(columns, rows)
}

/// The next size of [`place::allowed`] for a tile `size` big, a key
/// asking for one more column (Right), one less (Left), one more row
/// (Down) or one less (Up): the nearest on that side, the other way
/// kept when it can be; `None` at the end.
pub fn next_size(tile: Tile, grid: Grid, size: Size, direction: Direction) -> Option<Size> {
    let allowed = place::allowed(tile, grid);
    let (columns, rows) = (i32::from(size.columns), i32::from(size.rows));
    let along = |s: &Size| -> i32 {
        match direction {
            Direction::Right => i32::from(s.columns) - columns,
            Direction::Left => columns - i32::from(s.columns),
            Direction::Down => i32::from(s.rows) - rows,
            Direction::Up => rows - i32::from(s.rows),
        }
    };
    let across = |s: &Size| -> i32 {
        match direction {
            Direction::Right | Direction::Left => (i32::from(s.rows) - rows).abs(),
            Direction::Down | Direction::Up => (i32::from(s.columns) - columns).abs(),
        }
    };
    allowed
        .into_iter()
        .filter(|s| along(s) > 0)
        .min_by_key(|s| (across(s), along(s)))
}

/// Where the keys are, in the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    /// On the tile at this slot.
    Tile(usize),
    /// On a "+".
    Plus(Target),
}

/// A key, as the edit mode reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Arrow(Direction),
    /// Shift and an arrow.
    Grow(Direction),
    Space,
    Delete,
}

/// What a key does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// The keys go to this tile or "+".
    Focus(Focus),
    /// The tile is taken: the arrows move it.
    Take(usize),
    /// The tile taken goes to `at`.
    Move {
        slot: usize,
        at: At,
    },
    /// The tile taken is put down where it is.
    PutDown(usize),
    /// The tile takes this size.
    Size {
        slot: usize,
        size: Size,
    },
    /// The tile is taken out.
    Remove(usize),
    /// It cannot go that way, or take another size.
    Blocked(usize),
    Nothing,
}

/// The places the keys move among: each tile with a place, then each
/// "+" (its cell), as spans for [`pocket::step_spans`]; the crown's "+"
/// past the edge of `grid` (a row over it, a column right of it), so the
/// arrows reach them from the first row and the last column.
pub fn places(
    profile: &Profile,
    grid: Grid,
    plus: &[(Target, At)],
) -> Vec<(Focus, (u8, u8, u8, u8))> {
    let down = u8::from(plus.iter().any(|(t, _)| matches!(t, Target::Top(_))));
    let mut out: Vec<(Focus, (u8, u8, u8, u8))> = profile
        .slots
        .iter()
        .enumerate()
        .filter_map(|(slot, s)| {
            let at = s.at?;
            Some((
                Focus::Tile(slot),
                (at.column, at.row + down, s.size.columns, s.size.rows),
            ))
        })
        .collect();
    out.extend(plus.iter().map(|(target, at)| {
        let span = match target {
            Target::Cell(_) => (at.column, at.row + down, 1, 1),
            Target::Top(column) => (*column, 0, 1, 1),
            Target::Right(row) => (grid.columns, *row + down, 1, 1),
        };
        (Focus::Plus(*target), span)
    }));
    out
}

/// What `key` does, the keys on `focus`, the tile at `taken` held by
/// them, in `profile` drawn in `grid` with its "+" at `plus`, on a
/// screen holding `room`.
pub fn act(
    key: Key,
    focus: Option<Focus>,
    taken: Option<usize>,
    profile: &Profile,
    grid: Grid,
    plus: &[(Target, At)],
) -> Act {
    let all = places(profile, grid, plus);
    if let Some(slot) = taken {
        return match key {
            Key::Arrow(direction) => match step_tile(profile, slot, direction, grid) {
                Some(at) => Act::Move { slot, at },
                None => Act::Blocked(slot),
            },
            Key::Space => Act::PutDown(slot),
            Key::Grow(direction) => grow_tile(profile, slot, direction, grid),
            Key::Delete => Act::Remove(slot),
        };
    }
    let Some(focus) = focus.filter(|f| all.iter().any(|(each, _)| each == f)) else {
        return match key {
            Key::Arrow(_) => all
                .iter()
                .min_by_key(|(_, s)| (s.1, s.0))
                .map_or(Act::Nothing, |(f, _)| Act::Focus(*f)),
            _ => Act::Nothing,
        };
    };
    match (key, focus) {
        (Key::Arrow(direction), _) => {
            let spans: Vec<(u8, u8, u8, u8)> = all.iter().map(|(_, s)| *s).collect();
            let from = all.iter().position(|(f, _)| *f == focus).unwrap_or(0);
            match pocket::step_spans(&spans, from, direction) {
                Some(next) => Act::Focus(all[next].0),
                None => Act::Nothing,
            }
        }
        (Key::Space, Focus::Tile(slot)) => Act::Take(slot),
        (Key::Grow(direction), Focus::Tile(slot)) => grow_tile(profile, slot, direction, grid),
        (Key::Delete, Focus::Tile(slot)) => Act::Remove(slot),
        _ => Act::Nothing,
    }
}

fn grow_tile(profile: &Profile, slot: usize, direction: Direction, grid: Grid) -> Act {
    let Some(s) = profile.slots.get(slot) else {
        return Act::Nothing;
    };
    let tile = s.tile();
    // In a free grid a size may pass the edge by a column or a row: the
    // grid grows (as far as the screen holds, when it is applied).
    let past = || {
        let most = Grid::MOST;
        let bigger = match direction {
            Direction::Right if grid.columns < most.columns => {
                Grid::any(grid.columns + 1, grid.rows)
            }
            Direction::Down if grid.rows < most.rows => Grid::any(grid.columns, grid.rows + 1),
            _ => return None,
        };
        next_size(tile, bigger, s.size, direction)
    };
    let next = next_size(tile, grid, s.size, direction).or_else(|| match profile.mode {
        GridMode::Free => past(),
        GridMode::Fixed => None,
    });
    match next {
        Some(size) => Act::Size { slot, size },
        None => Act::Blocked(slot),
    }
}

/// Where the tile at `slot` goes one step `direction`: the nearest place
/// that way where it can be put down (the others making room), past
/// those where it cannot; `None` at the edge.
pub fn step_tile(profile: &Profile, slot: usize, direction: Direction, grid: Grid) -> Option<At> {
    let s = profile.slots.get(slot)?;
    let here = s.at?;
    let size = s.size;
    let (dc, dr): (i16, i16) = match direction {
        Direction::Left => (-1, 0),
        Direction::Right => (1, 0),
        Direction::Up => (0, -1),
        Direction::Down => (0, 1),
    };
    let most = i16::from(grid.columns.max(grid.rows));
    for step in 1..=most {
        let column = i16::from(here.column) + dc * step;
        let row = i16::from(here.row) + dr * step;
        if column < 0
            || row < 0
            || column + i16::from(size.columns) > i16::from(grid.columns)
            || row + i16::from(size.rows) > i16::from(grid.rows)
        {
            return None;
        }
        let at = At::new(column as u8, row as u8);
        if place::push_place(&profile.slots, slot, at, size, grid).is_some() {
            return Some(at);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::pocket::{CardId, Slot};

    fn profile(grid: Grid, tiles: &[(&str, (u8, u8), Size)]) -> Profile {
        Profile {
            id: "p".into(),
            grid,
            slots: tiles
                .iter()
                .map(|(card, (c, r), size)| {
                    let id = match *card {
                        "chat" => CardId::chat(),
                        card => CardId::parse(card).unwrap(),
                    };
                    Slot::at(id, At::new(*c, *r), *size)
                })
                .collect(),
            ..Profile::default()
        }
    }

    /// A grid of cells 100 wide, 80 tall, 10 apart, its top row at the
    /// top (y-up).
    fn map(grid: Grid) -> CellMap {
        let mut rects = Vec::new();
        for row in 0..grid.rows {
            for column in 0..grid.columns {
                let y = f64::from(grid.rows - 1 - row) * 90.0;
                rects.push(NSRect::new(
                    NSPoint::new(f64::from(column) * 110.0, y),
                    NSSize::new(100.0, 80.0),
                ));
            }
        }
        CellMap {
            grid,
            rects,
            gap: 10.0,
        }
    }

    #[test]
    fn a_span_covers_its_first_cell_to_its_last() {
        let map = map(Grid::any(3, 2));
        let span = map.span(At::new(1, 0), Size::WIDE).unwrap();
        assert_eq!(span.origin.x, 110.0);
        assert_eq!(span.size.width, 210.0);
        assert_eq!(span.origin.y, 90.0);
        assert_eq!(map.span(At::new(2, 0), Size::WIDE), None, "past the edge");
        assert_eq!(middle(span), (215.0, 130.0));
    }

    #[test]
    fn the_arrows_reach_the_crown_past_the_first_row_and_the_last_column() {
        let p = profile(
            Grid::any(2, 1),
            &[
                ("timer/timer", (0, 0), Size::ONE),
                ("battery/battery", (1, 0), Size::ONE),
            ],
        );
        let crown = [
            (Target::Top(0), At::new(0, 0)),
            (Target::Top(1), At::new(1, 0)),
            (Target::Right(0), At::new(0, 0)),
        ];
        let go = |focus: Focus, direction: Direction| {
            act(Key::Arrow(direction), Some(focus), None, &p, p.grid, &crown)
        };
        assert_eq!(
            go(Focus::Tile(0), Direction::Up),
            Act::Focus(Focus::Plus(Target::Top(0)))
        );
        assert_eq!(
            go(Focus::Tile(1), Direction::Right),
            Act::Focus(Focus::Plus(Target::Right(0)))
        );
        assert_eq!(
            go(Focus::Plus(Target::Top(0)), Direction::Right),
            Act::Focus(Focus::Plus(Target::Top(1)))
        );
        assert_eq!(
            go(Focus::Plus(Target::Top(1)), Direction::Down),
            Act::Focus(Focus::Tile(1))
        );
    }

    #[test]
    fn a_tile_lands_only_where_the_others_find_room() {
        let p = profile(
            Grid::any(2, 2),
            &[
                ("timer/timer", (0, 0), Size::ONE),
                ("battery/battery", (1, 0), Size::TALL),
                ("note/note", (0, 1), Size::ONE),
            ],
        );
        // The timer anywhere: the others move aside.
        let all = landings(&p, 0, Size::ONE, p.grid);
        assert_eq!(all.len(), 4);
        // Wide, on either row: the battery, two tall, finds no column
        // left and comes down to one cell.
        let wide = landings(&p, 0, Size::WIDE, p.grid);
        assert_eq!(wide, vec![At::new(0, 0), At::new(0, 1)]);
        // Big, over a grid of three tiles: nothing finds room.
        assert!(landings(&p, 0, Size::BIG, p.grid).is_empty());
    }

    #[test]
    fn a_grip_takes_the_cells_it_passes_a_third_of_and_one_past_a_free_grid() {
        let map = map(Grid::any(3, 2));
        let at = At::new(0, 0);
        let room = Grid::MOST;
        // Inside its own cell: one cell.
        let here = NSPoint::new(90.0, 100.0);
        assert_eq!(wanted_span(&map, at, here, true, room), Size::ONE);
        // A third into the next column: wide.
        let right = NSPoint::new(160.0, 100.0);
        assert_eq!(wanted_span(&map, at, right, true, room), Size::WIDE);
        // Down into the next row too: big.
        let down = NSPoint::new(160.0, 50.0);
        assert_eq!(wanted_span(&map, at, down, true, room), Size::BIG);
        // Past the last column: one more, in a free grid only, and only
        // while the screen holds one.
        let past = NSPoint::new(380.0, 100.0);
        assert_eq!(wanted_span(&map, at, past, true, room), Size::new(4, 1));
        assert_eq!(wanted_span(&map, at, past, false, room), Size::new(3, 1));
        assert_eq!(
            wanted_span(&map, at, past, true, Grid::any(3, 2)),
            Size::new(3, 1)
        );
        // Under the grid: a row more.
        let under = NSPoint::new(50.0, -60.0);
        assert_eq!(wanted_span(&map, at, under, true, room), Size::new(1, 3));
    }

    #[test]
    fn shift_and_an_arrow_give_the_next_size_on_that_side() {
        let grid = Grid::any(3, 2);
        let next = |size, direction| next_size(Tile::Card, grid, size, direction);
        assert_eq!(next(Size::ONE, Direction::Right), Some(Size::WIDE));
        assert_eq!(next(Size::WIDE, Direction::Right), Some(Size::full(3)));
        assert_eq!(next(Size::full(3), Direction::Right), None);
        assert_eq!(next(Size::WIDE, Direction::Down), Some(Size::BIG));
        assert_eq!(next(Size::BIG, Direction::Left), Some(Size::TALL));
        assert_eq!(next(Size::TALL, Direction::Up), Some(Size::ONE));
        assert_eq!(next(Size::ONE, Direction::Left), None);
        // Wibble's choice: one cell or wide.
        assert_eq!(
            next_size(Tile::Choice, grid, Size::ONE, Direction::Down),
            None
        );
        // The chat: two by two at least.
        assert_eq!(
            next_size(Tile::Chat, grid, Size::BIG, Direction::Right),
            Some(Size::new(3, 2))
        );
        assert_eq!(
            next_size(Tile::Chat, grid, Size::BIG, Direction::Left),
            None
        );
    }

    fn work() -> Profile {
        profile(
            Grid::any(3, 2),
            &[
                ("timer/timer", (0, 0), Size::ONE),
                ("agenda/next", (1, 0), Size::WIDE),
                ("note/note", (0, 1), Size::ONE),
            ],
        )
    }

    #[test]
    fn the_arrows_go_among_the_tiles_and_the_plus() {
        let p = work();
        let plus = [
            (Target::Cell(At::new(1, 1)), At::new(1, 1)),
            (Target::Cell(At::new(2, 1)), At::new(2, 1)),
        ];
        let right = Key::Arrow(Direction::Right);
        // Nothing yet: the first in reading order.
        assert_eq!(
            act(right, None, None, &p, p.grid, &plus),
            Act::Focus(Focus::Tile(0))
        );
        assert_eq!(
            act(right, Some(Focus::Tile(0)), None, &p, p.grid, &plus),
            Act::Focus(Focus::Tile(1))
        );
        // Down from the note: nothing; right from it, its "+".
        assert_eq!(
            act(right, Some(Focus::Tile(2)), None, &p, p.grid, &plus),
            Act::Focus(Focus::Plus(Target::Cell(At::new(1, 1))))
        );
        assert_eq!(
            act(
                Key::Arrow(Direction::Down),
                Some(Focus::Tile(2)),
                None,
                &p,
                p.grid,
                &plus
            ),
            Act::Nothing
        );
        // Space takes a tile, Delete takes it out, Shift resizes.
        assert_eq!(
            act(Key::Space, Some(Focus::Tile(1)), None, &p, p.grid, &plus),
            Act::Take(1)
        );
        assert_eq!(
            act(Key::Delete, Some(Focus::Tile(1)), None, &p, p.grid, &plus),
            Act::Remove(1)
        );
        assert_eq!(
            act(
                Key::Grow(Direction::Right),
                Some(Focus::Tile(0)),
                None,
                &p,
                p.grid,
                &plus
            ),
            Act::Size {
                slot: 0,
                size: Size::WIDE
            }
        );
        // On a "+", Space and Delete do nothing here (its own view opens
        // the picker).
        let on_plus = Some(Focus::Plus(Target::Cell(At::new(1, 1))));
        assert_eq!(
            act(Key::Space, on_plus, None, &p, p.grid, &plus),
            Act::Nothing
        );
    }

    #[test]
    fn a_tile_taken_moves_with_the_arrows_and_is_put_down_with_space() {
        let p = work();
        let down = Key::Arrow(Direction::Down);
        assert_eq!(
            act(down, None, Some(0), &p, p.grid, &[]),
            Act::Move {
                slot: 0,
                at: At::new(0, 1)
            }
        );
        // At the edge: it cannot.
        assert_eq!(
            act(Key::Arrow(Direction::Left), None, Some(0), &p, p.grid, &[]),
            Act::Blocked(0)
        );
        assert_eq!(
            act(Key::Space, None, Some(0), &p, p.grid, &[]),
            Act::PutDown(0)
        );
        // The wide agenda one step left lands on the timer, which moves.
        assert_eq!(
            step_tile(&p, 1, Direction::Left, p.grid),
            Some(At::new(0, 0))
        );
        assert_eq!(step_tile(&p, 1, Direction::Right, p.grid), None);
    }

    #[test]
    fn a_free_grid_grows_a_column_for_a_tile_already_across_it() {
        let mut p = work();
        p.slots[1] = Slot::at(
            CardId::parse("agenda/next").unwrap(),
            At::new(0, 0),
            Size::full(3),
        );
        p.slots.remove(0);
        assert_eq!(
            act(
                Key::Grow(Direction::Right),
                Some(Focus::Tile(0)),
                None,
                &p,
                p.grid,
                &[]
            ),
            Act::Size {
                slot: 0,
                size: Size::new(4, 1)
            }
        );
    }

    #[test]
    fn a_fixed_grid_never_grows_from_the_keys() {
        let mut p = work();
        p.mode = GridMode::Fixed;
        assert_eq!(
            act(
                Key::Grow(Direction::Right),
                Some(Focus::Tile(1)),
                None,
                &p,
                p.grid,
                &[]
            ),
            Act::Size {
                slot: 1,
                size: Size::full(3)
            }
        );
        p.slots[1].size = Size::full(3);
        assert_eq!(
            act(
                Key::Grow(Direction::Right),
                Some(Focus::Tile(1)),
                None,
                &p,
                p.grid,
                &[]
            ),
            Act::Blocked(1)
        );
    }
}
