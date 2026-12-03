//! Spacing and sizes, on an 8 pt base (docs/design.md).

/// The scale, smallest first: 2, 4, 8, 12, 16, 24, 32, 48.
pub const SCALE: [f64; 8] = [XXS, XS, S, M, L, XL, XXL, XXXL];

pub const XXS: f64 = 2.0;
pub const XS: f64 = 4.0;
pub const S: f64 = 8.0;
pub const M: f64 = 12.0;
pub const L: f64 = 16.0;
pub const XL: f64 = 24.0;
pub const XXL: f64 = 32.0;
pub const XXXL: f64 = 48.0;

/// Inside the window's edge.
pub const WINDOW_PADDING: f64 = 18.0;
/// A page's side margin, from the sheet's edge to its sections.
pub const PAGE_SIDE: f64 = 20.0;
/// Between two pebbles side by side or stacked.
pub const PEBBLE_GAP: f64 = 10.0;
/// The nav column's width, on the sheet's left: a group's icon and name,
/// a page's title stepped in under it.
pub const NAV_COLUMN: f64 = 216.0;
/// The smallest height something clickable gets.
pub const MIN_HIT: f64 = 28.0;
/// The window's own corners (the case): the habitat's
/// (`habitat::Forms::window`).
pub fn window_corners() -> super::pebble::Radii {
    super::habitat::current().forms.window
}
/// The longest line of an answer, in characters.
pub const READING_WIDTH_CH: usize = 62;

/// Pebble heights: S chips and counters, M buttons and nav.
pub const HEIGHT_S: f64 = 26.0;
pub const HEIGHT_M: f64 = 36.0;
/// A nav entry: the tall end of M.
pub const HEIGHT_NAV: f64 = 38.0;

/// A list row: a title alone, and a title over a subtitle.
pub const HEIGHT_ROW: f64 = 40.0;
pub const HEIGHT_ROW_TALL: f64 = 56.0;
/// The unread dot of a row, and the live pulse.
pub const DOT: f64 = 8.0;
/// Icons: in a chip or a small button, in a row or a nav entry, and alone
/// in an empty state.
pub const ICON_S: f64 = 15.0;
pub const ICON_M: f64 = 18.0;
pub const ICON_L: f64 = 32.0;
/// Inside a card, from its edge to what it holds.
pub const CARD_PADDING: f64 = L;
/// The most an empty state's line runs before it wraps.
pub const EMPTY_WIDTH: f64 = 320.0;

/// The focus ring: its width and its gap to the shape it rings.
pub const FOCUS_WIDTH: f64 = 2.0;
pub const FOCUS_OFFSET: f64 = 2.0;
