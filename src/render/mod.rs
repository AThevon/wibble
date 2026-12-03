//! The Metal renderer: draws a [`CreatureFrame`] into a texture, with the
//! shading of docs/creature.md: the gummy jelly body lit through (sss tint,
//! dual depth thickness), soft wrap ramps, crisp shaped highlights, peach
//! fuzz sheen and a theme-dependent rim; shader-drawn eyes and mouth; the
//! glowing freckles of the mask texture; the antenna loop; the soap film
//! with thin-film interference; the contact shadow and the particles.
//! A mineral kind (its meta's material slots, `look`) gets a matte stone,
//! clay limbs and faceted crystals with an eased inner light and a halo
//! instead, under the same light rig (`shaders/stone.metal`); a furry kind
//! a plush fur, a glossy nose and hairline whiskers (`shaders/fur.metal`);
//! a fruity kind a waxy rind, vine limbs, a leaf lit through, a glossy
//! frame and mirror lenses (`shaders/melow.metal`); a potted plant a clay
//! pot glazed as its variant says, crumbly soil, clay limbs, leaves lit
//! through and soft petals (`shaders/sprig.metal`).
//!
//! Shaders (`shaders/*.metal`) are compiled at runtime with
//! `newLibraryWithSource`, so building needs no Xcode.
//!
//! How a frame is drawn:
//! 1. (Balanced, Effects) the dual depth pass: the body's nearest front and
//!    back faces into an RG16Float target, for the thickness;
//! 2. the main pass into a linear RGBA16Float target with MSAA (2x on
//!    Battery, 4x otherwise) and a depth buffer: shadow, opaque meshes
//!    (skinned on the GPU from `frame.skin`), film, particles back to
//!    front. Every surface is tonemapped (Khronos PBR Neutral) as it is
//!    shaded and blended premultiplied; MSAA resolves in linear;
//! 3. the encode pass into the target (`PIXEL_FORMAT`, BGRA8Unorm): sRGB
//!    of the straight colour, times alpha, so empty pixels stay (0, 0, 0, 0).
//!
//! The target covers the creature's window, `Footprint::jelly(settings.size)`'s
//! `window` in points; its size in pixels sets the backing scale.

mod color;
mod look;
mod particles;
pub mod reel;
mod toys;
mod uniforms;

use std::path::Path;
use std::ptr::NonNull;
use std::time::Instant;

use glam::{Mat4, Vec2, Vec3};
use objc2::Message;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_foundation::NSString;
use objc2_metal::{
    MTLBlendFactor, MTLBlendOperation, MTLBlitCommandEncoder, MTLBuffer, MTLClearColor,
    MTLCommandBuffer, MTLCommandEncoder, MTLCommandQueue, MTLCompareFunction,
    MTLCreateSystemDefaultDevice, MTLCullMode, MTLDepthStencilDescriptor, MTLDepthStencilState,
    MTLDevice, MTLGPUFamily, MTLIndexType, MTLLibrary, MTLLoadAction, MTLOrigin, MTLPixelFormat,
    MTLPrimitiveType, MTLRegion, MTLRenderCommandEncoder, MTLRenderPassDescriptor,
    MTLRenderPipelineDescriptor, MTLRenderPipelineState, MTLResourceOptions, MTLSamplerAddressMode,
    MTLSamplerDescriptor, MTLSamplerMinMagFilter, MTLSamplerMipFilter, MTLSamplerState, MTLSize,
    MTLStorageMode, MTLStoreAction, MTLTexture, MTLTextureDescriptor, MTLTextureType,
    MTLTextureUsage, MTLWinding,
};

use crate::creature::asset::{CreatureAsset, MaterialKind, Primitive, Side};
use crate::creature::frame::CreatureFrame;
use crate::creature::palette::Palette;

pub use color::Colors;
use look::{CrystalLight, Look, Surface};
use particles::{Particles, Placement};
pub use toys::BERRY_COLORS;
use toys::{Part, ToyMeshes, ToyShadow};
use uniforms::{DrawInfo, Globals, GpuVertex, material};
pub use uniforms::{PITCH_PIVOT_Z, view_matrix};

/// The shader sources, compiled together.
const SHADERS: &str = concat!(
    include_str!("shaders/common.metal"),
    include_str!("shaders/creature.metal"),
    include_str!("shaders/stone.metal"),
    include_str!("shaders/fur.metal"),
    include_str!("shaders/melow.metal"),
    include_str!("shaders/sprig.metal"),
    include_str!("shaders/film.metal"),
    include_str!("shaders/fx.metal"),
    include_str!("shaders/toy.metal"),
);

/// The linear image the creature is lit into, before the sRGB encode.
const LINEAR_FORMAT: MTLPixelFormat = MTLPixelFormat::RGBA16Float;
const THICKNESS_FORMAT: MTLPixelFormat = MTLPixelFormat::RG16Float;
const DEPTH_FORMAT: MTLPixelFormat = MTLPixelFormat::Depth32Float;
/// Battery draws at most this many particles.
const BATTERY_PARTICLES: usize = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Light,
    Dark,
}

/// How much the renderer may spend (docs/creature.md: the thickness pass, MSAA, particles).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Quality {
    Battery,
    #[default]
    Balanced,
    Effects,
}

impl Quality {
    /// MSAA samples asked for (the device may give fewer).
    pub fn samples(self) -> usize {
        match self {
            Quality::Battery => 2,
            Quality::Balanced | Quality::Effects => 4,
        }
    }

    /// Whether the dual depth pass measures the thickness.
    pub fn dual_depth(self) -> bool {
        self != Quality::Battery
    }

    /// How often a creature that does not move is redrawn, for the shaders'
    /// own ambient motion (the film's swirl, the freckle chase). Slow
    /// drifts: 30 a second is smooth for them, and the pacer
    /// (`ui::creature_view::Pacer`) turns each rate into a whole number of
    /// the app's ticks.
    pub fn idle_fps(self) -> f32 {
        match self {
            Quality::Battery => 6.0,
            Quality::Balanced => 15.0,
            Quality::Effects => 30.0,
        }
    }

    /// From a name (`battery`, `balanced`, `effects`), as `WIBBLE_QUALITY` gives it.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "battery" => Some(Quality::Battery),
            "balanced" => Some(Quality::Balanced),
            "effects" => Some(Quality::Effects),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderSettings {
    pub theme: Theme,
    pub quality: Quality,
    /// The user's size factor (1: 1 m = 150 pt).
    pub size: f32,
    /// Seconds, for the shaders' own motion (film swirl, chew, sparkle).
    pub time: f32,
    /// The colours it wears (docs/creature.md), from the appearance's theme.
    pub palette: Palette,
    /// A theme change on its way (docs/creature.md), `None` most of the time.
    pub recolor: Option<Recolor>,
}

/// The new theme sweeping out from the hole over the old one: `progress` 0
/// shows all of `from`, 1 (and a little more, for the light band) all of
/// the palette worn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recolor {
    pub from: Palette,
    pub progress: f32,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            theme: Theme::Light,
            quality: Quality::Balanced,
            size: 1.0,
            time: 0.0,
            palette: Palette::default(),
            recolor: None,
        }
    }
}

type Texture = Retained<ProtocolObject<dyn MTLTexture>>;
type Buffer = Retained<ProtocolObject<dyn MTLBuffer>>;
type Pipeline = Retained<ProtocolObject<dyn MTLRenderPipelineState>>;
type DepthState = Retained<ProtocolObject<dyn MTLDepthStencilState>>;
type Sampler = Retained<ProtocolObject<dyn MTLSamplerState>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shader {
    Jelly,
    /// A mineral kind's stone shell and clay limbs (`look::Surface`).
    Stone,
    Crystal,
    /// A furry kind's fur, nose and prop.
    Fur,
    /// Its whiskers, blended over what is behind them.
    Whisker,
    Eye,
    /// A furry kind's eyes: fur lids, a cat's pupils.
    FurEye,
    /// A fruity kind's rind, limbs, stem, leaf, frame and juice box.
    Rind,
    /// Its eyes: rind lids.
    RindEye,
    /// Its lenses, over its eyes (they show through as it asks).
    Lens,
    /// A potted plant's pot, soil, limbs, stem, leaves, bud and petals.
    Plant,
    /// Its eyes: clay lids.
    PlantEye,
    Film,
}

/// One primitive on the GPU.
#[derive(Clone)]
struct Mesh {
    vertices: Buffer,
    indices: Buffer,
    count: usize,
    shader: Shader,
    info: DrawInfo,
    /// Drawn into the dual depth pass.
    thickness: bool,
}

