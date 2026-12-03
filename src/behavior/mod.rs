//! The creature's behaviour: where it is, what it does next, how it answers
//! a touch, a toy or a reaction. Pure logic over `creature`'s contracts;
//! `Creature::scene` hands the motion engine its state every tick.
//!
//! A [`Creature`] has a body (its window's origin, speed, facing), does one
//! thing at a time (`doing::Doing`, each variant with its own state and
//! step) and has senses shared by all of them: the pointer, the petting,
//! its toys and the reaction queue. [`Creature::tick`] runs the shared
//! parts, then the current step. Tuning is per kind of creature
//! ([`Temperament`]), in meters and seconds.
//!
//! Coordinates: the body's position is its window's origin (bottom-left
//! corner, the pad excluded), x in global screen points, y above the floor.

mod antics;
mod backstage;
mod carry;
mod dice;
mod doing;
mod drowse;
mod entrance;
mod flight;
mod foam;
mod fondness;
mod hang;
mod hide;
mod hoop;
mod overhead;
mod own_play;
mod pointer_play;
mod roll;
mod scene_out;
mod toys;
mod world;

#[cfg(test)]
mod tests;

use glam::DVec2;

use crate::creature::Reaction;
use crate::creature::footprint::Footprint;
use crate::creature::kind::Plaything;
use crate::creature::physics;
use crate::creature::play::Plays;
use crate::creature::reaction::{ReactionQueue, Sort};
use crate::creature::scene::SceneActivity;

pub use crate::creature::temperament::{HangExit, Picks, Rates, Slide, Temperament};
pub use antics::{Antics, Liveliness, Moment};
pub use backstage::{
    PEEK_DUCK, PEEK_HOLD, PEEK_RISE, PEEK_SECONDS, peek_at, peek_box, peek_reach, top_pivot,
};
pub use carry::{PUSH_FOR, PUSH_PAST};
pub use dice::Dice;
pub use entrance::{Arrival, arrival_of};
pub use hide::{
    BOTTOM_DEEP, BOTTOM_SHALLOW, FADE, LEAVE_BOTTOM, LEAVE_SIDE, LOOK_OUT, SIDE_DEEP, SIDE_SHALLOW,
    peek_origin,
};
pub use hoop::{HOOP_CROUCH, HOOP_RATE};
pub use overhead::Overhead;
pub use pointer_play::PointerPlay;
pub use toys::{TOY_PAD, TOY_WINDOW, ToyView};
pub use world::{Attention, Openings, World};

use doing::{Doing, Next, Rest};
use fondness::Fondness;
use pointer_play::PointerSense;

/// Seconds of a rest while it dances (its dance between two choices).
const DANCE_REST: (f64, f64) = (6.0, 14.0);

/// The way it faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    /// 1 for right, -1 for left.
    pub fn sign(self) -> f64 {
        match self {
            Side::Left => -1.0,
            Side::Right => 1.0,
        }
    }

    /// The side `dx` points to (right when it is 0).
    pub(crate) fn of(dx: f64) -> Side {
        if dx < 0.0 { Side::Left } else { Side::Right }
    }
}

/// Where the creature is and how it moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Body {
    /// Its window's origin, points: x on screen, y above the floor.
    pub pos: DVec2,
    /// Points per second.
    pub vel: DVec2,
    pub footprint: Footprint,
    /// Facing left or right.
    pub side: Side,
    /// -1 .. 1, easing toward `side`.
    pub turn: f64,
}

impl Body {
    /// Points per meter, the size included.
    pub fn ppm(&self) -> f64 {
        self.footprint.points_per_meter
    }

    /// Screen x of the middle of its body.
    pub fn middle(&self) -> f64 {
        self.pos.x + self.footprint.body.center_x()
    }

    /// The window's x that puts its middle at `middle`.
    pub fn origin_for(&self, middle: f64) -> f64 {
        middle - self.footprint.body.center_x()
    }

    /// A footprint anchor (given facing right) as a point on screen, y above the floor.
    pub fn anchor(&self, point: DVec2) -> DVec2 {
        self.pos + self.footprint.facing(point, self.side == Side::Right)
    }

