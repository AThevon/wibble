//! The toys on the GPU (docs/creature.md, "Toys"): its kind's toys' props
//! (`prop_*.glb` beside the creature, else the jelly's of that name: the
//! bubbleberry dish and its three berries, the marble and its swirl, the
//! suds pile's foam bubbles; Caillou's slate of crystal shards and its
//! pebble; Tiggy's ball of yarn and its feather; Sprig's saucer of
//! watering cans and its dandelion puff; Melow's tray of juice
//! boxes and its beach ball), read once, and how each
//! toy pose becomes draws: opaque parts, see-through shells drawn after,
//! and a contact shadow under each toy on the ground. Each part is shaded
//! by its material's name (`material::of`).

use std::path::Path;

use glam::{Mat3, Mat4, Vec3, Vec4};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_metal::{MTLBuffer, MTLDevice};

use crate::creature::frame::{DISH_SCALE, MARBLE_SCALE, Toy, ToyPose};
use crate::creature::kind::{Plaything, ToyPlay};
use crate::creature::palette::linear;
use crate::creature::scene::ToyLook;

use super::buffer_with;
use super::uniforms::GpuVertex;

type Buffer = Retained<ProtocolObject<dyn MTLBuffer>>;

/// The toy shader's materials (`toy_fragment`).
pub mod material {
    pub const GLAZE: f32 = 0.0;
    pub const RIM: f32 = 1.0;
    pub const BERRY: f32 = 2.0;
    pub const SWIRL: f32 = 3.0;
    pub const MARBLE: f32 = 4.0;
    pub const FOAM: f32 = 5.0;
    pub const FOAM_FILM: f32 = 6.0;
    pub const SLATE: f32 = 7.0;
    pub const SHARD: f32 = 8.0;
    pub const PEBBLE: f32 = 9.0;
    pub const YARN: f32 = 10.0;
    pub const FEATHER: f32 = 11.0;
    pub const QUILL: f32 = 12.0;
    pub const TRAY: f32 = 13.0;
    pub const JUICE: f32 = 14.0;
    pub const BEACH_BALL: f32 = 15.0;
    /// Sprig's (docs/sprig.md): its terracotta saucer, the puddle in it,
    /// its little watering cans, its dandelion's seeds and their fluff.
    pub const SAUCER: f32 = 16.0;
    pub const WATER: f32 = 17.0;
    pub const CAN: f32 = 18.0;
    pub const PUFF_SEED: f32 = 19.0;
    pub const PUFF: f32 = 20.0;

    /// The material a prop's part named `name` in its GLB is shaded as,
    /// and whether it is drawn see-through (after the opaque parts).
    pub fn of(name: &str) -> (f32, bool) {
        match name {
            "M_dish_rim" => (RIM, false),
            "M_marble" => (MARBLE, true),
            "M_marble_swirl" => (SWIRL, false),
            "M_slate" => (SLATE, false),
            "M_shard" => (SHARD, false),
            "M_pebble" => (PEBBLE, false),
            "M_yarn" => (YARN, false),
            "M_feather" => (FEATHER, false),
            "M_quill" => (QUILL, false),
            "M_tray" => (TRAY, false),
            "M_juice" => (JUICE, false),
            "M_beachball" => (BEACH_BALL, false),
            "M_saucer" => (SAUCER, false),
            "M_water" => (WATER, false),
            "M_can" => (CAN, false),
            "M_puff_seed" => (PUFF_SEED, false),
            "M_puff" => (PUFF, true),
            berry if berry.starts_with("M_berry_") => (BERRY, false),
            _ => (GLAZE, false),
        }
    }
}

/// The bubbleberries' colours (docs/creature.md: raspberry, lime, sky), sRGB.
pub const BERRY_COLORS: [[u8; 3]; 3] = [[0xFF, 0x5C, 0x8A], [0xB8, 0xF0, 0x4A], [0x6F, 0xC8, 0xFF]];
/// Melow's three juice boxes' flavours (orange, mango, berry), sRGB.
pub const JUICE_COLORS: [[u8; 3]; 3] = [[0xFF, 0x8A, 0x3D], [0xFF, 0xC9, 0x3D], [0xF2, 0x5C, 0x8E]];
/// Sprig's three little watering cans' enamel (sky, sunflower, sage), sRGB.
pub const CAN_COLORS: [[u8; 3]; 3] = [[0x5F, 0xA8, 0xD8], [0xF2, 0xBE, 0x3A], [0x7F, 0xB0, 0x86]];
const BERRY_NODES: [&str; 3] = ["prop_berry_raspberry", "prop_berry_lime", "prop_berry_sky"];