/// The pipelines of the main pass, for one sample count.
#[derive(Clone)]
struct MainPipelines {
    samples: usize,
    jelly: Pipeline,
    stone: Pipeline,
    crystal: Pipeline,
    fur: Pipeline,
    whisker: Pipeline,
    eye: Pipeline,
    fur_eye: Pipeline,
    rind: Pipeline,
    rind_eye: Pipeline,
    lens: Pipeline,
    plant: Pipeline,
    plant_eye: Pipeline,
    film: Pipeline,
    shadow: Pipeline,
    particle: Pipeline,
    toy: Pipeline,
    toy_clear: Pipeline,
    toy_shadow: Pipeline,
}

/// The offscreen targets, for one size and sample count.
struct Targets {
    width: usize,
    height: usize,
    samples: usize,
    color: Option<Texture>,
    depth: Texture,
    resolved: Texture,
    thickness: Texture,
}

/// Draws one creature.
pub struct Renderer {
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    library: Retained<ProtocolObject<dyn MTLLibrary>>,
    /// One set per sample count the qualities use, all compiled up front:
    /// a quality change (Low Power Mode) never compiles on the main thread.
    main: Vec<MainPipelines>,
    thickness: Pipeline,
    composite: Pipeline,
    depth_write: DepthState,
    depth_test: DepthState,
    depth_off: DepthState,
    smooth: Sampler,
    nearest: Sampler,
    mask: Texture,
    meshes: Vec<Mesh>,
    /// The toys (docs/creature.md), empty without their files.
    toys: ToyMeshes,
    skin_joints: usize,
    targets: Option<Targets>,
    particles: Particles,
    last_time: Option<f32>,
    colors: (Palette, Colors),
    /// The colours of the theme a recolor leaves.
    old_colors: Option<(Palette, Colors)>,
    offset: Vec2,
    /// The suds pile's bubbles last frame, to pop the ones that go.
    foam_seen: Option<u8>,
    /// How its materials are shaded (`look`), from its asset.
    look: Look,
    /// The crystals' light, eased frame to frame (`None` before the first).
    light: Option<CrystalLight>,
}

impl Renderer {
    /// The pixel format targets are expected in (the window's `CAMetalLayer`).
    /// The renderer encodes sRGB itself in its last pass.
    pub const PIXEL_FORMAT: MTLPixelFormat = MTLPixelFormat::BGRA8Unorm;

    /// Compiles the shaders and uploads `asset` to `device`: its meshes, and
    /// its mask texture when its sidecar (`jelly_masks.png` beside
    /// `jelly.glb`) is there, and the props in its folder.
    pub fn new(
        device: &ProtocolObject<dyn MTLDevice>,
        asset: &CreatureAsset,
    ) -> Result<Self, String> {
        let library = device
            .newLibraryWithSource_options_error(&NSString::from_str(SHADERS), None)
            .map_err(|e| format!("shaders: {}", e.localizedDescription()))?;
        let thickness = make_pipeline(
            device,
            &library,
            ("creature_vertex", "thickness_fragment"),
            THICKNESS_FORMAT,
            1,
            Blend::Min,
            false,
        )?;
        let composite = make_pipeline(
            device,
            &library,
            ("composite_vertex", "composite_fragment"),
            Self::PIXEL_FORMAT,
            1,
            Blend::Replace,
            false,
        )?;
        let depth_state = |compare: MTLCompareFunction, write: bool| {
            let descriptor = MTLDepthStencilDescriptor::new();
            descriptor.setDepthCompareFunction(compare);
            descriptor.setDepthWriteEnabled(write);
            device
                .newDepthStencilStateWithDescriptor(&descriptor)
                .ok_or("could not make a depth state")
        };
        let sampler = |filter: MTLSamplerMinMagFilter, mip: MTLSamplerMipFilter| {
            let descriptor = MTLSamplerDescriptor::new();
            descriptor.setMinFilter(filter);
            descriptor.setMagFilter(filter);
            descriptor.setMipFilter(mip);
            descriptor.setSAddressMode(MTLSamplerAddressMode::Repeat);
            descriptor.setTAddressMode(MTLSamplerAddressMode::Repeat);
            device
                .newSamplerStateWithDescriptor(&descriptor)
                .ok_or("could not make a sampler")
        };
        // A mask it cannot read leaves the creature plain, not undrawn.
        let mask = match asset.masks_path() {
            Some(path) if path.is_file() => load_mask(device, &path).or_else(|error| {
                crate::log::warning!("masks: {error}; drawing without them");
                blank_texture(device)
            })?,
            _ => blank_texture(device)?,
        };
        let look = Look::of(asset);
        let meshes = asset
            .primitives
            .iter()
            .filter_map(|primitive| upload(device, primitive, &look).transpose())
            .collect::<Result<Vec<_>, _>>()?;
        // Its kind's toys (its GLB is named after its kind), else the jelly's.
        let toys = asset
            .path
            .as_ref()
            .and_then(|path| {
                let kind = path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .and_then(crate::creature::kind::of)
                    .unwrap_or(&crate::creature::kind::JELLY);
                let dir = path.parent()?;
                Some(ToyMeshes::load(device, dir, kind.toys))
            })
            .unwrap_or_default();
        let palette = Palette::default();
        let mut renderer = Self {
            device: device.retain(),
            library,
            main: Vec::new(),
            thickness,
            composite,
            depth_write: depth_state(MTLCompareFunction::LessEqual, true)?,
            depth_test: depth_state(MTLCompareFunction::LessEqual, false)?,
            depth_off: depth_state(MTLCompareFunction::Always, false)?,
            smooth: sampler(MTLSamplerMinMagFilter::Linear, MTLSamplerMipFilter::Linear)?,
            nearest: sampler(
                MTLSamplerMinMagFilter::Nearest,
                MTLSamplerMipFilter::NotMipmapped,
            )?,
            mask,
            meshes,
            toys,
            skin_joints: asset.skeleton.skin_joints.max(1),
            targets: None,
            particles: Particles::new(look.hearts(), look.furry()).with_letters(look.fruity()),
            last_time: None,
            colors: (palette, Colors::new(&palette)),
            old_colors: None,
            offset: Vec2::ZERO,
            foam_seen: None,
            look,
            light: None,
        };
        for quality in [Quality::Battery, Quality::Balanced, Quality::Effects] {
            let samples = renderer.supported_samples(quality.samples());
            renderer.ensure_pipelines(samples)?;
        }
        Ok(renderer)
    }

    pub fn device(&self) -> &ProtocolObject<dyn MTLDevice> {
        &self.device
    }

    /// Another renderer for the same creature on the same device, sharing
    /// the compiled shaders, pipelines and uploaded meshes (no compile), with
    /// its own targets and particles: one per window that shows it.
    pub fn share(&self) -> Renderer {
        Renderer {
            device: self.device.clone(),
            library: self.library.clone(),
            main: self.main.clone(),
            thickness: self.thickness.clone(),
            composite: self.composite.clone(),
            depth_write: self.depth_write.clone(),
            depth_test: self.depth_test.clone(),
            depth_off: self.depth_off.clone(),
            smooth: self.smooth.clone(),
            nearest: self.nearest.clone(),
            mask: self.mask.clone(),
            meshes: self.meshes.clone(),
            toys: self.toys.clone(),
            skin_joints: self.skin_joints,
            targets: None,
            particles: Particles::new(self.look.hearts(), self.look.furry())
                .with_letters(self.look.fruity()),
            last_time: None,
            colors: self.colors,
            old_colors: None,
            offset: Vec2::ZERO,
            foam_seen: None,
            look: self.look.clone(),
            light: None,
        }
    }

    /// Draws the creature `offset` points (screen directions, y up) off the
    /// window's corner, as the window does when it is kept whole on a screen.
    pub fn set_offset(&mut self, offset: Vec2) {
        self.offset = offset;
    }

    /// Whether particles are still alive (the live view keeps drawing then).
    pub fn has_particles(&self) -> bool {
        !self.particles.alive().is_empty()
    }

    /// Whether the toys' files were found and read.
    pub fn has_toys(&self) -> bool {
        !self.toys.is_empty()
    }

    /// Whether every toy of the Play menu has its meshes.
    pub fn has_every_toy(&self) -> bool {
        self.toys.is_whole()
    }

    /// Encodes `frame` into `command_buffer`, drawn over `target` (every
    /// pixel written: transparent where nothing is).
    pub fn draw(
        &mut self,
        command_buffer: &ProtocolObject<dyn MTLCommandBuffer>,
        target: &ProtocolObject<dyn MTLTexture>,
        frame: &CreatureFrame,
        settings: &RenderSettings,
    ) -> Result<(), String> {
        self.encode(command_buffer, target, frame, settings, None)
    }