    /// Its hand, which pounces and catches.
    pub fn hand(&self) -> DVec2 {
        self.anchor(self.footprint.strike)
    }

    /// The point between its feet.
    pub fn origin(&self) -> DVec2 {
        self.anchor(self.footprint.origin)
    }

    /// Faces the way of `dx` (nothing when it is about 0).
    pub fn face_toward(&mut self, dx: f64) {
        if dx.abs() > 1e-6 {
            self.side = Side::of(dx);
        }
    }

    /// Walks its origin toward `x` at `speed` points per second for `dt`
    /// seconds, facing the way; whether it got there.
    pub fn walk_toward(&mut self, x: f64, speed: f64, dt: f64) -> bool {
        let dx = x - self.pos.x;
        let step = speed * dt;
        if dx.abs() <= step {
            self.pos.x = x;
            return true;
        }
        self.face_toward(dx);
        self.pos.x += step.copysign(dx);
        false
    }

    /// Gravity's pull, points per second squared.
    pub fn gravity(&self) -> f64 {
        physics::GRAVITY * self.ppm()
    }

    pub fn grounded(&self) -> bool {
        self.pos.y <= 0.0
    }
}

/// The creature: its body, what it does, its senses and its toys.
pub struct Creature {
    body: Body,
    doing: Doing,
    /// Seconds in the current `doing`.
    doing_for: f64,
    temperament: &'static Temperament,
    dice: Dice,
    fondness: Fondness,
    pointer: PointerSense,
    play: PointerPlay,
    reactions: ReactionQueue,
    away: drowse::Away,
    toy: Option<toys::ToyOut>,
    foam: Option<foam::Foam>,
    hoop: hoop::Hoop,
    /// Seconds of its life.
    clock: f64,
    ticks: u64,
    /// The activity the scene showed last tick, and for how long.
    scene_seen: (SceneActivity, f64),
    /// Its position at the end of the last tick, and the velocity measured
    /// over it.
    last_pos: DVec2,
    measured: DVec2,
    /// The room it had on the last tick (`carry_to` keeps inside it).
    room: Option<World>,
    /// Holding the caught pointer, this many seconds more.
    caught: Option<f64>,
    /// Seconds before it may hunt again.
    hunt_wait: f64,
    /// Its antics: how lively, and when each last played.
    lively: Liveliness,
    antics: Antics,
    /// A meeting starts soon (it may look at the time).
    meeting_soon: bool,
    /// It hides at a closed edge it is dropped at.
    edge_hiding: bool,
    /// Reduce Motion is on: it fades where it would move far.
    reduced_motion: bool,
    /// Its kind's toys: the ones it plays with, by itself too.
    toys: &'static [Plaything],
    /// Its kind's own play with them, where it has one.
    own_play: &'static Plays,
    /// Its entrance after the welcome ended on this tick.
    just_arrived: bool,
}

impl Creature {
    pub fn new(
        x: f64,
        footprint: Footprint,
        temperament: &'static Temperament,
        seed: u64,
    ) -> Creature {
        let mut dice = Dice::new(seed);
        let rest = dice.within(temperament.rest);
        let pos = DVec2::new(x, 0.0);
        Creature {
            body: Body {
                pos,
                vel: DVec2::ZERO,
                footprint,
                side: Side::Right,
                turn: 1.0,
            },
            doing: Doing::Rest(Rest::for_secs(rest)),
            doing_for: 0.0,
            temperament,
            dice,
            fondness: Fondness::default(),
            pointer: PointerSense::default(),
            play: PointerPlay::default(),
            reactions: ReactionQueue::default(),
            away: drowse::Away::default(),
            toy: None,
            foam: None,
            hoop: hoop::Hoop::default(),
            clock: 0.0,
            ticks: 0,
            scene_seen: (SceneActivity::Idle, 0.0),
            last_pos: pos,
            measured: DVec2::ZERO,
            room: None,
            caught: None,
            hunt_wait: 0.0,
            lively: Liveliness::default(),
            antics: Antics::default(),
            meeting_soon: false,
            edge_hiding: true,
            reduced_motion: false,
            toys: crate::creature::kind::JELLY.toys,
            own_play: &crate::creature::play::NONE,
            just_arrived: false,
        }
    }

