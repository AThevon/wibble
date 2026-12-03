//! The particles' lives (docs/creature.md): the motion engine spawns them, the
//! renderer moves them, lets them die, and pops its bubbles with a ring.
//! Pure logic, so it is tested without a GPU.
//!
//! A spawn comes in creature meters; at birth it is placed in the window
//! (points, y up, z toward the viewer) through the frame's model and lives
//! there: a bubble does not jump across when the creature turns round, nor
//! spin with its roll. Its velocity is mirrored with the creature at birth
//! (a drop thrown to its left still goes to its left) but not rolled: up is
//! the screen's up, where bubbles rise and drops fall.

use glam::{Mat3, Mat4, Vec3};

use crate::creature::frame::{ParticleKind, ParticleSpawn};

/// At most this many alive at once (docs/creature.md).
pub const MAX_ALIVE: usize = 24;
/// Sparkles stay sparse.
const MAX_SPARKLES: usize = 5;
/// How long a pop ring takes to open: 6 frames.
const POP_RING_LIFE: f32 = 0.2;
/// Droplets fall slower than real gravity would pull a 1 m creature's drops.
const GRAVITY: f32 = 2.6;

/// A potted plant's bits of dust (docs/sprig.md), by the glyph its events
/// give them (`motion::body` names the same): a puff of pollen floating
/// up, a crumb of soil that falls and rests, a dandelion seed drifting, a
/// petal fluttering down.
pub const POLLEN: char = '\u{273F}';
pub const CRUMB: char = '\u{25AA}';
pub const SEED: char = '\u{2733}';
pub const PETAL: char = '\u{2740}';

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub kind: ParticleKind,
    /// Window points.
    pub position: Vec3,
    /// Meters per second, window axes.
    pub velocity: Vec3,
    /// Diameter, meters.
    pub size: f32,
    pub life: f32,
    pub age: f32,
    pub seed: u32,
    pub glyph: Option<char>,
    /// Points per meter where it was born (the creature's scale then).
    pub scale: f32,
}

/// Where the creature is this frame: what places the newborn particles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// Creature meters to window points (`CreatureFrame::model`).
    pub model: Mat4,
    /// The ground's height in the window, points.
    pub ground: f32,
}

impl Placement {
    /// Points per meter, whatever the roll and the mirror.
    fn scale(&self) -> f32 {
        Mat3::from_mat4(self.model).y_axis.length().max(1e-3)
    }

    fn mirror(&self) -> f32 {
        if Mat3::from_mat4(self.model).determinant() < 0.0 {
            -1.0
        } else {
            1.0
        }
    }
}

impl Default for Placement {
    fn default() -> Self {
        Self {
            model: Mat4::IDENTITY,
            ground: 0.0,
        }
    }
}

impl Particle {
    fn from_spawn(spawn: &ParticleSpawn, place: &Placement) -> Self {
        let v = spawn.velocity;
        Self {
            kind: spawn.kind,
            position: place.model.transform_point3(spawn.position),
            velocity: Vec3::new(v.x * place.mirror(), v.y, v.z),
            size: spawn.size.max(0.002),
            life: spawn.life.max(0.05),
            age: 0.0,
            seed: spawn.seed,
            glyph: spawn.glyph,
            scale: place.scale(),
        }
    }

    /// 0 at birth, 1 when it dies.
    pub fn progress(&self) -> f32 {
        (self.age / self.life).clamp(0.0, 1.0)
    }

    fn is_bubble(&self) -> bool {
        matches!(
            self.kind,
            ParticleKind::PetBubble
                | ParticleKind::ZBubble
                | ParticleKind::ChatBubble
                | ParticleKind::ProudBubble
        )
    }

    /// A small phase from the seed, for wobbles.
    fn phase(&self) -> f32 {
        (self.seed % 997) as f32 * 0.618_034 * std::f32::consts::TAU
    }
}

#[derive(Clone, Debug, Default)]
pub struct Particles {
    alive: Vec<Particle>,
    /// Petting bubbles are drawn as hearts (a mineral's or a furry kind's,
    /// `look`): they fade out instead of popping into a ring.
    hearts: bool,
    /// Dust is tufts of fur (a furry kind's, `look`): thrown out, they
    /// flutter down instead of swelling and rising.
    tufts: bool,
    /// Its z is a letter (a fruity kind's, `look`): it fades instead of
    /// popping into a ring.
    letters: bool,
}

