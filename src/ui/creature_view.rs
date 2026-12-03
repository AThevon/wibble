//! The jelly on screen: runs the motion engine on the behaviour's scene each tick
//! and draws the creature in its window.
//!
//! The creature is drawn by
//! the Metal renderer into a `CAMetalLayer` that fills the creature's window
//! ([`LiveView`]), on the app's tick (60 a second while it moves, see
//! `app::cadence`), and only when something changed
//! ([`Pacer`]). The shaders compile on a worker thread at launch; until they
//! are ready no creature is drawn, never a wait on the main thread. Without
//! a creature asset or a Metal device it falls back to a
//! flat placeholder drawn with Core Graphics at its real footprint, from the
//! numbers of docs/creature.md. The creature's overhead pebble (dots, `!`,
//! z's, hearts) stays drawn with Core Graphics over the head, in the
//! window's own view.

use std::cell::RefCell;
use std::f64::consts::{PI, TAU};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use block2::RcBlock;

use crate::behavior::Overhead;
use crate::creature::asset::CreatureAsset;
use crate::creature::face::{EyeShape, MouthShape};
use crate::creature::footprint::Footprint;
use crate::creature::frame::CreatureFrame;
use crate::creature::kind::Kind;
use crate::creature::palette::Palette;
use crate::creature::scene::{CreatureScene, SceneActivity};
use crate::motion::{Animator, RECOLOR_WIPE_SECONDS, RECOLOR_WIPE_START};
use crate::render::{
    PITCH_PIVOT_Z, Quality, Recolor, RenderSettings, Renderer, Theme, view_matrix,
};
use glam::{DVec2, Mat3, Vec2, Vec3};
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSAutoresizingMaskOptions, NSView,
};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGBitmapContextCreateImage, CGColorSpace, CGContext, CGImage,
    CGImageAlphaInfo, CGLineCap, kCGColorSpaceSRGB,
};
use objc2_foundation::{NSArray, NSPoint};
use objc2_metal::{
    MTLBlitCommandEncoder, MTLBuffer, MTLCommandBuffer, MTLCommandBufferStatus, MTLCommandEncoder,
    MTLCommandQueue, MTLCopyAllDevices, MTLCreateSystemDefaultDevice, MTLDevice, MTLDrawable,
    MTLOrigin, MTLResourceOptions, MTLSize, MTLTexture,
};
use objc2_quartz_core::{CALayer, CAMetalDrawable, CAMetalLayer, CATransaction};

use super::design::palette::{self as design_palette, Mode};
use super::design::thought::{self, Badge, Thought};
use super::held::{Grip, Style};
use super::power::{self, Power, Thermal};

/// The renderer's clock starts over after this many seconds, so `f32` time
/// keeps its precision for the shaders' own motion over days of uptime; it
/// waits for a moment without the soap film, whose swirl would jump.
const CLOCK_WRAP: f64 = 3600.0;
/// ...but never later than this (`f32` still has 2 ms there).
const CLOCK_HARD_WRAP: f64 = 6.0 * 3600.0;

/// Whether the clock at `time` seconds starts over now, `film` whether the
/// soap film shows.
fn clock_wraps(time: f64, film: bool) -> bool {
    time >= CLOCK_HARD_WRAP || (time >= CLOCK_WRAP && !film)
}

/// What swings out of the footprint's still hit boxes, as the sockets or
/// bones that ride it: the antenna's loop (0.04 m round, its ring 0.012 m
/// thick), the hands, the stem's top (the head of `antenna_04`) and its
/// foot (the head of `antenna_02`, which leans out of the body's box on a
/// walk), and how far round each the pointer still takes it (meters, a
/// little past what is drawn).
const REACH: [(&str, f32); 5] = [
    ("socket_cling_top", 0.075),
    ("socket_hand_L", 0.06),
    ("socket_hand_R", 0.06),
    ("antenna_04", 0.04),
    ("antenna_02", 0.04),
];

/// Where those parts are now: circles in window points (y up, before the
/// draw shift, as the footprint), centre and radius.
pub type Reach = [Option<(DVec2, f64)>; REACH.len()];

/// The skin joint each [`REACH`] socket or bone hangs from, and where it
/// is at rest in creature space (meters).
type Spots = [Option<(usize, Vec3, f32)>; REACH.len()];

fn spots(asset: &CreatureAsset) -> Spots {
    let joints = &asset.skeleton.joints;
    REACH.map(|(name, radius)| {
        let (index, local) = match asset.socket(name) {
            Some(socket) => (socket.joint, socket.local.matrix()),
            None => (asset.skeleton.find(name)?, glam::Mat4::IDENTITY),
        };
        if index >= asset.skeleton.skin_joints {
            return None;
        }
        let rest = joints.get(index)?.inverse_bind.inverse() * local;
        Some((index, rest.w_axis.truncate(), radius))
    })
}

/// Where `spots` are on `frame` (see [`Reach`]), as the camera sees them:
/// pitched down about the ground line (y 0, the footprint's ground), as
/// the renderer draws them.
fn reach_of(frame: &CreatureFrame, spots: &Spots) -> Reach {
    let points_per_meter = Mat3::from_mat4(frame.model).x_axis.length();
    let to_view = view_matrix(0.0, PITCH_PIVOT_Z * points_per_meter.max(1e-3)) * frame.model;
    spots.map(|spot| {
        let (joint, rest, radius) = spot?;
        let skin = frame.skin.get(joint)?;
        let at = to_view.transform_point3(skin.transform_point3(rest));
        Some((
            DVec2::new(f64::from(at.x), f64::from(at.y)),
            f64::from(radius * points_per_meter),
        ))
    })
}

/// Where a kind may hold what it is given (`ui::held`), as the sockets or
/// bones that ride it: its two hands, the middle of the window of its
/// belly, its mouth, its two leaves, its two palms.
const GRIPS: [&str; 8] = [
    "socket_hand_L",
    "socket_hand_R",
    "film_center",
    "socket_mouth",
    "socket_leaf_L",
    "socket_leaf_R",
    "socket_palm_L",
    "socket_palm_R",
];

/// How a creature holds things and where: its [`Style`], read from what
/// its asset has, and the [`GRIPS`] it has.
#[derive(Clone, Copy, Debug)]
struct Grips {
    style: Style,
    spots: [Option<(usize, Vec3, f32)>; GRIPS.len()],
}

impl Grips {
    const NONE: Grips = Grips {
        style: Style::Hand,
        spots: [None; GRIPS.len()],
    };
}

fn grips(asset: &CreatureAsset) -> Grips {
    let joints = &asset.skeleton.joints;
    let spots = GRIPS.map(|name| {
        let (index, local) = match asset.socket(name) {
            Some(socket) => (socket.joint, socket.local.matrix()),
            None => (asset.skeleton.find(name)?, glam::Mat4::IDENTITY),
        };
        if index >= asset.skeleton.skin_joints {
            return None;
        }
        let rest = joints.get(index)?.inverse_bind.inverse() * local;
        Some((index, rest.w_axis.truncate(), 0.0))
    });
    let has = |name: &str| {
        GRIPS
            .iter()
            .position(|n| *n == name)
            .is_some_and(|i| spots[i].is_some())
    };
    // The first way its body offers: a window in its belly, the jaws of a
    // kind with a tail, the arm of one with glasses, two leaves, mittens.
    let style = if has("film_center") {
        Style::Belly
    } else if has("socket_mouth") && asset.socket("socket_tail_tip").is_some() {
        Style::Jaws
    } else if has("socket_hand_L") && asset.socket("socket_glasses").is_some() {
        Style::Arm
    } else if has("socket_leaf_L") && has("socket_leaf_R") {
        Style::Leaves
    } else if has("socket_palm_L") && has("socket_palm_R") {
        Style::Mitten
    } else {
        Style::Hand
    };
    Grips { style, spots }
}

/// Where the creature of `frame` holds things now, facing `right` or
/// left: its style's point as the camera sees it, the hand that leads for
/// a style of one hand; nothing for a creature without that point.
fn grip_of(frame: &CreatureFrame, grips: &Grips, right: bool) -> Option<Grip> {
    let points_per_meter = Mat3::from_mat4(frame.model).x_axis.length();
    let to_view = view_matrix(0.0, PITCH_PIVOT_Z * points_per_meter.max(1e-3)) * frame.model;
    let at = |i: usize| {
        let (joint, rest, _) = grips.spots[i]?;
        let p = to_view.transform_point3(frame.skin.get(joint)?.transform_point3(rest));
        Some(DVec2::new(f64::from(p.x), f64::from(p.y)))
    };
    // The side that leads: its left one when it faces right.
    let lead = |left: usize| at(if right { left } else { left + 1 });
    let mut catch = None;
    let (at, lean) = match grips.style {
        Style::Hand => (lead(0)?, 0.0),
        // Caught with the hand that leads, held under the other arm.
        Style::Arm => {
            catch = lead(0);
            (at(if right { 1 } else { 0 })?, 0.0)
        }
        Style::Belly => (at(2)?, 0.0),
        // Batted out of the air with the paw that leads, held in its jaws.
        Style::Jaws => {
            catch = lead(0);
            (at(3)?, 0.0)
        }
        Style::Leaves => {
            let (a, b) = (at(4)?, at(5)?);
            let (left, right) = if a.x <= b.x { (a, b) } else { (b, a) };
            let line = right - left;
            ((a + b) / 2.0, line.y.atan2(line.x))
        }
        Style::Mitten => (lead(6)?, 0.0),
    };
    Some(Grip {
        style: grips.style,
        at,
        lean,
        catch,
    })
}

/// Whether the window point `p` (as [`Reach`]) is in `reach`.
pub fn reaches(reach: &Reach, p: DVec2) -> bool {
    reach
        .iter()
        .flatten()
        .any(|&(centre, radius)| centre.distance(p) <= radius)
}

/// The wipe's progress when the light band has left the antenna's tip.
const WIPE_END: f32 = 1.06;

/// Frames sent to the GPU and not finished yet, at most: past it a tick
/// skips its frame rather than wait for a drawable on the main thread.
const MAX_IN_FLIGHT: usize = 2;

/// The first renderer, compiled once off the main thread; each window gets
/// a share of it.
enum Gpu {
    /// The shaders and pipelines compile on a worker thread.
    Compiling(Receiver<Compiled>),
    /// `None` without a creature or a Metal device, or when compiling
    /// failed: the placeholder is drawn then.
    Done(Option<Box<Renderer>>),
}

/// A renderer made on the worker thread, handed whole to the main thread.
struct Compiled(Option<Box<Renderer>>);

// SAFETY: Metal's devices, libraries, pipelines, buffers and textures are
// thread safe (objc2-metal only leaves buffers and textures without `Send`
// because of their mutable contents). The worker never touches the renderer
// again once sent: it moves to the main thread with no other reference.
unsafe impl Send for Compiled {}

/// What [`CreatureStage::renderer`] hands a window.
pub enum Share {
    /// Not compiled yet: draw no creature for now, ask again next tick.
    Compiling,
    Ready(Box<Renderer>),
    /// Never: draw the placeholder.
    Unavailable,
}

/// The creature's animation, shared by the windows that show it.
pub struct CreatureStage {
    animator: Option<Animator>,
    spots: Spots,
    grips: Grips,
    frame: Option<CreatureFrame>,
    palette: Palette,
    gpu: RefCell<Gpu>,
    /// `WIBBLE_QUALITY` when set, which wins over the settings.
    quality: Option<Quality>,
    /// The quality chosen in Settings, and whether Low Power Mode turns it
    /// to Battery.
    chosen: Quality,
    battery_on_low_power: bool,
    /// The pace of the app's ticks, as last told ([`CreatureStage::set_tempo`]).
    tempo: Tempo,
    /// The renderer's clock, seconds: the time the ticks ran for
    /// ([`CreatureStage::update`]), not the wall's. On the display's frames
    /// a tick runs for exactly the time between two of them, however early
    /// or late it was called, so the shaders, the particles and the pacer
    /// step as evenly as the pictures show.
    clock: f64,
    /// The clock when it last started over.
    clock_base: f64,
    /// The theme it is leaving, and when (on the clock) the
    /// change began, while the new one sweeps over it.
    recolor: Option<(Palette, f64)>,
    /// A theme chosen while another washed over: it washes on next.
    pending: Option<Palette>,
    /// Counts the creatures loaded: a window whose renderer is of an older
    /// one lets it go and takes a share of the new one.
    generation: u64,
}

