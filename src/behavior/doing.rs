//! What the creature does, one thing at a time, and the plain ones: resting,
//! strolling, dozing. Each variant carries its own state; its `step` says
//! whether it goes on or what comes next.

use super::antics::Acting;
use super::backstage::Backstage;
use super::carry::Carried;
use super::entrance::Entrance;
use super::flight::Airborne;
use super::foam::Hiccup;
use super::hang::Hang;
use super::hide::Hidden;
use super::hoop::Leap;
use super::own_play::OwnPlay;
use super::pointer_play::Hunt;
use super::roll::{self, Roll};
use super::toys::{Chase, Meal, Play};
use super::{Attention, Creature, World};
use crate::creature::kind::ToyPlay;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Doing {
    /// `Idle`.
    Rest(Rest),
    /// `Walking`.
    Stroll(Stroll),
    /// `Sleeping`.
    Doze(Doze),
    /// `Held`.
    Carried(Carried),
    /// `Falling`.
    Airborne(Airborne),
    /// `Clinging`.
    Hang(Hang),
    /// `Eating` (`Walking` on the way to the dish).
    Eat(Meal),
    /// `Chasing`.
    Chase(Chase),
    /// `Playing`.
    Play(Play),
    /// A kind's own play with a toy: `Chasing` (`Walking` to a dish) on
    /// the way, `Playing` (`Eating`) in its beats.
    Own(OwnPlay),
    /// `Hiccuping`.
    Hiccup(Hiccup),
    /// `Rolling`.
    Roll(Roll),
    /// `ChasingHoop`.
    Leap(Leap),
    /// `Hunting`.
    Hunt(Hunt),
    /// `Idle`, with its antic.
    Antic(Acting),
    /// `Hiding`.
    Hide(Hidden),
    /// Out of sight while the welcome runs, or peeking: `Hiding`.
    Backstage(Backstage),
    /// On its way in after the welcome: what its way shows (`Idle`,
    /// `Rolling`, `Walking`, `Hunting`, `Falling`), then `Idle` with its
    /// flourish.
    Entrance(Entrance),
}

/// What a step decided.
pub(crate) enum Next {
    Stay,
    Go(Doing),
}

impl Doing {
    /// It stands on the floor doing it (not carried, flying or hanging).
    pub fn is_grounded(&self) -> bool {
        !matches!(
            self,
            Doing::Carried(_)
                | Doing::Airborne(_)
                | Doing::Hang(_)
                | Doing::Hide(_)
                | Doing::Backstage(_)
                | Doing::Entrance(_)
        )
    }

    /// It chose to do it, and stops for the detail view.
    pub fn is_chosen(&self) -> bool {
        self.is_grounded() && !matches!(self, Doing::Rest(_))
    }
}

/// Standing still a while.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rest {
    /// Seconds before it picks what to do next.
    pub(super) left: f64,
}

impl Rest {
    pub fn for_secs(left: f64) -> Rest {
        Rest { left }
    }

    pub fn step(&mut self, c: &mut Creature, dt: f64, world: &World, attention: Attention) -> Next {
        if attention.panel_open {
            // The detail view hangs over its head, fitted to the display:
            // it turns toward the display's middle, where the view leans.
            let middle = (c.display_left(world) + c.display_right(world)) / 2.0;
            c.body.face_toward(middle - c.body.middle());
            return Next::Stay;
        }
        self.left -= dt;
        if self.left > 0.0 {
            return Next::Stay;
        }
        Next::Go(c.choose_next(world))
    }
}

/// Waddling to a spot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stroll {
    /// Where its origin goes, screen x.
    pub(super) target: f64,
    /// Seconds since it set off.
    pub(super) since: f64,
}

impl Stroll {
    /// A stroll to `target`, setting off now.
    pub(super) fn to(target: f64) -> Self {
        Self { target, since: 0.0 }
    }

    /// A stroll to `target` already under way (out of a roll).
    pub(super) fn under_way(target: f64) -> Self {
        Self {
            target,
            since: f64::INFINITY,
        }
    }

    pub fn step(&mut self, c: &mut Creature, dt: f64, world: &World) -> Next {
        if c.fondness.glowing() {
            // Petted: it stops to enjoy it.
            return Next::Go(c.usual_rest());
        }
        self.target = self.target.clamp(world.left, world.right);
        // A heavy kind gets going over `stroll_start` (eased in): its pace
        // at the middle of the step, so the way made is the same at any
        // tick rate.
        let start = c.temperament.stroll_start;
        let middle = self.since + dt / 2.0;
        self.since += dt;
        let going = if start > 0.0 {
            let k = (middle / start).min(1.0);
            k * k * (3.0 - 2.0 * k)
        } else {
            1.0
        };
        let speed = c.temperament.stroll_speed * c.body.ppm() * going.max(0.15);
        if c.body.walk_toward(self.target, speed, dt) {
            return Next::Go(c.usual_rest());
        }
        Next::Stay
    }
}

