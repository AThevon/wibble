//! Hiding: out of the way at a screen edge (docs/creature.md, "Hiding").
//!
//! It burrows into the bottom of the screen or dives off a side edge
//! (`Leaving`), stays there as a tiny peek, the tip of its antenna over the
//! floor or a sliver of its face round the edge (`Peeking`: it rises to
//! look when the pointer comes near, and now and then of its own), and
//! comes back with a jump when asked (`Returning`), landing in a ta-da.
//! With Reduce Motion it fades out and in instead of moving. The window's
//! cut at the edge, and the timer that calls it back, are the app's.

use glam::DVec2;

use super::antics::Acting;
use super::doing::{Doing, Next, Rest};
use super::{Creature, Side, World};
use crate::creature::scene::{Antic, HideEdge, HidePhase};

/// How deep it sinks into the floor, meters: peeking least (the antenna's
/// loop and stem over the floor) and most (its eyes over it).
pub const BOTTOM_DEEP: f64 = 0.86;
pub const BOTTOM_SHALLOW: f64 = 0.50;
/// How far its middle is past a side edge, meters: peeking least (a
/// sliver of its face, leaning round the edge) and most.
pub const SIDE_DEEP: f64 = 0.2;
pub const SIDE_SHALLOW: f64 = 0.04;
/// Seconds of the dive and of the burrow (`hide_dive`, `hide_burrow`).
pub const LEAVE_SIDE: f64 = 0.8;
pub const LEAVE_BOTTOM: f64 = 1.0;
/// Seconds of each fade with Reduce Motion.
pub const FADE: f64 = 0.3;
/// Seconds it looks out before the jump back.
pub const LOOK_OUT: f64 = 0.35;
/// The time constant of its rise and duck, seconds.
const RISE: f64 = 0.22;
/// The pointer this near the peek (meters) makes it rise to look.
const NOTICE: f64 = 1.1;
/// Its own looks out: every so often (seconds), each this long.
const LOOKS: (f64, f64) = (16.0, 40.0);
const LOOK_FOR: f64 = 1.6;
/// The jump back: how high over the floor it goes from the bottom
/// (meters), and its speed off a side (meters per second, in and up).
const POP_APEX: f64 = 0.42;
const SIDE_JUMP: (f64, f64) = (1.5, 2.6);
/// The hop before a dive or a burrow, meters.
const HOP: (f64, f64) = (0.18, 0.16);

/// Out of the way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hidden {
    pub(super) edge: HideEdge,
    pub(super) phase: HidePhase,
    /// Seconds in `phase`.
    pub(super) since: f64,
    /// Its window origin when the phase began.
    pub(super) from: DVec2,
    /// Its height on a side edge, points above the floor.
    pub(super) height: f64,
    /// How far it peeks out, 0 .. 1, eased.
    pub(super) peek: f64,
    /// Seconds before it looks out of its own, and into a look.
    pub(super) next_look: f64,
    pub(super) looking: Option<f64>,
    /// Reduce Motion: fades instead of moves.
    pub(super) fade: bool,
    /// The jump back: launched, its velocity (points per second), and
    /// whether it is over the floor yet.
    pub(super) launched: bool,
    pub(super) vel: DVec2,
    pub(super) out: bool,
}

/// Where its window origin goes to peek out `peek` (0 .. 1) at `edge`:
/// `x` its origin's x (the bottom), `height` its height (a side).
pub fn peek_origin(
    edge: HideEdge,
    world: &World,
    footprint: &crate::creature::footprint::Footprint,
    peek: f64,
    x: f64,
    height: f64,
) -> DVec2 {
    let ppm = footprint.points_per_meter;
    let peek = peek.clamp(0.0, 1.0);
    let middle_to_origin = footprint.body.center_x();
    let height = height.clamp(0.0, world.top.max(0.0));
    match edge {
        HideEdge::Bottom => {
            let deep = BOTTOM_DEEP + (BOTTOM_SHALLOW - BOTTOM_DEEP) * peek;
            DVec2::new(x.clamp(world.left, world.right), -deep * ppm)
        }
        HideEdge::Right => {
            let past = SIDE_DEEP + (SIDE_SHALLOW - SIDE_DEEP) * peek;
            let edge = world.right + footprint.wall_right.x;
            DVec2::new(edge + past * ppm - middle_to_origin, height)
        }
        HideEdge::Left => {
            let past = SIDE_DEEP + (SIDE_SHALLOW - SIDE_DEEP) * peek;
            let edge = world.left + footprint.wall_left.x;
            DVec2::new(edge - past * ppm - middle_to_origin, height)
        }
        // Upside down over the top: the welcome's peeks only
        // (`backstage::peek_at`).
        HideEdge::Top => super::backstage::peek_at(HideEdge::Top, x, 1.0, peek, world, footprint),
    }
}

