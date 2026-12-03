//! The face the shader draws, decoded from the `ctrl_*` data bones.
//!
//! Data-bone contract (docs/creature.md): a parameter is the delta of the bone's glTF
//! local translation from its bind (rest) translation, in its parent's glTF
//! axes: `x`, `y`, `z` below are that delta's components. Enum channels are
//! keyed constant and rounded here. Besides translations, `ctrl_gaze`'s local
//! scale x is the pupil size (1 at rest) and a lid bone's rotation is the lid
//! tilt: the twist of its rotation from rest about its local Z axis.
//!
//! | Bone         | x                 | y                    | z                     |
//! |--------------|-------------------|----------------------|-----------------------|
//! | `ctrl_gaze`  | gaze x, -1..1     | gaze y, -1..1        |                       |
//! | `ctrl_lid_L` | upper lid, 0..1   | lower lid, 0..1      | eye shape (enum)      |
//! | `ctrl_lid_R` | same              | same                 | same                  |
//! | `ctrl_mouth` | mouth shape (enum)| open, 0..1           | width and curve, -1..1|
//! | `ctrl_fx`    | blush, 0..1       | freckles, 0..1 (1.x chase) | inner light, 0..1 |
//! | `ctrl_film`  | coverage, 0..1    | bulge, -1..1         | film mode (enum)      |
//! | `ctrl_geode` | bristle, -1..1    | flicker, 0..1        | crystal mode (enum)   |
//! | `ctrl_tail`  | swish, 0..1       | puff, 0..1           | tail mood (enum)      |
//! | `ctrl_glasses` | glint, 0..1 (1.x ting) | see-through, 0..1 |                     |
//! | `ctrl_bloom` | flower open, 0..1 | pollen, 0..1         |                       |
//!
//! `ctrl_geode` is Caillou's (docs/caillou.md, "Data bones"): its crystals
//! splaying open (1) or folding in (-1), how much their light jitters, and
//! how it plays. On Caillou `ctrl_fx` y lights the crystals where the
//! jelly's lights its freckles, and z glows in the geode's bowl.
//!
//! `ctrl_tail` is Tiggy's (docs/tiggy.md, "Data bones"): how much swish
//! the motion engine may add over the clip's tail, how puffed it is
//! (startled), and its mood. On Tiggy `ctrl_fx` y is a glint over its fur
//! (1.x a sweep across it) where the jelly's lights its freckles, z its
//! eye shine; its mouth has one more shape, the roar.
//!
//! `ctrl_glasses` is Melow's (docs/melow.md, "Data bones"): the glint of
//! its sunglasses' lenses (1.x a "ting" of light sweeping across both, the
//! fraction its phase) and how much its eyes show through them (0 the
//! lenses dark). On Melow `ctrl_fx` y is a glossy sheen over its rind (1.x
//! a sweep across it) where the jelly lights its freckles; its eyes sit
//! behind the glasses, seen over the frame when it lowers them.
//!
//! `ctrl_bloom` is Sprig's (docs/sprig.md, "Data bones"): how far its bud
//! has opened into a flower (as the clips key its petals) and the pollen
//! on its flower's heart. On Sprig `ctrl_fx` y is a sunlit glow (its
//! leaves lit through, basking) where the jelly lights its freckles, and z
//! (the jelly's inner light) how wet it is after a watering. Its own
//! `ctrl_light` (its lean toward the light) is the motion engine's alone.
//!
//! A missing bone leaves its parameters neutral.

use glam::Vec3;

use super::asset::Skeleton;
use super::pose::Pose;

pub const GAZE: &str = "ctrl_gaze";
pub const LID_L: &str = "ctrl_lid_L";
pub const LID_R: &str = "ctrl_lid_R";
pub const MOUTH: &str = "ctrl_mouth";
pub const FX: &str = "ctrl_fx";
pub const FILM: &str = "ctrl_film";
pub const GEODE: &str = "ctrl_geode";
pub const TAIL: &str = "ctrl_tail";
pub const GLASSES: &str = "ctrl_glasses";
pub const BLOOM: &str = "ctrl_bloom";

/// Pupil radius (in lens units) at scale 1, and its limits (docs/creature.md).
pub const PUPIL_RADIUS: f32 = 0.19;
pub const PUPIL_MIN: f32 = 0.12;
pub const PUPIL_MAX: f32 = 0.34;

