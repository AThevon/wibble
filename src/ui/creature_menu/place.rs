//! Where the sheets go on the screen (y-up, in points): the menu beside
//! the creature, level with the pointer, and its submenu beside the row it
//! opens from, each on the side with room and kept inside the screen.

use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::ui::design::space;

/// Which side of what it opens from a sheet is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Right,
    Left,
}

/// From the screen's edges.
const EDGE: f64 = space::S;
/// Between the creature and the menu.
const BESIDE: f64 = space::S;
/// Between the menu and its submenu.
const NEXT: f64 = space::XS;

/// The menu's frame, `size`, beside `creature` (its right side first),
/// with its first row level with `pointer`; `first_row` is from the
/// sheet's top to that row's middle.
pub fn menu(
    size: NSSize,
    creature: NSRect,
    pointer: NSPoint,
    first_row: f64,
    visible: NSRect,
) -> (NSRect, Side) {
    let right = creature.origin.x + creature.size.width + BESIDE;
    let left = creature.origin.x - BESIDE - size.width;
    let (x, side) = if right + size.width <= max_x(visible) - EDGE {
        (right, Side::Right)
    } else if left >= visible.origin.x + EDGE {
        (left, Side::Left)
    } else {
        // No room on either side: over the creature, inside the screen.
        (right, Side::Right)
    };
    let top = pointer.y + first_row;
    let frame = NSRect::new(NSPoint::new(x, top - size.height), size);
    (inside(frame, visible), side)
}

/// The submenu's frame, `size`, beside `row` of the menu at `menu`, on
/// `side` when there is room, else on the other; its first row level
/// with `row`, `inset` being from its top to that row's top.
pub fn submenu(
    size: NSSize,
    row: NSRect,
    menu: NSRect,
    side: Side,
    inset: f64,
    visible: NSRect,
) -> (NSRect, Side) {
    let right = max_x(menu) + NEXT;
    let left = menu.origin.x - NEXT - size.width;
    let fits_right = right + size.width <= max_x(visible) - EDGE;
    let fits_left = left >= visible.origin.x + EDGE;
    let (x, side) = match side {
        Side::Right if fits_right || !fits_left => (right, Side::Right),
        Side::Left if fits_left || !fits_right => (left, Side::Left),
        Side::Right => (left, Side::Left),
        Side::Left => (right, Side::Right),
    };
    let top = row.origin.y + row.size.height + inset;
    let frame = NSRect::new(NSPoint::new(x, top - size.height), size);
    (inside(frame, visible), side)
}

/// `frame` moved (not resized) to lie inside `visible`, `EDGE` from its
/// sides where it fits.
pub fn inside(frame: NSRect, visible: NSRect) -> NSRect {
    let clamp = |at: f64, length: f64, from: f64, span: f64| {
        let low = from + EDGE;
        let high = from + span - EDGE - length;
        if high < low { low } else { at.clamp(low, high) }
    };
    NSRect::new(
        NSPoint::new(
            clamp(
                frame.origin.x,
                frame.size.width,
                visible.origin.x,
                visible.size.width,
            )
            .round(),
            clamp(
                frame.origin.y,
                frame.size.height,
                visible.origin.y,
                visible.size.height,
            )
            .round(),
        ),
        frame.size,
    )
}

fn max_x(rect: NSRect) -> f64 {
    rect.origin.x + rect.size.width
}

/// The smallest rect holding both.
pub fn union(a: NSRect, b: NSRect) -> NSRect {
    let x = a.origin.x.min(b.origin.x);
    let y = a.origin.y.min(b.origin.y);
    let right = max_x(a).max(max_x(b));
    let top = (a.origin.y + a.size.height).max(b.origin.y + b.size.height);
    NSRect::new(NSPoint::new(x, y), NSSize::new(right - x, top - y))
}

