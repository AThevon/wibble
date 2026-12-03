//! Carried by the pointer: its window follows the pointer's grab, its body
//! swings under it like a pendulum, and when let go it flies off with the
//! speed it was carried at.

use glam::DVec2;

use super::doing::{Doing, Next};
use super::flight::Airborne;
use super::{Creature, Side};
use crate::creature::scene::HideEdge;

/// How far past a closed edge the pointer pushes it (meters) to mean
/// "hide there", and for how long (seconds), before it is let go.
pub const PUSH_PAST: f64 = 0.28;
pub const PUSH_FOR: f64 = 0.2;
/// A release faster than this (meters per second) is a throw, not a drop
/// at the edge.
const DROP_SPEED: f64 = 1.2;
/// The longest piece of time the pendulum swings in one go, seconds.
const SWING_STEP: f64 = 1.0 / 240.0;

/// Hanging from the pointer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Carried {
    /// Seconds since it was lifted.
    pub(super) since: f64,
    /// Swing away from hanging straight down, radians (counter-clockwise
    /// as seen), and its rate.
    pub(super) swing: f64,
    pub(super) swing_rate: f64,
    /// The carry velocity, smoothed, points per second.
    pub(super) velocity: DVec2,
    /// The closed edge the pointer pushes it past, and for how long.
    pub(super) push: Option<(HideEdge, f64)>,
}

impl Carried {
    fn new() -> Carried {
        Carried {
            since: 0.0,
            swing: 0.0,
            swing_rate: 0.0,
            velocity: DVec2::ZERO,
            push: None,
        }
    }

    pub fn step(&mut self, c: &mut Creature, dt: f64) -> Next {
        let t = c.temperament;
        let ppm = c.body.ppm();
        self.since += dt;
        if let Some((_, held)) = &mut self.push {
            *held += dt;
        }
        let lean_of = |velocity: DVec2| {
            (-t.swing_lean * velocity.x / ppm).clamp(-t.swing_lean_most, t.swing_lean_most)
        };
        let lean_before = lean_of(self.velocity);
        // How it moved since the last tick, smoothed over `carry_follow`.
        let moved = (c.body.pos - c.last_pos) / dt;
        let blend = 1.0 - (-dt / t.carry_follow.max(1e-3)).exp();
        self.velocity += (moved - self.velocity) * blend;
        c.body.vel = self.velocity;
        // The pendulum leans against the carry: carried right, its feet
        // trail left (a clockwise swing, negative). It swings in short equal
        // pieces, its lean going from the last tick's to this one's over
        // them, so that it swings the same at any tick rate.
        let lean = lean_of(self.velocity);
        let w = std::f64::consts::TAU * t.swing_freq;
        // A hair under, so that a thirtieth of a second is eight pieces.
        let pieces = (dt / SWING_STEP - 1e-9).ceil().max(1.0);
        let piece = dt / pieces;
        for i in 0..pieces as usize {
            let along = (i as f64 + 0.5) / pieces;
            let toward = lean_before + (lean - lean_before) * along;
            let pull = -w * w * (self.swing - toward) - 2.0 * t.swing_damping * w * self.swing_rate;
            self.swing_rate += pull * piece;
            self.swing += self.swing_rate * piece;
            if self.swing.abs() > t.swing_limit {
                self.swing = self.swing.clamp(-t.swing_limit, t.swing_limit);
                self.swing_rate = 0.0;
            }
        }
        Next::Stay
    }
}

impl Creature {
    pub fn lift(&mut self) {
        if self.is_carried() {
            return;
        }
        // Picked up, the pointer goes free and the game is over.
        self.caught = None;
        self.hoop.forget();
        self.body.vel = DVec2::ZERO;
        self.away.asleep = false;
        self.go(Doing::Carried(Carried::new()));
    }

    /// Its window origin to (x, y above the floor), kept between the closed
    /// walls and under a closed ceiling.
    pub fn carry_to(&mut self, x: f64, y: f64) {
        if !self.is_carried() {
            return;
        }
        let push = self.room.and_then(|world| self.pushed_past(&world, x, y));
        if let Doing::Carried(carried) = &mut self.doing {
            carried.push = match (carried.push, push) {
                (Some((was, held)), Some(edge)) if was == edge => Some((edge, held)),
                (_, Some(edge)) => Some((edge, 0.0)),
                (_, None) => None,
            };
        }
        let (mut x, mut y) = (x, y.max(0.0));
        if let Some(world) = self.room {
            if !world.open.left {
                x = x.max(world.left);
            }
            if !world.open.right {
                x = x.min(world.right);
            }
            if !world.open.top {
                y = y.min(world.top);
            }
        }
        self.body.pos = DVec2::new(x, y);
    }

    /// The closed edge the window origin (`x`, `y` asked) goes past enough
    /// to mean hiding there: a side, or the bottom.
    fn pushed_past(&self, world: &super::World, x: f64, y: f64) -> Option<HideEdge> {
        let past = PUSH_PAST * self.body.ppm();
        if !world.open.right && x > world.right + past {
            Some(HideEdge::Right)
        } else if !world.open.left && x < world.left - past {
            Some(HideEdge::Left)
        } else if y < -past {
            Some(HideEdge::Bottom)
        } else {
            None
        }
    }

    /// Whether it hides at the edges it is dropped at (a setting).
    pub fn set_edge_hiding(&mut self, on: bool) {
        self.edge_hiding = on;
    }

    /// Let go: it flies off at the speed it was carried, capped, facing the
    /// throw when it is a real one; dropped while pushed past a closed edge
    /// (and not thrown), it hides there.
    pub fn let_go(&mut self) {
        let Doing::Carried(carried) = self.doing else {
            return;
        };
        let t = self.temperament;
        let ppm = self.body.ppm();
        if let Some((edge, held)) = carried.push
            && self.edge_hiding
            && held >= PUSH_FOR
            && carried.velocity.length() <= DROP_SPEED * ppm
        {
            self.go(Doing::Rest(super::doing::Rest::for_secs(1.0)));
            self.hide(edge, self.reduced_motion);
            return;
        }
        let cap = t.throw_cap * ppm;
        let mut v = carried.velocity;
        if v.length() > cap {
            v = v.normalize() * cap;
        }
        if v.x.abs() > t.throw_face * ppm {
            self.body.side = Side::of(v.x);
        }
        self.body.vel = v;
        self.go(Doing::Airborne(Airborne::drop()));
    }
}
