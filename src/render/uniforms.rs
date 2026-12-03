//! What the shaders read, laid out exactly as `shaders/common.metal` declares
//! it: every field a multiple of 16 bytes, so `#[repr(C)]` matches Metal.

use glam::{Mat3, Mat4, Vec2, Vec3, Vec4};

use super::color::Colors;
use super::look::{CrystalLight, Look};
use super::particles::Particle;
use super::{Quality, RenderSettings, Theme};
use crate::creature::face::{EyeShape, FilmMode, Lid, MouthShape};
use crate::creature::footprint::Footprint;
use crate::creature::frame::{CreatureFrame, MAX_RIPPLES, ParticleKind};

/// The camera looks down at the creature by this much (docs/creature.md).
pub const PITCH_DEGREES: f32 = 6.0;

/// One vertex of a creature mesh, as `Vertex` in the shaders.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GpuVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv0: [f32; 2],
    pub uv1: [f32; 2],
    pub color: [f32; 4],
    pub joints: [f32; 4],
    pub weights: [f32; 4],
}

type F4 = [f32; 4];
type M4 = [[f32; 4]; 4];

/// The frame's uniforms, shared by every pass.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Globals {
    pub model: M4,
    pub view: M4,
    pub proj: M4,
    /// Inverse transpose of `view * model`, for normals.
    pub normal_mat: M4,
    /// Target width and height in pixels, pixels per point, points per meter.
    pub viewport: F4,
    /// Time, theme (0 light, 1 dark), quality (0, 1, 2), mirror sign.
    pub misc: F4,
    /// Thickness from the dual depth pass (0 or 1), ripple count, the draw
    /// offset (points: where window-space particles are shifted to).
    pub flags: F4,
    /// The view direction (toward the camera) in creature space.
    pub view_obj: F4,
    pub key_dir: F4,
    pub key_col: F4,
    pub back_dir: F4,
    pub back_col: F4,
    pub sky: F4,
    pub ground: F4,
    pub cool_dir: F4,
    pub cool_col: F4,
    pub body: F4,
    pub freckle: F4,
    pub lining: F4,
    pub cheek: F4,
    pub feet: F4,
    pub loop_: F4,
    pub iris_l: F4,
    pub iris_r: F4,
    pub sss: F4,
    pub rim: F4,
    pub lid_line: F4,
    pub freckle_glow: F4,
    /// Gaze x, y; pupil radius (lens width units); wet (0 or 1).
    pub gaze: F4,
    /// Upper, lower, shape, tilt.
    pub lid_l: F4,
    pub lid_r: F4,
    /// Shape, open, width and curve, chew phase (0 or 1).
    pub mouth: F4,
    /// Blush, freckles, chase phase (-1 without), inner light.
    pub fx: F4,
    /// Coverage, bulge, mode, pop age (-1 without).
    pub film: F4,
    /// Pop origin (disc UV), has a flash, unused.
    pub film2: F4,
    pub flash: F4,
    /// Inner light position (creature m) and strength.
    pub inner: F4,
    pub ripple_a: [F4; MAX_RIPPLES],
    pub ripple_b: [F4; MAX_RIPPLES],
    /// Shadow centre x, ground y (window points), scale, alpha.
    pub shadow: F4,
    /// Foot spot alpha, half width and half height (points), foot spacing (points).
    pub shadow2: F4,
    /// The theme change sweeping out from the hole (docs/creature.md): how far
    /// it is (0..1, the new colours where the hole distance is under it),
    /// whether one runs (0 or 1), unused, unused.
    pub recolor: F4,
    /// The colours it leaves, in the order of `body` .. `freckle_glow`.
    pub old: [F4; 12],
    /// A mineral kind's (docs/caillou.md): the agate band and the geode's
    /// bowl, and the ones a recolor leaves.
    pub agate: F4,
    pub bowl: F4,
    pub old_agate: F4,
    pub old_bowl: F4,
    /// The crystals' light, eased: level, flicker, twinkle, flash.
    pub crystal: F4,
    /// The geode at rest (creature m), how dull the crystals are.
    pub geode: F4,
    /// Mineral (0 or 1: its lids and particles a stone's), how much the
    /// crystals breathe, unused, unused.
    pub look: F4,
    /// The dust it raises (linear), unused.
    pub dust: F4,
    /// A furry kind's (docs/tiggy.md): furry (0 or 1: its lids fur, its
    /// mouth a cat's, its particles tufts, hearts and comic bubbles), how
    /// far its pupils narrow to a slit (0..1, `pupil_scale` under 0.75),
    /// how puffed its tail is (`tail_puff`), unused.
    pub fur: F4,
    /// The colour of a prop (`look::Surface::Prop`), linear.
    pub prop: F4,
    /// A fruity kind's (docs/melow.md): fruity (0 or 1: its lids rind,
    /// its drops juice, its notes), its lenses' glint (`glasses_glint`,
    /// 0..2, past 1 a ting's sweep), how see-through they are
    /// (`glasses_clear`), unused.
    pub fruit: F4,
    /// Its lenses' glass and the sky they mirror; its speckles (w how far
    /// the rind is mixed toward them); its juice box, label and straw.
    pub lens: F4,
    pub lens_sky: F4,
    pub speckle: F4,
    pub juice: F4,
    pub juice_label: F4,
    pub straw: F4,
    /// A potted plant's (docs/sprig.md): potted (0 or 1: its lids clay,
    /// its dust pollen, crumbs, seeds and petals, its drops water, its z a
    /// letter), its pot's glaze (0..1, its variant's), its flower open
    /// (`bloom_open`), its pollen (`bloom_pollen`).
    pub plant: F4,
    /// Its flower's heart (its variant's), w the glaze a recolor leaves,
    /// and the heart it leaves.
    pub heart: F4,
    pub old_heart: F4,
    /// Its pollen, its water, its soil's crumbs (the meta's fixed colours).
    pub pollen: F4,
    pub water: F4,
    pub crumb: F4,
}

