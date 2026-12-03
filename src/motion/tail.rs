//! A tiggy's tail and ears over its clips (docs/tiggy.md, "In the app"),
//! and a melow's stem and leaf (docs/melow.md, "In the app"): its stem
//! sways as a tail does when the body is moved, on the meta's `stem`
//! spring, its leaf last, and swings round when it turns round.
//!
//! The clips bake the tail's follow-through; over them the engine adds
//! what only it knows: the tail's sway when the body is moved (a walk
//! starting, a drag, a throw), a spring of the meta's `tail.secondary`
//! whose bend grows down the chain, and a lazy swish, a wave down the
//! chain each bone `phase_step` later and a fifth wider, as much as the
//! clip's `ctrl_tail.x` allows. When the creature turns round (the model
//! is mirrored), the tail does not jump to its other side: it starts where
//! it was and swings across behind the body (a yaw about its root, from
//! half a turn back to none; a melow's stem and leaf slower, over half a
//! second). A tiggy's tail swings about the creature's up, whatever the
//! body's pitch (on all fours it is pitched far over), from the yaw that
//! shows it where it was: streaming out behind, it barely moves; out to a
//! side, it swings half a turn round the back. The ears twitch now and then (`ear_twitch`
//! played over the ears alone), idle or asleep.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Mat4, Quat, Vec3};

use crate::creature::asset::Skeleton;
use crate::creature::pose::Pose;

use super::meta::{ClipId, Meta};
use super::mixer::Library;
use super::rig::Rig;
use super::spring::Spring;
use super::{Animator, Base, Rest};

/// Radians of sway a second per m/s of change in the body's speed, and the
/// most the sway bends the tail.
const SWAY_GAIN: f32 = 2.4;
const SWAY_MAX: f32 = 0.6;
/// The sway's share of each bone, root to tip (summing to one).
const SWAY_SHARE: [f32; 5] = [0.10, 0.16, 0.22, 0.26, 0.26];
/// The swish: its rate (Hz) and each bone's bend at full swish (radians).
const SWISH_HZ: f32 = 0.9;
const SWISH: f32 = 0.07;
/// Steps of the sway's spring, at most.
const STEP: f32 = 1.0 / 240.0;
/// A tiggy's tail swings round behind it over this long (s) after a turn,
/// eased in and out (no kick as it starts, whipped round with the body).
const SWING: f32 = 0.4;
/// The swing across behind the body after a turn: its spring (Hz, damping).
const CROSS_HZ: f32 = 1.9;
const CROSS_DAMPING: f32 = 0.72;
/// A melow's stem and leaf swing round slower, over half a second or so:
/// a lock of hair lagging an easy pivot, not a snap from side to side.
const STEM_CROSS_HZ: f32 = 0.85;
const STEM_CROSS_DAMPING: f32 = 0.8;
/// How far (radians) a tiggy's tail swings up off its crouch's, halfway
/// into its gallop.
const OFF_LIFT: f32 = 0.9;
/// Seconds between two ear twitches, a range.
const EAR_TWITCH_EVERY: (f32, f32) = (5.0, 14.0);

/// The tail's state.
#[derive(Clone, Debug)]
pub(super) struct Tail {
    bones: Vec<usize>,
    ctrl: Option<usize>,
    sway: Spring<f32>,
    phase: f32,
    phase_step: f32,
    /// The body's speed last frame (creature m/s, sideways).
    speed: Option<f32>,
    /// The yaw (radians, about the creature's up) still to swing through
    /// after a turn round, and the mirror it was drawn with last frame.
    cross: Spring<f32>,
    mirror: Option<f32>,
    /// A tiggy's tail: its swing about the creature's up from where it
    /// shows (else, a melow's stem: half a turn about its parent's up).
    upright: bool,
    /// Radians the tail is swung up, about its root, this frame.
    lift: f32,
    /// A tiggy's swing round: the yaw it started from and seconds into it.
    swing: Option<(f32, f32)>,
}

impl Tail {
    /// The tail of a kind whose meta has one (else its stem), its bones in
    /// the skeleton.
    pub fn new(skeleton: &Skeleton, meta: &Meta) -> Option<Self> {
        let tail = meta.tail.as_ref().or(meta.stem.as_ref())?;
        let (cross_hz, cross_damping) = if meta.tail.is_some() {
            (CROSS_HZ, CROSS_DAMPING)
        } else {
            (STEM_CROSS_HZ, STEM_CROSS_DAMPING)
        };
        let bones: Vec<usize> = tail.bones.iter().filter_map(|b| skeleton.find(b)).collect();
        (!bones.is_empty()).then(|| Self {
            bones,
            ctrl: skeleton.find("ctrl_tail"),
            sway: Spring::new(0.0, tail.hz, tail.damping),
            phase: 0.0,
            phase_step: tail.phase_step,
            speed: None,
            cross: Spring::new(0.0, cross_hz, cross_damping),
            mirror: None,
            upright: meta.tail.is_some(),
            lift: 0.0,
            swing: None,
        })
    }

