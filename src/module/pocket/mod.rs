//! The pocket as the user arranges it: pure data, saved by the `creature`
//! module and handed to the core in [`Setup::pocket`](super::Setup).
//!
//! A [`Pocket`] holds several named [`Profile`]s ("Everyday", "Work",
//! "Evening", "Minimal" at first), one of them active, switched by hand or
//! by the macOS Focus on; and the keyboard [`Shortcut`] that opens it. A
//! profile says how the pocket is laid out ([`Grid`], [`GridMode`],
//! [`Density`], [`Position`]) and which tiles it holds ([`Slot`]s), each at
//! its own place ([`At`]) and size ([`Size`]): a module's card, the chat
//! (one at most), or a tile "Wibble's choice" that shows the next card in
//! pocket order, or the most urgent one ([`Tile`]). A cell no tile covers
//! is empty. The pockets a user starts with hold cards the user can name,
//! and one tile for what matters now: a plain tile "Wibble's choice" comes
//! only from the user (the edit mode's "Let Wibble pick"); one saved by an
//! older Wibble is made the card it showed, once ([`Profile::pinned`]).
//!
//! [`solve`] says what each tile shows in the grid of the moment;
//! [`place`] is the geometry of the edit mode (where a tile goes, what
//! makes room, how the grid grows and shrinks); [`template`] the grids a
//! pocket starts from; [`edit::PocketEdit`] every change a page or the
//! edit mode can make, and the `Input` that carries it; [`session`] the
//! edit mode's undo. A pocket saved before tiles had places is read into
//! this model by [`migrate`]. Every value is read leniently: a name this
//! build does not know falls back to its default alone, never the whole of
//! the settings. Nothing here touches AppKit.

pub mod edit;
pub mod keys;
pub mod migrate;
pub mod place;
pub mod session;
mod solve;
pub mod template;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::ControlKey;
use crate::i18n::Tr;

pub use edit::PocketEdit;
pub use keys::{Key, Keys};
pub use migrate::{Arrangement, Sides};
pub use solve::{
    Direction, How, LeftOut, Offered, Placed, Solved, Source, fit_to, grid_in, solve, step,
    step_spans,
};

/// A value saved as a short name ("cards_only", "2x2"), with its list of
/// every value and the key of its name in the core's strings. Read
/// leniently: an unknown name, or no name at all, is the default.
macro_rules! named {
    ($ty:ty, default $default:expr, [$(($value:expr, $code:literal, $key:literal)),+ $(,)?]) => {
        impl $ty {
            /// Every value, in the order a page offers them.
            pub const ALL: &'static [$ty] = &[$($value),+];
            const CODES: &'static [&'static str] = &[$($code),+];
            const KEYS: &'static [&'static str] = &[$($key),+];

            /// Its place in [`Self::ALL`].
            pub fn index(self) -> usize {
                Self::ALL.iter().position(|each| *each == self).unwrap_or(0)
            }

            /// The value at `index` in [`Self::ALL`].
            pub fn at(index: usize) -> Option<Self> {
                Self::ALL.get(index).copied()
            }

            /// How it is saved.
            pub fn code(self) -> &'static str {
                Self::CODES[self.index()]
            }

            /// The value saved as `code` (any case, spaces around).
            pub fn from_code(code: &str) -> Option<Self> {
                let code = code.trim();
                Self::CODES
                    .iter()
                    .position(|each| each.eq_ignore_ascii_case(code))
                    .map(|at| Self::ALL[at])
            }

            /// The key of its name in the core's strings.
            pub fn name_key(self) -> &'static str {
                Self::KEYS[self.index()]
            }

            /// Its name, in the user's language.
            pub fn name(self, tr: &Tr) -> String {
                tr.with(self.name_key(), &[])
            }
        }

        impl Default for $ty {
            fn default() -> Self {
                $default
            }
        }

        impl Serialize for $ty {
            fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
                out.serialize_str(self.code())
            }
        }

        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
                let value = serde_json::Value::deserialize(input)?;
                Ok(value
                    .as_str()
                    .and_then(Self::from_code)
                    .unwrap_or_default())
            }
        }
    };
}

/// The cells the tiles go in: `columns` across, `rows` down, 1 to 5 by
/// 1 to 4 as a user chooses it ([`Grid::chosen`]); the screen may hold
/// fewer at render time. Saved as "3x2".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Grid {
    pub columns: u8,
    pub rows: u8,
}

/// The columns a pocket of `tiles` cells takes, row by row: two up to
/// four, three up to nine, four up to sixteen, then five, which with
/// [`Grid::MOST`] rows holds twenty. As square as the pocket can be
/// without running taller than it is wide.
pub fn columns_for(tiles: usize) -> u8 {
    match tiles {
        0..=4 => 2,
        5..=9 => 3,
        10..=16 => 4,
        _ => 5,
    }
}