/// Per draw: which material and how.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawInfo {
    /// Material kind, eye side (0 left, 1 right), uses the masks, gets the mouth decal.
    pub material: F4,
    /// Ripples apply, the film's bulge applies, stone lids (eyes), unused.
    pub options: F4,
}

pub mod material {
    pub const BODY: f32 = 0.0;
    pub const FEET: f32 = 1.0;
    pub const STEM: f32 = 2.0;
    pub const LOOP: f32 = 3.0;
    pub const OTHER: f32 = 4.0;
    /// A furry kind's (docs/tiggy.md): its nose, whiskers, prop.
    pub const NOSE: f32 = 5.0;
    pub const WHISKER: f32 = 6.0;
    pub const PROP: f32 = 7.0;
    /// A fruity kind's (docs/melow.md): its leaf, its sunglasses' frame and
    /// lenses, its juice box (its rind, limbs and stem are BODY, FEET, STEM).
    pub const LEAF: f32 = 8.0;
    pub const FRAME: f32 = 9.0;
    pub const LENS: f32 = 10.0;
    pub const JUICE: f32 = 11.0;
    /// A potted plant's (docs/sprig.md): its soil, its bud, its petals
    /// (its pot, limbs, stem and leaves are BODY, FEET, STEM, LEAF).
    pub const SOIL: f32 = 12.0;
    pub const BUD: f32 = 13.0;
    pub const PETAL: f32 = 14.0;
}

/// One particle for the shaders.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GpuParticle {
    /// Window position (points, before the draw offset), diameter (m).
    pub position_size: F4,
    /// Kind, progress 0..1, age (s), seed fraction.
    pub kind_age: F4,
    /// Glyph (see [`glyph`]), points per meter, unused.
    pub extra: F4,
}

