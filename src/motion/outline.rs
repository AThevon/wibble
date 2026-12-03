//! The creature's outline in the screen plane, read from the loaded asset:
//! what can touch the ground as the body rolls or tumbles.
//!
//! The roll lifts the spun body so its lowest point stays on the window's
//! floor (`support`). That lowest point is always a corner of the convex
//! hull of the drawn mesh, projected on the screen plane, so the hull is
//! all the roll needs. It is measured once per asset over the rest pose and
//! the roll's clip (the nubs tucked in), mirrored, and leaves out what the
//! simulation owns (the antenna's chain keeps itself above the floor).

use glam::{Mat4, Vec2};

use crate::creature::asset::CreatureAsset;
use crate::creature::pose::{Pose, skin_matrices};

use super::meta::ClipId;
use super::mixer::Library;
use super::rig::Rig;

/// The documented outline (the dome of the art review; right half, x and
/// y in meters), the soles and the tucked nubs: the fallback for an asset
/// without meshes.
const FALLBACK: [(f32, f32); 20] = [
    // The antenna's root, which the chain does not move.
    (0.0, 0.803),
    (0.0, 0.767),
    (0.075, 0.763),
    (0.140, 0.749),
    (0.192, 0.725),
    (0.232, 0.690),
    (0.260, 0.645),
    (0.280, 0.585),
    (0.296, 0.500),
    (0.308, 0.390),
    (0.316, 0.280),
    (0.319, 0.200),
    // The nubs' tips, tucked in by roll_loop.
    (0.385, 0.27),
    (0.310, 0.140),
    (0.285, 0.102),
    (0.235, 0.086),
    (0.120, 0.083),
    (0.0, 0.083),
    (0.22, 0.0),
    (0.11, 0.0),
];

/// How many poses of the roll's clip the outline samples.
const ROLL_SAMPLES: usize = 16;

/// The convex outline of the creature, mirrored, in creature meters.
#[derive(Clone, Debug)]
pub struct Outline {
    hull: Vec<Vec2>,
    /// Measured on the roll alone (a rigid body): the roll may also lower
    /// it, its shell down to the ground once its legs are tucked in.
    rolled: bool,
    /// A rolled one's outline on its feet (its rest pose): what holds it
    /// up when it turns with its legs out (a dance's spin, a roll's end
    /// settling); empty for the others.
    standing: Vec<Vec2>,
}

impl Default for Outline {
    fn default() -> Self {
        let points: Vec<Vec2> = FALLBACK
            .iter()
            .flat_map(|&(x, y)| [Vec2::new(x, y), Vec2::new(-x, y)])
            .collect();
        Self {
            hull: convex_hull(points),
            rolled: false,
            standing: Vec::new(),
        }
    }
}

impl Outline {
    /// Measured on `asset`, over its rest pose (not for a `rigid` one) and
    /// its roll; the documented one when the asset has no skinned mesh.
    pub fn measure(
        asset: &CreatureAsset,
        library: &Library,
        rig: &Rig,
        rest: &Pose,
        rigid: bool,
    ) -> Self {
        // A rigid body (a stone) rolls on its shell and the limbs its roll
        // tucks in: its rest pose's outstretched arms and legs never touch
        // the ground in a roll. A soft one keeps its soles in the outline.
        let rolled = rigid && library.has(ClipId::RollLoop);
        let mut poses = if rolled {
            Vec::new()
        } else {
            vec![rest.clone()]
        };
        if library.has(ClipId::RollLoop) {
            let duration = library.duration(ClipId::RollLoop).max(1e-3);
            for i in 0..ROLL_SAMPLES {
                let mut pose = rest.clone();
                let t = duration * i as f32 / ROLL_SAMPLES as f32;
                library.sample(ClipId::RollLoop, t, rest, &mut pose);
                poses.push(pose);
            }
        }
        let standing = if rolled {
            let points = outline_points(asset, rig, std::slice::from_ref(rest));
            let hull = convex_hull(points);
            if hull.len() < 3 { Vec::new() } else { hull }
        } else {
            Vec::new()
        };
        let points = outline_points(asset, rig, &poses);
        if points.len() < 3 {
            return Self::default();
        }
        let hull = convex_hull(points);
        if hull.len() < 3 {
            return Self::default();
        }
        Self {
            hull,
            rolled,
            standing,
        }
    }

    /// How far up the creature must go, spun by `angle` about a pivot
    /// `pivot` meters above its origin, for its lowest point to rest on
    /// the ground; down too (negative) for one measured on its roll alone.
    pub fn support(&self, angle: f32, pivot: f32) -> f32 {
        let lowest = lowest(&self.hull, angle, pivot);
        if lowest.is_finite() && self.rolled {
            -lowest
        } else if lowest.is_finite() {
            (-lowest).max(0.0)
        } else {
            0.0
        }
    }

    /// The lift of a body spun by `angle` with its legs `tucked` (0 on its
    /// feet, 1 curled into a pebble): a rolled one on its shell as tucked
    /// as it is, the rest on its feet, never through the floor; any other
    /// as [`Outline::support`].
    pub fn support_tucked(&self, angle: f32, pivot: f32, tucked: f32) -> f32 {
        if !self.rolled || self.standing.is_empty() {
            return self.support(angle, pivot);
        }
        let tucked = tucked.clamp(0.0, 1.0);
        let on_feet = lowest(&self.standing, angle, pivot);
        let on_feet = if on_feet.is_finite() {
            (-on_feet).max(0.0)
        } else {
            0.0
        };
        let rolled = if tucked > 0.0 {
            self.support(angle, pivot)
        } else {
            0.0
        };
        rolled * tucked + on_feet * (1.0 - tucked)
    }

