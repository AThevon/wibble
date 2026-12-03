//! A tile dragged in the pocket's edit mode, pure: where it lands (the
//! landing nearest its middle, kept until another is clearly nearer, and
//! taken once it has been the nearest a moment), where the pointer holds
//! it when it is drawn another size, whether it still covers its own
//! place or has been carried off the pocket, how it leans, and how the
//! hollow where it will land looks.

use crate::ui::design::color::Rgb;
use crate::ui::design::palette::{Mode, Palette, Token};

/// A press that moves this far picks the tile up, points.
pub const DRAG_FROM: f64 = 3.0;
/// A tile lifted, this much of its size.
pub const LIFT_SCALE: f64 = 1.04;
/// A pointer this far past the edit frame's edge is off it: let go
/// there, the tile goes home.
pub const AWAY: f64 = 28.0;
/// The most a dragged tile leans, radians (3.5 degrees), reached at this
/// speed across, points a second.
const LEAN: f64 = 3.5 * std::f64::consts::PI / 180.0;
const LEAN_SPEED: f64 = 900.0;

/// How long the landing under the tile dragged must stay the nearest
/// before the tile takes it, seconds: carried across the grid, the
/// landings it passes over do not each set the others moving.
pub const DWELL: f64 = 0.1;

/// The landing whose spot (its index and the middle of where the tile
/// held would be drawn there) is nearest `point`; the one `current` kept
/// unless another is nearer by more than `stick` (a quarter of a card),
/// so the tile does not flip between two landings the pointer is halfway
/// between.
pub fn nearest_landing(
    spots: &[(usize, (f64, f64))],
    point: (f64, f64),
    current: Option<usize>,
    stick: f64,
) -> Option<usize> {
    let distance = |(x, y): (f64, f64)| (x - point.0).hypot(y - point.1);
    let best = spots
        .iter()
        .min_by(|a, b| distance(a.1).total_cmp(&distance(b.1)))?;
    let kept = current.and_then(|current| spots.iter().find(|(place, _)| *place == current));
    match kept {
        Some(kept) if distance(kept.1) <= distance(best.1) + stick => Some(kept.0),
        _ => Some(best.0),
    }
}

/// The landing the tile dragged would take next, waiting its [`DWELL`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dwell {
    /// The landing, and since when it is the nearest.
    pending: Option<(usize, f64)>,
}

impl Dwell {
    /// `nearest` is the landing nearest the tile at `t` seconds,
    /// `current` the one it has: the landing to take now, once it has
    /// been the nearest for [`DWELL`]. `None` while it waits, or when it
    /// is the one it has.
    pub fn see(&mut self, nearest: usize, current: usize, t: f64) -> Option<usize> {
        if nearest == current {
            self.pending = None;
            return None;
        }
        match self.pending {
            Some((place, since)) if place == nearest => {
                if t - since >= DWELL - 1e-9 {
                    self.pending = None;
                    Some(place)
                } else {
                    None
                }
            }
            _ => {
                self.pending = Some((nearest, t));
                None
            }
        }
    }

    /// The landing waiting, taken now that `t` is past its [`DWELL`] (the
    /// pointer stopped: no move tells it).
    pub fn due(&mut self, t: f64) -> Option<usize> {
        let (place, since) = self.pending?;
        (t - since >= DWELL - 1e-9).then(|| {
            self.pending = None;
            place
        })
    }

    /// The landing waiting, whatever the time.
    pub fn waiting(&self) -> Option<usize> {
        self.pending.map(|(place, _)| place)
    }

    pub fn clear(&mut self) {
        self.pending = None;
    }
}

/// Where the pointer holds a tile that was `old` big and is now `new`:
/// at the same share of it.
pub fn regrab(grab: (f64, f64), old: (f64, f64), new: (f64, f64)) -> (f64, f64) {
    let share = |g: f64, o: f64, n: f64| if o > 0.0 { g / o * n } else { n / 2.0 };
    (share(grab.0, old.0, new.0), share(grab.1, old.1, new.1))
}

/// Whether the tile dragged, its middle at `card`, still covers its own
/// place, its middle at `home`, `size` big: it has not been carried a
/// third of the way off it.
pub fn covers(card: (f64, f64), home: (f64, f64), size: (f64, f64)) -> bool {
    (card.0 - home.0).hypot(card.1 - home.1) < size.0.min(size.1) / 3.0
}

/// Whether the pointer at `at` is off a frame `bounds` big: past its edge
/// by more than [`AWAY`].
pub fn is_away(at: (f64, f64), bounds: (f64, f64)) -> bool {
    at.0 < -AWAY || at.1 < -AWAY || at.0 > bounds.0 + AWAY || at.1 > bounds.1 + AWAY
}

/// The lean of a tile dragged at `speed` points a second across: against
/// the move, at most 3.5 degrees.
pub fn lean(speed: f64) -> f64 {
    -(speed / LEAN_SPEED).clamp(-1.0, 1.0) * LEAN
}

/// How the hollow where a tile will land looks: its place sunk a shade
/// into the tray (`cast` laid thinly over it) and the soft inner shadow of
/// its top edge, from the palette.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HollowLook {
    pub sink: Rgb,
    pub sink_alpha: f64,
    pub shadow: Rgb,
    pub shadow_opacity: f64,
}

