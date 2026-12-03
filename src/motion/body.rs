//! The procedural layers over the clips (docs/creature.md), in the order the
//! animator runs them: the scene read into creature terms, the root (yaw,
//! hops, pendulum), the body (breathing, the idle's life, squash, the look,
//! fidgets and reactions without a clip), the springs, the feet, the
//! antenna, the face and the film, then what the frame emits (particles,
//! ripples, the shadow) and the in-plane spin.

use std::f32::consts::{PI, TAU};

use glam::{Mat4, Quat, Vec2, Vec3};

use crate::creature::face::{EyeShape, FilmMode, MouthShape, eye_shape, mouth_shape};
use crate::creature::frame::{FilmState, ParticleKind, ShadowParams};
use crate::creature::pose::socket_position;
use crate::creature::reaction::Reaction;
use crate::creature::scene::{Antic, ClingSide, CreatureScene, SceneActivity, ToyKind};

use super::director::{self, Base, Cue, Fidget, Rest};
use super::film::FilmInput;
use super::look::{LookInput, LookOutput};
use super::meta::{ClipId, DANCE_BEAT_FRAMES, DANCE_PHRASE_BEATS, Event, Layers};
use super::rig::{self, Rig, arc};
use super::{Animator, STRUM_NOTE_GAP, Seen};

/// The glyph that marks a puff of the floor's own dust where a furry
/// kind's dust would be tufts of its fur (its skid: `render::particles`).
const GROUND_DUST: char = '\u{2591}';
/// The proud bubble's start (m/s, creature axes): sideways out of the hole
/// toward its left, then up (see `render::particles`).
const PROUD_BUBBLE_VELOCITY: Vec3 = Vec3::new(1.3, 1.6, 0.15);
/// The blush it always wears (ctrl_fx.x): its cheeks read at 150 pt.
const REST_BLUSH: f32 = 0.35;
const DEG: f32 = PI / 180.0;
/// Travel yaw into the walk, at most 25 degrees (docs/creature.md).
const TRAVEL_YAW: f32 = 25.0 * DEG;
/// A snore's z starts no lower than this (m up from the floor): over a
/// tiggy curled up asleep (docs/tiggy.md).
const SNORE_OVER: f32 = 0.72;
/// What a sprig's bits of dust are (docs/sprig.md), the glyph the
/// renderer knows them by (`render::particles::POLLEN`...): its pollen, a crumb
/// of its soil, a seed off its dandelion, a petal off its bloom.
const POLLEN: char = '\u{273F}';
const CRUMB: char = '\u{25AA}';
const SEED: char = '\u{2733}';
const PETAL: char = '\u{2740}';
/// A sprig's watering can (docs/sprig.md, "Its play"): its drops leave the
/// rose this fast along its spout (meters a second), lifted this much more
/// when the spout points up.
const POUR_SPEED: f32 = 0.55;
const POUR_LIFT: f32 = 0.75;
/// The cog's height over the body's bottom (0.310 - 0.083 m).
const COG_OVER_BOTTOM: f32 = 0.227;
/// How much of the head's turn a creature without a crown gives its whole
/// body (a caillou turns its stone a few degrees, its eyes the rest).
const HEADLESS_LOOK: f32 = 0.35;
const HOLE_CENTER: Vec3 = Vec3::new(0.0, 0.31, 0.0);
const HOLE_RADIUS: f32 = 0.125;
/// The pointer this close to the hole's centre went through it.
const HOOP_CATCH: f32 = HOLE_RADIUS * 1.4;
/// Steps of the springs, at most.
const STEP: f32 = 1.0 / 240.0;
/// How far the antenna's mesh reaches past each chain point (meters): the
/// stem's radius, then the loop's ring (major 0.040 plus minor 0.012
/// radius, docs/creature.md) on each side of the loop bone.
/// The swing hung from the loop: the throw's kick (rad/s), the paddling's
/// rate (Hz) and the widest it goes (rad), where the body's sides stay
/// inside the window (half of it is 0.6 m, the hook 0.948 m up).
const HANG_KICK: f32 = 1.4;
/// A rigid body's rock on a change of speed: radians a second per m/s of
/// change, at most `HEAVE_KICK`, never past `HEAVE_MAX` radians.
const HEAVE_GAIN: f32 = 6.0;
const HEAVE_KICK: f32 = 1.1;
const HEAVE_MAX: f32 = 0.12;
const HANG_PADDLE_HZ: f32 = 0.45;
const HANG_MAX: f32 = 0.35;
/// The meeting ring: two bursts (seconds into the knock) of side kicks at
/// this many a second.
const RING_BURSTS: [(f32, f32); 2] = [(0.1, 0.4), (0.55, 0.85)];
const RING_RATE: f32 = 16.0;
const ANTENNA_THICKNESS: [f32; 4] = [0.015, 0.015, 0.052, 0.052];
/// Bubbleberry colours (docs/creature.md), linear RGB.
const BERRIES: [[f32; 3]; 3] = [
    [1.0, 0.107, 0.254],
    [0.479, 0.871, 0.067],
    [0.159, 0.578, 1.0],
];

/// The scene in creature terms, this frame.
pub(super) struct Ctx {
    pub ppm: f32,
    /// -1 facing left (drawn mirrored), else 1.
    pub mirror: f32,
    /// The origin, screen meters.
    pub pos: Vec2,
    /// Measured from the origin's moves, screen m/s (a drag included).
    pub vel: Vec2,
    /// The behaviour's velocity, screen m/s.
    pub scene_vel: Vec2,
    pub in_air: bool,
    pub grounded: bool,
    pub landed: Option<f32>,
    pub teleport: bool,
    /// The pointer, creature space (on the screen's plane, in front).
    pub pointer: Option<Vec3>,
    pub pointer_screen: Option<Vec2>,
    pub pointer_speed: f32,
    pub talking: bool,
    /// The behaviour's facing, -1 .. 1.
    pub facing: f32,
}

/// A foot held on the floor where it stands (`Animator::plant_feet`): the
/// screen point it is held at, how far its foot is from its clip's, how
/// fast that has been changing, and a step under way to catch up with it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct FootHold {
    /// Held: its x on the screen (meters), its depth, the facing it was
    /// held under.
    at: Option<(f32, f32, f32)>,
    /// Where the foot is from where its clip has it (creature meters):
    /// held, kept while it stands, eased back onto the clip in the air.
    drift: Vec3,
    /// How fast the hold moved it off its clip while flat (creature m/s):
    /// the travel against the ground its clips go over. Kept up while the
    /// clip rolls the shoe onto its heel or its toe.
    rate: Vec3,
    /// A step to catch up with its clip, lifted off the floor: the drift
    /// it started from and the seconds into it.
    stepping: Option<(Vec3, f32)>,
    /// Where it stood on the floor last frame, held or not: its x on the
    /// screen, its depth, the facing (a foot put down from there stays
    /// there, the body's first move off it included).
    seen: Option<(f32, f32, f32)>,
    /// Its x on the screen last frame and the facing, and how far it is
    /// lifted off the floor as it moves along it (m).
    last: Option<(f32, f32)>,
    skim: f32,
    /// `rate` was measured on this stance; the foot was not held last
    /// frame.
    measured: bool,
    loose: bool,
    /// A tiggy's foot let go of on its way onto all fours, lifted: the
    /// drift it left the floor with and the seconds since, eased out over
    /// [`LET_GO_FOURS`] as it swings.
    let_go: Option<(Vec3, f32)>,
}

/// The clip's foot is flat on the floor this near its rest height (m), and
/// still on it, rolling onto its heel or its toe, this near.
const HOLD_FLAT: f32 = 0.0015;
const HOLD_FLOOR: f32 = 0.012;
/// A tiggy's foot is still on the floor this near it: its crouch and its
/// gallop's braced frames, blended, lift a foot a touch off it, and its
/// drop's push-off lifts it straight up first.
const HOLD_FLOOR_FOURS: f32 = 0.02;
/// A held foot this far from its clip's (m) steps after it, over
/// `STEP_TIME` (s), lifted `STEP_LIFT` (m) at the top: a leg is never
/// dragged along the floor.
const HOLD_MOST: f32 = 0.07;
/// A melow's stop holds its front foot further off its clip's: stopped
/// mid-step, that foot stands as far behind the stop's as the walk had
/// gone on over it, and its own shift in steps it from there.
const HOLD_MOST_STOP: f32 = 0.1;
/// A tiggy's foot held as it drops onto all fours stands further off its
/// clip's: the body sets off at its gallop's pace over it from the first
/// frame (some 0.06 m off at a hunt's pace, 0.1 at a roll's).
const HOLD_MOST_FOURS: f32 = 0.15;
/// Seconds a tiggy's foot held on its way onto all fours takes to swing
/// back onto its clip once lifted, eased in and out: it leaves the floor
/// as it stood on it (a let-go at once would kick it forward).
const LET_GO_FOURS: f32 = 0.2;
/// How fast a tiggy's body held back off its travel follows its held
/// feet (rad/s, critically damped): it gets going over a few frames, its
/// legs taking the rest.
const BODY_LAG_RATE: f32 = 20.0;
/// How far (creature meters, along its travel) a tiggy's hind leg is ever
/// drawn off its body as its foot is held back or its body is: ahead, as
/// far as its belly hides its hip; behind, hardly at all (its drop's
/// push-off already has the leg stretched back as far as it goes). The
/// body held back is kept within these of both its feet, and a foot held
/// further off its other foot than both together steps after its clip
/// from that far: a leg never stands off on its own.
const LEG_AHEAD_FOURS: f32 = 0.035;
const LEG_BEHIND_FOURS: f32 = 0.006;
/// How much further off them the body easing toward where its feet let
/// it be may be (m).
const LEG_SLACK_FOURS: f32 = 0.02;
const STEP_TIME: f32 = 0.16;
/// A tiggy's foot steps higher (m): off the floor from its first frame.
const STEP_LIFT_FOURS: f32 = 0.03;
const STEP_LIFT: f32 = 0.022;
/// A foot let go of on the floor, its hold over (it stopped), steps back
/// under its clip when this far from it (m); nearer it stays where it is
/// until a clip lifts it.
const HOLD_SETTLE: f32 = 0.018;
/// A foot let go of eases back onto its clip with this time constant (s),
/// once its clip lifts it.
const HOLD_EASE: f32 = 0.07;
/// Stopping, over its step's swing: a foot held off its clip's shifts
/// from where it stood to where its clip sets it down, not out to its
/// clip's swing first and back.
const HOLD_EASE_STOP: f32 = 0.16;
/// A foot near the floor moving along it faster than a shoe rolls (m/s on
/// the screen, creature meters) is lifted clear of it, this much higher
/// for each m/s faster (s), up to `SKIM_LIFT` (m), with this time constant
/// (s): two clips crossfading, a foot on its way to its place steps there.
const SKIM_SPEED: f32 = 0.1;
const SKIM_GAIN: f32 = 0.06;
const SKIM_LIFT: f32 = 0.024;
const SKIM_EASE: f32 = 0.035;

impl FootHold {
    /// The offset to add to the clip's foot `target` (creature space) this
    /// frame: held where it was put down while its clip has it flat on the
    /// floor; while the clip rolls it onto its heel or its toe (the ankle
    /// goes round the sole), moved off it as fast as it was while flat
    /// (the ground goes on going by as it did); kept where it stands once
    /// the hold is over, until a clip lifts it; eased back onto the clip
    /// in the air. A foot that would be dragged steps instead.
    /// A tiggy's foot on its way onto all fours (`fours`) is held wherever
    /// its clip has it on the floor, its heel up or not, and let go as soon
    /// as its clip lifts it off.
    fn step(
        &mut self,
        target: Vec3,
        rest_y: f32,
        (hold, stopping, fours): (bool, bool, bool),
        ctx: &Ctx,
        dt: f32,
    ) -> Vec3 {
        let dt = dt.max(0.0);
        if !fours {
            self.let_go = None;
        }
        if let Some((from, time)) = self.stepping {
            let time = time + dt;
            let u = (time / STEP_TIME).min(1.0);
            self.drift = from * (1.0 - smooth(u));
            self.at = None;
            self.rate = Vec3::ZERO;
            self.measured = false;
            self.stepping = (u < 1.0).then_some((from, time));
            let lift = if fours { STEP_LIFT_FOURS } else { STEP_LIFT };
            return self.drift + Vec3::Y * (lift * (PI * u).sin());
        }
        let floor = if fours { HOLD_FLOOR_FOURS } else { HOLD_FLOOR };
        let down = target.y < rest_y + floor;
        // Flat, or on the floor where it stood with nothing yet to tell
        // how fast the ground goes by its clips (the first frames of a
        // stroll out of a stand): held as it is.
        let pinned = down && !self.measured && (self.at.is_some() || self.loose);
        // Stopping, the ground no longer goes by: a foot down stays put,
        // rolled on its heel or its toe or not (its stop fading in over
        // its walk tilts it a touch).
        let flat = hold && (target.y < rest_y + HOLD_FLAT || pinned || (stopping || fours) && down);
        let most = if fours {
            HOLD_MOST_FOURS
        } else if stopping {
            HOLD_MOST_STOP
        } else {
            HOLD_MOST
        };
        self.loose = false;
        if flat {
            let screen = ctx.pos.x + ctx.mirror * target.x;
            let (at, kept) = match (self.at, self.seen) {
                (Some((x, z, mirror)), _) if mirror == ctx.mirror => ((x, z, mirror), true),
                // On the floor already (out of a clip that does not hold
                // it, or off its heel): held where it stood last frame.
                (None, Some((x, z, mirror))) if mirror == ctx.mirror => ((x, z, mirror), false),
                // Put down (or turned round): held where it is, the drift
                // it still had kept.
                _ => (
                    (
                        screen + ctx.mirror * self.drift.x,
                        target.z + self.drift.z,
                        ctx.mirror,
                    ),
                    false,
                ),
            };
            let x = (at.0 - ctx.pos.x) * ctx.mirror;
            let drift = Vec3::new(x - target.x, 0.0, at.1 - target.z);
            if drift.length() > most {
                return self.step_off(drift);
            }
            if kept && dt > 0.0 {
                self.rate = (drift - self.drift) / dt;
                self.measured = true;
            }
            self.at = Some(at);
            self.drift = drift;
            self.let_go = None;
            return drift;
        }
        self.at = None;
        if down {
            if hold {
                self.drift += self.rate * dt;
                if self.drift.length() > most {
                    return self.step_off(self.drift);
                }
            } else if self.drift.length() > HOLD_SETTLE {
                return self.step_off(self.drift);
            }
            return self.drift;
        }
        self.rate = Vec3::ZERO;
        self.measured = false;
        if fours {
            let (from, time) = match self.let_go {
                Some((from, time)) => (from, time + dt),
                None => (self.drift, 0.0),
            };
            let u = (time / LET_GO_FOURS).min(1.0);
            self.drift = from * (1.0 - smooth(u));
            self.let_go = (u < 1.0).then_some((from, time));
            return self.drift;
        }
        let ease = if stopping { HOLD_EASE_STOP } else { HOLD_EASE };
        self.drift *= (-dt / ease).exp();
        if self.drift.length() < 1e-4 {
            self.drift = Vec3::ZERO;
        }
        self.drift
    }

    /// Where the foot stands this frame, `planted` (creature space) on the
    /// floor (within `floor` of it) or not.
    fn saw(&mut self, planted: Vec3, rest_y: f32, floor: f32, ctx: &Ctx) {
        self.seen = (planted.y < rest_y + floor && !ctx.teleport && ctx.grounded).then_some((
            ctx.pos.x + ctx.mirror * planted.x,
            planted.z,
            ctx.mirror,
        ));
    }

    /// How high the foot at `planted` (creature space) must be off the
    /// floor (`rest_y`, its ankle's) as it moves along it this frame.
    fn clear(&mut self, planted: Vec3, rest_y: f32, blending: bool, ctx: &Ctx, dt: f32) -> f32 {
        let screen = ctx.pos.x + ctx.mirror * planted.x;
        let speed = match self.last {
            Some((x, mirror)) if mirror == ctx.mirror && dt > 0.0 && !ctx.teleport => {
                (screen - x).abs() / dt
            }
            _ => 0.0,
        };
        self.last = Some((screen, ctx.mirror));
        // A clip on its own rolls its shoes on their soles: trusted.
        let near = blending && planted.y < rest_y + SKIM_LIFT + HOLD_FLOOR;
        let want = if near {
            ((speed - SKIM_SPEED) * SKIM_GAIN).clamp(0.0, SKIM_LIFT)
        } else {
            0.0
        };
        self.skim += (want - self.skim) * (1.0 - (-dt.max(0.0) / SKIM_EASE).exp());
        rest_y + self.skim
    }

    /// Lifts the foot into a step onto its clip, from `drift` off it (where
    /// it stands this frame).
    fn step_off(&mut self, drift: Vec3) -> Vec3 {
        self.stepping = Some((drift, 0.0));
        self.drift = drift;
        self.at = None;
        self.rate = Vec3::ZERO;
        self.measured = false;
        drift
    }

