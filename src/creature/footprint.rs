//! Where the creature is in its window: the size of the window, the box
//! physics bumps into walls with, where the pointer can hit it and grab it,
//! and its anchors (what it carries, where its bubble hangs).
//!
//! Window points, origin at the window's bottom-left, y up. Anchors are given
//! for the creature facing right; [`Footprint::facing`] mirrors them. The
//! behaviour's `x` and `y` are the window's bottom-left corner.
//!
//! Each kind gives its numbers in meters (a [`Shape`]: the jelly's from
//! docs/creature.md, "Footprint" and "Sockets"), at 1 m = 150 pt times the
//! size factor ([`Footprint::of`]); every kind has the jelly's window.

use glam::DVec2;

/// Points per meter at size 1 (docs/creature.md).
pub const POINTS_PER_METER: f64 = 150.0;
/// The jelly's window, in meters: room for squash, arms, bubbles and the antenna.
const JELLY_WINDOW: (f64, f64) = (1.2, 1.5);
/// One physics step of the jelly, in meters.
const JELLY_UNIT: f64 = 0.02;
/// How far the jelly's drawing goes under its window's bottom, in meters: the
/// feet that dangle when it is held, hangs or clings, the antenna's loop in
/// a spin and the far half of its shadow (the art review's 0.15 m, plus the
/// shadow's).
const JELLY_PAD: f64 = 0.18;

/// An axis-aligned box in window points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    pub fn top(&self) -> f64 {
        self.y + self.height
    }

    pub fn center_x(&self) -> f64 {
        self.x + self.width / 2.0
    }

    pub fn contains(&self, p: DVec2) -> bool {
        p.x >= self.x && p.x <= self.right() && p.y >= self.y && p.y <= self.top()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footprint {
    /// The window's width and height.
    pub window: DVec2,
    /// The physics body: what touches the ground (its bottom) and the walls.
    pub body: Rect,
    /// Where the pointer hits it (its hole counts: that is where you grab):
    /// the body, the antenna, and the band its arms reach out in.
    pub hit: [Rect; 3],
    /// The creature's origin, on the ground between its feet.
    pub origin: DVec2,
    /// Where the pointer holds it, the same whichever way it faces.
    pub grab: DVec2,
    /// What touches the screen's left edge, its right edge and its top when
    /// it clings there.
    pub wall_left: DVec2,
    pub wall_right: DVec2,
    pub ceiling: DVec2,
    /// Where it carries things (the jelly's leading hand).
    pub carry: DVec2,
    /// What it swats and pounces with.
    pub strike: DVec2,
    /// The bottom of its speech pebble's tail.
    pub chat: DVec2,
    /// One small physics step, in points: 2 cm of the jelly.
    pub unit: f64,
    /// Points per meter.
    pub points_per_meter: f64,
    /// Radius it rolls on, in points.
    pub roll_radius: f64,
    /// The user's size factor.
    pub size: f64,
    /// Points the drawing goes on under the window's bottom (the ground):
    /// the window on screen is this much taller, downwards ([`Footprint::canvas`]).
    pub pad: f64,
}

/// A kind's footprint in meters, before the size: what differs from kind
/// to kind (its body, where it is hit and held, what touches the walls,
/// where it carries things and speaks, the radius it rolls on). The
/// window, its pad under the ground and the physics step are every kind's
/// (the jelly's), so the windows, the renderer and the pocket fit them all.
/// Creature meters: x toward its left (screen right facing right), z up
/// from the ground between its feet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// The physics body: x, z, width, height.
    pub body: [f64; 4],
    /// The hit boxes beyond the body: over its head (the antenna, the
    /// crystals) and the band its arms reach out in.
    pub top: [f64; 4],
    pub arms: [f64; 4],
    /// Where the pointer holds it (z over the origin, centred).
    pub grab: f64,
    /// What touches a side wall: x out from the middle, z.
    pub wall: (f64, f64),
    /// What touches the top edge when it hangs there, z: every kind's hook
    /// goes to the same edge (a stemless kind is raised to it, `motion`).
    pub ceiling: f64,
    /// Its leading hand, (x, z): what it carries with and strikes with.
    pub hand: (f64, f64),
    /// The bottom of its speech pebble's tail, z.
    pub chat: f64,
    /// Radius it rolls on.
    pub roll_radius: f64,
}

