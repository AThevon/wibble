//! In the air: dropped, thrown, pouncing or leaping through the hoop. It
//! falls under gravity, bounces off closed walls (or hangs on them when it
//! hits them hard and high enough), goes through open sides, and lands.

use glam::DVec2;

use super::doing::{Doing, Next, Rest};
use super::hang::{Edge, Hang};
use super::pointer_play::Hunt;
use super::{Creature, PointerPlay, World};
use crate::creature::physics::{HOOP_HANG_GRAVITY, HOOP_HANG_SPEED};

/// Why it is in the air.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Launch {
    /// Let go, thrown, or off an edge.
    Drop,
    /// At the pointer, from a hunt.
    Pounce,
    /// So the hole in its body passes round the pointer.
    Leap,
}

/// The most contacts (a wall, the ceiling, a leap's float) one step takes:
/// more than that in a tenth of a second is a room too small to fly in, and
/// the rest of the step is let go. The tries of a pounce are not contacts:
/// a step of a tenth of a second has twelve of them and loses no time.
const MOST_CONTACTS: usize = 16;

/// How often, at least, a pounce tries its hand against the pointer, seconds.
const CATCH_EVERY: f64 = 1.0 / 120.0;

/// What ends a piece of a step in the air.
#[derive(Clone, Copy)]
enum Ends {
    /// Nothing: the step is over (or the next try of a pounce is due).
    Step,
    /// A leap slows into its float at the top, or sinks out of it.
    Floats,
    Sinks,
    Left,
    Right,
    Top,
    Floor,
}

/// Seconds until a body `past` points beyond a closed wall, going at `toward`
/// points per second into it, touches it: now when it is past it, none when
/// it goes away from it.
fn wall_in(past: f64, toward: f64) -> Option<f64> {
    if past > 0.0 {
        Some(0.0)
    } else if toward > 0.0 {
        Some(-past / toward)
    } else {
        None
    }
}

/// Seconds until a body at height `y` going up at `vy` under the pull `g`
/// is back on the floor: now when it is under it and cannot rise above.
pub(super) fn floor_in(y: f64, vy: f64, g: f64) -> Option<f64> {
    if g <= 0.0 {
        return match (y <= 0.0, vy < 0.0) {
            (true, _) if vy <= 0.0 => Some(0.0),
            (false, true) => Some(-y / vy),
            _ => None,
        };
    }
    let under = vy * vy + 2.0 * g * y;
    if under < 0.0 {
        return Some(0.0);
    }
    Some(((vy + under.sqrt()) / g).max(0.0))
}