/// `rect` grown by `by` on every side.
pub fn outset(rect: NSRect, by: f64) -> NSRect {
    NSRect::new(
        NSPoint::new(rect.origin.x - by, rect.origin.y - by),
        NSSize::new(rect.size.width + 2.0 * by, rect.size.height + 2.0 * by),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
    const SIZE: NSSize = NSSize::new(240.0, 400.0);

    fn creature(x: f64, y: f64) -> NSRect {
        NSRect::new(NSPoint::new(x, y), NSSize::new(120.0, 140.0))
    }

    fn within(frame: NSRect) -> bool {
        frame.origin.x >= EDGE
            && frame.origin.y >= EDGE
            && max_x(frame) <= SCREEN.size.width - EDGE
            && frame.origin.y + frame.size.height <= SCREEN.size.height - EDGE
    }

    #[test]
    fn the_menu_opens_right_of_the_creature_level_with_the_pointer() {
        let body = creature(300.0, 300.0);
        let (frame, side) = menu(SIZE, body, NSPoint::new(360.0, 400.0), 26.0, SCREEN);
        assert_eq!(side, Side::Right);
        assert_eq!(frame.origin.x, 300.0 + 120.0 + BESIDE);
        assert_eq!(frame.origin.y + frame.size.height, 426.0);
    }

    #[test]
    fn near_the_edges_it_turns_and_stays_on_screen() {
        // Right edge: to the creature's left.
        let body = creature(1380.0, 300.0);
        let (frame, side) = menu(SIZE, body, NSPoint::new(1440.0, 400.0), 26.0, SCREEN);
        assert_eq!(side, Side::Left);
        assert_eq!(max_x(frame), 1380.0 - BESIDE);
        // Bottom: pushed up; top: pushed down.
        let (low, _) = menu(
            SIZE,
            creature(300.0, 0.0),
            NSPoint::new(330.0, 20.0),
            26.0,
            SCREEN,
        );
        assert!(within(low), "{low:?}");
        let (high, _) = menu(
            SIZE,
            creature(300.0, 780.0),
            NSPoint::new(330.0, 915.0),
            26.0,
            SCREEN,
        );
        assert!(within(high), "{high:?}");
    }

    #[test]
    fn the_submenu_follows_the_menus_side_unless_it_has_no_room() {
        let main = NSRect::new(NSPoint::new(400.0, 300.0), SIZE);
        let row = NSRect::new(NSPoint::new(408.0, 500.0), NSSize::new(224.0, 36.0));
        let size = NSSize::new(220.0, 160.0);
        let (frame, side) = submenu(size, row, main, Side::Right, 8.0, SCREEN);
        assert_eq!(side, Side::Right);
        assert_eq!(frame.origin.x, 640.0 + NEXT);
        assert_eq!(frame.origin.y + frame.size.height, 544.0);
        // Too near the right edge: it opens on the left.
        let main = NSRect::new(NSPoint::new(1200.0, 300.0), SIZE);
        let (frame, side) = submenu(size, row, main, Side::Right, 8.0, SCREEN);
        assert_eq!(side, Side::Left);
        assert!(within(frame) && max_x(frame) <= 1200.0);
        // Opened on the left, it stays left.
        let main = NSRect::new(NSPoint::new(800.0, 300.0), SIZE);
        let (_, side) = submenu(size, row, main, Side::Left, 8.0, SCREEN);
        assert_eq!(side, Side::Left);
    }

    #[test]
    fn union_and_outset_hold_both() {
        let a = NSRect::new(NSPoint::new(0.0, 10.0), NSSize::new(10.0, 10.0));
        let b = NSRect::new(NSPoint::new(20.0, 0.0), NSSize::new(5.0, 5.0));
        let u = union(a, b);
        assert_eq!(
            (u.origin.x, u.origin.y, u.size.width, u.size.height),
            (0.0, 0.0, 25.0, 20.0)
        );
        let o = outset(u, 2.0);
        assert_eq!((o.origin.x, o.size.width), (-2.0, 29.0));
    }
}