impl Particles {
    /// None alive; `hearts` when petting bubbles are drawn as hearts,
    /// `tufts` when dust is tufts of fur.
    pub fn new(hearts: bool, tufts: bool) -> Self {
        Self {
            alive: Vec::new(),
            hearts,
            tufts,
            letters: false,
        }
    }

    /// The same, its z a letter that fades instead of popping.
    pub fn with_letters(self, letters: bool) -> Self {
        Self { letters, ..self }
    }

    pub fn alive(&self) -> &[Particle] {
        &self.alive
    }

    #[cfg(test)]
    fn clear(&mut self) {
        self.alive.clear();
    }

    /// Moves everything `dt` seconds on, pops what is done, then takes the
    /// spawns of this frame (age 0) where `place` puts them, keeping the
    /// newest when full.
    pub fn update(&mut self, dt: f32, spawns: &[ParticleSpawn], place: &Placement) {
        let dt = dt.clamp(0.0, 0.25);
        let mut rings = Vec::new();
        for p in &mut self.alive {
            p.age += dt;
            step(p, dt, place.ground, self.tufts);
            let heart = self.hearts && p.kind == ParticleKind::PetBubble;
            let letter = self.letters && p.kind == ParticleKind::ZBubble;
            if p.age >= p.life && p.is_bubble() && !heart && !letter {
                rings.push(Particle {
                    kind: ParticleKind::PopRing,
                    position: p.position,
                    velocity: Vec3::ZERO,
                    size: (p.size * 0.6).clamp(0.02, 0.06),
                    life: POP_RING_LIFE,
                    age: 0.0,
                    seed: p.seed,
                    glyph: None,
                    scale: p.scale,
                });
            }
        }
        self.alive.retain(|p| p.age < p.life);
        for ring in rings {
            self.push(ring);
        }
        for spawn in spawns {
            if spawn.kind == ParticleKind::Sparkle
                && self
                    .alive
                    .iter()
                    .filter(|p| p.kind == ParticleKind::Sparkle)
                    .count()
                    >= MAX_SPARKLES
            {
                continue;
            }
            self.push(Particle::from_spawn(spawn, place));
        }
    }

