//! What each tile of a profile shows in the grid of the moment, pure:
//! the grid fitted to what the screen holds (not saved), the chat taken
//! out while the brain is off (its rows and columns given back), each
//! card at its place, each tile "Wibble's choice" with the next card in
//! pocket order or, for the one kept for what matters now, the most
//! urgent; a cell no tile covers stays empty. Also how the arrows move
//! between the tiles.

use super::place::{self, Span};
use super::{At, CardId, Grid, Profile, Size, Slot, Tile};

/// A card a module offers now, in pocket order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offered<'a> {
    pub card: &'a CardId,
    /// 0 for an ordinary card; higher wants the tile for what matters now.
    pub urgency: u8,
}

/// Why a card chosen is not in the pocket now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeftOut {
    /// Its module offers no such card now (off, waiting for a
    /// permission, or nothing to show yet): a ghost at its place, which
    /// the pocket draws as a stand-in saying why, with what fixes it.
    NotOffered,
    /// No room for it in the grid the screen holds.
    NoRoom,
}

/// Why a card is where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The user put it there: its slot in the profile.
    Chosen(usize),
    /// A tile "Wibble's choice" took it: that tile's slot.
    Choice(usize),
}

impl Source {
    /// The slot of the tile it shows on.
    pub fn slot(self) -> usize {
        match self {
            Source::Chosen(slot) | Source::Choice(slot) => slot,
        }
    }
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

    /// Its top left cell.
    pub fn at(&self) -> At {
        At::new(self.column, self.row)
    }
}

/// What the pocket is for: drawn as it shows, or edited in place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct How {
    /// A module holds a conversation (the brain is on).
    pub brain: bool,
    /// The edit mode: the chat stays (drawn as a ghost without the
    /// brain), an empty choice is a ghost at its place too, so it can be
    /// moved and taken out. A card not offered is a ghost either way.
    pub editing: bool,
}

/// What [`solve`] made of a profile.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Solved {
    /// The grid of the moment.
    pub grid: Grid,
    /// The cards shown, row-major by their top left cell.
    pub placed: Vec<Placed>,
    /// The chat's place and size, when it shows.
    pub chat: Option<(At, Size)>,
    /// The cells nothing is drawn on, row-major.
    pub empty: Vec<At>,
    /// The cells no tile of the profile covers (left empty on purpose),
    /// row-major: a subset of `empty`.
    pub holes: Vec<At>,
    /// The tiles with nothing to show now, at their places: a card its
    /// module does not offer (always: the pocket draws it as a stand-in),
    /// a choice with no card left (while editing). Their cells are empty
    /// only outside the edit mode, until something is drawn there.
    pub ghosts: Vec<Placed>,
    /// The cards chosen that are not shown, with their slot and why.
    pub left_out: Vec<(usize, CardId, LeftOut)>,
    /// Drawn for the edit mode.
    pub editing: bool,
}

impl Solved {
    /// Each card's top left cell and size as the pocket draws it: outside
    /// the edit mode, in a grid of two columns, a card of one cell alone
    /// on the last row goes across both, as the pocket always drew it (a
    /// lone card stays in one), unless the cell beside it is a hole left
    /// on purpose (no tile there: it stays empty).
    pub fn spots(&self) -> Vec<(u8, u8, Size)> {
        let mut spots: Vec<(u8, u8, Size)> = self
            .placed
            .iter()
            .map(|p| (p.column, p.row, p.size))
            .collect();
        let many = spots.len() > 1;
        if self.editing || self.chat.is_some() {
            return spots;
        }
        if let [.., last] = spots.as_mut_slice() {
            let row = last.1;
            let alone = many
                && self.grid.columns == 2
                && last.0 == 0
                && last.2 == Size::ONE
                && !self.holes.contains(&At::new(1, row))
                && self
                    .placed
                    .iter()
                    .filter(|p| p.row <= row && row < p.row + p.span().1)
                    .count()
                    == 1;
            if alone {
                last.2 = Size::WIDE;
            }
        }
        spots
    }
}

/// The grid `profile`'s grid becomes on a screen holding `room`: within
/// it, the columns it cuts giving their cells back as rows where the
/// height holds them (a pocket beside the creature stacks upward).
pub fn grid_in(profile: &Profile, room: Grid) -> Grid {
    let chosen = Grid::chosen(profile.grid.columns, profile.grid.rows);
    let within = chosen.within(room.columns, room.rows);
    if within.columns == 0 || within.columns == chosen.columns {
        return within;
    }
    let rows = chosen
        .cells()
        .div_ceil(usize::from(within.columns))
        .min(usize::from(room.rows)) as u8;
    Grid::any(within.columns, within.rows.max(rows))
}

/// The tiles of `profile` in `grid` (its own, or a smaller one the screen
/// makes): each at its place when it fits there; else, its place read in
/// reading order in the profile's own grid brought into this one (the
/// columns cut give their cells back as rows), the nearest free, a choice
/// or a card down to one cell, the chat to two by two. What finds no
/// room is left out (not saved).
fn fitted(profile: &Profile, grid: Grid) -> (Vec<Slot>, Vec<Slot>) {
    place::fit_with(&profile.slots, grid, reflowed(profile, grid))
}