/// The jelly's (docs/creature.md, "Footprint" and "Sockets").
pub const JELLY: Shape = Shape {
    // 0.64 x 0.77 m from the ground (the dome's base is 0.636 m wide); the
    // antenna adds 0.10 x 0.23 m.
    body: [-0.32, 0.0, 0.64, 0.77],
    top: [-0.05, 0.77, 0.10, 0.23],
    // The arms, out to their tips (socket_hand at 0.372 m).
    arms: [-0.39, 0.12, 0.78, 0.30],
    grab: 0.432,
    // socket_cling_R on the screen's left, socket_cling_L on its right.
    wall: (0.316, 0.260),
    ceiling: 0.948,
    // socket_hand_L leads when it faces right.
    hand: (0.372, 0.250),
    chat: 1.060,
    roll_radius: 0.33,
};

/// Caillou's (docs/caillou.md, its sockets and its meta's `footprint`):
/// a round stone 0.68 m wide and tall, its crystals 0.30 m wide up to
/// 0.81 m, its mittens out to 0.43 m, held by the top of its shell.
pub const CAILLOU: Shape = Shape {
    body: [-0.34, 0.0, 0.68, 0.68],
    top: [-0.15, 0.64, 0.30, 0.17],
    arms: [-0.45, 0.14, 0.90, 0.24],
    grab: 0.600,
    wall: (0.3412, 0.360),
    ceiling: 0.948,
    hand: (0.430, 0.228),
    chat: 0.900,
    roll_radius: 0.30,
};

/// Tiggy's (docs/tiggy.md, its sockets and its meta's `footprint`): a
/// round cub 0.68 m wide at its cheek ruffs and 0.80 m tall, its ears
/// 0.48 m wide up to 0.835 m, its paws out to 0.40 m, held by the scruff.
pub const TIGGY: Shape = Shape {
    body: [-0.34, 0.0, 0.68, 0.80],
    top: [-0.24, 0.76, 0.48, 0.08],
    arms: [-0.42, 0.12, 0.84, 0.38],
    grab: 0.779,
    wall: (0.2794, 0.360),
    ceiling: 0.948,
    hand: (0.296, 0.160),
    chat: 0.960,
    roll_radius: 0.32,
};

/// Melow's (docs/melow.md, its sockets and its meta's `footprint`): a
/// round melon 0.66 m wide and 0.72 m tall, its stem's curl and its leaf
/// 0.32 m wide up to 0.815 m, its hands out to 0.40 m, held by its stem.
pub const MELOW: Shape = Shape {
    body: [-0.33, 0.0, 0.66, 0.72],
    top: [-0.16, 0.70, 0.32, 0.115],
    arms: [-0.40, 0.15, 0.80, 0.31],
    grab: 0.748,
    wall: (0.3269, 0.420),
    ceiling: 0.948,
    hand: (0.3883, 0.2358),
    chat: 0.960,
    roll_radius: 0.31,
};

/// Sprig's (docs/sprig.md, its sockets and its meta's `footprint`): a
/// round-bellied pot 0.58 m wide and 0.535 m tall to its rim, its leaves
/// and its bud 0.56 m wide up to 0.86 m, its mittens out to 0.37 m, held
/// by the rim of its pot.
pub const SPRIG: Shape = Shape {
    body: [-0.29, 0.0, 0.58, 0.535],
    top: [-0.28, 0.50, 0.56, 0.36],
    arms: [-0.37, 0.12, 0.74, 0.28],
    grab: 0.530,
    wall: (0.286, 0.270),
    ceiling: 0.948,
    hand: (0.3203, 0.1765),
    chat: 1.000,
    roll_radius: 0.30,
};

/// How far over the top of what a kind shows the pocket and the detail
/// view open from, in meters: the jelly's speech point over its antenna,
/// the same for every kind.
const OPENING_OVER: f64 = 0.06;

impl Footprint {
    /// Where the pocket and the detail view open from: the top of what it
    /// shows (its body, or what grows over it: the antenna, the crystals,
    /// the ears, the stem, the leaves and the bud), [`OPENING_OVER`] above
    /// it, so every kind's pocket sits as near its head as the jelly's.
    /// The jelly's is its speech point.
    pub fn opening(&self) -> DVec2 {
        let top = self.hit[..2]
            .iter()
            .map(|rect| rect.y + rect.height)
            .fold(0.0, f64::max);
        DVec2::new(self.chat.x, top + OPENING_OVER * self.points_per_meter)
    }

