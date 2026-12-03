//! The jelly's toys (docs/creature.md, "Eat", "Play", "Mess").
//!
//! - **The dish.** "Serve a bubbleberry" sets the bubbleberry dish down a
//!   little way off; the jelly waddles over, turns its berry hand to it and
//!   eats the three berries (`eat_berry` three times), then the empty dish
//!   goes.
//! - **The marble.** "Roll a marble" rolls one in from the screen's edge.
//!   It rolls, bounces and slows on the floor line (the pointer can flick
//!   it); the jelly goes after it (walking, or rolling when it is far), plays
//!   with it (`play_marble`: batted, threaded through the hole, balanced on
//!   the loop), drops it off its loop, and goes after it again. After three
//!   rounds it lets it be; the marble lies still a moment and pops.
//! - **The suds.** The hiccup ends in a foam clump that lands beside the jelly
//!   as a pile, until it is scrubbed away or dries (`foam`).
//!
//! The behaviour owns where the toys are; the motion engine draws a toy in
//! the jelly's hands ([`SceneToy::held`]), each toy's own window the others.

use super::doing::{Doing, Next, Rest};
use super::own_play::OwnPlay;
use super::{Creature, Side, World};
use crate::creature::frame::{Toy, ToyPose};
use crate::creature::kind::ToyPlay;
use crate::creature::play::Cue;
use crate::creature::scene::{SceneToy, ToyKind, ToyLook};
use glam::{DVec2, Quat, Vec2, Vec3};

/// The dish is set down this far from the jelly's middle, meters.
const DISH_AWAY: f64 = 0.95;
/// Where the jelly stands to eat: the dish this far off its middle, on its berry
/// hand's side (`socket_hand_R`, 0.372 m out; the dish's rim clears the body).
pub const DISH_STAND: f64 = 0.48;
/// Drawn [`crate::creature::frame::DISH_SCALE`] bigger than docs/creature.md's 0.11 m.
const DISH_RADIUS: f64 = 0.143;
/// Points a second (at size 1) at which the jelly waddles to its dish.
pub(super) const DISH_WALK: f64 = 45.0;
/// One bite: `eat_berry` (2.8 s) and the pause after it (0.7 s); the meal
/// is three, ended just after the last clip.
const BITE_SECONDS: f64 = 3.5;
pub const MEAL_SECONDS: f64 = 3.0 * BITE_SECONDS - 0.5;
/// The berry leaves the dish this far into a bite (`toys` in the motion).
const BERRY_HOP: f64 = 0.40;
/// The empty dish stays this long, then shrinks away in [`GONE_SECONDS`].
const DISH_LINGER: f64 = 1.2;
pub const GONE_SECONDS: f64 = 0.3;

/// The marble (docs/creature.md: 0.08 m across, drawn
/// [`crate::creature::frame::MARBLE_SCALE`] bigger).
pub const MARBLE_RADIUS: f64 = 0.04 * crate::creature::frame::MARBLE_SCALE as f64;
/// Rolling, it slows this much (points per second², at size 1).
const MARBLE_FRICTION: f64 = 110.0;
/// What a bounce keeps of the speed: on the floor, and off a screen edge.
const MARBLE_BOUNCE: f64 = 0.45;
const MARBLE_WALL: f64 = 0.6;
/// Slower than this on the floor (points a second), it lies still.
const MARBLE_STILL: f64 = 6.0;
/// Rolled in, it comes to rest this far (meters) short of the jelly's middle.
const MARBLE_STOPS: f64 = 0.85;
/// The jelly stands with the marble this far off its middle (its berry hand,
/// which bats it: `play_marble`).
pub const MARBLE_STAND: f64 = 0.42;
/// The jelly goes after it at this pace (points a second at size 1); further
/// than [`FAR`] it rolls there.
const CHASE_WALK: f64 = 75.0;
const CHASE_ROLL: f64 = 210.0;
const FAR: f64 = 220.0;
/// In a hurry in its own play, it slows to a walk this much of [`FAR`] off.
const UNHURRY: f64 = 0.4;
/// It waits for the marble to slow under this (points a second) to play.
pub(super) const PLAYABLE: f64 = 30.0;
/// `play_marble`: 120 frames, and it drops the marble off its loop at frame
/// 76 (its `drop` event).
pub const PLAY_SECONDS: f64 = 4.0;
pub const PLAY_DROP: f64 = 76.0 / 30.0;
/// Where the marble's bottom is when it drops off the loop (meters).
const LOOP_TOP: f64 = 0.966;
/// Rounds of play before the jelly lets it be.
pub const MARBLE_ROUNDS: u8 = 3;
/// The marble lies still this long after the last round, then pops.
const MARBLE_REST: f64 = 1.6;
/// A sprig's dandelion puff lies by it longer, settled where it floated
/// down, before it goes.
const PUFF_REST: f64 = 5.0;

