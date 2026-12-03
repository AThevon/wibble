//! The edit mode's places to add, pure: a "+" on every free cell of the
//! grid, and, in a free grid while the screen holds one more, the crown:
//! a "+" over each column (a row added on top) and beside each row (a
//! column added on the right). A crown's "+" pressed shows the row or
//! column it would add, nothing saved until a card is picked
//! ([`previewed`]); the picker then puts it there, the grid grown.

use crate::module::pocket::place::Grow;
use crate::module::pocket::{At, Grid, GridMode, Profile, Solved};

/// Where a "+" puts what is picked there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// A free cell of the grid.
    Cell(At),
    /// The crown's "+" over this column: a row added on top.
    Top(u8),
    /// The crown's "+" beside this row: a column added on the right.
    Right(u8),
}

impl Target {
    /// How the grid grows for it.
    pub fn grow(self) -> Grow {
        match self {
            Target::Cell(_) => Grow::None,
            Target::Top(_) => Grow::Top,
            Target::Right(_) => Grow::Right,
        }
    }

    /// The cell it puts at in `grid` grown as [`Target::grow`] says.
    pub fn at(self, grid: Grid) -> At {
        match self {
            Target::Cell(at) => at,
            Target::Top(column) => At::new(column, 0),
            Target::Right(row) => At::new(grid.columns, row),
        }
    }

    /// The cell it shows in the grid drawn while it is pending
    /// ([`previewed`]): the same as [`Target::at`].
    pub fn cell(self, grid: Grid) -> At {
        self.at(grid)
    }
}

/// What the edit mode draws around the tiles of a profile.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Chrome {
    /// A "+" on each of these cells, row-major.
    pub plus: Vec<At>,
    /// The crown over the top edge, one "+" per column.
    pub top: bool,
    /// The crown along the right edge, one "+" per row.
    pub right: bool,
    /// Nothing in the pocket: a big "+" and templates to start from.
    pub empty: bool,
}

/// The chrome of `profile` drawn as `solved` (in the edit mode), on a
/// screen holding `room`: a "+" on every cell nothing covers; the crown
/// only in a free grid, each side only while the screen and the most a
/// grid may be hold one more row or column.
pub fn chrome(profile: &Profile, solved: &Solved, room: Grid) -> Chrome {
    let empty = profile.slots.is_empty();
    let grid = solved.grid;
    let free = profile.mode == GridMode::Free && !empty;
    let most = room.within(Grid::MOST.columns, Grid::MOST.rows);
    Chrome {
        plus: if empty {
            Vec::new()
        } else {
            solved.empty.clone()
        },
        top: free && grid.rows < most.rows,
        right: free && grid.columns < most.columns,
        empty,
    }
}

/// The grid drawn while the crown's `pending` "+" waits for a pick: one
/// row more on top (every tile a row down: the rows shifted, 1) or one
/// column more on the right; and the cells of that row or column, each a
/// "+". The grid as it is without one.
pub fn previewed(grid: Grid, pending: Option<Target>) -> (Grid, u8, Vec<At>) {
    match pending {
        Some(Target::Top(_)) => (
            Grid::any(grid.columns, grid.rows + 1),
            1,
            (0..grid.columns).map(|column| At::new(column, 0)).collect(),
        ),
        Some(Target::Right(_)) => (
            Grid::any(grid.columns + 1, grid.rows),
            0,
            (0..grid.rows)
                .map(|row| At::new(grid.columns, row))
                .collect(),
        ),
        _ => (grid, 0, Vec::new()),
    }
}

