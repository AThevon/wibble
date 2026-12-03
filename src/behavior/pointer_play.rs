//! Playing with the system pointer: noticing a jiggle, hunting it, pouncing.
//!
//! The jiggle detector keeps the pointer's recent positions in a fixed ring
//! and compares the path it travelled over the last moment with how far it
//! actually got: a pointer shaken on the spot travels far and gets nowhere.

use glam::DVec2;
use serde::{Deserialize, Serialize};

use super::doing::{Doing, Next};
use super::flight::{Airborne, Launch};
use super::{Creature, Temperament, World};

/// How far it plays with the pointer (a setting).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PointerPlay {
    /// Never.
    #[serde(rename = "off")]
    Off,
    /// Runs after a jiggled pointer and pounces, never holds it.
    #[default]
    #[serde(rename = "chase")]
    Chase,
    /// May hold the system pointer for a moment after a pounce.
    #[serde(rename = "catch")]
    Catch,
}

/// A stalker's pounce from farther than this (m, hand to pointer) lands
/// this much short of it; and the seconds it then plays its miss off
/// (docs/tiggy.md, "In the app").
const SHORT_FROM: f64 = 0.35;
const SHORT: f64 = 0.24;
const PLAY_OFF: f64 = 1.4;

/// Samples kept: half a second at up to 90 ticks a second.
const SAMPLES: usize = 48;

/// Where the pointer has been lately.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PointerSense {
    /// Now, relative to the floor.
    at: Option<DVec2>,
    /// (clock, position), `head` the newest, `len` of them valid.
    ring: [(f64, DVec2); SAMPLES],
    head: usize,
    len: usize,
    jiggling: bool,
    /// Points per second, from the last two samples.
    velocity: DVec2,
}

impl Default for PointerSense {
    fn default() -> Self {
        PointerSense {
            at: None,
            ring: [(0.0, DVec2::ZERO); SAMPLES],
            head: 0,
            len: 0,
            jiggling: false,
            velocity: DVec2::ZERO,
        }
    }
}

impl PointerSense {
    /// The pointer is at `at` (or unknown) at `clock`.
    pub fn see(&mut self, at: Option<DVec2>, clock: f64) {
        self.at = at;
        let Some(p) = at else {
            self.len = 0;
            self.velocity = DVec2::ZERO;
            self.jiggling = false;
            return;
        };
        if self.len > 0 {
            let (then, before) = self.ring[self.head];
            if clock > then {
                self.velocity = (p - before) / (clock - then);
            }
            if clock <= then {
                // Seen twice in one tick: the later look wins.
                self.ring[self.head] = (then, p);
                return;
            }
        }
        self.head = (self.head + 1) % SAMPLES;
        self.ring[self.head] = (clock, p);
        self.len = (self.len + 1).min(SAMPLES);
    }

    /// Looks back over the window: a long path that went nowhere is a jiggle.
    pub fn sense(&mut self, clock: f64, t: &Temperament, ppm: f64) {
        if self.at.is_none() || self.len == 0 {
            self.jiggling = false;
            return;
        }
        let newest = self.ring[self.head].1;
        let (mut path, mut later, mut first) = (0.0, newest, newest);
        for back in 1..self.len {
            let (when, p) = self.ring[(self.head + SAMPLES - back) % SAMPLES];
            if clock - when > t.jiggle_window {
                break;
            }
            path += p.distance(later);
            later = p;
            first = p;
        }
        let net = newest.distance(first);
        self.jiggling = path >= t.jiggle_path * ppm && net <= t.jiggle_straightness * path;
    }

    pub fn at(&self) -> Option<DVec2> {
        self.at
    }

    pub fn jiggling(&self) -> bool {
        self.jiggling
    }

    pub fn velocity(&self) -> DVec2 {
        self.velocity
    }
}

/// Running after a jiggled pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Hunt {
    /// Seconds since it noticed the jiggle.
    pub(super) since: f64,
    /// Seconds since the pointer last jiggled.
    pub(super) still_for: f64,
    /// A stalker in reach: seconds coiled, and how long it stays coiled.
    pub(super) coiled: f64,
    pub(super) coil: Option<f64>,
    /// After a missed pounce, the seconds a stalker still plays it off,
    /// facing the pointer, before it hunts on (no startle this time).
    pub(super) play_off: f64,
}