    /// Turned round (the model now drawn mirrored), a foot held where it
    /// stood is now drawn where its other foot was (the mirror swaps a
    /// body's sides): each takes the other's hold, so the feet stay put on
    /// the desktop.
    fn swap_on_turn(holds: &mut [FootHold; 2], mirror: f32) {
        // Held, or stepping (its x on the screen last frame).
        let turned = |h: &FootHold| {
            h.at.map(|a| a.2)
                .or(h.stepping.and(h.last.map(|l| l.1)))
                .is_some_and(|m| m != mirror)
        };
        if !(turned(&holds[0]) || turned(&holds[1])) {
            return;
        }
        holds.swap(0, 1);
        for h in holds.iter_mut() {
            h.at = h.at.map(|(x, z, _)| (x, z, mirror));
            h.seen = h.seen.map(|(x, z, _)| (x, z, mirror));
            h.last = h.last.map(|(x, _)| (x, mirror));
            h.drift.x = -h.drift.x;
            for (from, _) in [&mut h.let_go, &mut h.stepping].into_iter().flatten() {
                from.x = -from.x;
            }
            h.rate = Vec3::ZERO;
            h.measured = false;
        }
    }

    /// Nothing held, kept or under way.
    fn idle(&self) -> bool {
        self.drift == Vec3::ZERO
            && self.stepping.is_none()
            && self.let_go.is_none()
            && self.skim < 1e-4
    }
}

/// How much each procedural layer is on, from the clips playing.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct LayerWeights {
    pub l: f32,
    pub s: f32,
    pub q: f32,
    pub f: f32,
    pub b: f32,
    pub m: f32,
    pub r: f32,
}

/// A real arm's hand this near its glasses (m, from 5 cm along the hand to
/// the bridge) holds on there, past the far one it lags as a nub does.
/// It takes hold and lets go over about this long (s): a hand swung past
/// its glasses never jerks.
const GRIP_NEAR: f32 = 0.08;
const GRIP_FAR: f32 = 0.16;
const GRIP_EASE: f32 = 0.3;

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How much longer the stem gets when it hangs by its loop (1.8 times).
const HANG_STRETCH: f32 = 0.8;
/// The stem from the crown to the loop, meters (docs/creature.md).
const STEM_LENGTH: f32 = 0.151;
/// How long after a catch starts the film it kept taut still holds: what
/// it catches goes through it then (`ui::held`'s flight into a belly).
const FILM_CAUGHT: f32 = 0.4;

/// A remark said (`Reaction::Remark`): it glances up at the bubble over
/// its head (a point in creature space), then nods twice between these
/// times (seconds), at most this far forward.
const REMARK_BUBBLE: Vec3 = Vec3::new(0.1, 1.15, 0.3);
const REMARK_NOD: (f32, f32) = (0.6, 1.2);
const REMARK_NOD_ANGLE: f32 = 8.0 * DEG;

/// Where the footprint's ceiling is over the origin (`Footprint::ceiling`,
/// the jelly's loop), meters: the top edge it hangs from.
const CEILING_HOOK: f32 = 0.948;

/// A dance beat at speed 1, seconds (`meta::DANCE_BEAT_FRAMES` at 30 a
/// second), and the phrase the spin comes back on, beats.
const DANCE_BEAT: f32 = DANCE_BEAT_FRAMES as f32 / 30.0;
const PHRASE: f32 = DANCE_PHRASE_BEATS as f32;

/// The dance's spin over its 16 beats: where it winds up, where the turn
/// starts and where it is round, and whether the turn eases in and out
/// (`smooth`) or whips round and springs past.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DanceSpin {
    windup: f32,
    turn: f32,
    round: f32,
    smooth: bool,
}

/// The jelly's: a half beat back, the turn on the last beat with a springy
/// overshoot.
const JELLY_SPIN: DanceSpin = DanceSpin {
    windup: 14.5,
    turn: 15.0,
    round: 16.0,
    smooth: false,
};

/// A stone's: a slow beat leaning back, a heavy turn over a beat and a
/// half (0.75 s at 120 bpm), a half beat to settle.
const STONE_SPIN: DanceSpin = DanceSpin {
    windup: 13.0,
    turn: 14.0,
    round: 15.5,
    smooth: true,
};

/// A melow's (it has `slow_dance`): a half beat leaning back, then let
/// round slowly over nearly two beats, eased in and out, never fast
/// (docs/melow.md, "Its dance").
const LAZY_SPIN: DanceSpin = DanceSpin {
    windup: 13.5,
    turn: 14.0,
    round: 15.75,
    smooth: true,
};

/// A plant's (it leans to the light): a short wind-up, then the gust takes
/// it round over a beat and a bit, eased in and out, settled before the
/// phrase ends: no whip (docs/sprig.md, "Its dance").
const GUST_SPIN: DanceSpin = DanceSpin {
    windup: 14.3,
    turn: 14.7,
    round: 15.9,
    smooth: true,
};

/// The spin is rare: once a dance at most (`spun`: this one had it), never
/// in its first phrase (the groove settles first), and no sooner than this
/// after the last one, a dance before (seconds).
pub(super) const SPIN_COOLDOWN: f32 = 180.0;

/// Whether the phrase numbered `phrase` (0 the first of this dance) ends in
/// the spin, at `clock` seconds, the last spin at `last`.
pub(super) fn spins_in(phrase: f32, spun: bool, clock: f32, last: Option<f32>) -> bool {
    !spun && phrase >= 1.0 && last.is_none_or(|at| clock - at >= SPIN_COOLDOWN)
}

/// How far over the floor the body passes in the middle of its spin, at
/// the least (meters): a hop, never a roll along the floor.
const SPIN_CLEAR: f32 = 0.03;
/// The hop's least height over the line from take-off to landing (meters),
/// so even a round body leaves the floor, and its most.
const SPIN_HOP_MIN: f32 = 0.05;
const SPIN_HOP_MAX: f32 = 0.6;

/// Where the spin's hop lands (beats into its phrase): the first moment it
/// is round, a whole turn; the overshoot and the settle are on its feet.
pub(super) fn spin_land(spin: DanceSpin) -> f32 {
    let steps = 240;
    for i in 1..=steps {
        let bar = spin.turn + (spin.round - spin.turn) * i as f32 / steps as f32;
        if dance_turns(bar, spin) >= 1.0 {
            return bar;
        }
    }
    spin.round
}

/// The spin's hop at `p` (0 the take-off on the turn's beat, 1 the landing
/// as it comes round): a ballistic arc from the lift it leaves with (`from`)
/// to the lift it lands with (`to`), `high` over the line between them.
pub(super) fn spin_hop(p: f32, from: f32, to: f32, high: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    from + (to - from) * p + high * 4.0 * p * (1.0 - p)
}

/// The hop's height for a spin whose body needs `support(p)` under it at
/// `p` (its lowest point's lift, turned): the least arc that keeps the body
/// [`SPIN_CLEAR`] over the floor all the way, sampled.
pub(super) fn hop_height(from: f32, to: f32, support: impl Fn(f32) -> f32) -> f32 {
    let mut high = SPIN_HOP_MIN;
    for i in 1..48 {
        let p = i as f32 / 48.0;
        let arc = 4.0 * p * (1.0 - p);
        let line = from + (to - from) * p;
        let needed = support(p) + SPIN_CLEAR * arc;
        if needed.is_finite() {
            high = high.max((needed - line) / arc);
        }
    }
    high.min(SPIN_HOP_MAX)
}

/// The dance spin's angle in turns at `bar` (0 to 16 beats): a small turn
/// back (the anticipation), then the whole turn forward, overshooting a
/// little and settling. A smooth turn (a stone's, a melow's, a plant's)
/// eases in and out and overshoots barely, settling by the bar's end.
fn dance_turns(bar: f32, spin: DanceSpin) -> f32 {
    const BACK: f32 = 0.08;
    if bar < spin.windup {
        0.0
    } else if bar < spin.turn {
        -BACK * smooth((bar - spin.windup) / (spin.turn - spin.windup))
    } else if spin.smooth {
        const OVER: f32 = 0.03;
        if bar < spin.round {
            let x = (bar - spin.turn) / (spin.round - spin.turn);
            // Smootherstep: slow to get going, slow to stop.
            let eased = x * x * x * (x * (x * 6.0 - 15.0) + 10.0);
            -BACK + (1.0 + OVER + BACK) * eased
        } else {
            let x = ((bar - spin.round) / (16.0 - spin.round)).clamp(0.0, 1.0);
            1.0 + OVER * (1.0 - smooth(x))
        }
    } else {
        // Ease out with a little overshoot (back easing).
        let x = (bar - spin.turn).clamp(0.0, 1.0) - 1.0;
        let (c1, c3) = (1.1, 2.1);
        let eased = 1.0 + c3 * x * x * x + c1 * x * x;
        -BACK + (1.0 + BACK) * eased
    }
}

/// A dared touch (`dare_touch`, 72 frames): where a mitten stretched up and
/// out reaches without a step (meters toward the pointer from the origin),
/// the most it steps closer, and its frames: the brave hop closer, the
/// reach, the tap, and the startled hop back.
const DARE_REACH: f32 = 0.36;
const DARE_STEP_MAX: f32 = 0.22;
const DARE_HOP: (f32, f32) = (17.0, 23.0);
const DARE_BACK: (f32, f32) = (41.0, 47.0);
const DARE_AIM: (f32, f32) = (24.0, 36.0);
const DARE_TAP: f32 = 40.0;

/// Where the idle's weight is at `t` seconds, -1 to 1: over to one side for
/// 6 to 10 s, a second's move over, now and then in the middle.
fn weight_shift(t: f32) -> f32 {
    // Two slow sines out of step make the holds uneven; tanh squares them
    // into holds with soft moves between.
    let wave = (t * TAU / 16.0).sin() + 0.45 * (t * TAU / 37.0 + 1.1).sin();
    (2.5 * wave).tanh()
}

/// 0 -> 1 -> 0 over `length`, easing in and out over `edge`.
fn envelope(t: f32, length: f32, edge: f32) -> f32 {
    if !(0.0..length).contains(&t) {
        return 0.0;
    }
    smooth(t / edge).min(smooth((length - t) / edge))
}

fn rot_of(m: &Mat4) -> Quat {
    let (_, r, _) = m.to_scale_rotation_translation();
    if r.is_finite() && r.length_squared() > 1e-8 {
        r.normalize()
    } else {
        Quat::IDENTITY
    }
}

/// A turn round, seconds from its start: three frames down into a crouch,
/// the take-off (the facing flips in the air), the landing settled.
const TURN_TAKEOFF: f32 = 0.1;
const TURN_LENGTH: f32 = 0.5;
/// The turn's hop: about 5 pt high at size 1.
const TURN_HOP: f32 = 0.033;

/// How high the turn's hop is `t` seconds in, meters.
fn turn_hop(t: f32) -> f32 {
    let air = (t - TURN_TAKEOFF) / 0.24;
    if (0.0..1.0).contains(&air) {
        TURN_HOP * (PI * air).sin()
    } else {
        0.0
    }
}

/// The turn's squash `t` seconds in: down to 0.94 in the crouch, a 1.04
/// stretch in the air, a little squash on landing.
fn turn_squash(t: f32) -> f32 {
    const KEYS: [(f32, f32); 7] = [
        (0.0, 1.0),
        (TURN_TAKEOFF, 0.94),
        (0.2, 1.04),
        (0.27, 1.02),
        (0.34, 0.99),
        (0.38, 0.97),
        (0.47, 1.0),
    ];
    for pair in KEYS.windows(2) {
        let ((t0, a), (t1, b)) = (pair[0], pair[1]);
        if t < t1 {
            return a + (b - a) * smooth((t - t0) / (t1 - t0));
        }
    }
    1.0
}

/// A wince at a popped suds bubble, seconds.
const WINCE_SECONDS: f32 = 0.3;
/// The "coucou" of its return from hiding: eyes "^" and an open smile on
/// the way up and as it lands ([`COUCOU_HAPPY`] seconds), then its eyes
/// open on you, still smiling, until its ta-da (or [`COUCOU_SECONDS`]).
const COUCOU_HAPPY: f32 = 0.95;
const COUCOU_SECONDS: f32 = 2.2;
/// A melow's mouth that long wider (`ctrl_mouth.z`): its grin under its
/// glasses slid down its nose (`shades`).
const COUCOU_GRIN: f32 = 0.7;

/// `q` keeping all its turn about the view axis (z) and at most `tilt` of
/// the rest (a swing about an axis in the screen's plane).
fn facing(q: Quat, tilt: f32) -> Quat {
    let q = if q.w < 0.0 { -q } else { q };
    let twist = Quat::from_xyzw(0.0, 0.0, q.z, q.w);
    if twist.length_squared() < 1e-10 {
        return limit(q, tilt, 1.0);
    }
    let twist = twist.normalize();
    let swing = (q * twist.inverse()).normalize();
    limit(swing, tilt, 1.0) * twist
}

/// `q` with its angle capped at `max`, `w` of the way from identity.
fn limit(q: Quat, max: f32, w: f32) -> Quat {
    let q = if q.w < 0.0 { -q } else { q };
    let (axis, angle) = q.to_axis_angle();
    let angle = angle.min(max) * w.clamp(0.0, 1.0);
    if !axis.is_finite() || angle.abs() < 1e-7 {
        return Quat::IDENTITY;
    }
    Quat::from_axis_angle(axis, angle)
}

/// Adds the layers of `tracks`, weighted, scaled by `scale`; false when the
/// tracks weigh nothing.
fn accumulate(
    acc: &mut [f32; 8],
    library: &super::mixer::Library,
    tracks: &[super::mixer::Track],
    scale: f32,
) -> bool {
    let bits = [
        Layers::L,
        Layers::S,
        Layers::Q,
        Layers::F,
        Layers::B,
        Layers::M,
        Layers::P,
        Layers::R,
    ];
    let total: f32 = tracks.iter().map(|t| t.eased()).sum();
    if total <= 0.0 {
        return false;
    }
    for t in tracks {
        let layers = library.info(t.clip).layers;
        for (a, bit) in acc.iter_mut().zip(bits) {
            if layers.has(bit) {
                *a += t.eased() / total * scale;
            }
        }
    }
    true
}

fn head(world: &[Mat4], bone: Option<usize>) -> Option<Vec3> {
    Rig::head(world, bone)
}

impl Animator {
    /// The scene in creature terms, and what changed since the last frame.
    pub(super) fn read_scene(&mut self, scene: &CreatureScene, ppm: f32, dt: f32) -> Ctx {
        let mirror = if scene.facing < 0.0 { -1.0 } else { 1.0 };
        let finite = |v: Vec2| if v.is_finite() { v } else { Vec2::ZERO };
        let pos = finite(scene.position) / ppm;
        let scene_vel = finite(scene.velocity) / ppm;
        if scene.activity != self.activity {
            self.previous = self.activity;
            self.activity = scene.activity;
        }
        let airborne = scene.position.y > 0.5;
        let in_air = airborne || scene.activity == SceneActivity::Falling;
        let (vel, teleport) = match self.seen {
            Some(seen) if dt > 0.0 => {
                let step = pos - seen.position;
                if step.length() > 1.0 + scene_vel.length() * dt * 2.0 {
                    (scene_vel, true)
                } else {
                    (step / dt, false)
                }
            }
            Some(_) => (scene_vel, false),
            None => (scene_vel, true),
        };
        let hanging = matches!(
            scene.activity,
            SceneActivity::Held | SceneActivity::Clinging
        );
        let grounded = !in_air && !hanging;
        let landed = match self.seen {
            Some(seen) if seen.in_air && grounded => Some(self.fall_speed),
            _ => None,
        };
        if scene.activity == SceneActivity::Falling {
            self.fall_speed = (-scene_vel.y).max(-vel.y).max(0.0);
        } else if grounded {
            self.fall_speed = 0.0;
        }
        let pointer_screen = scene
            .pointer
            .filter(|p| p.is_finite())
            .map(|p| pos + p / ppm);
        let pointer = scene
            .pointer
            .filter(|p| p.is_finite())
            .map(|p| Vec3::new(mirror * p.x / ppm, p.y / ppm, 0.45));
        let raw = match (pointer_screen, self.seen.and_then(|s| s.pointer)) {
            (Some(now), Some(was)) if dt > 0.0 && !teleport => (now - was) / dt,
            _ => Vec2::ZERO,
        };
        let follow = 1.0 - (-dt / 0.08).exp();
        self.pointer_velocity += (raw - self.pointer_velocity) * follow;
        if !self.pointer_velocity.is_finite() || pointer_screen.is_none() {
            self.pointer_velocity = Vec2::ZERO;
        }
        if let Some(t) = &mut self.turn {
            *t += dt;
            if *t > TURN_LENGTH {
                self.turn = None;
            }
        }
        // A turn round starts as the facing leaves its side: the eyes go
        // first, it crouches, hops and turns in the air (docs/creature.md).
        let facing = if scene.facing.is_finite() {
            scene.facing
        } else {
            mirror
        };
        if let Some(seen) = self.seen
            && !teleport
            && seen.facing.abs() > 0.999
            && (facing - seen.facing) * seen.facing < -1e-4
        {
            self.turn = Some(0.0);
            self.turn_to = -seen.facing.signum();
        }
        if let Some(seen) = self.seen
            && seen.mirror != mirror
            && !teleport
        {
            if self.turn.is_none() {
                // Flipped at once: as if half way through the turn.
                self.turn = Some(TURN_TAKEOFF);
                self.turn_to = mirror;
            }
            self.mirror_springs(pos.x);
        }
        if teleport {
            self.targets.started = false;
            self.chain = super::antenna::Chain::new();
        }
        Ctx {
            ppm,
            mirror,
            pos,
            vel,
            scene_vel,
            in_air,
            grounded,
            landed,
            teleport,
            pointer,
            pointer_screen,
            pointer_speed: self.pointer_velocity.length(),
            talking: scene.mood.talking.is_some(),
            facing: if scene.facing.is_finite() {
                scene.facing
            } else {
                mirror
            },
        }
    }