/// What a stage holds of one creature: its animator, where its parts that
/// swing out are, and its renderer on its way.
struct Loaded {
    animator: Option<Animator>,
    spots: Spots,
    grips: Grips,
    gpu: Gpu,
}

impl Loaded {
    /// The creature at `path`; nothing (the placeholder) without one.
    fn from(path: Option<std::path::PathBuf>) -> Loaded {
        let asset = match path.map(|path| CreatureAsset::load(&path)) {
            Some(Ok(asset)) => Some(asset),
            Some(Err(error)) => {
                crate::log::warning!("creature: {error}");
                None
            }
            None => None,
        };
        Loaded {
            animator: asset.as_ref().map(Animator::new),
            spots: asset.as_ref().map_or([None; REACH.len()], spots),
            grips: asset.as_ref().map_or(Grips::NONE, grips),
            gpu: match asset {
                Some(asset) => Gpu::Compiling(compile(asset)),
                None => Gpu::Done(None),
            },
        }
    }
}

impl CreatureStage {
    /// Loads the jelly (`CreatureAsset::default_path`); without one, the
    /// placeholder draws from the scene alone.
    pub fn new() -> Self {
        Self::with(Loaded::from(CreatureAsset::default_path()))
    }

    /// Nothing on stage yet, nothing loaded nor compiled: the app makes
    /// it so, then loads the kind saved ([`CreatureStage::load`]).
    pub fn empty() -> Self {
        Self::with(Loaded {
            animator: None,
            spots: [None; REACH.len()],
            grips: Grips::NONE,
            gpu: Gpu::Done(None),
        })
    }

    /// Loads the kind `kind` (`Kind::asset_path`), in `palette`.
    pub fn of_kind(kind: &Kind, palette: Palette) -> Self {
        let mut stage = Self::with(Loaded::from(kind.asset_path()));
        stage.palette = palette;
        stage
    }

    fn with(loaded: Loaded) -> Self {
        let quality = crate::env::var("QUALITY").and_then(|name| Quality::from_name(&name));
        Self {
            animator: loaded.animator,
            spots: loaded.spots,
            grips: loaded.grips,
            frame: None,
            palette: Palette::default(),
            gpu: RefCell::new(loaded.gpu),
            quality,
            chosen: Quality::Balanced,
            battery_on_low_power: true,
            tempo: Tempo::default(),
            clock: 0.0,
            clock_base: 0.0,
            recolor: None,
            pending: None,
            generation: 0,
        }
    }

    /// Puts the kind `kind` on stage in `palette`, in place of the one
    /// there (a swap: docs/creature.md, "Kinds"): its asset and its motion
    /// meta are loaded, its renderer compiles on a worker thread. The old
    /// animator, frame and renderer go now; each window lets its share of
    /// the old renderer go when told (`CreatureWindow::release_live`, at
    /// once on a swap) or at its next draw ([`CreatureStage::generation`]),
    /// so the old creature's Metal buffers are released.
    pub fn load(&mut self, kind: &Kind, palette: Palette) {
        self.load_path(kind.asset_path(), palette);
    }

    /// The same, from the GLB at `path` (a stand-in in the reels).
    pub fn load_path(&mut self, path: Option<std::path::PathBuf>, palette: Palette) {
        let loaded = Loaded::from(path);
        self.animator = loaded.animator;
        self.spots = loaded.spots;
        self.grips = loaded.grips;
        self.gpu.replace(loaded.gpu);
        self.frame = None;
        self.palette = palette;
        self.recolor = None;
        self.pending = None;
        self.generation += 1;
    }

    /// Which creature is on stage: a window drawing with a renderer of
    /// another generation makes its own anew.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The renderer of the creature on stage is compiled (or never will
    /// be: the placeholder draws).
    pub fn ready(&self) -> bool {
        let mut gpu = self.gpu.borrow_mut();
        if let Gpu::Compiling(receiver) = &*gpu {
            match receiver.try_recv() {
                Ok(Compiled(renderer)) => *gpu = Gpu::Done(renderer),
                Err(TryRecvError::Empty) => return false,
                Err(TryRecvError::Disconnected) => *gpu = Gpu::Done(None),
            }
        }
        true
    }

    /// Dresses it in `palette`, the theme the creature module says
    /// (docs/creature.md): once it is on screen, a new theme washes over the
    /// old one (`recolor_wash`).
    pub fn set_palette(&mut self, palette: Palette) {
        if self.recolor.is_some() {
            // One wash at a time: starting from the half-washed theme would
            // jump. The last one chosen follows (or none, back to this one).
            self.pending = (palette != self.palette).then_some(palette);
            return;
        }
        if palette == self.palette {
            return;
        }
        if self.frame.is_some() {
            self.recolor = Some((self.palette, self.clock));
            if let Some(animator) = &mut self.animator {
                animator.recolor();
            }
        }
        self.palette = palette;
    }

    /// The theme change under way, if any.
    pub fn recolor(&self) -> Option<Recolor> {
        let (from, start) = self.recolor?;
        let t = (self.clock - start) as f32;
        Some(Recolor {
            from,
            progress: ((t - RECOLOR_WIPE_START) / RECOLOR_WIPE_SECONDS * WIPE_END).max(0.0),
        })
    }

    pub fn palette(&self) -> Palette {
        self.palette
    }

    /// `dt` seconds on: the animator's next frame, the clock.
    pub fn update(&mut self, dt: f64, scene: &CreatureScene) {
        if dt.is_finite() && dt > 0.0 {
            self.clock += dt;
        }
        if let Some(animator) = &mut self.animator {
            animator.set_reduced_motion(crate::ui::design::motion::reduced());
            // Into last tick's frame: its buffers are reused, nothing is
            // allocated on a steady tick.
            match &mut self.frame {
                Some(frame) => animator.update_into(dt as f32, scene, frame),
                None => self.frame = Some(animator.update(dt as f32, scene)),
            }
        }
        let elapsed = self.clock;
        let film = self
            .frame
            .as_ref()
            .is_some_and(|frame| frame.film.coverage > 0.001);
        if clock_wraps(elapsed - self.clock_base, film) {
            self.clock_base = elapsed;
        }
        if self.recolor().is_some_and(|r| r.progress >= WIPE_END) {
            self.recolor = None;
            if let Some(next) = self.pending.take() {
                self.set_palette(next);
            }
        }
    }

    pub fn frame(&self) -> Option<&CreatureFrame> {
        self.frame.as_ref()
    }

    /// Where the parts that swing out of the footprint's boxes are on this
    /// frame (see [`Reach`]): the pointer hits them too.
    pub fn reach(&self) -> Reach {
        match &self.frame {
            Some(frame) => reach_of(frame, &self.spots),
            None => [None; REACH.len()],
        }
    }

    /// The quality chosen in Settings (see [`CreatureStage::quality`]).
    /// Where the creature on stage holds what it is given on this frame,
    /// facing `right` or left (see [`Grip`]); nothing before its first
    /// frame, or for a creature without the point its style holds at.
    pub fn grip(&self, right: bool) -> Option<Grip> {
        grip_of(self.frame.as_ref()?, &self.grips, right)
    }

    pub fn set_quality(&mut self, chosen: Quality, battery_on_low_power: bool) {
        self.chosen = chosen;
        self.battery_on_low_power = battery_on_low_power;
    }

    /// How much the renderer may spend now: `WIBBLE_QUALITY`, else Battery
    /// on a Mac that runs critically hot or in Low Power Mode (unless
    /// turned off), else the one chosen.
    pub fn quality(&self) -> Quality {
        self.quality
            .unwrap_or_else(|| quality_for(self.chosen, self.battery_on_low_power, power::now()))
    }

    /// The Mac runs hot (`ui::power`): the app ticks and draws at the pace
    /// of rest, whatever the quality.
    pub fn sparing(&self) -> bool {
        power::now().thermal >= Thermal::Serious
    }

    /// The pace the app ticks at now, for the windows' pacers.
    pub fn set_tempo(&mut self, tempo: Tempo) {
        self.tempo = tempo;
    }

    pub fn tempo(&self) -> Tempo {
        self.tempo
    }

    /// Seconds on the renderer's clock (it starts over, see [`CLOCK_WRAP`]).
    pub fn time(&self) -> f32 {
        ((self.clock - self.clock_base) % CLOCK_HARD_WRAP) as f32
    }

    /// A renderer of its own for one window, sharing the compiled shaders
    /// (see [`Share`]). Never waits: the compile runs on a worker thread
    /// from [`CreatureStage::new`], its failure said once on stderr.
    pub fn renderer(&self) -> Share {
        self.gpu.borrow_mut().share()
    }
}

impl Gpu {
    fn share(&mut self) -> Share {
        if let Gpu::Compiling(receiver) = self {
            match receiver.try_recv() {
                Ok(Compiled(renderer)) => *self = Gpu::Done(renderer),
                Err(TryRecvError::Empty) => return Share::Compiling,
                Err(TryRecvError::Disconnected) => *self = Gpu::Done(None),
            }
        }
        match self {
            Gpu::Done(Some(renderer)) => Share::Ready(Box::new(renderer.share())),
            _ => Share::Unavailable,
        }
    }
}

/// The quality to draw at, `chosen` in Settings, given the Mac's power:
/// Battery when it runs critically hot, and in Low Power Mode when
/// `battery_on_low_power` is on.
fn quality_for(chosen: Quality, battery_on_low_power: bool, power: Power) -> Quality {
    if power.thermal == Thermal::Critical || (battery_on_low_power && power.low_power) {
        Quality::Battery
    } else {
        chosen
    }
}

/// Compiles the renderer for `asset` on a worker thread: building the
/// shader library and the pipelines takes about 10 ms, a skipped frame or
/// two on the main thread. Metal objects are thread safe, so the renderer
/// made there draws on the main thread.
fn compile(asset: CreatureAsset) -> Receiver<Compiled> {
    let (sender, receiver) = mpsc::sync_channel(1);
    let spawned = std::thread::Builder::new()
        .name("wibble-shaders".into())
        .spawn(move || {
            let renderer = autoreleasepool(|_| match low_power_device() {
                None => {
                    crate::log::warning!("no Metal device, drawing the placeholder");
                    None
                }
                Some(device) => Renderer::new(&device, &asset)
                    .map(Box::new)
                    .map_err(|error| crate::log::warning!("renderer: {error}"))
                    .ok(),
            });
            let _ = sender.send(Compiled(renderer));
        });
    if let Err(error) = spawned {
        // The receiver sees the sender dropped: the placeholder draws.
        crate::log::warning!("renderer: no thread to compile on: {error}");
    }
    receiver
}

/// The integrated GPU when the Mac has two (an Intel MacBook Pro): a little
/// creature is no reason to keep the discrete one awake. Else the default.
pub(crate) fn low_power_device() -> Option<Retained<ProtocolObject<dyn MTLDevice>>> {
    MTLCopyAllDevices()
        .iter()
        .find(|device| device.isLowPower() && !device.isRemovable())
        .or_else(|| MTLCreateSystemDefaultDevice())
}

impl Default for CreatureStage {
    fn default() -> Self {
        Self::new()
    }
}

/// What makes a redraw necessary besides the frame itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canvas {
    pub theme: Theme,
    pub quality: Quality,
    pub palette: Palette,
    pub recolor: Option<Recolor>,
    pub shift: (f64, f64),
    /// Drawable size in pixels.
    pub pixels: (usize, usize),
}

/// The pace the app ticks at, as the tick tells the windows: every rate
/// the [`Pacer`] keeps is counted in ticks of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tempo {
    /// Seconds between two ticks now.
    pub tick: f32,
    /// The creature is in the user's hand or just out of it (carried,
    /// thrown, falling, petted): its motion is drawn on every tick even
    /// when sparing the Mac.
    pub hand: bool,
    /// The Mac is hot: out of the hand it draws as Saver does, whatever
    /// the quality.
    pub spare: bool,
}

impl Tempo {
    /// `hz` ticks a second, out of the hand.
    pub fn at(hz: f32) -> Self {
        Self {
            tick: 1.0 / hz,
            hand: false,
            spare: false,
        }
    }

    /// Whether a frame last drawn `elapsed` seconds ago is due at `fps`
    /// frames a second. A rate is a whole number of ticks (the nearest to
    /// it, one at least: 15 a second is every other tick at 30 or at 25,
    /// every fourth at 60), and a frame may come half a tick early, as a
    /// tick fires a little early or late: the tick that is due draws, and
    /// never the one before it.
    fn due(self, elapsed: f32, fps: f32) -> bool {
        let ticks = (1.0 / (fps * self.tick)).round().max(1.0);
        elapsed >= (ticks - 0.5) * self.tick
    }

