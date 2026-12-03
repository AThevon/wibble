//! The behaviour's tests, by theme, on the public API and a few states set
//! by hand.

mod antics_and_hiding;
mod any_rate;
mod carry_and_flight;
mod dance;
mod foam;
mod fondness;
mod hang;
mod hooks;
mod own_play;
mod pointer_play;
mod rest_and_stroll;
mod scene;
mod toys;
mod welcome;

use glam::DVec2;

use super::doing::{Doing, Rest};
use super::{Attention, Creature, Temperament, World};
use crate::creature::footprint::Footprint;

/// Thirty ticks a second, as the app runs awake at rest (60 once it
/// moves: `any_rate` runs the same motion at each).
pub(super) const TICK: f64 = 1.0 / 30.0;

/// A display 1000 points wide and 800 high, for the jelly at size 1.
pub(super) fn room() -> World {
    World::for_area(0.0, 1000.0, 800.0, &Footprint::jelly(1.0))
}

/// The jelly at `x`, resting with time to spare before it moves on its own.
pub(super) fn jelly(x: f64) -> Creature {
    let mut c = Creature::new(x, Footprint::jelly(1.0), &Temperament::JELLY, 1);
    c.go(Doing::Rest(Rest::for_secs(1000.0)));
    c
}

/// `seconds` of ticks in `world`, with nothing asked of it.
pub(super) fn run(c: &mut Creature, world: &World, seconds: f64) {
    run_with(c, world, seconds, Attention::default(), |_| {});
}

/// `seconds` of ticks, calling `each` after every one.
pub(super) fn run_with(
    c: &mut Creature,
    world: &World,
    seconds: f64,
    attention: Attention,
    mut each: impl FnMut(&mut Creature),
) {
    for _ in 0..(seconds / TICK).round() as usize {
        c.tick(TICK, world, attention);
        each(c);
    }
}

/// Lifts it, carries it to `at` a step at a time over `ticks` ticks from
/// where it is, and lets it go: the throw is that carry's speed.
pub(super) fn throw(c: &mut Creature, world: &World, at: DVec2, ticks: usize) {
    c.lift();
    let from = c.position();
    for i in 1..=ticks {
        let along = from + (at - from) * (i as f64 / ticks as f64);
        c.carry_to(along.x, along.y);
        c.tick(TICK, world, Attention::default());
    }
    c.let_go();
}