/// The way it faces while it hides at `edge`: into the screen.
fn facing(edge: HideEdge, now: Side) -> Side {
    match edge {
        HideEdge::Left => Side::Right,
        HideEdge::Right => Side::Left,
        HideEdge::Bottom | HideEdge::Top => now,
    }
}

fn smooth(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

impl Hidden {
    pub(super) fn new(edge: HideEdge, from: DVec2, fade: bool, first_look: f64) -> Hidden {
        Hidden {
            edge,
            phase: HidePhase::Leaving,
            since: 0.0,
            from,
            height: from.y.max(0.0),
            peek: 0.0,
            next_look: first_look,
            looking: None,
            fade,
            launched: false,
            vel: DVec2::ZERO,
            out: false,
        }
    }

    fn enter(&mut self, phase: HidePhase, at: DVec2) {
        self.phase = phase;
        self.since = 0.0;
        self.from = at;
    }

    /// How opaque its window is now (fades with Reduce Motion), 0 .. 1.
    pub fn opacity(&self) -> f64 {
        if !self.fade {
            return 1.0;
        }
        let t = self.since;
        match self.phase {
            HidePhase::Leaving | HidePhase::Returning if t < FADE => 1.0 - t / FADE,
            HidePhase::Leaving | HidePhase::Returning => ((t - FADE) / FADE).min(1.0),
            HidePhase::Peeking => 1.0,
        }
    }

    pub fn step(&mut self, c: &mut Creature, dt: f64, world: &World) -> Next {
        self.since += dt;
        c.body.vel = DVec2::ZERO;
        c.caught = None;
        match self.phase {
            HidePhase::Leaving => self.leave(c, world),
            HidePhase::Peeking => {
                self.peek_out(c, dt, world);
                Next::Stay
            }
            HidePhase::Returning => self.come_back(c, dt, world),
        }
    }

    fn leave(&mut self, c: &mut Creature, world: &World) -> Next {
        let fp = c.body.footprint;
        let ppm = fp.points_per_meter;
        let target = peek_origin(self.edge, world, &fp, 0.0, self.from.x, self.height);
        let t = self.since;
        if self.fade {
            c.body.pos = if t < FADE { self.from } else { target };
            if t >= 2.0 * FADE {
                self.enter(HidePhase::Peeking, target);
            }
            return Next::Stay;
        }
        c.body.side = facing(self.edge, c.body.side);
        match self.edge {
            // It never hides at the top of its own: as at the bottom.
            HideEdge::Bottom | HideEdge::Top => {
                // A crouch, a hop, then head first into the floor.
                let crouch = 0.3;
                let top = self.from.y + HOP.1 * ppm;
                let y = if t < crouch {
                    self.from.y
                } else if t < crouch + 0.2 {
                    let u = (t - crouch) / 0.2;
                    self.from.y + (top - self.from.y) * (1.0 - (1.0 - u) * (1.0 - u))
                } else {
                    let u = ((t - crouch - 0.2) / (LEAVE_BOTTOM - crouch - 0.2)).min(1.0);
                    top + (target.y - top) * u * u
                };
                c.body.pos = DVec2::new(target.x, y);
                if t >= LEAVE_BOTTOM {
                    c.body.pos = target;
                    self.enter(HidePhase::Peeking, target);
                }
            }
            HideEdge::Left | HideEdge::Right => {
                // A crouch, then a hop backwards round the edge.
                let crouch = 0.25;
                let u = ((t - crouch) / (LEAVE_SIDE - crouch)).clamp(0.0, 1.0);
                let s = smooth(u);
                let arc = HOP.0 * ppm * (std::f64::consts::PI * u).sin();
                c.body.pos = DVec2::new(
                    self.from.x + (target.x - self.from.x) * s,
                    self.from.y + (target.y - self.from.y) * s + arc,
                );
                if t >= LEAVE_SIDE {
                    c.body.pos = target;
                    self.enter(HidePhase::Peeking, target);
                }
            }
        }
        Next::Stay
    }

    /// The peek: it rises when the pointer comes near, and now and then to
    /// look round of its own, then ducks back.
    fn peek_out(&mut self, c: &mut Creature, dt: f64, world: &World) {
        let fp = c.body.footprint;
        let ppm = fp.points_per_meter;
        let x = c.body.pos.x;
        self.next_look -= dt;
        if self.looking.is_none() && self.next_look <= 0.0 && !c.hushed() {
            self.looking = Some(0.0);
            self.next_look = c.dice.within(LOOKS);
        }
        if let Some(t) = &mut self.looking {
            *t += dt;
            if *t > LOOK_FOR {
                self.looking = None;
            }
        }
        let low = peek_origin(self.edge, world, &fp, 0.0, x, self.height);
        let spot = c.body.origin() - c.body.pos + low + DVec2::new(0.0, 0.3 * ppm);
        let near = c.pointer.at().is_some_and(|p| {
            let to = match self.edge {
                HideEdge::Bottom | HideEdge::Top => DVec2::new(c.body.middle(), 0.0),
                HideEdge::Left => DVec2::new(world.left + fp.wall_left.x, spot.y),
                HideEdge::Right => DVec2::new(world.right + fp.wall_right.x, spot.y),
            };
            p.distance(to) <= NOTICE * ppm
        });
        let wanted = if near || self.looking.is_some() {
            1.0
        } else {
            0.0
        };
        self.peek += (wanted - self.peek) * (1.0 - (-dt / RISE).exp());
        c.body.side = facing(self.edge, c.body.side);
        if let (HideEdge::Bottom, Some(p)) = (self.edge, c.pointer.at()) {
            c.body.face_toward(p.x - c.body.middle());
        }
        c.body.pos = peek_origin(self.edge, world, &fp, self.peek, x, self.height);
    }

    fn come_back(&mut self, c: &mut Creature, dt: f64, world: &World) -> Next {
        let fp = c.body.footprint;
        let ppm = fp.points_per_meter;
        let t = self.since;
        if self.fade {
            if t < FADE {
                return Next::Stay;
            }
            let inside = match self.edge {
                HideEdge::Bottom | HideEdge::Top => {
                    DVec2::new(c.body.pos.x.clamp(world.left, world.right), 0.0)
                }
                HideEdge::Right => DVec2::new(world.right - 0.2 * ppm, 0.0),
                HideEdge::Left => DVec2::new(world.left + 0.2 * ppm, 0.0),
            };
            c.body.pos = inside;
            if t >= 2.0 * FADE {
                return Next::Go(Doing::Rest(Rest::for_secs(2.0)));
            }
            return Next::Stay;
        }
        c.body.side = facing(self.edge, c.body.side);
        if !self.launched {
            // It looks out first, then jumps.
            self.peek += (1.0 - self.peek) * (1.0 - (-dt / (RISE * 0.6)).exp());
            c.body.pos = peek_origin(self.edge, world, &fp, self.peek, c.body.pos.x, self.height);
            if t < LOOK_OUT {
                return Next::Stay;
            }
            self.launched = true;
            let g = c.body.gravity();
            self.vel = match self.edge {
                HideEdge::Bottom | HideEdge::Top => {
                    let rise = (-c.body.pos.y).max(0.0) + POP_APEX * ppm;
                    DVec2::new(0.0, (2.0 * g * rise).sqrt())
                }
                HideEdge::Right => DVec2::new(-SIDE_JUMP.0 * ppm, SIDE_JUMP.1 * ppm),
                HideEdge::Left => DVec2::new(SIDE_JUMP.0 * ppm, SIDE_JUMP.1 * ppm),
            };
        }
        let g = c.body.gravity();
        let body = &mut c.body;
        let (from, rise) = (body.pos, self.vel.y);
        body.pos += self.vel * dt + DVec2::new(0.0, -0.5 * g * dt * dt);
        self.vel.y -= g * dt;
        body.vel = self.vel;
        let inside = body.pos.x >= world.left && body.pos.x <= world.right;
        if inside {
            body.pos.x = body.pos.x.clamp(world.left, world.right);
        }
        if body.pos.y > 0.0 {
            self.out = true;
        }
        let landed =
            body.pos.y <= 0.0 && self.vel.y < 0.0 && (self.out || self.edge != HideEdge::Bottom);
        if !landed {
            return Next::Stay;
        }
        // Where it touched the floor inside the step, not where the step
        // ended: the same spot at any tick rate.
        if from.y > 0.0
            && let Some(touch) = super::flight::floor_in(from.y, rise, g)
        {
            body.pos.x = from.x + self.vel.x * touch.min(dt);
        }
        body.pos.y = 0.0;
        body.pos.x = body.pos.x.clamp(world.left, world.right);
        body.vel = DVec2::ZERO;
        if c.hushed() {
            return Next::Go(Doing::Rest(Rest::for_secs(2.0)));
        }
        c.antics.played(Antic::Tada);
        Next::Go(Doing::Antic(Acting::new(Antic::Tada)))
    }
}

impl Creature {
    /// Gets out of the way at `edge`: a burrow or a dive, then a peek. Not
    /// while carried, nor when already hidden; `reduced`: Reduce Motion
    /// (fades). Whether it went.
    pub fn hide(&mut self, edge: HideEdge, reduced: bool) -> bool {
        if self.is_carried() || self.is_hidden() {
            return false;
        }
        self.caught = None;
        self.hoop.forget();
        self.body.vel = DVec2::ZERO;
        let first_look = self.dice.within(LOOKS);
        // On its way back, it turns round where it is.
        let from = self.body.pos;
        self.go(Doing::Hide(Hidden::new(edge, from, reduced, first_look)));
        true
    }

    /// The edge to hide at from where it is: a closed side within a meter,
    /// else the bottom.
    pub fn nearest_edge(&self, world: &World) -> HideEdge {
        let near = self.body.ppm();
        let x = self.body.pos.x;
        if !world.open.right && world.right - x <= near && world.right - x <= x - world.left {
            HideEdge::Right
        } else if !world.open.left && x - world.left <= near {
            HideEdge::Left
        } else {
            HideEdge::Bottom
        }
    }

    /// Comes back from hiding (a jump, or a fade with Reduce Motion);
    /// nothing when it does not hide.
    pub fn come_back(&mut self) {
        let Doing::Hide(mut hidden) = self.doing else {
            return;
        };
        if hidden.phase == HidePhase::Returning {
            return;
        }
        let at = self.body.pos;
        hidden.enter(HidePhase::Returning, at);
        hidden.launched = false;
        hidden.out = at.y > 0.0;
        self.doing = Doing::Hide(hidden);
    }

    /// Hidden or on its way: it went and has not started back.
    pub fn is_hidden(&self) -> bool {
        matches!(self.doing, Doing::Hide(h) if h.phase != HidePhase::Returning)
    }

    /// The edge it hides at and where it is in it, coming back included.
    pub fn hiding(&self) -> Option<(HideEdge, HidePhase)> {
        match self.doing {
            Doing::Hide(h) => Some((h.edge, h.phase)),
            _ => None,
        }
    }

    /// How opaque its windows are now, 0 .. 1 (fades with Reduce Motion).
    pub fn opacity(&self) -> f64 {
        match self.doing {
            Doing::Hide(h) => h.opacity(),
            Doing::Backstage(b) => b.opacity(),
            Doing::Entrance(e) => e.opacity(),
            _ => 1.0,
        }
    }

    /// A point on screen that is on its display (y above the floor): its
    /// middle, or, while it hides, a point just inside the edge, so its
    /// display stays the one it hides on; backstage, its home's (the
    /// welcome's display), coming in, its spot's.
    pub fn home_point(&self) -> DVec2 {
        let fp = &self.body.footprint;
        let middle = DVec2::new(
            self.body.pos.x + fp.body.center_x(),
            self.body.pos.y + fp.body.y + fp.body.height / 2.0,
        );
        let h = match self.doing {
            Doing::Hide(h) => h,
            Doing::Backstage(b) => return DVec2::new(b.home + fp.body.center_x(), 1.0),
            Doing::Entrance(e) => return DVec2::new(e.spot + fp.body.center_x(), 1.0),
            _ => return middle,
        };
        let Some(world) = self.room else {
            return middle;
        };
        match h.edge {
            HideEdge::Bottom | HideEdge::Top => DVec2::new(middle.x, 1.0),
            HideEdge::Left => DVec2::new(world.left + fp.wall_left.x + 1.0, h.height + 1.0),
            HideEdge::Right => DVec2::new(world.right + fp.wall_right.x - 1.0, h.height + 1.0),
        }
    }
}
