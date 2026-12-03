//! Clip playback: the clips by name, tracks that play them (looped, once,
//! held on their last frame, backwards), and two layers that crossfade
//! tracks, the base and an overlay drawn over it through a bone mask.
//!
//! Sampling is the asset's (`Clip::sample`: linear, step and cubic spline as
//! exported). Enum channels (eye shape, mouth shape, film mode) are never
//! averaged: halfway between a smile (0) and a yawn (4) is not a dizzy
//! spiral (2), so they come from the track that weighs most.

use crate::creature::asset::{ChannelPath, Clip, CreatureAsset, Interpolation};
use crate::creature::face::FaceRig;
use crate::creature::pose::{Pose, Transform};

use super::arms::ArmChain;
use super::meta::{ClipId, ClipInfo, Event, Meta};

/// The clips, by [`ClipId`].
#[derive(Clone, Debug)]
pub struct Library {
    clips: Vec<Option<Clip>>,
    info: Vec<ClipInfo>,
    fps: f32,
    /// Per clip, the channels that carry an enum (eye shape, mouth shape,
    /// film mode) but were not exported as steps, with the axis: they hold
    /// each key until the next, as if they were.
    held: Vec<Vec<(usize, usize)>>,
    /// Two-bone arms blended as arms (the meta's `arms`).
    arms: Vec<ArmChain>,
}

impl Library {
    pub fn new(asset: &CreatureAsset, meta: &Meta) -> Self {
        let clips: Vec<Option<Clip>> = ClipId::ALL
            .iter()
            .map(|&id| {
                asset
                    .clip(meta.name_of(id))
                    .filter(|clip| clip.duration.is_finite() && clip.duration > 0.0)
                    .cloned()
            })
            .collect();
        // Forced sampling bakes the step keys to linear ones: halfway from a
        // smile (0) to a yawn (4) would read as a spiral (2).
        let face = FaceRig::new(&asset.skeleton);
        let enums = [
            (face.lid_left, 2),
            (face.lid_right, 2),
            (face.mouth, 0),
            (face.film, 2),
            (face.geode, 2),
            (face.tail, 2),
        ];
        let held = clips
            .iter()
            .map(|clip| {
                let Some(clip) = clip else { return Vec::new() };
                clip.channels
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| {
                        c.path() == ChannelPath::Translation
                            && c.interpolation != Interpolation::Step
                    })
                    .flat_map(|(i, c)| {
                        enums
                            .iter()
                            .filter(move |(joint, _)| *joint == Some(c.joint))
                            .map(move |&(_, axis)| (i, axis))
                    })
                    .collect()
            })
            .collect();
        let arms = meta
            .arms
            .iter()
            .flat_map(|arms| {
                arms.chains
                    .iter()
                    .filter_map(|names| ArmChain::new(&asset.skeleton, names, arms.body))
            })
            .collect();
        Self {
            clips,
            info: meta.clips.to_vec(),
            fps: meta.fps,
            held,
            arms,
        }
    }

    /// Whether the kind's two-bone arms are blended as arms (the meta's
    /// `arms`).
    pub fn has_arms(&self) -> bool {
        !self.arms.is_empty()
    }

    /// The arms' locals in `locals` (at most two arms), before a blend.
    fn arms_of(&self, locals: &[Transform]) -> [Option<[Transform; 3]>; 2] {
        let mut out = [None, None];
        for (o, chain) in out.iter_mut().zip(&self.arms) {
            let [a, b, c] = chain.joints;
            if let (Some(a), Some(b), Some(c)) = (locals.get(a), locals.get(b), locals.get(c)) {
                *o = Some([*a, *b, *c]);
            }
        }
        out
    }

    /// Writes into `out` the arms `held` (from before the blend) moved `w`
    /// of the way to `to`'s, as arms.
    fn blend_arms(
        &self,
        held: [Option<[Transform; 3]>; 2],
        to: &[Transform],
        w: f32,
        out: &mut [Transform],
    ) {
        for (chain, held) in self.arms.iter().zip(held) {
            let Some(a) = held else { continue };
            let [i, j, k] = chain.joints;
            let (Some(x), Some(y), Some(z)) = (to.get(i), to.get(j), to.get(k)) else {
                continue;
            };
            let blended = chain.blend(a, [*x, *y, *z], w);
            out[i] = blended[0];
            out[j] = blended[1];
            out[k] = blended[2];
        }
    }

    pub fn has(&self, id: ClipId) -> bool {
        self.clips[id.index()].is_some()
    }

    pub fn info(&self, id: ClipId) -> &ClipInfo {
        &self.info[id.index()]
    }

    /// Seconds: the clip's, or its frame count's when the asset lacks it (so
    /// a one-shot still ends).
    pub fn duration(&self, id: ClipId) -> f32 {
        match &self.clips[id.index()] {
            Some(clip) => clip.duration,
            None => (self.info(id).frames as f32 / self.fps).max(1.0 / self.fps),
        }
    }

    /// The events of `id`, in seconds.
    pub fn events(&self, id: ClipId) -> impl Iterator<Item = (Event, f32)> + '_ {
        let fps = self.fps;
        self.info(id)
            .events
            .iter()
            .map(move |&(e, frame)| (e, frame / fps))
    }

    /// Writes the clip at `time` into `pose`, over `rest` (joints the clip
    /// leaves alone stay at rest).
    pub fn sample(&self, id: ClipId, time: f32, rest: &Pose, pose: &mut Pose) {
        pose.locals.clone_from(&rest.locals);
        let Some(clip) = &self.clips[id.index()] else {
            return;
        };
        clip.sample(time, pose);
        for &(index, axis) in &self.held[id.index()] {
            let channel = &clip.channels[index];
            let Some(local) = pose.locals.get_mut(channel.joint) else {
                continue;
            };
            // The key at or before `time`.
            let at = channel.times.partition_point(|&t| t <= time + 1e-4).max(1) - 1;
            let Some(&key) = channel.times.get(at) else {
                continue;
            };
            let mut keyed = *local;
            channel.apply(key, &mut keyed);
            local.t[axis] = keyed.t[axis];
        }
    }
}