/// The target a "+" drawn at `at` in the grid drawn while `pending`
/// waits stands for: a cell of the row or column the crown adds keeps
/// growing the grid the same way, from that cell.
pub fn target_at(at: At, grid: Grid, pending: Option<Target>) -> Target {
    match pending {
        Some(Target::Top(_)) if at.row == 0 => Target::Top(at.column),
        Some(Target::Top(_)) => Target::Cell(At::new(at.column, at.row - 1)),
        Some(Target::Right(_)) if at.column == grid.columns => Target::Right(at.row),
        _ => Target::Cell(at),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::pocket::{CardId, How, Offered, Size, Slot, solve};

    fn profile(grid: Grid, mode: GridMode, tiles: &[(&str, (u8, u8))]) -> Profile {
        Profile {
            id: "p".into(),
            grid,
            mode,
            slots: tiles
                .iter()
                .map(|(card, (c, r))| {
                    Slot::at(CardId::parse(card).unwrap(), At::new(*c, *r), Size::ONE)
                })
                .collect(),
            ..Profile::default()
        }
    }

    fn solved(profile: &Profile, room: Grid) -> Solved {
        let ids: Vec<CardId> = profile.slots.iter().map(|s| s.card.clone()).collect();
        let offered: Vec<Offered> = ids
            .iter()
            .map(|card| Offered { card, urgency: 0 })
            .collect();
        solve(
            profile,
            room,
            &offered,
            How {
                brain: true,
                editing: true,
            },
        )
    }

    #[test]
    fn a_plus_on_every_free_cell_and_the_crown_while_the_screen_holds_more() {
        let p = profile(
            Grid::any(3, 2),
            GridMode::Free,
            &[("timer/timer", (0, 0)), ("note/note", (2, 1))],
        );
        let room = Grid::any(5, 4);
        let chrome = chrome(&p, &solved(&p, room), room);
        assert_eq!(
            chrome.plus,
            vec![At::new(1, 0), At::new(2, 0), At::new(0, 1), At::new(1, 1)]
        );
        assert!(chrome.top && chrome.right && !chrome.empty);
    }

    #[test]
    fn the_crown_goes_at_the_screens_edge_and_in_a_fixed_grid() {
        let p = profile(Grid::any(3, 2), GridMode::Free, &[("timer/timer", (0, 0))]);
        // The screen holds three columns, two rows: no crown.
        let room = Grid::any(3, 2);
        let c = chrome(&p, &solved(&p, room), room);
        assert!(!c.top && !c.right);
        // One more row, no more column.
        let room = Grid::any(3, 3);
        let c = chrome(&p, &solved(&p, room), room);
        assert!(c.top && !c.right);
        // A fixed grid never grows by its edge; its "+" stay.
        let fixed = Profile {
            mode: GridMode::Fixed,
            ..p.clone()
        };
        let room = Grid::any(5, 4);
        let c = chrome(&fixed, &solved(&fixed, room), room);
        assert!(!c.top && !c.right);
        assert_eq!(c.plus.len(), 5);
        // Five columns and four rows at most, whatever the screen.
        let big = profile(Grid::any(5, 4), GridMode::Free, &[("timer/timer", (0, 0))]);
        let room = Grid::any(8, 8);
        let c = chrome(&big, &solved(&big, room), room);
        assert!(!c.top && !c.right);
    }

    #[test]
    fn an_empty_pocket_shows_a_big_plus_and_no_crown() {
        let p = profile(Grid::any(2, 2), GridMode::Free, &[]);
        let room = Grid::any(5, 4);
        let c = chrome(&p, &solved(&p, room), room);
        assert!(c.empty);
        assert!(c.plus.is_empty() && !c.top && !c.right);
    }

    #[test]
    fn a_crown_plus_previews_its_row_or_column_unsaved() {
        let grid = Grid::any(3, 2);
        assert_eq!(previewed(grid, None), (grid, 0, vec![]));
        let (top, shift, cells) = previewed(grid, Some(Target::Top(1)));
        assert_eq!((top, shift), (Grid::any(3, 3), 1));
        assert_eq!(cells, vec![At::new(0, 0), At::new(1, 0), At::new(2, 0)]);
        let (right, shift, cells) = previewed(grid, Some(Target::Right(0)));
        assert_eq!((right, shift), (Grid::any(4, 2), 0));
        assert_eq!(cells, vec![At::new(3, 0), At::new(3, 1)]);
        // Where each puts what is picked, in the grid it grows.
        assert_eq!(Target::Top(1).at(grid), At::new(1, 0));
        assert_eq!(Target::Top(1).grow(), Grow::Top);
        assert_eq!(Target::Right(1).at(grid), At::new(3, 1));
        assert_eq!(Target::Cell(At::new(2, 1)).grow(), Grow::None);
    }

    #[test]
    fn a_plus_of_the_row_the_crown_adds_keeps_growing_the_grid() {
        let grid = Grid::any(3, 2);
        let top = Some(Target::Top(0));
        assert_eq!(target_at(At::new(2, 0), grid, top), Target::Top(2));
        // A free cell under it: its place before the row was added.
        assert_eq!(
            target_at(At::new(1, 2), grid, top),
            Target::Cell(At::new(1, 1))
        );
        let right = Some(Target::Right(0));
        assert_eq!(target_at(At::new(3, 1), grid, right), Target::Right(1));
        assert_eq!(
            target_at(At::new(0, 1), grid, right),
            Target::Cell(At::new(0, 1))
        );
        assert_eq!(
            target_at(At::new(0, 1), grid, None),
            Target::Cell(At::new(0, 1))
        );
    }
}