    /// Encodes only `frame`'s toys and particles (a toy's own window, not
    /// the creature's): `window` is its size in points, the ground at its
    /// bottom plus the offset (see [`Renderer::set_offset`]). `frame.model`
    /// places the toys (toy meters to window points, before the offset).
    pub fn draw_toys(
        &mut self,
        command_buffer: &ProtocolObject<dyn MTLCommandBuffer>,
        target: &ProtocolObject<dyn MTLTexture>,
        frame: &CreatureFrame,
        settings: &RenderSettings,
        window: Vec2,
    ) -> Result<(), String> {
        self.encode(command_buffer, target, frame, settings, Some(window))
    }

    fn encode(
        &mut self,
        command_buffer: &ProtocolObject<dyn MTLCommandBuffer>,
        target: &ProtocolObject<dyn MTLTexture>,
        frame: &CreatureFrame,
        settings: &RenderSettings,
        toy_window: Option<Vec2>,
    ) -> Result<(), String> {
        let creature = toy_window.is_none();
        let (width, height) = (target.width(), target.height());
        if width == 0 || height == 0 {
            return Err(format!("cannot draw into {width} x {height} pixels"));
        }
        let samples = self.supported_samples(settings.quality.samples());
        self.ensure_pipelines(samples)?;
        self.ensure_targets(width, height, samples)?;
        if self.colors.0 != settings.palette {
            self.colors = (settings.palette, Colors::new(&settings.palette));
        }
        if let Some(recolor) = settings.recolor
            && self.old_colors.is_none_or(|(old, _)| old != recolor.from)
        {
            self.old_colors = Some((recolor.from, Colors::new(&recolor.from)));
        }
        let pops = self.foam_pops(frame);
        let recolor = settings.recolor.zip(self.old_colors.as_ref());

        // The particles live on the renderer's own clock.
        let dt = match self.last_time {
            Some(last) if settings.time >= last && settings.time - last < 0.5 => {
                settings.time - last
            }
            Some(_) => 1.0 / 30.0,
            None => 0.0,
        };
        self.last_time = Some(settings.time);
        let footprint = crate::creature::footprint::Footprint::jelly(f64::from(settings.size));
        let spawns: Vec<_> = frame.particles.iter().chain(&pops).copied().collect();
        self.particles.update(
            dt,
            &spawns,
            &Placement {
                model: frame.model,
                ground: if creature {
                    footprint.origin.y as f32
                } else {
                    0.0
                },
            },
        );

        let wanted = CrystalLight::target(&frame.face);
        let light = match self.light {
            Some(light) => light.ease(wanted, dt),
            None => wanted,
        };
        self.light = Some(light);

        // A kind with nothing to see through (a stone) skips the pass.
        let dual_depth =
            settings.quality.dual_depth() && creature && self.meshes.iter().any(|m| m.thickness);
        let pixels = Vec2::new(width as f32, height as f32);
        let globals = uniforms::globals(
            frame,
            settings,
            &self.colors.1,
            recolor.map(|(r, (_, old))| (old, r.progress)),
            pixels,
            self.offset,
            dual_depth,
            toy_window,
            (&self.look, &light),
        );
        let mirrored = Mat4::from_cols_array_2d(&globals.model).determinant() < 0.0;
        let winding = if mirrored {
            MTLWinding::Clockwise
        } else {
            MTLWinding::CounterClockwise
        };
        let skin = self.skin(frame);
        let skin_buffer = if std::mem::size_of_val(skin.as_slice()) > 4096 {
            Some(buffer_with(&self.device, &skin)?)
        } else {
            None
        };
        let view = Mat4::from_cols_array_2d(&globals.view);
        let placed = Mat4::from_translation(self.offset.extend(0.0)) * frame.model;
        let toy_parts = self.toys.parts(&frame.toys, placed, view);
        let toy_shadows = self.toys.shadows(&frame.toys, placed, globals.shadow[1]);
        let mut sprites = uniforms::particles(self.particles.alive(), view, self.offset);
        if settings.quality == Quality::Battery && sprites.len() > BATTERY_PARTICLES {
            sprites.drain(..sprites.len() - BATTERY_PARTICLES);
        }
        // Drops and foam behind the body hide; then what it shows, over all.
        let (mut tested, free): (Vec<_>, Vec<_>) = sprites
            .into_iter()
            .partition(|p| uniforms::depth_tested(p.kind_age[0]));
        if creature && let Some(halo) = self.halo(frame, &light) {
            // Behind everything: the body and the crystals hide its middle.
            tested.insert(0, halo);
        }

        let main = self.main.iter().find(|m| m.samples == samples);
        let (Some(targets), Some(main)) = (&self.targets, main) else {
            return Err("the renderer has no targets".into());
        };

        // 1. Dual depth.
        if dual_depth {
            let pass = MTLRenderPassDescriptor::new();
            // SAFETY: attachment 0 always exists.
            let attachment = unsafe { pass.colorAttachments().objectAtIndexedSubscript(0) };
            attachment.setTexture(Some(&targets.thickness));
            attachment.setLoadAction(MTLLoadAction::Clear);
            attachment.setStoreAction(MTLStoreAction::Store);
            attachment.setClearColor(MTLClearColor {
                red: 100.0,
                green: 100.0,
                blue: 0.0,
                alpha: 0.0,
            });
            let encoder = command_buffer
                .renderCommandEncoderWithDescriptor(&pass)
                .ok_or("could not start the thickness pass")?;
            encoder.setRenderPipelineState(&self.thickness);
            encoder.setDepthStencilState(Some(&self.depth_off));
            encoder.setCullMode(MTLCullMode::None);
            encoder.setFrontFacingWinding(winding);
            set_globals(&encoder, &globals);
            set_skin(&encoder, &skin, skin_buffer.as_deref());
            for mesh in self.meshes.iter().filter(|m| m.thickness) {
                draw_mesh(&encoder, mesh);
            }
            encoder.endEncoding();
        }

        // 2. The main pass.
        let pass = MTLRenderPassDescriptor::new();
        // SAFETY: attachment 0 always exists.
        let attachment = unsafe { pass.colorAttachments().objectAtIndexedSubscript(0) };
        match &targets.color {
            Some(color) => {
                attachment.setTexture(Some(color));
                attachment.setResolveTexture(Some(&targets.resolved));
                attachment.setStoreAction(MTLStoreAction::MultisampleResolve);
            }
            None => {
                attachment.setTexture(Some(&targets.resolved));
                attachment.setStoreAction(MTLStoreAction::Store);
            }
        }
        attachment.setLoadAction(MTLLoadAction::Clear);
        attachment.setClearColor(TRANSPARENT);
        let depth = pass.depthAttachment();
        depth.setTexture(Some(&targets.depth));
        depth.setLoadAction(MTLLoadAction::Clear);
        depth.setStoreAction(MTLStoreAction::DontCare);
        depth.setClearDepth(1.0);
        let encoder = command_buffer
            .renderCommandEncoderWithDescriptor(&pass)
            .ok_or("could not start the main pass")?;
        set_globals(&encoder, &globals);
        set_skin(&encoder, &skin, skin_buffer.as_deref());

        // The contact shadows, under everything.
        encoder.setDepthStencilState(Some(&self.depth_off));
        encoder.setCullMode(MTLCullMode::None);
        if creature {
            encoder.setRenderPipelineState(&main.shadow);
            // SAFETY: a 4 vertex strip that reads only the globals.
            unsafe {
                encoder.drawPrimitives_vertexStart_vertexCount(
                    MTLPrimitiveType::TriangleStrip,
                    0,
                    4,
                )
            };
        }
        if !toy_shadows.is_empty() {
            encoder.setRenderPipelineState(&main.toy_shadow);
            for shadow in &toy_shadows {
                draw_toy_shadow(&encoder, shadow);
            }
        }

        // Opaque: body, feet, nubs, antenna, eyes.
        encoder.setDepthStencilState(Some(&self.depth_write));
        encoder.setCullMode(MTLCullMode::Back);
        encoder.setFrontFacingWinding(winding);
        // SAFETY: the textures and samplers outlive the encoder.
        unsafe {
            encoder.setFragmentTexture_atIndex(Some(&self.mask), 0);
            encoder.setFragmentTexture_atIndex(Some(&targets.thickness), 1);
            encoder.setFragmentSamplerState_atIndex(Some(&self.smooth), 0);
            encoder.setFragmentSamplerState_atIndex(Some(&self.nearest), 1);
        }
        if creature {
            // A fruity kind's lenses, while they hide its eyes, before
            // them: the eyes behind are never shaded.
            let lenses_first = frame.face.glasses_clear <= 0.0;
            for (shader, pipeline) in [
                (Shader::Jelly, &main.jelly),
                (Shader::Stone, &main.stone),
                (Shader::Crystal, &main.crystal),
                (Shader::Fur, &main.fur),
                (Shader::Eye, &main.eye),
                (Shader::FurEye, &main.fur_eye),
                (Shader::Rind, &main.rind),
                (Shader::Lens, &main.lens),
                (Shader::RindEye, &main.rind_eye),
                (Shader::Plant, &main.plant),
                (Shader::PlantEye, &main.plant_eye),
            ] {
                if shader == Shader::Lens && !lenses_first {
                    continue;
                }
                let mut meshes = self.meshes.iter().filter(|m| m.shader == shader).peekable();
                if meshes.peek().is_none() {
                    continue;
                }
                encoder.setRenderPipelineState(pipeline);
                for mesh in meshes {
                    draw_mesh(&encoder, mesh);
                }
            }
        }
        // The toys' opaque parts (both faces: the swirl is a ribbon).
        encoder.setRenderPipelineState(&main.toy);
        encoder.setCullMode(MTLCullMode::None);
        for part in toy_parts.iter().filter(|p| !p.clear) {
            draw_toy(&encoder, part);
        }

        // A fruity kind's lenses, over its eyes: opaque mirrors until it
        // lets its eyes show through.
        if creature
            && frame.face.glasses_clear > 0.0
            && self.meshes.iter().any(|m| m.shader == Shader::Lens)
        {
            encoder.setRenderPipelineState(&main.lens);
            encoder.setDepthStencilState(Some(&self.depth_write));
            encoder.setCullMode(MTLCullMode::Back);
            encoder.setFrontFacingWinding(winding);
            for mesh in self.meshes.iter().filter(|m| m.shader == Shader::Lens) {
                draw_mesh(&encoder, mesh);
            }
        }

        // The whiskers, a hairline over the face (their front faces).
        if creature && self.meshes.iter().any(|m| m.shader == Shader::Whisker) {
            encoder.setRenderPipelineState(&main.whisker);
            encoder.setDepthStencilState(Some(&self.depth_test));
            encoder.setCullMode(MTLCullMode::Back);
            for mesh in self.meshes.iter().filter(|m| m.shader == Shader::Whisker) {
                draw_mesh(&encoder, mesh);
            }
        }

        // The film, both sides, over what is behind it.
        if creature && frame.film.coverage > 0.001 {
            encoder.setRenderPipelineState(&main.film);
            encoder.setDepthStencilState(Some(&self.depth_test));
            encoder.setCullMode(MTLCullMode::None);
            for mesh in self.meshes.iter().filter(|m| m.shader == Shader::Film) {
                draw_mesh(&encoder, mesh);
            }
        }

        // The toys' see-through shells, farthest first, their front faces.
        if toy_parts.iter().any(|p| p.clear) {
            encoder.setRenderPipelineState(&main.toy_clear);
            encoder.setDepthStencilState(Some(&self.depth_test));
            encoder.setCullMode(MTLCullMode::Back);
            for part in toy_parts.iter().filter(|p| p.clear) {
                encoder.setFrontFacingWinding(if part.mirrored {
                    MTLWinding::Clockwise
                } else {
                    MTLWinding::CounterClockwise
                });
                draw_toy(&encoder, part);
            }
        }

        // Particles, back to front.
        for (group, depth) in [(&tested, &self.depth_test), (&free, &self.depth_off)] {
            if group.is_empty() {
                continue;
            }
            encoder.setRenderPipelineState(&main.particle);
            encoder.setDepthStencilState(Some(depth));
            encoder.setCullMode(MTLCullMode::None);
            // SAFETY: at most 24 particles of 48 bytes, under the 4 KB limit.
            unsafe {
                encoder.setVertexBytes_length_atIndex(
                    NonNull::from(&group[0]).cast(),
                    std::mem::size_of_val(group.as_slice()),
                    0,
                );
                encoder.drawPrimitives_vertexStart_vertexCount_instanceCount(
                    MTLPrimitiveType::TriangleStrip,
                    0,
                    4,
                    group.len(),
                );
            }
        }
        encoder.endEncoding();

        // 3. Encode into the target.
        let pass = MTLRenderPassDescriptor::new();
        // SAFETY: attachment 0 always exists.
        let attachment = unsafe { pass.colorAttachments().objectAtIndexedSubscript(0) };
        attachment.setTexture(Some(target));
        attachment.setLoadAction(MTLLoadAction::DontCare);
        attachment.setStoreAction(MTLStoreAction::Store);
        let encoder = command_buffer
            .renderCommandEncoderWithDescriptor(&pass)
            .ok_or("could not start the encode pass")?;
        encoder.setRenderPipelineState(&self.composite);
        // SAFETY: the resolved image outlives the encoder; one full-window triangle.
        unsafe {
            encoder.setFragmentTexture_atIndex(Some(&targets.resolved), 0);
            encoder.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
        }
        encoder.endEncoding();
        Ok(())
    }