    /// The creature turned round: what the springs hold turns with it.
    fn mirror_springs(&mut self, center: f32) {
        let flip = |v: &mut Vec3| v.x = 2.0 * center - v.x;
        for spring in [&mut self.crown, &mut self.belly, &mut self.cheeks]
            .into_iter()
            .chain(self.arms.iter_mut())
        {
            flip(&mut spring.value);
            spring.velocity.x = -spring.velocity.x;
        }
        for target in [
            &mut self.targets.crown,
            &mut self.targets.belly,
            &mut self.targets.cheeks,
        ]
        .into_iter()
        .chain(self.targets.arms.iter_mut())
        {
            flip(target);
        }
        self.chain.mirror(center);
    }

    pub(super) fn cue(&self, scene: &CreatureScene, ctx: &Ctx) -> Cue {
        Cue {
            activity: scene.activity,
            previous: self.previous,
            airborne: ctx.in_air,
            speed: if scene.activity == SceneActivity::Held {
                0.0
            } else {
                ctx.scene_vel.x.abs()
            },
            kicking: scene.held.is_some_and(|h| h.kicking),
            cling_top: scene.cling.is_some_and(|c| c.side == ClingSide::Top),
            petting: if ctx.grounded { scene.petting } else { 0.0 },
            mood: scene.mood,
            reaction: scene.reaction.map(|r| (r.reaction, r.age)),
            landed: ctx.landed,
            through_hoop: self.hoop_miss < HOOP_CATCH,
            antic: scene.antic,
            hide: scene.hide,
            carried: if scene.activity == SceneActivity::Held {
                ctx.vel.length()
            } else {
                0.0
            },
            impact_in: (scene.activity == SceneActivity::Falling && ctx.in_air).then(|| {
                // pos.y up from the floor, the speed up: when it meets the floor.
                let (h, vy, g) = (
                    ctx.pos.y.max(0.0),
                    ctx.scene_vel.y,
                    crate::creature::physics::GRAVITY as f32,
                );
                (vy + (vy * vy + 2.0 * g * h).sqrt()) / g
            }),
            pointer: ctx.pointer.map(|p| p.truncate()),
            pointer_speed: ctx.pointer_speed,
            caught: scene.caught,
            turning: self.turn.is_some_and(|t| t < TURN_TAKEOFF),
            beat: scene.toy.and_then(|toy| toy.beat).map(|beat| {
                // A clip it has not got: it stands there breathing.
                let clip = self.meta.find(&beat.beat.clip);
                (clip.unwrap_or(ClipId::IdleBreathe), beat.serial, beat.time)
            }),
        }
    }

    /// Clip timing the director does not set: the hoop chase's crouch held
    /// until the behaviour launches it, then the leap stretched to the real
    /// flight (its hang at the top included).
    pub(super) fn time_tracks(&mut self, scene: &CreatureScene, ctx: &Ctx, _dt: f32) {
        if self.director.base == Base::Pounce {
            self.time_pounce(ctx);
            return;
        }
        if self.director.base != Base::Hoop {
            self.hoop_launched = false;
            return;
        }
        let launch = self
            .event_time(ClipId::ChaseHoopJump, Event::Launch)
            .unwrap_or(0.0);
        let land = self
            .event_time(ClipId::ChaseHoopJump, Event::Land)
            .unwrap_or(0.7);
        if self.director.base_time == 0.0 {
            self.hoop_launched = false;
            self.hoop_miss = f32::INFINITY;
        }
        let takeoff = ctx.in_air && !self.hoop_launched;
        if takeoff {
            self.hoop_launched = true;
            let g = (crate::creature::physics::GRAVITY as f32).max(0.1);
            let vy = ctx.scene_vel.y.max(0.0);
            // The hang: the time spent under the hang speed, slowed.
            let hang_v = (crate::creature::physics::HOOP_HANG_SPEED as f32).min(vy);
            let hang =
                2.0 * hang_v / g * (1.0 / crate::creature::physics::HOOP_HANG_GRAVITY as f32 - 1.0);
            let flight = (2.0 * vy / g + hang).max(0.1);
            self.hoop_speed = ((land - launch) / flight).clamp(0.4, 2.0);
        }
        let launched = self.hoop_launched;
        let Some(track) = self.mixer.base.current_mut() else {
            return;
        };
        if track.clip != ClipId::ChaseHoopJump {
            return;
        }
        if takeoff && track.time < launch {
            track.time = launch;
        }
        // Crouched and waiting: the deepest frame of the crouch, held.
        let crouch = (launch - 1.0 / 30.0).max(0.0);
        track.speed = if !launched && track.time >= crouch {
            track.time = crouch;
            0.0
        } else if ctx.in_air && track.time < land {
            self.hoop_speed
        } else {
            1.0
        };
        let _ = scene;
    }

    /// A tiggy's pounce, timed to the leap: from its launch as its feet
    /// leave the floor, its landing frame on the floor (no slow float at
    /// the top: that is the hoop's), then at its own pace.
    fn time_pounce(&mut self, ctx: &Ctx) {
        let launch = self
            .event_time(ClipId::Pounce, Event::Launch)
            .unwrap_or(0.0);
        let land = self.event_time(ClipId::Pounce, Event::Land).unwrap_or(0.5);
        if self.director.base_time == 0.0 {
            self.hoop_launched = false;
        }
        let takeoff = ctx.in_air && !self.hoop_launched;
        if takeoff {
            self.hoop_launched = true;
            let g = (crate::creature::physics::GRAVITY as f32).max(0.1);
            let flight = (2.0 * ctx.scene_vel.y.max(0.0) / g).max(0.1);
            self.hoop_speed = ((land - launch) / flight).clamp(0.4, 2.0);
        }
        let Some(track) = self.mixer.base.current_mut() else {
            return;
        };
        if track.clip != ClipId::Pounce {
            return;
        }
        if takeoff && track.time < launch {
            track.time = launch;
        }
        track.speed = if ctx.in_air && track.time < land {
            self.hoop_speed
        } else {
            1.0
        };
    }

    fn event_time(&self, clip: ClipId, event: Event) -> Option<f32> {
        self.library
            .events(clip)
            .find(|&(e, _)| e == event)
            .map(|(_, t)| t)
    }

    pub(super) fn layer_weights(&self) -> LayerWeights {
        let mut acc = [0.0f32; 8];
        let over = self
            .mixer
            .overlay
            .tracks
            .iter()
            .map(|t| t.eased())
            .fold(0.0, f32::max);
        let full = self.mixer.mask == super::mixer::Mask::Full;
        let over = if full { over } else { 0.0 };
        if !accumulate(&mut acc, &self.library, &self.mixer.base.tracks, 1.0 - over) {
            for a in acc.iter_mut() {
                *a += 1.0 - over;
            }
        }
        if over > 0.0 {
            accumulate(&mut acc, &self.library, &self.mixer.overlay.tracks, over);
        }
        // P (the pendulum) is physics: a held creature always swings.
        let [l, s, q, f, b, m, _p, r] = acc.map(|a| a.clamp(0.0, 1.0));
        LayerWeights {
            l,
            s,
            q,
            f,
            b,
            m,
            r,
        }
    }

    /// Reactions without a clip (Delighted, a Wake while awake) and the
    /// moods some leave behind (drowsy after a yawn, pleading after a knock).
    pub(super) fn reactions(&mut self, scene: &CreatureScene, dt: f32) {
        let now = scene.reaction.map(|r| (r.reaction, r.age));
        let fresh = match (now, self.reaction) {
            (Some((r, age)), Some((was, last))) => r != was || age + 1e-4 < last,
            (Some(_), None) => true,
            _ => false,
        };
        self.reaction = now;
        if let (true, Some((reaction, _))) = (fresh, now) {
            // Anything that matters shakes the drowse off (the yawn itself
            // is priority 1).
            if reaction.priority() >= 4 {
                self.drowsy = 0.0;
            }
            match reaction {
                Reaction::Delighted => {
                    self.delight = Some(0.0);
                    self.squash.kick(1.4);
                }
                Reaction::Wake => {
                    self.drowsy = 0.0;
                    if !matches!(
                        self.director.base,
                        Base::Sleep | Base::SleepEnter | Base::SleepTurn | Base::WakeUp
                    ) {
                        self.stretch = Some(0.0);
                        self.squash.kick(1.6);
                    }
                }
                Reaction::Sleepy => self.drowsy = 240.0,
                Reaction::Nudge => self.pleading = 9.0,
                Reaction::MeetingSoon => {
                    self.pleading = 9.0;
                    self.ring = Some(0.0);
                }
                Reaction::Surprised => self.surprise = 1.0,
                // A kind that says it its own way (a melow's `remark_cool`, a
                // sprig's `remark_leaf`)
                // glances and nods in its clip.
                Reaction::Remark
                    if self.library.has(ClipId::RemarkCool)
                        || self.library.has(ClipId::RemarkLeaf) => {}
                Reaction::Remark => self.remark = Some(0.0),
                Reaction::Calm | Reaction::Failed => self.drowsy = 0.0,
                // Something is brought to it: it gathers itself, low.
                Reaction::Expecting => self.squash.kick(-1.0),
                // Got it: a glad wiggle where no clip of its own acts it.
                Reaction::Catch | Reaction::CatchMany => {
                    self.squash.kick(1.4);
                    let own = director::carry_clip(reaction, &self.library)
                        .is_some_and(|(clip, _)| !clip.shared());
                    if !own {
                        self.delight = Some(0.0);
                    }
                }
                _ => {}
            }
        }
        let base = self.director.base;
        // A kind that wakes its own way (`wake_shy`) ends standing as it
        // means to: no stretch after it.
        let own_wake = director::own_wake(&self.library).is_some();
        if self.last_base == Base::WakeUp && base != Base::WakeUp && !own_wake {
            // Awake: a stretch that overshoots (docs/creature.md, sleep_enter).
            self.stretch = Some(0.0);
            self.squash.kick(1.6);
            self.chain.kick(Vec3::new(0.0, 0.8, 0.0));
        }
        self.last_base = base;
        let resting = matches!(
            self.director.base,
            Base::Rest(Rest::Idle) | Base::Fidget | Base::Rest(Rest::Think)
        );
        // A grab or a pet wakes it up too.
        if (!resting && !matches!(self.director.base, Base::Walk)) || scene.petting > 0.5 {
            self.drowsy = 0.0;
        }
        self.drowsy = (self.drowsy - dt).max(0.0);
        // Heavy lids from the yawn on (the yawn's own lids cover them while
        // it plays), so they never open between the yawn and the drowse.
        let yawning = matches!(self.reaction, None | Some((Reaction::Sleepy, _)));
        let want = if self.drowsy > 0.0 && yawning && resting {
            1.0
        } else {
            0.0
        };
        self.drowsy_weight += (want - self.drowsy_weight).clamp(-dt, dt * 0.7);
        self.pleading = (self.pleading - dt).max(0.0);
        self.surprise = (self.surprise - dt * 1.4).max(0.0);
        let age = |t: &mut Option<f32>, length: f32| {
            if let Some(x) = t {
                *x += dt;
                if *x > length {
                    *t = None;
                }
            }
        };
        // The droop's end: two short sniffs, the crown bobbing up.
        if std::mem::take(&mut self.director.sniff) {
            self.sniff = Some(0.0);
        }
        if let Some(t) = &mut self.sniff {
            let before = *t;
            *t += dt;
            for at in [0.15, 0.38] {
                if before < at && *t >= at {
                    self.crown.kick(Vec3::new(0.0, 0.35, 0.06));
                    self.squash.kick(0.45);
                }
            }
            if *t > 0.6 {
                self.sniff = None;
            }
        }
        self.ring_antenna(dt);
        age(&mut self.delight, 1.3);
        // Back from hiding: the "coucou" from its first frame up, over
        // whatever face its way down played backwards, gone with the ta-da.
        let returning = matches!(
            self.director.base,
            Base::Hide(director::HideClip::PopOut | director::HideClip::LeapOut)
        );
        let tada = matches!(
            self.director.base,
            Base::Antic(Antic::Tada) | Base::OwnAntic(Antic::Tada)
        );
        if returning && !self.was_returning {
            self.coucou = Some(0.0);
            self.start_peek();
        } else if tada || (!returning && matches!(self.director.base, Base::Hide(_))) {
            self.coucou = None;
            self.hurry_peek();
        }
        self.was_returning = returning;
        age(&mut self.coucou, COUCOU_SECONDS);
        age(&mut self.peek, super::shades::PEEK_SECONDS);
        age(&mut self.stretch, 0.8);
        age(&mut self.puzzled, 1.6);
        age(&mut self.remark, REMARK_NOD.1);
        age(&mut self.wince, 0.8);
        self.giggle = (self.giggle - dt).max(0.0);
    }

    /// A meeting soon: the antenna rings like an old phone, two bursts of
    /// quick side kicks (docs/creature.md, Nudge). Kicked on fixed times, whatever
    /// the frame rate.
    fn ring_antenna(&mut self, dt: f32) {
        let Some(t) = &mut self.ring else {
            return;
        };
        let before = *t;
        *t += dt;
        let after = *t;
        for (from, to) in RING_BURSTS {
            let count = ((to - from) * RING_RATE).round() as i32;
            let index =
                |time: f32| (((time - from) * RING_RATE).floor() as i32).clamp(-1, count - 1);
            for k in index(before) + 1..=index(after) {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let strength = if k == 0 { 0.8 } else { 1.6 };
                self.chain.kick(Vec3::new(side * strength, 0.05, 0.0));
            }
        }
        if after > RING_BURSTS[1].1 + 0.2 {
            self.ring = None;
        }
    }

