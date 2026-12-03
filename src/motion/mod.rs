//! The motion engine: plays the creature's clips and runs its procedural
//! layers from the behaviour's scene, one frame per tick (docs/creature.md).
//!
//! Each frame:
//! 1. the director picks the clips (`director`): the base for what the
//!    behaviour does, the overlay for the reaction on stage, with crossfades
//!    that respect clip ends;
//! 2. the mixer samples and blends them (`mixer`), enum channels kept whole;
//! 3. the procedural layers go on top (`body`): the root's yaw, hops,
//!    pendulum and spin (P), breathing and the idle's life (B), squash and
//!    stretch with the window kept open (Q), the look (L, `look`), the
//!    springs on the crown, belly, nubs and cheeks (S) and the antenna chain
//!    (`antenna`), foot planting (F), the film (M, `film`), the face (blinks,
//!    talking from `talk`, pupils, blush; a melow's peek over its glasses,
//!    `shades`), the ripples (R) and particles
//!    (`fx`) and the shadow.
//!
//! Every layer is frame-rate independent: springs are solved exactly and
//! cut into steps of at most 1/240 s with their targets sliding over the
//! frame, so 1/120 and 1/12 s frames move alike. Nothing panics on a poor
//! asset: missing clips sample the rest pose, missing bones are skipped.

mod antenna;
mod arms;
mod body;
mod director;
mod film;
mod fx;
mod light;
mod look;
pub mod meta;
mod mixer;
mod outline;
mod rig;
mod rng;
mod shades;
mod spring;
mod tail;
mod talk;
mod toys;

use glam::{Mat4, Vec2, Vec3};

use crate::creature::asset::{CreatureAsset, Skeleton, Socket};
use crate::creature::footprint::{Footprint, POINTS_PER_METER};
use crate::creature::frame::CreatureFrame;
use crate::creature::pose::Pose;
use crate::creature::reaction::Reaction;
use crate::creature::scene::{CreatureScene, SceneActivity};

use antenna::Chain;
use director::Director;
pub use director::{Base, OWN_ANTICS, Rest};
use film::Film;
use fx::Fx;
use look::Look;
pub use meta::ClipId;
use meta::Meta;
use mixer::{Library, Mixer};
use outline::Outline;
use rig::Rig;
use rng::Rng;
use spring::Spring;
use talk::Talk;

/// The sockets the engine spawns particles from, with the documented rest
/// positions when the asset lacks one.
#[derive(Clone, Debug, Default)]
struct Sockets {
    mouth: Option<Socket>,
    hand_l: Option<Socket>,
    hand_r: Option<Socket>,
    bubble: Option<Socket>,
    chat: Option<Socket>,
    grab: Option<Socket>,
    cling_top: Option<Socket>,
    tail_tip: Option<Socket>,
    glasses: Option<Socket>,
}

/// A mitten that hooks the top edge grips over it: its tip this far over
/// the edge (meters), as the jelly's ring stands over its socket.
const GRIP_OVER: f32 = 0.03;

/// What hooks the top edge when it hangs there (`body.rs`), creature
/// meters, the point that goes on the edge: the stem's loop at rest
/// (`socket_cling_top`) for a kind with a stem; for one without, whichever
/// of that socket and its mittens the first pose of `hang_top_loop` holds
/// highest (a caillou grips the edge with a mitten, docs/caillou.md), a
/// mitten [`GRIP_OVER`] under its tip.
fn hang_hook(
    asset: &CreatureAsset,
    library: &Library,
    rig: &Rig,
    rest: &Pose,
    sockets: &Sockets,
) -> Option<Vec3> {
    use crate::creature::pose::socket_position;
    let at_rest = sockets
        .cling_top
        .as_ref()
        .map(|s| socket_position(&rig.rest_world, s));
    if rig.antenna[0].is_some() || !library.has(ClipId::HangTopLoop) {
        return at_rest;
    }
    let mut pose = rest.clone();
    library.sample(ClipId::HangTopLoop, 0.0, rest, &mut pose);
    let world = pose.world(&asset.skeleton);
    let top = sockets
        .cling_top
        .as_ref()
        .map(|s| socket_position(&world, s));
    let hands = [&sockets.hand_l, &sockets.hand_r]
        .into_iter()
        .flatten()
        .map(|s| socket_position(&world, s) - Vec3::Y * GRIP_OVER);
    top.into_iter()
        .chain(hands)
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .or(at_rest)
}