/// One primitive of a toy on the GPU, in its own space.
#[derive(Clone)]
pub struct ToyMesh {
    vertices: Buffer,
    indices: Buffer,
    pub count: usize,
}

impl ToyMesh {
    pub fn vertices(&self) -> &ProtocolObject<dyn MTLBuffer> {
        &self.vertices
    }

    pub fn indices(&self) -> &ProtocolObject<dyn MTLBuffer> {
        &self.indices
    }
}

/// Per draw, as `ToyDraw` in the shaders.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ToyDraw {
    /// Toy space to window points.
    pub model: [[f32; 4]; 4],
    /// Toy space normals to view space (inverse transpose of view * model).
    pub normal: [[f32; 4]; 4],
    /// Linear albedo, alpha.
    pub color: [f32; 4],
    /// Material, seed, the toy's size in meters (shading scale), unused.
    pub kind: [f32; 4],
}

/// A contact shadow, as `ToyShadow` in the shaders.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ToyShadow {
    /// Centre x, ground y (window points), half width, half depth (points).
    pub ellipse: [f32; 4],
    /// Strength 0..1, unused.
    pub alpha: [f32; 4],
}

/// One draw: which mesh, and how.
pub struct Part<'a> {
    pub mesh: &'a ToyMesh,
    pub draw: ToyDraw,
    /// Drawn see-through, after the opaque parts.
    pub clear: bool,
    /// The front face winding flips (mirrored).
    pub mirrored: bool,
}

/// A ball's meshes (the marble, or its kind's): its parts centred on its
/// centre, each with its material and whether it is see-through, and where
/// its centre is over its bottom.
#[derive(Clone, Default)]
struct Ball {
    parts: Vec<(ToyMesh, f32, bool)>,
    center: Vec3,
}

/// Every toy's meshes.
#[derive(Clone, Default)]
pub struct ToyMeshes {
    /// The toys they are for: its kind's.
    looks: Vec<(ToyPlay, ToyLook)>,
    /// The dish's parts, placed as in the GLB (its bottom at the origin).
    saucer: Vec<(ToyMesh, f32)>,
    /// Each bite (a berry) centred on its origin, where it sits on the
    /// dish, and its material.
    berries: Vec<(ToyMesh, Vec3, f32)>,
    /// Its balls, by look.
    balls: Vec<(ToyLook, Ball)>,
    /// Unit spheres, and the pile's bubbles (centre, radius).
    foam_core: Option<ToyMesh>,
    foam_shell: Option<ToyMesh>,
    foam: Vec<(Vec3, f32)>,
}

/// A primitive read from a GLB, its node's world matrix applied or not.
struct Read {
    node: String,
    material: String,
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uv: Vec<[f32; 2]>,
    /// COLOR_0, where the prop has it (a sprig's can, its puff).
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
    world: Mat4,
    parent: Option<String>,
}