    /// P and the root: in place, the turn's hop, the yaw into travel and
    /// the look's body yaw, the dance spin, the pendulum of a held creature.
    pub(super) fn root_layers(
        &mut self,
        scene: &CreatureScene,
        ctx: &Ctx,
        layers: &LayerWeights,
        dt: f32,
    ) {
        let look = self.look_update(scene, ctx, dt);
        // Leaving the ground eases in; touching it is at once (the feet plant).
        let (target, rate) = if ctx.in_air { (1.0, 14.0) } else { (0.0, 40.0) };
        self.air += (target - self.air) * (1.0 - (-dt * rate).exp());
        let Some(root) = self.rig.root else {
            return;
        };
        let walk = director::GAIT_CLIPS
            .iter()
            .map(|&clip| self.mixer.base.weight_of(clip))
            .sum::<f32>()
            .min(1.0);
        // The yaw into travel turns through the front as the facing tweens
        // through 0 (where the mirror flips), never through a profile.
        let turning = if scene.facing.is_finite() {
            scene.facing.abs().min(1.0)
        } else {
            1.0
        };
        // A tiggy on all fours is turned into its travel by its clips too
        // (`gallop`): turning round, that turn unwinds with the travel's
        // yaw, so it whips round through facing you, never flipping.
        let fours = [
            ClipId::Gallop,
            ClipId::GallopDrop,
            ClipId::GallopRise,
            ClipId::GallopSkid,
        ]
        .iter()
        .map(|&clip| self.mixer.base.weight_of(clip))
        .sum::<f32>()
        .min(1.0);
        let unwind = if fours > 0.0 && turning < 1.0 {
            self.clip_yaw() * fours * (1.0 - smooth(turning))
        } else {
            0.0
        };
        let yaw = TRAVEL_YAW * walk * smooth(turning) + look.body_yaw * layers.l - unwind;
        self.dance_spin = 0.0;
        if let Some(track) = self
            .mixer
            .base
            .tracks
            .iter()
            .rev()
            .find(|t| t.clip == ClipId::DanceLoop)
        {
            // A beat every half second of the clip (120 bpm at speed 1),
            // whatever its length (a kind's phrase, 2 to 16 beats); a spin
            // on the last beat of every 4 bars.
            let duration = self.library.duration(ClipId::DanceLoop).max(1e-3);
            let beats = (track.laps as f32 * duration + track.time) / DANCE_BEAT;
            let bar = beats.rem_euclid(PHRASE);
            let last = self.beat.rem_euclid(PHRASE);
            let spin = if self.meta.rigid {
                STONE_SPIN
            } else if self.library.has(ClipId::SlowDance) {
                LAZY_SPIN
            } else if self.meta.light.is_some() {
                GUST_SPIN
            } else {
                JELLY_SPIN
            };
            // The spin is rare (`spins_in`): chosen once a phrase.
            let phrase = (beats / PHRASE).floor();
            let spins = match self.dance_phrase {
                Some((p, spins)) if p == phrase => spins,
                _ => {
                    // Never with Reduce Motion: a whole turn and a hop
                    // over the floor is the motion it asks to spare.
                    let spins = !self.reduced_motion
                        && spins_in(
                            phrase,
                            self.dance_spun,
                            self.dance_clock,
                            self.last_dance_spin,
                        );
                    if spins {
                        self.last_dance_spin = Some(self.dance_clock);
                        self.dance_spun = true;
                    }
                    self.dance_phrase = Some((phrase, spins));
                    spins
                }
            };
            let mut turns = if spins { dance_turns(bar, spin) } else { 0.0 };
            self.dance_air = None;
            if track.fading_out() {
                // Faded out mid-turn: it finishes the turn it began, or
                // lets go of its wind-up, never unwinds back the way it
                // came (counted from the phrase it faded in, so the
                // phrase's end goes on from a whole turn).
                let phrase = (beats / PHRASE).floor();
                let (from, goal) = *self
                    .dance_fade
                    .get_or_insert((phrase, if turns > 0.0 { 1.0 } else { 0.0 }));
                let total = phrase - from + turns;
                let eased = track.eased();
                turns = if goal > 0.0 {
                    goal + (total - goal) * eased
                } else {
                    total.min(0.0) * eased
                };
            } else {
                self.dance_fade = None;
                turns *= track.eased();
                if spins && (spin.turn..spin_land(spin)).contains(&bar) && track.eased() > 0.99 {
                    self.dance_air = Some((phrase, bar, spin, ctx.mirror));
                }
            }
            if turns != 0.0 {
                // A whole turn in the screen plane, forward (docs/creature.md):
                // the face stays to the viewer, the spin layer lifts it
                // over its outline.
                self.dance_spin = -ctx.mirror * TAU * turns;
            }
            // Down into the wind-up, up and long into the turn, down again
            // as it lands.
            if !spins {
            } else if last < spin.windup && bar >= spin.windup {
                self.squash.kick(-0.35);
            } else if last < spin.turn && bar >= spin.turn {
                self.squash.kick(0.5);
            } else if last < spin_land(spin) && bar >= spin_land(spin) {
                self.squash.kick(-0.4);
            }
            if beats.floor() != self.beat.floor() && track.eased() > 0.5 {
                // On each beat the film pulses (mode 6) and the body bounces.
                self.film.kick(0.6);
                self.squash.kick(-0.25);
            }
            self.beat = beats;
        } else {
            self.dance_fade = None;
            self.dance_phrase = None;
            self.dance_air = None;
            self.dance_spun = false;
        }
        self.dance_clock += dt;
        // A stone has weight: a change of speed on the ground rocks it on
        // its feet (its top lags a start, runs on past a stop), then it
        // settles. Not in a roll, which has its own.
        let rolling = matches!(
            self.director.base,
            Base::Roll | Base::RollIn | Base::RollOut
        );
        let speed = ctx.scene_vel.x;
        let jolt = ctx.teleport || ctx.landed.is_some();
        if self.meta.rigid && ctx.grounded && !rolling && !jolt && speed.is_finite() {
            let change = speed - self.heave_speed;
            self.heave
                .kick((change * HEAVE_GAIN).clamp(-HEAVE_KICK, HEAVE_KICK));
        }
        self.heave_speed = if speed.is_finite() { speed } else { 0.0 };
        self.heave.follow(0.0, 0.0, 0.0, 1.0, dt, STEP);
        let heave = soft_limit(self.heave.value, HEAVE_MAX * 0.7, HEAVE_MAX);
        let pivot = self
            .sockets
            .grab
            .as_ref()
            .map(|s| socket_position(&self.rig.rest_world, s))
            .unwrap_or(Vec3::new(0.0, 0.432, 0.0));
        let grounded = ctx.grounded;
        // Hung by the loop: a pendulum about the loop, set going by the
        // throw that hooked it, kept alive by the paddling feet.
        let hanging = self.director.base == Base::HangTop;
        if hanging && !self.hanging {
            // At most about 0.3 rad out on the first swing (0.7 Hz).
            self.hang.reset(0.0);
            self.hang
                .kick((-ctx.vel.x * 0.6 + 0.6).clamp(-HANG_KICK, HANG_KICK));
        }
        self.hanging = hanging;
        let hook = self.hang_hook.unwrap_or(Vec3::new(0.0, CEILING_HOOK, 0.0));
        // The paddling, off the swing's own 0.7 Hz so it never builds up.
        let paddle = (TAU * HANG_PADDLE_HZ * self.clock).sin()
            * 1.2
            * self.mixer.base.weight_of(ClipId::HangTopLoop);
        if hanging {
            self.hang.follow(0.0, 0.0, paddle, 1.0, dt, STEP);
        } else {
            self.hang.follow(0.0, 0.0, 0.0, 4.0, dt, STEP);
        }
        // A soft stop short of the window's sides.
        let hang = soft_limit(self.hang.value, HANG_MAX - 0.1, HANG_MAX)
            * self.mixer.base.weight_of(ClipId::HangTopLoop);
        // Hung by the loop, the stem stretches like chewing gum under the
        // weight (docs/creature.md), breathing with the paddling: the body drops by
        // what the stem gains, the loop stays on the edge.
        let hung = self.mixer.base.weight_of(ClipId::HangTopLoop);
        let stem = self.rig.antenna[0].is_some();
        let gum = if stem {
            HANG_STRETCH * hung * (1.0 + 0.12 * (TAU * HANG_PADDLE_HZ * 2.0 * self.clock).sin())
        } else {
            0.0
        };
        // Without a stem (a caillou gripping with a mitten), its hook goes
        // up to the top edge, where the footprint's ceiling (the jelly's
        // loop) puts the edge: nothing stretches to reach it.
        let snag = if stem {
            0.0
        } else {
            (CEILING_HOOK - hook.y).max(0.0) * hung
        };
        let hook = hook + Vec3::Y * snag;
        let dare = self.dare_offset(ctx);
        let carving = self.carving();
        let Some(local) = self.pose.locals.get_mut(root) else {
            return;
        };
        local.t.y -= gum * STEM_LENGTH;
        local.t.x = 0.0;
        local.t.z = 0.0;
        // The behaviour moves it through the air: the clip's hop would double it.
        local.t.y *= 1.0 - self.air;
        local.t.y += snag;
        local.t.x += dare;
        if let Some(t) = self.turn
            && grounded
            && !carving
        {
            local.t.y += turn_hop(t);
        }
        local.r = (Quat::from_rotation_y(yaw) * local.r).normalize();
        if heave.abs() > 1e-5 {
            // About its feet, on the floor under its origin.
            let q = Quat::from_rotation_z(heave * ctx.mirror);
            local.t = q * local.t;
            local.r = (q * local.r).normalize();
        }
        if hang.abs() > 1e-5 {
            let q = Quat::from_rotation_z(hang * ctx.mirror);
            local.t = hook + q * (local.t - hook);
            local.r = (q * local.r).normalize();
        }
        if let Some(held) = scene.held {
            // Hung from the hole's top edge, it swings in the screen plane.
            let swing = if held.swing.is_finite() {
                held.swing
            } else {
                0.0
            };
            let q = Quat::from_rotation_z(swing.clamp(-1.2, 1.2) * ctx.mirror);
            local.t = pivot + q * (local.t - pivot);
            local.r = (q * local.r).normalize();
        }
        if gum > 1e-4 {
            let [first, .., ring] = self.rig.antenna;
            if let Some(stem) = first.and_then(|b| self.pose.locals.get_mut(b)) {
                stem.s.y *= 1.0 + gum;
            }
            // The loop keeps its round shape.
            if let Some(ring) = ring.and_then(|b| self.pose.locals.get_mut(b)) {
                ring.s.y /= 1.0 + gum;
            }
        }
        self.look_out = look;
    }

    /// A melow strolling turns round with an easy pivot (`walk_turn`),
    /// its feet on the floor: no hop, no crouch. Nor does a tiggy turned
    /// round as it drops onto all fours: its feet push off the floor, its
    /// drop's own leap is its hop.
    fn carving(&self) -> bool {
        let base = self.director.base;
        base.is_stroll() && self.library.has(ClipId::Jog)
            || base == Base::GallopDrop && self.library.has(ClipId::GallopDrop)
    }

    fn look_update(&mut self, scene: &CreatureScene, ctx: &Ctx, dt: f32) -> LookOutput {
        let base = self.director.base;
        let sliding = scene.cling.is_some_and(|c| c.slide_speed > 0.0);
        let focus = if sliding || base == Base::ClingWall {
            // Worried glances down the wall.
            Some(Vec3::new(0.15, -0.6, 0.45))
        } else if let Some(toy) = self.toys.focus {
            // The toy it eats from, plays with or goes after.
            Some(toy)
        } else if matches!(base, Base::Eat | Base::EatPause) {
            Some(Vec3::new(0.35, 0.1, 0.45))
        } else if self.remark.is_some_and(|t| t < REMARK_NOD.0) {
            // A glance up at the bubble it speaks in, over its head.
            Some(REMARK_BUBBLE)
        } else {
            None
        };
        let input = LookInput {
            pointer: ctx.pointer,
            pointer_speed: ctx.pointer_speed,
            min_speed: if scene.mood.focus {
                200.0 / ctx.ppm
            } else {
                0.0
            },
            slow: scene.mood.in_call,
            drowsy: self.drowsy_weight > 0.5,
            focus,
            // Its "coucou" back from hiding reads ^ ^, then eyes on you:
            // never a blink between.
            hold_blink: self.coucou.is_some(),
        };
        self.look.update(&input, dt, &mut self.look_rng)
    }

    /// B, Q, L on the body, and the moves without a clip.
    pub(super) fn body_layers(
        &mut self,
        scene: &CreatureScene,
        ctx: &Ctx,
        layers: &LayerWeights,
        dt: f32,
    ) {
        let base = self.director.base;
        let rig = &self.rig;
        let skeleton = &self.skeleton;
        let pose = &mut self.pose;
        // Breathing: slower asleep and in focus, quicker after a run.
        let fast =
            matches!(base, Base::Roll | Base::Rest(Rest::Dance)) || ctx.scene_vel.x.abs() > 0.6;
        self.exertion = if fast {
            (self.exertion + dt / 3.0).min(1.0)
        } else {
            (self.exertion - dt / 10.0).max(0.0)
        };
        let period = match base {
            Base::Sleep | Base::SleepEnter | Base::SleepTurn => 4.6,
            Base::Rest(Rest::Focus) => 6.0,
            Base::Rest(Rest::Quiet) => 5.0,
            _ => 3.6 - 1.4 * self.exertion,
        };
        self.breath = (self.breath + dt / period).rem_euclid(1.0);
        let b = (TAU * self.breath).sin() * layers.b;
        // About a centimetre at the crown: a breath that reads at 150 pt.
        rig.scale(
            pose,
            rig.cog,
            Vec3::new(1.0 + 0.007 * b, 1.0 + 0.008 * b, 1.0 + 0.007 * b),
        );
        rig.translate(skeleton, pose, rig.crown, Vec3::new(0.0, 0.006 * b, 0.0));
        // The idle's life: slow, never repeating drifts (incommensurate sines).
        // As much as the resting clips weigh: the drifts fade in and out
        // with them, never switch on or off with a track.
        let resting = [
            ClipId::IdleBreathe,
            ClipId::ThinkLoop,
            ClipId::PetLoop,
            ClipId::FocusLoop,
            ClipId::QuietCallLoop,
        ]
        .into_iter()
        .map(|clip| self.mixer.base.weight_of(clip))
        .sum::<f32>()
        .min(1.0);
        self.rest_level += (resting - self.rest_level) * (1.0 - (-dt / 1.0).exp());
        let resting = self.rest_level;
        if resting > 0.0 {
            let over = self
                .mixer
                .overlay
                .tracks
                .iter()
                .map(|t| t.eased())
                .fold(0.0, f32::max);
            let w = layers.b.max(0.3) * (1.0 - over) * resting;
            let t = self.clock;
            let roll = ((t * 0.71).sin() * 0.6 + (t * 1.53 + 1.3).sin() * 0.4) * 1.8 * DEG * w;
            let pitch = (t * 0.47 + 2.1).sin() * 0.8 * DEG * w;
            let lean = (t * 0.29 + 0.4).sin() * 0.9 * DEG * w;
            // Its weight goes over to one side, stays a few seconds, comes
            // back: a held lean of the upper body, the feet where they are.
            let shift = weight_shift(t) * w;
            rig.rotate(
                skeleton,
                pose,
                rig.crown,
                Quat::from_rotation_z(roll + 3.0 * DEG * shift) * Quat::from_rotation_x(pitch),
            );
            rig.translate(
                skeleton,
                pose,
                rig.crown,
                Vec3::new(-0.008 * shift, -0.002 * shift.abs(), 0.0),
            );
            rig.rotate(skeleton, pose, rig.cog, Quat::from_rotation_z(lean));
        }
        // Drowsy after a yawn: sunk 2 cm, head a little forward.
        let dw = smooth(self.drowsy_weight);
        if dw > 0.0 {
            rig.translate(skeleton, pose, rig.cog, Vec3::new(0.0, -0.02 * dw, 0.0));
            rig.rotate(
                skeleton,
                pose,
                rig.crown,
                Quat::from_rotation_x(3.0 * DEG * dw),
            );
        }
        // Leaning into the petting hand.
        let pet = self.mixer.base.weight_of(ClipId::PetLoop);
        if let (Some(p), true) = (ctx.pointer, pet > 0.0) {
            let side = (p.x * 3.0).clamp(-1.0, 1.0);
            rig.rotate(
                skeleton,
                pose,
                rig.cog,
                Quat::from_rotation_z(-side * 5.0 * DEG * pet),
            );
        }
        // Squeaking down the wall.
        if let Some(cling) = scene.cling.filter(|c| c.slide_speed > 0.0) {
            let k = (cling.slide_speed / 150.0).clamp(0.0, 1.0);
            let jitter = (TAU * 13.0 * self.clock).sin() * 0.0025 * k;
            rig.translate(skeleton, pose, rig.cog, Vec3::new(jitter, 0.0, 0.0));
        }
        // Delighted: a victory wiggle.
        if let Some(t) = self.delight {
            let a = 7.0 * DEG * (1.0 - t / 1.3).max(0.0) * smooth(t / 0.08);
            rig.rotate(
                skeleton,
                pose,
                rig.cog,
                Quat::from_rotation_z((TAU * 4.5 * t).sin() * a),
            );
        }
        // A remark said: once it has glanced up at its bubble, two little
        // nods (the head, or the whole stone without one).
        if let Some(t) = self.remark {
            let (from, to) = REMARK_NOD;
            if t > from {
                let u = ((t - from) / (to - from)).min(1.0);
                // Two little nods, the second smaller: as it said.
                let nod = (TAU * u).sin().abs() * (1.0 - 0.45 * u);
                rig.rotate(
                    skeleton,
                    pose,
                    rig.crown.or(rig.cog),
                    Quat::from_rotation_x(REMARK_NOD_ANGLE * nod),
                );
            }
        }
        // A miss at the hoop: a puzzled tilt.
        if let Some(t) = self.puzzled {
            let e = envelope(t, 1.6, 0.35);
            rig.rotate(
                skeleton,
                pose,
                rig.crown,
                Quat::from_rotation_z(11.0 * DEG * e),
            );
        }
        self.fidgets(dt);
        let skeleton = &self.skeleton;
        // Squash and stretch, volume kept, the window kept open.
        let falling = scene.activity == SceneActivity::Falling && ctx.in_air;
        let target = if falling {
            (ctx.vel.length() * 0.02).min(0.15)
        } else {
            0.0
        };
        if let Some(impact) = ctx.landed {
            self.squash.kick(-0.4 * (impact - 2.0).clamp(0.0, 12.0));
        }
        for &(_, event) in &self.events {
            let kick = match event {
                Event::Launch | Event::Jump => 1.6,
                Event::PushOff | Event::Snap => 1.0,
                Event::Land => -1.2,
                Event::Knock => -0.35,
                Event::Hiccup => 0.9,
                _ => 0.0,
            };
            self.squash.kick(kick);
        }
        let damp = if scene.mood.focus { 3.0 } else { 1.0 };
        self.squash
            .follow(self.squash.value, target, 0.0, damp, dt, STEP);
        let (low, high) = self.meta.squash_limits;
        let mut s = (1.0 + self.squash.value * layers.q.max(if falling { 1.0 } else { 0.0 }))
            .clamp(low, high);
        if let Some(t) = self.turn
            && ctx.grounded
            && !self.carving()
        {
            s *= turn_squash(t);
        }
        if self.meta.rigid {
            // A stone: the clip's own thud and the runtime's together stay
            // within the limits, turns included.
            let clip = self
                .rig
                .cog
                .and_then(|i| self.pose.locals.get(i))
                .map_or(1.0, |t| t.s.y);
            let clip = if clip.is_finite() && clip > 0.0 {
                clip
            } else {
                1.0
            };
            s = (s * clip).clamp(low, high) / clip;
        }
        let rig = &self.rig;
        let pose = &mut self.pose;
        let sxz = 1.0 / s.sqrt();
        rig.scale(pose, rig.cog, Vec3::new(sxz, s, sxz));
        if ctx.grounded {
            rig.translate(
                skeleton,
                pose,
                rig.cog,
                Vec3::new(0.0, -(1.0 - s) * COG_OVER_BOTTOM, 0.0),
            );
        }
        let counter = |c: f32| Vec3::new(sxz.powf(-c), s.powf(-c), sxz.powf(-c));
        rig.scale(pose, rig.hole, counter(self.meta.hole_counter));
        for eye in rig.eyes {
            rig.scale(pose, eye, counter(self.meta.eye_counter));
        }
        keep_window_open(rig, pose);
        // L on the head and the lenses.
        let look = self.look_out;
        let l = layers.l;
        rig.rotate(
            skeleton,
            pose,
            rig.crown,
            Quat::from_rotation_y(look.crown.x * l) * Quat::from_rotation_x(-look.crown.y * l),
        );
        if rig.crown.is_none() {
            // No head of its own (a caillou): the whole stone turns a
            // little toward what it looks at, the eyes do the rest.
            let k = HEADLESS_LOOK * l;
            rig.rotate(
                skeleton,
                pose,
                rig.cog,
                Quat::from_rotation_y(look.crown.x * k) * Quat::from_rotation_x(-look.crown.y * k),
            );
        }
        rig.rotate(
            skeleton,
            pose,
            rig.eyes[0],
            Quat::from_rotation_y(-look.cross * l),
        );
        rig.rotate(
            skeleton,
            pose,
            rig.eyes[1],
            Quat::from_rotation_y(look.cross * l),
        );
    }