/// `ctrl_lid_*` z (docs/creature.md).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EyeShape {
    #[default]
    Open,
    /// "^", the lens filled with lid.
    Happy,
    Closed,
    Dizzy,
    /// Small pupil, an extra highlight.
    Wide,
    /// The big highlight becomes a star.
    Sparkle,
}

/// `ctrl_mouth` x (docs/creature.md).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MouthShape {
    #[default]
    Smile,
    O,
    Wobbly,
    /// The open "D" smile.
    OpenSmile,
    Yawn,
    /// Alternates `Smile` and `O` at 6 Hz, driven by the renderer's time.
    Chew,
    Flat,
    Pout,
    /// Tiggy's roar: wide open, two little fangs on top, the tongue.
    Roar,
}

/// `ctrl_tail` z (docs/tiggy.md): the mood a tiggy's tail tells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TailMood {
    #[default]
    Relaxed,
    /// Up and curling.
    Proud,
    /// Swishing, mischievous.
    Swish,
    /// Bristling, startled.
    Puffed,
    /// Wrapped round it, asleep.
    Wrapped,
    Low,
    /// Lashing, about to pounce.
    Lash,
}

/// `ctrl_film` z (docs/creature.md).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilmMode {
    #[default]
    Calm,
    Think,
    Sad,
    Muted,
    Glassy,
    Flash,
    Beat,
}

/// `ctrl_geode` z (docs/caillou.md): how a caillou's crystal light plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CrystalMode {
    #[default]
    Calm,
    /// Points of light that come and go over the facets.
    Twinkle,
    /// A nervous jitter (grabbed, panicking): `flicker` says how much.
    Flicker,
    /// A slow glow and fade (asleep, at rest).
    Breathe,
    /// One bright flash.
    Flash,
    /// Duller than at rest (sad).
    Dim,
}

/// One eye's lids.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lid {
    /// How far the upper lid is down, 0 open .. 1 shut.
    pub upper: f32,
    /// How far the lower lid is up, 0 .. 1.
    pub lower: f32,
    pub shape: EyeShape,
    /// Radians, counter-clockwise as the viewer sees it.
    pub tilt: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceParams {
    /// Where the pupils look, each -1..1 (x toward the creature's left, +X).
    pub gaze: [f32; 2],
    /// `ctrl_gaze` scale x: 1 at rest; see [`FaceParams::pupil_radius`].
    pub pupil_scale: f32,
    pub lid_left: Lid,
    pub lid_right: Lid,
    pub mouth: MouthShape,
    /// 0 closed .. 1 open.
    pub mouth_open: f32,
    /// Width and curvature, -1 .. 1 (0 neutral).
    pub mouth_curve: f32,
    /// 0 .. 1.
    pub blush: f32,
    /// How lit the freckles are, 0 .. 1.
    pub freckles: f32,
    /// The loading ring's phase, 0 .. 1, while the freckles chase (data 1.x).
    pub freckle_chase: Option<f32>,
    /// The swallowed light's progress down the body, 0 .. 1 (0: none).
    pub inner_light: f32,
    /// How much of the hole the film covers, 0 .. 1.
    pub film_coverage: f32,
    /// The clip's film bulge, -1 .. 1 (the motion engine adds its spring).
    pub film_bulge: f32,
    pub film_mode: FilmMode,
    /// A caillou's crystals (`ctrl_geode`): splayed open (1) to folded in
    /// (-1), the clips' pose of the `crystal_*` bones as a number.
    pub bristle: f32,
    /// How much the crystal light jitters, 0 .. 1.
    pub flicker: f32,
    pub crystal_mode: CrystalMode,
    /// A tiggy's tail (`ctrl_tail`): how much swish the motion engine may
    /// add over the clip's, 0 .. 1, how puffed it is, 0 .. 1, its mood.
    pub tail_swish: f32,
    pub tail_puff: f32,
    pub tail_mood: TailMood,
    /// A melow's sunglasses (`ctrl_glasses`): the lenses' glint, 0 .. 2
    /// (1.x a ting sweeping across them, the fraction its phase), and how
    /// much its eyes show through them, 0 .. 1.
    pub glasses_glint: f32,
    pub glasses_clear: f32,
    /// A sprig's flower (`ctrl_bloom`): how far its bud is open, 0 .. 1,
    /// and its heart's pollen, 0 .. 1.
    pub bloom_open: f32,
    pub bloom_pollen: f32,
    /// The wet eyes of a sad creature (docs/creature.md): a row of highlights
    /// along the lower lid. No data bone carries it: the motion engine sets
    /// it (`sad_droop`), `decode` leaves it off.
    pub wet: bool,
}

