//! Where the pocket's tiles go, pure: each at its spot in the grid the
//! core placed them in (`module::pocket::solve`), the chat a tile as a
//! card is, or by default in two columns, the first card at the top left,
//! an odd last card across both columns, a lone card in one; the rows as
//! tall as their tallest card, and the "See all" pebble under them on the
//! right. A compact pocket has narrower columns and gaps ([`Cells`]). A
//! fixed grid (and any grid while it is edited) keeps its empty rows and
//! its whole width ([`Shape`]). Frames are y-up in the case, as Core
//! Animation scales them about the creature's head under it.

use std::collections::HashMap;
use std::hash::Hash;

use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::module::pocket::Position;
use crate::ui::design::space;

/// A column: one card at a glance.
pub const COLUMN: f64 = 196.0;
/// Between two cards, and between the cards and the footer.
pub const GAP: f64 = space::PEBBLE_GAP;
/// Both columns and the gap between them.
pub const WIDE: f64 = 2.0 * COLUMN + GAP;
/// A compact pocket's column and gap.
pub const COMPACT_COLUMN: f64 = 164.0;
pub const COMPACT_GAP: f64 = space::S;

/// A grid's column width and the gap between its cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cells {
    pub column: f64,
    pub gap: f64,
}

impl Cells {
    pub const COMFORTABLE: Cells = Cells {
        column: COLUMN,
        gap: GAP,
    };
    pub const COMPACT: Cells = Cells {
        column: COMPACT_COLUMN,
        gap: COMPACT_GAP,
    };

    pub fn of(compact: bool) -> Cells {
        if compact {
            Cells::COMPACT
        } else {
            Cells::COMFORTABLE
        }
    }

    /// Two columns and the gap between them.
    pub fn wide(self) -> f64 {
        2.0 * self.column + self.gap
    }
}

/// The case and what goes in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Arranged {
    pub cards: Vec<NSRect>,
    /// The footer's pebble, on the right under the cards.
    pub footer: Option<NSRect>,
    pub size: NSSize,
}

/// Where a card goes in the pocket's grid: its top left cell and how many
/// cells it covers across and down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub column: usize,
    pub row: usize,
    pub wide: usize,
    pub tall: usize,
}

impl Spot {
    /// One cell at `column`, `row`.
    pub const fn cell(column: usize, row: usize) -> Spot {
        Spot {
            column,
            row,
            wide: 1,
            tall: 1,
        }
    }

    /// The width of a card there.
    pub fn width(self) -> f64 {
        self.width_in(Cells::COMFORTABLE)
    }

    /// The width of a card there, in a grid of `cells`.
    pub fn width_in(self, cells: Cells) -> f64 {
        let wide = self.wide.max(1) as f64;
        wide * cells.column + (wide - 1.0) * cells.gap
    }
}

/// `count` cards in two columns, row after row, an odd last card across
/// both, a lone card in one.
pub fn flow(count: usize) -> Vec<Spot> {
    (0..count)
        .map(|i| {
            let odd_last = count > 1 && !count.is_multiple_of(2) && i == count - 1;
            Spot {
                wide: if odd_last { 2 } else { 1 },
                ..Spot::cell(i % 2, i / 2)
            }
        })
        .collect()
}

/// The width of each card of `count`, in order.
pub fn widths(count: usize) -> Vec<f64> {
    flow(count).into_iter().map(Spot::width).collect()
}

/// How many columns and rows of cards `width` by `height` points hold,
/// a card being at least `row` points tall (one of each at least).
pub fn room(width: f64, height: f64, row: f64) -> (u8, u8) {
    room_in(width, height, row, Cells::COMFORTABLE)
}

/// As [`room`], in a grid of `cells`.
pub fn room_in(width: f64, height: f64, row: f64, cells: Cells) -> (u8, u8) {
    let gap = cells.gap;
    let fit =
        |length: f64, cell: f64| ((length + gap) / (cell + gap)).floor().clamp(1.0, 255.0) as u8;
    (fit(width, cells.column), fit(height, row))
}