/// What the engine remembers of the last frame's scene.
#[derive(Clone, Copy, Debug)]
struct Seen {
    /// Screen meters.
    position: Vec2,
    in_air: bool,
    mirror: f32,
    /// The behaviour's facing, -1 .. 1.
    facing: f32,
    /// The pointer, screen meters.
    pointer: Option<Vec2>,
    talking: bool,
}

/// Plays one creature.
pub struct Animator {
    skeleton: Skeleton,
    sockets: Sockets,
    /// Every socket of the asset, for a kind's own play to hold its toy
    /// at by name.
    named_sockets: Vec<Socket>,
    /// What hooks the top edge ([`hang_hook`]).
    hang_hook: Option<Vec3>,
    rest: Pose,
    rig: Rig,
    meta: Meta,
    library: Library,
    mixer: Mixer,
    director: Director,
    look: Look,
    film: Film,
    talk: Talk,
    fx: Fx,
    chain: Chain,
    /// One random stream per part, each drawn only on its own events, so
    /// a frame rate that changes how often one part runs leaves the others'
    /// draws alone.
    rng: Rng,
    look_rng: Rng,
    film_rng: Rng,
    talk_rng: Rng,
    fx_rng: Rng,
    clock: f32,
    pose: Pose,
    /// World matrices after the root's layers (the feet's targets), and now.
    world0: Vec<Mat4>,
    world: Vec<Mat4>,
    // The springs of S, in screen meters.
    crown: Spring<Vec3>,
    belly: Spring<Vec3>,
    arms: [Spring<Vec3>; 2],
    /// How much each real arm's hand holds on at its glasses (0 lags as a
    /// nub, 1 holds), eased.
    arm_grip: [f32; 2],
    cheeks: Spring<Vec3>,
    targets: Targets,
    squash: Spring<f32>,
    pupil: Spring<f32>,
    /// The in-plane spin the engine adds (rolls, tumbles), and its rate.
    spin: f32,
    spin_rate: f32,
    tumble: bool,
    settle: Spring<f32>,
    breath: f32,
    exertion: f32,
    /// How much the idle's drifts show, following the resting clips' weight
    /// slowly (1 s): they settle in, whatever frame the walk stopped on.
    rest_level: f32,
    air: f32,
    seen: Option<Seen>,
    activity: SceneActivity,
    previous: SceneActivity,
    fall_speed: f32,
    /// Seconds since a turn round started (the facing leaving one side),
    /// and the screen side it turns to (1 right, -1 left).
    turn: Option<f32>,
    turn_to: f32,
    drowsy: f32,
    drowsy_weight: f32,
    pleading: f32,
    surprise: f32,
    delight: Option<f32>,
    /// Seconds into its return from hiding: the "coucou" face.
    coucou: Option<f32>,
    /// It was coming back from hiding last tick.
    was_returning: bool,
    /// Seconds into a melow's peek over its glasses with its coucou
    /// (`shades`).
    peek: Option<f32>,
    /// How far down its glasses got before its peek was cut short (1 when
    /// it was not).
    peek_most: f32,
    stretch: Option<f32>,
    puzzled: Option<f32>,
    /// Seconds into a remark's glance at its bubble and nod.
    remark: Option<f32>,
    /// Seconds into a ting's sweep of light across a melow's lenses (its
    /// `ting` event: a deliberate beat, never a blend of the clips').
    ting: Option<f32>,
    /// The clock when a snap or a strum last let a note go.
    note_at: f32,
    /// A suds bubble just popped under the user's scrubbing: a wince.
    wince: Option<f32>,
    /// Seconds into the sniff that ends a droop.
    sniff: Option<f32>,
    /// Seconds into the antenna's ring for a meeting soon.
    ring: Option<f32>,
    reaction: Option<(Reaction, f32)>,
    pointer_velocity: Vec2,
    next_pet_bubble: f32,
    next_z: f32,
    next_ripple: f32,
    giggle: f32,
    in_hole: bool,
    berry: usize,
    hoop_miss: f32,
    hoop_speed: f32,
    /// The hoop leap has left the ground (its crouch is over).
    hoop_launched: bool,
    beat: f32,
    /// The in-plane turn the dance asks for this frame (radians, 0 to a
    /// whole turn on the last beat of a phrase that spins, `body::spins_in`).
    dance_spin: f32,
    /// The dance fading out (the music stopped, something else took over):
    /// the phrase it faded in and whether it finishes its turn (1) or keeps
    /// still (0), chosen as the fade starts.
    dance_fade: Option<(f32, f32)>,
    /// The dance's phrase being danced and whether it ends in the spin
    /// (`body::spins_in`), chosen as the phrase starts.
    dance_phrase: Option<(f32, bool)>,
    /// Seconds danced and otherwise lived, and when the last spin was
    /// (on that clock): the spin's cooldown (`body::SPIN_COOLDOWN`).
    dance_clock: f32,
    last_dance_spin: Option<f32>,
    /// This dance (until the music stops) has had its spin.
    dance_spun: bool,
    /// Reduce Motion is on: no spin in its dance.
    reduced_motion: bool,
    /// The spin under way: its phrase, where it is in it (beats), which
    /// spin and the mirror it turns under, for the hop it takes over the
    /// floor (`body::spin_hop`).
    dance_air: Option<(f32, f32, body::DanceSpin, f32)>,
    /// The hop of the spin under way: its phrase, the lift it leaves the
    /// floor with and lands with, and how high it goes over the line
    /// between them (meters).
    dance_hop: Option<(f32, f32, f32, f32)>,
    /// How far a dared touch steps toward the pointer (meters, creature
    /// space), chosen as it starts.
    dare_step: Option<f32>,
    /// A melow's feet held where they stand on the floor while it strolls
    /// (`body::FootHold`), each foot's.
    foot_holds: [body::FootHold; 2],
    /// A tiggy's body held back off its travel as it sets off from its
    /// feet onto all fours (`Animator::plant_feet`): meters (creature
    /// space), its speed, and the mirror it was drawn under.
    body_lag: (f32, f32, f32),
    events: Vec<(ClipId, meta::Event)>,
    /// Pats so far: they alternate mittens.
    events_pats: u32,
    look_out: look::LookOutput,
    shift_left: bool,
    focus_mode: bool,
    talk_tick: u64,
    film_coverage: f32,
    tumble_rate: f32,
    settling: bool,
    spin_base: f32,
    /// Meters the spun body is lifted so its lowest point stays on the
    /// ground (a gumdrop rolls like a lumpy wheel, inside its window).
    lift: f32,
    /// The body's outline in the screen plane, measured on the asset.
    outline: Outline,
    /// The whole turns a tumble lands on, once chosen.
    tumble_goal: Option<f32>,
    /// Hung by the loop from the screen's top: the body's slow swing
    /// (radians, in the screen plane) and whether it hung last frame.
    hang: Spring<f32>,
    hanging: bool,
    /// A rigid body's rock on its feet when it starts or stops (radians in
    /// the screen plane, + counterclockwise), and the speed it last had.
    heave: Spring<f32>,
    heave_speed: f32,
    /// The base of the last frame.
    last_base: Base,
    /// The theme changed since the last frame (see [`Animator::recolor`]).
    recolor: bool,
    /// The toys in its hands (`toys`).
    toys: toys::ToyState,
    /// A tiggy's tail (a melow's stem and leaf) over its clips, and its
    /// ears' twitch (`tail`).
    tail: Option<tail::Tail>,
    ear_twitch: Option<tail::EarTwitch>,
    /// A plant's lean toward the light (a sprig's: `light`).
    light: Option<light::Light>,
}

