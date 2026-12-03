//! Two-bone arms blended as arms (docs/melow.md, "Its arms"): where the
//! meta's `arms` lists a kind's chains (Melow's: shoulder to elbow, elbow to
//! wrist, the hand), two poses of a chain are not blended bone by bone (each
//! bone along its own shortest arc: between a hand behind the head and one
//! on the hip the upper arm rolls about itself on the way, the elbow swings
//! round through the body and the forearm twists, a flip in a short fade)
//! but as an arm: the shoulder slides, the wrist swings round the shoulder
//! on an arc, the elbow keeps bending toward its pole (the poles turned one
//! into the other), each bone keeps its roll about its own length off the
//! bend, and the hand turns from one way to the other. A pose blended with
//! itself comes back the same; a wrist the blend would carry into the body
//! (the meta's `body`, an ellipsoid) is held out on its surface.

use glam::{Mat3, Quat, Vec3};

use crate::creature::asset::Skeleton;
use crate::creature::pose::Transform;

/// One arm: its three joints, the elbow's and the wrist's places in their
/// parents (rest), and the body round its shoulder.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmChain {
    pub joints: [usize; 3],
    /// The elbow in the upper arm's frame, the wrist in the forearm's.
    elbow: Vec3,
    wrist: Vec3,
    /// Each bone's own length axis and a fixed axis across it, in its frame.
    axes: [(Vec3, Vec3); 2],
    /// The body as a unit sphere: a point of the shoulder's parent's frame
    /// through this (scaled about the body's middle) is inside it under 1.
    body: Option<(Vec3, Mat3)>,
    /// Up and toward the viewer (the creature's +Y and +Z), in the
    /// shoulder's parent's frame at rest.
    ways: Option<(Vec3, Vec3)>,
}

/// An elbow nearer the shoulder-wrist line than this (a fraction of the
/// upper arm) is nearly straight: its pole leans toward the other's.
const STRAIGHT: f32 = 0.15;

/// How much each pose's pole leans toward the other's (a fraction of the
/// upper arm): enough to tell a straight arm's, too little to show on a
/// bent one.
const LEAN: f32 = 0.06;

/// Leaves the wrist this far (a fraction of the body's radii) off it.
const BODY_CLEAR: f32 = 0.06;

/// Two ways of the wrist farther apart than this (the cosines: 105 to 125
/// degrees, more and more) swing round by way of in front of the shoulder
/// and out to its side (a hand behind its head comes down over its
/// shoulder, never round behind the body), this much forward of out
/// ([`FRONT`]).
const FAR: (f32, f32) = (-0.26, -0.57);
const FRONT: f32 = 1.4;
/// How much shorter the reach is half way round the long way, and how much
/// its elbow drops there.
const FOLD: f32 = 0.2;
const DROP: f32 = 0.5;

impl ArmChain {
    /// The chain of `names` in `skeleton` (each the child of the one
    /// before), with `body` (its middle and radii in glTF creature space at
    /// rest), or `None` when a joint is missing.
    pub fn new(
        skeleton: &Skeleton,
        names: &[String; 3],
        body: Option<(Vec3, Vec3)>,
    ) -> Option<Self> {
        let find = |n: &String| skeleton.joints.iter().position(|j| &j.name == n);
        let joints = [find(&names[0])?, find(&names[1])?, find(&names[2])?];
        if skeleton.joints[joints[1]].parent != Some(joints[0])
            || skeleton.joints[joints[2]].parent != Some(joints[1])
        {
            return None;
        }
        let elbow = skeleton.joints[joints[1]].rest.t;
        let wrist = skeleton.joints[joints[2]].rest.t;
        if elbow.length() < 1e-4 || wrist.length() < 1e-4 {
            return None;
        }
        let across = |a: Vec3| {
            let k = Vec3::X - a * a.x;
            if k.length() > 0.3 {
                k.normalize()
            } else {
                (Vec3::Z - a * a.z).normalize()
            }
        };
        let (a1, a2) = (elbow.normalize(), wrist.normalize());
        let ways = skeleton.joints[joints[0]].parent.map(|parent| {
            let rest = skeleton.joints[parent].inverse_bind.inverse();
            let back = rest.inverse();
            (
                back.transform_vector3(Vec3::Y).normalize(),
                back.transform_vector3(Vec3::Z).normalize(),
            )
        });
        let body = body.and_then(|(centre, radii)| {
            let parent = skeleton.joints[joints[0]].parent?;
            // the parent's rest frame in creature space
            let rest = skeleton.joints[parent].inverse_bind.inverse();
            let local_centre = rest.inverse().transform_point3(centre);
            let to_unit = Mat3::from_diagonal(radii.recip()) * Mat3::from_mat4(rest);
            Some((local_centre, to_unit))
        });
        Some(Self {
            joints,
            elbow,
            wrist,
            axes: [(a1, across(a1)), (a2, across(a2))],
            body,
            ways,
        })
    }