/// Where the pocket opens, from where it was asked to (`position`), its
/// `size` and the room above the head and on each side of the creature:
/// a side asked for that cannot hold it gives the other side, then above;
/// [`Position::Auto`] as [`Position::resolve`] says. Never `Auto`.
pub fn side(position: Position, size: NSSize, above: f64, left: f64, right: f64) -> Position {
    let resolved = position.resolve(size.height, size.width, above, left, right);
    let fits = |room: f64| room >= size.width;
    match resolved {
        Position::Left if !fits(left) && fits(right) => Position::Right,
        Position::Right if !fits(right) && fits(left) => Position::Left,
        Position::Left if !fits(left) => Position::Above,
        Position::Right if !fits(right) => Position::Above,
        Position::Auto => Position::Above,
        other => other,
    }
}

/// The cards of `heights` (each one's own, for the width [`widths`]
/// gives it) laid out with a `footer` of that size under them, if any.
pub fn arrange(heights: &[f64], footer: Option<NSSize>) -> Arranged {
    arrange_spots(&flow(heights.len()), heights, footer)
}

/// The cards of `heights` (each one's own, for its spot's width) at
/// their `spots`: each row as tall as its tallest card of one row, a
/// card two rows tall making its second row taller if it needs more, a
/// row no card covers taking no room; the `footer` under them on the
/// right.
pub fn arrange_spots(spots: &[Spot], heights: &[f64], footer: Option<NSSize>) -> Arranged {
    arrange_grid(spots, heights, footer, Cells::COMFORTABLE, Shape::default())
}

/// Whether "Hide" and "See all" go under `cards` cards and the chat, if
/// it shows: under any card or the chat alone, not under the empty state
/// (it leads to Settings itself).
pub fn has_footer(cards: usize, chat: bool) -> bool {
    cards > 0 || chat
}

/// The footer's row left of "See all" (which starts at `see_all_x`): the
/// Edit pencil (`edit`: its width, while it is offered) right beside it,
/// then "Hide" (`hide`: its width) at the row's start. Each shows only
/// while it fits, the pencil first: it is the smaller and the way to
/// what the pocket holds. The pencil's x, if it shows, and whether
/// "Hide" fits.
pub fn footer_row(see_all_x: f64, edit: Option<f64>, hide: f64) -> (Option<f64>, bool) {
    let edit_x = edit
        .map(|width| see_all_x - GAP - width)
        .filter(|x| *x >= 0.0);
    let room = edit_x.unwrap_or(see_all_x);
    (edit_x, hide + GAP <= room)
}

/// Whether tiles of `heights` at their `spots`, in a grid of `cells`
/// shaped as `shape` says, fit `room` points tall (the footer left out).
pub fn holds(spots: &[Spot], heights: &[f64], cells: Cells, shape: Shape, room: f64) -> bool {
    arrange_grid(spots, heights, None, cells, shape).size.height <= room + 0.5
}

/// The grid the tiles are laid in, beyond the tiles themselves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shape {
    /// Its columns and rows.
    pub columns: usize,
    pub rows: usize,
    /// A fixed grid, and any grid while it is edited: a row no tile
    /// covers keeps [`Shape::least`] points and the case is the grid's
    /// whole width. Otherwise a row without a tile takes no room and the
    /// case ends at the rightmost tile.
    pub keep_empty: bool,
    /// The least a row is tall (the shortest card): an empty row kept,
    /// and each row a tile of several rows covers.
    pub least: f64,
}