/// How a track runs through its clip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Play {
    Loop,
    /// Once, then it holds the last frame and says it is done.
    Once,
    /// Once backwards, from the end to the start.
    Reverse,
}

/// A clip playing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    pub clip: ClipId,
    pub play: Play,
    /// Seconds into the clip.
    pub time: f32,
    pub speed: f32,
    /// 0 .. 1 before easing.
    pub weight: f32,
    /// Weight per second, toward `target`.
    rate: f32,
    target: f32,
    /// Seconds since it started.
    pub age: f32,
    /// Times it went round (loops).
    pub laps: u32,
    /// Started this frame: it shows its first pose as the frame ends, so a
    /// change the scene makes at a frame's end starts there, at any frame
    /// rate.
    fresh: bool,
    /// Seconds before the weight starts to move.
    delay: f32,
    /// Told to fade this frame: like a fresh track's start, the fade
    /// starts as the frame ends, at any frame rate.
    fading: bool,
}

impl Track {
    pub fn new(clip: ClipId, play: Play, speed: f32, start: f32, fade: f32) -> Self {
        let (weight, rate) = if fade > 1e-4 {
            (0.0, 1.0 / fade)
        } else {
            (1.0, 0.0)
        };
        Self {
            clip,
            play,
            time: start,
            speed,
            weight,
            rate,
            target: 1.0,
            age: 0.0,
            laps: 0,
            fresh: true,
            delay: 0.0,
            fading: false,
        }
    }

    /// Played to its end (never for a loop).
    pub fn done(&self, library: &Library) -> bool {
        match self.play {
            Play::Loop => false,
            Play::Once => self.time >= library.duration(self.clip) - 1e-4,
            Play::Reverse => self.time <= 1e-4,
        }
    }

    /// Advances `dt`; returns the clip time span it covered, for events
    /// (`(from, to)`, `to` past the duration when it wrapped).
    fn advance(&mut self, dt: f32, library: &Library) -> (f32, f32) {
        let duration = library.duration(self.clip);
        let from = self.time;
        if self.fresh {
            self.fresh = false;
            return (from, from);
        }
        self.age += dt;
        let step = dt * self.speed.abs();
        let to = match self.play {
            Play::Loop => {
                let raw = self.time + step;
                if duration > 0.0 && raw >= duration {
                    self.laps += (raw / duration) as u32;
                    self.time = raw.rem_euclid(duration);
                } else {
                    self.time = raw;
                }
                raw
            }
            Play::Once => {
                self.time = (self.time + step).min(duration);
                self.time
            }
            Play::Reverse => {
                self.time = (self.time - step).max(0.0);
                self.time
            }
        };
        if !self.time.is_finite() {
            self.time = 0.0;
        }
        if std::mem::take(&mut self.fading) {
            return (from, to);
        }
        let waited = dt.min(self.delay.max(0.0));
        self.delay -= waited;
        let dt = dt - waited;
        let w = self.weight + (self.target - self.weight).signum() * self.rate * dt;
        self.weight = if self.rate <= 0.0 {
            self.target
        } else if self.target >= self.weight {
            w.min(self.target)
        } else {
            w.max(self.target)
        };
        (from, to)
    }