    /// The pop of each suds bubble scrubbed away since the last frame, and
    /// three sparkles when the last one goes (docs/creature.md, "Mess").
    fn foam_pops(&mut self, frame: &CreatureFrame) -> Vec<crate::creature::frame::ParticleSpawn> {
        use crate::creature::frame::{ParticleKind, ParticleSpawn, Toy};
        let pile = frame.toys.iter().find_map(|pose| match pose.toy {
            Toy::Foam { left } => Some((pose.position, left)),
            _ => None,
        });
        let was = std::mem::replace(&mut self.foam_seen, pile.map(|(_, left)| left));
        let (Some((at, now)), Some(was)) = (pile, was) else {
            return Vec::new();
        };
        if now >= was {
            return Vec::new();
        }
        let spawn =
            |kind, position: Vec3, velocity: Vec3, size: f32, life: f32, seed: u32| ParticleSpawn {
                kind,
                position,
                velocity,
                size,
                life,
                seed,
                glyph: None,
            };
        let mut out: Vec<_> = self
            .toys
            .foam_popped(was, now)
            .into_iter()
            .enumerate()
            .map(|(i, (c, r))| {
                let seed = u32::from(was) * 7 + i as u32;
                spawn(
                    ParticleKind::PopRing,
                    at + c,
                    Vec3::ZERO,
                    r * 2.6,
                    0.25,
                    seed,
                )
            })
            .collect();
        if now == 0 {
            for (i, x) in [-0.05f32, 0.0, 0.05].into_iter().enumerate() {
                let up = Vec3::new(x * 0.6, 0.18 + 0.05 * i as f32, 0.0);
                let position = at + Vec3::new(x, 0.03 + 0.02 * i as f32, 0.02);
                out.push(spawn(
                    ParticleKind::Sparkle,
                    position,
                    up,
                    0.09,
                    0.8,
                    31 + i as u32,
                ));
            }
        }
        out
    }

    /// The soft halo round a mineral's lit crystals: a sprite behind its
    /// geode, so only what shows past the silhouette is seen.
    fn halo(&self, frame: &CreatureFrame, light: &CrystalLight) -> Option<uniforms::GpuParticle> {
        // It jitters with the crystals when they flicker (a smooth wobble).
        let t = self.last_time.unwrap_or(0.0);
        let wobble = 0.5 + 0.5 * (t * 23.0).sin() * (t * 7.3).sin();
        let strength = light.halo() * (1.0 - 0.45 * light.flicker * wobble);
        if !self.look.mineral() || strength <= 0.001 {
            return None;
        }
        let skin = self
            .look
            .geode_joint
            .and_then(|j| frame.skin.get(j))
            .copied()
            .unwrap_or(Mat4::IDENTITY);
        let posed = skin.transform_point3(self.look.geode + Vec3::new(0.0, 0.06, 0.0));
        let scale = glam::Mat3::from_mat4(frame.model).y_axis.length().max(1e-3);
        let mut at = frame.model.transform_point3(posed);
        at.z -= 0.3 * scale;
        Some(uniforms::GpuParticle {
            position_size: [at.x, at.y, at.z, 0.62],
            kind_age: [uniforms::HALO, strength, 0.0, 0.0],
            extra: [0.0, scale, 0.0, 0.0],
        })
    }

    /// The frame's skinning matrices, padded with identities to the skin's size.
    fn skin(&self, frame: &CreatureFrame) -> Vec<[[f32; 4]; 4]> {
        let mut skin: Vec<[[f32; 4]; 4]> =
            frame.skin.iter().map(|m| m.to_cols_array_2d()).collect();
        if skin.len() < self.skin_joints {
            skin.resize(self.skin_joints, Mat4::IDENTITY.to_cols_array_2d());
        }
        skin
    }

