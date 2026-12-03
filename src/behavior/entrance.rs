//! The arrival: once the welcome ends, the creature comes onto the desktop
//! its own way (docs/creature.md, "Backstage and arrival"): the jelly
//! bounces in, Caillou rolls in, stops and hides behind its mittens,
//! Tiggy gallops in and pounces onto its spot, overdoing the landing,
//! Melow slides in lazily, Sprig grows up out of the floor. Each ends in
//! its own flourish (`Antic::Arrive`), then rests. With Reduce Motion it
//! fades in where it arrives. It never comes out of a side that leads on
//! to another display (it would show cut in the middle of the desk): it
//! takes the other side, and with both open it fades in on its spot and
//! plays its flourish there (Sprig the same when the floor leads on to a
//! display below).
//!
//! Each way is a path over time, from out of sight to `spot` (its window
//! origin's x, on the floor); the scene shows what the motion engine
//! already plays for it (hops landing, a roll, a gallop and a pounce, a
//! slide at rest), then the flourish.

use glam::DVec2;

use super::doing::{Doing, Next, Rest};
use super::{Creature, Side, World};
use crate::creature::footprint::Footprint;
use crate::creature::physics;
use crate::creature::scene::{Antic, HideEdge, SceneActivity};

/// How a kind arrives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrival {
    /// The jelly: bounces in from a side, each bounce lower, a ta-da.
    Bounce,
    /// Caillou: rolls in from a side, pops out of it and hides behind its
    /// mittens.
    Roll,
    /// Tiggy: gallops in from a side, coils and pounces onto its spot,
    /// and overdoes the landing.
    Bound,
    /// Melow: slides in from a side, slowing lazily, and looks over its
    /// glasses.
    Glide,
    /// Sprig: grows up out of the floor where it arrives, and blooms.
    Sprout,
}

/// The way the kind `id` arrives (the jelly's for a kind it does not know).
pub fn arrival_of(id: &str) -> Arrival {
    match id {
        "caillou" => Arrival::Roll,
        "melow" => Arrival::Glide,
        "sprig" => Arrival::Sprout,
        "tiggy" => Arrival::Bound,
        _ => Arrival::Bounce,
    }
}

impl Arrival {
    /// Seconds between its stop and its flourish (the clip that ends the
    /// way in plays out first: the roll's pop out, a landing's squash).
    fn settle(self) -> f64 {
        match self {
            Arrival::Bounce => 0.2,
            Arrival::Roll => 0.8,
            Arrival::Bound | Arrival::Sprout => 0.0,
            Arrival::Glide => 0.15,
        }
    }

    /// Seconds of its flourish: its kind's clip at 30 frames a second
    /// (`come_back_tada`, `shy_peek`, `land_overdo`, `glasses_peek`,
    /// `bloom_show`).
    pub fn flourish(self) -> f64 {
        let frames = match self {
            Arrival::Bounce => 40,
            Arrival::Roll => 84,
            Arrival::Bound | Arrival::Glide => 54,
            Arrival::Sprout => 78,
        };
        f64::from(frames) / 30.0
    }

    /// It comes in from a side (not up out of the floor).
    fn comes_in_sideways(self) -> bool {
        self != Arrival::Sprout
    }
}

/// Seconds of the fade in, with Reduce Motion.
const FADE_IN: f64 = 0.6;
/// The bounces: the first one's length (s), each next this much shorter,
/// the ground between two (s), and about how far each goes (meters).
const BOUNCE_FIRST: f64 = 0.62;
const BOUNCE_SHRINK: f64 = 0.8;
const BOUNCE_GROUND: f64 = 0.09;
const BOUNCE_REACH: f64 = 1.5;
/// The roll's speed (meters per second), and the time it takes to slow
/// down at its end (s).
const ROLL_SPEED: f64 = 2.1;
const ROLL_SLOW: f64 = 0.35;
/// The gallop's speed (m/s), the coil before the pounce (s), the pounce's
/// length (s) and how far it goes (m).
const GALLOP: f64 = 1.9;
const COIL: f64 = 0.45;
const POUNCE: f64 = 0.56;
const POUNCE_REACH: f64 = 1.25;
/// The slide's length (s): it slows all the way (it came in at twice its
/// mean speed).
const GLIDE_MIN: f64 = 2.4;
const GLIDE_MAX: f64 = 3.2;
const GLIDE_SPEED: f64 = 2.0;
/// The growing: how long (s), and how deep under the floor it starts
/// (meters under its top: past what a peek clip still blending in rides
/// it up).
const SPROUT: f64 = 2.0;
const SPROUT_DEEP: f64 = 0.4;