impl Hunt {
    /// After a missed pounce: on with the hunt, past the startle (a stalker
    /// first plays its miss off, facing the pointer).
    pub fn resumed(t: &Temperament) -> Hunt {
        Hunt {
            since: t.startle,
            play_off: if t.stalk.is_some() { PLAY_OFF } else { 0.0 },
            ..Hunt::default()
        }
    }

    pub fn step(&mut self, c: &mut Creature, dt: f64, world: &World) -> Next {
        let t = c.temperament;
        let ppm = c.body.ppm();
        self.since += dt;
        self.still_for = if c.pointer.jiggling() {
            0.0
        } else {
            self.still_for + dt
        };
        let Some(p) = c.pointer.at() else {
            return Next::Go(c.usual_rest());
        };
        if self.still_for >= t.hunt_patience || c.hushed() {
            return Next::Go(c.usual_rest());
        }
        c.body.face_toward(p.x - c.body.middle());
        if self.play_off > 0.0 {
            self.play_off -= dt;
            return Next::Stay;
        }
        if self.since < t.startle {
            return Next::Stay;
        }
        let dx = p.x - c.body.hand().x;
        if dx.abs() <= t.pounce_at * ppm {
            // A stalker waits coiled a moment first.
            if let Some(stalk) = t.stalk {
                let coil = *self.coil.get_or_insert_with(|| c.dice.within(stalk.wiggle));
                self.coiled += dt;
                if self.coiled < coil {
                    return Next::Stay;
                }
            }
            return Next::Go(c.pounce(p));
        }
        self.coiled = 0.0;
        self.coil = None;
        // The last stretch, a stalker creeps.
        let speed = match t.stalk {
            Some(stalk) if dx.abs() <= stalk.near * ppm => stalk.speed,
            _ => t.hunt_speed,
        };
        // Against a wall with the pointer beyond it, it waits there.
        let target = (c.body.pos.x + dx).clamp(world.left, world.right);
        c.body.walk_toward(target, speed * ppm, dt);
        Next::Stay
    }
}

impl Creature {
    /// A jiggle near enough, and nothing against a hunt.
    pub(super) fn may_hunt(&self) -> bool {
        let t = self.temperament;
        let ppm = self.body.ppm();
        let Some(p) = self.pointer.at() else {
            return false;
        };
        let near = (p.x - self.body.middle()).abs() <= t.notice.0 * ppm
            && (0.0..=t.notice.1 * ppm).contains(&p.y);
        let on_it = self.body.footprint.hits(p - self.body.pos);
        self.play != PointerPlay::Off
            && self.pointer.jiggling()
            && near
            && !on_it
            && !self.hushed()
            && self.hunt_wait <= 0.0
            && self.caught.is_none()
            && !self.fondness.glowing()
            && !self.is_catching()
            && self.body.grounded()
    }

    /// A leap whose arc carries its hand up to the pointer at `p`.
    fn pounce(&mut self, p: DVec2) -> Doing {
        let t = self.temperament;
        let ppm = self.body.ppm();
        let g = self.body.gravity();
        let hand = self.body.hand();
        let low = hand.y + t.pounce_rise * ppm;
        let apex = p.y.clamp(low, (t.pounce_apex * ppm).max(low));
        let up = (2.0 * g * (apex - hand.y)).sqrt();
        let flight = up / g;
        let dx = p.x - hand.x;
        // A stalker's long pounce falls short: its paws come down a little
        // before the pointer (its whole flight is twice the climb's).
        let across = if t.stalk.is_some() && dx.abs() > SHORT_FROM * ppm {
            (dx - dx.signum() * SHORT * ppm) / (2.0 * flight).max(1e-3)
        } else {
            dx / flight.max(1e-3)
        };
        self.body.vel = DVec2::new(across, up);
        Doing::Airborne(Airborne::launched(Launch::Pounce))
    }
}