    /// The jelly at `size` (1: 1 m = 150 pt), from the numbers of docs/creature.md.
    pub fn jelly(size: f64) -> Self {
        Self::of(&JELLY, size)
    }

    /// A kind of `shape` at `size` (1: 1 m = 150 pt).
    pub fn of(shape: &Shape, size: f64) -> Self {
        let size = if size.is_finite() && size > 0.0 {
            size
        } else {
            1.0
        };
        let ppm = POINTS_PER_METER * size;
        let window = DVec2::new(JELLY_WINDOW.0, JELLY_WINDOW.1) * ppm;
        let origin = DVec2::new(window.x / 2.0, 0.0);
        // Creature meters (x toward its left, which is screen right; z up).
        let at = |x: f64, z: f64| origin + DVec2::new(x, z) * ppm;
        let rect = |[x, z, w, h]: [f64; 4]| {
            let corner = at(x, z);
            Rect::new(corner.x, corner.y, w * ppm, h * ppm)
        };
        let hand = at(shape.hand.0, shape.hand.1);
        Self {
            window,
            body: rect(shape.body),
            hit: [rect(shape.body), rect(shape.top), rect(shape.arms)],
            origin,
            grab: at(0.0, shape.grab),
            wall_left: at(-shape.wall.0, shape.wall.1),
            wall_right: at(shape.wall.0, shape.wall.1),
            ceiling: at(0.0, shape.ceiling),
            carry: hand,
            strike: hand,
            chat: at(0.0, shape.chat),
            unit: JELLY_UNIT * ppm,
            points_per_meter: ppm,
            roll_radius: shape.roll_radius * ppm,
            size,
            pad: (JELLY_PAD * ppm).round(),
        }
    }

    /// The size of what is drawn: the window and its pad under the ground.
    /// The window on screen has this size, its bottom `pad` points under the
    /// behaviour's `y`.
    pub fn canvas(&self) -> DVec2 {
        DVec2::new(self.window.x, self.window.y + self.pad)
    }

    /// `point` (given facing right) for a creature facing right or left.
    pub fn facing(&self, point: DVec2, right: bool) -> DVec2 {
        if right {
            point
        } else {
            DVec2::new(self.window.x - point.x, point.y)
        }
    }