    /// Due on every tick.
    fn due_now(self, elapsed: f32) -> bool {
        elapsed >= 0.5 * self.tick
    }
}

impl Default for Tempo {
    fn default() -> Self {
        Self::at(30.0)
    }
}

/// The most frames a second a creature is drawn on its own when sparing
/// the Mac (the Saver quality, a hot Mac): it breathes, looks around, walks
/// and plays at half the pace. In the user's hand it draws on every tick
/// ([`Tempo::hand`]): a carry and a throw at 15 would stutter under it.
pub const SPARE_FPS: f32 = 15.0;

/// Decides when the window redraws: on any change of the look, when
/// particles are born, on any change of the frame and while particles live
/// (at most [`SPARE_FPS`] out of the hand on Saver: the breathing never
/// stops), and
/// otherwise only for the shaders' own motion (the film's swirl, the chew,
/// the freckle chase), at the quality's idle rate.
#[derive(Default)]
pub struct Pacer {
    last: Option<(CreatureFrame, Canvas, f32)>,
}

impl Pacer {
    /// Whether to draw `frame` with `look` at `time` (seconds), given whether
    /// the renderer still has live particles, whether the creature is
    /// `calm` (asleep, nothing happening: see [`calm`]) and the pace of the
    /// ticks.
    pub fn should_draw(
        &self,
        frame: &CreatureFrame,
        look: &Canvas,
        time: f32,
        particles_alive: bool,
        calm: bool,
        tempo: Tempo,
    ) -> bool {
        let Some((last_frame, last_look, last_time)) = &self.last else {
            return true;
        };
        // A new look, and the particles born now (the renderer takes them
        // only when it draws), cannot wait.
        if last_look != look || !frame.particles.is_empty() {
            return true;
        }
        let elapsed = time - last_time;
        // The clock wrapped or jumped: draw.
        if !(0.0..=10.0).contains(&elapsed) {
            return true;
        }
        let spare = tempo.spare || look.quality == Quality::Battery;
        if particles_alive || !same_motion(last_frame, frame) {
            // Asleep, it only breathes and blows z's, all night long: the
            // quality's idle rate is plenty.
            if calm {
                return tempo.due(elapsed, look.quality.idle_fps().min(SPARE_FPS));
            }
            if spare && !tempo.hand {
                return tempo.due(elapsed, SPARE_FPS);
            }
            return tempo.due_now(elapsed);
        }
        match shader_motion(frame, look.quality) {
            Some(Shaders::Working) => tempo.due_now(elapsed),
            Some(Shaders::Ambient(fps)) if tempo.spare => tempo.due(elapsed, fps.min(SPARE_FPS)),
            Some(Shaders::Ambient(fps)) => tempo.due(elapsed, fps),
            None => false,
        }
    }

    pub fn drew(&mut self, frame: &CreatureFrame, look: &Canvas, time: f32) {
        // Into the frame kept last time, reusing its buffers.
        match &mut self.last {
            Some((kept, kept_look, kept_time)) => {
                copy_frame(kept, frame);
                *kept_look = *look;
                *kept_time = time;
            }
            None => self.last = Some((frame.clone(), *look, time)),
        }
        // Spawns are events, not state: two frames with the same pose are
        // the same picture whatever was born on the last one.
        if let Some((kept, ..)) = &mut self.last {
            kept.particles.clear();
        }
    }

    /// Forgets what was drawn: the next frame draws.
    pub fn reset(&mut self) {
        self.last = None;
    }
}

/// `from` into `into`, reusing `into`'s buffers (a derived `clone_from`
/// would allocate them all again).
pub fn copy_frame(into: &mut CreatureFrame, from: &CreatureFrame) {
    into.pose.locals.clone_from(&from.pose.locals);
    into.skin.clone_from(&from.skin);
    into.model = from.model;
    into.face = from.face;
    into.particles.clone_from(&from.particles);
    into.ripples.clone_from(&from.ripples);
    into.film = from.film;
    into.shadow = from.shadow;
    into.toys.clone_from(&from.toys);
}

/// Whether two frames give the same picture, up to what no one can see
/// (a hundredth of a millimetre of motion).
fn same_motion(a: &CreatureFrame, b: &CreatureFrame) -> bool {
    let close = |x: &glam::Mat4, y: &glam::Mat4| x.abs_diff_eq(*y, 1e-5);
    a.skin.len() == b.skin.len()
        && a.skin.iter().zip(&b.skin).all(|(x, y)| close(x, y))
        && a.model.abs_diff_eq(b.model, 1e-3)
        && a.face == b.face
        && a.film == b.film
        && a.shadow == b.shadow
        && a.ripples == b.ripples
        && a.toys == b.toys
}

/// Whether `scene` only breathes: asleep, with no reaction playing and no
/// hand on it.
pub fn calm(scene: &CreatureScene) -> bool {
    // Tucked away at an edge, the antenna's tip alone showing, is as calm.
    let tucked = scene.activity == SceneActivity::Hiding
        && scene.hide.is_some_and(|hide| {
            hide.phase == crate::creature::scene::HidePhase::Peeking && hide.peek < 0.05
        });
    (scene.activity == SceneActivity::Sleeping || tucked)
        && scene.reaction.is_none()
        && scene.held.is_none()
}

/// The shaders' own motion on a frame.
enum Shaders {
    /// The mouth at work (the chew, the film's pop): every tick.
    Working,
    /// Ambient (the film's swirl, the freckle chase): this many frames a
    /// second, the quality's idle rate.
    Ambient(f32),
}

/// How the shaders move by themselves on this frame, if they do.
fn shader_motion(frame: &CreatureFrame, quality: Quality) -> Option<Shaders> {
    if frame.face.mouth == MouthShape::Chew || frame.film.pop.is_some() {
        return Some(Shaders::Working);
    }
    let ambient = frame.film.coverage > 0.001
        || (frame.face.freckle_chase.is_some() && frame.face.freckles > 0.0);
    ambient.then(|| Shaders::Ambient(quality.idle_fps()))
}

define_class!(
    /// The view a [`LiveView`] draws in: it hosts the `CAMetalLayer` and
    /// lets every mouse event through to the creature's view under it. It
    /// keeps no state of its own.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleMetalHostView"]
    pub struct MetalHostView;

    impl MetalHostView {
        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, _point: NSPoint) -> Option<Retained<NSView>> {
            None
        }

        #[unsafe(method(isOpaque))]
        fn is_opaque(&self) -> bool {
            false
        }
    }
);

/// What the windows drew, counted only when asked
/// ([`LiveView::count_frames`]): how `examples/jelly_live_check.rs` sees
/// the real window at work. Updated from Metal's threads.
#[derive(Debug, Default)]
pub struct FrameStats {
    /// Frames sent to the GPU.
    pub drawn: AtomicU64,
    /// Frames the GPU finished, and their GPU time (nanoseconds).
    pub finished: AtomicU64,
    pub gpu_ns: AtomicU64,
    /// Drawables that reached the screen, and those skipped on the way.
    pub presented: AtomicU64,
    pub skipped: AtomicU64,
    /// When the first frame reached the screen (`CACurrentMediaTime`'s
    /// clock, as `f64` bits; 0 before).
    pub first_presented: AtomicU64,
}

/// A frame read back from the window's drawable ([`LiveView::capture_next`]).
#[allow(dead_code)] // only the live check reads back
#[derive(Clone, Debug)]
pub struct Capture {
    /// The frame counter's (see [`LiveView::count_frames`]) once this one
    /// was drawn, when frames are counted.
    pub drawn: Option<u64>,
    pub width: usize,
    pub height: usize,
    /// Premultiplied BGRA, rows from the top.
    pub bgra: Vec<u8>,
}

/// A read back asked for, then on its way.
#[allow(dead_code)] // only the live check reads back
enum Readback {
    Asked,
    Copying {
        drawn: Option<u64>,
        buffer: Retained<ProtocolObject<dyn MTLBuffer>>,
        command_buffer: Retained<ProtocolObject<dyn MTLCommandBuffer>>,
        width: usize,
        height: usize,
    },
}

/// The jelly drawn by Metal in one window.
pub struct LiveView {
    host: Retained<MetalHostView>,
    layer: Retained<CAMetalLayer>,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    renderer: Renderer,
    pacer: Pacer,
    /// Frames committed and not yet done by the GPU (see [`MAX_IN_FLIGHT`]).
    in_flight: Arc<AtomicUsize>,
    /// Frames committed so far, numbered from 1.
    committed: u64,
    /// The number of the last frame whose drawable reached the screen, or
    /// was let go for a newer one: what the layer shows is at least that
    /// recent (see [`LiveView::settled`]).
    settled: Arc<AtomicU64>,
    /// Counted frames, when asked.
    stats: Option<Arc<FrameStats>>,
    readback: Option<Readback>,
    /// The z's or the hearts over its head, on a layer of their own.
    dots: Dots,
}