    pub fn footprint(&self) -> &Footprint {
        &self.body.footprint
    }

    /// New size; keeps its middle where it was.
    /// From now on it moves and plays as `temperament` says (another kind).
    pub fn set_temperament(&mut self, temperament: &'static Temperament) {
        self.temperament = temperament;
    }

    /// From now on it plays with `toys` (another kind's), and only them. A
    /// toy left out that the new kind cannot show goes with the old one
    /// (its renderer has no prop for it).
    pub fn set_toys(&mut self, toys: &'static [Plaything]) {
        self.drop_toys_unlike(toys);
        self.toys = toys;
    }

    pub fn resize(&mut self, footprint: Footprint) {
        let middle = self.body.middle();
        self.body.footprint = footprint;
        let x = self.body.origin_for(middle);
        self.last_pos.x += x - self.body.pos.x;
        self.body.pos.x = x;
    }

    pub fn position(&self) -> DVec2 {
        self.body.pos
    }

    /// The eased -1 .. 1.
    pub fn facing(&self) -> f64 {
        self.body.turn
    }

    /// Turns it at once (the reel's staged shots).
    pub fn face(&mut self, side: Side) {
        self.body.side = side;
        self.body.turn = side.sign();
    }

    pub fn is_carried(&self) -> bool {
        matches!(self.doing, Doing::Carried(_))
    }

    /// It stands on the floor, its feet on it: not carried, falling,
    /// thrown, hanging, leaping through the hoop nor up off the floor
    /// (where a burrow into the floor may start).
    pub fn is_on_floor(&self) -> bool {
        self.doing.is_grounded() && !matches!(self.doing, Doing::Leap(_)) && self.body.pos.y <= 1.0
    }

    /// Glowing from petting (the live check's petting probe).
    pub fn is_glowing(&self) -> bool {
        self.fondness.glowing()
    }

    /// The pointer relative to the floor, `None` when unknown.
    pub fn see_pointer(&mut self, at: Option<DVec2>) {
        self.pointer.see(at, self.clock);
    }

    /// The floor moved up by `rise` (another display): y re-expressed so it stays put on screen.
    pub fn shift_ground(&mut self, rise: f64) {
        self.body.pos.y -= rise;
        self.last_pos.y -= rise;
    }

    /// What it stands on moved along by `dx` (the welcome's window it
    /// stands on, moved): x re-expressed so it moves with it.
    pub fn shift_along(&mut self, dx: f64) {
        self.body.pos.x += dx;
        self.last_pos.x += dx;
    }

    /// Reduce Motion is on: it fades where it would move far (hiding).
    pub fn set_reduced_motion(&mut self, on: bool) {
        self.reduced_motion = on;
    }

    /// Offers a reaction; the scene shows it once it plays. Backstage, out
    /// of sight, it hears no pulse, but a mode (a call, a Focus, music)
    /// still sets in: it is sent once, when it changes.
    pub fn react(&mut self, reaction: Reaction) {
        if self.is_backstage() && reaction.sort() != Sort::Mode {
            return;
        }
        self.reactions.push(reaction);
    }

    /// Something is being brought to it (a drag over its body): it gets
    /// ready to catch until it is dropped; or no longer (`on` false: the
    /// drag went away).
    pub fn expect(&mut self, on: bool) {
        if on {
            self.react(Reaction::Expecting);
        } else {
            self.reactions.end(Reaction::Expecting);
        }
    }

    pub fn set_pointer_play(&mut self, play: PointerPlay) {
        self.play = play;
        if play != PointerPlay::Catch {
            self.caught = None;
        }
        if play == PointerPlay::Off && matches!(self.doing, Doing::Hunt(_) | Doing::Leap(_)) {
            self.rest_a_while();
        }
    }

    /// Where the system pointer must be held while caught (screen points, y above the floor).
    pub fn captured_pointer(&self) -> Option<DVec2> {
        self.caught.map(|_| self.body.hand())
    }

