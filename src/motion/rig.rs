//! The bones the procedural layers move, looked up once, and the helpers
//! that move a bone in creature axes whatever its own axes are.
//!
//! The export gives many bones rotated rest frames (the hole, the eyes and
//! cheeks point +Z, the belly bar and legs point down): a layer says what it
//! wants in creature space (glTF: +X the creature's left, +Y up, +Z toward
//! the viewer) and these helpers turn it into the bone's local transform.

use glam::{Mat4, Quat, Vec3};

use crate::creature::asset::{CreatureAsset, Skeleton};
use crate::creature::face::FaceRig;
use crate::creature::pose::{Pose, Transform};

use super::meta::Meta;

/// Every named bone the motion engine drives; `None` when the asset lacks it.
#[derive(Clone, Debug)]
pub struct Rig {
    pub root: Option<usize>,
    pub cog: Option<usize>,
    pub belly_bar: Option<usize>,
    pub crown: Option<usize>,
    /// antenna_01 to antenna_04, then antenna_loop.
    pub antenna: [Option<usize>; 5],
    pub cheeks: [Option<usize>; 2],
    pub eyes: [Option<usize>; 2],
    pub hole: Option<usize>,
    pub film_center: Option<usize>,
    pub legs: [Option<usize>; 2],
    pub feet: [Option<usize>; 2],
    pub arms: [Option<usize>; 2],
    pub hands: [Option<usize>; 2],
    /// A melow's glasses: the bone, and its local transform lowered all
    /// the way (from its rest, as the clips key it); its brows.
    pub glasses: Option<(usize, Transform)>,
    pub brows: [Option<usize>; 2],
    pub face: FaceRig,
    /// Rest world matrices, and their rotations.
    pub rest_world: Vec<Mat4>,
    pub rest_rot: Vec<Quat>,
    /// The antenna loop's tail in its own space (the chain's last point).
    pub loop_tail: Vec3,
    /// Joint weights for an overlay on the upper body, and on the face only.
    pub upper_mask: Vec<f32>,
    pub face_mask: Vec<f32>,
    /// The simulation-owned bones (meta), by joint.
    pub simulated: Vec<bool>,
}

impl Rig {
    pub fn new(asset: &CreatureAsset, meta: &Meta) -> Self {
        let skeleton = &asset.skeleton;
        let find = |name: &str| skeleton.find(name);
        let rest_world = Pose::rest(skeleton).world(skeleton);
        let rest_rot = rest_world.iter().map(rest_rot_of).collect();
        let antenna = [
            find("antenna_01"),
            find("antenna_02"),
            find("antenna_03"),
            find("antenna_04"),
            find("antenna_loop"),
        ];
        let loop_tail = antenna[4]
            .map(|index| {
                let world = rest_world[index];
                let head = world.transform_point3(Vec3::ZERO);
                let tail = meta
                    .tails
                    .get("antenna_loop")
                    .copied()
                    .unwrap_or(head + Vec3::new(0.0, 0.104, 0.0));
                let local = world.inverse().transform_point3(tail);
                if local.is_finite() && local.length() > 1e-4 {
                    local
                } else {
                    Vec3::new(0.0, 0.104, 0.0)
                }
            })
            .unwrap_or(Vec3::new(0.0, 0.104, 0.0));
        let crown = find("crown");
        let n = skeleton.joints.len();
        let mut upper_mask = vec![0.0; n];
        let mut face_mask = vec![0.0; n];
        for (i, joint) in skeleton.joints.iter().enumerate() {
            let name = joint.name.as_str();
            let ctrl = name.starts_with(crate::creature::asset::CTRL_PREFIX);
            // Without a crown (a caillou: the head is the whole stone) the
            // eyes and the crystals ride the upper body.
            let headless = crown.is_none() && name.starts_with("eye_");
            let upper = ctrl
                || descends(skeleton, i, crown)
                || headless
                || name == "geode"
                || name.starts_with("crystal_")
                || name.starts_with("arm_")
                || name.starts_with("hand_");
            upper_mask[i] = if upper { 1.0 } else { 0.0 };
            face_mask[i] = if ctrl { 1.0 } else { 0.0 };
        }
        if let Some(cog) = find("cog") {
            // A little of the body comes with an upper-body overlay.
            upper_mask[cog] = 0.25;
        }
        let brow = |i: usize| {
            let name = meta.shades.as_ref()?.brows.get(i)?;
            find(name)
        };
        let brows = [brow(0), brow(1)];
        let mut rig_glasses = None;
        if let Some(shades) = &meta.shades
            && let Some(bone) = find(&shades.bone)
        {
            let mut pose = Pose::rest(skeleton);
            let p = skeleton.joints[bone]
                .parent
                .map_or(Quat::IDENTITY, |p| rest_rot_of(&rest_world[p]));
            let local = &mut pose.locals[bone];
            local.r = (p.inverse() * Quat::from_rotation_x(shades.turn) * p * local.r).normalize();
            local.t += p.inverse() * shades.shift;
            rig_glasses = Some((bone, *local));
        }
        let simulated = skeleton
            .joints
            .iter()
            .map(|joint| meta.simulation_owned.contains(&joint.name))
            .collect();
        Self {
            root: find("root"),
            cog: find("cog"),
            belly_bar: find("belly_bar"),
            crown,
            antenna,
            cheeks: [find("cheek_L"), find("cheek_R")],
            eyes: [find("eye_L"), find("eye_R")],
            hole: find("hole"),
            film_center: find("film_center"),
            legs: [find("leg_L"), find("leg_R")],
            feet: [find("foot_L"), find("foot_R")],
            arms: [find("arm_L_01"), find("arm_R_01")],
            hands: [find("hand_L"), find("hand_R")],
            glasses: rig_glasses,
            brows,
            face: FaceRig::new(skeleton),
            rest_world,
            rest_rot,
            loop_tail,
            upper_mask,
            face_mask,
            simulated,
        }
    }