/// Where a tile of `profile` wants to be in `grid`: its own place when it
/// fits there, else its place read in reading order in the profile's own
/// grid brought into this one.
fn reflowed(profile: &Profile, grid: Grid) -> impl Fn(&Slot) -> At {
    let own = Grid::chosen(profile.grid.columns, profile.grid.rows);
    move |slot: &Slot| {
        let at = slot.at.unwrap_or_default();
        let fits =
            at.column + slot.size.columns <= grid.columns && at.row + slot.size.rows <= grid.rows;
        if grid == own || fits {
            return at;
        }
        let index = at.index(own.columns);
        let columns = usize::from(grid.columns.max(1));
        At::new((index % columns) as u8, (index / columns) as u8)
    }
}

/// `profile` brought into the grid a screen holding `room` gives it, as
/// [`solve`] draws it there (the same places), every tile kept in its
/// turn, one that finds no room without a place: what the edit mode
/// edits on a screen smaller than the grid. `None` when the grid fits as
/// it is.
pub fn fit_to(profile: &Profile, room: Grid) -> Option<Profile> {
    let grid = grid_in(profile, room);
    if grid == profile.grid {
        return None;
    }
    Some(Profile {
        grid,
        slots: place::fit_keeping(&profile.slots, grid, reflowed(profile, grid)),
        ..profile.clone()
    })
}

/// What `profile` shows on a screen holding `room` (see [`grid_in`]),
/// from what the modules offer now in pocket order (`offered`, each card
/// once), `how` it is drawn.
///
/// Each card at its place; one not offered is a ghost there (its cells
/// empty outside the edit mode, for the pocket to draw a stand-in on). Without the brain the chat is not there and its
/// rows and columns holding nothing else go (kept while editing). The
/// tiles "Wibble's choice", in reading order, take the cards offered not
/// shown elsewhere, in pocket order; the one kept for what matters now
/// takes the most urgent card of [`Profile::urgency`] or more that would
/// not show otherwise (the first of a tie), the others the next ones, or
/// with nothing urgent the next one as they do (nothing, for a tile that
/// shows only what presses). No card shows twice.
pub fn solve(profile: &Profile, room: Grid, offered: &[Offered], how: How) -> Solved {
    let mut grid = grid_in(profile, room);
    let (mut slots, mut lost) = fitted(profile, grid);
    let index_of = |slot: &Slot| {
        profile
            .slots
            .iter()
            .position(|s| s.card == slot.card)
            .unwrap_or(0)
    };
    let mut solved = Solved {
        editing: how.editing,
        ..Solved::default()
    };
    if !how.brain && !how.editing && profile.chat().is_some() {
        let (kept, shaped) = place::collapse_chat(&slots, grid, profile.mode);
        // What found no room beside the chat takes the room it gave back
        // (within what the screen holds).
        let waiting: Vec<Slot> = lost
            .iter()
            .filter(|s| s.tile() != Tile::Chat)
            .cloned()
            .collect();
        (slots, grid, lost) = if waiting.is_empty() {
            (kept, shaped, lost)
        } else {
            place::take_room(
                &kept,
                shaped,
                grid,
                room.within(Grid::MOST.columns, Grid::MOST.rows),
                &waiting,
            )
        };
    }
    for slot in &lost {
        if slot.tile() == Tile::Card {
            solved
                .left_out
                .push((index_of(slot), slot.card.clone(), LeftOut::NoRoom));
        }
    }
    solved.grid = grid;
    solved.holes = place::free_cells(&slots, grid);
    // Reading order: the choices take their cards in it.
    let mut order: Vec<&Slot> = slots.iter().collect();
    order.sort_by_key(|slot| {
        let at = slot.at.unwrap_or_default();
        (at.row, at.column)
    });
    let is_offered = |card: &CardId| offered.iter().any(|o| o.card == card);
    let placed_at = |slot: &Slot, card: CardId, source: Source| {
        let at = slot.at.unwrap_or_default();
        Placed {
            card,
            column: at.column,
            row: at.row,
            size: slot.size,
            source,
        }
    };
    let mut shown: Vec<&CardId> = Vec::new();
    for slot in &order {
        let index = index_of(slot);
        match slot.tile() {
            Tile::Chat => solved.chat = slot.at.map(|at| (at, slot.size)),
            Tile::Card if is_offered(&slot.card) => {
                shown.push(&slot.card);
                solved
                    .placed
                    .push(placed_at(slot, slot.card.clone(), Source::Chosen(index)));
            }
            Tile::Card => {
                solved
                    .left_out
                    .push((index, slot.card.clone(), LeftOut::NotOffered));
                solved
                    .ghosts
                    .push(placed_at(slot, slot.card.clone(), Source::Chosen(index)));
            }
            Tile::Choice => {}
        }
    }
    // The choices, every one as an ordinary one first.
    let choices: Vec<&Slot> = order
        .iter()
        .copied()
        .filter(|slot| slot.tile() == Tile::Choice)
        .collect();
    let next = |taken: &[&CardId], skip: Option<&CardId>| {
        offered
            .iter()
            .find(|o| !taken.contains(&o.card) && Some(o.card) != skip)
            .map(|o| o.card)
    };
    let fill = |skip: Option<&CardId>, urgent: Option<&Slot>| {
        let mut taken = shown.clone();
        let mut cards: Vec<Option<&CardId>> = Vec::new();
        for slot in &choices {
            let card = match urgent {
                Some(u) if std::ptr::eq(*slot, u) => None,
                _ if slot.only_urgent => None,
                _ => next(&taken, skip),
            };
            if let Some(card) = card {
                taken.push(card);
            }
            cards.push(card);
        }
        (cards, taken)
    };
    let (mut cards, first) = fill(None, None);
    let keeper = choices.iter().copied().find(|slot| slot.urgent);
    if let Some(keeper) = keeper {
        let least = profile.urgency.max(1);
        let mut urgent: Option<&Offered> = None;
        for each in offered {
            if first.contains(&each.card) || each.urgency < least {
                continue;
            }
            if urgent.is_none_or(|best| each.urgency > best.urgency) {
                urgent = Some(each);
            }
        }
        if let Some(urgent) = urgent {
            let (others, _) = fill(Some(urgent.card), Some(keeper));
            cards = others;
            let at = choices
                .iter()
                .position(|slot| std::ptr::eq(*slot, keeper))
                .unwrap_or(0);
            cards[at] = Some(urgent.card);
        }
    }
    for (slot, card) in choices.iter().zip(cards) {
        let source = Source::Choice(index_of(slot));
        match card {
            Some(card) => solved.placed.push(placed_at(slot, card.clone(), source)),
            None if how.editing => solved
                .ghosts
                .push(placed_at(slot, slot.card.clone(), source)),
            None => {}
        }
    }
    solved.placed.sort_by_key(|p| (p.row, p.column));
    solved.ghosts.sort_by_key(|p| (p.row, p.column));
    // What is drawn covers its cells (the ghosts while editing); the rest
    // is empty.
    let ghosts = solved.ghosts.iter().filter(|_| how.editing);
    let mut drawn: Vec<Span> = solved
        .placed
        .iter()
        .chain(ghosts)
        .map(|p| Span::new(p.at(), p.size))
        .collect();
    if let Some((at, size)) = solved.chat {
        drawn.push(Span::new(at, size));
    }
    solved.empty = (0..grid.rows)
        .flat_map(|row| (0..grid.columns).map(move |column| At::new(column, row)))
        .filter(|at| !drawn.iter().any(|span| span.covers(*at)))
        .collect();
    solved
}

