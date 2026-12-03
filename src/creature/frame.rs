//! What the animator hands the renderer each frame.
//!
//! 3D positions are in the creature's space (glTF, meters, origin on the
//! ground between the feet, Y up, facing +Z), before [`CreatureFrame::model`].

use glam::{Mat4, Quat, Vec2, Vec3};

use super::face::{FaceParams, FilmMode};
use super::pose::Pose;

/// One frame of the creature, ready to draw.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureFrame {
    /// The joints' local transforms.
    pub pose: Pose,
    /// Skinning matrices (world times inverse bind), one per skin joint.
    pub skin: Vec<Mat4>,
    /// Creature space to window points: the creature's origin placed in its
    /// window (bottom-left origin, y up, z toward the viewer, 1 m =
    /// `150 * size` pt), mirrored on x when it faces left (then the front
    /// face winding flips), and spun by its roll. The renderer adds the
    /// camera: orthographic, pitched 6 degrees down (docs/creature.md).
    pub model: Mat4,
    pub face: FaceParams,
    /// Particles born this frame; the renderer moves them and lets them die
    /// (at most 24 alive, docs/creature.md).
    pub particles: Vec<ParticleSpawn>,
    /// The vertex ripples running, at most [`MAX_RIPPLES`].
    pub ripples: Vec<Ripple>,
    pub film: FilmState,
    pub shadow: ShadowParams,
    /// The toys drawn with the creature, in its space (docs/creature.md): the dish it
    /// eats from, the berry in its hand, the marble it plays with.
    pub toys: Vec<ToyPose>,
}

pub const MAX_RIPPLES: usize = 4;

/// A toy to draw (docs/creature.md, the `prop_*.glb` files).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toy {
    /// The saucer, with the berries still on it (raspberry, lime, sky).
    Dish { berries: [bool; 3] },
    /// One bubbleberry on its own (0 raspberry, 1 lime, 2 sky), or the
    /// bite of its kind's dish at that place.
    Berry(u8),
    /// The marble, or the ball that stands for it.
    Marble {
        look: crate::creature::scene::ToyLook,
    },
    /// The suds pile with this many foam bubbles left (the highest go
    /// first; the renderer pops them as they go).
    Foam { left: u8 },
}

/// The dish and its berries are drawn this much bigger than the documented
/// 0.22 m saucer and 0.045 m berries: at 150 pt a berry is 7 pt, too small
/// to see hop and fly.
pub const DISH_SCALE: f32 = 1.3;

/// The marble likewise: 0.08 m is 12 pt, a speck; drawn 0.11 m across.
pub const MARBLE_SCALE: f32 = 1.4;

/// The order the jelly takes the berries off its dish: the one nearest its hand
/// first (sky, raspberry, lime; the hand is on the dish's +x side).
pub const DISH_TAKE_ORDER: [usize; 3] = [2, 0, 1];

impl Toy {
    /// The dish with `berries` (0 to 3) still on it, the first taken gone first.
    pub fn dish(berries: u8) -> Self {
        let mut left = [false; 3];
        let taken = 3 - usize::from(berries.min(3));
        for &i in DISH_TAKE_ORDER.iter().skip(taken) {
            left[i] = true;
        }
        Toy::Dish { berries: left }
    }
}

/// A toy placed: its own space (the GLB's, meters, its bottom centre at
/// the origin) turned by `rotation`, scaled by `scale`, its origin at
/// `position` (the space of the frame it is in).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToyPose {
    pub toy: Toy,
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
    /// Its contact shadow's strength, 0 (none: in the air, in a hand) to 1.
    pub shadow: f32,
}

impl ToyPose {
    /// `toy` standing at `position`, unturned, with its full shadow.
    pub fn at(toy: Toy, position: Vec3) -> Self {
        Self {
            toy,
            position,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
            shadow: 1.0,
        }
    }
}

/// The particles (docs/creature.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParticleKind {
    PetBubble,
    ZBubble,
    Sparkle,
    Droplet,
    PopRing,
    ChatBubble,
    ProudBubble,
    Foam,
    /// A soft puff of dust where a caillou lands or pats itself
    /// (`dust_puff`, `pat`): it swells, drifts up and fades.
    Dust,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleSpawn {
    pub kind: ParticleKind,
    /// Where it starts, creature space.
    pub position: Vec3,
    /// Meters per second, creature space.
    pub velocity: Vec3,
    /// Diameter, meters.
    pub size: f32,
    /// Seconds it lives before it pops or fades.
    pub life: f32,
    /// For its look (wobble phase, glyph variant).
    pub seed: u32,
    /// The glyph a proud bubble holds ("!"), if any.
    pub glyph: Option<char>,
}

/// One damped radial wave over the body (docs/creature.md).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ripple {
    /// Where it started on the surface, creature space.
    pub origin: Vec3,
    /// Meters, at most 0.006.
    pub amplitude: f32,
    /// Seconds since it started.
    pub age: f32,
}

/// The soap film in the hole, after the motion engine's spring and events.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilmState {
    /// How much of the hole it covers, 0 .. 1, from the rim inward.
    pub coverage: f32,
    /// Along the hole axis, -1 .. 1.
    pub bulge: f32,
    pub mode: FilmMode,
    /// A pop under way.
    pub pop: Option<FilmPop>,
    /// The tint of [`FilmMode::Flash`], linear RGB.
    pub flash: Option<Vec3>,
}

impl Default for FilmState {
    fn default() -> Self {
        Self {
            coverage: 0.0,
            bulge: 0.0,
            mode: FilmMode::Calm,
            pop: None,
            flash: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilmPop {
    /// Where the dissolve starts, in the disc's UV (0..1).
    pub origin: Vec2,
    /// Seconds since it started.
    pub age: f32,
}

/// The contact shadow (docs/creature.md).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShadowParams {
    /// The creature origin's height above the ground, meters.
    pub height: f32,
    /// Where the shadow's centre is on the ground, creature x and z, meters.
    pub center: Vec2,
    /// Both feet are planted: the two foot spots show.
    pub feet_planted: bool,
}