    /// The chain's three locals `a` moved `w` of the way to `b`'s, as an
    /// arm (scales lerped as the bones' are).
    pub fn blend(&self, a: [Transform; 3], b: [Transform; 3], w: f32) -> [Transform; 3] {
        if w <= 0.0 {
            return a;
        }
        if w >= 1.0 {
            return b;
        }
        // each elbow's pole leans a little toward the other's (and out of
        // the body): a straight arm, whose bend cannot be told, takes it
        // smoothly from the other, never switching at once
        let (oa, ob) = (self.bend(&a), self.bend(&b));
        let out = self.outward(&a);
        let l1 = self.elbow.length();
        // (only while nearly straight: a bent arm's own bend is kept exactly)
        let lean = |o: Vec3| LEAN * l1 * (1.0 - o.length() / (STRAIGHT * l1)).clamp(0.0, 1.0);
        let (Some(pa), Some(pb)) = (
            self.read(&a, oa + (ob.normalize_or_zero() + out * 0.5) * lean(oa)),
            self.read(&b, ob + (oa.normalize_or_zero() + out * 0.5) * lean(ob)),
        ) else {
            return per_bone(a, b, w);
        };
        let mut out = match self.middle(&pa, &pb, out) {
            Some(m) if w < 0.5 => self.mix(&pa, &m, 2.0 * w),
            Some(m) => self.mix(&m, &pb, 2.0 * w - 1.0),
            None => self.mix(&pa, &pb, w),
        };
        for (o, (x, y)) in out.iter_mut().zip(a.iter().zip(&b)) {
            o.s = x.s.lerp(y.s, w);
        }
        out[1].t = a[1].t.lerp(b[1].t, w);
        out[2].t = a[2].t.lerp(b[2].t, w);
        out
    }

    /// Two arm poses `w` of the way from the one to the other: the wrist
    /// round the shoulder on the great circle, the elbow toward its pole
    /// carried along.
    fn mix(&self, pa: &ArmPose, pb: &ArmPose, w: f32) -> [Transform; 3] {
        let shoulder = pa.shoulder.lerp(pb.shoulder, w);
        let mut reach = slerp_dir(pa.reach.normalize(), pb.reach.normalize(), w)
            * (pa.reach.length() + (pb.reach.length() - pa.reach.length()) * w);
        if let Some((centre, to_unit)) = self.body {
            // a wrist the arc would carry into the body is held on its surface
            // (no deeper than the deeper of its two ends: a hand on the rind
            // stays on it)
            let depth = |p: &ArmPose| (to_unit * (p.shoulder + p.reach - centre)).length();
            let floor = (1.0 + BODY_CLEAR).min(depth(pa)).min(depth(pb));
            let wrist = shoulder + reach;
            let u = to_unit * (wrist - centre);
            if u.length() < floor && u.length() > 1e-4 {
                let out = to_unit.inverse() * (u.normalize() * floor) + centre;
                reach = out - shoulder;
            }
        }
        let d = reach.normalize_or_zero();
        // each pose's pole carried round with its wrist's way onto this one
        // (the least turn), then turned about it from the one to the other,
        // the same way round all along (told where the way starts): never
        // laid along the way, where the bend would flip
        let pole = pole_at(pa, pb, d, w);
        let rolls = [
            lerp_angle(pa.rolls[0], pb.rolls[0], w),
            lerp_angle(pa.rolls[1], pb.rolls[1], w),
        ];
        // the hand off its forearm, as the wrist turns it (bone by bone)
        let hand = pa.hand.slerp(pb.hand, w).normalize();
        self.write(shoulder, reach, pole, rolls, hand)
    }