/// The tiles of `heights` (each one's own, for its spot's width, the
/// chat's its least height) at their `spots` in a grid of `cells` shaped
/// as `shape` says: each row as tall as its tallest tile of one row, the
/// rows a tile of several rows covers as tall as the shortest card at
/// least and its last one taller if it needs more; a row no tile covers
/// taking no room, unless the shape keeps it; holes in a row keep their
/// width. The `footer` under them on the right.
pub fn arrange_grid(
    spots: &[Spot],
    heights: &[f64],
    footer: Option<NSSize>,
    cells: Cells,
    shape: Shape,
) -> Arranged {
    let gap = cells.gap;
    let kept = if shape.keep_empty { shape.rows } else { 0 };
    let rows = spots
        .iter()
        .map(|s| s.row + s.tall.max(1))
        .max()
        .unwrap_or(0)
        .max(kept);
    let mut row_height = vec![0.0_f64; rows];
    let mut covered = vec![shape.keep_empty; rows];
    for (spot, height) in spots.iter().zip(heights) {
        for row in covered.iter_mut().skip(spot.row).take(spot.tall.max(1)) {
            *row = true;
        }
        if spot.tall <= 1 {
            row_height[spot.row] = row_height[spot.row].max(*height);
        }
    }
    for (spot, _) in spots.iter().zip(heights).filter(|(s, _)| s.tall > 1) {
        for row in row_height.iter_mut().skip(spot.row).take(spot.tall) {
            *row = row.max(shape.least);
        }
    }
    if shape.keep_empty {
        for row in row_height.iter_mut() {
            *row = row.max(shape.least);
        }
    }
    let span = |row_height: &[f64], from: usize, tall: usize| {
        let rows = &row_height[from..from + tall];
        rows.iter().sum::<f64>() + gap * (rows.len() as f64 - 1.0)
    };
    for (spot, height) in spots.iter().zip(heights) {
        if spot.tall > 1 {
            let short = height - span(&row_height, spot.row, spot.tall);
            if short > 0.0 {
                row_height[spot.row + spot.tall - 1] += short;
            }
        }
    }
    // Top down first, then turned y-up once the height is known.
    let mut tops = vec![0.0; rows];
    let mut y = 0.0;
    for row in 0..rows {
        tops[row] = y;
        if covered[row] {
            y += row_height[row] + gap;
        }
    }
    let down: Vec<NSRect> = spots
        .iter()
        .zip(heights)
        .map(|(spot, _)| {
            let last = spot.row + spot.tall.max(1) - 1;
            let height = tops[last] + row_height[last] - tops[spot.row];
            NSRect::new(
                NSPoint::new(spot.column as f64 * (cells.column + gap), tops[spot.row]),
                NSSize::new(spot.width_in(cells), height),
            )
        })
        .collect();
    let any = covered.iter().any(|c| *c);
    let cards_bottom = if any { y - gap } else { 0.0 };
    let grid_width = if shape.keep_empty && shape.columns > 0 {
        Spot {
            wide: shape.columns,
            ..Spot::cell(0, 0)
        }
        .width_in(cells)
    } else {
        0.0
    };
    let width = down
        .iter()
        .map(|frame| frame.origin.x + frame.size.width)
        .fold(grid_width, f64::max)
        .max(footer.map_or(0.0, |f| f.width));
    let footer_down = footer.map(|size| {
        let top = if any { cards_bottom + gap } else { 0.0 };
        NSRect::new(NSPoint::new(width - size.width, top), size)
    });
    let height = footer_down.map_or(cards_bottom, |f| f.origin.y + f.size.height);
    let up = |frame: NSRect| {
        NSRect::new(
            NSPoint::new(frame.origin.x, height - frame.origin.y - frame.size.height),
            frame.size,
        )
    };
    Arranged {
        cards: down.into_iter().map(up).collect(),
        footer: footer_down.map(up),
        size: NSSize::new(width, height),
    }
}

/// Whether `point` is on one of `frames` (edges included): what the
/// pocket takes the mouse over, a hole between them letting it through.
pub fn over(frames: &[NSRect], point: NSPoint) -> bool {
    frames.iter().any(|frame| {
        point.x >= frame.origin.x
            && point.x <= frame.origin.x + frame.size.width
            && point.y >= frame.origin.y
            && point.y <= frame.origin.y + frame.size.height
    })
}

