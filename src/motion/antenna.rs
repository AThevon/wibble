//! The antenna: a chain of four points (the heads of antenna_03, antenna_04
//! and antenna_loop, and the loop's tail) hung from the head of antenna_02,
//! each pulled toward where the clip puts it with a stiffness falling 0.8,
//! 0.6, 0.45, 0.3 toward the tip, under gravity, inertia and the pointer's
//! wind (docs/creature.md). The clip's pose is the target; the chain owns the
//! simulation-owned bones.
//!
//! It runs in screen meters, so the window's own motion (a walk starting, a
//! drag, a throw) swings it. Each point is a damped spring on its own
//! target, solved exactly in steps of at most 1/240 s with the pin and the
//! targets sliding over the frame: a linear system, so what a coarse frame
//! rate samples differently of the clip (a step's landing, a corner every
//! 1/24 s) fades instead of growing, and it moves the same at 120 or 12
//! frames per second and never explodes. The segments keep their length
//! only in what it shows: the points are laid from the pin, each toward
//! where its spring is, at the clip's length from the one before. (Kept
//! in the springs themselves, as rods, the chain became a multiple
//! pendulum: soft enough to trail a walk, it went chaotic, and two frame
//! rates swung it apart by centimetres.)

use glam::Vec3;

use super::spring::{Spring, substeps};

pub const POINTS: usize = 4;
const STIFFNESS: [f32; POINTS] = [0.8, 0.6, 0.45, 0.3];
/// Soft enough for the loop to trail a walk by a good part of a step and
/// wag after it stops: the tip at 1.5 Hz, the stem at 4 (the rods they
/// replaced were at 2.55 and 6.8).
const HZ_PER_STIFFNESS: f32 = 5.0;
const ZETA: f32 = 0.4;
pub const GRAVITY: Vec3 = Vec3::new(0.0, -9.8, 0.0);
/// The springs weigh as they would at this stiffness: the antenna, softer,
/// swings more but does not droop more than the stiff one did.
const WEIGHT_HZ_PER_STIFFNESS: f32 = 8.5;
const MAX_STEP: f32 = 1.0 / 240.0;
/// How fast a point dragged along the floor slows down (per second).
const FLOOR_FRICTION: f32 = 12.0;

#[derive(Clone, Debug)]
pub struct Chain {
    /// Where each point's spring is (its length from the one before is
    /// laid in [`Chain::positions`]).
    points: [Spring<Vec3>; POINTS],
    pin: Vec3,
    targets: [Vec3; POINTS],
    started: bool,
    /// No point goes below its height here (the window's floor, plus the
    /// stem's or the loop's thickness, while the creature rolls over it).
    pub floor: [f32; POINTS],
}

/// Gravity's pull on the springs, which sags each under its target as
/// much as at [`WEIGHT_HZ_PER_STIFFNESS`].
fn weight() -> Vec3 {
    let k = HZ_PER_STIFFNESS / WEIGHT_HZ_PER_STIFFNESS;
    GRAVITY * (k * k)
}

impl Chain {
    pub fn new() -> Self {
        Self {
            points: STIFFNESS.map(|k| Spring::new(Vec3::ZERO, k * HZ_PER_STIFFNESS, ZETA)),
            pin: Vec3::ZERO,
            targets: [Vec3::ZERO; POINTS],
            started: false,
            floor: [f32::NEG_INFINITY; POINTS],
        }
    }

    /// Puts every point where it rests for these targets (a little under
    /// them, by gravity), still: no wobble from a start or a jump.
    pub fn reset(&mut self, pin: Vec3, targets: [Vec3; POINTS]) {
        for (point, target) in self.points.iter_mut().zip(targets) {
            let omega = point.hz * std::f32::consts::TAU;
            point.value = target + weight() / (omega * omega);
            point.velocity = Vec3::ZERO;
        }
        self.pin = pin;
        self.targets = targets;
        self.started = true;
    }

    /// Mirrors the chain across `x = center` (the creature turned round).
    pub fn mirror(&mut self, center: f32) {
        for point in &mut self.points {
            point.value.x = 2.0 * center - point.value.x;
            point.velocity.x = -point.velocity.x;
        }
        self.pin.x = 2.0 * center - self.pin.x;
        for target in &mut self.targets {
            target.x = 2.0 * center - target.x;
        }
    }

