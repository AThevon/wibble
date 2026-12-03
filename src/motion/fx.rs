//! R and the particles: the ripples running over the body (at most four,
//! each fading out over about a second), and the particles born this frame
//! (docs/creature.md: pet bubbles, z bubbles, sparkles, droplets, pop rings, the
//! chat and proud bubbles, foam). Sparkles stay sparse: never more than
//! five alive.

use glam::Vec3;

use crate::creature::frame::{MAX_RIPPLES, ParticleKind, ParticleSpawn, Ripple};

use super::rng::Rng;

/// A ripple this old is flat (exp(-t/0.35) under 2%).
const RIPPLE_LIFE: f32 = 1.4;
const MAX_SPARKLES: usize = 5;
/// Room for the spawns of a busy frame: the frame takes the buffer they
/// were gathered in and hands back its last one, so both keep this much
/// and the live loop does not allocate when a z bubble rises.
const SPAWNS_ROOM: usize = 16;
pub const MAX_AMPLITUDE: f32 = 0.006;

#[derive(Clone, Debug, Default)]
pub struct Fx {
    ripples: Vec<Ripple>,
    /// Born this frame.
    pub spawns: Vec<ParticleSpawn>,
    /// Death times of the sparkles alive, seconds of `clock`.
    sparkles: Vec<f32>,
    clock: f32,
    /// No particles at all (a call).
    pub quiet: bool,
    /// A rigid body (a caillou's stone): nothing ripples over it.
    pub rigid: bool,
}

impl Fx {
    /// The effects of a body that is rigid (`Meta::rigid`) or not.
    pub fn rigid(rigid: bool) -> Self {
        Self {
            rigid,
            ..Self::default()
        }
    }

    /// A new frame: ages the ripples, forgets last frame's spawns.
    pub fn begin(&mut self, dt: f32) {
        self.clock += dt;
        for ripple in &mut self.ripples {
            ripple.age += dt;
        }
        self.ripples.retain(|r| r.age < RIPPLE_LIFE);
        self.spawns.clear();
        self.spawns.reserve(SPAWNS_ROOM);
        let clock = self.clock;
        self.sparkles.retain(|&end| end > clock);
    }

    /// Starts a ripple at `origin` on the surface; the oldest gives way.
    pub fn ripple(&mut self, origin: Vec3, amplitude: f32) {
        if self.rigid || !origin.is_finite() || amplitude.is_nan() || amplitude <= 0.0 {
            return;
        }
        if self.ripples.len() >= MAX_RIPPLES {
            let oldest = self
                .ripples
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.age.total_cmp(&b.1.age))
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.ripples.remove(oldest);
        }
        self.ripples.push(Ripple {
            origin,
            amplitude: amplitude.min(MAX_AMPLITUDE),
            age: 0.0,
        });
    }

    pub fn ripples(&self) -> &[Ripple] {
        &self.ripples
    }

    #[allow(clippy::too_many_arguments)]
    pub fn spawn(
        &mut self,
        kind: ParticleKind,
        position: Vec3,
        velocity: Vec3,
        size: f32,
        life: f32,
        glyph: Option<char>,
        rng: &mut Rng,
    ) {
        if self.quiet || !position.is_finite() || !velocity.is_finite() {
            return;
        }
        if kind == ParticleKind::Sparkle {
            if self.sparkles.len() >= MAX_SPARKLES {
                return;
            }
            self.sparkles.push(self.clock + life);
        }
        self.spawns.push(ParticleSpawn {
            kind,
            position,
            velocity,
            size,
            life,
            seed: rng.next_u32(),
            glyph,
        });
    }

    /// Six droplets and a ring: a film popped around `center`.
    pub fn film_pop(&mut self, center: Vec3, rng: &mut Rng) {
        self.spawn(
            ParticleKind::PopRing,
            center,
            Vec3::ZERO,
            0.03,
            0.2,
            None,
            rng,
        );
        for i in 0..6 {
            let a = i as f32 / 6.0 * std::f32::consts::TAU + rng.range(-0.3, 0.3);
            let out = Vec3::new(a.cos(), a.sin(), 0.0);
            let position = center + out * 0.1 + Vec3::new(0.0, 0.0, 0.02);
            let velocity = out * rng.range(0.35, 0.6) + Vec3::new(0.0, 0.5, 0.25);
            self.spawn(
                ParticleKind::Droplet,
                position,
                velocity,
                0.012,
                rng.range(0.5, 0.8),
                None,
                rng,
            );
        }
    }

    /// A few sparkles around `center`.
    pub fn sparkles(&mut self, center: Vec3, count: usize, spread: f32, rng: &mut Rng) {
        for _ in 0..count {
            let offset = Vec3::new(
                rng.range(-spread, spread),
                rng.range(-spread, spread) * 0.7,
                0.05,
            );
            let velocity = Vec3::new(rng.range(-0.05, 0.05), rng.range(0.05, 0.15), 0.0);
            self.spawn(
                ParticleKind::Sparkle,
                center + offset,
                velocity,
                0.05,
                0.4,
                None,
                rng,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ripples_are_capped_and_fade_out() {
        let mut fx = Fx::default();
        for i in 0..6 {
            fx.begin(0.1);
            fx.ripple(Vec3::new(i as f32, 0.0, 0.0), 0.01);
        }
        let ripples = fx.ripples();
        assert_eq!(ripples.len(), MAX_RIPPLES);
        assert!(ripples.iter().all(|r| r.amplitude <= MAX_AMPLITUDE));
        assert!(
            ripples.iter().any(|r| r.origin.x == 5.0),
            "the newest stays"
        );
        for _ in 0..20 {
            fx.begin(0.1);
        }
        assert!(fx.ripples().is_empty());
    }

    #[test]
    fn sparkles_stay_sparse_and_calls_stay_clean() {
        let mut fx = Fx::default();
        let mut rng = Rng::new(4);
        fx.begin(0.0);
        fx.sparkles(Vec3::ZERO, 9, 0.1, &mut rng);
        assert_eq!(fx.spawns.len(), MAX_SPARKLES);
        fx.begin(1.0);
        fx.quiet = true;
        fx.film_pop(Vec3::ZERO, &mut rng);
        assert!(fx.spawns.is_empty());
    }
}