impl Default for FaceParams {
    fn default() -> Self {
        Self {
            gaze: [0.0; 2],
            pupil_scale: 1.0,
            lid_left: Lid::default(),
            lid_right: Lid::default(),
            mouth: MouthShape::Smile,
            mouth_open: 0.0,
            mouth_curve: 0.0,
            blush: 0.0,
            freckles: 0.0,
            freckle_chase: None,
            inner_light: 0.0,
            film_coverage: 0.0,
            film_bulge: 0.0,
            film_mode: FilmMode::Calm,
            bristle: 0.0,
            flicker: 0.0,
            crystal_mode: CrystalMode::Calm,
            tail_swish: 0.0,
            tail_puff: 0.0,
            tail_mood: TailMood::Relaxed,
            glasses_glint: 0.0,
            glasses_clear: 0.0,
            bloom_open: 0.0,
            bloom_pollen: 0.0,
            wet: false,
        }
    }
}

impl FaceParams {
    /// Decodes the face from `pose`; see the module's table.
    pub fn from_pose(pose: &Pose, skeleton: &Skeleton) -> Self {
        FaceRig::new(skeleton).decode(pose, skeleton)
    }

    /// The pupil radius in lens units, clamped to the range docs/creature.md gives.
    pub fn pupil_radius(&self) -> f32 {
        (PUPIL_RADIUS * self.pupil_scale).clamp(PUPIL_MIN, PUPIL_MAX)
    }
}

/// The face's data bones, looked up once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FaceRig {
    pub gaze: Option<usize>,
    pub lid_left: Option<usize>,
    pub lid_right: Option<usize>,
    pub mouth: Option<usize>,
    pub fx: Option<usize>,
    pub film: Option<usize>,
    pub geode: Option<usize>,
    pub tail: Option<usize>,
    pub glasses: Option<usize>,
    pub bloom: Option<usize>,
}

impl FaceRig {
    pub fn new(skeleton: &Skeleton) -> Self {
        Self {
            gaze: skeleton.find(GAZE),
            lid_left: skeleton.find(LID_L),
            lid_right: skeleton.find(LID_R),
            mouth: skeleton.find(MOUTH),
            fx: skeleton.find(FX),
            film: skeleton.find(FILM),
            geode: skeleton.find(GEODE),
            tail: skeleton.find(TAIL),
            glasses: skeleton.find(GLASSES),
            bloom: skeleton.find(BLOOM),
        }
    }

    pub fn decode(&self, pose: &Pose, skeleton: &Skeleton) -> FaceParams {
        let mut face = FaceParams::default();
        let delta = |bone: Option<usize>| data_delta(bone, pose, skeleton);
        if let Some(gaze) = delta(self.gaze) {
            face.gaze = [gaze.x.clamp(-1.0, 1.0), gaze.y.clamp(-1.0, 1.0)];
        }
        if let Some(scale) = self.gaze.and_then(|i| pose.locals.get(i)).map(|t| t.s.x) {
            face.pupil_scale = scale.max(0.0);
        }
        face.lid_left = self.lid(self.lid_left, pose, skeleton);
        face.lid_right = self.lid(self.lid_right, pose, skeleton);
        if let Some(mouth) = delta(self.mouth) {
            face.mouth = mouth_shape(mouth.x);
            face.mouth_open = mouth.y.clamp(0.0, 1.0);
            face.mouth_curve = mouth.z.clamp(-1.0, 1.0);
        }
        if let Some(fx) = delta(self.fx) {
            face.blush = fx.x.clamp(0.0, 1.0);
            face.freckles = fx.y.clamp(0.0, 1.0);
            face.freckle_chase = (fx.y > 1.0).then(|| (fx.y - 1.0).clamp(0.0, 1.0));
            face.inner_light = fx.z.clamp(0.0, 1.0);
        }
        if let Some(film) = delta(self.film) {
            face.film_coverage = film.x.clamp(0.0, 1.0);
            face.film_bulge = film.y.clamp(-1.0, 1.0);
            face.film_mode = film_mode(film.z);
        }
        if let Some(geode) = delta(self.geode) {
            face.bristle = geode.x.clamp(-1.0, 1.0);
            face.flicker = geode.y.clamp(0.0, 1.0);
            face.crystal_mode = crystal_mode(geode.z);
        }
        if let Some(tail) = delta(self.tail) {
            face.tail_swish = tail.x.clamp(0.0, 1.0);
            face.tail_puff = tail.y.clamp(0.0, 1.0);
            face.tail_mood = tail_mood(tail.z);
        }
        if let Some(glasses) = delta(self.glasses) {
            face.glasses_glint = glasses.x.clamp(0.0, 1.999);
            face.glasses_clear = glasses.y.clamp(0.0, 1.0);
        }
        if let Some(bloom) = delta(self.bloom) {
            face.bloom_open = bloom.x.clamp(0.0, 1.0);
            face.bloom_pollen = bloom.y.clamp(0.0, 1.0);
        }
        face
    }

