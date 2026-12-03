//! The jelly's hoop chase (docs/creature.md, "Chase the pointer"): when the pointer
//! has rested a moment within reach, above the floor, the jelly now and then
//! runs under it and leaps so the hole in its body passes round it. The
//! motion engine plays the leap as `chase_hoop_jump` and its tail (a victory
//! wiggle when the pointer went through the hole, else a puzzled tilt).
//!
//! The leap's slow float at the top (`creature::physics::HOOP_HANG_SPEED`
//! and `HOOP_HANG_GRAVITY`) is shared with the motion engine, which times the
//! clip to the flight.

use glam::DVec2;

use super::doing::{Doing, Next};
use super::flight::{Airborne, Launch};
use super::{Creature, PointerPlay, World};
use crate::creature::physics::{HOOP_HANG_GRAVITY, HOOP_HANG_SPEED};

/// The pointer counts as resting once it has moved less than this (points)
/// for [`REST_SECONDS`].
const REST_TRAVEL: f64 = 3.0;
const REST_SECONDS: f64 = 1.0;
/// How far from the creature's middle a resting pointer may be (points at size 1).
const REACH: f64 = 250.0;
/// Heights above the ground (points at size 1) where a leap carries the
/// hole round the pointer: under it, the creature would only swat.
const MIN_HEIGHT: f64 = 60.0;
const MAX_HEIGHT: f64 = 160.0;
/// Chance per second, while the pointer rests in reach, of a hoop chase.
pub const HOOP_RATE: f64 = 0.04;
/// How long the run to the pointer may take before the creature gives up.
const CHASE_SECONDS: f64 = 4.0;
/// The hole's centre above the origin, meters (docs/creature.md).
const HOLE_HEIGHT: f64 = 0.31;
/// The crouch before the leap, seconds: the anticipation that makes the gag
/// read (the motion holds `chase_hoop_jump`'s crouch meanwhile).
pub const HOOP_CROUCH: f64 = 0.2;
/// It takes off this far short of the pointer, meters: the leap carries it
/// forward as it rises.
const RUN_UP: f64 = 0.3;

/// Where the pointer rests.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Hoop {
    /// Where the pointer was when it last moved, and since when it rests.
    at: Option<DVec2>,
    still_for: f64,
}

impl Hoop {
    /// The pointer is to rest anew before another chase.
    pub fn forget(&mut self) {
        self.still_for = 0.0;
    }
}

/// The run under the pointer and the crouch before the leap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Leap {
    /// Seconds left to get there.
    pub(super) left: f64,
    /// Seconds crouched under the pointer.
    pub(super) crouched: f64,
}

impl Default for Leap {
    fn default() -> Self {
        Leap {
            left: CHASE_SECONDS,
            crouched: 0.0,
        }
    }
}

impl Leap {
    pub fn step(&mut self, c: &mut Creature, dt: f64, world: &World) -> Next {
        let ppm = c.body.ppm();
        self.left -= dt;
        let Some(p) = c.pointer.at() else {
            return Next::Go(c.usual_rest());
        };
        if self.left <= 0.0 && self.crouched <= 0.0 {
            return Next::Go(c.usual_rest());
        }
        let toward = p.x - c.body.middle();
        if self.crouched <= 0.0 {
            // Under it, a run-up short: the hole's x is the origin's.
            let spot = p.x - c.body.footprint.origin.x - RUN_UP * ppm * toward.signum();
            let spot = spot.clamp(world.left, world.right);
            let speed = c.temperament.hunt_speed * ppm;
            if !c.body.walk_toward(spot, speed, dt) {
                return Next::Stay;
            }
        }
        c.body.face_toward(toward);
        self.crouched += dt;
        if self.crouched < HOOP_CROUCH {
            return Next::Stay;
        }
        Next::Go(c.leap_at(p))
    }
}

impl Creature {
    /// Measures how long the pointer rests.
    pub(super) fn watch_hoop(&mut self, dt: f64) {
        let Some(p) = self.pointer.at() else {
            self.hoop.at = None;
            return;
        };
        match self.hoop.at {
            Some(at) if at.distance(p) < REST_TRAVEL => self.hoop.still_for += dt,
            _ => {
                self.hoop.at = Some(p);
                self.hoop.still_for = 0.0;
            }
        }
    }

    /// Now and then, the pointer resting in reach, a hoop chase starts.
    pub(super) fn may_leap(&mut self, dt: f64) -> bool {
        let size = self.body.footprint.size;
        let Some(p) = self.pointer.at() else {
            return false;
        };
        let (dx, height) = (p.x - self.body.middle(), p.y - self.body.pos.y);
        // Over the creature itself, a resting pointer is a hand, not a hoop.
        let on_it = self.body.footprint.hits(p - self.body.pos);
        let ready = self.play != PointerPlay::Off
            && !self.hushed()
            && !self.fondness.glowing()
            && self.hunt_wait <= 0.0
            && self.caught.is_none()
            && self.hoop.still_for >= REST_SECONDS
            && dx.abs() <= REACH * size
            && (MIN_HEIGHT * size..=MAX_HEIGHT * size).contains(&height)
            && !on_it;
        ready && self.dice.odds(HOOP_RATE * dt)
    }

    /// The leap whose top carries the hole's centre to `p`, with the slow
    /// float there.
    fn leap_at(&mut self, p: DVec2) -> Doing {
        let ppm = self.body.ppm();
        let g = self.body.gravity();
        let hole = self.body.origin() + DVec2::new(0.0, HOLE_HEIGHT * ppm);
        let rise = (p.y - hole.y).max(0.0);
        let float = HOOP_HANG_SPEED * ppm;
        let slow = g * HOOP_HANG_GRAVITY;
        // Rising through the float alone covers this much.
        let float_rise = float * float / (2.0 * slow);
        let (up, flight) = if rise <= float_rise {
            let up = (2.0 * slow * rise).sqrt();
            (up, up / slow)
        } else {
            let up = (2.0 * g * (rise - float_rise) + float * float).sqrt();
            (up, (up - float) / g + float / slow)
        };
        let across = (p.x - hole.x) / flight.max(1e-3);
        self.body.vel = DVec2::new(across, up);
        Doing::Airborne(Airborne::launched(Launch::Leap))
    }

    /// Whether a hoop chase is under way (the run, the crouch, the leap).
    #[cfg(test)]
    pub(super) fn hoop_chasing(&self) -> bool {
        matches!(
            self.doing,
            Doing::Leap(_)
                | Doing::Airborne(Airborne {
                    launch: Launch::Leap
                })
        )
    }
}