    /// The rest rotation of `bone`'s parent in creature space.
    fn parent_rot(&self, skeleton: &Skeleton, bone: usize) -> Quat {
        skeleton.joints[bone]
            .parent
            .map_or(Quat::IDENTITY, |p| self.rest_rot[p])
    }

    /// Turns `bone` by `q`, a rotation in creature axes about the bone's
    /// head, on top of its pose.
    pub fn rotate(&self, skeleton: &Skeleton, pose: &mut Pose, bone: Option<usize>, q: Quat) {
        let Some(bone) = bone else { return };
        let p = self.parent_rot(skeleton, bone);
        if let Some(local) = pose.locals.get_mut(bone) {
            local.r = (p.inverse() * q * p * local.r).normalize();
        }
    }

    /// Moves `bone` by `delta`, meters in creature axes.
    pub fn translate(
        &self,
        skeleton: &Skeleton,
        pose: &mut Pose,
        bone: Option<usize>,
        delta: Vec3,
    ) {
        let Some(bone) = bone else { return };
        let p = self.parent_rot(skeleton, bone);
        if let Some(local) = pose.locals.get_mut(bone) {
            local.t += p.inverse() * delta;
        }
    }

    /// Scales `bone` by `s`, given along the creature's axes.
    pub fn scale(&self, pose: &mut Pose, bone: Option<usize>, s: Vec3) {
        let Some(bone) = bone else { return };
        let w = self.rest_rot[bone];
        if let Some(local) = pose.locals.get_mut(bone) {
            local.s *= local_scale(w, s);
        }
    }

    /// The bone's head in creature space, from world matrices.
    pub fn head(world: &[Mat4], bone: Option<usize>) -> Option<Vec3> {
        Some(world.get(bone?)?.transform_point3(Vec3::ZERO))
    }
}

/// The rotation of a rest world matrix (identity when it has none).
fn rest_rot_of(m: &Mat4) -> Quat {
    let (_, r, _) = m.to_scale_rotation_translation();
    if r.is_finite() {
        r.normalize()
    } else {
        Quat::IDENTITY
    }
}

/// A scale along the creature's axes as the scale along a bone's own axes,
/// for a bone whose rest world rotation is `w` (exact when its axes line up
/// with the creature's, as every bone of the jelly's does).
pub fn local_scale(w: Quat, s: Vec3) -> Vec3 {
    let axis = |a: Vec3| {
        let a = w * a;
        let a2 = a * a;
        a2.x * s.x + a2.y * s.y + a2.z * s.z
    };
    Vec3::new(axis(Vec3::X), axis(Vec3::Y), axis(Vec3::Z))
}

/// Whether `bone` is `ancestor` or under it.
fn descends(skeleton: &Skeleton, bone: usize, ancestor: Option<usize>) -> bool {
    let Some(ancestor) = ancestor else {
        return false;
    };
    let mut at = Some(bone);
    let mut guard = 0;
    while let Some(index) = at {
        if index == ancestor {
            return true;
        }
        guard += 1;
        if guard > skeleton.joints.len() {
            return false;
        }
        at = skeleton.joints.get(index).and_then(|j| j.parent);
    }
    false
}

/// `t` moved along a rotation that takes `from` to `to` (both directions).
pub fn arc(from: Vec3, to: Vec3) -> Quat {
    let (a, b) = (from.normalize_or_zero(), to.normalize_or_zero());
    if a == Vec3::ZERO || b == Vec3::ZERO {
        return Quat::IDENTITY;
    }
    Quat::from_rotation_arc(a, b)
}

/// The world matrices of `pose`, written into `out` (no allocation once sized).
pub fn world_into(pose: &Pose, skeleton: &Skeleton, out: &mut Vec<Mat4>) {
    out.resize(skeleton.joints.len(), Mat4::IDENTITY);
    for &index in skeleton.order() {
        let joint = &skeleton.joints[index];
        let local = pose.locals.get(index).unwrap_or(&joint.rest).matrix();
        let parent = joint.parent.map_or(skeleton.root, |parent| out[parent]);
        out[index] = parent * local;
    }
}

/// A transform with every part finite, or `fallback`.
pub fn sane(t: Transform, fallback: Transform) -> Transform {
    if t.t.is_finite() && t.r.is_finite() && t.s.is_finite() && t.r.length_squared() > 1e-8 {
        t
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_creature_axis_scale_lands_on_the_matching_local_axis() {
        // The hole's local Y points +Z, its local Z points +Y (the export).
        let w = Quat::from_xyzw(0.0, -0.70710677, -0.70710677, 0.0);
        let local = local_scale(w, Vec3::new(1.0, 0.8, 1.2));
        assert!(
            (local - Vec3::new(1.0, 1.2, 0.8)).length() < 1e-5,
            "{local}"
        );
        assert_eq!(
            local_scale(Quat::IDENTITY, Vec3::new(2.0, 3.0, 4.0)),
            Vec3::new(2.0, 3.0, 4.0)
        );
    }

    #[test]
    fn arcs_turn_one_direction_onto_another() {
        let q = arc(Vec3::Y, Vec3::X);
        assert!((q * Vec3::Y - Vec3::X).length() < 1e-5);
        assert_eq!(arc(Vec3::ZERO, Vec3::X), Quat::IDENTITY);
    }
}