    /// The pose half way between two, for two poses whose wrists' ways are
    /// far apart (round which the arm would pass behind the body, or
    /// anywhere) by way of in front of the shoulder and out to its side,
    /// at the height between the two, the elbow bent a little more and
    /// dropped (a hand behind its head comes down over its shoulder); more
    /// and more so the farther apart they are. `None` for two near ways.
    fn middle(&self, pa: &ArmPose, pb: &ArmPose, out: Vec3) -> Option<ArmPose> {
        let (up, front) = self.ways?;
        self.body?;
        let (da, db) = (pa.reach.normalize(), pb.reach.normalize());
        let x = ((da.dot(db) - FAR.0) / (FAR.1 - FAR.0)).clamp(0.0, 1.0);
        let far = x * x * (3.0 - 2.0 * x);
        if far <= 0.0 {
            return None;
        }
        let flat = |v: Vec3| (v - up * v.dot(up)).normalize_or_zero();
        let side = flat(flat(out) + flat(front) * FRONT);
        if side == Vec3::ZERO {
            return None;
        }
        let h = ((da.dot(up) + db.dot(up)) * 0.5).clamp(-0.9, 0.9);
        let round = side * (1.0 - h * h).sqrt() + up * h;
        let mid = slerp_dir(slerp_dir(da, db, 0.5), round, far);
        let length = (pa.reach.length() + pb.reach.length()) * 0.5 * (1.0 - FOLD * far);
        let down = -up - mid * (-up).dot(mid);
        let pole =
            (pole_at(pa, pb, mid, 0.5) + down.normalize_or_zero() * DROP * far).normalize_or_zero();
        if pole == Vec3::ZERO {
            return None;
        }
        Some(ArmPose {
            shoulder: pa.shoulder.lerp(pb.shoulder, 0.5),
            reach: mid * length,
            pole,
            rolls: [
                lerp_angle(pa.rolls[0], pb.rolls[0], 0.5),
                lerp_angle(pa.rolls[1], pb.rolls[1], 0.5),
            ],
            hand: pa.hand.slerp(pb.hand, 0.5).normalize(),
        })
    }

    fn lengths(&self) -> (f32, f32) {
        (self.elbow.length(), self.wrist.length())
    }

    /// Where the elbow points off the shoulder-wrist line (zero for a
    /// straight arm), in the shoulder's parent's frame.
    fn bend(&self, l: &[Transform; 3]) -> Vec3 {
        let r1 = l[0].r;
        let elbow = l[0].t + r1 * self.elbow;
        let reach = elbow + r1 * l[1].r * self.wrist - l[0].t;
        let d = reach.normalize_or_zero();
        let e = elbow - l[0].t;
        e - d * e.dot(d)
    }

    /// Out of the body at the shoulder (its parent's frame), else the
    /// shoulder's own way out from the parent's origin.
    fn outward(&self, l: &[Transform; 3]) -> Vec3 {
        match self.body {
            Some((centre, _)) => (l[0].t - centre).normalize_or_zero(),
            None => l[0].t.normalize_or_zero(),
        }
    }

    /// An arm pose read off its locals, its elbow pointing along `pole`
    /// off the shoulder-wrist line: `None` when that cannot be told.
    fn read(&self, l: &[Transform; 3], pole: Vec3) -> Option<ArmPose> {
        let r1 = l[0].r;
        let r12 = r1 * l[1].r;
        let shoulder = l[0].t;
        let elbow = shoulder + r1 * self.elbow;
        let wrist = elbow + r12 * self.wrist;
        let reach = wrist - shoulder;
        let d = reach.normalize_or_zero();
        if reach.length() < 1e-4 {
            return None;
        }
        let pole = pole - d * pole.dot(d);
        if pole.length() < 1e-4 {
            return None;
        }
        let pole = pole.normalize();
        let n = pole.cross(d).normalize();
        let roll = |r: Quat, (axis, across): (Vec3, Vec3)| {
            let along = r * axis;
            let k = r * across;
            let ref_ = (n - along * n.dot(along)).normalize_or_zero();
            let side = along.cross(ref_);
            k.dot(side).atan2(k.dot(ref_))
        };
        Some(ArmPose {
            shoulder,
            reach,
            pole,
            rolls: [roll(r1, self.axes[0]), roll(r12, self.axes[1])],
            hand: l[2].r,
        })
    }