impl Grid {
    /// The columns a user may choose.
    pub const COLUMNS: std::ops::RangeInclusive<u8> = 1..=5;
    /// The rows a user may choose.
    pub const ROWS: std::ops::RangeInclusive<u8> = 1..=4;
    /// The grids offered as templates, smallest first (2x1 too: two cards
    /// side by side, as a pocket of two cards was).
    pub const CHOICES: [Grid; 7] = [
        Grid::any(2, 1),
        Grid::any(2, 2),
        Grid::any(2, 3),
        Grid::any(3, 2),
        Grid::any(3, 3),
        Grid::any(4, 2),
        Grid::any(4, 3),
    ];
    /// No cell at all.
    pub const EMPTY: Grid = Grid {
        columns: 0,
        rows: 0,
    };
    /// The most a user may choose: what a pocket grows to at most.
    pub const MOST: Grid = Grid {
        columns: 5,
        rows: 4,
    };

    /// Any grid, as the screen makes it.
    pub const fn any(columns: u8, rows: u8) -> Grid {
        Grid { columns, rows }
    }

    /// A grid the user chose, kept within [`Grid::COLUMNS`] and [`Grid::ROWS`].
    pub fn chosen(columns: u8, rows: u8) -> Grid {
        Grid {
            columns: columns.clamp(*Self::COLUMNS.start(), *Self::COLUMNS.end()),
            rows: rows.clamp(*Self::ROWS.start(), *Self::ROWS.end()),
        }
    }

    pub fn cells(self) -> usize {
        usize::from(self.columns) * usize::from(self.rows)
    }

    /// At most `columns` by `rows`: what the screen has room for at
    /// render time.
    pub fn within(self, columns: u8, rows: u8) -> Grid {
        Grid {
            columns: self.columns.min(columns),
            rows: self.rows.min(rows),
        }
    }

    /// Whether `other` fits in it.
    pub fn holds(self, other: Grid) -> bool {
        other.columns <= self.columns && other.rows <= self.rows
    }

    /// Its place in [`Grid::CHOICES`], if it is one.
    pub fn choice(self) -> Option<usize> {
        Self::CHOICES.iter().position(|each| *each == self)
    }

    /// How it is saved: "3x2".
    pub fn code(self) -> String {
        format!("{}x{}", self.columns, self.rows)
    }

    /// "3x2" (or "3 x 2", "3×2"), kept within what a user may choose.
    pub fn from_code(code: &str) -> Option<Grid> {
        let (columns, rows) = span_of(code)?;
        Some(Grid::chosen(columns, rows))
    }

    /// "3 × 2", for a page.
    pub fn label(self) -> String {
        format!("{} × {}", self.columns, self.rows)
    }
}

/// "3x2" (or "3 x 2", "3×2") as its two numbers.
fn span_of(code: &str) -> Option<(u8, u8)> {
    let code = code.trim().to_ascii_lowercase().replace('×', "x");
    let (columns, rows) = code.split_once('x')?;
    Some((columns.trim().parse().ok()?, rows.trim().parse().ok()?))
}

impl Default for Grid {
    /// Four cards in two rows of two, as the pocket always had.
    fn default() -> Self {
        Grid::any(2, 2)
    }
}

impl Serialize for Grid {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_str(&self.code())
    }
}

impl<'de> Deserialize<'de> for Grid {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(input)?;
        Ok(value.as_str().and_then(Grid::from_code).unwrap_or_default())
    }
}

/// How much room the cards take.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Density {
    Compact,
    Comfortable,
}

named!(Density, default Density::Comfortable, [
    (Density::Compact, "compact", "core.pocket.density.compact"),
    (Density::Comfortable, "comfortable", "core.pocket.density.comfortable"),
]);

/// Where the Ask field sits in the pocket: under the cards, nearest the
/// creature the pocket opens from, or over them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AskAt {
    Bottom,
    Top,
}

named!(AskAt, default AskAt::Bottom, [
    (AskAt::Bottom, "bottom", "core.pocket.ask_at.bottom"),
    (AskAt::Top, "top", "core.pocket.ask_at.top"),
]);

/// Where the pocket opens from the creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Position {
    /// Above its head, as it always did.
    Above,
    Left,
    Right,
    /// Above when there is room there, else on the side with more room.
    Auto,
}

named!(Position, default Position::Above, [
    (Position::Above, "above", "core.pocket.position.above"),
    (Position::Left, "left", "core.pocket.position.left"),
    (Position::Right, "right", "core.pocket.position.right"),
    (Position::Auto, "auto", "core.pocket.position.auto"),
]);

impl Position {
    /// Where it opens: itself, or for [`Position::Auto`] above when
    /// `above` (the room over the head, points) holds `height`, else the
    /// side with more room (`left`, `right`), above again when neither
    /// side holds `width`.
    pub fn resolve(self, height: f64, width: f64, above: f64, left: f64, right: f64) -> Position {
        if self != Position::Auto {
            return self;
        }
        if above >= height {
            return Position::Above;
        }
        let side = if right >= left {
            (Position::Right, right)
        } else {
            (Position::Left, left)
        };
        if side.1 >= width {
            side.0
        } else {
            Position::Above
        }
    }
}