    fn fade_out(&mut self, fade: f32, delay: f32) {
        // Only the call that starts the fade waits for the frame's end: one
        // made each frame must not hold it forever.
        self.fading = self.target > 0.0;
        self.target = 0.0;
        self.rate = if fade > 1e-4 { 1.0 / fade } else { 1e6 };
        self.delay = delay;
    }

    /// Told to fade out (its weight going to 0).
    pub fn fading_out(&self) -> bool {
        self.target <= 0.0
    }

    /// The eased weight.
    pub fn eased(&self) -> f32 {
        let w = self.weight.clamp(0.0, 1.0);
        w * w * (3.0 - 2.0 * w)
    }
}

/// Tracks crossfading: the newest fades in, the others out.
#[derive(Clone, Debug, Default)]
pub struct Layer {
    pub tracks: Vec<Track>,
}

const MAX_TRACKS: usize = 4;

impl Layer {
    /// Starts `track`, fading the others out over its fade.
    pub fn push(&mut self, track: Track, fade: f32) {
        self.push_after(track, fade, 0.0);
    }

    /// Starts `track`, the crossfade beginning `delay` seconds from now
    /// (the others play on until then).
    pub fn push_after(&mut self, mut track: Track, fade: f32, delay: f32) {
        let delay = if delay.is_finite() {
            delay.max(0.0)
        } else {
            0.0
        };
        for old in &mut self.tracks {
            old.fade_out(fade, delay);
        }
        track.delay = delay;
        self.tracks.push(track);
        if self.tracks.len() > MAX_TRACKS {
            self.tracks.remove(0);
        }
    }

    pub fn current(&self) -> Option<&Track> {
        self.tracks.last()
    }

    pub fn current_mut(&mut self) -> Option<&mut Track> {
        self.tracks.last_mut()
    }

    /// Fades everything out.
    pub fn stop(&mut self, fade: f32) {
        for track in &mut self.tracks {
            track.fade_out(fade, 0.0);
        }
    }

    pub fn is_silent(&self) -> bool {
        self.tracks
            .iter()
            .all(|t| t.target <= 0.0 && t.weight <= 0.0)
    }

    /// Advances every track; calls `event` for each event crossed by a track
    /// that weighs at least half, with the track's clip.
    pub fn advance(&mut self, dt: f32, library: &Library, mut event: impl FnMut(ClipId, Event)) {
        for track in &mut self.tracks {
            let heavy = track.weight >= 0.5 || track.target >= 1.0;
            let fresh = track.fresh;
            let (from, to) = track.advance(dt, library);
            if !heavy {
                continue;
            }
            let duration = library.duration(track.clip);
            for (e, at) in library.events(track.clip) {
                let first = fresh && at == from;
                if first || crossed(from, to, at, duration, track.play) {
                    event(track.clip, e);
                }
            }
        }
        self.tracks.retain(|t| t.target > 0.0 || t.weight > 0.0);
    }

    /// Blends the layer into `out`; false when it has no weight. `scratch`
    /// holds one sampled pose.
    fn blend(
        &self,
        library: &Library,
        rest: &Pose,
        scratch: &mut Pose,
        out: &mut Pose,
        enums: &mut Enums,
    ) -> bool {
        let mut total = 0.0;
        let mut heaviest = 0.0;
        for track in &self.tracks {
            let w = track.eased();
            if w <= 0.0 {
                continue;
            }
            library.sample(track.clip, track.time, rest, scratch);
            total += w;
            if total <= w {
                out.locals.clone_from(&scratch.locals);
            } else {
                let f = w / total;
                let held = library.arms_of(&out.locals);
                for (o, s) in out.locals.iter_mut().zip(&scratch.locals) {
                    *o = o.blend(s, f);
                }
                library.blend_arms(held, &scratch.locals, f, &mut out.locals);
            }
            if w > heaviest {
                heaviest = w;
                enums.read(scratch);
            }
        }
        total > 0.0
    }

    /// The summed eased weight of tracks playing `clip`.
    pub fn weight_of(&self, clip: ClipId) -> f32 {
        self.tracks
            .iter()
            .filter(|t| t.clip == clip)
            .map(Track::eased)
            .sum::<f32>()
            .min(1.0)
    }
}