/// An arrow key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

/// The span the arrow `direction` moves to from the one at `from` among
/// `spans` (column, row, columns, rows: cards and empty cells alike): the
/// nearest one on that side, those it shares a row (or a column, up and
/// down) with first; `None` at the edge.
pub fn step_spans(spans: &[(u8, u8, u8, u8)], from: usize, direction: Direction) -> Option<usize> {
    let here = spans.get(from)?;
    // Spans as ranges in half cells, so a centre is a whole number.
    let range = |start: u8, length: u8| (2 * i32::from(start), 2 * i32::from(start + length));
    let ranges = |s: &(u8, u8, u8, u8)| (range(s.0, s.2), range(s.1, s.3));
    let overlap = |a: (i32, i32), b: (i32, i32)| a.0 < b.1 && b.0 < a.1;
    let centre = |r: (i32, i32)| (r.0 + r.1) / 2;
    let (hc, hr) = ranges(here);
    spans
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != from)
        .filter_map(|(index, other)| {
            let (oc, or) = ranges(other);
            let (ahead, across, aligned) = match direction {
                Direction::Right => (oc.0 - hc.1, centre(or) - centre(hr), overlap(hr, or)),
                Direction::Left => (hc.0 - oc.1, centre(or) - centre(hr), overlap(hr, or)),
                Direction::Down => (or.0 - hr.1, centre(oc) - centre(hc), overlap(hc, oc)),
                Direction::Up => (hr.0 - or.1, centre(oc) - centre(hc), overlap(hc, oc)),
            };
            (ahead >= 0).then_some((index, (!aligned, ahead, across.abs(), index)))
        })
        .min_by_key(|(_, rank)| *rank)
        .map(|(index, _)| index)
}

/// The card the arrow `direction` moves to from the card at `from` among
/// `placed` ([`step_spans`] over their spans).
pub fn step(placed: &[Placed], from: usize, direction: Direction) -> Option<usize> {
    let spans: Vec<(u8, u8, u8, u8)> = placed
        .iter()
        .map(|p| (p.column, p.row, p.size.columns, p.size.rows))
        .collect();
    step_spans(&spans, from, direction)
}