/// Points the springs follow, last frame's, in screen meters.
#[derive(Clone, Copy, Debug, Default)]
struct Targets {
    crown: Vec3,
    belly: Vec3,
    arms: [Vec3; 2],
    cheeks: Vec3,
    started: bool,
}

impl Animator {
    /// The animator for `asset`, with its meta beside it when there is one
    /// (`jelly.meta.json` beside `jelly.glb`; else the documented defaults).
    pub fn new(asset: &CreatureAsset) -> Self {
        let meta = asset
            .meta_path()
            .filter(|path| path.is_file())
            .and_then(|path| match Meta::load(&path) {
                Ok(meta) => Some(meta),
                Err(error) => {
                    crate::log::warning!("motion: {error}");
                    None
                }
            })
            .unwrap_or_default();
        Self::with_meta(asset, meta)
    }

    /// The animator with this meta.
    pub fn with_meta(asset: &CreatureAsset, meta: Meta) -> Self {
        let skeleton = asset.skeleton.clone();
        let rest = Pose::rest(&skeleton);
        let rig = Rig::new(asset, &meta);
        let library = Library::new(asset, &meta);
        let mixer = Mixer::new(&rest, &rig.face);
        let socket = |name: &str| {
            asset
                .socket(name)
                .filter(|s| s.joint < skeleton.joints.len())
                .cloned()
        };
        let sockets = Sockets {
            mouth: socket("socket_mouth"),
            hand_l: socket("socket_hand_L"),
            hand_r: socket("socket_hand_R"),
            bubble: socket("socket_bubble"),
            chat: socket("socket_chat"),
            grab: socket("socket_grab"),
            cling_top: socket("socket_cling_top"),
            tail_tip: socket("socket_tail_tip"),
            glasses: socket("socket_glasses"),
        };
        let outline = Outline::measure(asset, &library, &rig, &rest, meta.rigid);
        let hang_hook = hang_hook(asset, &library, &rig, &rest, &sockets);
        let tail = tail::Tail::new(&skeleton, &meta);
        let ear_twitch = tail::EarTwitch::new(&skeleton, &library, &rest);
        let light = light::Light::new(&skeleton, &meta);
        let world = rest.world(&skeleton);
        let named_sockets = asset
            .sockets
            .iter()
            .filter(|s| s.joint < skeleton.joints.len())
            .cloned()
            .collect();
        Self {
            sockets,
            named_sockets,
            hang_hook,
            pose: rest.clone(),
            world0: world.clone(),
            world,
            rest,
            rig,
            library,
            mixer,
            director: Director::new(),
            look: Look::new(),
            film: Film::new(),
            talk: Talk::default(),
            fx: Fx::rigid(meta.rigid),
            chain: Chain::new(),
            rng: Rng::new(0x001D_EA5E),
            look_rng: Rng::new(0x1007),
            film_rng: Rng::new(0xF11A),
            talk_rng: Rng::new(0x7A1C),
            fx_rng: Rng::new(0xF0A3),
            clock: 0.0,
            crown: Spring::new(Vec3::ZERO, 3.2, 0.35),
            belly: Spring::new(Vec3::ZERO, 4.0, 0.5),
            arms: [Spring::new(Vec3::ZERO, 5.0, 0.4); 2],
            arm_grip: [0.0; 2],
            cheeks: Spring::new(Vec3::ZERO, 6.0, 0.3),
            targets: Targets::default(),
            squash: Spring::new(0.0, 3.0, 0.32),
            pupil: Spring::new(1.0, 5.0, 1.0),
            spin: 0.0,
            spin_rate: 0.0,
            tumble: false,
            settle: Spring::new(0.0, 2.6, 0.5),
            breath: 0.0,
            exertion: 0.0,
            rest_level: 0.0,
            air: 0.0,
            seen: None,
            activity: SceneActivity::Idle,
            previous: SceneActivity::Idle,
            fall_speed: 0.0,
            turn: None,
            turn_to: 1.0,
            drowsy: 0.0,
            drowsy_weight: 0.0,
            pleading: 0.0,
            surprise: 0.0,
            delight: None,
            coucou: None,
            was_returning: false,
            peek: None,
            peek_most: 1.0,
            stretch: None,
            puzzled: None,
            remark: None,
            ting: None,
            note_at: f32::NEG_INFINITY,
            wince: None,
            sniff: None,
            ring: None,
            reaction: None,
            pointer_velocity: Vec2::ZERO,
            next_pet_bubble: 0.3,
            next_z: 1.0,
            next_ripple: 0.0,
            giggle: 0.0,
            in_hole: false,
            berry: 0,
            hoop_miss: f32::INFINITY,
            hoop_speed: 1.0,
            hoop_launched: false,
            beat: 0.0,
            dance_spin: 0.0,
            dance_fade: None,
            dance_phrase: None,
            dance_clock: 0.0,
            last_dance_spin: None,
            dance_spun: false,
            reduced_motion: false,
            dance_air: None,
            dance_hop: None,
            dare_step: None,
            foot_holds: Default::default(),
            body_lag: (0.0, 0.0, 1.0),
            events: Vec::new(),
            events_pats: 0,
            look_out: look::LookOutput::default(),
            shift_left: false,
            focus_mode: false,
            talk_tick: u64::MAX,
            film_coverage: 0.0,
            tumble_rate: 0.0,
            settling: false,
            spin_base: 0.0,
            lift: 0.0,
            outline,
            tumble_goal: None,
            hang: Spring::new(0.0, 0.7, 0.12),
            hanging: false,
            heave: Spring::new(0.0, 2.2, 0.32),
            heave_speed: 0.0,
            last_base: Base::Rest(Rest::Idle),
            recolor: false,
            toys: toys::ToyState::default(),
            tail,
            ear_twitch,
            light,
            meta,
            skeleton,
        }
    }