/// How the grid follows the tiles in the edit mode: `Free` grows a row
/// or a column as a tile is put past its edge and gives back an edge left
/// empty; `Fixed` keeps the grid as chosen, its empty cells too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GridMode {
    Free,
    Fixed,
}

named!(GridMode, default GridMode::Free, [
    (GridMode::Free, "free", "core.pocket.mode.free"),
    (GridMode::Fixed, "fixed", "core.pocket.mode.fixed"),
]);

/// A cell of the grid: its column and its row from the top left. Saved
/// as "2,1"; `{"column": 2, "row": 1}` is read too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct At {
    pub column: u8,
    pub row: u8,
}

impl At {
    pub const fn new(column: u8, row: u8) -> At {
        At { column, row }
    }

    /// How it is saved: "2,1".
    pub fn code(self) -> String {
        format!("{},{}", self.column, self.row)
    }

    /// "2,1" (spaces around taken).
    pub fn from_code(code: &str) -> Option<At> {
        let (column, row) = code.trim().split_once(',')?;
        Some(At::new(
            column.trim().parse().ok()?,
            row.trim().parse().ok()?,
        ))
    }

    /// Its place in reading order in a grid `columns` wide.
    pub fn index(self, columns: u8) -> usize {
        usize::from(self.row) * usize::from(columns) + usize::from(self.column)
    }
}

impl Serialize for At {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_str(&self.code())
    }
}

impl<'de> Deserialize<'de> for At {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(input)?;
        let small = |key: &str| {
            value
                .get(key)
                .and_then(serde_json::Value::as_u64)
                .and_then(|n| u8::try_from(n).ok())
        };
        let at = match &value {
            serde_json::Value::String(code) => At::from_code(code),
            serde_json::Value::Object(_) => small("column")
                .zip(small("row"))
                .map(|(column, row)| At::new(column, row)),
            _ => None,
        };
        at.ok_or_else(|| serde::de::Error::custom("not a cell"))
    }
}

/// How many cells a tile takes: `columns` across, `rows` down. Saved as
/// "2x1"; the three sizes of before ("1x1", "2x1", "1x2") read as they were.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Size {
    pub columns: u8,
    pub rows: u8,
}

impl Size {
    /// One cell.
    pub const ONE: Size = Size::new(1, 1);
    /// Two cells side by side.
    pub const WIDE: Size = Size::new(2, 1);
    /// Two cells one over the other.
    pub const TALL: Size = Size::new(1, 2);
    /// Two by two.
    pub const BIG: Size = Size::new(2, 2);

    pub const fn new(columns: u8, rows: u8) -> Size {
        Size { columns, rows }
    }

    /// One row as wide as a grid of `columns` ("full width", as it was
    /// set: it does not follow a later change of the grid).
    pub const fn full(columns: u8) -> Size {
        Size::new(columns, 1)
    }

    /// Columns and rows.
    pub fn span(self) -> (u8, u8) {
        (self.columns, self.rows)
    }

    /// How many cells it covers.
    pub fn cells(self) -> usize {
        usize::from(self.columns) * usize::from(self.rows)
    }

    /// How it is saved: "2x1".
    pub fn code(self) -> String {
        format!("{}x{}", self.columns, self.rows)
    }

    /// "2x1" (or "2 x 1", "2×1"), kept within the biggest grid.
    pub fn from_code(code: &str) -> Option<Size> {
        let (columns, rows) = span_of(code)?;
        (columns > 0 && rows > 0).then(|| Size::new(columns.min(5), rows.min(4)))
    }

    /// The key of its name in a grid `grid`: one cell, wide, tall, big,
    /// full width (one row as wide as the grid, past two columns); none
    /// for another span, said "3 × 2" ([`Size::name`]).
    pub fn name_key(self, grid: Grid) -> Option<&'static str> {
        match self.span() {
            (1, 1) => Some("core.pocket.size.one"),
            (c, 1) if c == grid.columns && c > 2 => Some("core.pocket.size.full"),
            (2, 1) => Some("core.pocket.size.wide"),
            (1, 2) => Some("core.pocket.size.tall"),
            (2, 2) => Some("core.pocket.size.big"),
            _ => None,
        }
    }

    /// Its name in the user's language, in a grid `grid`.
    pub fn name(self, grid: Grid, tr: &Tr) -> String {
        self.name_key(grid).map_or_else(
            || format!("{} × {}", self.columns, self.rows),
            |key| tr.with(key, &[]),
        )
    }
}

impl Default for Size {
    fn default() -> Self {
        Size::ONE
    }
}

impl Serialize for Size {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_str(&self.code())
    }
}

impl<'de> Deserialize<'de> for Size {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(input)?;
        Ok(value.as_str().and_then(Size::from_code).unwrap_or_default())
    }
}

/// What a card shows first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lead {
    /// Its reading big ("42 %", "Chrome is busy"), its title small over
    /// it, as cards always were.
    Figure,
    /// Its title big, its reading small under it.
    Words,
}

named!(Lead, default Lead::Figure, [
    (Lead::Figure, "figure", "core.pocket.lead.figure"),
    (Lead::Words, "words", "core.pocket.lead.words"),
]);