impl LiveView {
    /// Fills `parent` with a Metal layer drawn by `renderer`.
    pub fn new(mtm: MainThreadMarker, parent: &NSView, renderer: Renderer) -> Option<Self> {
        let queue = renderer.device().newCommandQueue()?;
        let layer = CAMetalLayer::new();
        layer.setDevice(Some(renderer.device()));
        layer.setPixelFormat(Renderer::PIXEL_FORMAT);
        layer.setFramebufferOnly(true);
        layer.setOpaque(false);
        // The renderer writes sRGB values: say so, so they are not
        // colour-matched as the display's own.
        // SAFETY: a system colour space name constant.
        if let Some(srgb) = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB })) {
            layer.setColorspace(Some(&srgb));
        }
        // One on screen and at most MAX_IN_FLIGHT being drawn: with three,
        // one is always free when `present` asks, so `nextDrawable` does not
        // block the tick (it waits up to a second when none is).
        layer.setMaximumDrawableCount(3);
        layer.setAllowsNextDrawableTimeout(true);
        let bounds = parent.bounds();
        let blank = MetalHostView::alloc(mtm).set_ivars(());
        // SAFETY: `initWithFrame:` is how an NSView starts; this one was
        // just allocated and is initialised only here.
        let host: Retained<MetalHostView> =
            unsafe { msg_send![super(blank), initWithFrame: bounds] };
        // Layer hosting: the layer is set before asking for one.
        host.setLayer(Some(&layer));
        host.setWantsLayer(true);
        host.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        parent.addSubview(&host);
        let dots = Dots::new(&layer);
        Some(Self {
            host,
            layer,
            queue,
            renderer,
            pacer: Pacer::default(),
            in_flight: Arc::new(AtomicUsize::new(0)),
            committed: 0,
            settled: Arc::new(AtomicU64::new(0)),
            stats: None,
            readback: None,
            dots,
        })
    }

    /// Shows `overhead` over the Metal drawing when it is dots (z's,
    /// hearts), its anchor at `anchor` in the view's points (y up), `unit`
    /// points to a unit of `bubble`; hides them otherwise. Whether the dots
    /// are drawn here: the view then leaves them out (see [`draws_dots`]).
    pub fn show_dots(&mut self, overhead: Overhead, palette: &Palette, anchor: DVec2, unit: f64) {
        let scale = self
            .host
            .window()
            .map_or(2.0, |window| window.backingScaleFactor().max(1.0));
        let host = &self.host;
        // The view's points to its layer's, whichever way the layer's y goes.
        let to_layer = |frame: CGRect| host.convertRectToLayer(frame);
        self.dots
            .show(overhead, palette, anchor, unit, scale, to_layer);
    }

    /// Draws `shown` if anything changed since the last frame drawn; `Ok(true)`
    /// when it drew. `time` is the stage's clock.
    pub fn present(
        &mut self,
        shown: &Shown,
        quality: Quality,
        shift: (f64, f64),
        time: f32,
        tempo: Tempo,
    ) -> Result<bool, String> {
        let Some(frame) = &shown.frame else {
            return Ok(false);
        };
        let Some(window) = self.host.window() else {
            return Ok(false);
        };
        let scale = window.backingScaleFactor().max(1.0);
        let bounds = self.host.bounds().size;
        let pixels = (
            (bounds.width * scale).round().max(1.0) as usize,
            (bounds.height * scale).round().max(1.0) as usize,
        );
        // Asleep it only breathes: the light jelly (Battery's two samples, no
        // thickness pass) is plenty for that, and costs far less all night.
        let quality = if calm(&shown.scene) {
            Quality::Battery
        } else {
            quality
        };
        let look = Canvas {
            theme: theme_of(&self.host),
            quality,
            palette: shown.palette,
            recolor: shown.recolor,
            shift,
            pixels,
        };
        if !self.pacer.should_draw(
            frame,
            &look,
            time,
            self.renderer.has_particles(),
            calm(&shown.scene),
            tempo,
        ) {
            return Ok(false);
        }
        if self.in_flight.load(Ordering::Acquire) >= MAX_IN_FLIGHT {
            // The GPU is behind: skip this tick; the pacer still holds the
            // last frame drawn, so the next tick draws.
            return Ok(false);
        }
        if (self.layer.contentsScale() - scale).abs() > 1e-6 {
            self.layer.setContentsScale(scale);
        }
        let size = CGSize::new(pixels.0 as f64, pixels.1 as f64);
        let current = self.layer.drawableSize();
        if current.width != size.width || current.height != size.height {
            self.layer.setDrawableSize(size);
        }
        let Some(drawable) = self.layer.nextDrawable() else {
            // None free in time: try again on the next tick.
            self.pacer.reset();
            return Ok(false);
        };
        let command_buffer = self
            .queue
            .commandBuffer()
            .ok_or("no Metal command buffer")?;
        self.renderer
            .set_offset(Vec2::new(shift.0 as f32, shift.1 as f32));
        let settings = RenderSettings {
            theme: look.theme,
            quality,
            size: shown.scene.size,
            time,
            palette: shown.palette,
            recolor: shown.recolor,
        };
        match shown.toy_window {
            Some((w, h)) => self.renderer.draw_toys(
                &command_buffer,
                &drawable.texture(),
                frame,
                &settings,
                Vec2::new(w as f32, h as f32),
            )?,
            None => self
                .renderer
                .draw(&command_buffer, &drawable.texture(), frame, &settings)?,
        }
        if matches!(self.readback, Some(Readback::Asked)) {
            self.copy_back(&command_buffer, &drawable.texture())?;
        }
        if let Some(stats) = &self.stats {
            count_presented(&drawable, stats);
        }
        self.committed += 1;
        let number = self.committed;
        let settled = Arc::clone(&self.settled);
        let reached = RcBlock::new(
            move |_: std::ptr::NonNull<ProtocolObject<dyn MTLDrawable>>| {
                settled.fetch_max(number, Ordering::AcqRel);
            },
        );
        // SAFETY: Metal copies the block and calls it once, on its thread,
        // when the drawable is on screen or dropped for a newer one.
        unsafe { drawable.addPresentedHandler(RcBlock::as_ptr(&reached)) };
        command_buffer.presentDrawable(ProtocolObject::from_ref(&*drawable));
        let in_flight = Arc::clone(&self.in_flight);
        let stats = self.stats.clone();
        // Called on a Metal thread when the GPU is done with the frame.
        let done = RcBlock::new(
            move |buffer: std::ptr::NonNull<ProtocolObject<dyn MTLCommandBuffer>>| {
                in_flight.fetch_sub(1, Ordering::AcqRel);
                if let Some(stats) = &stats {
                    // SAFETY: Metal passes the command buffer that completed.
                    let buffer = unsafe { buffer.as_ref() };
                    let seconds = (buffer.GPUEndTime() - buffer.GPUStartTime()).max(0.0);
                    stats.finished.fetch_add(1, Ordering::Relaxed);
                    stats
                        .gpu_ns
                        .fetch_add((seconds * 1e9) as u64, Ordering::Relaxed);
                }
            },
        );
        self.in_flight.fetch_add(1, Ordering::AcqRel);
        // SAFETY: the block lives as long as Metal holds it (it copies it).
        unsafe { command_buffer.addCompletedHandler(RcBlock::as_ptr(&done)) };
        command_buffer.commit();
        if let Some(stats) = &self.stats {
            stats.drawn.fetch_add(1, Ordering::Relaxed);
        }
        self.pacer.drew(frame, &look, time);
        Ok(true)
    }

    /// Copies `texture` (the drawable, drawn) into a buffer the CPU reads,
    /// once its drawables are readable; else it waits for the next frame.
    fn copy_back(
        &mut self,
        command_buffer: &Retained<ProtocolObject<dyn MTLCommandBuffer>>,
        texture: &ProtocolObject<dyn MTLTexture>,
    ) -> Result<(), String> {
        if texture.isFramebufferOnly() {
            self.pacer.reset();
            return Ok(());
        }
        let (width, height) = (texture.width(), texture.height());
        let buffer = self
            .renderer
            .device()
            .newBufferWithLength_options(width * height * 4, MTLResourceOptions::StorageModeShared)
            .ok_or("no buffer to read the frame back")?;
        let blit = command_buffer
            .blitCommandEncoder()
            .ok_or("could not start a blit pass")?;
        // SAFETY: the buffer holds the whole texture, 4 bytes a pixel; both
        // stay alive (retained here) until the command buffer is done.
        unsafe {
            blit.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(
                texture,
                0,
                0,
                MTLOrigin { x: 0, y: 0, z: 0 },
                MTLSize {
                    width,
                    height,
                    depth: 1,
                },
                &buffer,
                0,
                width * 4,
                width * height * 4,
            );
        }
        blit.endEncoding();
        self.readback = Some(Readback::Copying {
            // This frame is counted once committed, just after.
            drawn: self
                .stats
                .as_ref()
                .map(|stats| stats.drawn.load(Ordering::Relaxed) + 1),
            buffer,
            command_buffer: command_buffer.clone(),
            width,
            height,
        });
        Ok(())
    }

    /// How many frames it committed so far.
    pub fn committed(&self) -> u64 {
        self.committed
    }

    /// The last frame (as [`LiveView::committed`] counts) whose drawable
    /// reached the screen or was let go for a newer one: once it is past a
    /// mark, the layer no longer shows anything drawn before that mark.
    pub fn settled(&self) -> u64 {
        self.settled.load(Ordering::Acquire)
    }

    /// Forgets what it drew: the next call draws, whatever changed.
    pub fn forget(&mut self) {
        self.pacer.reset();
    }

    /// Takes the layer out of its window (back to the placeholder).
    pub fn remove(&self) {
        self.host.removeFromSuperview();
    }
}

/// What `examples/jelly_live_check.rs` asks of the real window; the app
/// itself never counts nor reads back.
#[allow(dead_code)]
impl LiveView {
    /// Counts the frames drawn from now on into `stats` (`None` stops).
    pub fn count_frames(&mut self, stats: Option<Arc<FrameStats>>) {
        self.stats = stats;
    }

    /// Reads back the next frame drawn, as it goes on screen (see
    /// [`LiveView::take_capture`]): the layer's drawables are made readable
    /// until then, and the next tick draws whatever changed.
    pub fn capture_next(&mut self) {
        self.layer.setFramebufferOnly(false);
        self.readback = Some(Readback::Asked);
        self.pacer.reset();
    }

    /// The frame [`LiveView::capture_next`] asked for, once the GPU drew it.
    pub fn take_capture(&mut self) -> Option<Capture> {
        let Some(Readback::Copying {
            drawn,
            command_buffer,
            buffer,
            width,
            height,
        }) = &self.readback
        else {
            return None;
        };
        if command_buffer.status() != MTLCommandBufferStatus::Completed {
            return None;
        }
        let len = width * height * 4;
        // SAFETY: the buffer holds `len` bytes, written by the GPU, done.
        let bytes = unsafe { std::slice::from_raw_parts(buffer.contents().as_ptr().cast(), len) };
        let capture = Capture {
            drawn: *drawn,
            width: *width,
            height: *height,
            bgra: bytes.to_vec(),
        };
        self.readback = None;
        self.layer.setFramebufferOnly(true);
        Some(capture)
    }
}

/// Counts `drawable` into `stats` once it is on screen, or skipped.
fn count_presented(drawable: &ProtocolObject<dyn CAMetalDrawable>, stats: &Arc<FrameStats>) {
    let stats = Arc::clone(stats);
    let presented = RcBlock::new(
        move |drawable: std::ptr::NonNull<ProtocolObject<dyn MTLDrawable>>| {
            // SAFETY: Metal passes the drawable that was presented.
            let at = unsafe { drawable.as_ref() }.presentedTime();
            if at > 0.0 {
                stats.presented.fetch_add(1, Ordering::Relaxed);
                let _ = stats.first_presented.compare_exchange(
                    0,
                    at.to_bits(),
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                );
            } else {
                stats.skipped.fetch_add(1, Ordering::Relaxed);
            }
        },
    );
    // SAFETY: Metal copies the block and calls it once, on its thread.
    unsafe { drawable.addPresentedHandler(RcBlock::as_ptr(&presented)) };
}

/// The macOS appearance `view` is drawn in, as the renderer's theme.
fn theme_of(view: &NSView) -> Theme {
    // SAFETY: AppKit's appearance-name constants are immutable statics.
    let (aqua, dark) = unsafe { (NSAppearanceNameAqua, NSAppearanceNameDarkAqua) };
    let names = NSArray::from_slice(&[aqua, dark]);
    match view
        .effectiveAppearance()
        .bestMatchFromAppearancesWithNames(&names)
    {
        Some(name) if &*name == dark => Theme::Dark,
        _ => Theme::Light,
    }
}

/// What one window draws of the creature.
#[derive(Clone, Debug)]
pub struct Shown {
    pub scene: CreatureScene,
    pub frame: Option<CreatureFrame>,
    /// The pebble over its head (`…`, `!`, z's, hearts), as the creature shows it.
    pub overhead: Overhead,
    /// A glance at what a module noticed, shown over its head while the
    /// creature itself has nothing there.
    pub badge: Option<Rc<Badge>>,
    pub palette: Palette,
    /// A theme change under way.
    pub recolor: Option<Recolor>,
    /// A toy's own window this big (points), not the creature's: the frame
    /// holds only toys (`Renderer::draw_toys`).
    pub toy_window: Option<(f64, f64)>,
    /// Where its antenna's loop and hands are, which swing out of the
    /// footprint's still boxes: the pointer hits them too.
    pub reach: Reach,
    /// Where it holds what it was given (`ui::held`), if it has a point
    /// for that.
    pub grip: Option<Grip>,
}

type Rgb = (f64, f64, f64);

fn rgb(color: [u8; 3]) -> Rgb {
    let channel = |c: u8| f64::from(c) / 255.0;
    (channel(color[0]), channel(color[1]), channel(color[2]))
}

/// docs/creature.md: the fixed colours; the rest come from the palette.
const INK: Rgb = (
    0x17 as f64 / 255.0,
    0x14 as f64 / 255.0,
    0x2B as f64 / 255.0,
);
const CREAM: Rgb = (1.0, 0xF7 as f64 / 255.0, 0xEC as f64 / 255.0);
const SHADOW: Rgb = (
    0x1A as f64 / 255.0,
    0x18 as f64 / 255.0,
    0x30 as f64 / 255.0,
);

/// The right half of the body's outline, (x, z) in meters: the gumdrop of
/// the second art review (docs/creature.md, `tools/blender/jelly_spec.py`).
const OUTLINE: [(f64, f64); 18] = [
    (0.000, 0.767),
    (0.044, 0.764),
    (0.075, 0.757),
    (0.117, 0.740),
    (0.155, 0.715),
    (0.183, 0.690),
    (0.209, 0.660),
    (0.236, 0.620),
    (0.266, 0.560),
    (0.288, 0.500),
    (0.303, 0.440),
    (0.313, 0.380),
    (0.320, 0.300),
    (0.322, 0.230),
    (0.310, 0.130),
    (0.262, 0.090),
    (0.120, 0.083),
    (0.000, 0.083),
];
/// The eyes' centre height and the mouth's, meters (the art review's).
const EYE_Z: f64 = 0.600;
const EYE_X: f64 = 0.098;
const MOUTH_Z: f64 = 0.518;
/// The freckles' ring around the hole's centre.
const FRECKLE_RING: f64 = 0.184;
const HOLE: (f64, f64, f64) = (0.0, 0.310, 0.125);