    /// Kicks the outer points (a syllable's bob, a boing).
    pub fn kick(&mut self, impulse: Vec3) {
        for (i, point) in self.points.iter_mut().enumerate() {
            point.kick(impulse * (i as f32 + 1.0) / POINTS as f32);
        }
    }

    /// Advances `dt` toward the new pin and targets; `accel` is the outside
    /// acceleration besides gravity (wind), `damp` multiplies the damping.
    pub fn update(
        &mut self,
        pin: Vec3,
        targets: [Vec3; POINTS],
        accel: Vec3,
        damp: f32,
        dt: f32,
    ) -> [Vec3; POINTS] {
        if !self.started || !pin.is_finite() || targets.iter().any(|t| !t.is_finite()) {
            self.reset(pin, targets);
            return self.positions();
        }
        let steps = substeps(dt, MAX_STEP);
        let h = dt / steps as f32;
        let targets0 = self.targets;
        for (i, point) in self.points.iter_mut().enumerate() {
            let pull = weight() + accel;
            let floor = self.floor[i];
            for step in 1..=steps {
                let w = step as f32 / steps as f32;
                point.step(targets0[i].lerp(targets[i], w), pull, damp, h);
                // The floor holds the spring up, and it slides along it,
                // losing some speed.
                if point.value.y < floor {
                    point.value.y = floor;
                    point.velocity.y = point.velocity.y.max(0.0);
                    point.velocity.x *= (-FLOOR_FRICTION * h).exp();
                }
            }
        }
        self.pin = pin;
        self.targets = targets;
        if self
            .points
            .iter()
            .any(|p| !p.value.is_finite() || !p.velocity.is_finite())
        {
            self.reset(pin, targets);
        }
        self.positions()
    }

    /// The points as shown: from the pin, each toward its spring at its
    /// segment's length (the clip's: it may stretch), lying along the floor
    /// at that length where the floor stops it.
    pub fn positions(&self) -> [Vec3; POINTS] {
        let mut out = [Vec3::ZERO; POINTS];
        let mut parent = self.pin;
        let mut parent_target = self.pin;
        for (i, slot) in out.iter_mut().enumerate() {
            let target = self.targets[i];
            let length = (target - parent_target).length();
            let d = self.points[i].value - parent;
            let dist = d.length();
            let mut point = if dist > 1e-6 && length > 1e-6 {
                parent + d / dist * length
            } else {
                parent + (target - parent_target)
            };
            let floor = self.floor[i];
            if point.y < floor {
                let drop = (parent.y - floor).max(0.0);
                let reach = (length * length - drop * drop).max(0.0).sqrt();
                let side = point - parent;
                let horizontal = Vec3::new(side.x, 0.0, side.z);
                let along = if horizontal.length() > 1e-6 {
                    horizontal.normalize()
                } else {
                    Vec3::X
                };
                point = Vec3::new(parent.x, floor, parent.z) + along * reach;
            }
            *slot = point;
            parent = point;
            parent_target = target;
        }
        out
    }
}

impl Default for Chain {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;
    use std::f32::consts::TAU;

    fn upright() -> (Vec3, [Vec3; POINTS]) {
        let pin = Vec3::new(0.0, 0.79, 0.0);
        let targets = [0.83, 0.865, 0.896, 1.0].map(|y| Vec3::new(0.0, y, 0.0));
        (pin, targets)
    }

    #[test]
    fn at_rest_it_holds_its_shape() {
        let (pin, targets) = upright();
        let mut chain = Chain::new();
        chain.reset(pin, targets);
        let mut out = targets;
        for _ in 0..240 {
            out = chain.update(pin, targets, Vec3::ZERO, 1.0, 1.0 / 60.0);
        }
        for (a, b) in out.iter().zip(&targets) {
            assert!((*a - *b).length() < 0.01, "{a} {b}");
        }
    }

    #[test]
    fn a_sudden_move_makes_the_tip_lag_then_settle() {
        let (pin, targets) = upright();
        let mut chain = Chain::new();
        chain.reset(pin, targets);
        let shift = Vec3::new(0.2, 0.0, 0.0);
        let moved = targets.map(|t| t + shift);
        let out = chain.update(pin + shift, moved, Vec3::ZERO, 1.0, 1.0 / 30.0);
        assert!(out[3].x < moved[3].x - 0.005, "the tip trails: {}", out[3]);
        let mut out = out;
        for _ in 0..300 {
            out = chain.update(pin + shift, moved, Vec3::ZERO, 1.0, 1.0 / 30.0);
        }
        assert!((out[3] - moved[3]).length() < 0.01);
    }

