//! The jelly rolls when it has far to go (docs/creature.md, "Walk"): now and then a
//! stroll with room ahead starts as a short roll, like a wheel, for at most
//! two seconds, then waddles on. The motion engine plays `roll_loop` whole
//! for it (`SceneActivity::Rolling`).
//!
//! Whether a stroll rolls, and for how long, is drawn from the time it
//! started ([`roll_of`]).

use super::doing::{Next, Stroll};
use super::{Creature, World};

/// Share of the strolls that start rolling, when there is room.
pub const ROLL_CHANCE: f64 = 0.3;
/// Room ahead a roll needs, meters (docs/creature.md: 300 pt at size 1).
pub const ROLL_ROOM: f64 = 2.0;
/// Rolling speed, meters per second.
const ROLL_SPEED: f64 = 1.6;
/// It stops rolling this close to a wall or its spot, meters.
const STOP_ROOM: f64 = 0.27;

/// A roll toward a spot, then the waddle on to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Roll {
    /// 1 to the right, -1 to the left.
    pub(super) sign: f64,
    /// Seconds of rolling left.
    pub(super) left: f64,
    /// Where the stroll ends, screen x of the origin.
    pub(super) target: f64,
}

impl Roll {
    /// The roll a stroll starting now, `sign`-ward in `world`, with a leg of
    /// `leg` points, starts with, if it rolls.
    pub fn maybe(c: &Creature, sign: f64, world: &World, leg: f64) -> Option<Roll> {
        let ppm = c.body.ppm();
        let x = c.body.pos.x;
        let room = if sign > 0.0 {
            world.right - x
        } else {
            x - world.left
        };
        let (rolls, seconds) = roll_of(c.clock);
        if !rolls || room < ROLL_ROOM * ppm {
            return None;
        }
        let far = (ROLL_SPEED * seconds * ppm + leg).min(room);
        Some(Roll {
            sign,
            left: seconds,
            target: (x + sign * far).clamp(world.left, world.right),
        })
    }

    pub fn step(&mut self, c: &mut Creature, dt: f64, world: &World) -> Next {
        let ppm = c.body.ppm();
        self.target = self.target.clamp(world.left, world.right);
        self.left -= dt;
        let ahead = (self.target - c.body.pos.x) * self.sign;
        let stop = STOP_ROOM * ppm;
        if self.left <= 0.0 || ahead <= stop {
            if ahead.abs() > c.body.footprint.unit {
                return Next::Go(super::doing::Doing::Stroll(Stroll::under_way(self.target)));
            }
            return Next::Go(c.usual_rest());
        }
        c.body.face_toward(self.sign);
        let travel = (ROLL_SPEED * ppm * dt).min(ahead - stop).max(0.0);
        c.body.pos.x += self.sign * travel;
        Next::Stay
    }
}

/// Whether the stroll that started at `start` (seconds of the creature's
/// clock) rolls, and for how many seconds (1.2 to 2).
pub fn roll_of(start: f64) -> (bool, f64) {
    let mut h = (start * 1000.0).round() as i64 as u64 ^ 0x9E37_79B9_7F4A_7C15;
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    h = h.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
    h ^= h >> 33;
    let a = (h & 0xFFFF) as f64 / 65536.0;
    let b = ((h >> 16) & 0xFFFF) as f64 / 65536.0;
    (a < ROLL_CHANCE, 1.2 + 0.8 * b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::behavior::Temperament;
    use crate::behavior::doing::Doing;
    use crate::creature::footprint::Footprint;

    /// A clock reading at which a new stroll rolls.
    fn rolling_start() -> f64 {
        (0..10_000)
            .map(|i| i as f64 * 0.001)
            .find(|&t| roll_of(t).0)
            .unwrap()
    }

    #[test]
    fn about_a_third_of_the_strolls_roll_and_never_long() {
        let rolls = (0..1000).filter(|i| roll_of(*i as f64 * 7.3).0).count();
        assert!((200..400).contains(&rolls), "{rolls}");
        for i in 0..200 {
            let (_, seconds) = roll_of(i as f64);
            assert!((1.2..=2.0).contains(&seconds));
        }
    }

    #[test]
    fn the_jelly_rolls_far_then_waddles_on() {
        let world = World::for_area(0.0, 3000.0, 800.0, &Footprint::jelly(1.0));
        let mut c = Creature::new(100.0, Footprint::jelly(1.0), &Temperament::JELLY, 3);
        c.clock = rolling_start();
        let roll = Roll::maybe(&c, 1.0, &world, 150.0).expect("it rolls");
        c.go(Doing::Roll(roll));
        let dt = 1.0 / 30.0;
        let (mut rolling, mut seconds) = (0.0, 0.0);
        while seconds < 3.0 {
            c.tick(dt, &world, Default::default());
            seconds += dt;
            if c.activity() == crate::creature::scene::SceneActivity::Rolling {
                rolling += dt;
                assert!(c.scene(Default::default()).velocity.x > 150.0);
            }
        }
        assert!((1.1..=2.05).contains(&rolling), "it rolled {rolling} s");
        assert!(
            c.position().x > 100.0 + 300.0,
            "it went far: {}",
            c.position().x
        );
        assert!(!matches!(c.doing, Doing::Roll(_)));
    }

    #[test]
    fn no_roll_without_room() {
        let mut c = Creature::new(100.0, Footprint::jelly(1.0), &Temperament::JELLY, 3);
        c.clock = rolling_start();
        let world = World::for_area(0.0, 400.0, 800.0, &Footprint::jelly(1.0));
        assert_eq!(Roll::maybe(&c, 1.0, &world, 150.0), None);
        // Rolling toward a wall, it stops short of it.
        c.go(Doing::Roll(Roll {
            sign: 1.0,
            left: 2.0,
            target: world.right,
        }));
        for _ in 0..90 {
            c.tick(1.0 / 30.0, &world, Default::default());
        }
        assert!(c.position().x <= world.right);
    }
}