pub fn hollow_look(palette: &Palette) -> HollowLook {
    let dark = palette.mode == Mode::Dark;
    HollowLook {
        sink: palette.rgb(Token::Cast),
        sink_alpha: if dark { 0.42 } else { 0.24 },
        shadow: palette.rgb(Token::Cast),
        shadow_opacity: if dark { 0.9 } else { 0.85 },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_landing_keeps_the_one_it_has_until_another_is_clearly_nearer() {
        let spots = [(0, (0.0, 0.0)), (1, (100.0, 0.0)), (2, (200.0, 0.0))];
        assert_eq!(nearest_landing(&spots, (90.0, 5.0), None, 0.0), Some(1));
        // Halfway, a little nearer 1: 0 kept.
        assert_eq!(nearest_landing(&spots, (55.0, 0.0), Some(0), 20.0), Some(0));
        assert_eq!(nearest_landing(&spots, (65.0, 0.0), Some(0), 20.0), Some(1));
        assert_eq!(nearest_landing(&[], (0.0, 0.0), Some(0), 20.0), None);
    }

    #[test]
    fn a_landing_is_taken_once_the_tile_rests_over_it() {
        let mut dwell = Dwell::default();
        // Its own landing: nothing to take.
        assert_eq!(dwell.see(0, 0, 0.0), None);
        // Passing over landing 1 on the way: not taken.
        assert_eq!(dwell.see(1, 0, 0.0), None);
        assert_eq!(dwell.see(1, 0, 0.05), None);
        assert_eq!(dwell.see(2, 0, 0.08), None, "another landing starts again");
        assert_eq!(dwell.see(2, 0, 0.15), None);
        // Over landing 2 a dwell long: taken.
        assert_eq!(dwell.see(2, 0, 0.19), Some(2));
        assert_eq!(dwell.waiting(), None);
        // The pointer stops over landing 3: taken when the time comes.
        assert_eq!(dwell.see(3, 2, 1.0), None);
        assert_eq!(dwell.due(1.05), None);
        assert_eq!(dwell.waiting(), Some(3));
        assert_eq!(dwell.due(1.1), Some(3));
        assert_eq!(dwell.due(2.0), None);
        // Back over the landing it has: nothing waits.
        dwell.see(1, 2, 3.0);
        dwell.see(2, 2, 3.01);
        assert_eq!(dwell.due(4.0), None);
    }

    #[test]
    fn a_tile_drawn_another_size_is_held_by_the_same_share_of_it() {
        let grab = regrab((10.0, 40.0), (200.0, 80.0), (100.0, 80.0));
        assert_eq!(grab, (5.0, 40.0));
        // Nothing to share: the middle.
        assert_eq!(regrab((10.0, 10.0), (0.0, 0.0), (90.0, 60.0)), (45.0, 30.0));
    }

    #[test]
    fn the_tile_dragged_covers_its_place_until_carried_a_third_off() {
        let size = (90.0, 60.0);
        assert!(covers((104.0, 51.0), (100.0, 50.0), size));
        assert!(!covers((125.0, 50.0), (100.0, 50.0), size));
    }

    #[test]
    fn let_go_past_the_edge_the_tile_goes_home() {
        assert!(is_away((-40.0, 10.0), (300.0, 200.0)));
        assert!(!is_away((-20.0, 10.0), (300.0, 200.0)));
        assert!(is_away((330.0, 10.0), (300.0, 200.0)));
    }

    #[test]
    fn a_tile_leans_against_its_move_at_most_three_and_a_half_degrees() {
        // Right, it leans back (clockwise).
        assert!(lean(600.0) < 0.0);
        assert!(lean(-600.0) > 0.0);
        let most = 3.5_f64.to_radians();
        assert!((lean(1e6) + most).abs() < 1e-9);
        assert_eq!(lean(0.0), 0.0);
    }

    #[test]
    fn the_landing_hollow_is_a_soft_shade_darker() {
        use crate::ui::design::habitat;
        for kind in ["jelly", "caillou", "tiggy", "melow", "sprig"] {
            let habitat = habitat::of(kind);
            for theme in 0..habitat.themes.len() {
                for mode in Mode::ALL {
                    let palette = Palette::new(habitat, theme, mode);
                    let look = hollow_look(&palette);
                    // On the tray's paper: sunk a shade, not a hole.
                    for page in [Token::Paper, Token::Paper2] {
                        let page = palette.rgb(page);
                        let sunk = page.mix(look.sink, look.sink_alpha);
                        assert!(
                            sunk.luminance() < page.luminance(),
                            "{kind} {theme} {mode:?}: not darker"
                        );
                        let step = sunk.contrast(page);
                        assert!(step < 1.6, "{kind} {theme} {mode:?}: {step}");
                    }
                    // Its shadow from the palette's own, never the accent.
                    assert_eq!(look.shadow, palette.rgb(Token::Cast));
                    assert_ne!(look.shadow, palette.rgb(Token::Accent));
                }
            }
        }
    }
}