/// A card's own colour, from the theme's roles so it reads in every theme,
/// light and dark: `Plain` is the card as it always was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tint {
    Plain,
    Accent,
    Loop,
    Moss,
    Soil,
}

named!(Tint, default Tint::Plain, [
    (Tint::Plain, "plain", "core.pocket.tint.plain"),
    (Tint::Accent, "accent", "core.pocket.tint.accent"),
    (Tint::Loop, "loop", "core.pocket.tint.loop"),
    (Tint::Moss, "moss", "core.pocket.tint.moss"),
    (Tint::Soil, "soil", "core.pocket.tint.soil"),
]);

/// A card, by its module and its key: "battery/battery", "agents/claude",
/// "agents/claude#1" for the second of a repeated card. Stable across
/// languages and renders.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CardId(pub String);

impl CardId {
    /// The card `key` of `module`.
    pub fn new(module: &str, key: ControlKey) -> CardId {
        if key.item == 0 {
            CardId(format!("{module}/{}", key.id))
        } else {
            CardId(format!("{module}/{}#{}", key.id, key.item))
        }
    }

    /// The module it comes from: what is before the `/`.
    pub fn module(&self) -> &str {
        self.0.split_once('/').map_or("", |(module, _)| module)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// `text` as a card's id when it has a module and a key.
    pub fn parse(text: &str) -> Option<CardId> {
        let text = text.trim();
        let (module, key) = text.split_once('/')?;
        (!module.is_empty() && !key.is_empty()).then(|| CardId(text.to_string()))
    }

    /// The chat's tile: one at most in a profile.
    pub fn chat() -> CardId {
        CardId(CHAT.to_string())
    }

    /// The `n`th tile "Wibble's choice" (from 0): "pocket/choice",
    /// "pocket/choice#1"... A profile may hold several, one per cell.
    pub fn choice(n: usize) -> CardId {
        if n == 0 {
            CardId(CHOICE.to_string())
        } else {
            CardId(format!("{CHOICE}#{n}"))
        }
    }

    /// What its tile is: a module's card, the chat, or Wibble's choice.
    pub fn tile(&self) -> Tile {
        let base = self
            .0
            .split_once('#')
            .map_or(self.as_str(), |(base, _)| base);
        match base {
            CHAT => Tile::Chat,
            CHOICE => Tile::Choice,
            _ => Tile::Card,
        }
    }
}

/// The chat's tile's id.
pub const CHAT: &str = "pocket/chat";
/// The id of a tile "Wibble's choice", before its number.
const CHOICE: &str = "pocket/choice";

/// What a tile of the pocket is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    /// A module's card.
    Card,
    /// The conversation: 2 x 2 at least, one at most.
    Chat,
    /// "Wibble's choice": the next card in pocket order not shown
    /// elsewhere, or for the one kept for what matters now
    /// ([`Slot::urgent`]), the most urgent card.
    Choice,
}

/// One tile the user put in the pocket: what it is, where, how big, and
/// how its card shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Slot {
    pub card: CardId,
    /// Its top left cell; `None` only for a tile read without one (or
    /// with one this build cannot read), placed at the first free cell
    /// (the edit mode always writes it).
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "lenient_at"
    )]
    pub at: Option<At>,
    pub size: Size,
    pub lead: Lead,
    /// Its module's icon before its title (on unless turned off: a card
    /// is known by it at a glance).
    pub icon: bool,
    pub tint: Tint,
    /// The small picture of its figure its module draws (a ring, a bar,
    /// a chart), on unless turned off.
    pub gauge: bool,
    /// A tile "Wibble's choice" kept for what matters now: the most urgent
    /// card not shown elsewhere takes it (one such tile at most).
    #[serde(skip_serializing_if = "is_false")]
    pub urgent: bool,
    /// The tile for what matters now shows nothing else: empty while
    /// nothing presses.
    #[serde(skip_serializing_if = "is_false")]
    pub only_urgent: bool,
}

fn is_false(on: &bool) -> bool {
    !*on
}

/// A cell read leniently: none when it cannot be read.
fn lenient_at<'de, D: Deserializer<'de>>(input: D) -> Result<Option<At>, D::Error> {
    let value = serde_json::Value::deserialize(input)?;
    Ok(serde_json::from_value(value).ok())
}

impl Default for Slot {
    fn default() -> Self {
        Self {
            card: CardId::default(),
            at: None,
            size: Size::default(),
            lead: Lead::default(),
            icon: true,
            tint: Tint::default(),
            gauge: true,
            urgent: false,
            only_urgent: false,
        }
    }
}

impl Slot {
    /// `card`, one cell, not placed yet.
    pub fn new(card: CardId) -> Slot {
        Slot {
            card,
            ..Slot::default()
        }
    }

    /// `card` at `at`, `size` big.
    pub fn at(card: CardId, at: At, size: Size) -> Slot {
        Slot {
            card,
            at: Some(at),
            size,
            ..Slot::default()
        }
    }