/// The glyphs a proud bubble can hold, as the shader numbers them; `None`
/// for one it cannot draw (the bubble is then empty, never a wrong sign).
pub fn glyph(c: char) -> Option<f32> {
    Some(match c {
        '!' => 1.0,
        '?' => 2.0,
        '\u{2665}' | '\u{2764}' | '\u{2661}' => 3.0,
        '\u{2713}' | '\u{2714}' => 4.0,
        '\u{2605}' | '\u{2606}' | '*' => 5.0,
        '+' => 6.0,
        '\u{2026}' => 7.0,
        // A fruity kind's notes, on a sparkle (docs/melow.md).
        '\u{266A}' => 8.0,
        '\u{266B}' => 9.0,
        // The floor's own dust, where a furry kind's would be tufts.
        '\u{2591}' => 10.0,
        // A potted plant's bits, on its dust (docs/sprig.md): pollen,
        // a crumb of soil, a dandelion seed, a petal.
        '\u{273F}' => 11.0,
        '\u{25AA}' => 12.0,
        '\u{2733}' => 13.0,
        '\u{2740}' => 14.0,
        _ => return None,
    })
}

/// The sprite kind of a mineral's crystal halo (not a particle: the
/// renderer adds it from the crystals' light).
pub const HALO: f32 = 9.0;

/// Whether a particle kind is hidden behind the body (drops and foam are
/// things in the room). Bubbles, sparkles and pop rings are always drawn
/// over it: they are what the creature shows, and a bubble blown from the
/// hole must not vanish behind its own crown.
pub fn depth_tested(kind: f32) -> bool {
    kind == 3.0 || kind == 7.0 || kind == HALO
}

fn v4(v: Vec3, w: f32) -> F4 {
    [v.x, v.y, v.z, w]
}

fn lid(lid: &Lid) -> F4 {
    let shape = match lid.shape {
        EyeShape::Open => 0.0,
        EyeShape::Happy => 1.0,
        EyeShape::Closed => 2.0,
        EyeShape::Dizzy => 3.0,
        EyeShape::Wide => 4.0,
        EyeShape::Sparkle => 5.0,
    };
    [
        lid.upper.clamp(0.0, 1.0),
        lid.lower.clamp(0.0, 1.0),
        shape,
        lid.tilt,
    ]
}

fn mouth_shape(shape: MouthShape) -> f32 {
    match shape {
        MouthShape::Smile => 0.0,
        MouthShape::O => 1.0,
        MouthShape::Wobbly => 2.0,
        MouthShape::OpenSmile => 3.0,
        MouthShape::Yawn => 4.0,
        MouthShape::Chew => 5.0,
        MouthShape::Flat => 6.0,
        MouthShape::Pout => 7.0,
        // Tiggy's roar (8 in its clips, docs/tiggy.md).
        MouthShape::Roar => 8.0,
    }
}

fn film_mode(mode: FilmMode) -> f32 {
    match mode {
        FilmMode::Calm => 0.0,
        FilmMode::Think => 1.0,
        FilmMode::Sad => 2.0,
        FilmMode::Muted => 3.0,
        FilmMode::Glassy => 4.0,
        FilmMode::Flash => 5.0,
        FilmMode::Beat => 6.0,
    }
}

/// How far in front of the origin the feet reach (meters): the camera pitch
/// pivots there, so the front of the soles stays on the window's bottom
/// instead of dipping under it.
pub const PITCH_PIVOT_Z: f32 = 0.09;

/// The camera: window points to view points, pitched down about the ground
/// line at `ground` (window y), `pivot_z` points in front (the toes).
pub fn view_matrix(ground: f32, pivot_z: f32) -> Mat4 {
    let pivot = Vec3::new(0.0, ground, pivot_z);
    Mat4::from_translation(pivot)
        * Mat4::from_rotation_x(PITCH_DEGREES.to_radians())
        * Mat4::from_translation(-pivot)
}