    /// The base state the director is in (tests and previews).
    pub fn base(&self) -> Base {
        self.director.base
    }

    /// How fast the base's clip plays now (1 as made; a gait's follows
    /// its travel), for tests and previews.
    pub fn base_speed(&self) -> Option<f32> {
        self.mixer.base.current().map(|t| t.speed)
    }

    /// Its kind's idle scenes, those its asset has, in the table's order.
    #[doc(hidden)]
    pub fn idle_scenes(&self) -> Vec<ClipId> {
        director::idle_scenes(&self.library).collect()
    }

    /// Plays the idle scene `clip` as soon as it rests (the reel); nothing
    /// if its asset does not have it.
    #[doc(hidden)]
    pub fn play_scene(&mut self, clip: ClipId) {
        self.director.forced_scene = Some(clip);
    }

    /// The clip the base plays now, and the overlay's while it shows.
    pub fn clips(&self) -> (Option<ClipId>, Option<ClipId>) {
        let overlay = (!self.mixer.overlay.is_silent())
            .then(|| self.mixer.overlay.current().map(|t| t.clip))
            .flatten();
        (self.mixer.base.current().map(|t| t.clip), overlay)
    }

    /// The creature was just dressed in another theme: it plays
    /// `recolor_wash` from the next frame, the wipe itself being the
    /// renderer's (it starts [`RECOLOR_WIPE_START`] seconds in).
    pub fn recolor(&mut self) {
        self.recolor = true;
    }