    /// Bends the tail in `pose`: `speed` the body's sideways speed in
    /// creature m/s, `mirror` -1 drawn mirrored (facing left) else 1,
    /// `weight` how much the springs are on (layer S); `world` the pose's
    /// joints in creature space, as the clips and the body left them.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(
        &mut self,
        rig: &Rig,
        skeleton: &Skeleton,
        rest: &Pose,
        pose: &mut Pose,
        world: &[Mat4],
        speed: f32,
        mirror: f32,
        weight: f32,
        dt: f32,
    ) {
        if self.mirror.is_some_and(|m| m != mirror) {
            // Mirrored: turned back so it shows where it was, then round
            // through the back. Turned again mid-swing, it swings back the
            // way it came.
            let heading = self.heading(world);
            match heading {
                Some(a) if self.upright => {
                    let from = cross_from(a, self.cross.value);
                    self.cross.value = from;
                    self.swing = Some((from, 0.0));
                }
                // Half a turn (a negative yaw takes a tail out on its right
                // side behind it).
                _ => {
                    self.cross.value = -PI - self.cross.value;
                    self.cross.velocity = -self.cross.velocity;
                }
            }
        }
        self.mirror = Some(mirror);
        if let Some((from, t)) = &mut self.swing {
            *t += dt.max(0.0);
            let k = (*t / SWING).clamp(0.0, 1.0);
            self.cross.value = *from * (1.0 - k * k * k * (k * (k * 6.0 - 15.0) + 10.0));
            self.cross.velocity = 0.0;
            if k >= 1.0 {
                self.swing = None;
            }
        } else {
            self.cross.follow(0.0, 0.0, 0.0, 1.0, dt, STEP);
        }
        if let Some(&root) = self.bones.first()
            && self.cross.value.abs() > 1e-4
            && self.cross.value.is_finite()
        {
            let yaw = Quat::from_rotation_y(self.cross.value);
            if self.upright {
                // About the creature's up through its root, the body's
                // pitch and lean undone: on all fours too it swings level.
                let parent = skeleton.joints[root]
                    .parent
                    .and_then(|p| world.get(p))
                    .map(|m| m.to_scale_rotation_translation().1)
                    .unwrap_or(Quat::IDENTITY);
                if let Some(local) = pose.locals.get_mut(root) {
                    local.r = (parent.inverse() * yaw * parent * local.r).normalize();
                }
            } else {
                rig.rotate(skeleton, pose, Some(root), yaw);
            }
        }
        if let (Some(&root), Some(a)) = (self.bones.first(), self.heading(world))
            && self.lift > 1e-4
            && self.lift.is_finite()
        {
            // Up toward the creature's up, about the level axis across the
            // way it points.
            let across = Vec3::Y.cross(Vec3::new(a.sin(), 0.0, a.cos()));
            let up = Quat::from_axis_angle(across, -self.lift);
            let parent = skeleton.joints[root]
                .parent
                .and_then(|p| world.get(p))
                .map(|m| m.to_scale_rotation_translation().1)
                .unwrap_or(Quat::IDENTITY);
            if let Some(local) = pose.locals.get_mut(root) {
                local.r = (parent.inverse() * up * parent * local.r).normalize();
            }
        }
        let speed = if speed.is_finite() { speed } else { 0.0 };
        if let Some(last) = self.speed {
            self.sway.kick((speed - last) * SWAY_GAIN);
        }
        self.speed = Some(speed);
        self.sway.follow(0.0, 0.0, 0.0, 1.0, dt, STEP);
        self.sway.value = self.sway.value.clamp(-SWAY_MAX, SWAY_MAX);
        self.phase = (self.phase + dt * SWISH_HZ * TAU).rem_euclid(TAU);
        let swish = self
            .ctrl
            .and_then(|i| Some(pose.locals.get(i)?.t.x - rest.locals.get(i)?.t.x))
            .unwrap_or(0.0)
            .clamp(0.0, 1.0);
        let weight = weight.clamp(0.0, 1.0);
        for (i, &bone) in self.bones.iter().enumerate() {
            let share = SWAY_SHARE.get(i).copied().unwrap_or(0.26);
            let wave = (self.phase - i as f32 * self.phase_step).sin();
            let angle =
                weight * (share * self.sway.value) + swish * SWISH * (1.0 + 0.2 * i as f32) * wave;
            if angle != 0.0 && angle.is_finite() {
                rig.rotate(skeleton, pose, Some(bone), Quat::from_rotation_z(angle));
            }
        }
    }
}