/// The primitives of the GLB at `path`, each with its node's world matrix.
fn read_glb(path: &Path) -> Result<Vec<Read>, String> {
    let fail = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let bytes = std::fs::read(path).map_err(|e| fail(&e))?;
    let gltf = gltf::Gltf::from_slice(&bytes).map_err(|e| fail(&e))?;
    let blob = gltf
        .blob
        .as_deref()
        .ok_or_else(|| fail(&"no binary chunk"))?;
    let document = &gltf.document;
    let count = document.nodes().len();
    let mut parents = vec![None; count];
    for node in document.nodes() {
        for child in node.children() {
            parents[child.index()] = Some(node.index());
        }
    }
    let nodes: Vec<_> = document.nodes().collect();
    let world = |index: usize| {
        let mut m = Mat4::IDENTITY;
        let mut at = Some(index);
        let mut steps = 0;
        while let Some(i) = at {
            m = Mat4::from_cols_array_2d(&nodes[i].transform().matrix()) * m;
            at = parents[i];
            steps += 1;
            if steps > count {
                break;
            }
        }
        m
    };
    let mut out = Vec::new();
    for node in document.nodes() {
        let Some(mesh) = node.mesh() else { continue };
        for primitive in mesh.primitives() {
            let reader = primitive.reader(|_| Some(blob));
            let positions: Vec<Vec3> = reader
                .read_positions()
                .ok_or_else(|| fail(&"a primitive without positions"))?
                .map(Vec3::from)
                .collect();
            let normals = reader
                .read_normals()
                .map(|n| n.map(Vec3::from).collect())
                .unwrap_or_default();
            let uv: Vec<[f32; 2]> = reader
                .read_tex_coords(0)
                .map(|t| t.into_f32().collect())
                .unwrap_or_default();
            let colors: Vec<[f32; 4]> = reader
                .read_colors(0)
                .map(|c| c.into_rgba_f32().collect())
                .unwrap_or_default();
            let indices: Vec<u32> = match reader.read_indices() {
                Some(i) => i.into_u32().collect(),
                None => (0..positions.len() as u32).collect(),
            };
            let last = positions.len() as u32;
            if indices.iter().any(|&i| i >= last) {
                return Err(fail(&"an index past the vertices"));
            }
            out.push(Read {
                node: node.name().unwrap_or("").to_string(),
                material: primitive.material().name().unwrap_or("").to_string(),
                positions,
                normals,
                uv,
                colors,
                indices,
                world: world(node.index()),
                parent: parents[node.index()].and_then(|p| nodes[p].name().map(str::to_string)),
            });
        }
    }
    Ok(out)
}

fn upload(
    device: &ProtocolObject<dyn MTLDevice>,
    read: &Read,
    transform: Mat4,
) -> Result<ToyMesh, String> {
    let normal_m = Mat3::from_mat4(transform).inverse().transpose();
    let vertices: Vec<GpuVertex> = (0..read.positions.len())
        .map(|i| {
            let normal = read.normals.get(i).copied().unwrap_or(Vec3::Y);
            GpuVertex {
                position: transform.transform_point3(read.positions[i]).to_array(),
                normal: (normal_m * normal).normalize_or(Vec3::Y).to_array(),
                uv0: read.uv.get(i).copied().unwrap_or_default(),
                uv1: [5.0, 5.0],
                color: read.colors.get(i).copied().unwrap_or([1.0, 0.5, 0.0, 1.0]),
                joints: [0.0; 4],
                weights: [0.0; 4],
            }
        })
        .collect();
    Ok(ToyMesh {
        vertices: buffer_with(device, &vertices)?,
        indices: buffer_with(device, &read.indices)?,
        count: read.indices.len(),
    })
}

/// Where the toy `name` of the creature in `dir` is: beside it, else in the
/// jelly's folder next to it (`assets/creatures/jelly`, the bundle's
/// `creatures/jelly`, always there, with the jelly's toys).
fn toy_file(dir: &Path, name: &str) -> Option<std::path::PathBuf> {
    let own = dir.join(name);
    if own.is_file() {
        return Some(own);
    }
    let shared = dir
        .parent()?
        .join(crate::creature::kind::JELLY.folder)
        .join(name);
    shared.is_file().then_some(shared)
}

impl ToyMeshes {
    /// Reads the props of `toys` (its kind's) beside the creature (`dir`), a
    /// prop it has not got from the jelly's folder beside it; a toy whose
    /// file is missing or unreadable is left out (said once on stderr).
    pub fn load(device: &ProtocolObject<dyn MTLDevice>, dir: &Path, toys: &[Plaything]) -> Self {
        let mut meshes = Self {
            looks: toys.iter().map(|toy| (toy.play, toy.look)).collect(),
            ..Self::default()
        };
        let read = |name: &str| {
            let Some(path) = toy_file(dir, name) else {
                return Vec::new();
            };
            read_glb(&path).unwrap_or_else(|error| {
                crate::log::warning!("toys: {error}");
                Vec::new()
            })
        };
        for toy in toys {
            let reads = read(toy.look.prop());
            let done = match toy.play {
                ToyPlay::Dish => meshes.upload_dish(device, &reads),
                ToyPlay::Marble => meshes.upload_ball(device, toy.look, &reads),
                ToyPlay::Hiccup => meshes.upload_foam(device, &reads),
            };
            if let Err(error) = done {
                crate::log::warning!("toys: {error}");
                return Self::default();
            }
        }
        meshes
    }

