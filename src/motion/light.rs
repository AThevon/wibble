//! A plant's lean toward the light over its clips (docs/sprig.md, "The
//! lean toward the light"; the meta's `light_lean` and `leaves`).
//!
//! The pointer is its sun: near it and moving slowly, its stem, its bud
//! and its leaves turn their tops toward it (each bone of `across` by its
//! degrees times the light's sideways part, each petiole of `up` lifted by
//! its degrees times the light's upward part); otherwise they lean a
//! little toward the top of the screen, as toward the sky. Late at night,
//! or left alone a long while (`Director::alone`), its leaves sink toward
//! their `droop` pose and its bud bows: a little wilted, never folded.
//!
//! A clip that leans itself keys `ctrl_light` (x across, y up, the same
//! units): the engine adds only what it lacks toward its own light, so a
//! bask is aimed at the pointer and never leans twice. A clip that owns
//! the plant (folded asleep, hugging its rim, falling, hidden) keys
//! `ctrl_light.z` to 1 and is left alone. Everything eases in over about
//! 0.4 s, and the light flips with the facing so the plant on screen never
//! jumps when it turns round.

use glam::{Quat, Vec2, Vec3};

use crate::creature::asset::Skeleton;
use crate::creature::pose::Pose;
use crate::creature::scene::{CreatureScene, SceneActivity};

use super::meta::{LightLean, Meta};
use super::rig::Rig;
use super::spring::Spring;
use super::{Animator, Base};

/// The pointer is its sun within this far of its plant's middle (m), its
/// middle this high over its feet (m), moving slower than this (m/s); its
/// pull is whole within [`SUN_FULL`] and fades out to the edge.
const SUN_REACH: f32 = 1.8;
const SUN_FULL: f32 = 0.9;
const PLANT_MIDDLE: f32 = 0.62;
const SUN_SLOW: f32 = 0.6;
/// With no sun near: a little lean up, toward the top of the screen.
const SKY: Vec2 = Vec2::new(0.0, 0.45);
/// A sun beside it or under it still lifts its leaves this much: they
/// reach toward it, never sink to it.
const SUN_LIFT: f32 = 0.35;
/// How far it droops late at night, and when left alone (0 none, 1 its
/// leaves at their whole `droop` pose).
const NIGHT_DROOP: f32 = 0.6;
const ALONE_DROOP: f32 = 0.8;
/// Its bud's bow at a whole droop, radians, down its stem's last bones.
const BOW: [(&str, f32); 3] = [("stem_02", 0.07), ("stem_03", 0.12), ("bud", 0.3)];
/// The ease of its lean (Hz, damping: settled in about 0.4 s) and of its
/// droop (slower: a plant wilts and perks up over a second or two).
const LEAN_HZ: f32 = 1.6;
const LEAN_DAMPING: f32 = 0.95;
const DROOP_HZ: f32 = 0.35;
const DROOP_DAMPING: f32 = 1.0;
/// Steps of the springs, at most.
const STEP: f32 = 1.0 / 240.0;

/// A leaf's bones and axes, in the skeleton.
#[derive(Clone, Debug)]
struct LeafBones {
    petiole: usize,
    blade: usize,
    lift: Vec3,
    swing: Vec3,
    roll: Vec3,
    /// Its `droop` pose: lift, swing, roll, radians.
    droop: Vec3,
}

/// The lean's state.
#[derive(Clone, Debug)]
pub(super) struct Light {
    across: Vec<(usize, f32)>,
    up: Vec<(usize, f32, Vec3)>,
    leaves: Vec<LeafBones>,
    petiole_share: Vec3,
    bow: Vec<(usize, f32)>,
    ctrl: Option<usize>,
    /// The engine's light, creature space (x across, y up).
    lean: Spring<Vec3>,
    droop: Spring<f32>,
    mirror: Option<f32>,
}