    /// Reduce Motion is on (the system setting): its dance never spins,
    /// and its liveliest idle scenes (a hop, a shake) never play.
    pub fn set_reduced_motion(&mut self, on: bool) {
        self.reduced_motion = on;
        self.director.reduced_motion = on;
    }

    /// Advances `dt` seconds toward `scene` and returns the frame to draw.
    pub fn update(&mut self, dt: f32, scene: &CreatureScene) -> CreatureFrame {
        let mut frame = CreatureFrame {
            pose: Pose { locals: Vec::new() },
            skin: Vec::new(),
            model: Mat4::IDENTITY,
            face: Default::default(),
            particles: Vec::new(),
            ripples: Vec::new(),
            film: Default::default(),
            shadow: Default::default(),
            toys: Vec::new(),
        };
        self.update_into(dt, scene, &mut frame);
        frame
    }

    /// [`Animator::update`] into `frame`, reusing its buffers: once they
    /// have grown to the creature's size, a tick allocates nothing (the
    /// live loop runs it 30 times a second, all day).
    pub fn update_into(&mut self, dt: f32, scene: &CreatureScene, frame: &mut CreatureFrame) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.5)
        } else {
            0.0
        };
        self.clock += dt;
        if self.seen.is_none() {
            // Each creature its own draws, the same for the same scenes.
            for rng in [
                &mut self.rng,
                &mut self.look_rng,
                &mut self.film_rng,
                &mut self.talk_rng,
                &mut self.fx_rng,
            ] {
                rng.mix(scene.tick);
            }
        }
        let size = if scene.size.is_finite() && scene.size > 0.0 {
            scene.size
        } else {
            1.0
        };
        let ppm = POINTS_PER_METER as f32 * size;
        let footprint = Footprint::jelly(f64::from(size));
        let ctx = self.read_scene(scene, ppm, dt);
        let cue = self.cue(scene, &ctx);
        self.director.direct(
            &cue,
            &self.library,
            &mut self.mixer,
            &mut self.rng,
            dt,
            self.meta.walk_speed,
        );
        if std::mem::take(&mut self.recolor) {
            self.director.recolor(&self.library, &mut self.mixer);
        }
        self.time_tracks(scene, &ctx, dt);
        self.events.clear();
        let events = &mut self.events;
        self.mixer
            .base
            .advance(dt, &self.library, |clip, e| events.push((clip, e)));
        self.mixer
            .overlay
            .advance(dt, &self.library, |clip, e| events.push((clip, e)));
        self.mixer.evaluate(
            &self.library,
            &self.rest,
            (&self.rig.upper_mask, &self.rig.face_mask),
            &mut self.pose,
        );
        self.ear_layer(dt);
        self.fx.begin(dt);
        self.fx.quiet = scene.mood.in_call;
        let layers = self.layer_weights();
        self.reactions(scene, dt);
        self.root_layers(scene, &ctx, &layers, dt);
        rig::world_into(&self.pose, &self.skeleton, &mut self.world0);
        self.body_layers(scene, &ctx, &layers, dt);
        rig::world_into(&self.pose, &self.skeleton, &mut self.world);
        self.springs(&ctx, &layers, dt);
        self.light_layer(scene, ctx.pointer, ctx.pointer_speed, dt);
        self.tail_layer(ctx.vel.x * ctx.mirror, ctx.mirror, layers.s, dt);
        rig::world_into(&self.pose, &self.skeleton, &mut self.world);
        self.dare_reach(&ctx);
        self.plant_feet(&ctx, &layers, dt);
        // The spin first: the antenna swings in screen space, spin included.
        self.spin_layer(scene, &ctx, dt);
        self.antenna(scene, &ctx, &layers, dt);
        self.face_layer(scene, &ctx, &layers, dt);
        let film = self.film_layer(scene, &ctx, &layers, dt);
        for (local, rest) in self.pose.locals.iter_mut().zip(&self.rest.locals) {
            *local = rig::sane(*local, *rest);
        }
        rig::world_into(&self.pose, &self.skeleton, &mut self.world);
        self.emit(scene, &ctx, &layers, dt);
        let mut face = self.rig.face.decode(&self.pose, &self.skeleton);
        face.wet = self.sad_weight() > 0.5;
        // The clips only brighten the lenses (a blend of two of them, or
        // of two frames, would stop a ting's blade half way); the ting is
        // the engine's, from its event.
        face.glasses_glint = face.glasses_glint.min(1.0);
        if let Some(t) = self.ting {
            if t < TING_SECONDS {
                face.glasses_glint = 1.0 + t / TING_SECONDS;
                self.ting = Some(t + dt);
            } else {
                self.ting = None;
            }
        }
        frame.shadow = self.shadow(&ctx, &layers);
        self.toy_layer(scene, ppm, &mut frame.toys);
        self.remember(&ctx);
        frame.skin.clear();
        frame.skin.extend(
            self.skeleton.joints[..self.skeleton.skin_joints]
                .iter()
                .zip(&self.world)
                .map(|(joint, world)| *world * joint.inverse_bind),
        );
        frame.face = face;
        frame.pose.locals.clone_from(&self.pose.locals);
        frame.model = self.model(scene, &footprint);
        // The spawns go to the frame; its last ones, emptied, come back to
        // gather the next.
        frame.particles.clear();
        std::mem::swap(&mut frame.particles, &mut self.fx.spawns);
        frame.ripples.clear();
        frame.ripples.extend_from_slice(self.fx.ripples());
        frame.film = film;
    }

    fn sad_weight(&self) -> f32 {
        let over = self.mixer.overlay.weight_of(ClipId::SadDroop);
        let base = self.mixer.base.weight_of(ClipId::SadDroop);
        over.max(base)
    }

    /// The frame's model matrix: the scene's roll plus the engine's spin.
    fn model(&self, scene: &CreatureScene, footprint: &Footprint) -> Mat4 {
        // Upside down at the top of the screen (a welcome's peek): turned
        // about the middle of its window, so all of it stays inside
        // (`behavior::top_pivot`).
        let top = scene
            .hide
            .is_some_and(|h| h.edge == crate::creature::scene::HideEdge::Top);
        let pivot = if top {
            (footprint.window.y / 2.0 / footprint.points_per_meter) as f32
        } else {
            self.pivot()
        };
        let lift = Mat4::from_translation(Vec3::new(0.0, self.lift * ppm_of(footprint), 0.0));
        lift * model_with(scene, footprint, scene.roll + self.spin, pivot)
    }

    /// The height of the spin's pivot: the roll radius on the ground (the
    /// jelly's hole axis), half way up in the air (contract 7).
    fn pivot(&self) -> f32 {
        if self.tumble {
            0.5
        } else {
            self.meta.roll_radius
        }
    }
}

