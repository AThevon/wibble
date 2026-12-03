//! A kind's own play with a toy (`creature::play`, docs/creature.md, "Own
//! play"), in place of the jelly's scripts for the toys it declares: a
//! notice as the toy comes out, then to the toy and an act, again and
//! again (an act picked by weight among those the toy's place allows,
//! repeated, the toy held, spun, let go to fly and land, gone after), then
//! a finish; a give up when it cannot get there in time.
//!
//! Each beat runs on its clip's clock; its cues hold the toy at a socket
//! (the motion engine draws it there) and let it go with a velocity from
//! where the build says it was, after which it flies on the toy's own
//! physics (`toys::roll`). A dish's bites are taken into the hold and eaten.

use super::doing::{Doing, Next, Rest};
use super::toys::{
    CHASE_GIVE_UP, DISH_WALK, DishPhase, Hold, MARBLE_RADIUS, Marble, MarblePhase, ToyOut,
    hand_toward,
};
use super::{Creature, Side, World};
use crate::creature::play::{Action, Beat, Cue, Face, PlayBook};
use crate::creature::scene::{SceneActivity, SceneBeat};

/// Which beat of the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Which {
    Notice,
    Settle,
    Act(usize),
    Finish,
    GiveUp,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Stage {
    /// A startled look as the toy comes out (its `!`), with no notice beat.
    Startle,
    /// Going to the toy, this long so far.
    Approach(f64),
    /// In a beat, this far into it, played this many more times after.
    Beat { which: Which, time: f64, again: u8 },
}

/// Its own play with one toy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OwnPlay {
    pub(super) book: &'static PlayBook,
    pub(super) stage: Stage,
    /// Seconds since the toy came out.
    pub(super) since: f64,
    /// Acts left before the finish.
    pub(super) acts_left: u8,
    /// Beats started so far.
    pub(super) serial: u32,
    /// Its settle beat played (or it has none).
    pub(super) settled: bool,
    /// Going after the ball in a hurry (`Creature::reach_ball_at`).
    pub(super) hurry: bool,
    /// Where the floor ends on either side (screen points), as of its last
    /// step: an act that lets go of the toy in its hold sends it toward
    /// the side with room.
    pub(super) edges: (f64, f64),
}

/// An act that lets go of the toy in its hold turns its back to an edge
/// closer than this ahead (meters), when there is more room behind it.
const ROOM: f64 = 1.5;

impl OwnPlay {
    /// The play of `book`, starting now: the notice (turned to the toy), or
    /// a startled look.
    pub(super) fn new(c: &mut Creature, book: &'static PlayBook) -> OwnPlay {
        let acts_left = book.rounds(c.dice.unit());
        let mut play = OwnPlay {
            book,
            stage: Stage::Startle,
            since: 0.0,
            acts_left,
            serial: 0,
            settled: book.settle.is_none(),
            hurry: false,
            edges: (f64::NEG_INFINITY, f64::INFINITY),
        };
        if book.notice.is_some() {
            // It looks the toy's way.
            if let Some(toy) = c.toy {
                face_toy(c, &toy, Face::Toward);
            }
            play.serial = 1;
            play.stage = Stage::Beat {
                which: Which::Notice,
                time: f64::NEG_INFINITY,
                again: 0,
            };
        }
        play
    }