/// Draws `shown` on `ctx`, a flipped view `height` points tall whose window
/// has `footprint`, the creature drawn `shift` (points, screen directions)
/// off the window's corner.
pub fn draw(ctx: &CGContext, shown: &Shown, footprint: &Footprint, height: f64, shift: (f64, f64)) {
    let cg = Some(ctx);
    let scene = &shown.scene;
    let ppm = footprint.points_per_meter;
    CGContext::save_g_state(cg);
    // Window points, y up, then creature meters from the origin.
    CGContext::translate_ctm(cg, shift.0, height - shift.1);
    CGContext::scale_ctm(cg, 1.0, -1.0);
    CGContext::translate_ctm(cg, footprint.origin.x, footprint.origin.y);
    CGContext::scale_ctm(cg, ppm, ppm);

    shadow(ctx, f64::from(scene.position.y) / ppm);
    let pivot = footprint.roll_radius / ppm;
    CGContext::translate_ctm(cg, 0.0, pivot);
    CGContext::rotate_ctm(cg, f64::from(scene.roll) + swing(scene));
    CGContext::translate_ctm(cg, 0.0, -pivot);
    let (sx, sy) = squash(scene);
    // A turn narrows it a little on the way through 0.
    let turn = 0.85 + 0.15 * f64::from(scene.facing.abs());
    CGContext::scale_ctm(cg, sx * turn, sy);

    let palette = &shown.palette;
    limbs(ctx, palette);
    body(ctx, palette);
    face(ctx, scene, shown.frame.as_ref(), palette);
    CGContext::restore_g_state(cg);

    CGContext::save_g_state(cg);
    CGContext::translate_ctm(cg, shift.0, height - shift.1);
    CGContext::scale_ctm(cg, 1.0, -1.0);
    let facing_right = scene.facing >= 0.0;
    bubble(
        ctx,
        shown.overhead,
        shown.badge.as_deref(),
        footprint.facing(footprint.chat, facing_right),
        footprint.unit,
        &shown.palette,
    );
    CGContext::restore_g_state(cg);
}

/// Draws only the creature's overhead pebble of `shown` over the creature's head, as
/// [`draw`] does: what the Metal path leaves to Core Graphics.
pub fn draw_bubble(
    ctx: &CGContext,
    shown: &Shown,
    footprint: &Footprint,
    height: f64,
    shift: (f64, f64),
) {
    let cg = Some(ctx);
    CGContext::save_g_state(cg);
    CGContext::translate_ctm(cg, shift.0, height - shift.1);
    CGContext::scale_ctm(cg, 1.0, -1.0);
    bubble(
        ctx,
        shown.overhead,
        shown.badge.as_deref(),
        footprint.facing(footprint.chat, shown.scene.facing >= 0.0),
        footprint.unit,
        &shown.palette,
    );
    CGContext::restore_g_state(cg);
}

/// The held creature hangs from its hole and swings.
fn swing(scene: &CreatureScene) -> f64 {
    scene.held.map_or(0.0, |held| f64::from(held.swing))
}

/// Volume-preserving stretch: up when falling or held, a breath otherwise.
fn squash(scene: &CreatureScene) -> (f64, f64) {
    let breath = 1.0 + 0.012 * (f64::from(scene.activity_time) * TAU / 3.0).sin();
    let stretch = match scene.activity {
        SceneActivity::Falling => 1.08,
        SceneActivity::Held => 1.05,
        SceneActivity::Sleeping => 0.96,
        _ => breath,
    } - 0.04 * f64::from(scene.petting);
    (1.0 / stretch.sqrt(), stretch)
}

fn fill(ctx: &CGContext, (r, g, b): Rgb, a: f64) {
    CGContext::set_rgb_fill_color(Some(ctx), r, g, b, a);
}

fn ellipse(ctx: &CGContext, x: f64, y: f64, rx: f64, ry: f64) {
    let corner = CGPoint::new(x - rx, y - ry);
    let bounds = CGRect::new(corner, CGSize::new(rx + rx, ry + ry));
    CGContext::add_ellipse_in_rect(Some(ctx), bounds);
}

fn shadow(ctx: &CGContext, height: f64) {
    let cg = Some(ctx);
    let scale = 1.0 / (1.0 + height.max(0.0) / 0.30);
    fill(ctx, SHADOW, 0.30 * (-height.max(0.0) / 0.40).exp());
    CGContext::begin_path(cg);
    ellipse(ctx, 0.0, 0.0, 0.28 * scale, 0.02 * scale);
    CGContext::fill_path(cg);
}

fn line(ctx: &CGContext, (r, g, b): Rgb, width: f64, points: &[(f64, f64)]) {
    let cg = Some(ctx);
    CGContext::set_rgb_stroke_color(cg, r, g, b, 1.0);
    CGContext::set_line_width(cg, width);
    CGContext::set_line_cap(cg, CGLineCap::Round);
    CGContext::begin_path(cg);
    for (i, &(x, y)) in points.iter().enumerate() {
        if i == 0 {
            CGContext::move_to_point(cg, x, y);
        } else {
            CGContext::add_line_to_point(cg, x, y);
        }
    }
    CGContext::stroke_path(cg);
}

/// Feet, nubs and the antenna, behind the body.
fn limbs(ctx: &CGContext, palette: &Palette) {
    let cg = Some(ctx);
    let (body, feet, loop_) = (rgb(palette.body), rgb(palette.feet), rgb(palette.loop_));
    for side in [-1.0_f64, 1.0] {
        line(
            ctx,
            body,
            0.062,
            &[(side * 0.270, 0.345), (side * 0.330, 0.295)],
        );
        line(
            ctx,
            feet,
            0.062,
            &[(side * 0.335, 0.290), (side * 0.372, 0.255)],
        );
        fill(ctx, feet, 1.0);
        CGContext::begin_path(cg);
        ellipse(ctx, side * 0.165, 0.045, 0.0585, 0.045);
        CGContext::fill_path(cg);
    }
    line(
        ctx,
        body,
        0.026,
        &[(0.0, 0.745), (0.0, 0.800), (-0.005, 0.855), (0.0, 0.896)],
    );
    CGContext::set_rgb_stroke_color(cg, loop_.0, loop_.1, loop_.2, 1.0);
    CGContext::set_line_width(cg, 0.024);
    CGContext::begin_path(cg);
    CGContext::add_arc(cg, 0.0, 0.948, 0.040, 0.0, TAU, 0);
    CGContext::stroke_path(cg);
}

/// A closed Catmull-Rom curve through the outline, mirrored for the left.
fn outline() -> Vec<(f64, f64)> {
    let mut points: Vec<(f64, f64)> = OUTLINE.to_vec();
    points.extend(
        OUTLINE
            .iter()
            .rev()
            .skip(1)
            .take(OUTLINE.len() - 2)
            .map(|&(x, z)| (-x, z)),
    );
    let n = points.len();
    let mut out = Vec::with_capacity(n * 6);
    for i in 0..n {
        let p = |k: usize| points[(i + k + n - 1) % n];
        let (p0, p1, p2, p3) = (p(0), p(1), p(2), p(3));
        for step in 0..6 {
            let t = step as f64 / 6.0;
            let (t2, t3) = (t * t, t * t * t);
            let at = |a: f64, b: f64, c: f64, d: f64| {
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                    + (3.0 * b - a - 3.0 * c + d) * t3)
            };
            out.push((at(p0.0, p1.0, p2.0, p3.0), at(p0.1, p1.1, p2.1, p3.1)));
        }
    }
    out
}

fn body(ctx: &CGContext, palette: &Palette) {
    let cg = Some(ctx);
    CGContext::begin_path(cg);
    for (i, &(x, y)) in outline().iter().enumerate() {
        if i == 0 {
            CGContext::move_to_point(cg, x, y);
        } else {
            CGContext::add_line_to_point(cg, x, y);
        }
    }
    CGContext::close_path(cg);
    let (hx, hy, r) = HOLE;
    ellipse(ctx, hx, hy, r, r);
    fill(ctx, rgb(palette.body), 1.0);
    // The hole is a real hole: the desktop shows through.
    CGContext::eo_fill_path(cg);

    // The peach lining ring around the window, then the freckle rivets.
    CGContext::begin_path(cg);
    ellipse(ctx, hx, hy, r + 0.028, r + 0.028);
    ellipse(ctx, hx, hy, r, r);
    fill(ctx, rgb(palette.lining), 1.0);
    CGContext::eo_fill_path(cg);
    fill(ctx, rgb(palette.freckle), 1.0);
    // A horseshoe open at the top, from 57 deg round to 123 deg.
    for i in 0..10 {
        let angle = (57.0 - f64::from(i) * 294.0 / 9.0).to_radians();
        CGContext::begin_path(cg);
        ellipse(
            ctx,
            hx + FRECKLE_RING * angle.cos(),
            hy + FRECKLE_RING * angle.sin(),
            0.012,
            0.012,
        );
        CGContext::fill_path(cg);
    }
}

/// The eyes and mouth: from the animator's face when there is one, else
/// shut while asleep and looking toward the pointer.
fn face(ctx: &CGContext, scene: &CreatureScene, frame: Option<&CreatureFrame>, palette: &Palette) {
    let cg = Some(ctx);
    let shut = |lid: &crate::creature::face::Lid| lid.shape == EyeShape::Closed || lid.upper > 0.9;
    let asleep = match frame {
        Some(frame) => shut(&frame.face.lid_left) && shut(&frame.face.lid_right),
        None => scene.activity == SceneActivity::Sleeping,
    };
    let toward_pointer = scene.pointer.map_or(DVec2::ZERO, |p| {
        let p = DVec2::new(f64::from(p.x), f64::from(p.y) - EYE_Z * 150.0);
        if p.length() > 1.0 {
            p.normalize()
        } else {
            DVec2::ZERO
        }
    });
    let look = match frame {
        Some(frame) if frame.face.gaze != [0.0; 2] => {
            DVec2::new(f64::from(frame.face.gaze[0]), f64::from(frame.face.gaze[1]))
        }
        _ => toward_pointer,
    };
    for side in [-1.0_f64, 1.0] {
        let (x, y) = (side * EYE_X, EYE_Z);
        if asleep {
            line(
                ctx,
                INK,
                0.008,
                &[(x - 0.035, y), (x, y - 0.015), (x + 0.035, y)],
            );
            continue;
        }
        fill(ctx, CREAM, 1.0);
        CGContext::begin_path(cg);
        ellipse(ctx, x, y, 0.056, 0.070);
        CGContext::fill_path(cg);
        let (ix, iy) = (x + look.x * 0.012, y + look.y * 0.015);
        let iris = if side > 0.0 {
            palette.iris_left
        } else {
            palette.iris_right
        };
        fill(ctx, rgb(iris), 1.0);
        CGContext::begin_path(cg);
        ellipse(ctx, ix, iy, 0.042, 0.042);
        CGContext::fill_path(cg);
        fill(ctx, INK, 1.0);
        CGContext::begin_path(cg);
        ellipse(ctx, ix, iy, 0.022, 0.022);
        CGContext::fill_path(cg);
        fill(ctx, CREAM, 1.0);
        CGContext::begin_path(cg);
        ellipse(ctx, ix - 0.0125, iy + 0.019, 0.008, 0.008);
        CGContext::fill_path(cg);
        if scene.petting > 0.0 {
            fill(ctx, rgb(palette.cheek), 0.6 * f64::from(scene.petting));
            CGContext::begin_path(cg);
            ellipse(ctx, side * 0.135, 0.525, 0.030, 0.0175);
            CGContext::fill_path(cg);
        }
    }
    CGContext::set_rgb_stroke_color(cg, INK.0, INK.1, INK.2, 1.0);
    CGContext::set_line_width(cg, 0.008);
    CGContext::begin_path(cg);
    CGContext::add_arc(cg, 0.0, MOUTH_Z + 0.015, 0.022, PI * 1.15, PI * 1.85, 0);
    CGContext::stroke_path(cg);
}

/// The bubble over the head: "…" and `!` as the window's floating pebbles
/// (`terrarium::thought`), z's or hearts rising as they are; with none of
/// them, the glance's `badge` if there is one.
fn bubble(
    ctx: &CGContext,
    overhead: Overhead,
    badge: Option<&Badge>,
    anchor: DVec2,
    unit: f64,
    palette: &Palette,
) {
    let cg = Some(ctx);
    let dot = |x: f64, y: f64, r: f64| {
        CGContext::begin_path(cg);
        ellipse(
            ctx,
            anchor.x + x * unit,
            anchor.y + y * unit,
            r * unit,
            r * unit,
        );
        CGContext::fill_path(cg);
    };
    match overhead {
        Overhead::Nothing => {
            if let Some(badge) = badge {
                let palette = window_palette();
                let tip = CGPoint::new(anchor.x, anchor.y + 2.0);
                thought::draw_badge(ctx, badge, tip, &palette);
            }
        }
        Overhead::Working { dots } => thought(ctx, Thought::Dots(dots), anchor),
        Overhead::Alert => thought(ctx, Thought::Bang, anchor),
        Overhead::Sleep { frame: phase } => {
            fill(ctx, rgb(palette.freckle), 0.7);
            let rise = f64::from(phase % 8);
            dot(2.0, 2.0 + rise, 1.0);
        }
        Overhead::Hearts { frame: phase } => {
            fill(ctx, rgb(palette.cheek), 0.9);
            let rise = f64::from(phase % 8);
            dot(-3.0, 1.0 + rise, 1.2);
            dot(3.0, 4.0 + rise / 2.0, 1.0);
        }
    }
}