    #[test]
    fn upside_down_it_lies_along_the_floor() {
        let (pin, targets) = upright();
        let flip = |v: Vec3| Vec3::new(v.x, 0.85 - v.y, v.z);
        let mut chain = Chain::new();
        chain.reset(pin, targets);
        chain.floor = [0.0; POINTS];
        let mut out = targets;
        for _ in 0..60 {
            out = chain.update(flip(pin), targets.map(flip), Vec3::ZERO, 1.0, 1.0 / 30.0);
        }
        for p in out {
            assert!(p.y >= -1e-4, "{p}");
        }
        let tip = (out[3] - out[2]).length();
        assert!((tip - 0.104).abs() < 0.02, "{tip}");
    }

    /// A walk's waddle under the pin, its pin `nudge` off.
    fn waddle(chain: &mut Chain, nudge: Vec3, seconds: f32, dt: f32) -> [Vec3; POINTS] {
        let (pin, targets) = upright();
        let mut out = targets;
        for i in 1..=(seconds / dt).round() as usize {
            let t = i as f32 * dt;
            let roll = Quat::from_rotation_z(0.1 * (TAU * t).sin());
            let bob = Vec3::new(0.3 * t, 0.02 * (TAU * 2.0 * t).sin().abs(), 0.0);
            let at = |v: Vec3| bob + nudge + roll * v;
            out = chain.update(at(pin), targets.map(at), Vec3::ZERO, 1.0, dt);
        }
        out
    }

    #[test]
    fn it_is_soft_but_a_small_difference_in_what_it_follows_fades() {
        // Soft: the tip trails a waddle by more than a centimetre...
        let mut chain = Chain::new();
        let (pin, targets) = upright();
        chain.reset(pin, targets);
        let mut trail = 0.0f32;
        for k in 1..=60 {
            let out = waddle(&mut chain, Vec3::ZERO, 1.0 / 30.0, 1.0 / 30.0);
            let t = k as f32 / 30.0;
            let roll = Quat::from_rotation_z(0.1 * (TAU * t).sin());
            let target = Vec3::new(0.3 * t, 0.0, 0.0) + roll * targets[3];
            trail = trail.max((out[3].x - target.x).abs());
        }
        assert!(trail > 0.01, "the tip trails by {trail} m");
        // ...yet not chaotic: a tenth of a millimetre off, it stays as close.
        let mut a = Chain::new();
        let mut b = Chain::new();
        a.reset(pin, targets);
        b.reset(pin + Vec3::new(1e-4, 0.0, 0.0), targets);
        let x = waddle(&mut a, Vec3::ZERO, 3.0, 1.0 / 60.0);
        let y = waddle(&mut b, Vec3::new(1e-4, 0.0, 0.0), 3.0, 1.0 / 60.0);
        for (p, q) in x.iter().zip(&y) {
            assert!((*p - *q).length() < 3e-4, "{p} {q}");
        }
        // And the same at 120 and 30 frames per second.
        let mut a = Chain::new();
        let mut b = Chain::new();
        a.reset(pin, targets);
        b.reset(pin, targets);
        let x = waddle(&mut a, Vec3::ZERO, 2.0, 1.0 / 120.0);
        let y = waddle(&mut b, Vec3::ZERO, 2.0, 1.0 / 30.0);
        assert!((x[3] - y[3]).length() < 2e-3, "{} {}", x[3], y[3]);
    }

    #[test]
    fn it_stays_finite_and_keeps_its_lengths_at_any_frame_rate() {
        for dt in [1.0 / 120.0, 1.0 / 30.0, 1.0 / 12.0, 0.5, 5.0] {
            let (pin, targets) = upright();
            let mut chain = Chain::new();
            chain.reset(pin, targets);
            for i in 0..200 {
                let wobble = Vec3::new(
                    (i as f32 * 1.7).sin() * 0.3,
                    (i as f32 * 0.9).cos() * 0.2,
                    0.0,
                );
                let out = chain.update(
                    pin + wobble,
                    targets.map(|t| t + wobble),
                    Vec3::new(30.0, 0.0, 0.0),
                    1.0,
                    dt,
                );
                for p in out {
                    assert!(p.is_finite());
                }
                let tip = (out[3] - out[2]).length();
                assert!((tip - 0.104).abs() < 1e-3, "dt {dt}: {tip}");
            }
        }
    }
}