impl Light {
    /// The lean of a kind whose meta has one, its bones in the skeleton.
    pub fn new(skeleton: &Skeleton, meta: &Meta) -> Option<Self> {
        let lean: &LightLean = meta.light.as_ref()?;
        let across = lean
            .across
            .iter()
            .filter_map(|(bone, deg)| Some((skeleton.find(bone)?, deg.to_radians())))
            .collect::<Vec<_>>();
        let up = lean
            .up
            .iter()
            .filter_map(|(bone, deg, axis)| Some((skeleton.find(bone)?, deg.to_radians(), *axis)))
            .collect();
        let leaves = lean
            .leaves
            .iter()
            .zip(&lean.droop)
            .filter_map(|(leaf, droop)| {
                Some(LeafBones {
                    petiole: skeleton.find(&leaf.petiole)?,
                    blade: skeleton.find(&leaf.blade)?,
                    lift: leaf.lift,
                    swing: leaf.swing,
                    roll: leaf.roll,
                    droop: Vec3::new(
                        droop.x.to_radians(),
                        droop.y.to_radians(),
                        droop.z.to_radians(),
                    ),
                })
            })
            .collect();
        let bow = BOW
            .iter()
            .filter_map(|&(bone, angle)| Some((skeleton.find(bone)?, angle)))
            .collect();
        (!across.is_empty()).then(|| Self {
            across,
            up,
            leaves,
            petiole_share: lean.petiole_share,
            bow,
            ctrl: skeleton.find("ctrl_light"),
            lean: Spring::new(SKY.extend(0.0), LEAN_HZ, LEAN_DAMPING),
            droop: Spring::new(0.0, DROOP_HZ, DROOP_DAMPING),
            mirror: None,
        })
    }

    /// Where its light is this frame (creature space: x across, y up),
    /// from the pointer (creature meters from its feet, and its speed).
    pub fn target(pointer: Option<Vec3>, pointer_speed: f32) -> Vec2 {
        let Some(p) = pointer.filter(|p| p.is_finite()) else {
            return SKY;
        };
        let to = Vec2::new(p.x, p.y - PLANT_MIDDLE);
        let distance = to.length();
        if distance > SUN_REACH || distance < 1e-3 || pointer_speed > SUN_SLOW {
            return SKY;
        }
        let pull = ((SUN_REACH - distance) / (SUN_REACH - SUN_FULL)).clamp(0.0, 1.0);
        let toward = to / distance;
        let sun = Vec2::new(toward.x, toward.y.max(SUN_LIFT));
        SKY.lerp(sun, pull)
    }

    /// Leans the plant in `pose` toward `light` (creature space), drooped
    /// by `droop` (0 .. 1), as much as `free` lets it (0 the clip owns it).
    #[allow(clippy::too_many_arguments)]
    pub fn apply(
        &mut self,
        rig: &Rig,
        skeleton: &Skeleton,
        rest: &Pose,
        pose: &mut Pose,
        light: Vec2,
        droop: f32,
        free: f32,
        mirror: f32,
        dt: f32,
    ) {
        if self.mirror.is_some_and(|m| m != mirror) {
            // Turned round: the light stays where it was on the screen.
            self.lean.value.x = -self.lean.value.x;
            self.lean.velocity.x = -self.lean.velocity.x;
        }
        self.mirror = Some(mirror);
        // What the clip keys: its own lean, and whether it owns the plant.
        let keyed = self
            .ctrl
            .and_then(|i| Some(pose.locals.get(i)?.t - rest.locals.get(i)?.t))
            .filter(|d| d.is_finite())
            .unwrap_or(Vec3::ZERO);
        let held = keyed.z.clamp(0.0, 1.0);
        let free = (free * (1.0 - held)).clamp(0.0, 1.0);
        let target = (light * (1.0 - 0.6 * droop)).extend(0.0);
        self.lean.follow(target, target, Vec3::ZERO, 1.0, dt, STEP);
        self.droop.follow(droop, droop, 0.0, 1.0, dt.max(0.0), STEP);
        if !self.lean.value.is_finite() {
            self.lean.reset(SKY.extend(0.0));
        }
        if !self.droop.value.is_finite() {
            self.droop.reset(0.0);
        }
        if free <= 1e-4 {
            return;
        }
        // Only what the clip's own lean lacks: a clip that lifts its leaves
        // to the light (a bask) keeps them lifted.
        let mut add = self.lean.value.truncate() - keyed.truncate();
        if keyed.y > 0.0 {
            add.y = add.y.max(0.0);
        }
        let add = add * free;
        let wilt = self.droop.value.clamp(0.0, 1.0) * free;
        for &(bone, angle) in &self.across {
            // Its top toward +X turns about -Z.
            let q = Quat::from_rotation_z(-angle * add.x);
            rig.rotate(skeleton, pose, Some(bone), q);
        }
        for &(bone, angle, axis) in &self.up {
            let q = Quat::from_axis_angle(axis, angle * add.y);
            rig.rotate(skeleton, pose, Some(bone), q);
        }
        if wilt > 1e-4 {
            let share = self.petiole_share;
            for leaf in &self.leaves {
                let pose_of = |share: Vec3| {
                    let a = leaf.droop * share * wilt;
                    Quat::from_axis_angle(leaf.lift, a.x)
                        * Quat::from_axis_angle(leaf.swing, a.y)
                        * Quat::from_axis_angle(leaf.roll, a.z)
                };
                rig.rotate(skeleton, pose, Some(leaf.petiole), pose_of(share));
                rig.rotate(skeleton, pose, Some(leaf.blade), pose_of(Vec3::ONE - share));
            }
            for &(bone, angle) in &self.bow {
                // Bowed toward the viewer and down: its top toward +Z.
                rig.rotate(
                    skeleton,
                    pose,
                    Some(bone),
                    Quat::from_rotation_x(angle * wilt),
                );
            }
        }
    }
}