    /// One tick of `dt` seconds (at most a tenth of a second: the core runs
    /// longer gaps as several ticks) in `world`.
    pub fn tick(&mut self, dt: f64, world: &World, attention: Attention) {
        let dt = dt.clamp(0.0, 0.25);
        self.room = Some(*world);
        self.just_arrived = false;
        self.clock += dt;
        self.ticks += 1;
        self.doing_for += dt;
        self.reactions.update(dt);
        self.antics.update(dt);
        self.follow_reaction();
        self.wake_for_the_dance();
        self.fondness.update(dt, self.temperament);
        let ppm = self.body.ppm();
        self.pointer.sense(self.clock, self.temperament, ppm);
        self.tend_toys(dt, world);
        self.age_foam(dt);
        self.hold_caught(dt);
        self.hunt_wait = (self.hunt_wait - dt).max(0.0);
        self.watch_hoop(dt);
        if dt > 0.0 {
            self.keep_on_floor(world);
            self.interrupt(dt, attention);
            self.step(dt, world, attention);
            self.drowse(dt, attention);
        }
        self.ease_turn(dt);
        if dt > 0.0 {
            self.measured = (self.body.pos - self.last_pos) / dt;
        }
        self.last_pos = self.body.pos;
        let activity = self.activity();
        if activity == self.scene_seen.0 {
            self.scene_seen.1 += dt;
        } else {
            self.scene_seen = (activity, 0.0);
        }
    }

    fn step(&mut self, dt: f64, world: &World, attention: Attention) {
        let mut doing = self.doing;
        let next = match &mut doing {
            Doing::Rest(s) => s.step(self, dt, world, attention),
            Doing::Stroll(s) => s.step(self, dt, world),
            Doing::Doze(s) => s.step(self, dt),
            Doing::Carried(s) => s.step(self, dt),
            Doing::Airborne(s) => s.step(self, dt, world),
            Doing::Hang(s) => s.step(self, dt),
            Doing::Eat(s) => s.step(self, dt, world),
            Doing::Chase(s) => s.step(self, dt, world),
            Doing::Play(s) => s.step(self, dt, world),
            Doing::Own(s) => s.step(self, dt, world),
            Doing::Hiccup(s) => s.step(self, dt, world),
            Doing::Roll(s) => s.step(self, dt, world),
            Doing::Leap(s) => s.step(self, dt, world),
            Doing::Hunt(s) => s.step(self, dt, world),
            Doing::Antic(s) => s.step(self, dt),
            Doing::Hide(s) => s.step(self, dt, world),
            Doing::Backstage(s) => s.step(self, dt, world),
            Doing::Entrance(s) => s.step(self, dt),
        };
        match next {
            Next::Stay => self.doing = doing,
            Next::Go(next) => self.go(next),
        }
    }

    /// Starts doing `doing`.
    fn go(&mut self, doing: Doing) {
        self.doing = doing;
        self.doing_for = 0.0;
    }

    /// A rest of the usual length.
    fn rest_a_while(&mut self) {
        let rest = self.usual_rest();
        self.go(rest);
    }

    /// The step's state, a rest of the usual length: the temperament's,
    /// or a dance's while it dances (`DANCE_REST`).
    fn usual_rest(&mut self) -> Doing {
        let range = if self.dances() {
            DANCE_REST
        } else {
            self.temperament.rest
        };
        Doing::Rest(Rest::for_secs(self.dice.within(range)))
    }

    /// Music plays and nothing hushes it: its rest is the dance (the
    /// motion engine's `Rest::Dance`), it keeps to it and never naps.
    fn dances(&self) -> bool {
        self.reactions.modes().music_bpm.is_some() && !self.hushed()
    }

    /// Dozing while it dances (a nap begun before the music, or the music
    /// back after a pause): it wakes with a stretch and dances. Said on
    /// every tick, not only as the music starts, so a dance said while it
    /// could not hear it is not lost. Asleep because the user is away, it
    /// sleeps on: no one watches, and it wakes when they are back.
    fn wake_for_the_dance(&mut self) {
        if !self.dances() || self.away.asleep || !matches!(self.doing, Doing::Doze(_)) {
            return;
        }
        self.reactions.push(Reaction::Wake);
        self.rest_a_while();
    }

    /// Doing what it likes: resting, strolling, rolling, dozing or playing
    /// an antic, on the floor.
    fn is_free(&self) -> bool {
        matches!(
            self.doing,
            Doing::Rest(_) | Doing::Stroll(_) | Doing::Roll(_) | Doing::Doze(_) | Doing::Antic(_)
        ) && self.body.grounded()
    }