    fn supported_samples(&self, wanted: usize) -> usize {
        [wanted, 4, 2, 1]
            .into_iter()
            .filter(|&n| n <= wanted)
            .find(|&n| n == 1 || self.device.supportsTextureSampleCount(n))
            .unwrap_or(1)
    }

    fn ensure_pipelines(&mut self, samples: usize) -> Result<(), String> {
        if self.main.iter().any(|m| m.samples == samples) {
            return Ok(());
        }
        let (device, library) = (&*self.device, &*self.library);
        let main = |functions: (&str, &str), blend: Blend| {
            make_pipeline(
                device,
                library,
                functions,
                LINEAR_FORMAT,
                samples,
                blend,
                true,
            )
        };
        self.main.push(MainPipelines {
            samples,
            jelly: main(("creature_vertex", "body_fragment"), Blend::Replace)?,
            stone: main(("creature_vertex", "stone_fragment"), Blend::Replace)?,
            crystal: main(("creature_vertex", "crystal_fragment"), Blend::Replace)?,
            fur: main(("fur_vertex", "fur_fragment"), Blend::Replace)?,
            whisker: main(("whisker_vertex", "whisker_fragment"), Blend::Premultiplied)?,
            eye: main(("creature_vertex", "eye_fragment"), Blend::Replace)?,
            fur_eye: main(("creature_vertex", "fur_eye_fragment"), Blend::Replace)?,
            rind: main(("creature_vertex", "rind_fragment"), Blend::Replace)?,
            rind_eye: main(("creature_vertex", "rind_eye_fragment"), Blend::Replace)?,
            plant: main(("creature_vertex", "plant_fragment"), Blend::Replace)?,
            plant_eye: main(("creature_vertex", "plant_eye_fragment"), Blend::Replace)?,
            lens: main(("creature_vertex", "lens_fragment"), Blend::Premultiplied)?,
            film: main(("creature_vertex", "film_fragment"), Blend::Premultiplied)?,
            shadow: main(("shadow_vertex", "shadow_fragment"), Blend::Premultiplied)?,
            particle: main(
                ("particle_vertex", "particle_fragment"),
                Blend::Premultiplied,
            )?,
            toy: main(("toy_vertex", "toy_fragment"), Blend::Replace)?,
            toy_clear: main(("toy_vertex", "toy_fragment"), Blend::Premultiplied)?,
            toy_shadow: main(
                ("toy_shadow_vertex", "toy_shadow_fragment"),
                Blend::Premultiplied,
            )?,
        });
        Ok(())
    }