    /// What it is.
    pub fn tile(&self) -> Tile {
        self.card.tile()
    }
}

/// A pocket the user named: how it is laid out and what it holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    /// Stable: "everyday", "work", "evening", "minimal", or "profile-2"
    /// for one the user added.
    pub id: String,
    /// As the user wrote it; empty for one of the first four: its name in
    /// the user's language ([`Profile::name`]).
    pub name: String,
    /// The version of its shape: [`Profile::VERSION`]. A profile saved
    /// without it is from before tiles had places ([`migrate`]); one of
    /// [`Profile::UNPINNED`], from before its plain tiles "Wibble's choice"
    /// were made cards ([`Profile::pinned`]).
    pub v: u8,
    pub mode: GridMode,
    /// The grid chosen, kept within [`Grid::chosen`]'s range.
    pub grid: Grid,
    pub density: Density,
    pub position: Position,
    /// Its tiles, each at its place.
    pub slots: Vec<Slot>,
    /// The least urgency the tile for what matters now takes (1 at least:
    /// 0 is an ordinary card).
    pub urgency: u8,
    /// While no chat is placed and the brain is on, the Ask field with
    /// the cards.
    pub ask_field: bool,
    /// Where that field sits: under the cards (nearest the creature,
    /// whichever side the pocket opens on) unless chosen over them.
    pub ask_at: AskAt,
    /// The card whose panel opens with the pocket, if it shows and has one.
    pub open: Option<CardId>,
    /// The macOS Focus names that make it the active pocket while
    /// [`Pocket::follow_focus`] is on ("Work", any case).
    pub focus: Vec<String>,
}

/// The first four profiles' ids, and the keys of their names.
pub const PROFILES: [(&str, &str); 4] = [
    ("everyday", "core.pocket.profile.everyday"),
    ("work", "core.pocket.profile.work"),
    ("evening", "core.pocket.profile.evening"),
    ("minimal", "core.pocket.profile.minimal"),
];

impl Default for Profile {
    /// An empty pocket of two by two above the head, free to grow.
    fn default() -> Self {
        Self {
            id: PROFILES[0].0.to_string(),
            name: String::new(),
            v: Profile::VERSION,
            mode: GridMode::default(),
            grid: Grid::default(),
            density: Density::default(),
            position: Position::default(),
            slots: Vec::new(),
            urgency: 1,
            ask_field: true,
            ask_at: AskAt::default(),
            open: None,
            focus: Vec::new(),
        }
    }
}

/// Tiles at their places: a card ("module/key") or Wibble's choice
/// ("choice", "urgent" for the one kept for what matters now), one cell
/// each, row by row in a grid `columns` wide.
fn tiles(columns: u8, tiles: &[&str]) -> Vec<Slot> {
    let mut choices = 0;
    tiles
        .iter()
        .enumerate()
        .map(|(i, tile)| {
            let at = At::new(
                (i % usize::from(columns)) as u8,
                (i / usize::from(columns)) as u8,
            );
            let card = match *tile {
                "choice" | "urgent" => {
                    choices += 1;
                    CardId::choice(choices - 1)
                }
                card => CardId(card.to_string()),
            };
            Slot {
                urgent: *tile == "urgent",
                ..Slot::at(card, at, Size::ONE)
            }
        })
        .collect()
}

impl Profile {
    /// The shape of a profile saved now.
    pub const VERSION: u8 = 3;
    /// The shape before: tiles at their places, its plain tiles "Wibble's
    /// choice" not made cards yet ([`Profile::pinned`]).
    pub const UNPINNED: u8 = 2;

    /// The profile `id` as it comes at first: one of [`PROFILES`], else
    /// the everyday one under that id. Each holds cards the user can name
    /// ([`ESSENTIALS`] for the everyday one), the last cell kept for what
    /// matters now: never a plain tile "Wibble's choice", which the user
    /// could not tell from a card.
    pub fn first(id: &str) -> Profile {
        let plain = Profile {
            id: id.to_string(),
            ..Profile::default()
        };
        match id {
            "work" => Profile {
                grid: Grid::any(3, 2),
                slots: tiles(
                    3,
                    &[
                        "agenda/agenda",
                        "reminders/reminders",
                        "timer/timer",
                        "agents/claude",
                        "note/note",
                        "urgent",
                    ],
                ),
                focus: vec!["Work".to_string(), "Travail".to_string()],
                ..plain
            },
            "evening" => Profile {
                slots: tiles(
                    2,
                    &[
                        "note/note",
                        "battery/battery",
                        "keep_awake/keep_awake",
                        "urgent",
                    ],
                ),
                focus: vec!["Personal".to_string(), "Personnel".to_string()],
                ..plain
            },
            "minimal" => Profile {
                grid: Grid::any(2, 1),
                density: Density::Compact,
                slots: tiles(2, &["battery/battery", "urgent"]),
                focus: vec!["Sleep".to_string(), "Sommeil".to_string()],
                ..plain
            },
            _ => Profile {
                slots: tiles(2, &[ESSENTIALS[0], ESSENTIALS[1], ESSENTIALS[2], "urgent"]),
                ..plain
            },
        }
    }