    fn push(&mut self, particle: Particle) {
        if self.alive.len() >= MAX_ALIVE {
            // The one closest to its end makes room.
            if let Some(oldest) = (0..self.alive.len()).max_by(|&a, &b| {
                self.alive[a]
                    .progress()
                    .total_cmp(&self.alive[b].progress())
            }) {
                self.alive.swap_remove(oldest);
            }
        }
        self.alive.push(particle);
    }
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Moves `p` on by `dt` seconds; `ground` is the floor's height in points;
/// `tufts` when dust is tufts of fur.
fn step(p: &mut Particle, dt: f32, ground: f32, tufts: bool) {
    let t = p.age;
    let phase = p.phase();
    let scale = p.scale;
    match p.kind {
        ParticleKind::PetBubble | ParticleKind::ZBubble => {
            // Rises with a side to side wobble.
            let sway = (t * 5.0 + phase).cos() * 0.05;
            p.position += (p.velocity + Vec3::new(sway, 0.0, 0.0)) * dt * scale;
        }
        ParticleKind::ProudBubble => {
            // Out of the hole to the side, the push fading fast, and up
            // once clear of the face: an arc round it, slowing as it rises.
            let out = (-t / 0.22).exp();
            let up = smoothstep(0.3, 0.75, t) * (1.0 - p.progress()).max(0.15);
            let drift = (t * 2.0 + phase).sin() * 0.015;
            let v = Vec3::new(
                p.velocity.x * out + drift,
                p.velocity.y * up,
                p.velocity.z * out,
            );
            p.position += v * dt * scale;
        }
        ParticleKind::ChatBubble => {
            // Slows as it rises, a slight drift.
            let ease = (1.0 - p.progress()).max(0.15);
            let drift = (t * 2.0 + phase).sin() * 0.015;
            p.position += (p.velocity * ease + Vec3::new(drift, 0.0, 0.0)) * dt * scale;
        }
        ParticleKind::Droplet => {
            p.velocity.y -= GRAVITY * dt;
            p.position += p.velocity * dt * scale;
            let floor = ground + 0.004 * scale;
            if p.position.y <= floor {
                // Landed: it stays and fades fast.
                p.position.y = floor;
                p.velocity = Vec3::ZERO;
                p.life = p.life.min(p.age + 0.15);
            }
        }
        ParticleKind::Foam => {
            p.velocity.y -= GRAVITY * dt;
            p.position += p.velocity * dt * scale;
            let floor = ground + p.size * 0.5 * scale;
            if p.position.y <= floor {
                // Landed: it joins the pile (drawn by its own window).
                p.position.y = floor;
                p.velocity = Vec3::ZERO;
                p.life = p.life.min(p.age + 0.12);
            }
        }
        ParticleKind::Sparkle if p.glyph.is_some() => {
            // A note (a fruity kind's snap or strum): floats up with a lazy
            // sway, slowing as it fades.
            let ease = (1.0 - 0.6 * p.progress()).max(0.2);
            let sway = (t * 4.0 + phase).sin() * 0.05;
            p.position += (p.velocity * ease + Vec3::new(sway, 0.0, 0.0)) * dt * scale;
        }
        ParticleKind::Sparkle | ParticleKind::PopRing => {
            p.position += p.velocity * dt * scale;
        }
        ParticleKind::Dust if p.glyph == Some(POLLEN) => {
            // Pollen: puffed out, slowed by the air at once, then floating
            // up a little with a lazy sway.
            let drag = (-t / 0.3).exp();
            let sway = (t * 3.0 + phase).sin() * 0.03 * (1.0 - drag);
            let v = Vec3::new(
                p.velocity.x * drag + sway,
                p.velocity.y * drag + 0.12 * (1.0 - drag),
                p.velocity.z * drag,
            );
            p.position += v * dt * scale;
        }
        ParticleKind::Dust if p.glyph == Some(CRUMB) => {
            // A crumb of soil: thrown, it falls and lands, rests a moment
            // and fades.
            p.velocity.y -= GRAVITY * 1.4 * dt;
            p.position += p.velocity * dt * scale;
            let floor = ground + p.size * 0.35 * scale;
            if p.position.y <= floor {
                p.position.y = floor;
                p.velocity = Vec3::ZERO;
                p.life = p.life.min(p.age + 0.35);
            }
        }
        ParticleKind::Dust if p.glyph == Some(SEED) || p.glyph == Some(PETAL) => {
            // A seed off a dandelion drifts on the air, rising a little; a
            // petal flutters down side to side; both rest on the floor.
            let drag = (-t / 0.3).exp();
            let (lift, swing) = if p.glyph == Some(SEED) {
                (0.03, 0.05)
            } else {
                (-0.16, 0.1)
            };
            let sway = (t * 4.5 + phase).sin() * swing * (1.0 - drag);
            let v = Vec3::new(
                p.velocity.x * drag + sway,
                p.velocity.y * drag + lift * (1.0 - drag),
                p.velocity.z * drag,
            );
            p.position += v * dt * scale;
            let floor = ground + p.size * 0.2 * scale;
            p.position.y = p.position.y.max(floor);
        }
        ParticleKind::Dust if tufts && p.glyph.is_none() => {
            // A tuft of fur: thrown out, slowed by the air, then
            // fluttering down side to side like a feather, resting on
            // the floor as it fades.
            let drag = (-t / 0.25).exp();
            let fall = 0.2 * (1.0 - drag);
            let sway = (t * 6.0 + phase).sin() * 0.08 * (1.0 - drag);
            let v = Vec3::new(
                p.velocity.x * drag + sway,
                p.velocity.y * drag - fall,
                p.velocity.z * drag,
            );
            p.position += v * dt * scale;
            let floor = ground + p.size * 0.15 * scale;
            p.position.y = p.position.y.max(floor);
        }
        ParticleKind::Dust => {
            // Thrown out fast, slowed by the air at once, then drifting
            // up a little as it swells and thins, never under the floor.
            let drag = (-t / 0.2).exp();
            let v = Vec3::new(
                p.velocity.x * drag,
                p.velocity.y * drag + 0.04 * (1.0 - drag),
                p.velocity.z * drag,
            );
            p.position += v * dt * scale;
            let floor = ground + p.size * 0.3 * scale;
            p.position.y = p.position.y.max(floor);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spawn(kind: ParticleKind) -> ParticleSpawn {
        ParticleSpawn {
            kind,
            position: Vec3::new(0.0, 0.3, 0.1),
            velocity: Vec3::new(0.0, 0.1, 0.0),
            size: 0.04,
            life: 1.0,
            seed: 3,
            glyph: None,
        }
    }

    /// The creature 150 pt per meter, its origin at (90, 0), facing `facing`.
    fn place(facing: f32) -> Placement {
        Placement {
            model: Mat4::from_translation(Vec3::new(90.0, 0.0, 0.0))
                * Mat4::from_scale(Vec3::new(150.0 * facing, 150.0, 150.0)),
            ground: 0.0,
        }
    }

    #[test]
    fn a_bubble_rises_then_pops_into_a_ring() {
        let mut particles = Particles::default();
        particles.update(0.0, &[spawn(ParticleKind::PetBubble)], &place(1.0));
        assert_eq!(particles.alive().len(), 1);
        assert_eq!(particles.alive()[0].position, Vec3::new(90.0, 45.0, 15.0));
        for _ in 0..20 {
            particles.update(1.0 / 30.0, &[], &place(1.0));
        }
        assert!(particles.alive()[0].position.y > 45.0);
        for _ in 0..11 {
            particles.update(1.0 / 30.0, &[], &place(1.0));
        }
        let kinds: Vec<_> = particles.alive().iter().map(|p| p.kind).collect();
        assert_eq!(kinds, [ParticleKind::PopRing]);
        for _ in 0..8 {
            particles.update(1.0 / 30.0, &[], &place(1.0));
        }
        assert!(particles.alive().is_empty());
    }

    #[test]
    fn hearts_fade_without_a_ring() {
        let mut particles = Particles::new(true, false);
        particles.update(0.0, &[spawn(ParticleKind::PetBubble)], &place(1.0));
        for _ in 0..40 {
            particles.update(1.0 / 30.0, &[], &place(1.0));
        }
        assert!(particles.alive().is_empty());
    }

    #[test]
    fn a_turn_does_not_move_the_living() {
        let mut particles = Particles::default();
        let mut thrown = spawn(ParticleKind::Sparkle);
        thrown.position.x = 0.2;
        thrown.velocity = Vec3::new(0.3, 0.0, 0.0);
        particles.update(0.0, &[thrown], &place(-1.0));
        let born = particles.alive()[0];
        assert_eq!(born.position.x, 90.0 - 30.0, "placed mirrored");
        // The creature turns round: the sparkle stays and keeps its way.
        particles.update(0.1, &[], &place(1.0));
        let now = particles.alive()[0];
        assert!(now.position.x < born.position.x, "still going to its left");
        assert!((now.position.x - (born.position.x - 0.3 * 0.1 * 150.0)).abs() < 1e-3);
    }

    #[test]
    fn the_proud_bubble_goes_round_the_face() {
        let mut particles = Particles::default();
        let proud = ParticleSpawn {
            kind: ParticleKind::ProudBubble,
            position: Vec3::new(0.0, 0.36, 0.1),
            velocity: Vec3::new(1.3, 1.6, 0.15),
            size: 0.14,
            life: 1.6,
            seed: 3,
            glyph: Some('!'),
        };
        particles.update(0.0, &[proud], &place(1.0));
        let mut top: f32 = 0.0;
        for _ in 0..47 {
            particles.update(1.0 / 30.0, &[], &place(1.0));
            let p = particles.alive()[0].position;
            // Creature meters: the face spans x -0.16..0.16, z 0.45..0.70;
            // the bubble's 0.07 radius never covers it.
            let (x, y) = ((p.x - 90.0) / 150.0, p.y / 150.0);
            if (0.38..0.77).contains(&y) {
                assert!(x > 0.16 + 0.07, "beside the face at {y}: x {x}");
            }
            top = top.max(y);
        }
        assert!(top > 0.85, "it rises over the head: {top}");
    }

    #[test]
    fn never_more_than_24_nor_5_sparkles() {
        let mut particles = Particles::default();
        let many: Vec<_> = (0..40).map(|_| spawn(ParticleKind::Droplet)).collect();
        particles.update(0.0, &many, &place(1.0));
        assert_eq!(particles.alive().len(), MAX_ALIVE);
        particles.clear();
        let sparkles: Vec<_> = (0..9).map(|_| spawn(ParticleKind::Sparkle)).collect();
        particles.update(0.0, &sparkles, &place(1.0));
        assert_eq!(particles.alive().len(), MAX_SPARKLES);
    }

    #[test]
    fn dust_puffs_out_and_up_never_under_the_floor() {
        let mut particles = Particles::default();
        let mut puff = spawn(ParticleKind::Dust);
        puff.position = Vec3::new(0.1, 0.03, 0.1);
        puff.velocity = Vec3::new(0.6, 0.12, 0.0);
        puff.size = 0.1;
        particles.update(0.0, &[puff], &place(1.0));
        let born = particles.alive()[0].position;
        let mut high: f32 = born.y;
        for _ in 0..25 {
            particles.update(1.0 / 30.0, &[], &place(1.0));
            let p = particles.alive()[0].position;
            high = high.max(p.y);
            assert!(p.y >= 0.1 * 0.3 * 150.0 - 1e-3, "above the floor: {}", p.y);
        }
        let now = particles.alive()[0].position;
        assert!(now.x > born.x + 4.0, "thrown out: {}", now.x - born.x);
        assert!(
            now.y > born.y + 1.0,
            "up a little: {} over {}",
            now.y,
            born.y
        );
        assert!(high - now.y < 1.0, "it drifts, it does not fall back");
    }

    #[test]
    fn tufts_flutter_down_to_the_floor() {
        let mut particles = Particles::new(true, true);
        let mut tuft = spawn(ParticleKind::Dust);
        tuft.position = Vec3::new(0.1, 0.1, 0.1);
        tuft.velocity = Vec3::new(0.8, 0.4, 0.0);
        tuft.size = 0.1;
        particles.update(0.0, &[tuft], &place(1.0));
        let born = particles.alive()[0].position;
        let mut high: f32 = born.y;
        for _ in 0..25 {
            particles.update(1.0 / 30.0, &[], &place(1.0));
            let p = particles.alive()[0].position;
            high = high.max(p.y);
            assert!(p.y >= 0.1 * 0.15 * 150.0 - 1e-3, "above the floor: {}", p.y);
        }
        let now = particles.alive()[0].position;
        assert!(now.x > born.x + 4.0, "thrown out: {}", now.x - born.x);
        assert!(high > born.y + 2.0, "tossed up first: {high}");
        assert!(now.y < high - 2.0, "then down: {} from {high}", now.y);
    }

    #[test]
    fn droplets_land_and_fade() {
        let mut particles = Particles::default();
        particles.update(0.0, &[spawn(ParticleKind::Droplet)], &place(1.0));
        for _ in 0..30 {
            particles.update(1.0 / 30.0, &[], &place(1.0));
        }
        assert!(particles.alive().is_empty(), "landed and gone");
    }

    #[test]
    fn a_note_floats_up_and_a_letter_fades_without_a_ring() {
        let mut particles = Particles::new(true, false).with_letters(true);
        let mut note = spawn(ParticleKind::Sparkle);
        note.position = Vec3::new(0.0, 0.3, 0.1);
        note.velocity = Vec3::new(0.05, 0.2, 0.0);
        note.glyph = Some('\u{266A}');
        note.life = 1.0;
        let mut z = spawn(ParticleKind::ZBubble);
        z.life = 0.5;
        particles.update(0.0, &[note, z], &place(1.0));
        let born = particles.alive()[0].position;
        for _ in 0..12 {
            particles.update(1.0 / 30.0, &[], &place(1.0));
        }
        let up = particles.alive()[0].position;
        assert!(
            up.y > born.y + 4.0,
            "it floats up: {} from {}",
            up.y,
            born.y
        );
        for _ in 0..10 {
            particles.update(1.0 / 30.0, &[], &place(1.0));
        }
        assert!(
            particles
                .alive()
                .iter()
                .all(|p| p.kind != ParticleKind::PopRing),
            "a letter does not pop"
        );
    }

    #[test]
    fn a_crumb_falls_and_rests_pollen_floats_up() {
        let mut particles = Particles::new(true, false);
        let mut crumb = spawn(ParticleKind::Dust);
        crumb.glyph = Some(CRUMB);
        crumb.velocity = Vec3::new(0.3, 0.6, 0.0);
        crumb.life = 1.1;
        let mut pollen = spawn(ParticleKind::Dust);
        pollen.glyph = Some(POLLEN);
        pollen.velocity = Vec3::new(0.0, 0.0, 0.0);
        pollen.life = 3.0;
        particles.update(0.0, &[crumb, pollen], &place(1.0));
        let start = particles.alive().to_vec();
        for _ in 0..24 {
            particles.update(1.0 / 30.0, &[], &place(1.0));
        }
        let at = |kind: char| {
            particles
                .alive()
                .iter()
                .find(|p| p.glyph == Some(kind))
                .copied()
        };
        let crumb_now = at(CRUMB).expect("still there");
        assert!(
            crumb_now.position.y < start[0].position.y,
            "fell: {crumb_now:?}"
        );
        assert_eq!(crumb_now.velocity, Vec3::ZERO, "rests on the floor");
        assert!(crumb_now.life < 1.1, "and fades soon after");
        let pollen_now = at(POLLEN).expect("still there");
        assert!(pollen_now.position.y > start[1].position.y, "floats up");
    }
}