    /// The lowest point at rest, upright (0 for a creature on its soles).
    #[cfg(test)]
    pub fn floor(&self) -> f32 {
        self.hull.iter().map(|p| p.y).fold(f32::INFINITY, f32::min)
    }
}

/// The lowest point of `hull` spun by `angle` about a pivot `pivot` meters
/// up (infinite for an empty one).
fn lowest(hull: &[Vec2], angle: f32, pivot: f32) -> f32 {
    let (sin, cos) = angle.sin_cos();
    hull.iter()
        .map(|p| pivot + p.x * sin + (p.y - pivot) * cos)
        .fold(f32::INFINITY, f32::min)
}

/// The skinned vertices of `asset` in `poses`, mirrored, in the screen
/// plane (what the simulation owns left out).
fn outline_points(asset: &CreatureAsset, rig: &Rig, poses: &[Pose]) -> Vec<Vec2> {
    let skeleton = &asset.skeleton;
    let mut points = Vec::new();
    for pose in poses {
        let skin = skin_matrices(&pose.world(skeleton), skeleton);
        for part in &asset.primitives {
            if part.joints.len() != part.positions.len()
                || part.weights.len() != part.positions.len()
            {
                continue;
            }
            for ((p, j), w) in part.positions.iter().zip(&part.joints).zip(&part.weights) {
                let simulated: f32 = (0..4)
                    .filter(|&k| rig.simulated.get(j[k] as usize).copied().unwrap_or(false))
                    .map(|k| w[k])
                    .sum();
                if simulated > 0.5 {
                    continue;
                }
                let m = (0..4).fold(Mat4::ZERO, |m, k| {
                    m + skin.get(j[k] as usize).copied().unwrap_or(Mat4::IDENTITY) * w[k]
                });
                let q = m.transform_point3(*p);
                if q.is_finite() {
                    points.push(Vec2::new(q.x, q.y));
                    points.push(Vec2::new(-q.x, q.y));
                }
            }
        }
    }
    points
}

/// The convex hull of `points`, counter-clockwise (Andrew's monotone chain).
fn convex_hull(mut points: Vec<Vec2>) -> Vec<Vec2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    points.dedup_by(|a, b| (*a - *b).length_squared() < 1e-12);
    if points.len() < 3 {
        return points;
    }
    let cross = |o: Vec2, a: Vec2, b: Vec2| (a - o).perp_dot(b - o);
    let mut hull: Vec<Vec2> = Vec::with_capacity(points.len() * 2);
    for &p in &points {
        while hull.len() >= 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
            hull.pop();
        }
        hull.push(p);
    }
    let lower = hull.len() + 1;
    for &p in points.iter().rev().skip(1) {
        while hull.len() >= lower && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
            hull.pop();
        }
        hull.push(p);
    }
    hull.pop();
    hull
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hull_of_a_square_and_its_middle_is_the_square() {
        let hull = convex_hull(vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(0.5, 0.5),
            Vec2::new(1.0, 1.0),
            Vec2::new(0.0, 1.0),
        ]);
        assert_eq!(hull.len(), 4);
        assert!(!hull.contains(&Vec2::new(0.5, 0.5)));
    }

    #[test]
    fn a_stone_rolls_on_its_shell() {
        // A ball of radius 0.3 round (0, 0.4), its legs tucked: rolled, it
        // comes down onto its shell whatever the angle.
        let points = (0..64)
            .map(|i| {
                let a = i as f32 / 64.0 * std::f32::consts::TAU;
                Vec2::new(0.3 * a.cos(), 0.4 + 0.3 * a.sin())
            })
            .collect();
        // On its feet: the ball on two legs 0.1 long.
        let mut standing: Vec<Vec2> = (0..64)
            .map(|i| {
                let a = i as f32 / 64.0 * std::f32::consts::TAU;
                Vec2::new(0.3 * a.cos(), 0.4 + 0.3 * a.sin())
            })
            .collect();
        standing.extend([Vec2::new(-0.12, 0.0), Vec2::new(0.12, 0.0)]);
        let outline = Outline {
            hull: convex_hull(points),
            rolled: true,
            standing: convex_hull(standing),
        };
        for angle in [0.3f32, 1.2, 2.5, 4.0] {
            let lift = outline.support(angle, 0.4);
            assert!((lift + 0.1).abs() < 2e-3, "down 0.1 at {angle}: {lift}");
            assert!((outline.support_tucked(angle, 0.4, 1.0) - lift).abs() < 1e-6);
        }
        // Legs out, it never goes through the floor, a hair off upright
        // as much as turned over; half tucked, half way down.
        for angle in [0.0f32, 1e-3, 0.3, 1.2, 2.5, 4.0] {
            let lift = outline.support_tucked(angle, 0.4, 0.0);
            assert!(lift >= 0.0, "on its feet at {angle}: {lift}");
        }
        assert!(outline.support_tucked(1e-3, 0.4, 0.0) < 1e-3);
        let half = outline.support_tucked(1e-3, 0.4, 0.5);
        assert!((half + 0.05).abs() < 2e-3, "{half}");
    }

    #[test]
    fn the_fallback_stands_on_its_soles_and_rolls_on_its_flanks() {
        let outline = Outline::default();
        assert_eq!(outline.support(0.0, 0.33), 0.0);
        assert_eq!(outline.floor(), 0.0);
        let side = outline.support(std::f32::consts::FRAC_PI_2, 0.33);
        // On its side, the nub's tip rests on the ground.
        assert!((side - (0.385 - 0.33)).abs() < 1e-4, "{side}");
    }
}