    /// Whether the window point `p` is on the creature.
    pub fn hits(&self, p: DVec2) -> bool {
        self.hit.iter().any(|rect| rect.contains(p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jelly_keeps_its_numbers_at_150_points_per_meter() {
        let fp = Footprint::jelly(1.0);
        assert!((fp.body.width - 96.0).abs() < 1e-9);
        assert!((fp.body.height - 115.5).abs() < 1e-9);
        assert_eq!(fp.body.y, 0.0, "it stands on the window's bottom");
        assert!((fp.body.center_x() - fp.window.x / 2.0).abs() < 1e-9);
        assert!((fp.chat.y - 159.0).abs() < 1e-9);
        assert!(fp.chat.y < fp.window.y);
        assert!((fp.unit - 3.0).abs() < 1e-9);
        // The hole and the antenna are hits; beside the antenna is not.
        assert!(fp.hits(fp.grab));
        assert!(fp.hits(fp.ceiling));
        assert!(!fp.hits(fp.origin + DVec2::new(30.0, 140.0)));
        // The arm tips are hits; under them, beside the feet, is not.
        assert!(fp.hits(fp.facing(fp.carry, true)));
        assert!(fp.hits(fp.facing(fp.carry, false)));
        assert!(!fp.hits(fp.origin + DVec2::new(57.0, 5.0)));
        assert!((fp.canvas().y - fp.window.y - 27.0).abs() < 1e-9);
        let double = Footprint::jelly(2.0);
        assert!((double.body.width - 2.0 * fp.body.width).abs() < 1e-9);
        assert!((double.unit - 6.0).abs() < 1e-9);
    }

    #[test]
    fn every_pocket_opens_as_near_the_head_as_the_jellys() {
        let jelly = Footprint::jelly(1.0);
        assert!(
            (jelly.opening() - jelly.chat).length() < 1e-9,
            "the jelly's speech point"
        );
        for shape in [CAILLOU, MELOW, SPRIG, TIGGY] {
            let fp = Footprint::of(&shape, 1.0);
            let top = (shape.top[1] + shape.top[3]).max(shape.body[1] + shape.body[3]);
            let over = fp.opening().y - top * fp.points_per_meter;
            assert!(
                (over - 0.06 * fp.points_per_meter).abs() < 1e-9,
                "{shape:?}"
            );
            // Never higher than its speech point: the sprig's was 14 cm
            // over its bud, its pocket far over its head.
            assert!(fp.opening().y <= fp.chat.y + 1e-9, "{shape:?}");
            assert_eq!(fp.opening().x, fp.chat.x);
        }
    }

    #[test]
    fn a_caillou_has_its_own_shape_in_the_jellys_window() {
        let jelly = Footprint::jelly(1.0);
        let caillou = Footprint::of(&CAILLOU, 1.0);
        assert_eq!(caillou.window, jelly.window);
        assert_eq!(caillou.canvas(), jelly.canvas());
        assert_eq!(caillou.origin, jelly.origin);
        assert_eq!(caillou.ceiling, jelly.ceiling);
        assert!((caillou.body.width - 102.0).abs() < 1e-9);
        assert!((caillou.grab.y - 90.0).abs() < 1e-9);
        assert!((caillou.roll_radius - 45.0).abs() < 1e-9);
        // Its crystals and its mittens are hits; over the crystals is not.
        assert!(caillou.hits(caillou.origin + DVec2::new(0.0, 0.8 * 150.0)));
        assert!(caillou.hits(caillou.facing(caillou.carry, false)));
        assert!(!caillou.hits(caillou.origin + DVec2::new(0.0, 0.85 * 150.0)));
        assert_eq!(Footprint::of(&JELLY, 2.0), Footprint::jelly(2.0));
    }

    #[test]
    fn a_tiggy_has_its_own_shape_in_the_jellys_window() {
        let jelly = Footprint::jelly(1.0);
        let tiggy = Footprint::of(&TIGGY, 1.0);
        assert_eq!(tiggy.window, jelly.window);
        assert_eq!(tiggy.canvas(), jelly.canvas());
        assert_eq!(tiggy.ceiling, jelly.ceiling);
        // Held by the scruff, inside its body; its ears and its tail's
        // curl are hits, over its ears is not.
        assert!(tiggy.hits(tiggy.grab));
        assert!(tiggy.hits(tiggy.origin + DVec2::new(0.2 * 150.0, 0.8 * 150.0)));
        assert!(tiggy.hits(tiggy.origin + DVec2::new(-0.40 * 150.0, 0.45 * 150.0)));
        assert!(!tiggy.hits(tiggy.origin + DVec2::new(0.0, 0.86 * 150.0)));
        assert!(tiggy.hits(tiggy.facing(tiggy.carry, false)));
    }

    #[test]
    fn a_melow_has_its_own_shape_in_the_jellys_window() {
        let jelly = Footprint::jelly(1.0);
        let melow = Footprint::of(&MELOW, 1.0);
        assert_eq!(melow.window, jelly.window);
        assert_eq!(melow.canvas(), jelly.canvas());
        assert_eq!(melow.ceiling, jelly.ceiling);
        // Held by its stem, over the melon; its leaf is a hit, over the
        // stem's curl is not.
        assert!(melow.hits(melow.grab));
        assert!(melow.hits(melow.origin + DVec2::new(-0.14 * 150.0, 0.78 * 150.0)));
        assert!(melow.hits(melow.origin + DVec2::new(0.38 * 150.0, 0.25 * 150.0)));
        assert!(!melow.hits(melow.origin + DVec2::new(0.0, 0.84 * 150.0)));
        assert!(melow.hits(melow.facing(melow.carry, false)));
    }

    #[test]
    fn a_sprig_has_its_own_shape_in_the_jellys_window() {
        let jelly = Footprint::jelly(1.0);
        let sprig = Footprint::of(&SPRIG, 1.0);
        assert_eq!(sprig.window, jelly.window);
        assert_eq!(sprig.canvas(), jelly.canvas());
        assert_eq!(sprig.ceiling, jelly.ceiling);
        // Held by the rim of its pot; a leaf out to the side and its bud
        // are hits, over its bud is not.
        assert!(sprig.hits(sprig.grab));
        assert!(sprig.hits(sprig.origin + DVec2::new(0.25 * 150.0, 0.66 * 150.0)));
        assert!(sprig.hits(sprig.origin + DVec2::new(0.0, 0.84 * 150.0)));
        assert!(!sprig.hits(sprig.origin + DVec2::new(0.0, 0.9 * 150.0)));
        assert!(sprig.hits(sprig.facing(sprig.carry, false)));
    }
}