/// A nap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Doze {
    /// Seconds before it wakes on its own.
    pub(super) left: f64,
}

impl Doze {
    pub fn step(&mut self, c: &mut Creature, dt: f64) -> Next {
        self.left -= dt;
        if self.left > 0.0 {
            return Next::Stay;
        }
        Next::Go(c.usual_rest())
    }
}

/// The choices when a rest ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    Stroll,
    Rest,
    Doze,
    Dish,
    Marble,
    Hiccup,
    Antic,
}

/// While it dances, how much more it keeps to its rest (the dance) than
/// the temperament says, and how much of its strolls and toys it keeps:
/// now and then a short walk or a toy, back to the dance after it. No nap,
/// and no antic, which the dance would hide.
const DANCE_PICKS: DancePicks = DancePicks {
    rest: 1.0,
    stroll: 0.35,
    toys: 0.5,
};

/// The weights `choose_next` gives while it dances.
struct DancePicks {
    /// The rest's weight, in place of the temperament's.
    rest: f64,
    /// The share of the temperament's stroll weight it keeps.
    stroll: f64,
    /// The share of each toy's weight it keeps.
    toys: f64,
}

impl Creature {
    /// What it does when a rest is over, by the temperament's weights,
    /// among what it may do now: no toys during a call or a Focus, nothing
    /// but resting by its suds (it watches them), no new toy while one is
    /// out. While it dances (`dances`), mostly its rest again, which is the
    /// dance, never a nap.
    pub(super) fn choose_next(&mut self, world: &World) -> Doing {
        let mut weights = self.temperament.next;
        let dances = self.dances();
        if dances {
            let keep = DANCE_PICKS;
            weights.rest = keep.rest;
            weights.stroll *= keep.stroll;
            weights.doze = 0.0;
            weights.dish *= keep.toys;
            weights.marble *= keep.toys;
            weights.hiccup *= keep.toys;
        }
        let by_suds = self.foam_waiting();
        let toys_ok = !self.hushed() && !by_suds && self.toy.is_none();
        let only = |ok: bool, weight: f64| if ok { weight } else { 0.0 };
        let options = [
            (Pick::Stroll, only(!by_suds, weights.stroll)),
            (Pick::Rest, weights.rest),
            (Pick::Doze, only(!by_suds, weights.doze)),
            (
                Pick::Dish,
                only(toys_ok && self.has_toy(ToyPlay::Dish), weights.dish),
            ),
            (
                Pick::Marble,
                only(toys_ok && self.has_toy(ToyPlay::Marble), weights.marble),
            ),
            (
                Pick::Hiccup,
                only(
                    toys_ok && self.foam.is_none() && self.has_toy(ToyPlay::Hiccup),
                    weights.hiccup,
                ),
            ),
            (
                Pick::Antic,
                only(
                    !dances && !by_suds && self.toy.is_none() && self.antic_ready(),
                    self.lively.weight(),
                ),
            ),
        ];
        let pick = self.dice.pick(&options).copied().unwrap_or(Pick::Rest);
        let chosen = match pick {
            Pick::Stroll => Some(self.start_stroll(world)),
            Pick::Rest => None,
            Pick::Doze => Some(Doing::Doze(Doze {
                left: self.dice.within(self.temperament.doze),
            })),
            Pick::Dish => self.offer_dish(world),
            Pick::Marble => self
                .any_ball()
                .and_then(|look| self.offer_marble(world, look)),
            Pick::Hiccup => self.offer_hiccup(),
            Pick::Antic => self.offer_antic(),
        };
        chosen.unwrap_or_else(|| self.usual_rest())
    }

    /// A stroll of a leg's length, toward the side with room for it; now
    /// and then it sets off rolling (`roll`).
    pub(super) fn start_stroll(&mut self, world: &World) -> Doing {
        let ppm = self.body.ppm();
        let leg = self.dice.within(self.temperament.stroll_leg) * ppm;
        let x = self.body.pos.x;
        let room = |sign: f64| {
            if sign > 0.0 {
                world.right - x
            } else {
                x - world.left
            }
        };
        let mut sign = if self.dice.odds(0.5) { 1.0 } else { -1.0 };
        if room(sign) < leg && room(-sign) > room(sign) {
            sign = -sign;
        }
        let target = (x + sign * leg).clamp(world.left, world.right);
        if let Some(roll) = roll::Roll::maybe(self, sign, world, leg) {
            return Doing::Roll(roll);
        }
        Doing::Stroll(Stroll::to(target))
    }
}