    /// The fidgets without a clip: a scratch with a nub, a weight shift, a
    /// film that forms and pops.
    fn fidgets(&mut self, _dt: f32) {
        let Some((fidget, t)) = self.director.procedural_fidget else {
            return;
        };
        let (rig, skeleton, pose) = (&self.rig, &self.skeleton, &mut self.pose);
        let length = match fidget {
            Fidget::Scratch => {
                let e = envelope(t, 1.6, 0.3);
                let scratch = (TAU * 7.0 * t).sin() * 8.0 * DEG * e;
                rig.rotate(
                    skeleton,
                    pose,
                    rig.arms[1],
                    Quat::from_rotation_z(-75.0 * DEG * e + scratch),
                );
                rig.rotate(
                    skeleton,
                    pose,
                    rig.crown,
                    Quat::from_rotation_z(5.0 * DEG * e),
                );
                1.6
            }
            Fidget::Shift => {
                let e = envelope(t, 3.0, 0.7);
                let side = if self.shift_left { -1.0 } else { 1.0 };
                rig.rotate(
                    skeleton,
                    pose,
                    rig.cog,
                    Quat::from_rotation_z(side * 3.0 * DEG * e),
                );
                rig.translate(
                    skeleton,
                    pose,
                    rig.cog,
                    Vec3::new(-side * 0.008 * e, 0.0, 0.0),
                );
                3.0
            }
            Fidget::FilmBubble => {
                if t == 0.0 || t < 1e-3 {
                    self.film.fidget(&mut self.film_rng);
                }
                0.1
            }
        };
        if t == 0.0 {
            self.shift_left = self.rng.chance(0.5);
        }
        if t >= length {
            self.director.procedural_fidget = None;
        }
    }

    /// S: the crown, belly bar, nubs and cheeks lag behind where the clip
    /// and the window take them, in screen space.
    pub(super) fn springs(&mut self, ctx: &Ctx, layers: &LayerWeights, dt: f32) {
        let world = &self.world;
        let at = |bone: Option<usize>, local: Vec3| {
            bone.and_then(|b| world.get(b))
                .map(|m| m.transform_point3(local))
        };
        let crown_t = at(self.rig.crown, Vec3::new(0.0, 0.25, 0.0));
        let belly_t = at(self.rig.belly_bar, Vec3::new(0.0, 0.08, 0.0));
        let arm_t = [0, 1].map(|i| at(self.rig.hands[i], Vec3::new(0.0, 0.05, 0.0)));
        let cheek_t = at(self.rig.crown, Vec3::ZERO);
        let screen = |p: Vec3| Vec3::new(ctx.pos.x + ctx.mirror * p.x, ctx.pos.y + p.y, p.z);
        let back = |d: Vec3| Vec3::new(ctx.mirror * d.x, d.y, d.z);
        let now = super::Targets {
            crown: crown_t.map(screen).unwrap_or_default(),
            belly: belly_t.map(screen).unwrap_or_default(),
            arms: arm_t.map(|t| t.map(screen).unwrap_or_default()),
            cheeks: cheek_t.map(screen).unwrap_or_default(),
            started: true,
        };
        if !self.targets.started || ctx.teleport {
            self.crown.reset(now.crown);
            self.belly.reset(now.belly);
            self.cheeks.reset(now.cheeks);
            for (arm, t) in self.arms.iter_mut().zip(now.arms) {
                arm.reset(t);
            }
            self.targets = now;
        }
        let damp = if self.focus_mode { 3.0 } else { 1.0 };
        let was = self.targets;
        self.crown
            .follow(was.crown, now.crown, Vec3::ZERO, damp, dt, STEP);
        self.belly
            .follow(was.belly, now.belly, Vec3::ZERO, damp, dt, STEP);
        self.cheeks
            .follow(was.cheeks, now.cheeks, Vec3::ZERO, damp, dt, STEP);
        for i in 0..2 {
            self.arms[i].follow(was.arms[i], now.arms[i], Vec3::ZERO, damp, dt, STEP);
        }
        self.targets = now;
        let s = layers.s;
        let (rig, skeleton, pose) = (&self.rig, &self.skeleton, &mut self.pose);
        let mut lag = |bone: Option<usize>,
                       tip: Option<Vec3>,
                       value: Vec3,
                       target: Vec3,
                       max: f32,
                       w: f32| {
            let (Some(b), Some(tip), Some(h)) = (bone, tip, head(world, bone)) else {
                return;
            };
            let offset = back(value - target);
            if !offset.is_finite() {
                return;
            }
            let q = limit(arc(tip - h, tip + offset - h), max, s * w);
            let parent = skeleton.joints[b]
                .parent
                .and_then(|p| world.get(p))
                .map(rot_of)
                .unwrap_or(Quat::IDENTITY);
            if let Some(local) = pose.locals.get_mut(b) {
                local.r = (parent.inverse() * q * parent * local.r).normalize();
            }
        };
        lag(
            rig.crown,
            crown_t,
            self.crown.value,
            now.crown,
            14.0 * DEG,
            1.0,
        );
        lag(
            rig.belly_bar,
            belly_t,
            self.belly.value,
            now.belly,
            6.0 * DEG,
            1.0,
        );
        // A real arm's hand at its glasses (a melow clamping them on, a
        // finger on the bridge) holds on there: the lag would swing it off
        // onto its cheek.
        let glasses = self
            .library
            .has_arms()
            .then_some(self.sockets.glasses.as_ref())
            .flatten()
            .map(|g| socket_position(world, g));
        let ease = 1.0 - (-dt / GRIP_EASE).exp();
        for (grip, tip) in self.arm_grip.iter_mut().zip(arm_t) {
            let want = match (glasses, tip) {
                (Some(g), Some(t)) => {
                    1.0 - smooth((t.distance(g) - GRIP_NEAR) / (GRIP_FAR - GRIP_NEAR))
                }
                _ => 0.0,
            };
            *grip += (want - *grip) * ease;
        }
        for ((((arm, tip), spring), target), grip) in rig
            .arms
            .into_iter()
            .zip(arm_t)
            .zip(&self.arms)
            .zip(now.arms)
            .zip(self.arm_grip)
        {
            lag(arm, tip, spring.value, target, 25.0 * DEG, 1.0 - grip);
        }
        let puff = (-(self.cheeks.value - now.cheeks).y * 3.5).clamp(-0.1, 0.14) * s;
        for cheek in rig.cheeks {
            if cheek.is_some_and(|c| rig.simulated.get(c).copied().unwrap_or(false)) {
                rig.scale(pose, cheek, Vec3::splat(1.0 + puff));
            }
        }
    }

    /// How far the clip turns the body about the up axis (radians, + its
    /// face toward its travel), from the cog's turn off its rest.
    fn clip_yaw(&self) -> f32 {
        let Some(cog) = self.rig.cog else {
            return 0.0;
        };
        let (Some(local), Some(rest)) = (self.pose.locals.get(cog), self.rest.locals.get(cog))
        else {
            return 0.0;
        };
        let forward = (local.r * rest.r.inverse()) * Vec3::Z;
        if forward.x.abs() + forward.z.abs() < 1e-4 {
            return 0.0;
        }
        forward.x.atan2(forward.z)
    }

    /// F: the feet stay where the clip (and the root's yaw and hops) put
    /// them, whatever the body's squash, breath and lean do above.
    /// The dared touch playing: its frame (30 fps) and its weight.
    fn dare_frame(&self) -> Option<(f32, f32)> {
        let track = self
            .mixer
            .base
            .tracks
            .iter()
            .rev()
            .find(|t| t.clip == ClipId::DareTouch)?;
        Some((track.time * 30.0, track.eased()))
    }

    /// The dared touch's step toward the pointer (meters, creature x): a
    /// brave hop closer while its feet are off the floor, held through the
    /// tap, undone by the startled hop back (its feet never slide).
    pub(super) fn dare_offset(&mut self, ctx: &Ctx) -> f32 {
        let Some((f, w)) = self.dare_frame() else {
            self.dare_step = None;
            return 0.0;
        };
        let step = *self.dare_step.get_or_insert_with(|| match ctx.pointer {
            Some(p) if p.x.is_finite() && p.x > 0.0 => (p.x - DARE_REACH).clamp(0.0, DARE_STEP_MAX),
            _ => 0.0,
        });
        let there = smooth((f - DARE_HOP.0) / (DARE_HOP.1 - DARE_HOP.0));
        let back = smooth((f - DARE_BACK.0) / (DARE_BACK.1 - DARE_BACK.0));
        step * there * (1.0 - back) * w
    }

    /// The dared touch's mitten aimed at the pointer and stretched to it,
    /// so it meets the cursor for the tap (the clip's reach is aimed at
    /// nowhere in particular); its own arm only, the stone as it was.
    pub(super) fn dare_reach(&mut self, ctx: &Ctx) {
        let Some((f, w)) = self.dare_frame() else {
            return;
        };
        let e = smooth((f - DARE_AIM.0) / (DARE_AIM.1 - DARE_AIM.0))
            * (1.0 - smooth((f - DARE_TAP - 0.5) / 2.0))
            * w;
        let Some(pointer) = ctx.pointer.filter(|p| p.is_finite() && p.x > 0.0) else {
            return;
        };
        let (Some(arm), Some(hand), Some(socket)) = (
            self.rig.arms[0],
            self.rig.hands[0],
            self.sockets.hand_l.as_ref(),
        ) else {
            return;
        };
        if e <= 1e-3 {
            return;
        }
        let Some(parent) = self.skeleton.joints[arm].parent else {
            return;
        };
        let Some(shoulder) = head(&self.world, Some(arm)) else {
            return;
        };
        let mitten = socket_position(&self.world, socket);
        let now = mitten - shoulder;
        // The mitten's middle a little short of the pointer: its tip on it,
        // in the screen's plane (the pointer has no depth: the arm reaches
        // across, never toward the viewer).
        let pointer = Vec3::new(pointer.x, pointer.y, mitten.z);
        let to = pointer - shoulder;
        let want = to - to.normalize_or_zero() * 0.03;
        if now.length() < 1e-3 || want.length() < 1e-3 {
            return;
        }
        let turn = Quat::from_rotation_arc(now.normalize(), want.normalize());
        let turn = Quat::IDENTITY.slerp(turn, e);
        let up = rot_of(&self.world[parent]);
        let stretch = 1.0 + ((want.length() / now.length()).clamp(0.85, 1.9) - 1.0) * e;
        if let Some(local) = self.pose.locals.get_mut(arm) {
            local.r = (up.inverse() * turn * up * local.r).normalize();
            local.s.y *= stretch;
        }
        // The mitten keeps its size.
        if let Some(local) = self.pose.locals.get_mut(hand) {
            local.s.y /= stretch;
        }
        rig::world_into(&self.pose, &self.skeleton, &mut self.world);
    }

    pub(super) fn plant_feet(&mut self, ctx: &Ctx, layers: &LayerWeights, dt: f32) {
        let w = if ctx.grounded { layers.f } else { 0.0 };
        let fours = self.library.has(ClipId::GallopDrop);
        let strolls = self.library.has(ClipId::Jog) || fours;
        let floor = if fours { HOLD_FLOOR_FOURS } else { HOLD_FLOOR };
        let can = ctx.grounded && !ctx.teleport;
        let dropping = fours && can && self.drops_onto_fours();
        let hold = (self.holds_feet() || dropping) && can;
        // A tiggy's foot still off its clip's once on all fours stays held
        // until its clip lifts it.
        let on_fours = fours && can && self.director.base.is_gallop();
        if dropping || on_fours {
            FootHold::swap_on_turn(&mut self.foot_holds, ctx.mirror);
        }
        let stopping = matches!(self.director.base, Base::WalkStop | Base::WalkStopRight);
        // Two clips crossfading: their feet may go along the floor.
        let blending = self.mixer.base.current().is_some_and(|t| t.eased() < 0.98);
        if w <= 1e-4 && !hold {
            self.foot_holds = Default::default();
            if fours {
                self.lag_body(0.0, [0.0; 2], ctx, dt);
            }
            if strolls {
                // Where its feet stand, for a hold from the next frame.
                for i in 0..2 {
                    if let (Some(foot), Some(at)) =
                        (self.rig.feet[i], head(&self.world, self.rig.feet[i]))
                    {
                        let rest_y = self.rig.rest_world[foot].w_axis.y;
                        self.foot_holds[i].saw(at, rest_y, floor, ctx);
                        self.foot_holds[i].loose = true;
                    }
                }
            }
            return;
        }
        // Each foot where it stands: on its clip's, or held off it.
        let mut placed: [Option<(usize, Vec3, Vec3, bool)>; 2] = [None; 2];
        for (i, place) in placed.iter_mut().enumerate() {
            let (Some(leg), Some(foot)) = (self.rig.legs[i], self.rig.feet[i]) else {
                continue;
            };
            let Some(target) = head(&self.world0, Some(foot)) else {
                continue;
            };
            let rest_y = self.rig.rest_world[foot].w_axis.y;
            let mut planted = Vec3::new(target.x, target.y.max(rest_y - 0.004), target.z);
            let keep = on_fours && !self.foot_holds[i].idle();
            let held = hold || !self.foot_holds[i].idle();
            if held {
                planted += self.foot_holds[i].step(
                    target,
                    rest_y,
                    (hold || keep, stopping, dropping || keep),
                    ctx,
                    dt,
                );
                let clear = self.foot_holds[i].clear(planted, rest_y, blending, ctx, dt);
                planted.y = planted.y.max(clear);
            } else {
                // Let go of: a hold later starts from where it stands then,
                // not from where it was last held.
                self.foot_holds[i].at = None;
                self.foot_holds[i].last = None;
                self.foot_holds[i].loose = true;
            }
            if strolls {
                self.foot_holds[i].saw(planted, rest_y, floor, ctx);
            }
            *place = Some((leg, target, planted, held));
        }
        // A tiggy on its way onto all fours: the body held back by as much
        // as its feet are on average (it sets off from them, its legs as
        // its clip has them under it), then catching up as they swing back
        // onto its clip, eased: it gets up to the travel's pace with its
        // push, never drawn faster than its feet allow.
        if fours {
            // Its feet too far apart for its body to stay over both (one
            // held as its clip swings it on): the one further off its
            // clip's steps after it from where it stands (or is just
            // stepping), lifted off the floor from this frame.
            let most = LEG_AHEAD_FOURS + LEG_BEHIND_FOURS;
            let d = self.foot_holds.map(|h| h.drift.x);
            let far = usize::from(d[1].abs() > d[0].abs());
            let holds = |h: &FootHold| h.at.is_some() || h.stepping.is_some_and(|s| s.1 == 0.0);
            if (d[0] - d[1]).abs() > most
                && holds(&self.foot_holds[far])
                && let (Some((_, target, planted, _)), Some(foot)) =
                    (&mut placed[far], self.rig.feet[far])
            {
                let hold = &mut self.foot_holds[far];
                let lifted = planted.y - (target.y + hold.drift.y);
                hold.step_off(hold.drift);
                let rest_y = self.rig.rest_world[foot].w_axis.y;
                let off = hold.step(*target, rest_y, (true, stopping, true), ctx, dt);
                *planted = *target + off + Vec3::Y * lifted;
            }
            let want = if dropping || on_fours {
                self.foot_holds.iter().map(|h| h.drift.x).sum::<f32>() / 2.0
            } else {
                0.0
            };
            let feet = self.foot_holds.map(|h| h.drift.x);
            self.lag_body(want, feet, ctx, dt);
        }
        for (leg, target, planted, held) in placed.into_iter().flatten() {
            let Some(parent) = self.skeleton.joints[leg].parent else {
                continue;
            };
            // The leg as the clip and the root left it, moved so its foot
            // lands on the planted point, whatever the cog's squash does.
            let leg_world = Mat4::from_translation(planted - target) * self.world0[leg];
            let local = crate::creature::pose::Transform::from_matrix(
                self.world[parent].inverse() * leg_world,
            );
            if let Some(current) = self.pose.locals.get_mut(leg) {
                let fallback = *current;
                *current = rig::sane(current.blend(&local, if held { 1.0 } else { w }), fallback);
            }
        }
        rig::world_into(&self.pose, &self.skeleton, &mut self.world);
    }