/// Whether `overhead` is drawn as a few dots near the anchor (z's, hearts,
/// or nothing at all), not as a thought bubble.
fn dots_only(overhead: Overhead) -> bool {
    matches!(
        overhead,
        Overhead::Nothing | Overhead::Sleep { .. } | Overhead::Hearts { .. }
    )
}

/// The box the dots of `old` and `new` can take over `anchor` (z's,
/// hearts, at any step), in the space `bubble` draws in (y up, the
/// window's points less its shift), as `(x, y, width, height)`: where the
/// dots layer goes. `None` when either is a thought bubble, whose size is
/// its text's.
pub fn pebble_area(
    old: Overhead,
    new: Overhead,
    anchor: DVec2,
    unit: f64,
) -> Option<(f64, f64, f64, f64)> {
    if !dots_only(old) || !dots_only(new) {
        return None;
    }
    // The dots of `bubble`: x from -3 - 1.2 to 3 + 1.2 units, y from
    // 1 - 1.2 to 2 + 7 + 1 units, plus a point for the antialiasing.
    let (left, right) = (-4.2 * unit - 1.0, 4.2 * unit + 1.0);
    let (bottom, top) = (-0.2 * unit - 1.0, 10.0 * unit + 1.0);
    Some((
        anchor.x + left,
        anchor.y + bottom,
        right - left,
        top - bottom,
    ))
}

/// Whether the view draws `overhead` (with the glance `badge`) itself
/// over a Metal drawing: a thought bubble or a badge, yes; z's and hearts
/// are the dots layer's (see [`LiveView::show_dots`]).
pub fn draws_dots(overhead: Overhead, badge: bool) -> bool {
    badge || !dots_only(overhead)
}

/// What a picture of the dots depends on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct DotsLook {
    overhead: Overhead,
    palette: Palette,
    unit: f64,
    scale: f64,
}

/// The z's and hearts over the creature's head, on a layer of their own
/// over the Metal drawing. A step of them swaps a small picture, kept
/// for the next time: drawn by the view, each step (every 0.4 s, all
/// night while it sleeps) would redraw the whole window through AppKit's
/// display cycle, which costs more than the creature's own frame.
struct Dots {
    layer: Retained<CALayer>,
    /// What the layer shows now, and where.
    shown: Option<(DotsLook, CGRect)>,
    /// The pictures drawn so far (8 steps of z's, 8 of hearts).
    pictures: Vec<(DotsLook, CFRetained<CGImage>)>,
}

/// More pictures than z's and hearts need: a theme or a size changed.
const MOST_PICTURES: usize = 32;

impl Dots {
    fn new(over: &CALayer) -> Self {
        let layer = CALayer::new();
        layer.setHidden(true);
        quietly(|| over.addSublayer(&layer));
        Self {
            layer,
            shown: None,
            pictures: Vec::new(),
        }
    }

    fn show(
        &mut self,
        overhead: Overhead,
        palette: &Palette,
        anchor: DVec2,
        unit: f64,
        scale: f64,
        to_layer: impl Fn(CGRect) -> CGRect,
    ) {
        let look = DotsLook {
            overhead,
            palette: *palette,
            unit,
            scale,
        };
        let area = (overhead != Overhead::Nothing)
            .then(|| pebble_area(overhead, overhead, DVec2::ZERO, unit))
            .flatten();
        let Some((x, y, width, height)) = area else {
            if self.shown.take().is_some() {
                quietly(|| self.layer.setHidden(true));
            }
            return;
        };
        // On whole pixels, so the picture is not resampled.
        let snap = |v: f64| (v * scale).round() / scale;
        let pixels = ((width * scale).ceil(), (height * scale).ceil());
        let frame = CGRect::new(
            CGPoint::new(snap(anchor.x + x), snap(anchor.y + y)),
            CGSize::new(pixels.0 / scale, pixels.1 / scale),
        );
        if self.shown == Some((look, frame)) {
            return;
        }
        let picture = match self.pictures.iter().find(|(kept, _)| *kept == look) {
            Some((_, picture)) => Some(picture.clone()),
            None => {
                let drawn = dots_picture(&look, (x, y), pixels);
                if let Some(picture) = &drawn {
                    if self.pictures.len() >= MOST_PICTURES {
                        self.pictures.clear();
                    }
                    self.pictures.push((look, picture.clone()));
                }
                drawn
            }
        };
        let Some(picture) = picture else {
            return;
        };
        let image: &CGImage = &picture;
        quietly(|| {
            // SAFETY: a CGImage is a valid layer contents.
            unsafe {
                self.layer
                    .setContents(Some(&*(image as *const CGImage).cast::<AnyObject>()));
            }
            self.layer.setContentsScale(scale);
            self.layer.setFrame(to_layer(frame));
            self.layer.setHidden(false);
        });
        self.shown = Some((look, frame));
    }
}

/// `change` with Core Animation's implicit animations off: the dots step,
/// they never fade or slide.
fn quietly(change: impl FnOnce()) {
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    change();
    CATransaction::commit();
}

/// The dots of `look` drawn by `bubble` into a picture of `pixels`, its
/// corner at `corner` in `bubble`'s space (the anchor at the origin).
fn dots_picture(
    look: &DotsLook,
    corner: (f64, f64),
    pixels: (f64, f64),
) -> Option<CFRetained<CGImage>> {
    let (mut data, width, height) = dots_bitmap(look, corner, pixels)?;
    let context = bitmap_context(&mut data, width, height)?;
    CGBitmapContextCreateImage(Some(&context))
}

/// A bitmap context over `data`, `width` x `height` premultiplied sRGB
/// pixels of 4 bytes (red first).
fn bitmap_context(data: &mut [u8], width: usize, height: usize) -> Option<CFRetained<CGContext>> {
    if data.len() < width * height * 4 {
        return None;
    }
    // SAFETY: an immutable constant Core Graphics exports.
    let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
    // SAFETY: `data` holds width x height pixels of 4 bytes and outlives
    // the context, which the callers drop first (an image copies it).
    unsafe {
        CGBitmapContextCreate(
            data.as_mut_ptr().cast(),
            width,
            height,
            8,
            width * 4,
            Some(&space),
            CGImageAlphaInfo::PremultipliedLast.0,
        )
    }
}

/// The pixels of [`dots_picture`], its first row the top one: the bytes,
/// the width and the height.
fn dots_bitmap(
    look: &DotsLook,
    corner: (f64, f64),
    pixels: (f64, f64),
) -> Option<(Vec<u8>, usize, usize)> {
    let (width, height) = (pixels.0.max(1.0) as usize, pixels.1.max(1.0) as usize);
    let mut data = vec![0_u8; width * height * 4];
    {
        let context = bitmap_context(&mut data, width, height)?;
        let cg = Some(&*context);
        // A bitmap's y goes up, as `bubble`'s does in the view.
        CGContext::scale_ctm(cg, look.scale, look.scale);
        CGContext::translate_ctm(cg, -corner.0, -corner.1);
        bubble(
            &context,
            look.overhead,
            None,
            DVec2::ZERO,
            look.unit,
            &look.palette,
        );
    }
    Some((data, width, height))
}

/// The windows' palette (the light one off the main thread).
fn window_palette() -> design_palette::Palette {
    MainThreadMarker::new().map_or_else(
        || design_palette::worn(Mode::Light),
        design_palette::current,
    )
}