    /// The dish (`prop_dish_saucer`) and its three bites: the jelly's
    /// berries (`prop_berry_raspberry`, `_lime`, `_sky`) or a kind's
    /// (`prop_bite_0` to `_2`), each centred on its node.
    fn upload_dish(
        &mut self,
        device: &ProtocolObject<dyn MTLDevice>,
        dish: &[Read],
    ) -> Result<(), String> {
        for read in dish.iter().filter(|r| r.node == "prop_dish_saucer") {
            let (kind, _) = material::of(&read.material);
            self.saucer.push((upload(device, read, read.world)?, kind));
        }
        let bite = |i: usize| {
            dish.iter()
                .find(|r| r.node == BERRY_NODES[i] || r.node == format!("prop_bite_{i}"))
        };
        for i in 0..BERRY_NODES.len() {
            let Some(read) = bite(i) else {
                self.berries.clear();
                break;
            };
            let spot = read.world.transform_point3(Vec3::ZERO);
            let (kind, _) = material::of(&read.material);
            self.berries
                .push((upload(device, read, Mat4::IDENTITY)?, spot, kind));
        }
        Ok(())
    }

    /// A ball: its top node (`prop_marble`, a kind's `prop_pebble`...)
    /// centred on its centre, and the parts parented to it (the marble's
    /// swirl, the yarn's loose end, the feather's quill) kept where they
    /// are on it.
    fn upload_ball(
        &mut self,
        device: &ProtocolObject<dyn MTLDevice>,
        look: ToyLook,
        ball: &[Read],
    ) -> Result<(), String> {
        let Some(root) = ball.iter().find(|r| r.parent.is_none()) else {
            return Ok(());
        };
        let mut parts = Vec::new();
        // The see-through ones last within the ball (the marble's swirl
        // before its glass), as before.
        let children = ball
            .iter()
            .filter(|r| r.parent.as_deref() == Some(root.node.as_str()));
        for child in children {
            // Its node sits on the ball: kept there.
            let local = root.world.inverse() * child.world;
            let (kind, clear) = material::of(&child.material);
            parts.push((upload(device, child, local)?, kind, clear));
        }
        let (kind, clear) = material::of(&root.material);
        parts.push((upload(device, root, Mat4::IDENTITY)?, kind, clear));
        let center = root.world.transform_point3(Vec3::ZERO);
        self.balls.push((look, Ball { parts, center }));
        Ok(())
    }

    /// The suds pile: a unit sphere and its film, and its bubbles (each core
    /// node, not its film child: centre and radius).
    fn upload_foam(
        &mut self,
        device: &ProtocolObject<dyn MTLDevice>,
        foam: &[Read],
    ) -> Result<(), String> {
        let core = foam.iter().find(|r| r.material == "M_foam");
        let shell = foam.iter().find(|r| r.material == "M_foam_film");
        if let (Some(core), Some(shell)) = (core, shell) {
            self.foam_core = Some(upload(device, core, Mat4::IDENTITY)?);
            self.foam_shell = Some(upload(device, shell, Mat4::IDENTITY)?);
            let mut bubbles: Vec<(String, Vec3, f32)> = foam
                .iter()
                .filter(|r| r.material == "M_foam" && !r.node.ends_with("_film"))
                .map(|r| {
                    let (scale, _, at) = r.world.to_scale_rotation_translation();
                    (r.node.clone(), at, scale.x)
                })
                .collect();
            bubbles.sort_by(|a, b| a.0.cmp(&b.0));
            self.foam = bubbles.into_iter().map(|(_, at, r)| (at, r)).collect();
        }
        Ok(())
    }

    fn ball(&self, look: ToyLook) -> Option<&Ball> {
        self.balls
            .iter()
            .find(|(of, _)| *of == look)
            .map(|(_, ball)| ball)
    }

    pub fn is_empty(&self) -> bool {
        self.saucer.is_empty() && self.balls.is_empty() && self.foam.is_empty()
    }