    /// A tiggy's body held back off its travel by `want` (creature
    /// meters), critically damped toward it (its legs take the rest), and
    /// drawn there: it gets up to the travel's pace with its push. Never
    /// further off where its `feet` are off their clip's than
    /// [`LEG_AHEAD_FOURS`] and [`LEG_BEHIND_FOURS`] allow (as near as it
    /// can, should they be further apart): its legs stay on it.
    fn lag_body(&mut self, want: f32, feet: [f32; 2], ctx: &Ctx, dt: f32) {
        let (mut lag, mut speed, mirror) = self.body_lag;
        if mirror != ctx.mirror {
            // Turned round: the same place on the desktop.
            (lag, speed) = (-lag, -speed);
        }
        // Where its feet let it be: within reach of both.
        let (low, high) = (
            feet[0].max(feet[1]) - LEG_AHEAD_FOURS,
            feet[0].min(feet[1]) + LEG_BEHIND_FOURS,
        );
        let within = |x: f32, slack: f32| {
            if low <= high {
                x.clamp(low - slack, high + slack)
            } else {
                (low + high) / 2.0
            }
        };
        let want = within(want, 0.0);
        let y = lag - want;
        let e = (-BODY_LAG_RATE * dt.max(0.0)).exp();
        let k = speed + BODY_LAG_RATE * y;
        lag = want + (y + k * dt) * e;
        speed = (speed - BODY_LAG_RATE * k * dt) * e;
        // Easing there, never so far off its feet that a leg shows off it.
        let kept = within(lag, LEG_SLACK_FOURS);
        if kept != lag {
            lag = kept;
            speed = 0.0;
        }
        // Moved there, or off the floor (grabbed mid-drop, its holds let
        // go of at once): its body back on its anchor with them.
        if ctx.teleport || !ctx.grounded || !lag.is_finite() || !speed.is_finite() {
            (lag, speed) = (0.0, 0.0);
        }
        if want == 0.0 && lag.abs() < 1e-5 && speed.abs() < 1e-3 {
            (lag, speed) = (0.0, 0.0);
        }
        self.body_lag = (lag, speed, ctx.mirror);
        if lag != 0.0
            && let Some(root) = self.rig.root.and_then(|r| self.pose.locals.get_mut(r))
        {
            root.t.x += lag;
            rig::world_into(&self.pose, &self.skeleton, &mut self.world);
        }
    }

    /// A tiggy holds its feet on the floor where they stand on its way onto
    /// all fours: its drop, and the fade into its gallop (from its drop, or
    /// off from low, creeping or coiled). The body sets off at the travel's
    /// pace from the first frame, while the clip it leaves has its feet
    /// under it (its rest, its crouch) or on a slower ground (its walk, its
    /// creep): its feet stay put until its clips lift them.
    fn drops_onto_fours(&self) -> bool {
        match self.director.base {
            Base::GallopDrop => true,
            Base::Gallop => self.mixer.base.current().is_some_and(|t| t.eased() < 0.98),
            _ => false,
        }
    }

    /// A melow holds its feet on the floor where they stand while it
    /// strolls (its walk, its first steps, its jog, its turn, its stop, and
    /// the fades between them, from the first frame one is chosen): a
    /// clip's feet are planted on the ground it goes over, and where two
    /// clips blend, or the travel's yaw turns in or out, a foot on the
    /// floor stays put until its clip lifts it.
    fn holds_feet(&self) -> bool {
        if !self.library.has(ClipId::Jog) {
            return false;
        }
        let base = self.director.base;
        if base.is_stroll() || matches!(base, Base::WalkStop | Base::WalkStopRight) {
            return true;
        }
        let stroll = [
            ClipId::WalkWaddle,
            ClipId::WalkStart,
            ClipId::Jog,
            ClipId::WalkTurn,
            ClipId::WalkStop,
            ClipId::WalkStopRight,
        ];
        stroll
            .iter()
            .map(|&clip| self.mixer.base.weight_of(clip))
            .sum::<f32>()
            > 0.05
    }

    /// The antenna chain, from the crown as the springs left it.
    pub(super) fn antenna(
        &mut self,
        scene: &CreatureScene,
        ctx: &Ctx,
        layers: &LayerWeights,
        dt: f32,
    ) {
        let [Some(_), Some(a2), Some(a3), Some(a4), Some(lp)] = self.rig.antenna else {
            return;
        };
        let world = &self.world;
        let p = |i: usize| world[i].transform_point3(Vec3::ZERO);
        let pin = p(a2);
        let targets = [
            p(a3),
            p(a4),
            p(lp),
            world[lp].transform_point3(self.rig.loop_tail),
        ];
        // Screen meters as the model draws them: mirrored, spun about the
        // pivot, lifted; so gravity and inertia act on the creature as the
        // viewer sees it, upside down in a roll too.
        let angle = scene.roll + self.spin;
        let spin = Quat::from_rotation_z(if angle.is_finite() { angle } else { 0.0 });
        let pivot = Vec3::new(0.0, self.pivot(), 0.0);
        let origin = Vec3::new(ctx.pos.x, ctx.pos.y + self.lift, 0.0) + pivot;
        let screen = |v: Vec3| origin + spin * (Vec3::new(ctx.mirror * v.x, v.y, v.z) - pivot);
        let mut wind = Vec3::ZERO;
        if let Some(pointer) = ctx.pointer {
            let d = (pointer.truncate() - targets[2].truncate()).length();
            if d < 0.4 {
                wind = self.pointer_velocity.extend(0.0) * 10.0 * (1.0 - d / 0.4);
            }
        }
        let damp = if self.focus_mode { 3.0 } else { 1.0 };
        // The window's floor, with room for the stem's and the ring's
        // thickness around the bones.
        self.chain.floor = ANTENNA_THICKNESS.map(|t| ctx.pos.y + t);
        let goals = targets.map(screen);
        let mut sim = self.chain.update(screen(pin), goals, wind, damp, dt);
        // The chain swings in the screen's plane: toward or away from the
        // viewer it goes a quarter of a segment at most, or the loop turns
        // edge on and the "o" becomes a stroke.
        let mut before = screen(pin);
        for (point, goal) in sim.iter_mut().zip(goals) {
            let reach = 0.25 * (goal - before).length();
            point.z = point.z.clamp(goal.z - reach, goal.z + reach);
            before = goal;
        }
        let back = |v: Vec3| {
            let v = spin.inverse() * (v - origin) + pivot;
            Vec3::new(ctx.mirror * v.x, v.y, v.z)
        };
        let points = [pin, back(sim[0]), back(sim[1]), back(sim[2]), back(sim[3])];
        let hang = self.mixer.base.weight_of(ClipId::HangTopLoop);
        let w = layers.s.max(0.35) * (1.0 - hang);
        if w <= 1e-4 {
            return;
        }
        let bones = [a2, a3, a4, lp];
        // The loop as the clip turned it, before the chain bends it.
        let clip_loop = rot_of(&self.world[lp]);
        for (k, &bone) in bones.iter().enumerate() {
            let Some(parent) = self.skeleton.joints[bone].parent else {
                continue;
            };
            let parent_world = self.world[parent];
            let local = self.pose.locals[bone];
            let mine = parent_world * local.matrix();
            let h = mine.transform_point3(Vec3::ZERO);
            let child = if k + 1 < bones.len() {
                mine.transform_point3(self.pose.locals[bones[k + 1]].t)
            } else {
                mine.transform_point3(self.rig.loop_tail)
            };
            if !self.rig.simulated.get(bone).copied().unwrap_or(true) {
                continue;
            }
            let q = limit(arc(child - h, points[k + 1] - h), 60.0 * DEG, w);
            let pr = rot_of(&parent_world);
            let mut r = (pr.inverse() * q * pr * local.r).normalize();
            if bone == lp {
                // The loop keeps facing the viewer: of what the chain adds
                // to the clip's turn, all the spin in the screen's plane,
                // 20 degrees at most out of it.
                let added = (q * pr * local.r * clip_loop.inverse()).normalize();
                let r_world = facing(added, 20.0 * DEG) * clip_loop;
                r = (pr.inverse() * r_world).normalize();
            }
            if r.is_finite() {
                self.pose.locals[bone].r = r;
            }
            self.world[bone] = parent_world * self.pose.locals[bone].matrix();
        }
        // What the chain could not bend away (its joints turn 60 degrees at
        // most) rests on the floor: the body rides up on it.
        if ctx.grounded {
            let world = &self.world;
            let posed = [
                world[a3].transform_point3(Vec3::ZERO),
                world[a4].transform_point3(Vec3::ZERO),
                world[lp].transform_point3(Vec3::ZERO),
                world[lp].transform_point3(self.rig.loop_tail),
            ];
            let sunk = posed
                .iter()
                .zip(ANTENNA_THICKNESS)
                .map(|(p, t)| ctx.pos.y + t - screen(*p).y)
                .fold(0.0f32, f32::max);
            if sunk.is_finite() {
                self.lift += sunk;
            }
        }
    }

    /// The face's data bones: gaze, pupils, blinks, the talking mouth, blush,
    /// the thinking freckles, the faces of reactions without a clip.
    pub(super) fn face_layer(
        &mut self,
        scene: &CreatureScene,
        ctx: &Ctx,
        layers: &LayerWeights,
        dt: f32,
    ) {
        let chars = scene.mood.talking.map(|t| {
            if scene.tick != self.talk_tick {
                t.chars_this_tick
            } else {
                0
            }
        });
        self.talk_tick = scene.tick;
        let mouth = self.talk.update(chars, dt, &mut self.talk_rng);
        if mouth.started {
            self.chain.kick(Vec3::new(0.0, 0.3, 0.0));
            self.squash.kick(0.12);
        }
        let face = self.rig.face;
        let look = self.look_out;
        let joy = if scene.petting > 0.5
            || self.delight.is_some()
            || self.director.playing() == Some(Reaction::Done)
            || self.director.base == Base::Rest(Rest::Dance)
        {
            0.05
        } else {
            0.0
        };
        let kicked = self.mixer.base.weight_of(ClipId::GrabbedKick);
        let surprise = 0.10 * self.surprise.max(kicked).clamp(0.0, 1.0);
        let plead = if self.pleading > 0.0 && self.pleading < 8.0 {
            0.08
        } else {
            0.0
        };
        let pupil =
            (1.0 + (joy - surprise + plead) / crate::creature::face::PUPIL_RADIUS).clamp(0.5, 1.6);
        self.pupil
            .follow(self.pupil.value, pupil, 0.0, 1.0, dt, STEP);
        let dw = smooth(self.drowsy_weight);
        let petting = if ctx.grounded { scene.petting } else { 0.0 };
        let delight = self.delight.map(|t| envelope(t, 1.3, 0.1)).unwrap_or(0.0);
        let stretch = self.stretch.map(|t| envelope(t, 0.8, 0.05)).unwrap_or(0.0);
        let puzzled = self.puzzled.map(|t| envelope(t, 1.6, 0.2)).unwrap_or(0.0);
        // Each suds bubble that pops: a quick scrunch, eyes squeezed, mouth
        // wobbly, a little hop of the body. Not while dozing: suds drying by
        // themselves must not jolt a sleeping creature.
        let left = match scene.toy.map(|t| t.kind) {
            Some(ToyKind::Foam { left }) => Some(left),
            _ => None,
        };
        if let (Some(now), Some(was)) = (left, self.toys.foam_left)
            && now < was
            && self.wince.is_none_or(|t| t > 0.6)
            && dw < 0.5
        {
            self.wince = Some(0.0);
            self.squash.kick(0.35);
            self.chain.kick(Vec3::new(0.0, 0.25, 0.0));
        }
        self.toys.foam_left = left;
        let wince = self
            .wince
            .map(|t| envelope(t, WINCE_SECONDS, 0.06))
            .unwrap_or(0.0);
        let coucou = self.coucou.map(coucou_of);
        // A melow's eyes are behind its glasses: its grin carries the coucou
        // too, while it peeks over them (`shades`).
        let shaded = self.library.has(ClipId::LandCool);
        let clock = self.clock;
        let rest = &self.rest;
        let pose = &mut self.pose;
        let mut edit = |bone: Option<usize>, f: &mut dyn FnMut(&mut Vec3, &mut Vec3)| {
            let Some(b) = bone else { return };
            let (Some(local), Some(r)) = (pose.locals.get_mut(b), rest.locals.get(b)) else {
                return;
            };
            let mut d = local.t - r.t;
            f(&mut d, &mut local.s);
            local.t = r.t + d;
        };
        // Turning round, the eyes lead: on the new side from the start.
        let lead = self.turn.map_or(0.0, |t| {
            smooth(t / 0.05) * (1.0 - smooth((t - 0.3) / 0.2)) * 0.7 * self.turn_to * ctx.mirror
        });
        edit(face.gaze, &mut |d, s| {
            d.x = (d.x + look.gaze.x * layers.l + lead).clamp(-1.0, 1.0);
            d.y = (d.y + look.gaze.y * layers.l).clamp(-1.0, 1.0);
            s.x *= self.pupil.value;
        });
        for lid in [face.lid_left, face.lid_right] {
            edit(lid, &mut |d, _| {
                let shape = eye_shape(d.z);
                if matches!(shape, EyeShape::Open | EyeShape::Wide) {
                    d.x = d.x.max(look.blink).max(0.5 * dw);
                    d.y = d.y.max(look.blink * 0.2);
                    if plead > 0.0 {
                        d.y = d.y.max(0.12);
                    }
                }
                if delight > 0.5 {
                    d.z = EyeShape::Happy as u8 as f32;
                } else if stretch > 0.3 {
                    d.z = EyeShape::Wide as u8 as f32;
                }
                if puzzled > 0.2 {
                    d.y = d.y.max(0.2 * puzzled);
                }
                if wince > 0.0 && matches!(eye_shape(d.z), EyeShape::Open | EyeShape::Wide) {
                    d.x = d.x.max(0.34 * wince);
                    d.y = d.y.max(0.3 * wince);
                }
                match coucou {
                    Some(Coucou::Happy) => d.z = EyeShape::Happy as u8 as f32,
                    // Its eyes open on you: whatever lids its way down
                    // played backwards, only a blink over them.
                    Some(Coucou::Smiling) => {
                        d.z = EyeShape::Open as u8 as f32;
                        d.x = look.blink;
                        d.y = look.blink * 0.2;
                    }
                    None => {}
                }
            });
        }
        edit(face.mouth, &mut |d, _| {
            let shape = mouth_shape(d.x);
            if mouth.open > 0.02 && !matches!(shape, MouthShape::Yawn | MouthShape::Chew) {
                d.y = d.y.max(mouth.open);
                if mouth.open > 0.1 {
                    d.x = mouth.shape as u8 as f32;
                }
            } else if delight > 0.5 {
                d.x = MouthShape::OpenSmile as u8 as f32;
                d.y = d.y.max(0.5 * delight);
            } else if coucou == Some(Coucou::Happy) {
                d.x = MouthShape::OpenSmile as u8 as f32;
                d.y = d.y.max(if shaded { 0.7 } else { 0.35 });
                if shaded {
                    // A wide grin under the frame, the glasses down its nose.
                    d.z = d.z.max(COUCOU_GRIN);
                }
            } else if coucou == Some(Coucou::Smiling) {
                d.x = MouthShape::Smile as u8 as f32;
                d.y = 0.0;
                if shaded {
                    d.z = d.z.max(COUCOU_GRIN);
                }
            } else if puzzled > 0.3 || wince > 0.3 {
                d.x = MouthShape::Wobbly as u8 as f32;
            }
        });
        edit(face.fx, &mut |d, _| {
            // A little blush always: at 150 pt the cheeks must read.
            let glad = if coucou.is_some() { 0.5 } else { 0.0 };
            d.x =
                d.x.max(REST_BLUSH)
                    .max(0.85 * petting)
                    .max(0.6 * delight)
                    .max(glad);
            if scene.mood.thinking && d.y <= 1.0 {
                // The loading ring: about one turn a second.
                d.y = 1.0 + (clock * 1.0).fract().min(0.999);
            }
        });
        self.peek_layer(dt);
    }