    /// A call or a Focus is on: no toys, no play, no antics; a hide waits.
    pub fn is_hushed(&self) -> bool {
        self.hushed()
    }

    /// A call or a Focus is on: no toys, no play.
    fn hushed(&self) -> bool {
        let modes = self.reactions.modes();
        modes.focus || modes.in_call
    }

    /// The display's edges, screen x.
    fn display_left(&self, world: &World) -> f64 {
        world.left + self.body.footprint.wall_left.x
    }

    fn display_right(&self, world: &World) -> f64 {
        world.right + self.body.footprint.wall_right.x
    }

    /// What it does on the floor stays on the floor, and inside the closed walls.
    fn keep_on_floor(&mut self, world: &World) {
        if !self.doing.is_grounded() {
            return;
        }
        let body = &mut self.body;
        if !world.open.left {
            body.pos.x = body.pos.x.max(world.left);
        }
        if !world.open.right {
            body.pos.x = body.pos.x.min(world.right);
        }
        if body.pos.y < 0.0 {
            body.pos.y = 0.0;
        } else if body.pos.y > 0.5 {
            // The floor went from under it (another display, a lower one).
            body.vel = DVec2::ZERO;
            self.caught = None;
            self.go(Doing::Airborne(flight::Airborne::drop()));
        }
    }

    /// Ends what it chose to do when something else asks for it: the
    /// detail view opening, a hunt or a hoop leap starting.
    fn interrupt(&mut self, dt: f64, attention: Attention) {
        if attention.panel_open {
            if self.doing.is_chosen() {
                self.caught = None;
                self.rest_a_while();
            }
            return;
        }
        if !matches!(self.doing, Doing::Rest(_) | Doing::Stroll(_)) {
            return;
        }
        if self.may_hunt() {
            self.go(Doing::Hunt(pointer_play::Hunt::default()));
        } else if self.may_leap(dt) {
            self.go(Doing::Leap(hoop::Leap::default()));
        }
    }

    /// Something is brought to it or it catches it right now: it neither
    /// strolls off nor hunts the pointer that brings it.
    pub(super) fn is_catching(&self) -> bool {
        matches!(
            self.reactions.current(),
            Some((
                Reaction::Expecting | Reaction::Catch | Reaction::CatchMany,
                _
            ))
        )
    }

    /// What a playing reaction does to it: a Wake (or anything louder than
    /// a yawn) wakes a nap, a pointer near ends a droop.
    fn follow_reaction(&mut self) {
        let Some((reaction, age)) = self.reactions.current() else {
            return;
        };
        let rouses = reaction == Reaction::Wake
            || reaction.sort() != Sort::Mode && reaction.priority() > Reaction::Sleepy.priority();
        if age <= 0.0 && rouses && matches!(self.doing, Doing::Doze(_)) && !self.away.asleep {
            let rest = self.dice.between(2.0, 4.0);
            self.go(Doing::Rest(Rest::for_secs(rest)));
            return;
        }
        // It stands still for what is brought to it, to catch it, and as
        // it is taken back.
        let handing = self.is_catching() || reaction == Reaction::Gave;
        if handing && matches!(self.doing, Doing::Stroll(_) | Doing::Roll(_)) {
            self.rest_a_while();
            return;
        }
        if reaction == Reaction::Failed && age >= 1.0 {
            let reach = self.temperament.cheer_reach * self.body.ppm();
            let origin = self.body.origin();
            if self
                .pointer
                .at()
                .is_some_and(|p| p.distance(origin) <= reach)
            {
                self.reactions.release_hold();
            }
        }
    }

    /// The caught pointer is let go once held long enough.
    fn hold_caught(&mut self, dt: f64) {
        if let Some(left) = &mut self.caught {
            *left -= dt;
            if *left <= 0.0 {
                self.caught = None;
            }
        }
    }

    fn ease_turn(&mut self, dt: f64) {
        let target = self.body.side.sign();
        let rate = 2.0 / self.temperament.turn.max(1e-3);
        let gap = target - self.body.turn;
        self.body.turn += gap.clamp(-rate * dt, rate * dt);
    }
}