    fn ensure_targets(
        &mut self,
        width: usize,
        height: usize,
        samples: usize,
    ) -> Result<(), String> {
        if self
            .targets
            .as_ref()
            .is_some_and(|t| (t.width, t.height, t.samples) == (width, height, samples))
        {
            return Ok(());
        }
        let device = &*self.device;
        // Apple GPUs keep transient MSAA and depth in tile memory.
        let transient = if device.supportsFamily(MTLGPUFamily::Apple2) {
            MTLStorageMode::Memoryless
        } else {
            MTLStorageMode::Private
        };
        let size = (width, height);
        let color = if samples > 1 {
            Some(make_texture(
                device,
                LINEAR_FORMAT,
                size,
                samples,
                MTLTextureUsage::RenderTarget,
                transient,
            )?)
        } else {
            None
        };
        let sampled = MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead;
        self.targets = Some(Targets {
            width,
            height,
            samples,
            color,
            depth: make_texture(
                device,
                DEPTH_FORMAT,
                size,
                samples,
                MTLTextureUsage::RenderTarget,
                transient,
            )?,
            resolved: make_texture(
                device,
                LINEAR_FORMAT,
                size,
                1,
                sampled,
                MTLStorageMode::Private,
            )?,
            thickness: make_texture(
                device,
                THICKNESS_FORMAT,
                size,
                1,
                sampled,
                MTLStorageMode::Private,
            )?,
        });
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Blend {
    Replace,
    Premultiplied,
    Min,
}

fn make_pipeline(
    device: &ProtocolObject<dyn MTLDevice>,
    library: &ProtocolObject<dyn MTLLibrary>,
    (vertex, fragment): (&str, &str),
    format: MTLPixelFormat,
    samples: usize,
    blend: Blend,
    depth: bool,
) -> Result<Pipeline, String> {
    let function = |name: &str| {
        library
            .newFunctionWithName(&NSString::from_str(name))
            .ok_or_else(|| format!("shaders: no function `{name}`"))
    };
    let descriptor = MTLRenderPipelineDescriptor::new();
    let (vertex_fn, fragment_fn) = (function(vertex)?, function(fragment)?);
    descriptor.setVertexFunction(Some(&vertex_fn));
    descriptor.setFragmentFunction(Some(&fragment_fn));
    descriptor.setRasterSampleCount(samples);
    descriptor.setLabel(Some(&NSString::from_str(fragment)));
    // SAFETY: attachment 0 always exists.
    let attachment = unsafe { descriptor.colorAttachments().objectAtIndexedSubscript(0) };
    attachment.setPixelFormat(format);
    match blend {
        Blend::Replace => attachment.setBlendingEnabled(false),
        Blend::Premultiplied => {
            attachment.setBlendingEnabled(true);
            attachment.setSourceRGBBlendFactor(MTLBlendFactor::One);
            attachment.setDestinationRGBBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
            attachment.setSourceAlphaBlendFactor(MTLBlendFactor::One);
            attachment.setDestinationAlphaBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
        }
        Blend::Min => {
            attachment.setBlendingEnabled(true);
            attachment.setRgbBlendOperation(MTLBlendOperation::Min);
            attachment.setAlphaBlendOperation(MTLBlendOperation::Min);
            attachment.setSourceRGBBlendFactor(MTLBlendFactor::One);
            attachment.setDestinationRGBBlendFactor(MTLBlendFactor::One);
            attachment.setSourceAlphaBlendFactor(MTLBlendFactor::One);
            attachment.setDestinationAlphaBlendFactor(MTLBlendFactor::One);
        }
    }
    if depth {
        descriptor.setDepthAttachmentPixelFormat(DEPTH_FORMAT);
    }
    device
        .newRenderPipelineStateWithDescriptor_error(&descriptor)
        .map_err(|e| format!("pipeline `{fragment}`: {}", e.localizedDescription()))
}

fn make_texture(
    device: &ProtocolObject<dyn MTLDevice>,
    format: MTLPixelFormat,
    (width, height): (usize, usize),
    samples: usize,
    usage: MTLTextureUsage,
    storage: MTLStorageMode,
) -> Result<Texture, String> {
    // SAFETY: a plain 2D texture descriptor, valid pixel format and size.
    let descriptor = unsafe {
        MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(
            format, width, height, false,
        )
    };
    if samples > 1 {
        descriptor.setTextureType(MTLTextureType::Type2DMultisample);
        // SAFETY: the count was checked with supportsTextureSampleCount.
        unsafe { descriptor.setSampleCount(samples) };
    }
    descriptor.setUsage(usage);
    descriptor.setStorageMode(storage);
    device
        .newTextureWithDescriptor(&descriptor)
        .ok_or_else(|| format!("could not make a {width} x {height} texture"))
}

fn buffer_with<T: Copy>(
    device: &ProtocolObject<dyn MTLDevice>,
    data: &[T],
) -> Result<Buffer, String> {
    let zeros = [0u8; 16];
    let (bytes, length) = if data.is_empty() {
        (NonNull::from(&zeros).cast(), zeros.len())
    } else {
        (
            NonNull::new(data.as_ptr().cast_mut().cast()).ok_or("no data")?,
            std::mem::size_of_val(data),
        )
    };
    // SAFETY: `bytes` points to `length` readable bytes, copied by Metal.
    unsafe {
        device.newBufferWithBytes_length_options(
            bytes,
            length,
            MTLResourceOptions::StorageModeShared,
        )
    }
    .ok_or_else(|| format!("could not make a {length} byte buffer"))
}

fn set_globals(encoder: &ProtocolObject<dyn MTLRenderCommandEncoder>, globals: &Globals) {
    let bytes = NonNull::from(globals).cast();
    let length = std::mem::size_of::<Globals>();
    // SAFETY: the globals are under 4 KB and copied by the encoder.
    unsafe {
        encoder.setVertexBytes_length_atIndex(bytes, length, 1);
        encoder.setFragmentBytes_length_atIndex(bytes, length, 0);
    }
}

fn set_skin(
    encoder: &ProtocolObject<dyn MTLRenderCommandEncoder>,
    skin: &[[[f32; 4]; 4]],
    buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
) {
    // SAFETY: the skin holds every joint the meshes index (padded to the
    // skin's size, never empty); under 4 KB as bytes, else a buffer.
    unsafe {
        match buffer {
            Some(buffer) => encoder.setVertexBuffer_offset_atIndex(Some(buffer), 0, 2),
            None => encoder.setVertexBytes_length_atIndex(
                NonNull::from(&skin[0]).cast(),
                std::mem::size_of_val(skin),
                2,
            ),
        }
    }
}

fn draw_mesh(encoder: &ProtocolObject<dyn MTLRenderCommandEncoder>, mesh: &Mesh) {
    let info = NonNull::from(&mesh.info).cast();
    let length = std::mem::size_of::<DrawInfo>();
    // SAFETY: the buffers hold `count` indices into the mesh's vertices.
    unsafe {
        encoder.setVertexBuffer_offset_atIndex(Some(&mesh.vertices), 0, 0);
        encoder.setVertexBytes_length_atIndex(info, length, 3);
        encoder.setFragmentBytes_length_atIndex(info, length, 1);
        encoder.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(
            MTLPrimitiveType::Triangle,
            mesh.count,
            MTLIndexType::UInt32,
            &mesh.indices,
            0,
        );
    }
}

fn draw_toy(encoder: &ProtocolObject<dyn MTLRenderCommandEncoder>, part: &Part) {
    let draw = NonNull::from(&part.draw).cast();
    let length = std::mem::size_of::<toys::ToyDraw>();
    // SAFETY: the buffers hold `count` indices into the mesh's vertices; the
    // draw's constants are under 4 KB.
    unsafe {
        encoder.setVertexBuffer_offset_atIndex(Some(part.mesh.vertices()), 0, 0);
        encoder.setVertexBytes_length_atIndex(draw, length, 3);
        encoder.setFragmentBytes_length_atIndex(draw, length, 1);
        encoder.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(
            MTLPrimitiveType::Triangle,
            part.mesh.count,
            MTLIndexType::UInt32,
            part.mesh.indices(),
            0,
        );
    }
}

fn draw_toy_shadow(encoder: &ProtocolObject<dyn MTLRenderCommandEncoder>, shadow: &ToyShadow) {
    let bytes = NonNull::from(shadow).cast();
    let length = std::mem::size_of::<ToyShadow>();
    // SAFETY: a 4 vertex strip reading the globals and these 32 bytes.
    unsafe {
        encoder.setVertexBytes_length_atIndex(bytes, length, 3);
        encoder.setFragmentBytes_length_atIndex(bytes, length, 1);
        encoder.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::TriangleStrip, 0, 4);
    }
}

/// One primitive's vertices and indices on the GPU; `None` for an empty one.
fn upload(
    device: &ProtocolObject<dyn MTLDevice>,
    primitive: &Primitive,
    look: &Look,
) -> Result<Option<Mesh>, String> {
    // Triangles past the vertices would read out of bounds: the asset checks
    // them, this keeps the GPU safe whatever built the primitive.
    let last = primitive.positions.len() as u32;
    let indices: Vec<u32> = primitive
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|tri| tri.iter().all(|&i| i < last))
        .flatten()
        .copied()
        .collect();
    if indices.is_empty() {
        return Ok(None);
    }
    let (shader, kind, side) = match &primitive.material {
        MaterialKind::Body => (Shader::Jelly, material::BODY, 0.0),
        MaterialKind::Feet => (Shader::Jelly, material::FEET, 0.0),
        MaterialKind::AntennaStem => (Shader::Jelly, material::STEM, 0.0),
        MaterialKind::AntennaLoop => (Shader::Jelly, material::LOOP, 0.0),
        MaterialKind::Eye(Some(Side::Right)) => (Shader::Eye, 0.0, 1.0),
        MaterialKind::Eye(_) => (Shader::Eye, 0.0, 0.0),
        MaterialKind::Film => (Shader::Film, 0.0, 0.0),
        MaterialKind::Other(_) => (Shader::Jelly, material::OTHER, 0.0),
    };
    let surface = look.surface(&primitive.material);
    let potted = look.potted();
    let (shader, kind) = match surface {
        Surface::Jelly => (shader, kind),
        Surface::Stone => (Shader::Stone, material::BODY),
        Surface::Clay => (Shader::Stone, material::FEET),
        Surface::Crystal => (Shader::Crystal, material::OTHER),
        Surface::Fur => (Shader::Fur, kind),
        Surface::Nose => (Shader::Fur, material::NOSE),
        Surface::Whisker => (Shader::Whisker, material::WHISKER),
        Surface::Prop => (Shader::Fur, material::PROP),
        Surface::Rind => (Shader::Rind, material::BODY),
        // A potted plant's limbs, stem and leaves are its own.
        Surface::Limb if potted => (Shader::Plant, material::FEET),
        Surface::Stem if potted => (Shader::Plant, material::STEM),
        Surface::Leaf if potted => (Shader::Plant, material::LEAF),
        Surface::Limb => (Shader::Rind, material::FEET),
        Surface::Stem => (Shader::Rind, material::STEM),
        Surface::Leaf => (Shader::Rind, material::LEAF),
        Surface::Frame => (Shader::Rind, material::FRAME),
        Surface::Lens => (Shader::Lens, material::LENS),
        Surface::Juice => (Shader::Rind, material::JUICE),
        Surface::Pot => (Shader::Plant, material::BODY),
        Surface::Soil => (Shader::Plant, material::SOIL),
        Surface::Bud => (Shader::Plant, material::BUD),
        Surface::Petal => (Shader::Plant, material::PETAL),
    };
    let jelly = surface == Surface::Jelly;
    let body = primitive.material == MaterialKind::Body;
    let flag = |b: bool| f32::from(u8::from(b));
    let ripples = jelly
        && matches!(
            primitive.material,
            MaterialKind::Body | MaterialKind::Feet | MaterialKind::AntennaStem
        );
    let stone_lids = shader == Shader::Eye && look.mineral();
    let shader = match shader {
        Shader::Eye if look.furry() => Shader::FurEye,
        Shader::Eye if look.fruity() => Shader::RindEye,
        Shader::Eye if potted => Shader::PlantEye,
        shader => shader,
    };
    let mut vertices = gpu_vertices(primitive);
    if surface == Surface::Whisker {
        hairline(&mut vertices);
    }
    if surface == Surface::Fur && kind == material::FEET
        || matches!(
            surface,
            Surface::Limb | Surface::Stem | Surface::Leaf | Surface::Soil | Surface::Petal
        )
    {
        atlas_tiles(&mut vertices, &indices, 0.25);
    }
    Ok(Some(Mesh {
        vertices: buffer_with(device, &vertices)?,
        count: indices.len(),
        indices: buffer_with(device, &indices)?,
        shader,
        info: DrawInfo {
            material: [
                kind,
                side,
                flag(body && !primitive.uv0.is_empty()),
                flag(body && !primitive.uv1.is_empty()),
            ],
            options: [
                flag(ripples),
                flag(primitive.material == MaterialKind::Film),
                flag(stone_lids),
                0.0,
            ],
        },
        thickness: jelly
            && matches!(
                primitive.material,
                MaterialKind::Body | MaterialKind::AntennaStem
            ),
    }))
}

/// A whisker's ribbon (docs/tiggy.md): each vertex's half of the ribbon's
/// width in its TEXCOORD_1, the way from the ribbon's middle to it (creature
/// x and y: the ribbons face the viewer), so `whisker_vertex` can widen one
/// to a pixel and fade it instead of letting it break up. Its partner across
/// is the nearest vertex on the same face (the faces lie a little apart in
/// z, along it the vertices lie centimetres apart).
fn hairline(vertices: &mut [GpuVertex]) {
    let at = |v: &GpuVertex| Vec3::from_array(v.position);
    let halves: Vec<[f32; 2]> = vertices
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let p = at(v);
            let partner = vertices
                .iter()
                .enumerate()
                .filter(|&(j, w)| j != i && (at(w).z - p.z).abs() < 2e-4)
                .map(|(_, w)| at(w))
                .filter(|q| q.distance_squared(p) > 1e-12)
                .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)));
            partner.map_or([0.0, 0.0], |q| {
                let half = (p - q) * 0.5;
                [half.x, half.y]
            })
        })
        .collect();
    for (v, half) in vertices.iter_mut().zip(halves) {
        v.uv1 = half;
    }
}