/// The order the items come out of the creature in: nearest its head
/// (`anchor`, in the case's coordinates) first. Returns each frame's rank.
pub fn ranks(frames: &[NSRect], anchor: NSPoint) -> Vec<usize> {
    let distance = |frame: &NSRect| {
        let x = frame.origin.x + frame.size.width / 2.0 - anchor.x;
        let y = frame.origin.y + frame.size.height / 2.0 - anchor.y;
        x * x + y * y
    };
    let mut order: Vec<usize> = (0..frames.len()).collect();
    order.sort_by(|&a, &b| distance(&frames[a]).total_cmp(&distance(&frames[b])));
    let mut ranks = vec![0; frames.len()];
    for (rank, index) in order.into_iter().enumerate() {
        ranks[index] = rank;
    }
    ranks
}

/// Each card's height while the pocket stays open: never less than the
/// tallest it has been since it came out (`held`, by card), so a reading
/// that wraps on one tick and not on the next never shakes the pocket.
/// The cards no longer drawn are forgotten; the pocket forgets them all
/// each time it comes out.
pub fn steady<K: Clone + Eq + Hash>(heights: &mut [f64], cards: &[K], held: &mut HashMap<K, f64>) {
    held.retain(|card, _| cards.contains(card));
    for (height, card) in heights.iter_mut().zip(cards) {
        let kept = held.entry(card.clone()).or_insert(*height);
        *kept = kept.max(*height);
        *height = *kept;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_open_never_shrinks_and_a_new_opening_starts_afresh() {
        let mut held = HashMap::new();
        let cards = ["network", "cpu"];
        let mut heights = [80.0, 60.0];
        steady(&mut heights, &cards, &mut held);
        assert_eq!(heights, [80.0, 60.0]);
        // The rate wraps on two lines: the card grows.
        let mut heights = [97.0, 60.0];
        steady(&mut heights, &cards, &mut held);
        assert_eq!(heights, [97.0, 60.0]);
        // Back on one line: it keeps its height, nothing jumps.
        let mut heights = [80.0, 58.0];
        steady(&mut heights, &cards, &mut held);
        assert_eq!(heights, [97.0, 60.0]);
        // A card taken out is forgotten.
        let mut heights = [80.0];
        steady(&mut heights, &cards[..1], &mut held);
        assert_eq!(held.len(), 1);
        // Out again: measured afresh.
        held.clear();
        let mut heights = [80.0];
        steady(&mut heights, &cards[..1], &mut held);
        assert_eq!(heights, [80.0]);
    }

    #[test]
    fn the_pencil_sits_beside_see_all_and_hide_at_the_start() {
        let (edit, hide) = footer_row(200.0, Some(28.0), 60.0);
        assert_eq!(edit, Some(200.0 - GAP - 28.0));
        assert!(hide, "both fit");
    }

    #[test]
    fn hide_gives_way_to_the_pencil_on_a_narrow_row() {
        let (edit, hide) = footer_row(28.0 + GAP + 20.0, Some(28.0), 60.0);
        assert!(edit.is_some());
        assert!(!hide);
        // Without the pencil, Hide has the row as before.
        let (edit, hide) = footer_row(60.0 + GAP, None, 60.0);
        assert_eq!(edit, None);
        assert!(hide);
    }

    #[test]
    fn no_room_no_pencil() {
        assert_eq!(footer_row(10.0, Some(28.0), 60.0), (None, false));
    }

    const FOOTER: NSSize = NSSize::new(90.0, 28.0);

    fn top(frame: NSRect) -> f64 {
        frame.origin.y + frame.size.height
    }

    #[test]
    fn four_cards_make_two_rows_of_two_with_the_footer_under_them() {
        let a = arrange(&[94.0, 80.0, 70.0, 70.0], Some(FOOTER));
        assert_eq!(a.size.width, WIDE);
        assert_eq!(a.size.height, 94.0 + GAP + 70.0 + GAP + 28.0);
        // The first card at the top left, the second beside it, as tall.
        assert_eq!(a.cards[0].origin.x, 0.0);
        assert_eq!(top(a.cards[0]), a.size.height);
        assert_eq!(a.cards[1].origin.x, COLUMN + GAP);
        assert_eq!(a.cards[1].size.height, 94.0);
        assert_eq!(a.cards[0].origin.y, a.cards[1].origin.y);
        // The second row under the first.
        assert_eq!(top(a.cards[2]), a.cards[0].origin.y - GAP);
        let footer = a.footer.unwrap();
        assert_eq!((footer.origin.x, footer.origin.y), (WIDE - 90.0, 0.0));
        assert_eq!(top(footer), a.cards[2].origin.y - GAP);
    }

    #[test]
    fn an_odd_last_card_spans_both_columns_and_a_lone_one_takes_one() {
        assert_eq!(widths(3), [COLUMN, COLUMN, WIDE]);
        assert_eq!(widths(5), [COLUMN, COLUMN, COLUMN, COLUMN, WIDE]);
        assert_eq!(widths(6), [COLUMN; 6]);
        assert_eq!(widths(1), [COLUMN]);
        let a = arrange(&[70.0, 70.0, 60.0], None);
        assert_eq!(a.cards[2].size.width, WIDE);
        assert_eq!(a.cards[2].origin, NSPoint::new(0.0, 0.0));
        assert_eq!(a.size, NSSize::new(WIDE, 70.0 + GAP + 60.0));
        let lone = arrange(&[70.0], Some(FOOTER));
        assert_eq!(lone.size.width, COLUMN);
        assert_eq!(lone.footer.unwrap().origin.x, COLUMN - 90.0);
    }

    #[test]
    fn nothing_but_a_footer_is_the_footer() {
        let a = arrange(&[], Some(FOOTER));
        assert!(a.cards.is_empty());
        assert_eq!(a.size, FOOTER);
        assert_eq!(a.footer, Some(NSRect::new(NSPoint::new(0.0, 0.0), FOOTER)));
        assert_eq!(arrange(&[], None).size, NSSize::new(0.0, 0.0));
    }

    #[test]
    fn no_two_cards_overlap() {
        for count in 1..=6 {
            let heights: Vec<f64> = (0..count).map(|i| 60.0 + 7.0 * i as f64).collect();
            let a = arrange(&heights, Some(FOOTER));
            let mut all = a.cards.clone();
            all.extend(a.footer);
            for (i, p) in all.iter().enumerate() {
                assert!(p.origin.x >= 0.0 && p.origin.y >= 0.0, "{count}: {p:?}");
                assert!(p.origin.x + p.size.width <= a.size.width + 1e-9);
                assert!(top(*p) <= a.size.height + 1e-9);
                for q in &all[i + 1..] {
                    let apart = p.origin.x + p.size.width <= q.origin.x
                        || q.origin.x + q.size.width <= p.origin.x
                        || top(*p) <= q.origin.y
                        || top(*q) <= p.origin.y;
                    assert!(apart, "{count}: {p:?} and {q:?}");
                }
            }
        }
    }

    #[test]
    fn spots_place_cards_in_any_grid_and_tall_ones_stretch_their_rows() {
        // Three columns: a wide card, then a tall one beside two small ones.
        let spots = [
            Spot {
                wide: 2,
                ..Spot::cell(0, 0)
            },
            Spot {
                tall: 2,
                ..Spot::cell(2, 0)
            },
            Spot::cell(0, 1),
            Spot::cell(1, 1),
        ];
        let a = arrange_spots(&spots, &[60.0, 200.0, 70.0, 80.0], Some(FOOTER));
        let width = 3.0 * COLUMN + 2.0 * GAP;
        assert_eq!(a.size.width, width);
        assert_eq!(a.cards[0].size.width, 2.0 * COLUMN + GAP);
        // The tall card needs more than both rows: the second one grows.
        assert_eq!(a.cards[1].size.height, 200.0);
        assert_eq!(a.cards[2].size.height, 200.0 - 60.0 - GAP);
        assert_eq!(top(a.cards[0]), top(a.cards[1]));
        assert_eq!(a.cards[1].origin.y, a.cards[2].origin.y);
        assert_eq!(a.cards[3].origin.x, COLUMN + GAP);
        assert_eq!(a.size.height, 200.0 + GAP + 28.0);
        // The default flow is the grid of two columns.
        assert_eq!(
            arrange(&[70.0, 70.0, 60.0], None),
            arrange_spots(&flow(3), &[70.0, 70.0, 60.0], None)
        );
    }

    #[test]
    fn a_screen_holds_so_many_columns_and_rows() {
        assert_eq!(room(2.0 * COLUMN + GAP, 300.0, 90.0), (2, 3));
        assert_eq!(room(10.0, 10.0, 90.0), (1, 1));
        assert_eq!(room(1440.0, 400.0, 90.0).0, 7);
    }

    fn apart(frames: &[NSRect]) -> bool {
        frames.iter().enumerate().all(|(i, p)| {
            frames[i + 1..].iter().all(|q| {
                p.origin.x + p.size.width <= q.origin.x + 1e-9
                    || q.origin.x + q.size.width <= p.origin.x + 1e-9
                    || top(*p) <= q.origin.y + 1e-9
                    || top(*q) <= p.origin.y + 1e-9
            })
        })
    }

    #[test]
    fn a_side_that_cannot_hold_the_pocket_gives_the_other_then_above() {
        let size = NSSize::new(400.0, 300.0);
        assert_eq!(
            side(Position::Left, size, 900.0, 500.0, 500.0),
            Position::Left
        );
        assert_eq!(
            side(Position::Left, size, 900.0, 100.0, 500.0),
            Position::Right
        );
        assert_eq!(
            side(Position::Right, size, 900.0, 100.0, 50.0),
            Position::Above
        );
        assert_eq!(
            side(Position::Above, size, 10.0, 900.0, 900.0),
            Position::Above
        );
        // Automatic: above with the room there, else the roomier side.
        assert_eq!(
            side(Position::Auto, size, 400.0, 900.0, 900.0),
            Position::Above
        );
        assert_eq!(
            side(Position::Auto, size, 100.0, 450.0, 600.0),
            Position::Right
        );
        assert_eq!(
            side(Position::Auto, size, 100.0, 50.0, 60.0),
            Position::Above
        );
    }

    #[test]
    fn a_compact_grid_has_narrower_columns() {
        let a = arrange_grid(
            &flow(2),
            &[60.0, 60.0],
            None,
            Cells::COMPACT,
            Shape::default(),
        );
        assert_eq!(a.size.width, Cells::COMPACT.wide());
        assert!(Cells::COMPACT.wide() < WIDE);
        assert_eq!(a.cards[1].origin.x, COMPACT_COLUMN + COMPACT_GAP);
    }

    #[test]
    fn the_cards_nearest_the_head_come_out_first() {
        let a = arrange(&[70.0, 70.0, 70.0, 70.0], Some(FOOTER));
        let mut frames = a.cards.clone();
        frames.extend(a.footer);
        // The head under the middle of the case.
        let ranks = ranks(&frames, NSPoint::new(WIDE / 2.0, -10.0));
        // The footer and the bottom row first, the top row last.
        assert!(ranks[4] < ranks[0] && ranks[4] < ranks[1]);
        assert!(ranks[2] < ranks[0] && ranks[3] < ranks[1]);
        let mut sorted = ranks.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..frames.len()).collect::<Vec<_>>());
    }

    #[test]
    fn a_kept_grid_keeps_its_empty_rows_and_its_width_and_holes_keep_theirs() {
        let cells = Cells::COMFORTABLE;
        // Three by three, a card at the top left and one at the bottom
        // right: the middle row and the middle column are empty.
        let spots = [Spot::cell(0, 0), Spot::cell(2, 2)];
        let heights = [100.0, 90.0];
        let shape = Shape {
            columns: 3,
            rows: 3,
            keep_empty: false,
            least: 88.0,
        };
        let free = arrange_grid(&spots, &heights, None, cells, shape);
        // A row without a tile takes no room, the hole in a row its width.
        assert_eq!(free.size.height, 100.0 + GAP + 90.0);
        assert_eq!(free.cards[1].origin.x, 2.0 * (COLUMN + GAP));
        assert_eq!(free.size.width, 3.0 * COLUMN + 2.0 * GAP);
        let kept = arrange_grid(
            &spots,
            &heights,
            Some(FOOTER),
            cells,
            Shape {
                keep_empty: true,
                ..shape
            },
        );
        assert_eq!(kept.size.height, 100.0 + 88.0 + 90.0 + 3.0 * GAP + 28.0);
        assert_eq!(
            top(kept.cards[1]),
            kept.cards[0].origin.y - GAP - 88.0 - GAP
        );
        // The whole width of the grid, even with its last column empty.
        let left = arrange_grid(
            &[Spot::cell(0, 0)],
            &[100.0],
            None,
            cells,
            Shape {
                keep_empty: true,
                ..shape
            },
        );
        assert_eq!(left.size.width, 3.0 * COLUMN + 2.0 * GAP);
        assert_eq!(left.size.height, 100.0 + 2.0 * 88.0 + 2.0 * GAP);
        // Nothing at all: the grid's empty rows still.
        let none = arrange_grid(
            &[],
            &[],
            None,
            cells,
            Shape {
                keep_empty: true,
                ..shape
            },
        );
        assert_eq!(none.size.height, 3.0 * 88.0 + 2.0 * GAP);
        // Without keeping them, the rows past the tiles go too.
        let short = arrange_grid(&[Spot::cell(1, 0)], &[100.0], None, cells, shape);
        assert_eq!(short.size, NSSize::new(2.0 * COLUMN + GAP, 100.0));
    }

    #[test]
    fn a_tile_of_several_rows_has_rows_at_least_as_tall_as_the_shortest_card() {
        let cells = Cells::COMFORTABLE;
        let shape = Shape {
            columns: 4,
            rows: 2,
            keep_empty: false,
            least: 88.0,
        };
        // The chat, two by two, its least 200 points, alone: its rows share
        // what it needs, the last taking the rest.
        let chat = Spot {
            wide: 2,
            tall: 2,
            ..Spot::cell(2, 0)
        };
        let alone = arrange_grid(&[chat], &[200.0], None, cells, shape);
        assert_eq!(alone.cards[0].size.height, 200.0);
        // Short content: the rows it covers are the shortest card at least.
        let short = arrange_grid(&[chat], &[60.0], None, cells, shape);
        assert_eq!(short.cards[0].size.height, 2.0 * 88.0 + GAP);
        // Beside two cards of one row, the chat is as tall as they are and
        // they as tall as its rows.
        let both = arrange_grid(
            &[Spot::cell(0, 0), Spot::cell(0, 1), chat],
            &[110.0, 100.0, 200.0],
            None,
            cells,
            shape,
        );
        assert_eq!(both.cards[2].size.height, 110.0 + GAP + 100.0);
        assert_eq!(both.cards[2].origin.y, both.cards[1].origin.y);
        assert_eq!(top(both.cards[2]), top(both.cards[0]));
        assert_eq!(both.cards[2].size.width, 2.0 * COLUMN + GAP);
        assert!(apart(&both.cards));
    }

    #[test]
    fn the_mouse_is_taken_over_a_tile_and_let_through_a_hole() {
        // Two by two, the bottom right cell empty.
        let a = arrange_grid(
            &[Spot::cell(0, 0), Spot::cell(1, 0), Spot::cell(0, 1)],
            &[90.0, 90.0, 90.0],
            Some(FOOTER),
            Cells::COMFORTABLE,
            Shape::default(),
        );
        let mut frames = a.cards.clone();
        frames.extend(a.footer);
        let middle = |f: NSRect| {
            NSPoint::new(
                f.origin.x + f.size.width / 2.0,
                f.origin.y + f.size.height / 2.0,
            )
        };
        assert!(over(&frames, middle(a.cards[0])));
        assert!(over(&frames, middle(a.footer.unwrap())));
        // The hole: right of the third card, over the footer.
        let hole = NSPoint::new(
            a.cards[1].origin.x + COLUMN / 2.0,
            a.cards[2].origin.y + 45.0,
        );
        assert!(!over(&frames, hole));
        // Between two cards: through.
        let between = NSPoint::new(COLUMN + GAP / 2.0, middle(a.cards[0]).y);
        assert!(!over(&frames, between));
    }
}