/// Whether a span of clip time from `from` to `to` passes `at`.
fn crossed(from: f32, to: f32, at: f32, duration: f32, play: Play) -> bool {
    match play {
        Play::Reverse => to < at && at <= from,
        Play::Once => from < at && at <= to,
        Play::Loop => {
            if duration <= 0.0 {
                return false;
            }
            // The event at every lap the span covers.
            let mut k = (from / duration).floor();
            loop {
                let t = at + k * duration;
                if t > to {
                    return false;
                }
                if t > from {
                    return true;
                }
                k += 1.0;
            }
        }
    }
}

/// The enum channels of the face, kept whole.
#[derive(Clone, Copy, Debug, Default)]
struct Enums {
    lid_left: Option<f32>,
    lid_right: Option<f32>,
    mouth: Option<f32>,
    film: Option<f32>,
    geode: Option<f32>,
    tail: Option<f32>,
    rig: FaceRigLite,
}

#[derive(Clone, Copy, Debug, Default)]
struct FaceRigLite {
    lid_left: Option<usize>,
    lid_right: Option<usize>,
    mouth: Option<usize>,
    film: Option<usize>,
    geode: Option<usize>,
    tail: Option<usize>,
}

impl Enums {
    fn read(&mut self, pose: &Pose) {
        let get = |bone: Option<usize>, axis: usize| {
            bone.and_then(|i| pose.locals.get(i)).map(|t| t.t[axis])
        };
        self.lid_left = get(self.rig.lid_left, 2);
        self.lid_right = get(self.rig.lid_right, 2);
        self.mouth = get(self.rig.mouth, 0);
        self.film = get(self.rig.film, 2);
        self.geode = get(self.rig.geode, 2);
        self.tail = get(self.rig.tail, 2);
    }

    fn write(&self, pose: &mut Pose) {
        let mut set = |bone: Option<usize>, axis: usize, value: Option<f32>| {
            if let (Some(i), Some(v)) = (bone, value)
                && let Some(t) = pose.locals.get_mut(i)
            {
                t.t[axis] = v;
            }
        };
        set(self.rig.lid_left, 2, self.lid_left);
        set(self.rig.lid_right, 2, self.lid_right);
        set(self.rig.mouth, 0, self.mouth);
        set(self.rig.film, 2, self.film);
        set(self.rig.geode, 2, self.geode);
        set(self.rig.tail, 2, self.tail);
    }
}

/// Which bones an overlay covers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mask {
    #[default]
    Full,
    /// The crown and all above it, the arms and the face: legs keep walking.
    Upper,
    /// The face's data bones only.
    Face,
}

/// The base layer and an overlay over it.
#[derive(Clone, Debug)]
pub struct Mixer {
    pub base: Layer,
    pub overlay: Layer,
    pub mask: Mask,
    scratch: Pose,
    over: Pose,
    rig: FaceRigLite,
}

impl Mixer {
    pub fn new(rest: &Pose, face: &FaceRig) -> Self {
        Self {
            base: Layer::default(),
            overlay: Layer::default(),
            mask: Mask::Full,
            scratch: rest.clone(),
            over: rest.clone(),
            rig: FaceRigLite {
                lid_left: face.lid_left,
                lid_right: face.lid_right,
                mouth: face.mouth,
                film: face.film,
                geode: face.geode,
                tail: face.tail,
            },
        }
    }

