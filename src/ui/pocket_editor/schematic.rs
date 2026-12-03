//! The small drawings before an option, pure: a card's size, a density,
//! a place, a colour, the creature's size, as a few rectangles in a box
//! of [`BOX`] points, top down. The view fills the cards and outlines the
//! chat, in `ink2` (`accent` once chosen, `hint` while it cannot be
//! chosen); a colour is a dot of that colour.

use crate::module::pocket::{Density, Position, Size, Tint};

/// A rectangle, top down: x, y from the top left, width, height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }

    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    pub fn mid(&self) -> (f64, f64) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
}

/// The box a drawing fits in: width, height.
pub const BOX: (f64, f64) = (30.0, 20.0);

/// What a drawing shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    /// A card's size, in a grid of two by two (more when it is bigger).
    Size(Size),
    /// A size in a grid of `columns` by `rows` cells: the sizes of a list
    /// drawn to one scale, so a bigger one looks bigger.
    SizeIn {
        size: Size,
        columns: u8,
        rows: u8,
    },
    /// The conversation as a line: a bar under a row of cards.
    Line,
    Density(Density),
    Position(Position),
    Tint(Tint),
    /// The creature as big as the `step`th of `of` sizes, standing on
    /// the box's floor: a choice of sizes.
    Silhouette {
        step: u8,
        of: u8,
    },
    /// A grid to start from: its cards, and the chat's cells outlined
    /// (column, row, columns, rows) when it holds the chat.
    Grid {
        columns: u8,
        rows: u8,
        chat: Option<(u8, u8, u8, u8)>,
    },
}

/// One part of a drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    /// A card, filled.
    Card(Rect),
    /// The chat, outlined, with two lines of words in it.
    Chat(Rect),
    /// A cell left empty, outlined.
    Cell(Rect),
    /// The creature, a dot.
    Creature(Rect),
    /// The creature's silhouette: the icon of the kind on the desktop.
    Silhouette(Rect),
    /// A dot of the tint's colour.
    Swatch(Rect, Tint),
}

const W: f64 = BOX.0;
const H: f64 = BOX.1;
/// Between two parts.
const G: f64 = 2.0;

/// A grid of `c` by `r` cards in `area`.
fn grid(area: Rect, c: usize, r: usize) -> Vec<Mark> {
    let w = (area.w - G * (c as f64 - 1.0)) / c as f64;
    let h = (area.h - G * (r as f64 - 1.0)) / r as f64;
    let mut marks = Vec::new();
    for row in 0..r {
        for col in 0..c {
            marks.push(Mark::Card(Rect::new(
                area.x + col as f64 * (w + G),
                area.y + row as f64 * (h + G),
                w,
                h,
            )));
        }
    }
    marks
}

/// `size` in a grid of `columns` by `rows` cells filling the box: the
/// card over the cells it takes, the other cells outlined. A size bigger
/// than the grid is drawn as big as the grid.
fn size_in(size: Size, columns: u8, rows: u8) -> Vec<Mark> {
    let (columns, rows) = (columns.max(1), rows.max(1));
    let (wide, tall) = size.span();
    let (wide, tall) = (wide.clamp(1, columns), tall.clamp(1, rows));
    let cw = (W - G * f64::from(columns - 1)) / f64::from(columns);
    let ch = (H - G * f64::from(rows - 1)) / f64::from(rows);
    let cell = |c: u8, r: u8| Rect::new(f64::from(c) * (cw + G), f64::from(r) * (ch + G), cw, ch);
    let mut marks = Vec::new();
    for r in 0..rows {
        for c in 0..columns {
            if c < wide && r < tall {
                continue;
            }
            marks.push(Mark::Cell(cell(c, r)));
        }
    }
    // The card covers its cells and the gaps between them.
    let last = cell(wide - 1, tall - 1);
    marks.insert(
        0,
        Mark::Card(Rect::new(0.0, 0.0, last.x + last.w, last.y + last.h)),
    );
    marks
}