    /// The beat playing, if it is in one.
    pub(super) fn beat(&self) -> Option<&'static Beat> {
        let book = self.book;
        match self.stage {
            Stage::Beat { which, .. } => match which {
                Which::Notice => book.notice.as_ref(),
                Which::Settle => book.settle.as_ref(),
                Which::Act(i) => book.acts.get(i).map(|act| &act.beat),
                Which::Finish => book.finish.as_ref(),
                Which::GiveUp => book.give_up.as_ref(),
            },
            _ => None,
        }
    }

    /// What the scene shows: on its way to a ball it chases, to a dish it
    /// walks; in a beat it plays (or eats).
    pub(super) fn activity(&self) -> SceneActivity {
        let dish = matches!(self.book.toy.play_kind(), PlayKind::Dish);
        match (self.stage, dish) {
            (Stage::Beat { .. }, true) => SceneActivity::Eating,
            (Stage::Beat { .. }, false) => SceneActivity::Playing,
            (_, true) => SceneActivity::Walking,
            (_, false) => SceneActivity::Chasing,
        }
    }

    /// Startled, the first moment the toy is out (its `!`).
    pub(super) fn startled(&self, startle: f64) -> bool {
        self.stage == Stage::Startle && self.since < startle
    }

    /// One tick of the play.
    pub fn step(&mut self, c: &mut Creature, dt: f64, world: &World) -> Next {
        self.since += dt;
        self.edges = (c.display_left(world), c.display_right(world));
        let Some(mut toy) = c.toy else {
            return Next::Go(Doing::Rest(Rest::for_secs(c.dice.between(2.0, 4.0))));
        };
        if !self.fits(&toy) {
            return Next::Go(Doing::Rest(Rest::for_secs(2.0)));
        }
        let next = match self.stage {
            Stage::Startle => {
                face_toy(c, &toy, Face::Toward);
                if self.since >= c.temperament.startle {
                    self.stage = Stage::Approach(0.0);
                }
                Next::Stay
            }
            Stage::Approach(t) => self.approach(c, &mut toy, t + dt, dt, world),
            Stage::Beat { which, time, again } => {
                let beat = self.beat().expect("a beat of its book");
                // The notice's cues at 0 come with its first step.
                let from = if time.is_finite() { time } else { -1.0 };
                let to = time.max(0.0) + if time.is_finite() { dt } else { 0.0 };
                for cue in beat.cues_in(from, to) {
                    c.cue(&mut toy, cue);
                }
                self.stage = Stage::Beat {
                    which,
                    time: to,
                    again,
                };
                if to >= beat.seconds {
                    self.end_beat(c, &mut toy, which, again)
                } else {
                    Next::Stay
                }
            }
        };
        if c.toy.is_some() {
            c.toy = Some(toy);
        }
        next
    }

    /// Whether `toy` is the one its book plays.
    fn fits(&self, toy: &ToyOut) -> bool {
        match (toy, self.book.toy.play_kind()) {
            (ToyOut::Marble(m), PlayKind::Ball) => m.look == self.book.toy,
            (ToyOut::Dish(_), PlayKind::Dish) => true,
            _ => false,
        }
    }

    fn approach(
        &mut self,
        c: &mut Creature,
        toy: &mut ToyOut,
        t: f64,
        dt: f64,
        world: &World,
    ) -> Next {
        self.stage = Stage::Approach(t);
        if t > CHASE_GIVE_UP {
            return self.give_up(c, toy);
        }
        let stand = c.meters(self.book.approach.stand);
        let there = match toy {
            ToyOut::Marble(m) => c.reach_ball_at(m, stand, dt, world, Some(&mut self.hurry)),
            ToyOut::Dish(dish) => {
                let side = if dish.x >= c.body.middle() { 1.0 } else { -1.0 };
                let spot = c.body.origin_for(dish.x - side * stand);
                let spot = spot.clamp(world.left, world.right);
                c.body.walk_toward(spot, c.pace(DISH_WALK), dt)
            }
        };
        if !there {
            return Next::Stay;
        }
        face_toy(c, toy, self.book.approach.face);
        if !self.settled {
            self.settled = true;
            self.start(c, toy, Which::Settle, 0);
            return Next::Stay;
        }
        self.first_act(c, toy)
    }

    /// An act picked for where the toy is, or the finish with none.
    fn first_act(&mut self, c: &mut Creature, toy: &mut ToyOut) -> Next {
        match self.book.pick(held(toy), c.dice.unit()) {
            Some(act) => {
                let again = self.book.acts[act].repeats(c.dice.unit()) - 1;
                self.start(c, toy, Which::Act(act), again);
                Next::Stay
            }
            None => self.finish(c, toy),
        }
    }

    /// Starts `which`, to play `again` more times after: its cues at 0
    /// come with it.
    fn start(&mut self, c: &mut Creature, toy: &mut ToyOut, which: Which, again: u8) {
        if let Which::Act(i) = which
            && held(toy)
        {
            self.turn_to_room(c, &self.book.acts[i].beat);
        }
        self.serial += 1;
        self.stage = Stage::Beat {
            which,
            time: 0.0,
            again,
        };
        if let Some(beat) = self.beat() {
            for cue in beat.cues_in(-1.0, 0.0) {
                c.cue(toy, cue);
            }
        }
    }

    fn end_beat(&mut self, c: &mut Creature, toy: &mut ToyOut, which: Which, again: u8) -> Next {
        match which {
            Which::Notice => {
                self.stage = Stage::Approach(0.0);
                Next::Stay
            }
            Which::Settle => self.first_act(c, toy),
            Which::Act(i) if again > 0 => {
                self.start(c, toy, Which::Act(i), again - 1);
                Next::Stay
            }
            Which::Act(_) => {
                self.acts_left = self.acts_left.saturating_sub(1);
                let eaten = matches!(toy, ToyOut::Dish(d) if d.berries == 0 && d.hold.is_none());
                if self.acts_left == 0 || eaten {
                    return self.finish(c, toy);
                }
                if held(toy) {
                    if let Some(act) = self.book.pick(true, c.dice.unit()) {
                        let again = self.book.acts[act].repeats(c.dice.unit()) - 1;
                        self.start(c, toy, Which::Act(act), again);
                        return Next::Stay;
                    }
                    // Nothing to do with it in hand: dropped at its feet.
                    let_go(toy);
                }
                self.stage = Stage::Approach(0.0);
                Next::Stay
            }
            Which::Finish | Which::GiveUp => done(toy),
        }
    }

    /// Before `beat` lets go of the toy in its hold (a toss, a header, a
    /// kick: off the way it faces), its back to an edge close ahead.
    fn turn_to_room(&self, c: &mut Creature, beat: &Beat) {
        let lets_go = beat
            .cues
            .iter()
            .any(|cue| matches!(cue.action, Action::Release { velocity } if velocity[0] != 0.0));
        if !lets_go {
            return;
        }
        let middle = c.body.middle();
        let (left, right) = (middle - self.edges.0, self.edges.1 - middle);
        let ahead = if c.body.side.sign() > 0.0 {
            right
        } else {
            left
        };
        let behind = left + right - ahead;
        if ahead < c.meters(ROOM) && behind > ahead {
            c.body.side = Side::of(-c.body.side.sign());
        }
    }

    /// The finish, or done at once without one.
    fn finish(&mut self, c: &mut Creature, toy: &mut ToyOut) -> Next {
        if self.book.finish.is_none() {
            return done(toy);
        }
        self.start(c, toy, Which::Finish, 0);
        Next::Stay
    }

    /// The give up, or done at once without one.
    fn give_up(&mut self, c: &mut Creature, toy: &mut ToyOut) -> Next {
        if self.book.give_up.is_none() {
            return done(toy);
        }
        self.start(c, toy, Which::GiveUp, 0);
        Next::Stay
    }
}