/// A dandelion puff floats (docs/sprig.md, "Its play"): this much of
/// gravity's pull, never falling faster than [`PUFF_FALL`] (meters a
/// second), its way across slowed by the air over [`PUFF_DRAG`] seconds,
/// and on the floor it settles where it lands, slowing [`PUFF_SETTLE`]
/// times as fast as a marble rolling. Sprig's clips fly it the same way
/// (`tools/blender/sprig_clips_toys.py`, `_simulate`).
pub const PUFF_GRAVITY: f64 = 0.27;
pub const PUFF_FALL: f64 = 0.4;
pub const PUFF_DRAG: f64 = 0.6;
pub const PUFF_SETTLE: f64 = 4.0;
/// The jelly gives up the chase after this long.
pub(super) const CHASE_GIVE_UP: f64 = 25.0;
/// A pointer this fast (points a second) through the marble flicks it.
const FLICK_SPEED: f64 = 250.0;

/// The suds hiccup: the foam clump drops at 1.1 s (`foam_drop`), and lands
/// half a second later; then the pile is there.
pub const HICCUP_SECONDS: f64 = 1.65;
/// The pile lands this far off the jelly's middle, on the side it faces
/// (meters): the clump is spat out to the side, clear of the feet.
pub const FOAM_AWAY: f64 = 0.38;
/// The pile's foam bubbles (`prop_foam.glb`).
pub const FOAM_BUBBLES: u8 = 11;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum DishPhase {
    /// Set down; the jelly waddles over.
    Waiting,
    /// The jelly eats from it, this long so far.
    Eating(f64),
    /// Eaten (or left), going in a moment.
    Done(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Dish {
    /// Its middle, screen points.
    pub(super) x: f64,
    pub(super) berries: u8,
    pub(super) phase: DishPhase,
    /// A bite taken into its hold, in its kind's own play.
    pub(super) hold: Option<Hold>,
}

/// The toy (a dish: its bite) in the creature's hold, in its kind's own
/// play (`own_play`): from this cue on, this long.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hold {
    pub(super) cue: &'static Cue,
    pub(super) since: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum MarblePhase {
    /// Free on the floor or in the air; the jelly goes after it.
    Loose,
    /// In the jelly's play, this long so far.
    Played(f64),
    /// Let be: it lies still this long, then pops.
    Resting(f64),
    Popping(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Marble {
    /// Its bottom centre, screen points (y above the ground).
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) vx: f64,
    pub(super) vy: f64,
    /// Radians it has rolled.
    pub(super) spin: f64,
    /// Which ball it is (the marble, or its kind's).
    pub(super) look: ToyLook,
    rounds: u8,
    pub(super) phase: MarblePhase,
    /// This round's marble has left the loop.
    dropped: bool,
    /// In the creature's hold, in its kind's own play: off its physics.
    pub(super) hold: Option<Hold>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ToyOut {
    Dish(Dish),
    Marble(Marble),
}

/// At the dish: the waddle there, then the meal (the dish keeps the phase).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Meal;

/// After the marble.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Chase {
    /// Seconds since the marble came out, all rounds together.
    pub(super) since: f64,
}

/// Playing with the marble (`play_marble`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Play {
    /// Seconds since the marble came out, all rounds together.
    pub(super) since: f64,
}

/// A toy as its window shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToyView {
    pub kind: ToyKind,
    /// Its bottom centre: screen x, height above the ground (points).
    pub x: f64,
    pub y: f64,
    /// Radians rolled (the marble), counter-clockwise as seen.
    pub spin: f64,
    /// 1, shrinking to 0 as it goes.
    pub scale: f64,
    /// In the jelly's hands: the jelly's window draws it, not its own.
    pub held: bool,
    /// Seconds since it landed (the suds pile wobbles for a second).
    pub age: f64,
}

/// A toy's own window, meters: wide enough for the dish, tall enough for
/// the marble dropped off the loop; it reaches [`TOY_PAD`] under the ground
/// for the shadow. Its middle is the toy's.
pub const TOY_WINDOW: (f64, f64) = (0.7, 1.25);
pub const TOY_PAD: f64 = 0.12;

impl ToyView {
    /// How its window draws it: its pose in toy meters, its bottom centre
    /// at the window's middle on the ground (`ppm`: points per meter).
    pub fn pose(&self, ppm: f64) -> ToyPose {
        let up = (self.y / ppm) as f32;
        let s = self.scale.clamp(0.0, 1.0) as f32;
        let (toy, rotation, scale, shadow) = match self.kind {
            ToyKind::Dish { berries } => (Toy::dish(berries), Quat::IDENTITY, Vec3::splat(s), s),
            ToyKind::Marble { look } => (
                Toy::Marble { look },
                look.turn(self.spin as f32),
                Vec3::splat(s),
                s * (1.0 - up / 0.3).clamp(0.0, 1.0),
            ),
            ToyKind::Foam { left } => {
                // Plop: it wobbles for a second after landing.
                let age = self.age as f32;
                let wobble = 1.0 + 0.14 * (age * 17.0).sin() * (-age * 4.0).exp();
                let side = 1.0 / wobble.sqrt();
                let shadow = (f32::from(left) / f32::from(FOAM_BUBBLES)).sqrt();
                (
                    Toy::Foam { left },
                    Quat::IDENTITY,
                    Vec3::new(side, wobble, side),
                    shadow,
                )
            }
        };
        ToyPose {
            toy,
            position: Vec3::new(0.0, up, 0.0),
            rotation,
            scale,
            shadow,
        }
    }
}

/// Faces so its berry hand is toward `side` (`1.0` right, `-1.0` left):
/// `socket_hand_R` is on the screen's left facing right.
pub(super) fn hand_toward(side: f64) -> Side {
    if side > 0.0 { Side::Left } else { Side::Right }
}

impl Creature {
    /// Meters to points (the footprint's `points_per_meter` covers the size).
    pub(super) fn meters(&self, m: f64) -> f64 {
        m * self.body.ppm()
    }

    /// `speed` (points per second at size 1) at the creature's size: a
    /// bigger jelly strides further.
    pub(super) fn pace(&self, speed: f64) -> f64 {
        speed * self.body.footprint.size
    }

    /// Sets the bubbleberry dish down on the side with room; the jelly goes to
    /// it. Returns whether it did.
    pub fn serve_dish(&mut self, world: &World) -> bool {
        if !self.has_toy(ToyPlay::Dish) {
            return false;
        }
        match self.offer_dish(world) {
            Some(doing) => {
                self.go(doing);
                true
            }
            None => false,
        }
    }

    /// The dish set down and the meal to go to, if it may eat now.
    pub(super) fn offer_dish(&mut self, world: &World) -> Option<Doing> {
        if !self.is_free() || self.toy.is_some() {
            return None;
        }
        let (away, stand) = (self.meters(DISH_AWAY), self.meters(DISH_STAND));
        let rim = self.meters(DISH_RADIUS) + 2.0;
        let middle = self.body.middle();
        let ahead = self.body.side.sign();
        let (left, right) = (self.display_left(world), self.display_right(world));
        let fits = |side: f64| {
            let dish = middle + side * away;
            let x = self.body.origin_for(dish - side * stand);
            dish - rim >= left && dish + rim <= right && (world.left..=world.right).contains(&x)
        };
        let side = [ahead, -ahead].into_iter().find(|&s| fits(s))?;
        self.toy = Some(ToyOut::Dish(Dish {
            x: middle + side * away,
            berries: 3,
            phase: DishPhase::Waiting,
            hold: None,
        }));
        self.body.side = Side::of(side);
        let dish = self.toys.iter().find(|toy| toy.play == ToyPlay::Dish);
        Some(match dish.and_then(|toy| self.own_play.of(toy.look)) {
            Some(book) => Doing::Own(OwnPlay::new(self, book)),
            None => Doing::Eat(Meal),
        })
    }

    /// Before it plays with `toys` (another kind's): drops what is out that
    /// they cannot show, another kind's ball, another dish, the suds of a
    /// kind with no hiccup, and leaves off going after it.
    pub(super) fn drop_toys_unlike(&mut self, toys: &[crate::creature::kind::Plaything]) {
        let dish_of = |list: &[crate::creature::kind::Plaything]| {
            list.iter()
                .find(|toy| toy.play == ToyPlay::Dish)
                .map(|toy| toy.look)
        };
        let keeps = match &self.toy {
            Some(ToyOut::Dish(_)) => dish_of(toys).is_some() && dish_of(toys) == dish_of(self.toys),
            Some(ToyOut::Marble(marble)) => toys
                .iter()
                .any(|toy| toy.play == ToyPlay::Marble && toy.look == marble.look),
            None => true,
        };
        let suds = toys.iter().any(|toy| toy.play == ToyPlay::Hiccup);
        if !keeps {
            self.toy = None;
        }
        if !suds {
            self.foam = None;
        }
        let after_it = match self.doing {
            Doing::Eat(_) | Doing::Chase(_) | Doing::Play(_) | Doing::Own(_) => !keeps,
            Doing::Hiccup(_) => !suds,
            _ => false,
        };
        if after_it {
            self.go(Doing::Rest(Rest::for_secs(2.0)));
        }
    }

    /// Whether one of its toys plays as `play`.
    pub(super) fn has_toy(&self, play: ToyPlay) -> bool {
        self.toys.iter().any(|toy| toy.play == play)
    }

    /// One of its balls (its toys that play as the marble), chosen at
    /// random when it has more than one.
    pub(super) fn any_ball(&mut self) -> Option<ToyLook> {
        let balls: Vec<(ToyLook, f64)> = self
            .toys
            .iter()
            .filter(|toy| toy.play == ToyPlay::Marble)
            .map(|toy| (toy.look, 1.0))
            .collect();
        match balls.as_slice() {
            [] => None,
            [(one, _)] => Some(*one),
            _ => self.dice.pick(&balls).copied(),
        }
    }

    /// Rolls its first ball (the jelly's marble) in: [`Creature::roll_ball`].
    pub fn roll_marble(&mut self, world: &World) -> bool {
        let first = self
            .toys
            .iter()
            .find(|toy| toy.play == ToyPlay::Marble)
            .map(|toy| toy.look);
        first.is_some_and(|look| self.roll_ball(world, look))
    }

    /// Rolls its ball `look` in from the screen's edge on the side with more
    /// room; it slows to a stop a little short of it, and it goes after it.
    /// Returns whether it did (never a ball that is not one of its toys).
    pub fn roll_ball(&mut self, world: &World, look: ToyLook) -> bool {
        let its_own = self
            .toys
            .iter()
            .any(|toy| toy.play == ToyPlay::Marble && toy.look == look);
        if !its_own {
            return false;
        }
        match self.offer_marble(world, look) {
            Some(doing) => {
                self.go(doing);
                true
            }
            None => false,
        }
    }

    /// The marble rolled in and the chase after it, if it may play now.
    pub(super) fn offer_marble(&mut self, world: &World, look: ToyLook) -> Option<Doing> {
        if !self.is_free() || self.toy.is_some() {
            return None;
        }
        let (left, right) = (self.display_left(world), self.display_right(world));
        let middle = self.body.middle();
        let r = self.meters(MARBLE_RADIUS);
        // From the far side, or either when the jelly stands in the middle.
        let from_left = if (middle - left - (right - middle)).abs() < 100.0 {
            self.dice.odds(0.5)
        } else {
            middle - left > right - middle
        };
        let (x, side) = if from_left {
            (left + r, -1.0)
        } else {
            (right - r, 1.0)
        };
        let stop = middle + side * self.meters(MARBLE_STOPS);
        let distance = (x - stop).abs();
        let friction = self.pace(MARBLE_FRICTION);
        let speed = (2.0 * friction * distance).sqrt().min(self.pace(1100.0));
        self.toy = Some(ToyOut::Marble(Marble {
            x,
            y: 0.0,
            vx: -side * speed,
            vy: 0.0,
            spin: 0.0,
            look,
            rounds: 0,
            phase: MarblePhase::Loose,
            dropped: false,
            hold: None,
        }));
        Some(match self.own_play.of(look) {
            Some(book) => Doing::Own(OwnPlay::new(self, book)),
            None => Doing::Chase(Chase::default()),
        })
    }

    /// Every tick, whatever the jelly does: the marble rolls, bounces and slows;
    /// the pointer flicks it; a toy left behind (the jelly picked up, a meal
    /// cut short) is let go; a finished toy goes.
    pub(super) fn tend_toys(&mut self, dt: f64, world: &World) {
        let Some(toy) = self.toy else { return };
        let (left, right) = (self.display_left(world), self.display_right(world));
        let r = self.meters(MARBLE_RADIUS);
        let size = self.body.footprint.size;
        let gravity = self.body.gravity();
        let friction = self.pace(MARBLE_FRICTION);
        let pointer = self.pointer.at();
        let flick = self.pointer.velocity();
        let playing = matches!(self.doing, Doing::Chase(_) | Doing::Play(_) | Doing::Own(_));
        let eating = matches!(self.doing, Doing::Eat(_) | Doing::Own(_));
        self.toy = match toy {
            ToyOut::Dish(mut dish) => {
                match dish.phase {
                    DishPhase::Eating(t) if !eating => {
                        dish.berries = berries_left(t);
                        dish.phase = DishPhase::Done(0.0);
                    }
                    DishPhase::Waiting if !eating => dish.phase = DishPhase::Done(0.0),
                    DishPhase::Done(t) => dish.phase = DishPhase::Done(t + dt),
                    _ => {}
                }
                if !eating {
                    // A bite in its hold is gone with the meal.
                    dish.hold = None;
                }
                if let Some(hold) = &mut dish.hold {
                    hold.since += dt;
                }
                let gone =
                    matches!(dish.phase, DishPhase::Done(t) if t >= DISH_LINGER + GONE_SECONDS);
                (!gone).then_some(ToyOut::Dish(dish))
            }
            ToyOut::Marble(mut m) => {
                match m.phase {
                    MarblePhase::Played(_) if !playing => {
                        // Dropped where it was, as the jelly is taken away.
                        m.phase = MarblePhase::Resting(0.0);
                        m.vy = 60.0 * size;
                    }
                    MarblePhase::Loose if !playing => m.phase = MarblePhase::Resting(0.0),
                    _ => {}
                }
                if m.hold.is_some() && !playing {
                    // Let go where it was, as the creature is taken away.
                    m.hold = None;
                    m.vy = 60.0 * size;
                }
                if let Some(hold) = &mut m.hold {
                    hold.since += dt;
                } else if !matches!(m.phase, MarblePhase::Played(_)) || m.dropped {
                    if let Some(p) = pointer {
                        let near = (p.x - m.x).hypot(p.y - (m.y + r)) <= r + 10.0 * size;
                        if near && flick.length() >= FLICK_SPEED {
                            m.vx = (m.vx + 0.6 * flick.x).clamp(-900.0 * size, 900.0 * size);
                            m.vy = m.vy.max((0.25 * flick.y).max(90.0 * size));
                            if let MarblePhase::Resting(_) = m.phase {
                                m.phase = MarblePhase::Resting(0.0);
                            }
                        }
                    }
                    if m.look == ToyLook::Dandelion {
                        let fall = self.meters(PUFF_FALL);
                        float(
                            &mut m,
                            dt,
                            (left + r, right - r),
                            r,
                            friction,
                            gravity,
                            fall,
                        );
                    } else {
                        roll(&mut m, dt, (left + r, right - r), r, friction, gravity);
                    }
                }
                let rest = if m.look == ToyLook::Dandelion {
                    PUFF_REST
                } else {
                    MARBLE_REST
                };
                match m.phase {
                    MarblePhase::Resting(t) => {
                        let still = m.y <= 0.0 && m.vx.abs() < MARBLE_STILL;
                        m.phase = if !still {
                            MarblePhase::Resting(0.0)
                        } else if t + dt >= rest {
                            MarblePhase::Popping(0.0)
                        } else {
                            MarblePhase::Resting(t + dt)
                        };
                        Some(ToyOut::Marble(m))
                    }
                    MarblePhase::Popping(t) if t + dt >= GONE_SECONDS => None,
                    MarblePhase::Popping(t) => {
                        m.phase = MarblePhase::Popping(t + dt);
                        Some(ToyOut::Marble(m))
                    }
                    _ => Some(ToyOut::Marble(m)),
                }
            }
        };
    }

    /// Goes after the ball `m` for `dt` (walking, or rolling when it is
    /// far), to stand with it `stand` points off its middle; whether it is
    /// there, the ball still at its feet (then stopped dead).
    pub(super) fn reach_ball(
        &mut self,
        m: &mut Marble,
        stand: f64,
        dt: f64,
        world: &World,
    ) -> bool {
        self.reach_ball_at(m, stand, dt, world, None)
    }

    /// [`Creature::reach_ball`], with `hurry` (its own play's) keeping it in
    /// a hurry once it is, until it is well within [`FAR`]: a ball rolling
    /// off about as fast as it walks never has it change pace every step.
    pub(super) fn reach_ball_at(
        &mut self,
        m: &mut Marble,
        stand: f64,
        dt: f64,
        world: &World,
        hurry: Option<&mut bool>,
    ) -> bool {
        let middle = self.body.middle();
        let side = if m.x >= middle { 1.0 } else { -1.0 };
        // Rolling its way: it waits for it, watching, rather than run.
        let coming = m.y <= 0.0 && m.vx * side < -PLAYABLE && (m.x - middle).abs() > stand;
        if coming {
            self.body.side = Side::of(side);
            return false;
        }
        // A dandelion puff still floating down: it stays back and watches
        // it land (its toy's window is behind its own: walked up to under
        // it, it would hide it), then steps up to it.
        let stand = if m.look == ToyLook::Dandelion && m.y > 0.0 {
            2.0 * stand
        } else {
            stand
        };
        let mut spot = self.body.origin_for(m.x - side * stand);
        if !(world.left..=world.right).contains(&spot) {
            // Against the edge: from its other side.
            spot = self.body.origin_for(m.x + side * stand);
        }
        let spot = spot.clamp(world.left, world.right);
        let dx = spot - self.body.pos.x;
        let far = FAR * self.body.footprint.size;
        let fast = match hurry {
            Some(hurry) => {
                *hurry = dx.abs() > if *hurry { UNHURRY * far } else { far };
                *hurry
            }
            None => dx.abs() > far,
        };
        let pace = if fast { CHASE_ROLL } else { CHASE_WALK };
        let step = self.pace(pace) * dt;
        let slow = m.y <= 0.0 && m.vx.abs() < PLAYABLE;
        if dx.abs() > step.max(2.0) || !slow {
            self.body.pos.x += dx.clamp(-step, step);
            if dx.abs() > 1.0 {
                self.body.side = Side::of(dx);
            }
            return false;
        }
        self.body.pos.x = spot;
        m.vx = 0.0;
        true
    }

    /// Off the loop: it falls, bounces off to one side and rolls away.
    fn drop_marble(&mut self, m: &mut Marble, world: &World) {
        let size = self.body.footprint.size;
        let (left, right) = (self.display_left(world), self.display_right(world));
        let middle = self.body.middle();
        // Toward the side with more room, now and then the other.
        let roomy = if right - middle > middle - left {
            1.0
        } else {
            -1.0
        };
        let side = if self.dice.odds(0.75) { roomy } else { -roomy };
        m.x = middle;
        m.y = self.meters(LOOP_TOP);
        m.vx = side * self.dice.between(150.0, 260.0) * size;
        m.vy = 160.0 * size;
        m.rounds += 1;
        m.dropped = true;
    }

    /// The toy it is busy with, for the animator.
    pub(super) fn scene_toy(&self, origin: DVec2) -> Option<SceneToy> {
        let point = |x: f64, y: f64| Vec2::new((x - origin.x) as f32, (y - origin.y) as f32);
        let Some(toy) = self.toy else {
            // No toy out: the suds pile, if any, for it to watch (and wince
            // at each bubble popped).
            let (x, left, _) = self.foam_pile()?;
            return Some(SceneToy {
                kind: ToyKind::Foam { left },
                position: point(x, 0.0),
                velocity: Vec2::ZERO,
                held: false,
                beat: None,
            });
        };
        match toy {
            ToyOut::Dish(dish) => Some(SceneToy {
                kind: ToyKind::Dish {
                    berries: dish.berries,
                },
                position: point(dish.x, 0.0),
                velocity: Vec2::ZERO,
                held: match &self.doing {
                    // In a beat, drawn with the creature when its window
                    // has it (not yet, noticed from afar or given up on).
                    Doing::Own(own) => own.beat().is_some() && self.dish_in_window(&dish),
                    doing => {
                        matches!(dish.phase, DishPhase::Eating(_)) && matches!(doing, Doing::Eat(_))
                    }
                },
                beat: self.scene_beat(dish.hold),
            }),
            ToyOut::Marble(m) => Some(SceneToy {
                kind: ToyKind::Marble { look: m.look },
                position: point(m.x, m.y),
                velocity: Vec2::new(m.vx as f32, m.vy as f32),
                held: match &self.doing {
                    Doing::Own(own) => {
                        m.hold.is_some() || (own.beat().is_some() && self.in_window(&m))
                    }
                    doing => {
                        matches!(m.phase, MarblePhase::Played(_))
                            && !m.dropped
                            && matches!(doing, Doing::Play(_))
                    }
                },
                beat: self.scene_beat(m.hold),
            }),
        }
    }

    /// The dish is inside the creature's window, rim and all.
    fn dish_in_window(&self, dish: &Dish) -> bool {
        let rim = self.meters(DISH_RADIUS);
        let left = self.body.pos.x;
        dish.x - rim >= left && dish.x + rim <= left + self.body.footprint.window.x
    }

    /// Whether it waddles to its dish.
    pub(super) fn is_going_to_dish(&self) -> bool {
        matches!(self.doing, Doing::Eat(_))
            && matches!(self.toy, Some(ToyOut::Dish(d)) if d.phase == DishPhase::Waiting)
    }

    /// Its toys as their windows show them: the dish or the marble, and the
    /// suds pile. One in its hands is listed with `held` set: the creature's
    /// own window draws it then, not the toy's.
    pub fn props(&self) -> Vec<ToyView> {
        let mut views = Vec::new();
        let scene = self.scene_toy(DVec2::ZERO);
        match (self.toy, scene) {
            (Some(ToyOut::Dish(dish)), Some(scene)) => views.push(ToyView {
                kind: scene.kind,
                x: dish.x,
                y: 0.0,
                spin: 0.0,
                scale: match dish.phase {
                    DishPhase::Done(t) => gone_scale(t - DISH_LINGER),
                    _ => 1.0,
                },
                held: scene.held,
                age: 0.0,
            }),
            (Some(ToyOut::Marble(m)), Some(scene)) => views.push(ToyView {
                kind: ToyKind::Marble { look: m.look },
                x: m.x,
                y: m.y,
                spin: m.spin,
                scale: match m.phase {
                    MarblePhase::Popping(t) => gone_scale(t),
                    _ => 1.0,
                },
                held: scene.held,
                age: 0.0,
            }),
            _ => {}
        }
        if let Some((x, left, age)) = self.foam_pile() {
            views.push(ToyView {
                kind: ToyKind::Foam { left },
                x,
                y: 0.0,
                spin: 0.0,
                scale: 1.0,
                held: false,
                age,
            });
        }
        views
    }
}

impl Meal {
    /// One tick at the dish: waddle to it, then eat; the meal over, the
    /// empty dish lingers and the jelly stands back.
    pub fn step(&mut self, c: &mut Creature, dt: f64, world: &World) -> Next {
        let Some(ToyOut::Dish(mut dish)) = c.toy else {
            return Next::Go(Doing::Rest(Rest::for_secs(1.0)));
        };
        let next = match dish.phase {
            DishPhase::Waiting => {
                let side = if dish.x >= c.body.middle() { 1.0 } else { -1.0 };
                let spot = c.body.origin_for(dish.x - side * c.meters(DISH_STAND));
                let spot = spot.clamp(world.left, world.right);
                if c.body.walk_toward(spot, c.pace(DISH_WALK), dt) {
                    // The berry hand to the dish: a little turn.
                    c.body.side = hand_toward(side);
                    dish.phase = DishPhase::Eating(0.0);
                }
                Next::Stay
            }
            DishPhase::Eating(t) => {
                let t = t + dt;
                dish.berries = berries_left(t);
                dish.phase = DishPhase::Eating(t);
                if t >= MEAL_SECONDS {
                    dish.berries = 0;
                    dish.phase = DishPhase::Done(0.0);
                    Next::Go(Doing::Rest(Rest::for_secs(2.5)))
                } else {
                    Next::Stay
                }
            }
            DishPhase::Done(_) => Next::Go(Doing::Rest(Rest::for_secs(2.0))),
        };
        c.toy = Some(ToyOut::Dish(dish));
        next
    }
}

impl Chase {
    /// One tick after the marble: go to it, then play.
    pub fn step(&mut self, c: &mut Creature, dt: f64, world: &World) -> Next {
        self.since += dt;
        let Some(ToyOut::Marble(mut m)) = c.toy else {
            return Next::Go(Doing::Rest(Rest::for_secs(c.dice.between(2.0, 4.0))));
        };
        if !matches!(m.phase, MarblePhase::Loose) || self.since > CHASE_GIVE_UP {
            if m.phase == MarblePhase::Loose {
                m.phase = MarblePhase::Resting(0.0);
            }
            c.toy = Some(ToyOut::Marble(m));
            return Next::Go(Doing::Rest(Rest::for_secs(2.0)));
        }
        // A startled look first (its `!`), then after it.
        if self.since < c.temperament.startle {
            return Next::Stay;
        }
        if !c.reach_ball(&mut m, c.meters(MARBLE_STAND), dt, world) {
            c.toy = Some(ToyOut::Marble(m));
            return Next::Stay;
        }
        // There: the berry hand to it, and play.
        let side = if m.x >= c.body.middle() { 1.0 } else { -1.0 };
        c.body.side = hand_toward(side);
        m.phase = MarblePhase::Played(0.0);
        m.dropped = false;
        c.toy = Some(ToyOut::Marble(m));
        Next::Go(Doing::Play(Play { since: self.since }))
    }
}

impl Play {
    /// One tick of `play_marble`: it drops the marble off its loop, and
    /// goes after it again, or lets it be after the last round.
    pub fn step(&mut self, c: &mut Creature, dt: f64, world: &World) -> Next {
        self.since += dt;
        let Some(ToyOut::Marble(mut m)) = c.toy else {
            return Next::Go(Doing::Rest(Rest::for_secs(c.dice.between(2.0, 4.0))));
        };
        let MarblePhase::Played(t) = m.phase else {
            return Next::Go(Doing::Chase(Chase { since: self.since }));
        };
        let t = t + dt;
        m.phase = MarblePhase::Played(t);
        if t >= PLAY_DROP && !m.dropped {
            c.drop_marble(&mut m, world);
        }
        let mut next = Next::Stay;
        if t >= PLAY_SECONDS {
            if m.rounds >= MARBLE_ROUNDS {
                m.phase = MarblePhase::Resting(0.0);
                next = Next::Go(Doing::Rest(Rest::for_secs(3.0)));
            } else {
                m.phase = MarblePhase::Loose;
                next = Next::Go(Doing::Chase(Chase { since: self.since }));
            }
        }
        c.toy = Some(ToyOut::Marble(m));
        next
    }
}

/// The berries left on the dish `t` seconds into the meal.
fn berries_left(t: f64) -> u8 {
    let taken = ((t - BERRY_HOP) / BITE_SECONDS).floor() + 1.0;
    (3.0 - taken.clamp(0.0, 3.0)) as u8
}

/// 1, then shrinking to 0 over [`GONE_SECONDS`] from `t` = 0.
fn gone_scale(t: f64) -> f64 {
    (1.0 - (t / GONE_SECONDS).clamp(0.0, 1.0)).powf(0.7)
}

/// One step of the marble's own physics, between `edges` (its bottom's x),
/// `r` its radius, `friction` and `gravity` in points.
pub(super) fn roll(
    m: &mut Marble,
    dt: f64,
    edges: (f64, f64),
    r: f64,
    friction: f64,
    gravity: f64,
) {
    let (pieces, piece) = pieces_of(dt);
    for _ in 0..pieces {
        roll_piece(m, piece, edges, r, friction, gravity);
    }
}

/// The longest piece of time a loose toy moves in one go, seconds: its
/// bounces are found at the end of a piece, so the pieces are short and the
/// same at any tick rate.
const TOY_STEP: f64 = 1.0 / 240.0;

/// `dt` cut into equal pieces of at most [`TOY_STEP`]: how many, how long.
fn pieces_of(dt: f64) -> (usize, f64) {
    // A hair under, so that a thirtieth of a second is eight pieces, not nine.
    let pieces = (dt / TOY_STEP - 1e-9).ceil().max(1.0);
    (pieces as usize, dt / pieces)
}

fn roll_piece(m: &mut Marble, dt: f64, edges: (f64, f64), r: f64, friction: f64, gravity: f64) {
    if m.y > 0.0 || m.vy > 0.0 {
        m.vy -= gravity * dt;
        m.y += m.vy * dt;
        if m.y <= 0.0 {
            m.y = 0.0;
            m.vy = if m.vy < -80.0 {
                -m.vy * MARBLE_BOUNCE
            } else {
                0.0
            };
        }
    } else {
        let slowed = (m.vx.abs() - friction * dt).max(0.0);
        m.vx = slowed.copysign(m.vx);
    }
    let x = m.x + m.vx * dt;
    let x = if x < edges.0 || x > edges.1 {
        m.vx = -m.vx * MARBLE_WALL;
        x.clamp(edges.0, edges.1)
    } else {
        x
    };
    // Rolling to the right turns it clockwise as seen.
    m.spin -= (x - m.x) / r.max(1e-3);
    m.x = x;
}

/// One step of a dandelion puff's own physics, as [`roll`]'s: it floats
/// down slowly (never faster than `fall`, points a second), the air
/// slowing it across, lands without a bounce and settles where it lands.
pub(super) fn float(
    m: &mut Marble,
    dt: f64,
    edges: (f64, f64),
    r: f64,
    friction: f64,
    gravity: f64,
    fall: f64,
) {
    let (pieces, piece) = pieces_of(dt);
    for _ in 0..pieces {
        float_piece(m, piece, edges, r, friction, gravity, fall);
    }
}

fn float_piece(
    m: &mut Marble,
    dt: f64,
    edges: (f64, f64),
    r: f64,
    friction: f64,
    gravity: f64,
    fall: f64,
) {
    if m.y > 0.0 || m.vy > 0.0 {
        m.vy = (m.vy - gravity * PUFF_GRAVITY * dt).max(-fall);
        m.y += m.vy * dt;
        m.vx *= (-dt / PUFF_DRAG).exp();
        if m.y <= 0.0 {
            m.y = 0.0;
            m.vy = 0.0;
        }
    } else {
        let slowed = (m.vx.abs() - PUFF_SETTLE * friction * dt).max(0.0);
        m.vx = slowed.copysign(m.vx);
    }
    let x = m.x + m.vx * dt;
    let x = if x < edges.0 || x > edges.1 {
        m.vx = -m.vx * MARBLE_WALL;
        x.clamp(edges.0, edges.1)
    } else {
        x
    };
    // A puff drifting turns only a little as it goes.
    m.spin -= 0.3 * (x - m.x) / r.max(1e-3);
    m.x = x;
}

/// A loose marble at `x`, `y` going `vx` (tests).
#[cfg(test)]
pub(super) fn test_marble(x: f64, y: f64, vx: f64) -> Marble {
    Marble {
        x,
        y,
        vx,
        vy: 0.0,
        spin: 0.0,
        look: ToyLook::Marble,
        rounds: 0,
        phase: MarblePhase::Loose,
        dropped: false,
        hold: None,
    }
}