impl Tail {
    /// Which way the tail points from its root, seen from above (radians
    /// about the creature's up, 0 toward the viewer, half a turn straight
    /// back), from its first bone to its last; `None` when it stands
    /// straight up.
    fn heading(&self, world: &[Mat4]) -> Option<f32> {
        let at = |i: usize| world.get(*self.bones.get(i)?).map(|m| m.w_axis.truncate());
        let d: Vec3 = at(self.bones.len() - 1)? - at(0)?;
        (d.x.hypot(d.z) > 1e-3).then(|| d.x.atan2(d.z))
    }
}

/// The yaw (radians about the creature's up) a tail heading `a` needs,
/// drawn mirrored now, to show where it showed with the yaw `last` before:
/// the way back to none that goes round behind the body, never across its
/// front, unless that is more than half a turn longer.
fn cross_from(a: f32, last: f32) -> f32 {
    // Mirrored, a heading h shows as -h: it showed as a + last, so it
    // must be at -(a + last), a yaw of -2a - last, a whole turn either way.
    let c = (-2.0 * a - last + PI).rem_euclid(TAU) - PI;
    // Its heading swings from a + c to a: across the front (0) or round
    // the back (half a turn)?
    let (lo, hi) = if c < 0.0 { (a + c, a) } else { (a, a + c) };
    let front = [0.0, TAU, -TAU].iter().any(|x| (lo..=hi).contains(x));
    if front && c.abs() >= FRAC_PI_2 {
        c - c.signum() * TAU
    } else {
        c
    }
}

/// The ears' twitch: `ear_twitch` played over the ears alone.
#[derive(Clone, Debug)]
pub(super) struct EarTwitch {
    ears: [Option<usize>; 2],
    /// The ears' rotations on the clip's first frame: the twitch is what
    /// it turns them by from there.
    start: [Quat; 2],
    scratch: Pose,
    /// Seconds into a twitch, and to the next.
    playing: Option<f32>,
    next: f32,
}

impl EarTwitch {
    pub fn new(skeleton: &Skeleton, library: &Library, rest: &Pose) -> Option<Self> {
        if !library.has(ClipId::EarTwitch) {
            return None;
        }
        let ears = [skeleton.find("ear_L"), skeleton.find("ear_R")];
        let mut scratch = rest.clone();
        library.sample(ClipId::EarTwitch, 0.0, rest, &mut scratch);
        let start = ears.map(|ear| {
            ear.and_then(|i| scratch.locals.get(i))
                .map_or(Quat::IDENTITY, |t| t.r)
        });
        Some(Self {
            ears,
            start,
            scratch,
            playing: None,
            next: EAR_TWITCH_EVERY.0,
        })
    }
}

impl Animator {
    /// The tail's sway and swish over the clip (a kind with a tail).
    pub(super) fn tail_layer(&mut self, speed: f32, mirror: f32, weight: f32, dt: f32) {
        // A tiggy off from its crouch into its gallop: its tail, low round
        // its side, swings up over the crossfade before it streams out
        // behind, never whipped straight back along the floor.
        let off = self
            .mixer
            .base
            .current()
            .filter(|t| t.clip == ClipId::Gallop);
        let crouched =
            self.mixer.base.tracks.iter().any(|t| {
                matches!(t.clip, ClipId::ButtWiggle | ClipId::StalkCrouch) && t.weight > 0.0
            });
        let lift = match off {
            Some(track) if crouched => (PI * track.eased()).sin() * OFF_LIFT,
            _ => 0.0,
        };
        if let Some(tail) = &mut self.tail {
            tail.lift = lift;
            tail.apply(
                &self.rig,
                &self.skeleton,
                &self.rest,
                &mut self.pose,
                &self.world,
                speed,
                mirror,
                weight,
                dt,
            );
        }
    }

    /// Now and then, idle or asleep, an ear twitch over the clip.
    pub(super) fn ear_layer(&mut self, dt: f32) {
        let Some(twitch) = &mut self.ear_twitch else {
            return;
        };
        let calm = matches!(
            self.director.base,
            Base::Rest(Rest::Idle | Rest::Think | Rest::Focus | Rest::Quiet)
                | Base::Fidget
                | Base::Sleep
        );
        if twitch.playing.is_none() {
            if !calm || self.reaction.is_some() {
                return;
            }
            twitch.next -= dt;
            if twitch.next > 0.0 {
                return;
            }
            twitch.next = self.rng.range(EAR_TWITCH_EVERY.0, EAR_TWITCH_EVERY.1);
            twitch.playing = Some(0.0);
        }
        let Some(t) = twitch.playing else {
            return;
        };
        self.library
            .sample(ClipId::EarTwitch, t, &self.rest, &mut twitch.scratch);
        for (ear, start) in twitch.ears.iter().zip(twitch.start) {
            let Some(i) = *ear else { continue };
            let (Some(now), Some(local)) =
                (twitch.scratch.locals.get(i), self.pose.locals.get_mut(i))
            else {
                continue;
            };
            local.r = (now.r * start.inverse() * local.r).normalize();
        }
        let t = t + dt;
        twitch.playing = (t < self.library.duration(ClipId::EarTwitch)).then_some(t);
    }
}