/// Seconds until it reaches a closed ceiling at `top`, if its climb gets
/// there: now when it is above it.
fn ceiling_in(y: f64, vy: f64, g: f64, top: f64) -> Option<f64> {
    if y > top {
        return Some(0.0);
    }
    if vy <= 0.0 {
        return None;
    }
    if g <= 0.0 {
        return Some((top - y) / vy);
    }
    let under = vy * vy - 2.0 * g * (top - y);
    (under >= 0.0).then(|| ((vy - under.sqrt()) / g).max(0.0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Airborne {
    pub(super) launch: Launch,
}

impl Airborne {
    pub fn drop() -> Airborne {
        Airborne {
            launch: Launch::Drop,
        }
    }

    pub fn launched(launch: Launch) -> Airborne {
        Airborne { launch }
    }

    /// `dt` seconds of flight. The arc is exact between two contacts, and a
    /// contact (a wall, the ceiling, the floor) is taken at the moment it
    /// happens inside the step, not at the step's end: the same throw
    /// bounces, hangs and lands at the same place and time whatever the
    /// tick rate.
    pub fn step(&mut self, c: &mut Creature, dt: f64, world: &World) -> Next {
        let t = c.temperament;
        let ppm = c.body.ppm();
        let full = c.body.gravity();
        let float = HOOP_HANG_SPEED * ppm;
        let hangs = |speed: f64, y: f64| speed >= t.hang_speed * ppm && y >= t.hang_height * ppm;
        let mut left = dt;
        let mut contacts = 0;
        while contacts < MOST_CONTACTS {
            let body = &mut c.body;
            // The cartoon hang at the top of a leap, the pointer in the
            // hole: a weaker pull while it is slow, from the moment it is.
            let floating =
                self.launch == Launch::Leap && body.vel.y <= float && body.vel.y > -float;
            let g = if floating {
                full * HOOP_HANG_GRAVITY
            } else {
                full
            };
            let mut piece = left;
            let mut ends = Ends::Step;
            let mut sooner = |at: Option<f64>, what: Ends| {
                if let Some(at) = at
                    && at < piece
                {
                    piece = at.max(0.0);
                    ends = what;
                }
            };
            if self.launch == Launch::Pounce {
                // Its hand is tried against the pointer at the same moments
                // at any rate.
                sooner(Some(CATCH_EVERY), Ends::Step);
            }
            if self.launch == Launch::Leap && g > 0.0 {
                if floating {
                    sooner(Some((body.vel.y + float) / g), Ends::Sinks);
                } else if body.vel.y > float {
                    sooner(Some((body.vel.y - float) / g), Ends::Floats);
                }
            }
            sooner(floor_in(body.pos.y, body.vel.y, g), Ends::Floor);
            if !world.open.top {
                sooner(ceiling_in(body.pos.y, body.vel.y, g, world.top), Ends::Top);
            }
            if !world.open.right {
                sooner(wall_in(body.pos.x - world.right, body.vel.x), Ends::Right);
            }
            if !world.open.left {
                sooner(wall_in(world.left - body.pos.x, -body.vel.x), Ends::Left);
            }
            // Constant pull over the piece: exact for the arc.
            body.pos += body.vel * piece + DVec2::new(0.0, -0.5 * g * piece * piece);
            body.vel.y -= g * piece;
            left -= piece;
            if !matches!(ends, Ends::Step) {
                contacts += 1;
            }
            match ends {
                Ends::Step => {}
                Ends::Floats => body.vel.y = float,
                Ends::Sinks => body.vel.y = -float,
                Ends::Left => {
                    body.pos.x = world.left;
                    if self.launch == Launch::Drop && hangs(-body.vel.x, body.pos.y) {
                        return Next::Go(Hang::on(c, Edge::Left));
                    }
                    body.vel.x = (-body.vel.x * t.rebound).max(0.0);
                }
                Ends::Right => {
                    body.pos.x = world.right;
                    if self.launch == Launch::Drop && hangs(body.vel.x, body.pos.y) {
                        return Next::Go(Hang::on(c, Edge::Right));
                    }
                    body.vel.x = (-body.vel.x * t.rebound).min(0.0);
                }
                Ends::Top => {
                    body.pos.y = world.top;
                    if self.launch == Launch::Drop && body.vel.y >= t.hang_speed * ppm {
                        return Next::Go(Hang::on(c, Edge::Top));
                    }
                    body.vel.y = body.vel.y.min(0.0);
                }
                Ends::Floor => {
                    if self.launch == Launch::Pounce {
                        c.try_catch();
                    }
                    c.body.pos.y = 0.0;
                    let impact = (-c.body.vel.y / ppm).max(0.0);
                    c.body.vel = DVec2::ZERO;
                    return Next::Go(self.landed(c, impact));
                }
            }
            if self.launch == Launch::Pounce {
                c.try_catch();
            }
            if left <= 0.0 {
                break;
            }
        }
        Next::Stay
    }

    /// What it does once on the floor, landed at `impact` m/s.
    fn landed(&self, c: &mut Creature, impact: f64) -> Doing {
        let t = c.temperament;
        match self.launch {
            // A hard landing gets the time to play out before it goes on.
            Launch::Drop if impact >= t.hard_landing => {
                Doing::Rest(Rest::for_secs(c.dice.within(t.hard_land_rest)))
            }
            Launch::Drop => Doing::Rest(Rest::for_secs(c.dice.within(t.land_rest))),
            Launch::Leap => {
                // One leap is the whole game.
                c.hoop.forget();
                Doing::Rest(Rest::for_secs(1.5))
            }
            Launch::Pounce => match c.caught {
                Some(left) => Doing::Rest(Rest::for_secs(left.max(c.dice.within(t.land_rest)))),
                // Missed: after it again if it still jiggles, no startle this time.
                None if c.pointer.jiggling() => Doing::Hunt(Hunt::resumed(t)),
                None => c.usual_rest(),
            },
        }
    }
}

impl Creature {
    /// In a pounce, with `Catch` on: the hand reaching the pointer holds it.
    fn try_catch(&mut self) {
        if self.play != PointerPlay::Catch || self.caught.is_some() {
            return;
        }
        let t = self.temperament;
        let reach = t.catch_reach * self.body.ppm();
        let hand = self.body.hand();
        if self.pointer.at().is_some_and(|p| p.distance(hand) <= reach) {
            self.caught = Some(t.hold_pointer);
            self.hunt_wait = t.hunt_rest;
        }
    }
}