    fn write(
        &self,
        shoulder: Vec3,
        reach: Vec3,
        pole: Vec3,
        rolls: [f32; 2],
        hand: Quat,
    ) -> [Transform; 3] {
        let (l1, l2) = self.lengths();
        let dist = reach.length().clamp((l1 - l2).abs() + 1e-4, l1 + l2 - 1e-4);
        let d = reach.normalize_or_zero();
        let cos = ((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist)).clamp(-1.0, 1.0);
        let sin = (1.0 - cos * cos).max(0.0).sqrt();
        let elbow = shoulder + (d * cos + pole * sin) * l1;
        let wrist = shoulder + d * dist;
        let n = pole.cross(d).normalize_or_zero();
        let frame = |along: Vec3, roll: f32, (axis, across): (Vec3, Vec3)| {
            let ref_ = (n - along * n.dot(along)).normalize_or_zero();
            let side = along.cross(ref_);
            let k = ref_ * roll.cos() + side * roll.sin();
            let to = Mat3::from_cols(along, k, along.cross(k));
            let from = Mat3::from_cols(axis, across, axis.cross(across));
            Quat::from_mat3(&(to * from.transpose())).normalize()
        };
        let r1 = frame((elbow - shoulder).normalize(), rolls[0], self.axes[0]);
        let r12 = frame((wrist - elbow).normalize(), rolls[1], self.axes[1]);
        [
            Transform::new(shoulder, r1, Vec3::ONE),
            Transform::new(self.elbow, (r1.inverse() * r12).normalize(), Vec3::ONE),
            Transform::new(self.wrist, hand, Vec3::ONE),
        ]
    }
}

struct ArmPose {
    shoulder: Vec3,
    /// From the shoulder to the wrist.
    reach: Vec3,
    /// Where the elbow points off the shoulder-wrist line.
    pole: Vec3,
    /// Each bone's roll about its length off the bend.
    rolls: [f32; 2],
    /// The hand's turn off the forearm.
    hand: Quat,
}

fn per_bone(a: [Transform; 3], b: [Transform; 3], w: f32) -> [Transform; 3] {
    [
        a[0].blend(&b[0], w),
        a[1].blend(&b[1], w),
        a[2].blend(&b[2], w),
    ]
}

/// The elbow's pole with the wrist's way at `d`, `w` of the way from `pa`
/// to `pb`: each pose's pole carried round with its wrist's way onto `d`
/// (the least turn), then turned about it from the one to the other, the
/// same way round all along (told where the way starts): never laid along
/// the way, where the bend would flip.
fn pole_at(pa: &ArmPose, pb: &ArmPose, d: Vec3, w: f32) -> Vec3 {
    let (da, db) = (pa.reach.normalize(), pb.reach.normalize());
    let turn = |to: Vec3| {
        let (x, y) = (carry(da, pa.pole, to), carry(db, pb.pole, to));
        (x, x.cross(y).dot(to).atan2(x.dot(y)))
    };
    let (_, reference) = turn(da);
    let (x, mut phi) = turn(d);
    phi += std::f32::consts::TAU * ((reference - phi) / std::f32::consts::TAU).round();
    let p = Quat::from_axis_angle(d, w * phi) * x;
    if p.length() > 1e-4 {
        p.normalize()
    } else {
        carry(da, pa.pole, d)
    }
}

/// `p` carried round with the way `from` onto `to` (the least turn), off
/// that way.
fn carry(from: Vec3, p: Vec3, to: Vec3) -> Vec3 {
    let q = Quat::from_rotation_arc(from, to) * p;
    (q - to * q.dot(to)).normalize_or_zero()
}