    /// The blended pose, into `out`. `masks` gives the joint weights of
    /// [`Mask::Upper`] and [`Mask::Face`].
    pub fn evaluate(
        &mut self,
        library: &Library,
        rest: &Pose,
        masks: (&[f32], &[f32]),
        out: &mut Pose,
    ) {
        let mut enums = Enums {
            rig: self.rig,
            ..Enums::default()
        };
        if !self
            .base
            .blend(library, rest, &mut self.scratch, out, &mut enums)
        {
            out.locals.clone_from(&rest.locals);
        }
        enums.write(out);
        let weight = self
            .overlay
            .tracks
            .iter()
            .map(Track::eased)
            .fold(0.0, f32::max);
        if weight <= 0.0 {
            return;
        }
        let mut over_enums = Enums {
            rig: self.rig,
            ..Enums::default()
        };
        if !self.overlay.blend(
            library,
            rest,
            &mut self.scratch,
            &mut self.over,
            &mut over_enums,
        ) {
            return;
        }
        over_enums.write(&mut self.over);
        let mask: Option<&[f32]> = match self.mask {
            Mask::Full => None,
            Mask::Upper => Some(masks.0),
            Mask::Face => Some(masks.1),
        };
        let held = library.arms_of(&out.locals);
        for (i, (o, s)) in out.locals.iter_mut().zip(&self.over.locals).enumerate() {
            let m = mask.map_or(1.0, |m| m.get(i).copied().unwrap_or(0.0));
            let w = weight * m;
            if w > 0.0 {
                *o = o.blend(s, w);
            }
        }
        // An arm the mask takes whole is blended as an arm.
        let arm_weight =
            |c: &ArmChain| mask.map_or(1.0, |m| m.get(c.joints[0]).copied().unwrap_or(0.0));
        if library.arms.iter().all(|c| arm_weight(c) >= 1.0) {
            library.blend_arms(held, &self.over.locals, weight, &mut out.locals);
        }
        // Enums switch whole, once the overlay is more than half there.
        let face = mask.map_or(1.0, |m| {
            self.rig
                .mouth
                .and_then(|i| m.get(i))
                .copied()
                .unwrap_or(0.0)
        });
        if weight >= 0.5 && face > 0.0 {
            over_enums.write(out);
        } else {
            enums.write(out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &[u8] = include_bytes!("../../tests/fixtures/mini_jelly.glb");

    #[test]
    fn enum_channels_baked_linear_still_step() {
        let mut asset = CreatureAsset::from_glb(FIXTURE).unwrap();
        let mouth = asset.skeleton.find("ctrl_mouth").unwrap();
        let think = asset
            .clips
            .iter_mut()
            .find(|c| c.name == "think_loop")
            .unwrap();
        for channel in &mut think.channels {
            if channel.joint == mouth && channel.path() == ChannelPath::Translation {
                channel.interpolation = Interpolation::Linear;
            }
        }
        let library = Library::new(&asset, &Meta::default());
        let rest = Pose::rest(&asset.skeleton);
        let mut pose = rest.clone();
        let times = asset
            .clip("think_loop")
            .unwrap()
            .channels
            .iter()
            .find(|c| c.joint == mouth)
            .unwrap()
            .times
            .clone();
        // Between the key before the jump to 3 and the jump, the shape holds.
        let jump = times.iter().position(|&t| t > 0.3).unwrap();
        let mid = (times[jump - 1] + times[jump]) / 2.0;
        library.sample(ClipId::ThinkLoop, mid, &rest, &mut pose);
        let shape = pose.locals[mouth].t.x - rest.locals[mouth].t.x;
        assert!(shape.fract().abs() < 1e-4, "{shape}");
    }

    #[test]
    fn the_library_samples_the_clips_over_rest() {
        let asset = CreatureAsset::from_glb(FIXTURE).unwrap();
        let library = Library::new(&asset, &Meta::default());
        let rest = Pose::rest(&asset.skeleton);
        let crown = asset.skeleton.find("crown").unwrap();
        let mut pose = rest.clone();
        // idle_breathe lifts the crown 6 mm at frame 15 of 30.
        library.sample(ClipId::IdleBreathe, 0.5, &rest, &mut pose);
        let lift = pose.locals[crown].t.y - rest.locals[crown].t.y;
        assert!((lift - 0.006).abs() < 1e-4, "{lift}");
        library.sample(ClipId::IdleBreathe, 0.25, &rest, &mut pose);
        let half = pose.locals[crown].t.y - rest.locals[crown].t.y;
        assert!(half > 0.001 && half < 0.006, "{half}");
        // A clip the asset lacks samples the rest pose and still ends.
        library.sample(ClipId::Dizzy, 0.3, &rest, &mut pose);
        assert_eq!(pose, rest);
        assert!((library.duration(ClipId::Dizzy) - 1.5).abs() < 1e-5);
    }

    #[test]
    fn a_crossfade_blends_between_the_clips_then_lets_the_old_go() {
        let asset = CreatureAsset::from_glb(FIXTURE).unwrap();
        let library = Library::new(&asset, &Meta::default());
        let rest = Pose::rest(&asset.skeleton);
        let face = FaceRig::new(&asset.skeleton);
        let crown = asset.skeleton.find("crown").unwrap();
        let mut mixer = Mixer::new(&rest, &face);
        mixer.base.push(
            Track::new(ClipId::IdleBreathe, Play::Loop, 0.0, 0.5, 0.0),
            0.0,
        );
        mixer.base.advance(0.0, &library, |_, _| {});
        mixer.base.push(
            Track::new(ClipId::ThinkLoop, Play::Loop, 0.0, 0.0, 0.2),
            0.2,
        );
        mixer.base.advance(0.0, &library, |_, _| {});
        mixer.base.advance(0.1, &library, |_, _| {});
        let mut pose = rest.clone();
        let masks = (vec![0.0; rest.locals.len()], vec![0.0; rest.locals.len()]);
        mixer.evaluate(&library, &rest, (&masks.0, &masks.1), &mut pose);
        let lift = pose.locals[crown].t.y - rest.locals[crown].t.y;
        assert!(lift > 0.001 && lift < 0.005, "half way: {lift}");
        mixer.base.advance(0.2, &library, |_, _| {});
        assert_eq!(mixer.base.tracks.len(), 1, "the old track is gone");
    }

    #[test]
    fn a_delayed_crossfade_waits_then_fades() {
        let asset = CreatureAsset::from_glb(FIXTURE).unwrap();
        let library = Library::new(&asset, &Meta::default());
        let mut layer = Layer::default();
        layer.push(
            Track::new(ClipId::IdleBreathe, Play::Loop, 1.0, 0.0, 0.0),
            0.0,
        );
        layer.push_after(
            Track::new(ClipId::ThinkLoop, Play::Loop, 1.0, 0.0, 0.2),
            0.2,
            0.1,
        );
        for _ in 0..3 {
            layer.advance(0.03, &library, |_, _| {});
        }
        assert_eq!(layer.weight_of(ClipId::IdleBreathe), 1.0, "it waits");
        for _ in 0..12 {
            layer.advance(0.03, &library, |_, _| {});
        }
        assert_eq!(layer.weight_of(ClipId::ThinkLoop), 1.0);
        assert_eq!(layer.tracks.len(), 1);
    }

    #[test]
    fn the_old_clip_and_the_new_cross_from_the_frame_end_at_any_frame_rate() {
        let asset = CreatureAsset::from_glb(FIXTURE).unwrap();
        let library = Library::new(&asset, &Meta::default());
        let weights = |dt: f32| {
            let mut layer = Layer::default();
            layer.push(
                Track::new(ClipId::IdleBreathe, Play::Loop, 1.0, 0.0, 0.0),
                0.0,
            );
            layer.advance(dt, &library, |_, _| {});
            layer.push(
                Track::new(ClipId::ThinkLoop, Play::Loop, 1.0, 0.0, 0.3),
                0.3,
            );
            // The frame the change comes in, then a sixth of a second.
            layer.advance(dt, &library, |_, _| {});
            for _ in 0..(1.0 / 6.0 / dt).round() as usize {
                layer.advance(dt, &library, |_, _| {});
            }
            (
                layer.weight_of(ClipId::IdleBreathe),
                layer.weight_of(ClipId::ThinkLoop),
            )
        };
        let (old, new) = weights(1.0 / 120.0);
        for dt in [1.0 / 30.0, 1.0 / 12.0] {
            let (o, n) = weights(dt);
            assert!((o - old).abs() < 1e-3, "dt {dt}: the old at {o}, not {old}");
            assert!((n - new).abs() < 1e-3, "dt {dt}: the new at {n}, not {new}");
        }
        // And a fade asked again each frame still goes on.
        let mut layer = Layer::default();
        layer.push(
            Track::new(ClipId::IdleBreathe, Play::Loop, 1.0, 0.0, 0.0),
            0.0,
        );
        for _ in 0..20 {
            layer.stop(0.2);
            layer.advance(1.0 / 30.0, &library, |_, _| {});
        }
        assert!(layer.tracks.is_empty(), "it faded out");
    }

    #[test]
    fn spans_cross_events_once_per_lap() {
        assert!(crossed(0.0, 0.1, 0.05, 1.0, Play::Once));
        assert!(!crossed(0.1, 0.2, 0.05, 1.0, Play::Once));
        // The event at the start fires with the track's first frame, not here.
        assert!(!crossed(0.0, 0.03, 0.0, 1.0, Play::Once));
        // A loop wrapping from 0.9 to 1.1 passes its event at 0.05.
        assert!(crossed(0.9, 1.1, 0.05, 1.0, Play::Loop));
        assert!(!crossed(0.1, 0.9, 0.05, 1.0, Play::Loop));
        assert!(crossed(0.6, 0.4, 0.5, 1.0, Play::Reverse));
    }
}
