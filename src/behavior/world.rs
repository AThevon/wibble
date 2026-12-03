//! Where the creature may go, and what goes on around it.

use crate::creature::footprint::Footprint;

/// The room it has, in the coordinates of its window's origin: x on
/// screen, y above the floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct World {
    /// The origin's least x: its left side touches the display's left edge.
    pub left: f64,
    /// The origin's greatest x: its right side touches the right edge.
    pub right: f64,
    /// The origin's greatest y: its top touches the top edge.
    pub top: f64,
    pub open: Openings,
}

/// The sides of the display that lead on to another one, at the creature's
/// height: thrown or carried, it goes through them instead of meeting a wall.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Openings {
    pub left: bool,
    pub right: bool,
    pub top: bool,
    /// Under the floor (a display below): it never falls through, but it
    /// does not peek nor come up out of it while the welcome runs.
    pub bottom: bool,
}

impl World {
    /// The room on a display of visible width `left..right` and `height`,
    /// for a body of `footprint`: its origin may go from the left wall
    /// contact to the right one, its top up to the ceiling contact.
    pub fn for_area(left: f64, right: f64, height: f64, footprint: &Footprint) -> World {
        World {
            left: left - footprint.wall_left.x,
            right: right - footprint.wall_right.x,
            top: height - footprint.ceiling.y,
            open: Openings::default(),
        }
    }

    pub fn with_openings(self, open: Openings) -> World {
        World { open, ..self }
    }
}

/// What the user's side asks of it, as plain flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attention {
    /// The detail view is open over its head: it rests and faces it.
    pub panel_open: bool,
    /// Something works for the user (later: a module, the brain): `...`.
    pub working: bool,
    /// Something waits for the user: `!`.
    pub waiting: bool,
    /// Late at night on the Mac's clock (21 h to 6 h).
    pub night: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_keeps_its_sides_and_top_on_the_display() {
        let footprint = Footprint::jelly(1.0);
        let world = World::for_area(0.0, 1440.0, 900.0, &footprint);
        assert_eq!(world.left + footprint.wall_left.x, 0.0);
        assert_eq!(world.right + footprint.wall_right.x, 1440.0);
        assert_eq!(world.top + footprint.ceiling.y, 900.0);
        assert!(world.left < world.right);
        assert_eq!(world.open, Openings::default());
        let open = Openings {
            left: false,
            right: true,
            top: false,
            bottom: false,
        };
        assert_eq!(world.with_openings(open).open, open);
        assert_eq!(world.with_openings(open).right, world.right);
    }
}