    /// M: the film, written back into `ctrl_film` and `film_center`.
    pub(super) fn film_layer(
        &mut self,
        scene: &CreatureScene,
        ctx: &Ctx,
        layers: &LayerWeights,
        dt: f32,
    ) -> FilmState {
        let face = self.rig.face.decode(&self.pose, &self.skeleton);
        let mut pop_now = false;
        let mut flash_now = None;
        for &(_, event) in &self.events {
            match event {
                Event::FilmPop => pop_now = true,
                // The berry of the bite is the toy layer's (`toys`).
                Event::FilmFlash => flash_now = Some(Vec3::from(BERRIES[self.berry])),
                Event::Knock => self.film.kick(1.5),
                _ => {}
            }
        }
        if pop_now && face.film_coverage < 0.15 && self.film_shown() < 0.15 {
            // Nothing to pop: it flashes instead (surprised_pop).
            flash_now = Some(Vec3::new(1.0, 0.93, 0.84));
        }
        if let Some(impact) = ctx.landed {
            self.film.kick(-0.35 * impact.min(12.0));
        }
        let input = FilmInput {
            coverage: face.film_coverage,
            bulge: face.film_bulge,
            mode: face.film_mode,
            weight: layers.m,
            push: self.squash.velocity * 0.15 * dt * 30.0,
            pop_now,
            flash_now,
            // Taut while it expects, and until what it catches goes
            // through it.
            taut: match self.reaction {
                Some((Reaction::Expecting, _)) => true,
                Some((Reaction::Catch | Reaction::CatchMany, age)) => {
                    age < FILM_CAUGHT && self.film_shown() > 0.15
                }
                _ => false,
            },
            damp: if scene.mood.focus { 3.0 } else { 1.0 },
        };
        let out = self.film.update(&input, dt, &mut self.film_rng);
        if out.popped {
            let center = self
                .sockets
                .bubble
                .as_ref()
                .map(|s| socket_position(&self.world, s))
                .unwrap_or(HOLE_CENTER);
            self.fx.film_pop(center, &mut self.fx_rng);
        }
        let state = out.state;
        if let Some(b) = self.rig.face.film
            && let (Some(local), Some(rest)) =
                (self.pose.locals.get_mut(b), self.rest.locals.get(b))
        {
            local.t = rest.t + Vec3::new(state.coverage, state.bulge, state.mode as u8 as f32);
        }
        self.rig.translate(
            &self.skeleton,
            &mut self.pose,
            self.rig.film_center,
            Vec3::new(0.0, 0.0, state.bulge * 0.025),
        );
        self.film_coverage = state.coverage;
        if state.mode == FilmMode::Flash && state.flash.is_none() {
            return FilmState {
                flash: Some(Vec3::ONE),
                ..state
            };
        }
        state
    }

    fn film_shown(&self) -> f32 {
        self.film_coverage
    }

    /// Particles and ripples from the clips' events, the petting, the sleep,
    /// the first words of a reply.
    pub(super) fn emit(
        &mut self,
        scene: &CreatureScene,
        ctx: &Ctx,
        layers: &LayerWeights,
        dt: f32,
    ) {
        let world = &self.world;
        let at = |socket: &Option<crate::creature::asset::Socket>, default: Vec3| {
            socket
                .as_ref()
                .map(|s| socket_position(world, s))
                .unwrap_or(default)
        };
        let mouth = at(&self.sockets.mouth, Vec3::new(0.0, 0.518, 0.16));
        let hand = at(&self.sockets.hand_r, Vec3::new(-0.372, 0.25, 0.01));
        let hand_l = at(&self.sockets.hand_l, Vec3::new(0.372, 0.25, 0.01));
        let feet = head(world, self.rig.cog).map_or(0.0, |p| p.x);
        let bubble = at(&self.sockets.bubble, HOLE_CENTER) + Vec3::new(0.0, 0.0, 0.05);
        let chat = at(&self.sockets.chat, Vec3::new(0.0, 1.06, 0.0));
        let hole = head(world, self.rig.hole).unwrap_or(HOLE_CENTER);
        let crown = head(world, self.rig.crown).unwrap_or(Vec3::new(0.0, 0.45, 0.0));
        let tail_tip = at(&self.sockets.tail_tip, hand);
        let glasses = at(&self.sockets.glasses, crown + Vec3::new(0.0, 0.1, 0.3));
        // A sprig's own places (docs/sprig.md, "Bones and sockets").
        let named = |name: &str| {
            self.named_sockets
                .iter()
                .find(|s| s.name == name)
                .map(|s| socket_position(world, s))
        };
        let bud = named("socket_bud").unwrap_or(crown + Vec3::new(0.0, 0.35, 0.0));
        let soil = named("socket_soil").unwrap_or(crown + Vec3::new(0.0, 0.06, 0.06));
        let toy = named("socket_toy").unwrap_or(hand);
        let spout = named("socket_spout");
        let leaves = [named("socket_leaf_L"), named("socket_leaf_R")];
        // A melow's hard landing throws a few drops of juice.
        let juicy = self.library.has(ClipId::LandCool);
        // A sprig sneezes pollen, not soap.
        let potted = self.library.has(ClipId::Bloom);
        let rng = &mut self.fx_rng;
        let fx = &mut self.fx;
        let mut tinged = false;
        for &(clip, event) in &self.events {
            match event {
                // A melow's done is its own (a snap's note, a ting): no
                // jelly's soap bubble.
                Event::ProudBubbleSpawn if juicy => {}
                Event::ProudBubbleSpawn => {
                    // Out of the hole to its side first, then up past the
                    // face (the renderer bends the path): never across it.
                    let v = PROUD_BUBBLE_VELOCITY;
                    fx.spawn(
                        ParticleKind::ProudBubble,
                        bubble,
                        v,
                        0.14,
                        1.6,
                        Some('!'),
                        rng,
                    );
                    fx.sparkles(crown + Vec3::new(0.0, 0.25, 0.1), 2, 0.12, rng);
                }
                Event::FoamDrop => {
                    // Spat out to the side it faces, where the behaviour
                    // lands the suds pile (`behavior::FOAM_AWAY`), clear of
                    // the feet.
                    for i in 0..9 {
                        let a = i as f32 * 2.4;
                        let v = Vec3::new(
                            0.6 + a.cos() * 0.1,
                            rng.range(-0.3, 0.1),
                            0.1 + a.sin() * 0.05,
                        );
                        let size = rng.range(0.02, 0.06);
                        fx.spawn(
                            ParticleKind::Foam,
                            mouth + Vec3::new(0.0, -0.02, 0.02),
                            v,
                            size,
                            1.5,
                            None,
                            rng,
                        );
                    }
                }
                Event::Drip => {
                    let at = hole + Vec3::new(0.0, -0.11, 0.04);
                    fx.spawn(
                        ParticleKind::Droplet,
                        at,
                        Vec3::new(0.0, -0.3, 0.08),
                        0.012,
                        0.7,
                        None,
                        rng,
                    );
                }
                Event::BurpBubble => {
                    let v = Vec3::new(0.02, 0.12, 0.03);
                    fx.spawn(ParticleKind::PetBubble, mouth, v, 0.04, 1.2, None, rng);
                }
                Event::Knock => fx.ripple(hand + Vec3::new(0.0, 0.0, 0.03), 0.004),
                Event::Hiccup => fx.ripple(Vec3::new(0.0, 0.14, 0.15), 0.003),
                Event::ThroughHoop => {
                    self.hoop_miss = ctx
                        .pointer
                        .map(|p| (p.truncate() - hole.truncate()).length())
                        .unwrap_or(f32::INFINITY);
                }
                Event::Branch => {
                    if self.hoop_miss < HOOP_CATCH {
                        self.delight = Some(0.0);
                        fx.sparkles(crown + Vec3::new(0.0, 0.2, 0.1), 3, 0.15, rng);
                    } else if self.director.hoop_chase {
                        self.puzzled = Some(0.0);
                        self.film.fidget(&mut self.film_rng);
                    }
                }
                Event::Shake => self.chain.kick(Vec3::new(1.2, 0.2, 0.0)),
                Event::Snap => self.chain.kick(Vec3::new(0.0, -1.5, 0.0)),
                Event::Sneeze if potted => {
                    // A sprig's: a puff of pollen blown out of its mouth,
                    // toward the viewer and a little to each side.
                    // A fan of it, out and up off its face.
                    for i in 0..7 {
                        let a = i as f32 * 0.4 - 1.2;
                        let v = Vec3::new(a.sin() * 2.0, 0.9 + a.cos() * 0.6, 0.4);
                        let size = rng.range(0.07, 0.09);
                        fx.spawn(
                            ParticleKind::Dust,
                            mouth + Vec3::new(0.02, 0.0, 0.05),
                            v,
                            size,
                            rng.range(0.8, 1.1),
                            Some(POLLEN),
                            rng,
                        );
                    }
                    self.chain.kick(Vec3::new(0.0, -1.2, 0.0));
                }
                Event::Sneeze => {
                    // A spray of tiny bubbles and drops, and the antenna boings.
                    for i in 0..7 {
                        let a = i as f32 * 0.9 - 2.7;
                        let v = Vec3::new(0.35 + a.sin() * 0.12, 0.05 + a.cos() * 0.1, 0.25);
                        let (kind, size) = if i % 2 == 0 {
                            (ParticleKind::PetBubble, rng.range(0.025, 0.04))
                        } else {
                            (ParticleKind::Droplet, 0.012)
                        };
                        fx.spawn(
                            kind,
                            mouth + Vec3::new(0.02, 0.0, 0.04),
                            v,
                            size,
                            0.9,
                            None,
                            rng,
                        );
                    }
                    fx.ripple(Vec3::new(0.0, 0.3, 0.15), 0.005);
                    self.chain.kick(Vec3::new(0.0, -1.2, 0.0));
                }
                Event::Tada => fx.sparkles(crown + Vec3::new(0.0, 0.3, 0.1), 4, 0.2, rng),
                // A caillou's (docs/caillou.md): dust where it lands, a
                // little at the mitten that pats it, sparkles off the
                // crystals. A clunk is a sound (none yet); the crystals'
                // flash is the shader's (`ctrl_geode`).
                Event::DustPuff if clip == ClipId::GallopSkid => {
                    // A tiggy skidding to a stop on its paws: a low spray
                    // of the floor's dust kicked up ahead of them, along
                    // its travel (not tufts of its fur), settling at once.
                    for i in 0..9 {
                        let ahead = rng.range(0.04, 0.26);
                        let at = Vec3::new(feet + ahead, 0.02, rng.range(0.1, 0.24));
                        let back = i % 3 == 0;
                        let v = Vec3::new(
                            if back { -0.3 } else { 1.0 } * rng.range(0.35, 0.8),
                            rng.range(0.08, 0.3),
                            rng.range(-0.05, 0.12),
                        );
                        let size = rng.range(0.07, 0.13);
                        let life = rng.range(0.45, 0.65);
                        fx.spawn(
                            ParticleKind::Dust,
                            at,
                            v,
                            size,
                            life,
                            Some(GROUND_DUST),
                            rng,
                        );
                    }
                }
                Event::DustPuff => {
                    // A burst where it meets the floor: soft puffs thrown
                    // out sideways and a little up, that swell and fade
                    // within about half a second; more and farther after
                    // a hard landing.
                    let hard = ctx
                        .landed
                        .map_or(0.0, |impact| ((impact - 3.0) / 6.0).clamp(0.0, 1.0));
                    let count = 8 + (hard * 4.0) as usize;
                    for i in 0..count {
                        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                        // From under the rim of its shell, out past it
                        // (the window holds 0.6 m each side).
                        let at = Vec3::new(feet + side * rng.range(0.12, 0.24), 0.02, 0.2);
                        let v = Vec3::new(
                            side * rng.range(0.7, 1.1) * (1.0 + 0.2 * hard),
                            rng.range(0.15, 0.45) * (1.0 + 0.3 * hard),
                            rng.range(0.0, 0.15),
                        );
                        let size = rng.range(0.09, 0.15) * (1.0 + 0.25 * hard);
                        fx.spawn(
                            ParticleKind::Dust,
                            at,
                            v,
                            size,
                            rng.range(0.4, 0.6),
                            None,
                            rng,
                        );
                    }
                    if juicy && hard >= 0.5 {
                        // A few drops of juice tossed up and out from
                        // under it, falling back to the floor within its
                        // window (0.6 m either side of its middle).
                        for i in 0..4 {
                            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                            let at = Vec3::new(feet + side * rng.range(0.08, 0.16), 0.06, 0.22);
                            let v = Vec3::new(
                                side * rng.range(0.18, 0.38),
                                rng.range(0.7, 1.1),
                                rng.range(0.0, 0.1),
                            );
                            let size = rng.range(0.032, 0.045);
                            fx.spawn(ParticleKind::Droplet, at, v, size, 0.75, None, rng);
                        }
                    }
                }
                Event::Pat => {
                    let at = if self.events_pats.is_multiple_of(2) {
                        hand
                    } else {
                        hand_l
                    };
                    self.events_pats = self.events_pats.wrapping_add(1);
                    for _ in 0..2 {
                        let v = Vec3::new(rng.range(-0.15, 0.15), rng.range(0.03, 0.1), 0.08);
                        let size = rng.range(0.04, 0.06);
                        fx.spawn(ParticleKind::Dust, at, v, size, 0.5, None, rng);
                    }
                }
                Event::SneezeDust => {
                    // A sneeze from a stone: a puff of dust blown out of its
                    // mouth, toward the viewer and a little to each side.
                    for i in 0..9 {
                        let a = i as f32 * 0.7 - 2.8;
                        let v = Vec3::new(a.sin() * 0.6, 0.08 + a.cos() * 0.1, 0.3);
                        let size = rng.range(0.07, 0.12);
                        fx.spawn(
                            ParticleKind::Dust,
                            mouth + Vec3::new(a.sin() * 0.03, -0.01, 0.06),
                            v,
                            size,
                            rng.range(0.5, 0.8),
                            None,
                            rng,
                        );
                    }
                }
                Event::Sparkle => fx.sparkles(bubble + Vec3::new(0.0, 0.05, 0.05), 2, 0.1, rng),
                // A sprig's (docs/sprig.md, "Clips"): its bud popping open,
                // its pollen, crumbs of its soil, drops off its leaves and
                // from its watering can, the seeds it blows off its puff.
                Event::BloomPop => {
                    fx.spawn(
                        ParticleKind::PopRing,
                        bud + Vec3::new(0.0, 0.0, 0.04),
                        Vec3::ZERO,
                        0.2,
                        0.35,
                        None,
                        rng,
                    );
                    fx.sparkles(bud + Vec3::new(0.0, 0.03, 0.05), 6, 0.11, rng);
                    // A pop of petals, fluttering down: enough of them, big
                    // enough, to read as its proud moment at desktop size.
                    for i in 0..8 {
                        let a = i as f32 * 0.785 + 0.3;
                        let v = Vec3::new(a.cos() * 0.55, 0.35 + 0.25 * a.sin().abs(), 0.1);
                        let size = rng.range(0.062, 0.078);
                        fx.spawn(
                            ParticleKind::Dust,
                            bud + Vec3::new(a.cos() * 0.03, 0.0, 0.05),
                            v,
                            size,
                            rng.range(1.1, 1.4),
                            Some(PETAL),
                            rng,
                        );
                    }
                }
                Event::Pollen => {
                    for i in 0..9 {
                        let a = i as f32 * 0.7;
                        let v = Vec3::new(a.cos() * 0.32, rng.range(0.15, 0.32), 0.08);
                        let size = rng.range(0.062, 0.082);
                        fx.spawn(
                            ParticleKind::Dust,
                            bud + Vec3::new(a.cos() * 0.02, 0.01, 0.04),
                            v,
                            size,
                            rng.range(0.8, 1.1),
                            Some(POLLEN),
                            rng,
                        );
                    }
                }
                Event::Crumbs => {
                    // A few crumbs of soil hop out over its rim and fall.
                    for i in 0..6 {
                        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                        let v = Vec3::new(
                            side * rng.range(0.2, 0.45),
                            rng.range(0.55, 0.9),
                            rng.range(0.02, 0.12),
                        );
                        let size = rng.range(0.022, 0.034);
                        fx.spawn(ParticleKind::Dust, soil, v, size, 1.1, Some(CRUMB), rng);
                    }
                }
                Event::Drops => {
                    for leaf in leaves.iter().flatten() {
                        for _ in 0..3 {
                            let side = leaf.x.signum();
                            let v =
                                Vec3::new(side * rng.range(0.1, 0.3), rng.range(-0.1, 0.15), 0.05);
                            let size = rng.range(0.022, 0.03);
                            fx.spawn(ParticleKind::Droplet, *leaf, v, size, 0.7, None, rng);
                        }
                    }
                }
                // Its can's stream: a few drops out of its rose each pour
                // (a clip keys one every few frames), along its spout and
                // lifted when it points up, so it arcs over its bud and
                // rains on it and its leaves; a splash off its bud.
                Event::Pour => match spout {
                    Some(rose) => {
                        let along = (rose - toy).normalize_or_zero();
                        // Up over its bud, a lively arc; down into its
                        // soil, a slow trickle gone into it.
                        let up = (along.y * 2.0 + 0.4).clamp(0.0, 1.0);
                        let lift = POUR_LIFT * up;
                        let speed = POUR_SPEED * (0.4 + 0.6 * up);
                        for _ in 0..2 {
                            let k = rng.range(0.8, 1.2);
                            let v = Vec3::new(
                                along.x * speed * k + rng.range(-0.05, 0.05),
                                along.y * speed * k + lift * rng.range(0.9, 1.1),
                                along.z * speed * k + 0.04 * up,
                            );
                            let size = rng.range(0.034, 0.04);
                            // Up over its bud: long enough to come back
                            // down on it, never left hanging at the top.
                            let life = rng.range(0.3, 0.36) + 0.52 * up;
                            fx.spawn(ParticleKind::Droplet, rose, v, size, life, None, rng);
                        }
                        if lift > 0.0 && rng.range(0.0, 1.0) < 0.5 {
                            // Splashed off its bud: a little hop, then down
                            // its leaves (never hanging in the air).
                            let side = rng.range(-1.0, 1.0);
                            let v = Vec3::new(0.3 * side, rng.range(0.05, 0.15), 0.06);
                            let at = bud + Vec3::new(0.0, 0.04, 0.03);
                            fx.spawn(ParticleKind::Droplet, at, v, 0.024, 0.6, None, rng);
                        }
                    }
                    None => {
                        for _ in 0..5 {
                            let v = Vec3::new(rng.range(-0.08, 0.08), rng.range(-0.4, -0.15), 0.03);
                            let size = rng.range(0.02, 0.028);
                            fx.spawn(ParticleKind::Droplet, toy, v, size, 0.7, None, rng);
                        }
                    }
                },
                Event::Blow => {
                    for _ in 0..3 {
                        let v = Vec3::new(rng.range(0.05, 0.2), rng.range(0.05, 0.15), 0.05);
                        let size = rng.range(0.03, 0.04);
                        fx.spawn(ParticleKind::Dust, toy, v, size, 1.2, Some(SEED), rng);
                    }
                }
                Event::Tap => fx.sparkles(hand_l + Vec3::new(0.0, 0.03, 0.05), 1, 0.02, rng),
                // A tiggy's (docs/tiggy.md): a small z for a snore, a
                // sparkle where it bites its own tail. A squeak, a roar and
                // a lick are sounds (none yet); the pounce is the leap's,
                // the pebble's fall its clip's.
                Event::Snore => {
                    // Over the curled-up ball, not on its brow: it sleeps
                    // on its side, the mouth low and the head to the right.
                    let p = Vec3::new(
                        mouth.x + 0.10,
                        (mouth.y + 0.22).max(SNORE_OVER),
                        mouth.z + 0.05,
                    );
                    let v = Vec3::new(0.02, 0.07, 0.0);
                    fx.spawn(ParticleKind::ZBubble, p, v, 0.07, 1.8, None, rng);
                }
                Event::Chomp => fx.sparkles(tail_tip + Vec3::new(0.0, 0.03, 0.05), 2, 0.05, rng),
                // A melow's (docs/melow.md): a little star where the light
                // leaves its lenses, a puff at the hand that fires or meets
                // the pointer, a note at a snap or a strum. A sip and the
                // glasses' click are sounds (none yet); the glide is its
                // gait's.
                Event::Ting => {
                    fx.sparkles(glasses + Vec3::new(0.09, 0.03, 0.04), 1, 0.01, rng);
                    tinged = true;
                }
                Event::Pew => fx.sparkles(hand_l + Vec3::new(0.05, 0.02, 0.05), 1, 0.02, rng),
                Event::HighFive => fx.sparkles(hand_l + Vec3::new(0.0, 0.05, 0.05), 2, 0.04, rng),
                // A snap or a strum lets a little note float up from the
                // hand that made it (the renderer draws a sparkle with a
                // note as a note).
                Event::FingerSnap | Event::Strum => {
                    // A snap from the hand that is up; a strum from the
                    // right hand, the left one being on the neck.
                    let left = event == Event::FingerSnap && hand_l.y > hand.y;
                    let (from, side) = if left { (hand_l, 1.0) } else { (hand, -1.0) };
                    // A strum's note every other strum, one at a time, set
                    // off out past its hand and drifting away from its face.
                    let strum = event == Event::Strum;
                    if strum && self.clock - self.note_at < STRUM_NOTE_GAP {
                        continue;
                    }
                    self.note_at = self.clock;
                    let note = if rng.range(0.0, 1.0) < 0.6 {
                        '\u{266A}'
                    } else {
                        '\u{266B}'
                    };
                    let (out, drift) = if strum {
                        (0.16, rng.range(0.12, 0.16))
                    } else {
                        (0.03, rng.range(0.04, 0.10))
                    };
                    let v = Vec3::new(side * drift, rng.range(0.16, 0.22), 0.0);
                    fx.spawn(
                        ParticleKind::Sparkle,
                        from + Vec3::new(side * out, 0.06, 0.06),
                        v,
                        0.085,
                        if strum { 1.1 } else { 1.3 },
                        Some(note),
                        rng,
                    );
                }
                _ => {}
            }
        }
        if let Some(impact) = ctx.landed {
            let a = (impact / 8.0).clamp(0.2, 1.0) * 0.006;
            fx.ripple(Vec3::new(0.0, 0.1, 0.15), a);
        }
        let base = self.director.base;
        if base == Base::Rest(Rest::Pet) && scene.petting > 0.8 {
            self.next_pet_bubble -= dt;
            if self.next_pet_bubble <= 0.0 {
                let p = Vec3::new(rng.range(-0.15, 0.15), 0.72, 0.12);
                let v = Vec3::new(rng.range(-0.03, 0.03), 0.12, 0.02);
                let size = rng.range(0.06, 0.08);
                fx.spawn(ParticleKind::PetBubble, p, v, size, 2.0, None, rng);
                self.next_pet_bubble = rng.range(0.5, 0.9);
            }
        }
        // Ripples follow the stroking pointer over the body.
        if let Some(p) = ctx.pointer {
            let over = p.x.abs() < 0.31 && (0.0..0.77).contains(&p.y);
            self.next_ripple -= dt;
            if over
                && scene.petting > 0.05
                && ctx.pointer_speed > 0.05
                && self.next_ripple <= 0.0
                && ctx.grounded
            {
                let front = Vec3::new(p.x, p.y, 0.16);
                fx.ripple(
                    front,
                    0.003 * (0.5 + scene.petting * 0.5) * layers.r.max(0.5),
                );
                self.next_ripple = 0.22;
            }
            // Through the hole: a giggle.
            let inside = (p.truncate() - hole.truncate()).length() < HOLE_RADIUS * 0.9;
            if inside && !self.in_hole && ctx.grounded && self.giggle <= 0.0 {
                self.giggle = 1.5;
                self.squash.kick(0.7);
                self.crown.kick(Vec3::new(0.0, 0.3, 0.0));
                self.chain.kick(Vec3::new(0.0, 0.6, 0.0));
                fx.ripple(hole + Vec3::new(0.0, HOLE_RADIUS, 0.12), 0.003);
            }
            self.in_hole = inside;
        } else {
            self.in_hole = false;
        }
        // A kind whose sleep snores (a tiggy) has a z on each snore instead.
        let snores = self
            .library
            .events(ClipId::SleepLoop)
            .any(|(e, _)| e == Event::Snore);
        if matches!(base, Base::Sleep | Base::SleepTurn) && !snores {
            self.next_z -= dt;
            if self.next_z <= 0.0 {
                // Born up by the brow, clear of the eyes, big enough for
                // its "z" to read at 1x.
                let p = mouth + Vec3::new(0.12, 0.22, 0.05);
                fx.spawn(
                    ParticleKind::ZBubble,
                    p,
                    Vec3::new(0.02, 0.07, 0.0),
                    0.09,
                    2.0,
                    None,
                    rng,
                );
                self.next_z = 3.0;
            }
        } else {
            self.next_z = 1.2;
        }
        let was_talking = self.seen.is_some_and(|s| s.talking);
        if ctx.talking && !was_talking {
            let v = (chat - bubble) / 0.8;
            fx.spawn(ParticleKind::ChatBubble, bubble, v, 0.10, 0.8, None, rng);
        }
        if self.delight.is_some_and(|t| t <= dt + 1e-4) {
            fx.sparkles(crown + Vec3::new(0.0, 0.25, 0.1), 3, 0.15, rng);
        }
        if tinged {
            self.ting = Some(0.0);
        }
    }