    /// Whether every toy its kind's Play menu offers has its meshes: the
    /// dish and its bites, each ball, the suds pile.
    pub fn is_whole(&self) -> bool {
        !self.looks.is_empty()
            && self.looks.iter().all(|&(play, look)| match play {
                ToyPlay::Dish => !self.saucer.is_empty() && self.berries.len() == BERRY_NODES.len(),
                ToyPlay::Marble => self.ball(look).is_some_and(|ball| !ball.parts.is_empty()),
                ToyPlay::Hiccup => {
                    self.foam_core.is_some() && self.foam_shell.is_some() && !self.foam.is_empty()
                }
            })
    }

    /// The pile's bubbles still there with `left` of them: the highest go
    /// first, as the sponge would take them.
    pub fn foam_left(&self, left: u8) -> Vec<(Vec3, f32)> {
        let mut bubbles = self.foam.clone();
        bubbles.sort_by(|a, b| (a.0.y + a.1).total_cmp(&(b.0.y + b.1)));
        bubbles.truncate(usize::from(left));
        bubbles
    }

    /// The bubbles that went between a pile of `was` bubbles and one of
    /// `now` (centre and radius, the pile's space).
    pub fn foam_popped(&self, was: u8, now: u8) -> Vec<(Vec3, f32)> {
        let all = self.foam_left(was);
        all.into_iter().skip(usize::from(now)).collect()
    }

    /// The draws for `toys` placed by `model` (their space to window
    /// points), seen through `view`, with the `loop_color` the marble's
    /// swirl wears (linear).
    pub fn parts<'a>(&'a self, toys: &[ToyPose], model: Mat4, view: Mat4) -> Vec<Part<'a>> {
        let mut parts = Vec::new();
        for (index, pose) in toys.iter().enumerate() {
            if !pose.position.is_finite() || !pose.scale.is_finite() {
                continue;
            }
            let seed = index as f32 * 0.37;
            let grow = grown(pose.toy);
            let scale = pose.scale * grow;
            // The pose, about the toy's pivot (a ball turns round its centre).
            let placed = |pivot: Vec3| {
                model
                    * Mat4::from_translation(pose.position + pivot * scale)
                    * Mat4::from_quat(pose.rotation)
                    * Mat4::from_scale(scale)
                    * Mat4::from_translation(-pivot)
            };
            let mut push = |mesh: &'a ToyMesh, m: Mat4, kind: f32, color: Vec4, clear: bool| {
                let mv = Mat3::from_mat4(view * m);
                let normal = if mv.determinant().abs() > 1e-12 {
                    Mat4::from_mat3(mv.inverse().transpose())
                } else {
                    Mat4::IDENTITY
                };
                let size = Mat3::from_mat4(m).x_axis.length();
                parts.push(Part {
                    mesh,
                    draw: ToyDraw {
                        model: m.to_cols_array_2d(),
                        normal: normal.to_cols_array_2d(),
                        color: color.to_array(),
                        kind: [kind, seed, size, 0.0],
                    },
                    clear,
                    mirrored: Mat3::from_mat4(m).determinant() < 0.0,
                });
            };
            match pose.toy {
                Toy::Dish { berries } => {
                    let m = placed(Vec3::ZERO);
                    for (mesh, kind) in &self.saucer {
                        push(mesh, m, *kind, Vec4::ONE, false);
                    }
                    for (i, (mesh, spot, kind)) in self.berries.iter().enumerate() {
                        if berries[i] {
                            let at = m
                                * Mat4::from_translation(*spot)
                                * Mat4::from_scale(Vec3::splat(bite_grown(*kind, false)));
                            push(mesh, at, *kind, bite_color(*kind, i), false);
                        }
                    }
                }
                Toy::Berry(i) => {
                    let i = usize::from(i).min(2);
                    if let Some((mesh, _, kind)) = self.berries.get(i) {
                        let r = BERRY_RADIUS;
                        let at = placed(Vec3::Y * r)
                            * Mat4::from_translation(Vec3::Y * r)
                            * Mat4::from_scale(Vec3::splat(bite_grown(*kind, true)));
                        push(mesh, at, *kind, bite_color(*kind, i), false);
                    }
                }
                Toy::Marble { look } => {
                    let Some(ball) = self.ball(look) else {
                        continue;
                    };
                    let center = ball.center;
                    let at = placed(center) * Mat4::from_translation(center);
                    for (mesh, kind, clear) in &ball.parts {
                        push(mesh, at, *kind, Vec4::ONE, *clear);
                    }
                }
                Toy::Foam { left } => {
                    let (Some(core), Some(shell)) = (&self.foam_core, &self.foam_shell) else {
                        continue;
                    };
                    let m = placed(Vec3::ZERO);
                    for (at, r) in self.foam_left(left) {
                        let bubble =
                            m * Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(r));
                        push(core, bubble, material::FOAM, Vec4::ONE, false);
                        let film = bubble * Mat4::from_scale(Vec3::splat(1.06));
                        push(shell, film, material::FOAM_FILM, Vec4::ONE, true);
                    }
                }
            }
        }
        // The see-through ones farthest first.
        parts.sort_by(|a, b| {
            let depth = |p: &Part| (view * Mat4::from_cols_array_2d(&p.draw.model)).w_axis.z;
            a.clear.cmp(&b.clear).then(depth(a).total_cmp(&depth(b)))
        });
        parts
    }

    /// The contact shadows of `toys` on the ground at window y `ground`.
    pub fn shadows(&self, toys: &[ToyPose], model: Mat4, ground: f32) -> Vec<ToyShadow> {
        let scale = Mat3::from_mat4(model).y_axis.length();
        toys.iter()
            .filter(|t| t.shadow > 0.001 && t.position.is_finite())
            .map(|t| {
                let (half, depth) = match t.toy {
                    Toy::Dish { .. } => (0.125, 0.04),
                    Toy::Berry(_) => (0.026, 0.012),
                    Toy::Marble {
                        look: ToyLook::Feather,
                    } => (0.075, 0.02),
                    Toy::Marble { .. } => (0.05, 0.016),
                    Toy::Foam { .. } => (0.11, 0.03),
                };
                let at = model.transform_point3(Vec3::new(t.position.x, 0.0, t.position.z));
                let s = t.scale.x.max(t.scale.z) * grown(t.toy);
                ToyShadow {
                    ellipse: [at.x, ground, half * s * scale, depth * s * scale],
                    alpha: [t.shadow.clamp(0.0, 1.0), 0.0, 0.0, 0.0],
                }
            })
            .collect()
    }
}