    /// The profile `id` as it came before its plain tiles "Wibble's
    /// choice" were made cards: what an older Wibble saved, for the tests
    /// that read it.
    #[cfg(test)]
    pub fn first_then(id: &str) -> Profile {
        let then = |slots: Vec<Slot>| Profile {
            v: Profile::UNPINNED,
            slots,
            ..Profile::first(id)
        };
        match id {
            "work" => then(tiles(
                3,
                &[
                    "agenda/agenda",
                    "reminders/reminders",
                    "timer/timer",
                    "agents/claude",
                    "choice",
                    "urgent",
                ],
            )),
            "evening" => then(Profile::first(id).slots),
            "minimal" => then(tiles(2, &["choice", "urgent"])),
            _ => then(tiles(2, &["choice", "choice", "choice", "urgent"])),
        }
    }

    /// Its name: as written, else the first four's in the user's language,
    /// else its id.
    pub fn name(&self, tr: &Tr) -> String {
        let written = self.name.trim();
        if !written.is_empty() {
            return written.to_string();
        }
        PROFILES
            .iter()
            .find(|(id, _)| *id == self.id)
            .map_or_else(|| self.id.clone(), |(_, key)| tr.with(key, &[]))
    }

    /// Whether `focus` (a macOS Focus name) is one of its own, any case.
    pub fn follows(&self, focus: &str) -> bool {
        let focus = focus.trim();
        !focus.is_empty()
            && self
                .focus
                .iter()
                .any(|name| name.trim().to_lowercase() == focus.to_lowercase())
    }

    /// The slot holding `card`, if any.
    pub fn slot_of(&self, card: &CardId) -> Option<usize> {
        self.slots.iter().position(|slot| slot.card == *card)
    }

    /// The chat's slot, if it is placed.
    pub fn chat(&self) -> Option<usize> {
        self.slots.iter().position(|slot| slot.tile() == Tile::Chat)
    }

    /// A tile "Wibble's choice" no slot holds yet.
    pub fn fresh_choice(&self) -> CardId {
        (0..)
            .map(CardId::choice)
            .find(|card| self.slot_of(card).is_none())
            .unwrap_or_default()
    }

    /// The same profile holding `tiles` (a card's id, or "urgent" for the
    /// tile kept for what matters now), one cell each, row by row, in
    /// [`columns_for`] columns and as many rows as they fill. Nothing: an
    /// empty pocket of two by two.
    pub fn holding(self, tiles_held: &[&str]) -> Profile {
        let columns = columns_for(tiles_held.len());
        let rows = (tiles_held.len().div_ceil(usize::from(columns))).max(2) as u8;
        Profile {
            grid: Grid::any(columns, rows),
            slots: tiles(columns, tiles_held),
            open: None,
            ..self
        }
    }

    /// Each plain tile "Wibble's choice" (not the one kept for what matters
    /// now) made the card it would show, once: the next of `cards` (the
    /// cards of the helpers on, in pocket order) the profile does not hold
    /// yet, at its place and size; a tile with none left is taken out.
    /// Its version then says it was done: never again, so a tile "Let
    /// Wibble pick" the user adds later stays one.
    pub fn pinned(mut self, cards: &[CardId]) -> Profile {
        if self.v >= Profile::VERSION {
            return self;
        }
        let mut held: Vec<CardId> = self
            .slots
            .iter()
            .filter(|slot| slot.tile() != Tile::Choice)
            .map(|slot| slot.card.clone())
            .collect();
        let mut next = cards.iter();
        let slots = std::mem::take(&mut self.slots);
        for mut slot in slots {
            if slot.tile() != Tile::Choice || slot.urgent {
                self.slots.push(slot);
                continue;
            }
            if let Some(card) = next.by_ref().find(|card| !held.contains(card)) {
                held.push(card.clone());
                slot.card = card.clone();
                slot.only_urgent = false;
                self.slots.push(slot);
            }
        }
        self.v = Profile::VERSION;
        self
    }

    /// What it shows with the brain on or off (`brain`): the chat where
    /// its tile is placed, else the Ask field with the cards when it is
    /// kept, nothing without the brain.
    pub fn ask(&self, brain: bool) -> Ask {
        match (brain, self.chat().is_some()) {
            (false, _) => Ask::None,
            (true, true) => Ask::Chat,
            (true, false) if self.ask_field => Ask::Field,
            (true, false) => Ask::None,
        }
    }