    pub(super) fn shadow(&self, ctx: &Ctx, layers: &LayerWeights) -> ShadowParams {
        let root_y = head(&self.world, self.rig.root).map_or(0.0, |p| p.y.max(0.0));
        let height = (ctx.pos.y + root_y + self.lift).max(0.0);
        let center = head(&self.world, self.rig.cog).map_or(Vec2::ZERO, |p| Vec2::new(p.x, p.z));
        let feet_down = self
            .rig
            .feet
            .iter()
            .all(|&foot| match (foot, head(&self.world, foot)) {
                (Some(f), Some(p)) => p.y < self.rig.rest_world[f].w_axis.y + 0.012,
                _ => true,
            });
        ShadowParams {
            height,
            center,
            feet_planted: ctx.grounded
                && height < 0.01
                && feet_down
                && self.director.base != Base::Roll
                && layers.f + layers.b > 0.2,
        }
    }

    /// The in-plane spin: rolling like a wheel (angle = distance over the
    /// roll radius, 0.33 m for the jelly),
    /// tumbling through the air aimed to land upright, then a wobbly settle
    /// back to upright.
    pub(super) fn spin_layer(&mut self, _scene: &CreatureScene, ctx: &Ctx, dt: f32) {
        let base = self.director.base;
        let rolling = base == Base::Roll;
        let tumbling = ctx.in_air && base == Base::Fall && self.tumble_rate.abs() > 0.0;
        if rolling {
            self.tumble = false;
            self.settling = false;
            self.spin_rate = -ctx.scene_vel.x / self.meta.roll_radius;
            self.spin += self.spin_rate * dt;
        } else if self.dance_spin != 0.0 && ctx.grounded {
            self.tumble = false;
            self.settling = false;
            self.spin_rate = if dt > 0.0 {
                (self.dance_spin - self.spin) / dt
            } else {
                0.0
            };
            self.spin = self.dance_spin;
        } else if ctx.in_air && base == Base::Fall {
            if !self.tumble && self.spin.abs() < 1e-3 {
                // A throw spins it; a drop does not.
                let speed = ctx.vel.length();
                self.tumble_rate = if speed > 3.0 {
                    (-ctx.vel.x / 0.5 * 0.5).clamp(-9.0, 9.0)
                } else {
                    0.0
                };
                self.tumble = true;
                self.settling = false;
                self.tumble_goal = None;
            }
            if tumbling || self.tumble_rate != 0.0 {
                let g = (crate::creature::physics::GRAVITY as f32).max(0.1);
                let vy = ctx.scene_vel.y;
                let y = ctx.pos.y.max(0.0);
                let t = (vy + (vy * vy + 2.0 * g * y).sqrt()) / g;
                if t > 0.08 {
                    // Land upright after whole turns: a strong throw spins
                    // at least once when the flight is long enough for it.
                    let rate = self.tumble_rate;
                    let goal = *self.tumble_goal.get_or_insert_with(|| {
                        let mut turns = (rate * t / TAU).round();
                        if turns == 0.0 && (rate * t).abs() > 1.2 && TAU / t < 16.0 {
                            turns = rate.signum();
                        }
                        turns * TAU
                    });
                    self.spin_rate = (goal - self.spin) / t;
                } else {
                    self.spin_rate = self.tumble_rate;
                }
                self.spin += self.spin_rate * dt;
            }
        } else if self.spin != 0.0 {
            if !self.settling {
                self.spin_base = (self.spin / TAU).round() * TAU;
                self.settle.value = self.spin - self.spin_base;
                self.settle.velocity = self.spin_rate * 0.25;
                self.settling = true;
            }
            self.settle.follow(0.0, 0.0, 0.0, 1.0, dt, STEP);
            self.spin = self.spin_base + self.settle.value;
            if self.settle.value.abs() < 1e-3 && self.settle.velocity.abs() < 1e-2 {
                self.spin = 0.0;
                self.settling = false;
                self.tumble = false;
                self.tumble_rate = 0.0;
            }
            self.spin_rate = 0.0;
        } else {
            self.tumble = false;
            self.tumble_rate = 0.0;
        }
        if !self.spin.is_finite() {
            self.spin = 0.0;
            self.spin_rate = 0.0;
        }
        let angle = _scene.roll + self.spin;
        // The dance's spin hops over the floor on an arc (`spin_hop`), never
        // rolled on its outline's corners, which jolts it up and down.
        let hop = match self.dance_air {
            Some((phrase, bar, spin, mirror)) if ctx.grounded && _scene.roll == 0.0 => {
                let span = (spin_land(spin) - spin.turn).max(1e-3);
                // The angle it is turned by at `p` of the hop, as the dance
                // turns it (`root_layers`).
                let turned = |p: f32| -mirror * TAU * dance_turns(spin.turn + span * p, spin);
                if !matches!(self.dance_hop, Some((key, ..)) if key == phrase) {
                    let from = self.spin_support(turned(0.0));
                    let to = self.spin_support(turned(1.0));
                    let high = hop_height(from, to, |p| self.spin_support(turned(p)));
                    self.dance_hop = Some((phrase, from, to, high));
                }
                self.dance_hop
                    .map(|(_, from, to, high)| spin_hop((bar - spin.turn) / span, from, to, high))
            }
            _ => {
                self.dance_hop = None;
                None
            }
        };
        self.lift = if let Some(hop) = hop {
            hop
        } else if ctx.grounded && angle.abs() > 1e-4 {
            if self.meta.rigid {
                // A stone rolls on its shell only while its legs are
                // tucked in (`roll_loop`); its tuck in (`roll_start`) puts
                // the shell on the floor itself, the runtime's lowering
                // taking over as it fades out; anything else (the roll's
                // end settling, a dance's spin) turns it on its feet,
                // never through the floor.
                let start = self.mixer.base.weight_of(ClipId::RollStart);
                let rolled = self.mixer.base.weight_of(ClipId::RollLoop).min(1.0 - start);
                let on_feet = (1.0 - start - rolled).max(0.0);
                let tucked = rolled / (rolled + on_feet).max(1e-4);
                self.outline.support_tucked(angle, self.pivot(), tucked) * (rolled + on_feet)
            } else {
                self.outline.support(angle, self.pivot())
            }
        } else {
            0.0
        };
        if rolling {
            // Keep the angle small; only its value modulo a turn shows.
            self.spin = self.spin.rem_euclid(TAU);
            if self.spin > PI {
                self.spin -= TAU;
            }
        }
    }

    /// The lift that keeps its body over the floor turned by `angle`, on
    /// its feet as it dances (a stone with its legs out).
    fn spin_support(&self, angle: f32) -> f32 {
        let pivot = self.pivot();
        let body = if self.meta.rigid {
            self.outline.support_tucked(angle, pivot, 0.0)
        } else {
            self.outline.support(angle, pivot)
        };
        // The outline leaves the antenna out (the springs own it): turned
        // over, its loop would be the lowest point, so it counts too, at
        // rest, a little thick.
        let [_, _, Some(a3), Some(a4), Some(lp)] = self.rig.antenna else {
            return body;
        };
        let rest = &self.rig.rest_world;
        let points = [
            rest[a3].transform_point3(Vec3::ZERO),
            rest[a4].transform_point3(Vec3::ZERO),
            rest[lp].transform_point3(Vec3::ZERO),
            rest[lp].transform_point3(self.rig.loop_tail),
        ];
        let (sin, cos) = angle.sin_cos();
        points
            .iter()
            .map(|p| -(pivot + p.x * sin + (p.y - pivot) * cos) + 0.02)
            .fold(body, f32::max)
    }

    pub(super) fn remember(&mut self, ctx: &Ctx) {
        self.focus_mode = self.mixer.base.weight_of(ClipId::FocusLoop) > 0.5;
        self.seen = Some(Seen {
            position: ctx.pos,
            in_air: ctx.in_air,
            mirror: ctx.mirror,
            facing: ctx.facing,
            pointer: ctx.pointer_screen,
            talking: ctx.talking,
        });
    }
}

/// `x` as is up to `knee`, then easing into `max` (both positive).
fn soft_limit(x: f32, knee: f32, max: f32) -> f32 {
    let a = x.abs();
    if a <= knee || max <= knee {
        return x.clamp(-max, max);
    }
    let room = max - knee;
    x.signum() * (knee + room * ((a - knee) / room).tanh())
}

/// The window is sacred (docs/creature.md): the hole never closes below 0.6 of its
/// rest aperture, whatever the clip and the squash do to the cog.
fn keep_window_open(rig: &Rig, pose: &mut crate::creature::pose::Pose) {
    let (Some(cog), Some(hole)) = (rig.cog, rig.hole) else {
        return;
    };
    let cog_s = pose.locals[cog].s;
    let w = rig.rest_rot[hole];
    let local = pose.locals[hole].s;
    let to_world = |v: Vec3| {
        // Each local axis lands on one creature axis.
        let mut out = Vec3::ONE;
        for (i, e) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().enumerate() {
            let a = (w * e).abs();
            let k = if a.x >= a.y && a.x >= a.z {
                0
            } else if a.y >= a.z {
                1
            } else {
                2
            };
            out[k] = v[i];
        }
        out
    };
    let world = cog_s * to_world(local);
    let fix = Vec3::new(
        (0.6 / world.x.max(1e-4)).max(1.0),
        (0.6 / world.y.max(1e-4)).max(1.0),
        1.0,
    );
    if fix != Vec3::ONE {
        pose.locals[hole].s *= super::rig::local_scale(w, fix);
    }
}

/// The face of its "coucou" back from hiding, by the seconds since it
/// started up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Coucou {
    /// Eyes "^", an open smile: up and landing.
    Happy,
    /// Eyes open on you, a smile.
    Smiling,
}

fn coucou_of(t: f32) -> Coucou {
    if t < COUCOU_HAPPY {
        Coucou::Happy
    } else {
        Coucou::Smiling
    }
}