/// `thought` in a bubble whose tail ends just over `anchor`, in the
/// window's palette (the light one off the main thread).
fn thought(ctx: &CGContext, thought: Thought, anchor: DVec2) {
    let palette = window_palette();
    let tip = CGPoint::new(anchor.x, anchor.y + 2.0);
    thought::draw(ctx, thought, tip, &palette);
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::creature::frame::{ParticleKind, ParticleSpawn};

    const FIXTURE: &[u8] = include_bytes!("../../tests/fixtures/mini_jelly.glb");

    #[test]
    fn the_renderer_compiles_off_the_main_thread_and_never_waits() {
        // Not sent yet: asked, it says so at once.
        let (sender, receiver) = mpsc::sync_channel(1);
        let mut gpu = Gpu::Compiling(receiver);
        assert!(matches!(gpu.share(), Share::Compiling));
        // The worker gave up: the placeholder for good.
        drop(sender);
        assert!(matches!(gpu.share(), Share::Unavailable));
        assert!(matches!(gpu.share(), Share::Unavailable));

        // The real compile, on its thread.
        let mut gpu = Gpu::Compiling(compile(CreatureAsset::from_glb(FIXTURE).unwrap()));
        let started = Instant::now();
        let ready = loop {
            match gpu.share() {
                Share::Compiling => {
                    assert!(started.elapsed().as_secs() < 30, "never compiled");
                    std::thread::yield_now();
                }
                Share::Ready(_) => break true,
                // No Metal device here (a CI runner): nothing to check.
                Share::Unavailable => break false,
            }
        };
        if ready {
            // Each window after gets its own share of it.
            assert!(matches!(gpu.share(), Share::Ready(_)));
        }
    }

    #[test]
    fn a_frame_copied_into_another_is_the_same() {
        let asset = CreatureAsset::from_glb(FIXTURE).unwrap();
        let mut animator = Animator::new(&asset);
        let mut into = animator.update(1.0 / 30.0, &CreatureScene::default());
        let scene = CreatureScene {
            activity: SceneActivity::Walking,
            ..CreatureScene::default()
        };
        let from = animator.update(0.5, &scene);
        copy_frame(&mut into, &from);
        assert_eq!(into, from);
    }

    fn frame() -> CreatureFrame {
        let asset = CreatureAsset::from_glb(FIXTURE).unwrap();
        Animator::new(&asset).update(1.0 / 30.0, &CreatureScene::default())
    }

    fn canvas(quality: Quality) -> Canvas {
        Canvas {
            theme: Theme::Light,
            quality,
            palette: Palette::default(),
            recolor: None,
            shift: (0.0, 0.0),
            pixels: (360, 450),
        }
    }

    #[test]
    fn low_power_mode_and_a_critically_hot_mac_take_the_light_jelly() {
        let power = |low_power, thermal| Power { low_power, thermal };
        let cool = power(false, Thermal::Cool);
        assert_eq!(quality_for(Quality::Effects, true, cool), Quality::Effects);
        let low = power(true, Thermal::Cool);
        assert_eq!(quality_for(Quality::Effects, true, low), Quality::Battery);
        // The switch off: Low Power Mode changes nothing.
        assert_eq!(quality_for(Quality::Effects, false, low), Quality::Effects);
        // Serious keeps the look (the pace is halved, `app::cadence`).
        let serious = power(false, Thermal::Serious);
        assert_eq!(
            quality_for(Quality::Effects, false, serious),
            Quality::Effects
        );
        let critical = power(false, Thermal::Critical);
        assert_eq!(
            quality_for(Quality::Effects, false, critical),
            Quality::Battery
        );
    }

    #[test]
    fn a_still_creature_is_drawn_once() {
        let (frame, look) = (frame(), canvas(Quality::Balanced));
        let mut pacer = Pacer::default();
        assert!(pacer.should_draw(&frame, &look, 0.0, false, false, Tempo::at(30.0)));
        pacer.drew(&frame, &look, 0.0);
        for tick in 1..60 {
            assert!(!pacer.should_draw(
                &frame,
                &look,
                tick as f32 / 30.0,
                false,
                false,
                Tempo::at(30.0)
            ));
        }
    }

    #[test]
    fn any_change_redraws() {
        let (frame, look) = (frame(), canvas(Quality::Balanced));
        let mut pacer = Pacer::default();
        pacer.drew(&frame, &look, 0.0);
        let dark = Canvas {
            theme: Theme::Dark,
            ..look
        };
        assert!(
            pacer.should_draw(&frame, &dark, 0.1, false, false, Tempo::at(30.0)),
            "theme"
        );
        let moved = Canvas {
            shift: (0.0, 3.0),
            ..look
        };
        assert!(
            pacer.should_draw(&frame, &moved, 0.1, false, false, Tempo::at(30.0)),
            "shift"
        );
        let retina = Canvas {
            pixels: (720, 900),
            ..look
        };
        assert!(
            pacer.should_draw(&frame, &retina, 0.1, false, false, Tempo::at(30.0)),
            "backing"
        );
        let mut breath = frame.clone();
        breath.skin[1] *= glam::Mat4::from_translation(glam::Vec3::Y * 0.001);
        assert!(
            pacer.should_draw(&breath, &look, 0.1, false, false, Tempo::at(30.0)),
            "pose"
        );
        let mut blink = frame.clone();
        blink.face.lid_left.upper = 0.5;
        assert!(
            pacer.should_draw(&blink, &look, 0.1, false, false, Tempo::at(30.0)),
            "face"
        );
        assert!(
            pacer.should_draw(&frame, &look, 0.1, true, false, Tempo::at(30.0)),
            "particles alive"
        );
        let mut spawn = frame.clone();
        spawn.particles.push(ParticleSpawn {
            kind: ParticleKind::Sparkle,
            position: glam::Vec3::ZERO,
            velocity: glam::Vec3::ZERO,
            size: 0.03,
            life: 0.4,
            seed: 1,
            glyph: None,
        });
        assert!(
            pacer.should_draw(&spawn, &look, 0.1, false, false, Tempo::at(30.0)),
            "spawn"
        );
        pacer.drew(&spawn, &look, 0.1);
        assert!(
            !pacer.should_draw(&frame, &look, 0.2, false, false, Tempo::at(30.0)),
            "a spawn is an event, not a change of picture"
        );
    }

    #[test]
    fn the_film_moves_at_the_quality_idle_rate() {
        let mut frame = frame();
        frame.film.coverage = 1.0;
        for quality in [Quality::Battery, Quality::Balanced, Quality::Effects] {
            let look = canvas(quality);
            let mut pacer = Pacer::default();
            let mut drawn = 0;
            for tick in 0..60 {
                let time = tick as f32 / 30.0;
                if pacer.should_draw(&frame, &look, time, false, false, Tempo::at(30.0)) {
                    pacer.drew(&frame, &look, time);
                    drawn += 1;
                }
            }
            let expected = (2.0 * quality.idle_fps()) as i32;
            assert!(
                (drawn - expected).abs() <= 2,
                "{quality:?}: {drawn} frames in 2 s, about {expected} expected"
            );
        }
    }

    #[test]
    fn a_timer_firing_early_or_late_keeps_the_rate() {
        // A 30 Hz tick fires a few milliseconds off: each rate
        // still draws on every tick due, and on none before.
        let jitter = [0.0, 0.004, -0.003, 0.006, -0.005, 0.002, -0.006, 0.005];
        let base = frame();
        for (quality, film, calm, expected) in [
            (Quality::Battery, false, false, 30i32),
            (Quality::Balanced, false, true, 30),
            (Quality::Battery, true, false, 12),
            (Quality::Balanced, true, false, 30),
            (Quality::Effects, true, false, 60),
        ] {
            let look = canvas(quality);
            let mut pacer = Pacer::default();
            let mut drawn = 0;
            // Still with the film's swirl, or moving (a new pose each tick).
            let mut still = base.clone();
            if film {
                still.film.coverage = 1.0;
            }
            for tick in 0..60 {
                let time = tick as f32 / 30.0 + jitter[tick % jitter.len()];
                let mut shown = still.clone();
                if !film {
                    shown.skin[1] *=
                        glam::Mat4::from_translation(glam::Vec3::Y * 0.004 * tick as f32);
                }
                if pacer.should_draw(&shown, &look, time, false, calm, Tempo::at(30.0)) {
                    pacer.drew(&shown, &look, time);
                    drawn += 1;
                }
            }
            assert_eq!(
                drawn, expected,
                "{quality:?} (film {film}, calm {calm}): {drawn} frames in 2 s"
            );
        }
    }

    /// Frames drawn over two seconds of ticks at `hz` (each fired a few
    /// milliseconds early or late), of a creature that moves (a new pose
    /// each tick) or stands still with `still` done to its frame.
    fn drawn_in_two_seconds(
        quality: Quality,
        hz: f32,
        tempo: Tempo,
        calm: bool,
        still: Option<fn(&mut CreatureFrame)>,
    ) -> i32 {
        let jitter = [0.0, 0.002, -0.0015, 0.003, -0.0025, 0.001, -0.003, 0.0025];
        let look = canvas(quality);
        let mut base = frame();
        if let Some(still) = still {
            still(&mut base);
        }
        let mut pacer = Pacer::default();
        let mut drawn = 0;
        for tick in 0..(2.0 * hz) as usize {
            let time = 100.0 + tick as f32 / hz + jitter[tick % jitter.len()];
            let mut shown = base.clone();
            if still.is_none() {
                shown.skin[1] *= glam::Mat4::from_translation(glam::Vec3::Y * 0.004 * tick as f32);
            }
            if pacer.should_draw(&shown, &look, time, false, calm, tempo) {
                pacer.drew(&shown, &look, time);
                drawn += 1;
            }
        }
        drawn
    }

    fn in_hand(hz: f32) -> Tempo {
        Tempo {
            hand: true,
            ..Tempo::at(hz)
        }
    }

    #[test]
    fn a_creature_in_the_hand_draws_on_every_tick_at_any_pace() {
        // 60 a second on most displays, 50 on some, and half of it on Saver
        // (30, 25), where the tick itself is halved: every tick draws.
        for hz in [60.0, 50.0, 72.0, 30.0, 25.0] {
            for quality in [Quality::Battery, Quality::Balanced, Quality::Effects] {
                let drawn = drawn_in_two_seconds(quality, hz, in_hand(hz), false, None);
                assert_eq!(drawn, (2.0 * hz) as i32, "{quality:?} at {hz} Hz");
            }
        }
    }

    #[test]
    fn moving_on_its_own_it_draws_each_tick_but_15_a_second_when_sparing() {
        // A walk, a reaction: every tick on Balanced and Effects.
        for hz in [60.0, 50.0, 72.0] {
            for quality in [Quality::Balanced, Quality::Effects] {
                let drawn = drawn_in_two_seconds(quality, hz, Tempo::at(hz), false, None);
                assert_eq!(drawn, (2.0 * hz) as i32, "{quality:?} at {hz} Hz");
            }
        }
        // On Saver, or on a hot Mac, the tick is halved (30, 25) and it
        // draws every other one.
        for hz in [30.0f32, 25.0] {
            let saver = drawn_in_two_seconds(Quality::Battery, hz, Tempo::at(hz), false, None);
            assert_eq!(saver, hz as i32, "Saver at {hz} Hz");
            let hot = Tempo {
                spare: true,
                ..Tempo::at(hz)
            };
            let drawn = drawn_in_two_seconds(Quality::Effects, hz, hot, false, None);
            assert_eq!(drawn, hz as i32, "hot at {hz} Hz");
            // In the hand, every tick all the same.
            let held = Tempo { hand: true, ..hot };
            let drawn = drawn_in_two_seconds(Quality::Effects, hz, held, false, None);
            assert_eq!(drawn, (2.0 * hz) as i32, "hot, in the hand, at {hz} Hz");
        }
    }

    #[test]
    fn at_rest_saver_draws_every_other_tick_and_the_others_each() {
        // Awake at rest the app ticks at half the fast pace (30, or 25).
        for hz in [30.0, 25.0] {
            let rest = Tempo::at(hz);
            let each = (2.0 * hz) as i32;
            assert_eq!(
                drawn_in_two_seconds(Quality::Battery, hz, rest, false, None),
                each / 2,
                "{hz} Hz"
            );
            for quality in [Quality::Balanced, Quality::Effects] {
                assert_eq!(
                    drawn_in_two_seconds(quality, hz, rest, false, None),
                    each,
                    "{quality:?} at {hz} Hz"
                );
            }
            // A hot Mac spares as Saver does, the look kept.
            let hot = Tempo {
                spare: true,
                ..rest
            };
            assert_eq!(
                drawn_in_two_seconds(Quality::Effects, hz, hot, false, None),
                each / 2,
                "hot at {hz} Hz"
            );
        }
    }

    #[test]
    fn the_shaders_keep_their_rates_in_whole_ticks_at_any_pace() {
        let film: fn(&mut CreatureFrame) = |frame| frame.film.coverage = 1.0;
        let chew: fn(&mut CreatureFrame) = |frame| frame.face.mouth = MouthShape::Chew;
        // (ticks a second, the quality, frames in two seconds): the nearest
        // whole number of ticks to each idle rate (30, 15, 6).
        for (hz, quality, expected) in [
            (30.0, Quality::Effects, 60),
            (30.0, Quality::Balanced, 30),
            (30.0, Quality::Battery, 12),
            (60.0, Quality::Effects, 60),
            (60.0, Quality::Balanced, 30),
            (60.0, Quality::Battery, 12),
            (50.0, Quality::Effects, 50),
            (50.0, Quality::Balanced, 34),
            (50.0, Quality::Battery, 13),
            (25.0, Quality::Effects, 50),
            (25.0, Quality::Balanced, 25),
            (25.0, Quality::Battery, 13),
        ] {
            let drawn = drawn_in_two_seconds(quality, hz, Tempo::at(hz), false, Some(film));
            assert_eq!(drawn, expected, "the film, {quality:?} at {hz} Hz");
        }
        // The mouth at work draws on every tick, whatever the pace.
        for hz in [60.0, 50.0, 30.0, 25.0] {
            for quality in [Quality::Battery, Quality::Effects] {
                let drawn = drawn_in_two_seconds(quality, hz, Tempo::at(hz), false, Some(chew));
                assert_eq!(drawn, (2.0 * hz) as i32, "the chew, {quality:?} at {hz} Hz");
            }
        }
    }

    #[test]
    fn asleep_it_draws_on_each_slow_tick() {
        // Asleep the app ticks 4 times a second, the light jelly drawn.
        let drawn = drawn_in_two_seconds(Quality::Battery, 4.0, Tempo::at(4.0), true, None);
        assert_eq!(drawn, 8);
    }

    #[test]
    fn two_ticks_come_together_draw_once() {
        // A late tick and the next one on its heels: one picture, not two
        // shown 1 ms apart.
        let (frame, look) = (frame(), canvas(Quality::Balanced));
        let mut pacer = Pacer::default();
        pacer.drew(&frame, &look, 1.0);
        let mut next = frame.clone();
        next.skin[1] *= glam::Mat4::from_translation(glam::Vec3::Y * 0.004);
        assert!(!pacer.should_draw(&next, &look, 1.001, false, false, in_hand(60.0)));
        assert!(pacer.should_draw(&next, &look, 1.0 + 1.0 / 60.0, false, false, in_hand(60.0)));
    }

    #[test]
    fn battery_draws_motion_at_15_fps() {
        let frame = frame();
        for (quality, expected) in [(Quality::Battery, 30i32), (Quality::Balanced, 60)] {
            let look = canvas(quality);
            let mut pacer = Pacer::default();
            let mut drawn = 0;
            for tick in 0..60 {
                // It walks: every tick is a new pose, 4 mm on.
                let mut breath = frame.clone();
                breath.skin[1] *= glam::Mat4::from_translation(glam::Vec3::Y * 0.004 * tick as f32);
                let time = tick as f32 / 30.0;
                if pacer.should_draw(&breath, &look, time, false, false, Tempo::at(30.0)) {
                    pacer.drew(&breath, &look, time);
                    drawn += 1;
                }
            }
            assert!(
                (drawn - expected).abs() <= 1,
                "{quality:?}: {drawn} frames in 2 s, {expected} expected"
            );
        }
        // Spawns are never held back: the renderer takes them as it draws.
        let look = canvas(Quality::Battery);
        let mut pacer = Pacer::default();
        pacer.drew(&frame, &look, 0.0);
        let mut spawn = frame.clone();
        spawn.particles.push(ParticleSpawn {
            kind: ParticleKind::Sparkle,
            position: glam::Vec3::ZERO,
            velocity: glam::Vec3::ZERO,
            size: 0.03,
            life: 0.4,
            seed: 1,
            glyph: None,
        });
        assert!(pacer.should_draw(&spawn, &look, 1.0 / 30.0, false, false, Tempo::at(30.0)));
    }

    /// Frames drawn by the real creature over `seconds` of `scene` at
    /// `quality`, at the 30 Hz tick of rest.
    fn real_draws(
        asset: &CreatureAsset,
        scene: CreatureScene,
        quality: Quality,
        seconds: u32,
    ) -> u32 {
        let mut animator = Animator::new(asset);
        let mut scene = scene;
        let look = canvas(quality);
        let mut pacer = Pacer::default();
        let mut frame = animator.update(1.0 / 30.0, &scene);
        let mut drawn = 0;
        for tick in 0..seconds * 30 {
            scene.tick += 1;
            scene.position.x += scene.velocity.x / 30.0;
            animator.update_into(1.0 / 30.0, &scene, &mut frame);
            let time = tick as f32 / 30.0;
            if pacer.should_draw(&frame, &look, time, false, calm(&scene), Tempo::at(30.0)) {
                pacer.drew(&frame, &look, time);
                drawn += 1;
            }
        }
        drawn
    }

    #[test]
    fn on_battery_the_real_creature_draws_far_less() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(crate::creature::asset::DEV_PATH);
        let Ok(asset) = CreatureAsset::load(&path) else {
            return;
        };
        let idle = CreatureScene::default();
        let walk = CreatureScene {
            activity: SceneActivity::Walking,
            velocity: glam::Vec2::new(40.0, 0.0),
            ..CreatureScene::default()
        };
        let asleep = CreatureScene {
            activity: SceneActivity::Sleeping,
            ..CreatureScene::default()
        };
        for (name, scene, most) in [
            ("idle", idle, 0.55),
            ("walk", walk, 0.55),
            ("asleep", asleep, 0.45),
        ] {
            let battery = real_draws(&asset, scene, Quality::Battery, 20);
            let balanced = real_draws(&asset, scene, Quality::Balanced, 20);
            let ratio = battery as f32 / balanced.max(1) as f32;
            assert!(
                ratio <= most,
                "{name}: Battery draws {battery} frames in 20 s, Balanced {balanced}"
            );
        }
    }

    #[test]
    fn asleep_it_draws_at_the_idle_rate() {
        let frame = frame();
        for quality in [Quality::Battery, Quality::Balanced, Quality::Effects] {
            let look = canvas(quality);
            let mut pacer = Pacer::default();
            let mut drawn = 0;
            for tick in 0..60 {
                // It breathes, z's float up: every tick is a new picture.
                let mut breath = frame.clone();
                breath.skin[1] *=
                    glam::Mat4::from_translation(glam::Vec3::Y * 0.0005 * tick as f32);
                let time = tick as f32 / 30.0;
                if pacer.should_draw(&breath, &look, time, true, true, Tempo::at(30.0)) {
                    pacer.drew(&breath, &look, time);
                    drawn += 1;
                }
            }
            let expected = (2.0 * quality.idle_fps().min(SPARE_FPS)) as i32;
            assert!(
                (drawn - expected).abs() <= 2,
                "{quality:?}: {drawn} frames in 2 s, about {expected} expected"
            );
        }
        let asleep = CreatureScene {
            activity: SceneActivity::Sleeping,
            ..CreatureScene::default()
        };
        assert!(calm(&asleep));
        assert!(!calm(&CreatureScene::default()));
    }

    #[test]
    fn each_kind_holds_things_its_own_way_read_from_its_asset() {
        use crate::creature::kind::KINDS;
        let styles = [
            ("jelly", Style::Belly),
            ("caillou", Style::Mitten),
            ("tiggy", Style::Jaws),
            ("melow", Style::Arm),
            ("sprig", Style::Leaves),
        ];
        assert_eq!(styles.len(), KINDS.len(), "a kind without its row here");
        for kind in KINDS {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(kind.dev_path());
            let Ok(asset) = CreatureAsset::load(&path) else {
                continue;
            };
            let grips = grips(&asset);
            let wanted = styles.iter().find(|(id, _)| *id == kind.id).map(|s| s.1);
            assert_eq!(Some(grips.style), wanted, "{}", kind.id);
            let footprint = kind.footprint(1.0);
            let mut animator = Animator::new(&asset);
            let frame = animator.update(1.0 / 30.0, &CreatureScene::default());
            let right = grip_of(&frame, &grips, true).expect("a point to hold at");
            let left = grip_of(&frame, &grips, false).expect("a point to hold at");
            // On its body, over the floor.
            assert!(
                right.at.y > 0.0 && right.at.y < footprint.window.y,
                "{}: {right:?}",
                kind.id
            );
            match grips.style {
                // One point in its middle, whichever way it faces.
                Style::Belly | Style::Leaves => {
                    assert!(right.at.distance(left.at) < 1e-6, "{}", kind.id);
                    assert_eq!(right.catch, None);
                }
                // In its jaws, batted first with the paw that leads.
                Style::Jaws => {
                    assert!(right.at.distance(left.at) < 1e-6, "{}", kind.id);
                    let (paw, other) = (right.catch.unwrap(), left.catch.unwrap());
                    assert!((paw.x - other.x).abs() > 10.0, "{}", kind.id);
                }
                // The other hand when it faces the other way.
                Style::Hand | Style::Mitten => {
                    assert!((right.at.x - left.at.x).abs() > 10.0, "{}", kind.id);
                    assert_eq!(right.catch, None);
                }
                // Caught with the hand that leads, held under the other arm.
                Style::Arm => {
                    let caught = right.catch.expect("the hand that catches");
                    assert!((caught.x - right.at.x).abs() > 10.0, "{}", kind.id);
                    assert!(caught.distance(left.at) < 1e-6, "{}", kind.id);
                }
            }
        }
        // A creature with hands and nothing else holds in its hand; one
        // with no point at all at its footprint's carry point (`held::rest`).
        assert_eq!(Grips::NONE.style, Style::Hand);
    }

    #[test]
    fn the_pointer_reaches_the_loop_and_hands_where_they_swing() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(crate::creature::asset::DEV_PATH);
        let Ok(asset) = CreatureAsset::load(&path) else {
            return;
        };
        let spots = spots(&asset);
        assert!(spots.iter().all(Option::is_some), "{spots:?}");
        let footprint = Footprint::jelly(1.0);
        let ppm = footprint.points_per_meter;
        let mid = footprint.origin.x;
        let mut animator = Animator::new(&asset);
        // At rest: the sockets where docs/creature.md puts them.
        let rest = animator.update(1.0 / 30.0, &CreatureScene::default());
        let reach = reach_of(&rest, &spots);
        let (centre, radius) = reach[0].unwrap();
        assert!((centre.x - mid).abs() < 0.03 * ppm, "loop at {centre}");
        assert!(
            (centre.y - 0.948 * ppm).abs() < 0.05 * ppm,
            "loop at {centre}"
        );
        assert!((radius - 0.075 * ppm).abs() < 1e-3);
        let (stem, _) = reach[3].unwrap();
        assert!((stem.x - mid).abs() < 0.03 * ppm, "stem at {stem}");
        assert!(stem.y > 0.77 * ppm && stem.y < centre.y, "stem at {stem}");
        let (foot, _) = reach[4].unwrap();
        assert!((foot.x - mid).abs() < 0.03 * ppm, "stem's foot at {foot}");
        assert!(
            foot.y > 0.74 * ppm && foot.y < stem.y,
            "stem's foot at {foot}"
        );
        for (hand, side) in [(reach[1], 1.0), (reach[2], -1.0)] {
            let (centre, _) = hand.unwrap();
            assert!(
                (centre.x - (mid + side * 0.372 * ppm)).abs() < 0.05 * ppm,
                "hand at {centre}"
            );
        }
        // Walking, the loop trails and wags: the pointer on it hits it
        // wherever it is, and it stays over the head.
        let mut scene = CreatureScene {
            activity: SceneActivity::Walking,
            velocity: glam::Vec2::new(40.0, 0.0),
            ..CreatureScene::default()
        };
        let mut frame = rest;
        let mut widest = 0.0f64;
        for _ in 0..90 {
            scene.tick += 1;
            scene.activity_time += 1.0 / 30.0;
            animator.update_into(1.0 / 30.0, &scene, &mut frame);
            let reach = reach_of(&frame, &spots);
            let (centre, _) = reach[0].unwrap();
            assert!(reaches(&reach, centre));
            assert!(
                (0.8 * ppm..1.15 * ppm).contains(&centre.y),
                "loop at {centre}"
            );
            widest = widest.max((centre.x - mid).abs());
        }
        assert!(widest < 0.35 * ppm, "the loop {widest} pt off the middle");
        assert!(
            !reaches(&reach, DVec2::new(mid, 0.4 * ppm)),
            "nothing reaches the belly"
        );
    }

    #[test]
    fn the_clock_starts_over_without_the_film() {
        assert!(!clock_wraps(10.0, false));
        assert!(!clock_wraps(CLOCK_WRAP + 1.0, true), "the swirl would jump");
        assert!(clock_wraps(CLOCK_WRAP + 1.0, false));
        assert!(clock_wraps(CLOCK_HARD_WRAP, true));
    }

    #[test]
    fn a_wrapped_clock_redraws() {
        let mut frame = frame();
        frame.film.coverage = 1.0;
        let look = canvas(Quality::Battery);
        let mut pacer = Pacer::default();
        pacer.drew(&frame, &look, 3599.9);
        assert!(pacer.should_draw(&frame, &look, 0.05, false, false, Tempo::at(30.0)));
    }

    #[test]
    fn the_dots_layer_holds_every_step_of_the_dots() {
        let anchor = DVec2::new(80.0, 120.0);
        let unit = 3.0;
        let (x, y, width, height) = pebble_area(
            Overhead::Sleep { frame: 2 },
            Overhead::Sleep { frame: 3 },
            anchor,
            unit,
        )
        .expect("z's are dots");
        // Every dot of z's and hearts, at any step, is inside.
        for overhead in
            (0..8).flat_map(|frame| [Overhead::Sleep { frame }, Overhead::Hearts { frame }])
        {
            let dots: &[(f64, f64, f64)] = match overhead {
                Overhead::Sleep { frame } => &[(2.0, 2.0 + f64::from(frame), 1.0)],
                Overhead::Hearts { frame } => &[
                    (-3.0, 1.0 + f64::from(frame), 1.2),
                    (3.0, 4.0 + f64::from(frame) / 2.0, 1.0),
                ],
                _ => unreachable!(),
            };
            for &(dx, dy, r) in dots {
                let (cx, cy) = (anchor.x + dx * unit, anchor.y + dy * unit);
                assert!(
                    cx - r * unit >= x && cx + r * unit <= x + width,
                    "{overhead:?}"
                );
                assert!(
                    cy - r * unit >= y && cy + r * unit <= y + height,
                    "{overhead:?}"
                );
            }
        }
        // A few points, not the window.
        assert!(width < 30.0 && height < 36.0, "{width} x {height}");
        // From nothing, or back to it, too.
        assert!(
            pebble_area(
                Overhead::Nothing,
                Overhead::Sleep { frame: 0 },
                anchor,
                unit
            )
            .is_some()
        );
        // A thought bubble's size is its text's: the whole view.
        assert_eq!(
            pebble_area(Overhead::Sleep { frame: 0 }, Overhead::Alert, anchor, unit),
            None
        );
        assert_eq!(
            pebble_area(
                Overhead::Working { dots: 1 },
                Overhead::Nothing,
                anchor,
                unit
            ),
            None
        );
    }

    #[test]
    fn the_dots_layer_shows_the_z_where_the_view_drew_it() {
        let unit = 3.0;
        let scale = 2.0;
        for frame in [0, 3, 7] {
            let look = DotsLook {
                overhead: Overhead::Sleep { frame },
                palette: crate::creature::kind::JELLY.variants[0].palette,
                unit,
                scale,
            };
            let (x, y, width, height) =
                pebble_area(look.overhead, look.overhead, DVec2::ZERO, unit).unwrap();
            let pixels = ((width * scale).ceil(), (height * scale).ceil());
            let (data, w, h) = dots_bitmap(&look, (x, y), pixels).expect("a bitmap");
            // The centre of what was drawn, in `bubble`'s space (y up).
            let (mut sum, mut at) = (0.0, DVec2::ZERO);
            for row in 0..h {
                for column in 0..w {
                    let alpha = f64::from(data[(row * w + column) * 4 + 3]);
                    sum += alpha;
                    at += alpha
                        * DVec2::new(
                            x + (column as f64 + 0.5) / scale,
                            y + (h - row) as f64 / scale - 0.5 / scale,
                        );
                }
            }
            assert!(sum > 0.0, "the z at step {frame} is drawn");
            let centre = at / sum;
            // `bubble`: a dot of a unit at (2, 2 + step) units.
            let expected = DVec2::new(2.0 * unit, (2.0 + f64::from(frame)) * unit);
            assert!(
                centre.distance(expected) < 0.5,
                "step {frame}: {centre} for {expected}"
            );
        }
    }
}
