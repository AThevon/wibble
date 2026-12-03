//! The jelly's toys while they are in its hands (docs/creature.md): the dish it eats
//! from and the bubbleberry that hops into its hand, is tossed and caught in
//! its mouth (`eat_berry`'s events), and the marble it plays with
//! (`play_marble`: batted, threaded through the hole, balanced on the loop,
//! dropped). The behaviour says where the toy is ([`SceneToy`]); this places
//! it on the clip's clock, from the sockets, in creature space, for the
//! renderer to draw with the creature.
//!
//! A toy that is not held (the dish waiting, the marble rolling) is drawn by
//! its own window; the creature only looks at it.

use glam::{Quat, Vec3};

use crate::creature::frame::{DISH_SCALE, DISH_TAKE_ORDER, MARBLE_SCALE, Toy, ToyPose};
use crate::creature::play::Action;
use crate::creature::pose::socket_position;
use crate::creature::scene::{CreatureScene, SceneActivity, SceneBeat, ToyKind, ToyLook};

use super::Animator;
use super::director::Base;
use super::meta::ClipId;

/// The marble's radius and a berry's (docs/creature.md, the berry drawn
/// [`DISH_SCALE`] bigger), meters.
pub const MARBLE_RADIUS: f32 = 0.040 * MARBLE_SCALE;
pub const BERRY_RADIUS: f32 = 0.0225 * DISH_SCALE;
/// The berries' centres on the dish (`prop_dish.glb`, then [`DISH_SCALE`]),
/// bottom centre of the dish at the origin: raspberry, lime, sky.
pub const BERRY_SPOTS: [Vec3; 3] = [
    Vec3::new(0.0, 0.0367 * DISH_SCALE, -0.032 * DISH_SCALE),
    Vec3::new(
        -0.0277 * DISH_SCALE,
        0.0367 * DISH_SCALE,
        0.016 * DISH_SCALE,
    ),
    Vec3::new(0.0277 * DISH_SCALE, 0.0367 * DISH_SCALE, 0.016 * DISH_SCALE),
];
const TAKE_ORDER: [usize; 3] = DISH_TAKE_ORDER;

/// `eat_berry`, seconds: the berry hops off the dish into the hand (it
/// jumps up to meet the hand, which only dips to 0.195 m), rides in the
/// hand, is tossed (`berry_toss`, frame 23) and caught (`berry_in_mouth`,
/// frame 27).
const HOP: (f32, f32) = (0.40, 16.0 / 30.0);
const TOSS: (f32, f32) = (23.0 / 30.0, 27.0 / 30.0);
/// It shows a moment in the mouth before it is gone (two frames).
const CAUGHT: f32 = 2.0 / 30.0;

/// `play_marble`, seconds (its events): the bat, through the hole, on the
/// loop, the drop.
pub const MARBLE_BAT: f32 = 13.0 / 30.0;
pub const MARBLE_THROUGH: f32 = 24.0 / 30.0;
pub const MARBLE_ON_LOOP: f32 = 50.0 / 30.0;
pub const MARBLE_DROP: f32 = 76.0 / 30.0;

/// What the motion engine keeps of the toys between frames.
#[derive(Clone, Debug, Default)]
pub(super) struct ToyState {
    /// The berries still on the dish, while it eats.
    dish: Option<[bool; 3]>,
    /// The berry of this bite, once it has left the dish.
    bite: Option<usize>,
    /// The last eat clip time seen, to tell a new bite.
    eat_time: f32,
    /// The marble's centre last frame and its spin, creature space.
    marble: Option<(Vec3, f32)>,
    /// The play clip time last frame.
    play_time: f32,
    /// Where the eyes go: the toy, creature space.
    pub focus: Option<Vec3>,
    /// The suds bubbles left last frame (the face winces at each pop).
    pub foam_left: Option<u8>,
    /// A toy of a kind's own play, as drawn last frame.
    own: Option<OwnDrawn>,
}

/// A toy of a kind's own play as the motion engine drew it: where (its
/// centre, creature space), whether in the hold and from where it came
/// into it, what is left of the gap at a let go, its roll and its spin.
#[derive(Clone, Copy, Debug)]
struct OwnDrawn {
    centre: Vec3,
    held: bool,
    from: Vec3,
    gap: Vec3,
    let_go_at: f32,
    roll: f32,
    turn: f32,
    clock: f32,
    /// Seconds in the hold it is in, last frame.
    since: f32,
}