/// How much bigger than documented a toy is drawn (a sprig's dandelion
/// puff over twice a marble, so its fluff reads at desktop size; its
/// bottom stays where it lies).
fn grown(toy: Toy) -> f32 {
    match toy {
        Toy::Dish { .. } | Toy::Berry(_) => DISH_SCALE,
        Toy::Marble {
            look: ToyLook::Dandelion,
        } => MARBLE_SCALE * 2.2,
        Toy::Marble { .. } => MARBLE_SCALE,
        Toy::Foam { .. } => 1.0,
    }
}

/// How much bigger than its prop a bite is drawn: a sprig's watering can
/// (docs/sprig.md, a few centimetres in its prop) a little on its saucer,
/// more once in its mitten, so it reads at desktop size; any other bite
/// as it is.
fn bite_grown(kind: f32, held: bool) -> f32 {
    match (kind == material::CAN, held) {
        (true, true) => 2.1,
        (true, false) => 1.25,
        (false, _) => 1.0,
    }
}

/// A berry's radius (docs/creature.md), meters.
const BERRY_RADIUS: f32 = 0.0225;

fn berry_color(i: usize) -> Vec4 {
    linear(BERRY_COLORS[i.min(2)]).extend(1.0)
}

/// A bite's colour: a berry its own, a juice box its flavour, anything
/// else (Caillou's shards) the palette's, in the shader.
fn bite_color(kind: f32, i: usize) -> Vec4 {
    if kind == material::BERRY {
        berry_color(i)
    } else if kind == material::JUICE {
        linear(JUICE_COLORS[i.min(2)]).extend(1.0)
    } else if kind == material::CAN {
        linear(CAN_COLORS[i.min(2)]).extend(1.0)
    } else {
        Vec4::ONE
    }
}