impl Animator {
    /// A plant's lean toward the light over its clips (a kind with one).
    pub(super) fn light_layer(
        &mut self,
        scene: &CreatureScene,
        pointer: Option<Vec3>,
        pointer_speed: f32,
        dt: f32,
    ) {
        let Some(light) = &mut self.light else {
            return;
        };
        let mirror = if scene.facing < 0.0 { -1.0 } else { 1.0 };
        // In the air, held, clinging or hidden its clips have it; at rest
        // and on its way the light does.
        let free = match scene.activity {
            SceneActivity::Held
            | SceneActivity::Falling
            | SceneActivity::Clinging
            | SceneActivity::Hiding => 0.0,
            _ if matches!(self.director.base, Base::Sleep | Base::SleepEnter) => 0.0,
            _ => 1.0,
        };
        let alone = (self.director.alone / super::director::ALONE_AFTER).clamp(0.0, 1.0);
        let droop = if scene.mood.night { NIGHT_DROOP } else { 0.0 }.max(if alone >= 1.0 {
            ALONE_DROOP
        } else {
            0.0
        });
        let target = Light::target(pointer, pointer_speed);
        light.apply(
            &self.rig,
            &self.skeleton,
            &self.rest,
            &mut self.pose,
            target,
            droop,
            free,
            mirror,
            dt,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_sun_is_the_pointer_near_and_slow_else_the_sky() {
        assert_eq!(Light::target(None, 0.0), SKY);
        // Right beside its leaves, still: straight at it.
        let beside = Light::target(Some(Vec3::new(0.5, PLANT_MIDDLE, 0.45)), 0.1);
        assert!(
            (beside - Vec2::new(1.0, SUN_LIFT)).length() < 1e-5,
            "{beside}"
        );
        // Overhead on its other side: up and to that side.
        let over = Light::target(Some(Vec3::new(-0.3, 1.2, 0.45)), 0.1);
        assert!(over.x < 0.0 && over.y > 0.8);
        // Far, or darting about: the sky.
        assert_eq!(Light::target(Some(Vec3::new(3.0, 0.5, 0.45)), 0.1), SKY);
        assert_eq!(Light::target(Some(Vec3::new(0.5, 0.6, 0.45)), 2.0), SKY);
        // Fading out toward the edge of its reach.
        let edge = Light::target(Some(Vec3::new(1.6, PLANT_MIDDLE, 0.45)), 0.1);
        assert!(edge.x > 0.0 && edge.x < 0.5, "{edge}");
    }
}