/// A strum lets a note go no sooner than this after the last (s): one
/// note at a time, every other strum.
const STRUM_NOTE_GAP: f32 = 0.6;
/// How long a ting's blade takes to cross a melow's lenses, seconds.
const TING_SECONDS: f32 = 0.3;

/// Seconds into `recolor_wash` when the wipe starts (its `wipe_start`
/// event, frame 15), and how long the wipe takes to reach the antenna.
pub const RECOLOR_WIPE_START: f32 = 0.5;
pub const RECOLOR_WIPE_SECONDS: f32 = 0.6;

/// Creature space (meters) to window points: the origin at the footprint's,
/// mirrored when facing left, spun by `scene.roll` about the hole axis.
pub fn model_matrix(scene: &CreatureScene, footprint: &Footprint) -> Mat4 {
    let pivot = footprint.roll_radius as f32 / ppm_of(footprint);
    model_with(scene, footprint, scene.roll, pivot)
}

fn ppm_of(footprint: &Footprint) -> f32 {
    footprint.points_per_meter as f32
}

/// The model with `spin` radians about a pivot `pivot` meters above the
/// origin (0.33 m rolling on the ground, 0.5 m tumbling in the air, where
/// the whole creature stays inside its window: contract 7).
fn model_with(scene: &CreatureScene, footprint: &Footprint, spin: f32, pivot: f32) -> Mat4 {
    let ppm = ppm_of(footprint);
    let origin = Vec3::new(footprint.origin.x as f32, footprint.origin.y as f32, 0.0);
    let pivot = Vec3::new(0.0, pivot * ppm, 0.0);
    let mirror = if scene.facing < 0.0 { -1.0 } else { 1.0 };
    let spin = if spin.is_finite() { spin } else { 0.0 };
    Mat4::from_translation(origin + pivot)
        * Mat4::from_rotation_z(spin)
        * Mat4::from_translation(-pivot)
        * Mat4::from_scale(Vec3::new(mirror * ppm, ppm, ppm))
}

#[cfg(test)]
mod tests;