    fn lid(&self, bone: Option<usize>, pose: &Pose, skeleton: &Skeleton) -> Lid {
        let Some(delta) = data_delta(bone, pose, skeleton) else {
            return Lid::default();
        };
        let tilt = bone
            .and_then(|i| Some((pose.locals.get(i)?.r, skeleton.joints.get(i)?.rest.r)))
            .map(|(now, rest)| {
                let q = rest.inverse() * now;
                // The twist about local Z, in -pi..pi.
                let twist = 2.0 * q.z.atan2(q.w);
                if twist > std::f32::consts::PI {
                    twist - std::f32::consts::TAU
                } else if twist < -std::f32::consts::PI {
                    twist + std::f32::consts::TAU
                } else {
                    twist
                }
            })
            .unwrap_or(0.0);
        Lid {
            upper: delta.x.clamp(0.0, 1.0),
            lower: delta.y.clamp(0.0, 1.0),
            shape: eye_shape(delta.z),
            tilt,
        }
    }
}

/// The data bone's translation minus its rest translation.
fn data_delta(bone: Option<usize>, pose: &Pose, skeleton: &Skeleton) -> Option<Vec3> {
    let index = bone?;
    Some(pose.locals.get(index)?.t - skeleton.joints.get(index)?.rest.t)
}

/// The enum value nearest `value`, clamped to `0..count`.
fn round_enum(value: f32, count: usize) -> usize {
    if !value.is_finite() {
        return 0;
    }
    value.round().clamp(0.0, (count - 1) as f32) as usize
}

pub fn eye_shape(value: f32) -> EyeShape {
    use EyeShape::*;
    [Open, Happy, Closed, Dizzy, Wide, Sparkle][round_enum(value, 6)]
}

pub fn mouth_shape(value: f32) -> MouthShape {
    use MouthShape::*;
    [Smile, O, Wobbly, OpenSmile, Yawn, Chew, Flat, Pout, Roar][round_enum(value, 9)]
}

pub fn tail_mood(value: f32) -> TailMood {
    use TailMood::*;
    [Relaxed, Proud, Swish, Puffed, Wrapped, Low, Lash][round_enum(value, 7)]
}

pub fn film_mode(value: f32) -> FilmMode {
    use FilmMode::*;
    [Calm, Think, Sad, Muted, Glassy, Flash, Beat][round_enum(value, 7)]
}