/// The play over: it lets the toy be (it lies still and goes) and rests.
fn done(toy: &mut ToyOut) -> Next {
    let_go(toy);
    match toy {
        ToyOut::Marble(m) => m.phase = MarblePhase::Resting(0.0),
        ToyOut::Dish(d) => d.phase = DishPhase::Done(0.0),
    }
    Next::Go(Doing::Rest(Rest::for_secs(3.0)))
}

/// Lets go of whatever is in its hold: a ball drops where it is, a bite
/// is eaten.
fn let_go(toy: &mut ToyOut) {
    match toy {
        ToyOut::Marble(m) => m.hold = None,
        ToyOut::Dish(d) => d.hold = None,
    }
}

/// What a toy look plays as.
pub(crate) enum PlayKind {
    Ball,
    Dish,
}

impl crate::creature::scene::ToyLook {
    pub(crate) fn play_kind(self) -> PlayKind {
        use crate::creature::scene::ToyLook::*;
        match self {
            Bubbleberries | Crystals | Juice | WateringCan => PlayKind::Dish,
            _ => PlayKind::Ball,
        }
    }
}

/// The toy (a dish: a bite) is in its hold.
fn held(toy: &ToyOut) -> bool {
    match toy {
        ToyOut::Marble(m) => m.hold.is_some(),
        ToyOut::Dish(d) => d.hold.is_some(),
    }
}

