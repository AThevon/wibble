//! Hanging on a screen edge it was thrown at: it holds on a moment, then
//! drops, hops off or slides down (a wall), or drops (the top edge).

use glam::DVec2;

use super::doing::{Doing, Next, Rest};
use super::flight::Airborne;
use super::{Creature, Side};
use crate::creature::scene::ClingSide;

/// The edge it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edge {
    Left,
    Right,
    Top,
}

/// How it will let go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Exit {
    Fall,
    Hop,
    Slide,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hang {
    pub(super) edge: Edge,
    /// Seconds since it took hold.
    pub(super) since: f64,
    /// Seconds it holds still.
    pub(super) hold: f64,
    pub(super) exit: Exit,
    /// Sliding down, points per second; 0 while it holds still.
    pub(super) slide: f64,
}

impl Hang {
    /// It takes hold of `edge` where it is.
    pub fn on(c: &mut Creature, edge: Edge) -> Doing {
        let t = c.temperament;
        let hold = c.dice.within(t.hang);
        let exit = match edge {
            Edge::Top => Exit::Fall,
            Edge::Left | Edge::Right => {
                let throw = c.dice.unit();
                if throw < t.hang_exit.slide {
                    Exit::Slide
                } else if throw < t.hang_exit.slide + t.hang_exit.hop {
                    Exit::Hop
                } else {
                    Exit::Fall
                }
            }
        };
        match edge {
            Edge::Left => c.body.side = Side::Left,
            Edge::Right => c.body.side = Side::Right,
            Edge::Top => {}
        }
        c.body.vel = DVec2::ZERO;
        Doing::Hang(Hang {
            edge,
            since: 0.0,
            hold,
            exit,
            slide: 0.0,
        })
    }

    /// The edge as the scene names it.
    pub fn cling_side(&self) -> ClingSide {
        match self.edge {
            Edge::Left => ClingSide::Left,
            Edge::Right => ClingSide::Right,
            Edge::Top => ClingSide::Top,
        }
    }

    pub fn step(&mut self, c: &mut Creature, dt: f64) -> Next {
        let t = c.temperament;
        let ppm = c.body.ppm();
        self.since += dt;
        if self.slide > 0.0 {
            self.slide = (self.slide + t.slide.gain * ppm * dt).min(t.slide.top * ppm);
            c.body.pos.y -= self.slide * dt;
            if c.body.pos.y <= 0.0 {
                c.body.pos.y = 0.0;
                return Next::Go(Doing::Rest(Rest::for_secs(c.dice.within(t.land_rest))));
            }
            return Next::Stay;
        }
        if self.since < self.hold {
            return Next::Stay;
        }
        match self.exit {
            Exit::Slide => {
                self.slide = t.slide.start * ppm;
                Next::Stay
            }
            Exit::Fall => {
                c.body.vel = DVec2::ZERO;
                Next::Go(Doing::Airborne(Airborne::drop()))
            }
            Exit::Hop => {
                let away = match self.edge {
                    Edge::Left => 1.0,
                    _ => -1.0,
                };
                c.body.vel = DVec2::new(away * t.hop.0, t.hop.1) * ppm;
                c.body.side = Side::of(away);
                Next::Go(Doing::Airborne(Airborne::drop()))
            }
        }
    }
}