/// Orthographic over the window (`size` points), depth 0 nearest.
pub fn projection(size: Vec2) -> Mat4 {
    let depth = 2.0 * size.max_element().max(1.0);
    // x: 0..w -> -1..1, y: 0..h -> -1..1, z: +depth (near) -> 0, -depth -> 1.
    Mat4::from_cols(
        Vec4::new(2.0 / size.x, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 2.0 / size.y, 0.0, 0.0),
        Vec4::new(0.0, 0.0, -0.5 / depth, 0.0),
        Vec4::new(-1.0, -1.0, 0.5, 1.0),
    )
}

/// Everything the shaders need for `frame`, drawn `offset` points off the
/// window's corner into a `pixels` sized target: the creature's window, or
/// a toy's of `toy_window` points (its ground at the offset).
#[allow(clippy::too_many_arguments)]
pub fn globals(
    frame: &CreatureFrame,
    settings: &RenderSettings,
    colors: &Colors,
    recolor: Option<(&Colors, f32)>,
    pixels: Vec2,
    offset: Vec2,
    dual_depth: bool,
    toy_window: Option<Vec2>,
    look: (&Look, &CrystalLight),
) -> Globals {
    let (look, light) = look;
    let footprint = Footprint::jelly(f64::from(settings.size));
    // The target is the window's canvas: the window and its pad under the
    // ground (the caller's offset puts the ground the pad up).
    let canvas = footprint.canvas();
    let window = toy_window.unwrap_or(Vec2::new(canvas.x as f32, canvas.y as f32));
    let model = Mat4::from_translation(offset.extend(0.0)) * frame.model;
    let origin_y = if toy_window.is_some() {
        0.0
    } else {
        footprint.origin.y as f32
    };
    let ground = offset.y + origin_y;
    let scale_pt = Mat3::from_mat4(frame.model).x_axis.length().max(1e-3);
    let view = view_matrix(ground, PITCH_PIVOT_Z * scale_pt);
    let proj = projection(window);
    let model_view = Mat3::from_mat4(view * model);
    let normal_mat = if model_view.determinant().abs() > 1e-12 {
        Mat4::from_mat3(model_view.inverse().transpose())
    } else {
        Mat4::IDENTITY
    };
    let view_obj = (model_view.transpose() * Vec3::Z).normalize_or(Vec3::Z);
    let scale = Mat3::from_mat4(frame.model).x_axis.length().max(1e-3);
    let mirror = if Mat3::from_mat4(frame.model).determinant() < 0.0 {
        -1.0
    } else {
        1.0
    };
    let dark = settings.theme == Theme::Dark;
    let quality = match settings.quality {
        Quality::Battery => 0.0,
        Quality::Balanced => 1.0,
        Quality::Effects => 2.0,
    };
    let face = &frame.face;
    let film = &frame.film;
    // A potted plant's variant (its heart, its glaze), known by its pot.
    let plant = look.plant.variant(colors.body);
    let old_plant = recolor.map_or(plant, |(old, _)| look.plant.variant(old.body));

    // docs/creature.md, Blender axes (x, y, z) turned to glTF and view (x, z, -y).
    let key_dir = Vec3::new(-0.45, 0.70, 0.55).normalize();
    let back_dir = Vec3::new(0.55, 0.50, -0.65).normalize();
    let cool_dir = Vec3::new(-0.85, 0.25, -0.45).normalize();
    let rgb = |hex: u32| {
        crate::creature::palette::linear([(hex >> 16) as u8, (hex >> 8) as u8, hex as u8])
    };

    let chew = (settings.time * 12.0).floor().rem_euclid(2.0);
    let inner = face.inner_light.clamp(0.0, 1.0);
    // The swallowed light slides from behind the mouth down the crown and
    // fades into the porthole's lining.
    let inner_pos = Vec3::new(0.0, 0.60 - 0.16 * inner, 0.02);
    let inner_strength = if inner > 0.0 {
        (inner / 0.1).min(1.0) * ((1.0 - inner) / 0.15).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let mut ripple_a = [[0.0; 4]; MAX_RIPPLES];
    let mut ripple_b = [[0.0; 4]; MAX_RIPPLES];
    let ripples = frame.ripples.iter().take(MAX_RIPPLES);
    let ripple_count = ripples.len();
    for (i, ripple) in ripples.enumerate() {
        ripple_a[i] = v4(ripple.origin, ripple.amplitude.clamp(0.0, 0.006));
        ripple_b[i] = [ripple.age.max(0.0), 0.0, 0.0, 0.0];
    }

    // docs/creature.md: shrinks and fades with height.
    let h = frame.shadow.height.max(0.0);
    let shadow_scale = 1.0 / (1.0 + h / 0.30);
    // Over a dark desktop a dark shadow barely shows: denser there.
    let shadow_alpha = if dark { 0.55 } else { 0.30 } * (-h / 0.40).exp();
    let hole = model * Vec4::new(0.0, 0.31, 0.0, 1.0);
    let shadow_x = hole.x + mirror * frame.shadow.center.x * scale;
    let feet = frame.shadow.feet_planted && h < 0.01;

    Globals {
        model: model.to_cols_array_2d(),
        view: view.to_cols_array_2d(),
        proj: proj.to_cols_array_2d(),
        normal_mat: normal_mat.to_cols_array_2d(),
        viewport: [pixels.x, pixels.y, pixels.x / window.x, scale],
        misc: [settings.time, f32::from(u8::from(dark)), quality, mirror],
        flags: [
            f32::from(u8::from(dual_depth)),
            ripple_count as f32,
            offset.x,
            offset.y,
        ],
        view_obj: v4(view_obj, 0.0),
        key_dir: v4(key_dir, 1.0),
        key_col: v4(rgb(0xFFF1DE), 1.0),
        back_dir: v4(back_dir, if dark { 1.0 } else { 0.8 }),
        back_col: v4(rgb(0xFFE2B8), 1.0),
        sky: v4(rgb(0xCFE0FF), if dark { 0.25 } else { 0.35 }),
        ground: v4(rgb(0xF2D6C4), 0.15),
        cool_dir: v4(cool_dir, 0.0),
        cool_col: v4(rgb(0x9FB4FF), if dark { 0.20 } else { 0.0 }),
        body: v4(colors.body, 1.0),
        freckle: v4(colors.freckle, 1.0),
        lining: v4(colors.lining, 1.0),
        cheek: v4(colors.cheek, 1.0),
        feet: v4(colors.feet, 1.0),
        loop_: v4(colors.loop_, 1.0),
        iris_l: v4(colors.iris_left, 1.0),
        iris_r: v4(colors.iris_right, 1.0),
        sss: v4(colors.sss, 1.0),
        rim: v4(colors.rim, 1.0),
        lid_line: v4(colors.lid_line, 1.0),
        freckle_glow: v4(colors.freckle_glow, 1.0),
        gaze: [
            face.gaze[0].clamp(-1.0, 1.0),
            face.gaze[1].clamp(-1.0, 1.0),
            face.pupil_radius(),
            f32::from(u8::from(face.wet)),
        ],
        lid_l: lid(&face.lid_left),
        lid_r: lid(&face.lid_right),
        mouth: [
            mouth_shape(face.mouth),
            face.mouth_open.clamp(0.0, 1.0),
            face.mouth_curve.clamp(-1.0, 1.0),
            chew,
        ],
        fx: [
            face.blush.clamp(0.0, 1.0),
            face.freckles.clamp(0.0, 1.0),
            face.freckle_chase.map_or(-1.0, |p| p.rem_euclid(1.0)),
            inner,
        ],
        film: [
            film.coverage.clamp(0.0, 1.0),
            film.bulge.clamp(-1.0, 1.0),
            film_mode(film.mode),
            film.pop.map_or(-1.0, |pop| pop.age.max(0.0)),
        ],
        film2: [
            film.pop.map_or(0.5, |pop| pop.origin.x),
            film.pop.map_or(0.5, |pop| pop.origin.y),
            f32::from(u8::from(film.flash.is_some())),
            0.0,
        ],
        flash: v4(film.flash.unwrap_or(Vec3::ONE), 1.0),
        inner: v4(inner_pos, inner_strength),
        ripple_a,
        ripple_b,
        shadow: [shadow_x, ground, shadow_scale, shadow_alpha],
        shadow2: [
            match (feet, dark) {
                (false, _) => 0.0,
                (true, true) => 0.6,
                (true, false) => 0.20,
            },
            0.28 * scale,
            0.06 * scale,
            0.165 * scale,
        ],
        recolor: match recolor {
            Some((_, progress)) => [progress.clamp(0.0, 1.1), 1.0, 0.0, 0.0],
            None => [0.0; 4],
        },
        old: recolor.map_or([[0.0; 4]; 12], |(old, _)| slots(old)),
        agate: v4(colors.agate, 1.0),
        bowl: v4(colors.bowl, 1.0),
        old_agate: recolor.map_or([0.0; 4], |(old, _)| v4(old.agate, 1.0)),
        old_bowl: recolor.map_or([0.0; 4], |(old, _)| v4(old.bowl, 1.0)),
        crystal: light.to_array(),
        geode: v4(look.geode, light.dim),
        look: [f32::from(u8::from(look.mineral())), light.breathe, 0.0, 0.0],
        dust: v4(look.dust, 1.0),
        fur: [
            f32::from(u8::from(look.furry())),
            slit(face.pupil_scale),
            face.tail_puff.clamp(0.0, 1.0),
            0.0,
        ],
        prop: v4(look.prop, 1.0),
        fruit: [
            f32::from(u8::from(look.fruity())),
            face.glasses_glint.clamp(0.0, 1.999),
            face.glasses_clear.clamp(0.0, 1.0),
            0.0,
        ],
        lens: v4(look.fruit.lens, 1.0),
        lens_sky: v4(look.fruit.lens_sky, 1.0),
        speckle: v4(look.fruit.speckle, look.fruit.speckle_mix),
        juice: v4(look.fruit.juice, 1.0),
        juice_label: v4(look.fruit.juice_label, 1.0),
        straw: v4(look.fruit.straw, 1.0),
        plant: [
            f32::from(u8::from(look.potted())),
            plant.glaze,
            face.bloom_open.clamp(0.0, 1.0),
            face.bloom_pollen.clamp(0.0, 1.0),
        ],
        heart: v4(plant.heart, old_plant.glaze),
        old_heart: v4(old_plant.heart, 1.0),
        pollen: v4(look.plant.pollen, 1.0),
        water: v4(look.plant.water, 1.0),
        crumb: v4(look.plant.crumb, 1.0),
    }
}

/// How far a cat's pupil narrows to a slit at `pupil_scale`: none from
/// 0.75 (the meta's threshold) up, all of it by 0.45.
fn slit(pupil_scale: f32) -> f32 {
    let t = ((0.75 - pupil_scale) / 0.3).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The twelve colours of `colors`, in the order the globals keep them.
fn slots(colors: &Colors) -> [F4; 12] {
    [
        colors.body,
        colors.freckle,
        colors.lining,
        colors.cheek,
        colors.feet,
        colors.loop_,
        colors.iris_left,
        colors.iris_right,
        colors.sss,
        colors.rim,
        colors.lid_line,
        colors.freckle_glow,
    ]
    .map(|c| v4(c, 1.0))
}

/// The particles for the shaders, farthest first (they blend back to front):
/// `view` is the camera, `offset` the draw offset (points).
pub fn particles(alive: &[Particle], view: Mat4, offset: Vec2) -> Vec<GpuParticle> {
    let mut out: Vec<(f32, GpuParticle)> = alive
        .iter()
        .map(|p| {
            let kind = match p.kind {
                ParticleKind::PetBubble => 0.0,
                ParticleKind::ZBubble => 1.0,
                ParticleKind::Sparkle => 2.0,
                ParticleKind::Droplet => 3.0,
                ParticleKind::PopRing => 4.0,
                ParticleKind::ChatBubble => 5.0,
                ParticleKind::ProudBubble => 6.0,
                ParticleKind::Foam => 7.0,
                ParticleKind::Dust => 8.0,
            };
            let depth = (view * (p.position + offset.extend(0.0)).extend(1.0)).z;
            let glyph = p.glyph.and_then(glyph).unwrap_or(0.0);
            (
                depth,
                GpuParticle {
                    position_size: v4(p.position, p.size),
                    kind_age: [kind, p.progress(), p.age, (p.seed % 1000) as f32 / 1000.0],
                    extra: [glyph, p.scale, 0.0, 0.0],
                },
            )
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.into_iter().map(|(_, p)| p).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts_are_whole_float4s() {
        assert_eq!(std::mem::size_of::<GpuVertex>(), 88);
        assert_eq!(std::mem::size_of::<Globals>() % 16, 0);
        assert_eq!(std::mem::size_of::<DrawInfo>(), 32);
        assert_eq!(std::mem::size_of::<GpuParticle>(), 48);
        // setVertexBytes takes at most 4 KB.
        assert!(std::mem::size_of::<Globals>() < 4096);
    }

    #[test]
    fn a_cats_pupil_narrows_under_three_quarters() {
        assert_eq!(slit(1.0), 0.0);
        assert_eq!(slit(0.75), 0.0);
        assert!(slit(0.6) > 0.2 && slit(0.6) < 0.8);
        assert_eq!(slit(0.4), 1.0);
        assert_eq!(mouth_shape(MouthShape::Roar), 8.0, "its own shape");
    }

    #[test]
    fn only_known_glyphs_are_drawn() {
        assert_eq!(glyph('!'), Some(1.0));
        assert_eq!(glyph('?'), Some(2.0));
        assert_eq!(glyph('\u{2764}'), Some(3.0));
        assert_eq!(glyph('Q'), None, "not a bang");
        assert_eq!(glyph('\u{266A}'), Some(8.0), "a fruity kind's note");
        assert_eq!(glyph('\u{266B}'), Some(9.0));
        // A potted plant's bits of dust, by the glyphs its events give them.
        use crate::render::particles::{CRUMB, PETAL, POLLEN, SEED};
        assert_eq!(
            [POLLEN, CRUMB, SEED, PETAL].map(glyph),
            [Some(11.0), Some(12.0), Some(13.0), Some(14.0)]
        );
        // The floor's own dust (a tiggy's skid) keeps its own number, apart
        // from the plant's bits and the notes.
        assert_eq!(glyph('\u{2591}'), Some(10.0));
        assert!(depth_tested(3.0) && depth_tested(7.0));
        assert!(!depth_tested(6.0), "a proud bubble is never hidden");
    }

    #[test]
    fn the_projection_covers_the_window() {
        let proj = projection(Vec2::new(180.0, 225.0));
        let corner = proj * Vec4::new(180.0, 225.0, 0.0, 1.0);
        assert!((corner.x - 1.0).abs() < 1e-5 && (corner.y - 1.0).abs() < 1e-5);
        let near = proj * Vec4::new(0.0, 0.0, 100.0, 1.0);
        let far = proj * Vec4::new(0.0, 0.0, -100.0, 1.0);
        assert!(near.z < far.z && near.z > 0.0 && far.z < 1.0);
    }

    #[test]
    fn the_pitch_keeps_the_ground_line() {
        let view = view_matrix(10.0, 12.0);
        let toe = view * Vec4::new(50.0, 10.0, 12.0, 1.0);
        assert!((toe.y - 10.0).abs() < 1e-4);
        // Behind the toes, the ground rises a little: never under the window.
        let heel = view * Vec4::new(50.0, 10.0, -8.0, 1.0);
        assert!(heel.y > 10.0);
        // The top tips toward the viewer.
        let top = view * Vec4::new(0.0, 160.0, 0.0, 1.0);
        assert!(top.z > 0.0);
    }
}