/// A toy taken into the hold glides there over this long (seconds).
pub const HOLD_GLIDE: f32 = 0.18;
/// Let go, the gap between where it was drawn in the hold and where the
/// behaviour throws it from closes over about this long (seconds).
pub const LET_GO_EASE: f32 = 0.08;

/// Point on the quadratic Bézier `a`, `c`, `b` at `t`.
fn bezier(a: Vec3, c: Vec3, b: Vec3, t: f32) -> Vec3 {
    let t = t.clamp(0.0, 1.0);
    let u = 1.0 - t;
    a * (u * u) + c * (2.0 * u * t) + b * (t * t)
}

/// 0 at `from`, 1 at `to`, eased in and out.
fn phase(t: f32, (from, to): (f32, f32)) -> f32 {
    let x = ((t - from) / (to - from).max(1e-4)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// 0 at `from`, 1 at `to`, straight.
fn linear(t: f32, (from, to): (f32, f32)) -> f32 {
    ((t - from) / (to - from).max(1e-4)).clamp(0.0, 1.0)
}

impl Animator {
    /// The toys drawn with the creature this frame (into `out`), and where
    /// it looks.
    pub(super) fn toy_layer(&mut self, scene: &CreatureScene, ppm: f32, out: &mut Vec<ToyPose>) {
        out.clear();
        let mirror = if scene.facing < 0.0 { -1.0 } else { 1.0 };
        let Some(toy) = scene.toy.filter(|t| t.position.is_finite()) else {
            self.toys = ToyState::default();
            return;
        };
        // The toy's bottom centre in creature space.
        let at = Vec3::new(mirror * toy.position.x / ppm, toy.position.y / ppm, 0.0);
        let clip_time = self.mixer.base.current().map_or(0.0, |track| track.time);
        let base = self.director.base;
        if let Some(beat) = toy.beat.filter(|_| toy.held) {
            self.own_toy(toy.kind, at, beat, out);
            return;
        }
        match (&mut self.toys.own, toy.beat) {
            // Flying out of its window, drawn by the toy's own: it is
            // where the behaviour says when it comes back in.
            (Some(drawn), Some(_)) => {
                drawn.centre = at + Vec3::Y * MARBLE_RADIUS;
                (drawn.held, drawn.gap, drawn.clock) = (false, Vec3::ZERO, self.clock);
            }
            _ => self.toys.own = None,
        }
        match toy.kind {
            ToyKind::Dish { berries } if toy.held && scene.activity == SceneActivity::Eating => {
                self.eat(berries, at, base, clip_time, out);
            }
            ToyKind::Marble { look } if toy.held && scene.activity == SceneActivity::Playing => {
                let t = if base == Base::Play { clip_time } else { 0.0 };
                self.play(at, t, look, out);
            }
            _ => {
                self.toys.dish = None;
                self.toys.marble = None;
                // Not in its hands: it keeps an eye on it, a little above
                // its bottom (the marble's middle, the dish's berries); on
                // the hand scrubbing its suds, while there is one.
                let pile = at + Vec3::new(0.0, 0.05, 0.45);
                let scrubbing = scene
                    .pointer
                    .filter(|_| matches!(toy.kind, ToyKind::Foam { .. }))
                    .map(|p| Vec3::new(mirror * p.x / ppm, p.y / ppm, 0.45))
                    .filter(|p| p.is_finite() && (*p - pile).truncate().length() < 0.35);
                self.toys.focus = Some(scrubbing.unwrap_or(pile));
            }
        }
    }

    /// The dish, and the berry of this bite on its way to the mouth.
    fn eat(&mut self, berries: u8, dish: Vec3, base: Base, t: f32, out: &mut Vec<ToyPose>) {
        let state = &mut self.toys;
        let left = state.dish.get_or_insert_with(|| match Toy::dish(berries) {
            Toy::Dish { berries } => berries,
            _ => [true; 3],
        });
        let eating = base == Base::Eat;
        // A melow's clip carries its own juice box from the tray to its
        // mouth (`eat_berry`, its `juice` bone): the box leaves the tray
        // as the hand takes it, and nothing hops.
        let carried = self.library.has(ClipId::SipJuice);
        let take = if carried { HOP.1 } else { HOP.0 };
        if !eating || t < state.eat_time {
            // Between bites, or a new one started: the last berry is eaten.
            state.bite = None;
        }
        state.eat_time = if eating { t } else { 0.0 };
        if eating && t >= take && t < TOSS.1 && state.bite.is_none() {
            state.bite = TAKE_ORDER.iter().copied().find(|&i| left[i]);
            if let Some(i) = state.bite {
                left[i] = false;
                // The film flashes this berry's colour (`film_flash`).
                self.berry = i;
            }
        }
        out.push(ToyPose::at(Toy::Dish { berries: *left }, dish));
        let hand = self
            .sockets
            .hand_r
            .as_ref()
            .map(|s| socket_position(&self.world, s));
        let mouth = self
            .sockets
            .mouth
            .as_ref()
            .map(|s| socket_position(&self.world, s));
        let mut focus = dish + Vec3::new(0.0, 0.05, 0.45);
        if let (Some(i), Some(hand), Some(mouth), true) =
            (state.bite, hand, mouth, eating && !carried)
        {
            // Held a little in front of the nub's tip, its bottom there.
            let held = hand + Vec3::new(0.0, 0.005, 0.035);
            let on_dish = dish + BERRY_SPOTS[i] - Vec3::Y * BERRY_RADIUS;
            let in_mouth = mouth + Vec3::new(0.0, -BERRY_RADIUS, 0.01);
            let (position, scale) = if t < HOP.1 {
                // Boing: off the dish, up over the hand, down into it.
                let k = linear(t, HOP);
                let top = held.y.max(on_dish.y) + 0.07;
                let c = Vec3::new(
                    (on_dish.x + held.x) * 0.5,
                    2.0 * top - 0.5 * (on_dish.y + held.y),
                    held.z,
                );
                let stretch = 1.0 + 0.25 * (k * std::f32::consts::PI).sin();
                (
                    bezier(on_dish, c, held, k),
                    Vec3::new(1.0 / stretch.sqrt(), stretch, 1.0 / stretch.sqrt()),
                )
            } else if t < TOSS.0 {
                // A squish as it lands in the hand.
                let k = linear(t, (HOP.1, HOP.1 + 0.12));
                let squash = 1.0 - 0.2 * (k * std::f32::consts::PI).sin();
                (
                    held,
                    Vec3::new(1.0 / squash.sqrt(), squash, 1.0 / squash.sqrt()),
                )
            } else {
                // Tossed in an arc and caught: it goes in smaller.
                let k = linear(t, TOSS);
                // A low lob under the eye, into the mouth from the side.
                let top = held.y.max(in_mouth.y) - 0.01;
                let c = Vec3::new(
                    (held.x + in_mouth.x) * 0.5,
                    2.0 * top - 0.5 * (held.y + in_mouth.y),
                    0.5 * (held.z + in_mouth.z) + 0.04,
                );
                (
                    bezier(held, c, in_mouth, k),
                    Vec3::splat(1.0 - 0.35 * k * k),
                )
            };
            if t < TOSS.1 + CAUGHT {
                let spin = Quat::from_rotation_z(-3.0 * t) * Quat::from_rotation_x(2.0 * t);
                out.push(ToyPose {
                    toy: Toy::Berry(i as u8),
                    position,
                    rotation: spin,
                    scale,
                    shadow: (1.0 - (position.y - on_dish.y) / 0.12).clamp(0.0, 1.0) * 0.6,
                });
                focus = position + Vec3::new(0.0, BERRY_RADIUS, 0.45);
            }
        }
        self.toys.focus = Some(focus);
    }

    /// Where a cue of its own play has the toy's centre: the middle of
    /// `sockets` plus `offset`, `seconds` into `clip` played alone, as it
    /// faces right (creature space; the clip's pose only, none of the
    /// engine's layers). What a build writes as the cue's `at_m`; `None`
    /// without the clip or any of the sockets.
    pub fn own_play_point(
        &self,
        clip: &str,
        seconds: f32,
        sockets: &[String],
        offset: Vec3,
    ) -> Option<Vec3> {
        let id = self.meta.find(clip).filter(|&id| self.library.has(id))?;
        let mut pose = self.rest.clone();
        self.library.sample(id, seconds, &self.rest, &mut pose);
        let world = pose.world(&self.skeleton);
        let mut sum = Vec3::ZERO;
        let mut n = 0.0;
        for name in sockets {
            if let Some(socket) = self.named_sockets.iter().find(|s| &s.name == name) {
                sum += socket_position(&world, socket);
                n += 1.0;
            }
        }
        (n > 0.0).then(|| sum / n + offset)
    }

    /// The middle of the sockets `names` (those the asset has), creature
    /// space.
    fn sockets_at(&self, names: &[String]) -> Option<Vec3> {
        let mut sum = Vec3::ZERO;
        let mut n = 0.0;
        for name in names {
            if let Some(socket) = self.named_sockets.iter().find(|s| &s.name == name) {
                sum += socket_position(&self.world, socket);
                n += 1.0;
            }
        }
        (n > 0.0).then(|| sum / n)
    }

    /// How the toy held at `names` is turned, when it is held at the toy's
    /// own bone (`socket_toy`, keyed by its clip frame by frame) by a kind
    /// whose clips turn it there (a sprig's: its watering can tipped to
    /// pour, docs/sprig.md, "Its play"; the others' bites spin as their
    /// cues say): that socket's turn, creature space.
    fn toy_turn(&self, names: &[String]) -> Option<(Quat, Vec3)> {
        let [name] = names else {
            return None;
        };
        if !self.library.has(ClipId::Bloom) {
            return None;
        }
        let socket = self
            .named_sockets
            .iter()
            .find(|s| s.name == *name && s.name == "socket_toy")?;
        let (scale, turn, _) = crate::creature::pose::socket_matrix(&self.world, socket)
            .to_scale_rotation_translation();
        (turn.is_finite() && scale.is_finite()).then(|| (turn.normalize(), scale.max(Vec3::ZERO)))
    }

    /// A toy of its kind's own play, drawn with it (`toy.held`): in its
    /// hold at the cue's sockets, or where the behaviour has it (a ball
    /// flying in its window, a dish on the floor). `at` is its bottom
    /// centre, creature space.
    fn own_toy(&mut self, kind: ToyKind, at: Vec3, beat: SceneBeat, out: &mut Vec<ToyPose>) {
        let hold = beat.hold.and_then(|(cue, since)| match &cue.action {
            Action::Hold {
                sockets,
                offset,
                spin,
            } => {
                let socket = self
                    .sockets_at(sockets)
                    .map(|p| p + Vec3::from(*offset))
                    .unwrap_or(Vec3::from(cue.point));
                Some((socket, since, *spin, self.toy_turn(sockets)))
            }
            _ => None,
        });
        match kind {
            ToyKind::Dish { berries } => {
                self.toys.own = None;
                out.push(ToyPose::at(Toy::dish(berries), at));
                let mut focus = at + Vec3::new(0.0, 0.05, 0.45);
                if let Some((socket, since, spin, turn)) = hold {
                    // The bite taken last: off its place on the dish, into
                    // the hold; held at the toy's own bone, it turns as
                    // the clip turns it (a sprig's watering can tipped to
                    // pour), else it spins as the cue says.
                    let i = TAKE_ORDER[usize::from(2 - berries.min(2))];
                    let spot = at + BERRY_SPOTS[i];
                    let centre = spot.lerp(socket, phase(since, (0.0, HOLD_GLIDE)));
                    // A sprig's cans stand on the saucer each with its
                    // spout straight out from its middle; its clips hold
                    // one as built, its spout along +x: turned back by its
                    // spot's azimuth.
                    let unturn = Quat::from_rotation_y(BERRY_SPOTS[i].z.atan2(BERRY_SPOTS[i].x));
                    out.push(ToyPose {
                        toy: Toy::Berry(i as u8),
                        position: centre - Vec3::Y * BERRY_RADIUS,
                        rotation: turn
                            .map(|(turn, _)| {
                                Quat::IDENTITY.slerp(turn * unturn, phase(since, (0.0, HOLD_GLIDE)))
                            })
                            .unwrap_or(Quat::from_rotation_y(spin * since)),
                        // Shrunk away in its mitten as its clip keys its
                        // toy bone (a sprig's can, used up, before it is
                        // eaten); a body's squash leaves it as it is.
                        scale: turn.map_or(Vec3::ONE, |(_, scale)| {
                            let shrink = scale.element_product().cbrt() / 0.95;
                            Vec3::splat(shrink.clamp(0.0, 1.0))
                        }),
                        shadow: 0.0,
                    });
                    focus = centre + Vec3::new(0.0, 0.0, 0.45);
                }
                self.toys.focus = Some(focus);
            }
            ToyKind::Marble { look } => {
                let r = MARBLE_RADIUS;
                let free = at + Vec3::Y * r;
                let clock = self.clock;
                let mut drawn = self.toys.own.unwrap_or(OwnDrawn {
                    centre: free,
                    held: false,
                    from: free,
                    gap: Vec3::ZERO,
                    let_go_at: clock,
                    roll: 0.0,
                    turn: 0.0,
                    clock,
                    since: 0.0,
                });
                let dt = (clock - drawn.clock).clamp(0.0, 0.1);
                let centre = match hold {
                    Some((socket, since, spin, _)) => {
                        // Taken into a hold, from another too (its clock
                        // starts again): it glides there from where it is.
                        if !drawn.held || since < drawn.since {
                            drawn.from = drawn.centre;
                            drawn.held = true;
                        }
                        drawn.since = since;
                        drawn.turn += spin * dt;
                        drawn.from.lerp(socket, phase(since, (0.0, HOLD_GLIDE)))
                    }
                    None => {
                        if drawn.held {
                            drawn.gap = drawn.centre - free;
                            drawn.let_go_at = clock;
                            drawn.held = false;
                        }
                        let k = (-(clock - drawn.let_go_at) / LET_GO_EASE).exp();
                        free + drawn.gap * k
                    }
                };
                // Rolling: spin with the distance travelled across the screen.
                if !drawn.held {
                    drawn.roll -= (centre.x - drawn.centre.x) / r;
                }
                drawn.centre = centre;
                drawn.clock = clock;
                self.toys.own = Some(drawn);
                out.push(ToyPose {
                    toy: Toy::Marble { look },
                    position: centre - Vec3::Y * r,
                    rotation: Quat::from_rotation_y(drawn.turn) * look.turn(drawn.roll),
                    scale: Vec3::ONE,
                    shadow: (1.0 - (centre.y - r) / 0.25).clamp(0.0, 1.0),
                });
                self.toys.focus = Some(centre + Vec3::new(0.0, 0.0, 0.45));
            }
            ToyKind::Foam { .. } => {}
        }
    }

    /// The marble on `play_marble`'s clock `t`, from where it lay (`rest`,
    /// its bottom on the ground).
    fn play(&mut self, rest: Vec3, t: f32, look: ToyLook, out: &mut Vec<ToyPose>) {
        let r = MARBLE_RADIUS;
        let start = rest + Vec3::Y * r;
        let top = self
            .sockets
            .cling_top
            .as_ref()
            .map(|s| socket_position(&self.world, s))
            .unwrap_or(Vec3::new(0.0, 0.948, 0.0));
        // Balanced on the loop, rocking a little.
        // The socket is where the loop hooks an edge: its ring stands 0.03 m
        // over it, and the marble sits on the ring.
        let on_loop = top + Vec3::new(0.008 * (t * 9.0).sin(), r + 0.026, 0.0);
        let side = if rest.x < 0.0 { -1.0 } else { 1.0 };
        let center = if t < MARBLE_BAT {
            start
        } else if t < MARBLE_THROUGH - 0.1 {
            // Batted up and round behind the body, to the hole's back door.
            let k = phase(t, (MARBLE_BAT, MARBLE_THROUGH - 0.1));
            let behind = Vec3::new(0.0, 0.31, -0.22);
            let c = Vec3::new(side * 0.30, 0.62, -0.25);
            bezier(start, c, behind, k)
        } else if t < MARBLE_THROUGH + 0.1 {
            // Through the window, toward the viewer.
            let k = linear(t, (MARBLE_THROUGH - 0.1, MARBLE_THROUGH + 0.1));
            Vec3::new(0.0, 0.31, -0.22 + 0.44 * k)
        } else if t < MARBLE_ON_LOOP {
            // Out the front, a hop up past its face and onto the loop.
            let k = phase(t, (MARBLE_THROUGH + 0.1, MARBLE_ON_LOOP));
            let out_front = Vec3::new(0.0, 0.31, 0.22);
            let c = Vec3::new(-side * 0.22, 1.45, 0.16);
            bezier(out_front, c, on_loop, k)
        } else if t < MARBLE_DROP {
            on_loop
        } else {
            // Dropped, until the behaviour takes it: off the loop and down.
            let f = t - MARBLE_DROP;
            let g = crate::creature::physics::GRAVITY as f32;
            Vec3::new(on_loop.x, (on_loop.y - 0.5 * g * f * f).max(r), 0.0)
        };
        // Rolling: spin with the distance travelled across the screen.
        let (last, mut spin) = self.toys.marble.unwrap_or((center, 0.0));
        if t >= self.toys.play_time {
            spin -= (center.x - last.x) / r;
        }
        self.toys.play_time = t;
        self.toys.marble = Some((center, spin));
        // In front of the body it reads nearer: a touch bigger.
        let near = 1.0 + 0.5 * center.z.max(0.0);
        out.push(ToyPose {
            toy: Toy::Marble { look },
            // Its bottom: the renderer turns it about its centre.
            position: center - Vec3::Y * r * near,
            rotation: look.turn(spin),
            scale: Vec3::splat(near),
            shadow: (1.0 - (center.y - r) / 0.25).clamp(0.0, 1.0),
        });
        self.toys.focus = Some(center + Vec3::new(0.0, 0.0, 0.45));
    }
}