    /// The same values made tidy: the grid within range, the urgency 1
    /// at least, each tile within the biggest grid (the chat two by two at
    /// least), no tile twice (one chat), one tile for what matters now at
    /// most, no empty Focus name.
    pub fn tidied(mut self) -> Profile {
        self.v = self.v.clamp(Profile::UNPINNED, Profile::VERSION);
        self.grid = Grid::chosen(self.grid.columns, self.grid.rows);
        self.urgency = self.urgency.max(1);
        let mut seen = std::collections::HashSet::new();
        self.slots
            .retain(|slot| !slot.card.0.is_empty() && seen.insert(slot.card.clone()));
        let mut urgent = false;
        for slot in &mut self.slots {
            let least = place::least(slot.tile());
            slot.size = Size::new(
                slot.size.columns.clamp(least.columns, 5),
                slot.size.rows.clamp(least.rows, 4),
            );
            let choice = slot.tile() == Tile::Choice;
            slot.urgent = choice && slot.urgent && !urgent;
            urgent |= slot.urgent;
            slot.only_urgent &= slot.urgent;
        }
        self.focus = self
            .focus
            .iter()
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty())
            .collect();
        self
    }

    /// Read from what was saved: as it is now, or from before tiles had
    /// places ([`migrate`]); `None` when it cannot be read.
    pub fn from_saved(value: serde_json::Value) -> Option<Profile> {
        if !value.is_object() {
            return None;
        }
        if value.get("v").is_some() {
            serde_json::from_value(value).ok()
        } else {
            migrate::profile(value)
        }
    }
}

/// Where the chat is in the pocket, if anywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    None,
    /// The one-line Ask field with the cards (where `AskAt` says).
    Field,
    /// The chat itself, on its tile.
    Chat,
}

/// The keyboard shortcut that opens the pocket, anywhere on the Mac. With
/// the chat in the pocket, it opens on the chat, its field taking the
/// keyboard; else on the cards, the arrows moving between them, Return
/// opening one, Esc closing it all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shortcut {
    pub on: bool,
    pub keys: Keys,
}

impl Default for Shortcut {
    /// Control, Option and Space, as the brain's shortcut was.
    fn default() -> Self {
        Self {
            on: true,
            keys: Keys::default(),
        }
    }
}

/// Every pocket the user has, the one in use, and the shortcut.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Pocket {
    /// Never empty.
    pub profiles: Vec<Profile>,
    /// The id of the profile in use (the first when it names none).
    pub active: String,
    /// The active pocket follows the macOS Focus on, by each profile's
    /// [`Profile::focus`] names.
    pub follow_focus: bool,
    pub shortcut: Shortcut,
}

/// The cards of the everyday pocket as it comes, row by row, before the
/// tile for what matters now: three that need no macOS permission and
/// whose modules are on as they come (the welcome's "Essentials").
pub const ESSENTIALS: [&str; 3] = ["battery/battery", "timer/timer", "note/note"];

/// What takes the battery's place on a Mac without one: no permission
/// either, on as it comes.
pub const WITHOUT_BATTERY: &str = "keep_awake/keep_awake";

impl Default for Pocket {
    fn default() -> Self {
        Self {
            profiles: PROFILES.iter().map(|(id, _)| Profile::first(id)).collect(),
            active: PROFILES[0].0.to_string(),
            follow_focus: false,
            shortcut: Shortcut::default(),
        }
    }
}

/// What is saved, read leniently: each field on its own, each profile on
/// its own (one this build cannot read is left out).
#[derive(Deserialize, Default)]
#[serde(default)]
struct Saved {
    profiles: Vec<serde_json::Value>,
    active: Option<String>,
    follow_focus: Option<bool>,
    shortcut: Option<serde_json::Value>,
}

impl<'de> Deserialize<'de> for Pocket {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(input)?;
        let saved: Saved = serde_json::from_value(value).unwrap_or_default();
        let profiles: Vec<Profile> = saved
            .profiles
            .into_iter()
            .filter_map(Profile::from_saved)
            .collect();
        let defaults = Pocket::default();
        let shortcut = saved
            .shortcut
            .and_then(|value| serde_json::from_value(value).ok())
            .unwrap_or(defaults.shortcut);
        let pocket = Pocket {
            profiles,
            active: saved.active.unwrap_or_default(),
            follow_focus: saved.follow_focus.unwrap_or(defaults.follow_focus),
            shortcut,
        };
        Ok(pocket.tidied())
    }
}

impl Pocket {
    /// The pocket of a first launch: the first profiles, the everyday one
    /// holding [`ESSENTIALS`] and the tile for what matters now, so a new
    /// user reads cards they can name. `battery`: whether this Mac has one
    /// (Keep awake stands in otherwise, never an empty cell). A card whose
    /// module is in `off` (shipped off by default) is left out. Only a
    /// first launch gets it (the welcome then sets the cards chosen): a
    /// pocket saved, or one never saved by an install that ran before
    /// ([`Pocket::migrated`]), stays as it is.
    pub fn fresh(battery: bool, off: &[&str]) -> Pocket {
        let mut cards: Vec<&str> = ESSENTIALS
            .iter()
            .map(|card| match *card {
                "battery/battery" if !battery => WITHOUT_BATTERY,
                card => card,
            })
            .filter(|card| {
                let module = card.split('/').next().unwrap_or_default();
                !off.contains(&module)
            })
            .collect();
        cards.push("urgent");
        let mut pocket = Pocket::default();
        let everyday = std::mem::take(&mut pocket.profiles[0]);
        pocket.profiles[0] = everyday.holding(&cards);
        pocket
    }