/// A furry kind's limbs (docs/tiggy.md): the corner of the mask atlas's
/// tile (`tile` wide) each vertex's triangles lie in, in its TEXCOORD_1, for
/// `fur_fragment` to read the mask inside it. A tube's seam lies on its
/// tile's border, where the tile cannot be told from the TEXCOORD_0 alone:
/// a triangle's middle can.
fn atlas_tiles(vertices: &mut [GpuVertex], indices: &[u32], tile: f32) {
    let mut corner: Vec<Option<[f32; 2]>> = vec![None; vertices.len()];
    for tri in indices.as_chunks::<3>().0 {
        let mid = tri
            .iter()
            .map(|&i| Vec2::from_array(vertices[i as usize].uv0))
            .sum::<Vec2>()
            / 3.0;
        let lo = (mid / tile).floor() * tile;
        for &i in tri {
            corner[i as usize].get_or_insert(lo.to_array());
        }
    }
    for (v, lo) in vertices.iter_mut().zip(corner) {
        if let Some(lo) = lo {
            v.uv1 = lo;
        }
    }
}

/// The primitive's attributes interleaved; an unskinned one is placed by its
/// node's matrix here, so the shaders treat every vertex alike.
fn gpu_vertices(primitive: &Primitive) -> Vec<GpuVertex> {
    let n = primitive.positions.len();
    let normals = if primitive.normals.len() == n {
        primitive.normals.clone()
    } else {
        smooth_normals(&primitive.positions, &primitive.indices)
    };
    let skinned = primitive.is_skinned() && primitive.weights.len() == n;
    let world = primitive.world;
    let normal_world = glam::Mat3::from_mat4(world).inverse().transpose();
    (0..n)
        .map(|i| {
            let (mut position, mut normal) = (primitive.positions[i], normals[i]);
            if !skinned {
                position = world.transform_point3(position);
                normal = (normal_world * normal).normalize_or(Vec3::Z);
            }
            let (joints, weights) = if skinned {
                (
                    primitive.joints[i].map(f32::from),
                    primitive.weights[i].to_array(),
                )
            } else {
                ([0.0; 4], [0.0; 4])
            };
            GpuVertex {
                position: position.to_array(),
                normal: normal.to_array(),
                uv0: primitive.uv0.get(i).copied().unwrap_or_default().to_array(),
                // Far from the mouth decal.
                uv1: primitive
                    .uv1
                    .get(i)
                    .copied()
                    .unwrap_or(Vec2::splat(5.0))
                    .to_array(),
                color: primitive
                    .colors
                    .get(i)
                    .copied()
                    .unwrap_or(glam::Vec4::new(1.0, 0.5, 0.0, 1.0))
                    .to_array(),
                joints,
                weights,
            }
        })
        .collect()
}

fn smooth_normals(positions: &[Vec3], indices: &[u32]) -> Vec<Vec3> {
    let mut normals = vec![Vec3::ZERO; positions.len()];
    for tri in indices.as_chunks::<3>().0 {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| i as usize);
        if a >= positions.len() || b >= positions.len() || c >= positions.len() {
            continue;
        }
        let face = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
        for i in [a, b, c] {
            normals[i] += face;
        }
    }
    normals
        .into_iter()
        .map(|n| n.normalize_or(Vec3::Z))
        .collect()
}

/// A texture the CPU can fill: shared on Apple silicon, managed elsewhere.
fn cpu_texture(
    device: &ProtocolObject<dyn MTLDevice>,
    (width, height): (usize, usize),
) -> Result<Texture, String> {
    // SAFETY: a plain 2D texture descriptor, valid pixel format and size.
    let descriptor = unsafe {
        MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(
            MTLPixelFormat::RGBA8Unorm,
            width,
            height,
            false,
        )
    };
    descriptor.setUsage(MTLTextureUsage::ShaderRead);
    descriptor.setStorageMode(if device.hasUnifiedMemory() {
        MTLStorageMode::Shared
    } else {
        MTLStorageMode::Managed
    });
    device
        .newTextureWithDescriptor(&descriptor)
        .ok_or_else(|| format!("could not make a {width} x {height} texture"))
}

fn fill(texture: &ProtocolObject<dyn MTLTexture>, (width, height): (usize, usize), rgba: &[u8]) {
    assert_eq!(rgba.len(), width * height * 4);
    let region = MTLRegion {
        origin: MTLOrigin { x: 0, y: 0, z: 0 },
        size: MTLSize {
            width,
            height,
            depth: 1,
        },
    };
    let bytes = NonNull::from(rgba).cast();
    // SAFETY: `rgba` holds exactly `height` rows of `width * 4` bytes.
    unsafe { texture.replaceRegion_mipmapLevel_withBytes_bytesPerRow(region, 0, bytes, width * 4) };
}

/// The mask sidecar (docs/creature.md): RGBA8, not colour, with mipmaps for its
/// smooth channels (the freckle id is read from the top level, nearest).
fn load_mask(device: &ProtocolObject<dyn MTLDevice>, path: &Path) -> Result<Texture, String> {
    let fail = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let file = std::fs::File::open(path).map_err(|e| fail(&e))?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    // Palette, grey and 16 bit files all come out as 8 bit channels.
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| fail(&e))?;
    let buffer = reader
        .output_buffer_size()
        .ok_or_else(|| fail(&"too big"))?;
    let mut pixels = vec![0; buffer];
    let info = reader.next_frame(&mut pixels).map_err(|e| fail(&e))?;
    let size = (info.width as usize, info.height as usize);
    let count = size.0 * size.1;
    let channels = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Grayscale => 1,
        other => return Err(fail(&format!("unexpected colour type {other:?}"))),
    };
    if info.bit_depth != png::BitDepth::Eight || pixels.len() < count * channels {
        return Err(fail(&format!("unexpected format {:?}", info.bit_depth)));
    }
    let rgba = mask_rgba(&pixels[..count * channels], channels);
    // SAFETY: a plain 2D texture descriptor, valid pixel format and size.
    let descriptor = unsafe {
        MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(
            MTLPixelFormat::RGBA8Unorm,
            size.0,
            size.1,
            true,
        )
    };
    descriptor.setUsage(MTLTextureUsage::ShaderRead);
    descriptor.setStorageMode(MTLStorageMode::Private);
    let texture = device
        .newTextureWithDescriptor(&descriptor)
        .ok_or_else(|| fail(&"could not make the texture"))?;
    // Through a CPU texture, then a blit that also builds the mipmaps.
    let staging = cpu_texture(device, size)?;
    fill(&staging, size, &rgba);
    let queue = device.newCommandQueue().ok_or("no command queue")?;
    let command_buffer = queue.commandBuffer().ok_or("no command buffer")?;
    let blit = command_buffer
        .blitCommandEncoder()
        .ok_or("could not start a blit pass")?;
    // SAFETY: same size and format; the mipmaps are built from level 0.
    unsafe { blit.copyFromTexture_toTexture(&staging, &texture) };
    blit.generateMipmapsForTexture(&texture);
    blit.endEncoding();
    command_buffer.commit();
    command_buffer.waitUntilCompleted();
    if let Some(error) = command_buffer.error() {
        return Err(fail(&error.localizedDescription()));
    }
    Ok(texture)
}

/// 8 bit pixels of `channels` channels as the mask's RGBA: a grey file
/// fills the three colour masks alike, a missing alpha is no freckle id.
fn mask_rgba(pixels: &[u8], channels: usize) -> Vec<u8> {
    pixels
        .chunks_exact(channels)
        .flat_map(|p| match *p {
            [r, g, b, a] => [r, g, b, a],
            [r, g, b] => [r, g, b, 0],
            [v, a] => [v, v, v, a],
            [v] => [v, v, v, 0],
            _ => [0; 4],
        })
        .collect()
}

/// A 1 x 1 empty mask, when the asset has none (the fixture).
fn blank_texture(device: &ProtocolObject<dyn MTLDevice>) -> Result<Texture, String> {
    let texture = cpu_texture(device, (1, 1))?;
    fill(&texture, (1, 1), &[0; 4]);
    Ok(texture)
}

const TRANSPARENT: MTLClearColor = MTLClearColor {
    red: 0.0,
    green: 0.0,
    blue: 0.0,
    alpha: 0.0,
};

/// Encodes a pass that only clears `target` to `color`.
#[cfg(test)]
fn clear(
    command_buffer: &ProtocolObject<dyn MTLCommandBuffer>,
    target: &ProtocolObject<dyn MTLTexture>,
    color: MTLClearColor,
) -> Result<(), String> {
    let pass = MTLRenderPassDescriptor::new();
    // SAFETY: attachment 0 always exists.
    let attachment = unsafe { pass.colorAttachments().objectAtIndexedSubscript(0) };
    attachment.setTexture(Some(target));
    attachment.setLoadAction(MTLLoadAction::Clear);
    attachment.setStoreAction(MTLStoreAction::Store);
    attachment.setClearColor(color);
    let encoder = command_buffer
        .renderCommandEncoderWithDescriptor(&pass)
        .ok_or("could not start a render pass")?;
    encoder.endEncoding();
    Ok(())
}