/// Turns to the toy as `face` says.
fn face_toy(c: &mut Creature, toy: &ToyOut, face: Face) {
    let x = match toy {
        ToyOut::Marble(m) => m.x,
        ToyOut::Dish(d) => d.x,
    };
    let side = if x >= c.body.middle() { 1.0 } else { -1.0 };
    c.body.side = match face {
        Face::Toward => Side::of(side),
        Face::Away => hand_toward(side),
    };
}

impl Creature {
    /// A creature-space point (meters, as it faces right) on screen: x, and
    /// y above the floor (points).
    fn on_screen(&self, p: [f32; 3]) -> (f64, f64) {
        let origin = self.body.origin();
        let sign = self.body.side.sign();
        let ppm = self.body.ppm();
        (
            origin.x + sign * f64::from(p[0]) * ppm,
            f64::from(p[1]) * ppm,
        )
    }

    /// What `cue` does to the toy.
    fn cue(&mut self, toy: &mut ToyOut, cue: &'static Cue) {
        let hold = Some(Hold { cue, since: 0.0 });
        match toy {
            ToyOut::Marble(m) => match cue.action {
                Action::Hold { .. } => {
                    m.hold = hold;
                    (m.vx, m.vy) = (0.0, 0.0);
                    self.place(m, cue.point);
                }
                // Nothing in its hold: a ball lying at its feet where the
                // clip touches it is pushed off (a poke, a flick of a paw);
                // one elsewhere (in the air, sent off by an act before) is
                // left be.
                Action::Release { velocity } if m.hold.is_none() => {
                    if self.touches(m, cue.point) {
                        let ppm = self.body.ppm();
                        m.vx = self.body.side.sign() * f64::from(velocity[0]) * ppm;
                        m.vy = f64::from(velocity[1]) * ppm;
                    }
                }
                Action::Release { velocity } => {
                    m.hold = None;
                    self.place(m, cue.point);
                    let ppm = self.body.ppm();
                    m.vx = self.body.side.sign() * f64::from(velocity[0]) * ppm;
                    m.vy = f64::from(velocity[1]) * ppm;
                }
                Action::Eat => {}
            },
            ToyOut::Dish(d) => match cue.action {
                Action::Hold { .. } if d.hold.is_none() && d.berries > 0 => {
                    d.berries -= 1;
                    d.hold = hold;
                }
                Action::Hold { .. } => {}
                Action::Release { .. } | Action::Eat => d.hold = None,
            },
        }
    }

    /// The ball's centre at `point` (creature space).
    fn place(&self, m: &mut Marble, point: [f32; 3]) {
        let r = self.meters(MARBLE_RADIUS);
        let (x, y) = self.on_screen(point);
        m.x = x;
        m.y = (y - r).max(0.0);
    }

    /// The ball lies on the floor where `point` (creature space) is, give
    /// or take its width: what the clip touches there is the ball.
    fn touches(&self, m: &Marble, point: [f32; 3]) -> bool {
        let r = self.meters(MARBLE_RADIUS);
        let (x, _) = self.on_screen(point);
        m.y <= 0.0 && (m.x - x).abs() <= 2.0 * r
    }

    /// The ball is inside the creature's window (it draws it there).
    pub(super) fn in_window(&self, m: &Marble) -> bool {
        let fp = &self.body.footprint;
        let r = self.meters(MARBLE_RADIUS);
        let left = self.body.pos.x;
        m.x - r >= left && m.x + r <= left + fp.window.x && m.y + 2.0 * r <= fp.window.y
    }

    /// The beat it is in, for the scene, the toy in its `hold`.
    pub(super) fn scene_beat(&self, hold: Option<Hold>) -> Option<SceneBeat> {
        let Doing::Own(own) = &self.doing else {
            return None;
        };
        let Stage::Beat { time, .. } = own.stage else {
            return None;
        };
        Some(SceneBeat {
            beat: own.beat()?,
            serial: own.serial,
            time: time.max(0.0) as f32,
            hold: hold.map(|h| (h.cue, h.since as f32)),
        })
    }

    /// From now on its toys play as `plays` says (its kind's own play),
    /// the jelly's way where it says nothing.
    pub fn set_own_play(&mut self, plays: &'static crate::creature::play::Plays) {
        if !std::ptr::eq(plays, self.own_play) && matches!(self.doing, Doing::Own(_)) {
            self.go(Doing::Rest(Rest::for_secs(2.0)));
        }
        self.own_play = plays;
    }
}