fn slerp_dir(a: Vec3, b: Vec3, w: f32) -> Vec3 {
    let a = a.normalize_or_zero();
    let b = b.normalize_or_zero();
    let dot = a.dot(b).clamp(-1.0, 1.0);
    if dot > 0.9995 {
        return a.lerp(b, w).normalize_or_zero();
    }
    if dot < -0.9995 {
        // opposite: round any way across
        let mut axis = a.cross(Vec3::Y);
        if axis.length() < 1e-3 {
            axis = a.cross(Vec3::X);
        }
        return Quat::from_axis_angle(axis.normalize(), std::f32::consts::PI * w) * a;
    }
    let theta = dot.acos();
    let s = theta.sin();
    a * (((1.0 - w) * theta).sin() / s) + b * ((w * theta).sin() / s)
}

fn lerp_angle(a: f32, b: f32, w: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let d = (b - a + PI).rem_euclid(TAU) - PI;
    a + d * w
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chain() -> ArmChain {
        let a1 = Vec3::Y;
        let a2 = Vec3::Y;
        ArmChain {
            joints: [0, 1, 2],
            elbow: Vec3::new(0.0, 0.1, 0.0),
            wrist: Vec3::new(0.0, 0.09, 0.0),
            axes: [(a1, Vec3::X), (a2, Vec3::X)],
            body: Some((
                Vec3::new(-0.3, 0.0, 0.0),
                Mat3::from_diagonal(Vec3::splat(1.0 / 0.3)),
            )),
            ways: Some((Vec3::Y, Vec3::Z)),
        }
    }

    fn pose(a: Quat, b: Quat, h: Quat) -> [Transform; 3] {
        [
            Transform::new(Vec3::new(0.01, 0.0, 0.0), a, Vec3::ONE),
            Transform::new(Vec3::new(0.0, 0.1, 0.0), b, Vec3::ONE),
            Transform::new(Vec3::new(0.0, 0.09, 0.0), h, Vec3::ONE),
        ]
    }

    fn close(a: &[Transform; 3], b: &[Transform; 3]) -> bool {
        a.iter()
            .zip(b)
            .all(|(x, y)| (x.t - y.t).length() < 1e-4 && x.r.dot(y.r).abs() > 0.99999)
    }

    #[test]
    fn a_pose_read_and_written_back_is_the_same() {
        let c = chain();
        let p = pose(
            Quat::from_euler(glam::EulerRot::XYZ, 0.3, -0.7, 1.9),
            Quat::from_euler(glam::EulerRot::XYZ, 0.9, 0.2, -0.1),
            Quat::from_euler(glam::EulerRot::XYZ, -0.4, 0.5, 0.2),
        );
        let q = c.read(&p, c.bend(&p)).unwrap();
        let back = c.write(q.shoulder, q.reach, q.pole, q.rolls, q.hand);
        assert!(close(&p, &back), "{p:?}\n{back:?}");
        assert!(close(&c.blend(p, p, 0.4), &p));
    }

    #[test]
    fn the_elbow_never_flips_on_the_way() {
        let c = chain();
        let a = pose(
            Quat::from_rotation_z(-2.4),
            Quat::from_rotation_x(1.2),
            Quat::IDENTITY,
        );
        let b = pose(
            Quat::from_rotation_z(-0.4) * Quat::from_rotation_y(2.6),
            Quat::from_rotation_x(0.8),
            Quat::from_rotation_y(1.0),
        );
        let mut last: Option<Vec3> = None;
        for k in 0..=20 {
            let l = c.blend(a, b, k as f32 / 20.0);
            let r1 = l[0].r;
            let elbow = l[0].t + r1 * c.elbow;
            let wrist = elbow + r1 * l[1].r * c.wrist;
            let n = (elbow - l[0].t).cross(wrist - elbow).normalize();
            if let Some(m) = last {
                assert!(n.dot(m) > 0.7, "the bend flips at {k}");
            }
            last = Some(n);
            let u = c.body.unwrap().1 * (wrist - c.body.unwrap().0);
            assert!(u.length() >= 1.0, "the wrist goes into the body at {k}");
        }
    }
}