/// Renders `frame` offscreen at `width` x `height` pixels and saves it as a
/// PNG (straight alpha) at `path`.
pub fn render_to_png(
    asset: &CreatureAsset,
    frame: &CreatureFrame,
    settings: &RenderSettings,
    width: u32,
    height: u32,
    path: &Path,
) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err(format!("cannot render {width} x {height} pixels"));
    }
    let device = MTLCreateSystemDefaultDevice().ok_or("no Metal device")?;
    let mut renderer = Renderer::new(&device, asset)?;
    let bgra = render_offscreen(&device, width, height, |command_buffer, target| {
        renderer.draw(command_buffer, target, frame, settings)
    })?;
    write_png(path, width, height, &straight_rgba(&bgra))
}

/// A reusable offscreen target, for sequences (particles live across
/// frames) and timing: what the examples use.
pub struct Offscreen {
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    target: Texture,
    width: u32,
    height: u32,
}

/// What one offscreen frame gave.
pub struct Rendered {
    /// Straight-alpha RGBA, rows from the top (empty without a readback).
    pub rgba: Vec<u8>,
    /// GPU time of the frame's passes, milliseconds.
    pub gpu_ms: f64,
}

impl Offscreen {
    pub fn new(width: u32, height: u32) -> Result<Self, String> {
        let device = MTLCreateSystemDefaultDevice().ok_or("no Metal device")?;
        Self::on(device, width, height)
    }

    /// The same on `device` (the app's portraits take the integrated GPU,
    /// as the creature's windows do).
    pub fn on(
        device: Retained<ProtocolObject<dyn MTLDevice>>,
        width: u32,
        height: u32,
    ) -> Result<Self, String> {
        if width == 0 || height == 0 {
            return Err(format!("cannot render {width} x {height} pixels"));
        }
        let target = readable_target(&device, width, height)?;
        let queue = device.newCommandQueue().ok_or("no command queue")?;
        Ok(Self {
            device,
            queue,
            target,
            width,
            height,
        })
    }

    pub fn device(&self) -> &ProtocolObject<dyn MTLDevice> {
        &self.device
    }

    /// Draws only `frame`'s toys (see [`Renderer::draw_toys`]) into a
    /// toy window `window` points big, and reads it back.
    pub fn render_toys(
        &self,
        renderer: &mut Renderer,
        frame: &CreatureFrame,
        settings: &RenderSettings,
        window: Vec2,
    ) -> Result<Rendered, String> {
        let command_buffer = self.queue.commandBuffer().ok_or("no command buffer")?;
        renderer.draw_toys(&command_buffer, &self.target, frame, settings, window)?;
        self.finish(&command_buffer, true)
    }

    /// Draws `frame` with `renderer` and, if `readback`, reads it back.
    pub fn render(
        &self,
        renderer: &mut Renderer,
        frame: &CreatureFrame,
        settings: &RenderSettings,
        readback: bool,
    ) -> Result<Rendered, String> {
        let command_buffer = self.queue.commandBuffer().ok_or("no command buffer")?;
        renderer.draw(&command_buffer, &self.target, frame, settings)?;
        self.finish(&command_buffer, readback)
    }

    fn finish(
        &self,
        command_buffer: &ProtocolObject<dyn MTLCommandBuffer>,
        readback: bool,
    ) -> Result<Rendered, String> {
        if readback {
            let blit = command_buffer
                .blitCommandEncoder()
                .ok_or("could not start a blit pass")?;
            blit.synchronizeResource(ProtocolObject::from_ref(&*self.target));
            blit.endEncoding();
        }
        command_buffer.commit();
        command_buffer.waitUntilCompleted();
        if let Some(error) = command_buffer.error() {
            return Err(format!("render failed: {}", error.localizedDescription()));
        }
        let gpu_ms =
            (command_buffer.GPUEndTime() - command_buffer.GPUStartTime()).max(0.0) * 1000.0;
        let rgba = if readback {
            straight_rgba(&read_target(&self.target, self.width, self.height)?)
        } else {
            Vec::new()
        };
        Ok(Rendered { rgba, gpu_ms })
    }
}

/// A frame of toys alone, for a toy's own window: `toys` in toy meters
/// placed by `model` (to window points, before the draw offset).
pub fn toy_frame(toys: Vec<crate::creature::frame::ToyPose>, model: Mat4) -> CreatureFrame {
    use crate::creature::frame::{FilmState, ShadowParams};
    CreatureFrame {
        pose: crate::creature::pose::Pose { locals: Vec::new() },
        skin: Vec::new(),
        model,
        face: Default::default(),
        particles: Vec::new(),
        ripples: Vec::new(),
        film: FilmState::default(),
        shadow: ShadowParams::default(),
        toys,
    }
}

/// Measures how long `run` takes on the CPU, in milliseconds.
pub fn wall_ms(run: impl FnOnce()) -> f64 {
    let start = Instant::now();
    run();
    start.elapsed().as_secs_f64() * 1000.0
}

fn readable_target(
    device: &ProtocolObject<dyn MTLDevice>,
    width: u32,
    height: u32,
) -> Result<Texture, String> {
    // SAFETY: a plain 2D texture descriptor, valid pixel format and size.
    let descriptor = unsafe {
        MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(
            Renderer::PIXEL_FORMAT,
            width as usize,
            height as usize,
            false,
        )
    };
    descriptor.setUsage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
    // Managed works on every Mac GPU; a blit synchronizes it back.
    descriptor.setStorageMode(MTLStorageMode::Managed);
    device
        .newTextureWithDescriptor(&descriptor)
        .ok_or_else(|| "could not make the target texture".to_string())
}

fn read_target(
    target: &ProtocolObject<dyn MTLTexture>,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, String> {
    let row = width as usize * 4;
    let mut bgra = vec![0u8; row * height as usize];
    let region = MTLRegion {
        origin: MTLOrigin { x: 0, y: 0, z: 0 },
        size: MTLSize {
            width: width as usize,
            height: height as usize,
            depth: 1,
        },
    };
    let bytes = NonNull::new(bgra.as_mut_ptr().cast()).ok_or("no pixel buffer")?;
    // SAFETY: `bgra` holds exactly `height` rows of `row` bytes, the region's size.
    unsafe { target.getBytes_bytesPerRow_fromRegion_mipmapLevel(bytes, row, region, 0) };
    Ok(bgra)
}

/// Runs `encode` on a fresh `width` x `height` target and reads the target
/// back: premultiplied BGRA bytes, row after row from the top.
fn render_offscreen(
    device: &ProtocolObject<dyn MTLDevice>,
    width: u32,
    height: u32,
    encode: impl FnOnce(
        &ProtocolObject<dyn MTLCommandBuffer>,
        &ProtocolObject<dyn MTLTexture>,
    ) -> Result<(), String>,
) -> Result<Vec<u8>, String> {
    let target = readable_target(device, width, height)?;
    let queue = device.newCommandQueue().ok_or("no command queue")?;
    let command_buffer = queue.commandBuffer().ok_or("no command buffer")?;
    encode(&command_buffer, &target)?;
    let blit = command_buffer
        .blitCommandEncoder()
        .ok_or("could not start a blit pass")?;
    blit.synchronizeResource(ProtocolObject::from_ref(&*target));
    blit.endEncoding();
    command_buffer.commit();
    command_buffer.waitUntilCompleted();
    if let Some(error) = command_buffer.error() {
        return Err(format!("render failed: {}", error.localizedDescription()));
    }
    read_target(&target, width, height)
}

/// Premultiplied BGRA to straight RGBA, as PNG stores it.
fn straight_rgba(bgra: &[u8]) -> Vec<u8> {
    bgra.as_chunks::<4>()
        .0
        .iter()
        .flat_map(|px| {
            let (b, g, r, a) = (px[0], px[1], px[2], px[3]);
            let unmultiply = |c: u8| match a {
                0 => 0,
                a => ((u32::from(c) * 255 + u32::from(a) / 2) / u32::from(a)).min(255) as u8,
            };
            [unmultiply(r), unmultiply(g), unmultiply(b), a]
        })
        .collect()
}

/// Saves straight-alpha RGBA rows as a PNG.
pub fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let fail = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let file = std::fs::File::create(path).map_err(|e| fail(&e))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| fail(&e))?;
    writer.write_image_data(rgba).map_err(|e| fail(&e))
}

#[cfg(test)]
mod tests;