/// What `glyph` is made of.
pub fn marks(glyph: Glyph) -> Vec<Mark> {
    match glyph {
        Glyph::Size(size) => {
            let (wide, tall) = size.span();
            size_in(size, wide.max(2), tall.max(2))
        }
        Glyph::SizeIn {
            size,
            columns,
            rows,
        } => size_in(size, columns, rows),
        Glyph::Line => {
            let bar = 5.0;
            let mut marks = grid(Rect::new(0.0, 0.0, W, H - bar - G), 2, 1)
                .into_iter()
                .map(|mark| match mark {
                    Mark::Card(r) => Mark::Cell(r),
                    other => other,
                })
                .collect::<Vec<_>>();
            marks.insert(0, Mark::Card(Rect::new(0.0, H - bar, W, bar)));
            marks
        }
        Glyph::Density(Density::Comfortable) => grid(Rect::new(0.0, 0.0, W, H), 2, 2),
        Glyph::Density(Density::Compact) => grid(Rect::new(0.0, 3.0, W, H - 6.0), 3, 2),
        Glyph::Position(position) => {
            let dot = 6.0;
            let pocket = |x: f64, y: f64| Mark::Card(Rect::new(x, y, 14.0, 10.0));
            let creature = |x: f64, y: f64| Mark::Creature(Rect::new(x, y, dot, dot));
            match position {
                Position::Above => vec![pocket(8.0, 0.0), creature(12.0, H - dot)],
                Position::Left => vec![pocket(0.0, 5.0), creature(W - dot - 4.0, 7.0)],
                Position::Right => vec![creature(4.0, 7.0), pocket(W - 14.0, 5.0)],
                Position::Auto => vec![
                    Mark::Cell(Rect::new(8.0, 0.0, 14.0, 9.0)),
                    Mark::Cell(Rect::new(0.0, 11.0, 8.0, 9.0)),
                    Mark::Cell(Rect::new(W - 8.0, 11.0, 8.0, 9.0)),
                    creature(12.0, H - dot - 2.0),
                ],
            }
        }
        Glyph::Tint(tint) => vec![Mark::Swatch(Rect::new(7.0, 2.0, 16.0, 16.0), tint)],
        Glyph::Silhouette { step, of } => {
            // From two fifths of the box's height to all of it, standing
            // on its bottom.
            let share = if of > 1 {
                f64::from(step.min(of - 1)) / f64::from(of - 1)
            } else {
                1.0
            };
            let d = H * (2.0 / 5.0 + share * 3.0 / 5.0);
            vec![Mark::Silhouette(Rect::new((W - d) / 2.0, H - d, d, d))]
        }
        Glyph::Grid {
            columns,
            rows,
            chat,
        } => {
            let (c, r) = (f64::from(columns.max(1)), f64::from(rows.max(1)));
            // Square-ish cells, the grid in the middle of the box.
            let cell = ((W - G * (c - 1.0)) / c).min((H - G * (r - 1.0)) / r);
            let (w, h) = (c * cell + G * (c - 1.0), r * cell + G * (r - 1.0));
            let (x0, y0) = ((W - w) / 2.0, (H - h) / 2.0);
            let rect = |col: f64, row: f64, cols: f64, rws: f64| {
                Rect::new(
                    x0 + col * (cell + G),
                    y0 + row * (cell + G),
                    cols * cell + G * (cols - 1.0),
                    rws * cell + G * (rws - 1.0),
                )
            };
            let mut marks = Vec::new();
            for row in 0..rows.max(1) {
                for column in 0..columns.max(1) {
                    let in_chat = chat.is_some_and(|(cc, cr, cw, ch)| {
                        (cc..cc + cw).contains(&column) && (cr..cr + ch).contains(&row)
                    });
                    if !in_chat {
                        marks.push(Mark::Card(rect(
                            f64::from(column),
                            f64::from(row),
                            1.0,
                            1.0,
                        )));
                    }
                }
            }
            if let Some((cc, cr, cw, ch)) = chat {
                marks.push(Mark::Chat(rect(
                    f64::from(cc),
                    f64::from(cr),
                    f64::from(cw),
                    f64::from(ch),
                )));
            }
            marks
        }
    }
}