/// Out of sight past a side, meters from its middle to the edge.
const PAST_SIDE: f64 = 0.62;

/// A way in asked for in the middle of a peek: it sets off once out of
/// sight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Then {
    pub(super) spot: f64,
    pub(super) arrival: Arrival,
    pub(super) reduced: bool,
}

/// Arriving.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Entrance {
    pub(super) arrival: Arrival,
    /// Where its window origin starts and ends, screen x (y on the floor).
    pub(super) from: f64,
    pub(super) spot: f64,
    /// Seconds since it set off, and of its way in.
    pub(super) since: f64,
    pub(super) travel: f64,
    /// A fade in at its spot (Reduce Motion, or nowhere to come from).
    pub(super) fade: bool,
    /// It plays its flourish once in (not with Reduce Motion).
    pub(super) flourish: bool,
    /// Its bounces, when it bounces: each one's length (s).
    pub(super) hops: [f64; 6],
    pub(super) hop_count: usize,
}

fn smooth(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// What shows over the creature's origin, points.
fn top_of(fp: &Footprint) -> f64 {
    let body = fp.body.y + fp.body.height;
    let over = fp.hit[1].y + fp.hit[1].height;
    body.max(over) - fp.origin.y
}

impl Entrance {
    fn new(arrival: Arrival, spot: f64, side: Side, world: &World, fp: &Footprint) -> Entrance {
        let ppm = fp.points_per_meter;
        let middle = fp.body.center_x();
        let from = match (arrival.comes_in_sideways(), side) {
            (false, _) => spot,
            (true, Side::Left) => world.left + fp.wall_left.x - PAST_SIDE * ppm - middle,
            (true, Side::Right) => world.right + fp.wall_right.x + PAST_SIDE * ppm - middle,
        };
        let far = (spot - from).abs() / ppm;
        let mut hops = [0.0; 6];
        let mut hop_count = 0;
        let travel = match arrival {
            Arrival::Bounce => {
                // As many bounces as it takes, each lower and shorter.
                let count = ((far / BOUNCE_REACH).round() as usize).clamp(3, hops.len());
                let mut length = BOUNCE_FIRST;
                for hop in hops.iter_mut().take(count) {
                    *hop = length;
                    length *= BOUNCE_SHRINK;
                }
                hop_count = count;
                hops.iter().sum::<f64>() + BOUNCE_GROUND * (count - 1) as f64
            }
            Arrival::Roll => far / ROLL_SPEED + ROLL_SLOW / 2.0,
            Arrival::Bound => {
                let gallop = (far - POUNCE_REACH).max(0.0);
                gallop / GALLOP + COIL + POUNCE
            }
            Arrival::Glide => (2.0 * far / GLIDE_SPEED).clamp(GLIDE_MIN, GLIDE_MAX),
            Arrival::Sprout => SPROUT,
        };
        Entrance {
            arrival,
            from,
            spot,
            since: 0.0,
            travel,
            fade: false,
            flourish: true,
            hops,
            hop_count,
        }
    }

    /// 1 to the right, -1 to the left.
    fn sign(&self) -> f64 {
        if self.spot >= self.from { 1.0 } else { -1.0 }
    }

    /// Where its window origin is `t` seconds in, and what the scene shows.
    fn at(&self, t: f64, fp: &Footprint) -> (DVec2, SceneActivity) {
        let ppm = fp.points_per_meter;
        let t = t.clamp(0.0, self.travel);
        let span = self.spot - self.from;
        let x_at = |u: f64| self.from + span * u;
        match self.arrival {
            Arrival::Bounce => {
                // Along at an even pace; up and down in each bounce, at
                // gravity's pull, the ground a moment between two.
                let x = x_at(t / self.travel);
                let mut start = 0.0;
                for &length in &self.hops[..self.hop_count] {
                    if t < start + length {
                        let s = t - start;
                        let g = physics::GRAVITY * ppm;
                        let y = 0.5 * g * s * (length - s);
                        return (DVec2::new(x, y), SceneActivity::Idle);
                    }
                    start += length + BOUNCE_GROUND;
                    if t < start {
                        return (DVec2::new(x, 0.0), SceneActivity::Idle);
                    }
                }
                (DVec2::new(x_at(1.0), 0.0), SceneActivity::Idle)
            }
            Arrival::Roll => {
                // At its speed, then slowing evenly to a stop on its spot.
                let total = self.travel;
                let cruise = total - ROLL_SLOW;
                let speed = span / (cruise + ROLL_SLOW / 2.0);
                let x = if t <= cruise {
                    self.from + speed * t
                } else {
                    let s = t - cruise;
                    self.from + speed * cruise + speed * (s - s * s / (2.0 * ROLL_SLOW))
                };
                (DVec2::new(x, 0.0), SceneActivity::Rolling)
            }
            Arrival::Bound => {
                let reach = POUNCE_REACH * ppm * self.sign();
                let gallop = self.travel - COIL - POUNCE;
                let coil_at = self.spot - reach;
                if t < gallop {
                    let x = self.from + (coil_at - self.from) * (t / gallop.max(1e-6));
                    (DVec2::new(x, 0.0), SceneActivity::Walking)
                } else if t < gallop + COIL {
                    (DVec2::new(coil_at, 0.0), SceneActivity::Hunting)
                } else {
                    let s = t - gallop - COIL;
                    let g = physics::GRAVITY * ppm;
                    let x = coil_at + reach * (s / POUNCE);
                    let y = 0.5 * g * s * (POUNCE - s);
                    (DVec2::new(x, y.max(0.0)), SceneActivity::Falling)
                }
            }
            Arrival::Glide => {
                // In fast, slowing all the way: a push, then it coasts.
                let u = t / self.travel;
                (
                    DVec2::new(x_at(1.0 - (1.0 - u) * (1.0 - u)), 0.0),
                    SceneActivity::Idle,
                )
            }
            Arrival::Sprout => {
                let deep = -(top_of(fp) + SPROUT_DEEP * ppm);
                let u = smooth(t / self.travel);
                // Slow at first, as a shoot pushing up, then up it comes.
                let y = deep * (1.0 - u);
                (DVec2::new(self.spot, y), SceneActivity::Idle)
            }
        }
    }

    pub fn step(&mut self, c: &mut Creature, dt: f64) -> Next {
        self.since += dt;
        c.caught = None;
        c.body.vel = DVec2::ZERO;
        let fp = c.body.footprint;
        if self.fade {
            c.body.pos = DVec2::new(self.spot, 0.0);
            let flourish = if self.flourish {
                self.arrival.flourish()
            } else {
                0.0
            };
            if self.since >= FADE_IN + flourish {
                c.just_arrived = true;
                return Next::Go(Doing::Rest(Rest::for_secs(2.0)));
            }
            return Next::Stay;
        }
        let (pos, _) = self.at(self.since, &fp);
        c.body.pos = pos;
        if self.arrival.comes_in_sideways() {
            c.body.side = Side::of(self.sign());
        }
        let end = self.travel + self.arrival.settle() + self.arrival.flourish();
        if self.since >= end {
            c.just_arrived = true;
            // It turns to the user's side of the screen as it rests.
            return Next::Go(Doing::Rest(Rest::for_secs(2.5)));
        }
        Next::Stay
    }

    /// What the scene shows now.
    pub fn activity(&self, fp: &Footprint) -> SceneActivity {
        if self.fade || self.since >= self.travel {
            return SceneActivity::Idle;
        }
        self.at(self.since, fp).1
    }

    /// Its flourish, once it has settled.
    pub fn antic(&self) -> Option<Antic> {
        let start = if self.fade {
            FADE_IN
        } else {
            self.travel + self.arrival.settle()
        };
        (self.flourish && self.since >= start).then_some(Antic::Arrive)
    }

    /// How opaque its window is now.
    pub fn opacity(&self) -> f64 {
        if self.fade {
            (self.since / FADE_IN).min(1.0)
        } else {
            1.0
        }
    }

    /// The edge its window is cut at while part of it is past one.
    pub fn cut(&self, c: &Creature, world: &World) -> Option<HideEdge> {
        if self.fade {
            return None;
        }
        let fp = &c.body.footprint;
        let x = c.body.pos.x;
        let middle = x + fp.body.center_x();
        let reach = fp.hit[2].width.max(fp.body.width) / 2.0;
        if c.body.pos.y < 0.0 {
            Some(HideEdge::Bottom)
        } else if middle - reach < world.left + fp.wall_left.x {
            Some(HideEdge::Left)
        } else if middle + reach > world.right + fp.wall_right.x {
            Some(HideEdge::Right)
        } else {
            None
        }
    }
}

impl Creature {
    /// Comes onto the desktop its own way (`arrival`), from backstage or
    /// from wherever it is, ending on the floor with its window origin at
    /// `spot` (kept inside `world`); from the nearer side that does not
    /// lead on to another display; a fade in there with `reduced`. In the
    /// middle of a peek it ducks back first and sets off once out of
    /// sight (never a cut).
    pub fn enter(&mut self, spot: f64, arrival: Arrival, world: &World, reduced: bool) {
        if let Doing::Backstage(b) = &mut self.doing
            && b.is_peeking()
        {
            b.then = Some(Then {
                spot,
                arrival,
                reduced,
            });
            self.duck();
            return;
        }
        let doing = self.entrance(spot, arrival, world, reduced);
        self.go(doing);
    }

    /// Sets off on its way in (`enter`), and that way.
    pub(super) fn entrance(
        &mut self,
        spot: f64,
        arrival: Arrival,
        world: &World,
        reduced: bool,
    ) -> Doing {
        let spot = spot.clamp(world.left, world.right);
        let middle = (world.left + world.right) / 2.0;
        let open = world.open;
        let nearer = if spot < middle {
            Side::Left
        } else {
            Side::Right
        };
        let side = match nearer {
            Side::Left if open.left && !open.right => Side::Right,
            Side::Right if open.right && !open.left => Side::Left,
            nearer => nearer,
        };
        // Nowhere to come from: both sides lead on (Sprig: the floor).
        let nowhere = if arrival.comes_in_sideways() {
            open.left && open.right
        } else {
            open.bottom
        };
        let fp = self.body.footprint;
        let mut entrance = Entrance::new(arrival, spot, side, world, &fp);
        entrance.fade = reduced || nowhere;
        entrance.flourish = !reduced;
        self.caught = None;
        self.hoop.forget();
        self.body.vel = DVec2::ZERO;
        self.just_arrived = false;
        self.body.pos = if entrance.fade {
            DVec2::new(spot, 0.0)
        } else {
            entrance.at(0.0, &fp).0
        };
        self.last_pos = self.body.pos;
        if arrival.comes_in_sideways() && !entrance.fade {
            self.face(Side::of(entrance.sign()));
        }
        Doing::Entrance(entrance)
    }

    /// On its way in after the welcome (or about to set off, a peek
    /// ducking back first).
    pub fn is_arriving(&self) -> bool {
        match self.doing {
            Doing::Entrance(_) => true,
            Doing::Backstage(b) => b.then.is_some(),
            _ => false,
        }
    }

    /// Its entrance ended on this tick.
    pub fn just_arrived(&self) -> bool {
        self.just_arrived
    }

    /// The edge its window is cut at now: hiding, peeking from
    /// backstage, or coming in past one.
    pub fn cut_edge(&self) -> Option<HideEdge> {
        match self.doing {
            Doing::Hide(h) => Some(h.edge),
            Doing::Backstage(b) => b.cut(),
            Doing::Entrance(e) => self.room.and_then(|world| e.cut(self, &world)),
            _ => None,
        }
    }
}