pub fn crystal_mode(value: f32) -> CrystalMode {
    use CrystalMode::*;
    [Calm, Twinkle, Flicker, Breathe, Flash, Dim][round_enum(value, 6)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creature::asset::Joint;
    use crate::creature::pose::Transform;
    use glam::{Mat4, Quat};

    fn skeleton() -> Skeleton {
        let names = [
            "root", GAZE, LID_L, MOUTH, FX, FILM, GEODE, TAIL, GLASSES, BLOOM,
        ];
        let joints = names
            .iter()
            .enumerate()
            .map(|(i, name)| Joint {
                name: name.to_string(),
                parent: (i > 0).then_some(0),
                // Data bones sit off to the side at rest; only deltas count.
                rest: Transform::new(
                    Vec3::new(0.6, 0.5 + i as f32 * 0.1, 0.0),
                    Quat::IDENTITY,
                    Vec3::ONE,
                ),
                inverse_bind: Mat4::IDENTITY,
                extras: serde_json::Value::Null,
            })
            .collect();
        Skeleton::new(joints, 1, Mat4::IDENTITY).unwrap()
    }

    fn set(pose: &mut Pose, skeleton: &Skeleton, bone: &str, delta: Vec3) {
        let i = skeleton.find(bone).unwrap();
        pose.locals[i].t = skeleton.joints[i].rest.t + delta;
    }

    #[test]
    fn rest_pose_is_a_neutral_face() {
        let skeleton = skeleton();
        let face = FaceParams::from_pose(&Pose::rest(&skeleton), &skeleton);
        assert_eq!(face, FaceParams::default());
        assert!((face.pupil_radius() - PUPIL_RADIUS).abs() < 1e-6);
    }

    #[test]
    fn deltas_from_rest_are_the_parameters() {
        let skeleton = skeleton();
        let mut pose = Pose::rest(&skeleton);
        set(&mut pose, &skeleton, GAZE, Vec3::new(0.5, -0.25, 0.0));
        set(&mut pose, &skeleton, LID_L, Vec3::new(0.4, 0.1, 2.2));
        set(&mut pose, &skeleton, MOUTH, Vec3::new(3.4, 0.5, -0.25));
        set(&mut pose, &skeleton, FX, Vec3::new(1.0, 1.25, 0.3));
        set(&mut pose, &skeleton, FILM, Vec3::new(0.8, -0.5, 6.0));
        set(&mut pose, &skeleton, GEODE, Vec3::new(1.4, 0.6, 2.2));
        set(&mut pose, &skeleton, TAIL, Vec3::new(0.7, 1.3, 2.9));
        set(&mut pose, &skeleton, GLASSES, Vec3::new(1.35, 0.4, 0.0));
        set(&mut pose, &skeleton, BLOOM, Vec3::new(1.3, 0.6, 0.0));
        let gaze = skeleton.find(GAZE).unwrap();
        pose.locals[gaze].s = Vec3::new(1.5, 1.0, 1.0);
        let lid = skeleton.find(LID_L).unwrap();
        pose.locals[lid].r = Quat::from_rotation_z(0.3);

        let face = FaceParams::from_pose(&pose, &skeleton);
        assert_eq!(face.gaze, [0.5, -0.25]);
        assert!((face.pupil_radius() - 1.5 * PUPIL_RADIUS).abs() < 1e-6);
        assert!((face.lid_left.upper - 0.4).abs() < 1e-6);
        assert_eq!(face.lid_left.shape, EyeShape::Closed);
        assert!(
            (face.lid_left.tilt - 0.3).abs() < 1e-5,
            "{}",
            face.lid_left.tilt
        );
        // No ctrl_lid_R in this rig: the right eye stays open.
        assert_eq!(face.lid_right, Lid::default());
        assert_eq!(face.mouth, MouthShape::OpenSmile);
        assert!((face.mouth_open - 0.5).abs() < 1e-6);
        assert!((face.mouth_curve + 0.25).abs() < 1e-6);
        assert_eq!(face.freckles, 1.0);
        assert!((face.freckle_chase.unwrap() - 0.25).abs() < 1e-6);
        assert!((face.inner_light - 0.3).abs() < 1e-6);
        assert_eq!(face.film_mode, FilmMode::Beat);
        assert!((face.film_bulge + 0.5).abs() < 1e-6);
        assert_eq!(face.bristle, 1.0);
        assert!((face.flicker - 0.6).abs() < 1e-6);
        assert_eq!(face.crystal_mode, CrystalMode::Flicker);
        assert!((face.tail_swish - 0.7).abs() < 1e-6);
        assert_eq!(face.tail_puff, 1.0);
        assert_eq!(face.tail_mood, TailMood::Puffed);
        assert!((face.glasses_glint - 1.35).abs() < 1e-6);
        assert!((face.glasses_clear - 0.4).abs() < 1e-6);
        assert_eq!(face.bloom_open, 1.0);
        assert!((face.bloom_pollen - 0.6).abs() < 1e-6);
    }

    #[test]
    fn enums_round_and_clamp() {
        assert_eq!(mouth_shape(0.49), MouthShape::Smile);
        assert_eq!(mouth_shape(0.51), MouthShape::O);
        assert_eq!(mouth_shape(-3.0), MouthShape::Smile);
        assert_eq!(mouth_shape(7.4), MouthShape::Pout);
        assert_eq!(mouth_shape(8.0), MouthShape::Roar);
        assert_eq!(mouth_shape(42.0), MouthShape::Roar);
        assert_eq!(tail_mood(6.2), TailMood::Lash);
        assert_eq!(tail_mood(-1.0), TailMood::Relaxed);
        assert_eq!(film_mode(f32::NAN), FilmMode::Calm);
        assert_eq!(eye_shape(5.0), EyeShape::Sparkle);
        assert_eq!(crystal_mode(4.4), CrystalMode::Flash);
        assert_eq!(crystal_mode(9.0), CrystalMode::Dim);
    }
}