    /// Whether a profile still holds plain tiles "Wibble's choice" from
    /// an older Wibble, to be made cards ([`Pocket::pinned`]).
    pub fn unpinned(&self) -> bool {
        self.profiles.iter().any(|p| p.v < Profile::VERSION)
    }

    /// Every profile [`Profile::pinned`] with `cards`.
    pub fn pinned(mut self, cards: &[CardId]) -> Pocket {
        self.profiles = std::mem::take(&mut self.profiles)
            .into_iter()
            .map(|profile| profile.pinned(cards))
            .collect();
        self
    }

    /// The pocket of a user from before profiles: `cards` places (2 to 6)
    /// in two columns, an odd count kept as a limit, and the last place
    /// for what matters now when `suggest` was on, read as such a pocket
    /// is ([`migrate::before_profiles`]). Four and on is the default.
    pub fn migrated(cards: usize, suggest: bool) -> Pocket {
        let mut pocket = Pocket::default();
        pocket.profiles[0] = migrate::before_profiles(cards, suggest);
        pocket
    }

    /// The same values made tidy: at least one profile, ids unique, the
    /// active one existing, each profile tidied.
    pub fn tidied(mut self) -> Pocket {
        let mut seen = std::collections::HashSet::new();
        self.profiles = std::mem::take(&mut self.profiles)
            .into_iter()
            .map(Profile::tidied)
            .filter(|profile| !profile.id.trim().is_empty() && seen.insert(profile.id.clone()))
            .collect();
        if self.profiles.is_empty() {
            self.profiles = Pocket::default().profiles;
        }
        if !self.profiles.iter().any(|p| p.id == self.active) {
            self.active = self.profiles[0].id.clone();
        }
        self
    }

    /// The index of the profile chosen by hand.
    pub fn active_index(&self) -> usize {
        self.profiles
            .iter()
            .position(|profile| profile.id == self.active)
            .unwrap_or(0)
    }

    /// The index of the profile in use with `focus` on (the macOS Focus's
    /// name, `None` when none is on or nothing tells its name): the first
    /// that follows it while [`Pocket::follow_focus`] is on, else the one
    /// chosen.
    pub fn in_use(&self, focus: Option<&str>) -> usize {
        focus
            .filter(|_| self.follow_focus)
            .and_then(|focus| self.profiles.iter().position(|p| p.follows(focus)))
            .unwrap_or_else(|| self.active_index())
    }

    /// The profile in use with `focus` on.
    pub fn profile(&self, focus: Option<&str>) -> &Profile {
        &self.profiles[self.in_use(focus)]
    }

    /// The modules' cards every profile holds now that the profile of the
    /// same id in `before` did not: what the user just added.
    pub fn added_since(&self, before: &Pocket) -> Vec<CardId> {
        let mut added = Vec::new();
        for profile in &self.profiles {
            let old = before.profiles.iter().find(|p| p.id == profile.id);
            for slot in profile.slots.iter().filter(|s| s.tile() == Tile::Card) {
                let new = old.is_none_or(|old| old.slot_of(&slot.card).is_none());
                if new && !added.contains(&slot.card) {
                    added.push(slot.card.clone());
                }
            }
        }
        added
    }

    /// An id no profile has yet: "profile-2", "profile-3"...
    pub fn fresh_id(&self) -> String {
        (2..)
            .map(|n| format!("profile-{n}"))
            .find(|id| self.profiles.iter().all(|p| p.id != *id))
            .unwrap_or_default()
    }
}

/// A card a module can offer, even while it is off: what a page lists to
/// add to the pocket (`Module::catalogue`).
#[derive(Clone, Debug, PartialEq)]
pub struct CardInfo {
    pub key: ControlKey,
    pub title: String,
    /// What it shows, in a line.
    pub about: String,
    /// The size it is added with.
    pub size: Size,
}

/// A card any module can offer, for the list a page shows to add one.
#[derive(Clone, Debug, PartialEq)]
pub struct Available {
    pub card: CardId,
    pub module: &'static str,
    /// The module's name.
    pub from: String,
    pub title: String,
    pub about: String,
    pub size: Size,
    /// Whether its module is on now. Adding the card of a module that is
    /// off turns it on (its main switch).
    pub on: bool,
    /// Whether the profile the page shows holds it already.
    pub chosen: bool,
}

/// Every card any module can offer, in the order of `modules` (each
/// module's id, name, catalogue and whether it is on), marked with whether
/// `profile` holds it.
pub fn available(
    modules: &[(&'static str, String, Vec<CardInfo>, bool)],
    profile: &Profile,
) -> Vec<Available> {
    modules
        .iter()
        .flat_map(|(module, name, cards, on)| {
            cards.iter().map(move |info| {
                let card = CardId::new(module, info.key);
                Available {
                    chosen: profile.slot_of(&card).is_some(),
                    card,
                    module,
                    from: name.clone(),
                    title: info.title.clone(),
                    about: info.about.clone(),
                    size: info.size,
                    on: *on,
                }
            })
        })
        .collect()
}
