//! Melow's little arms through the motion engine (docs/melow.md, "Its
//! arms"): driven through its walk, its jog, its turns and stops, held,
//! thrown, asleep and woken, its antics, the pointer's play, the music, a
//! petting, a long rest with its fidgets and its scenes and a remark, each
//! idle scene in turn, every frame, its hands never sink into its rind, its
//! forearms never pass through it, its hands never slip behind it where no
//! pose means them to (its lounges keep them behind its head), and its
//! elbows and its wrists never flip from one frame to the next, inside a
//! clip or across a blend.

use std::path::{Path, PathBuf};

use glam::{Mat4, Quat, Vec2, Vec3};
use wibble::creature::asset::CreatureAsset;
use wibble::creature::reaction::Reaction;
use wibble::creature::scene::{ActiveReaction, Antic, CreatureScene, Held, Mood, SceneActivity};
use wibble::motion::Animator;
use wibble::motion::meta::{ClipId, Meta};

const FPS: f32 = 30.0;
const PPM: f32 = 150.0;

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/creatures/melow")
}

fn melow() -> Option<(CreatureAsset, Meta)> {
    let glb = dir().join("melow.glb");
    if !glb.is_file() {
        eprintln!("{} not built yet: skipped", glb.display());
        return None;
    }
    let asset = CreatureAsset::load(&glb).unwrap();
    let meta = Meta::load(&dir().join("melow.meta.json")).unwrap();
    Some((asset, meta))
}

/// The melon at rest in glTF space (tools/blender/melow_spec.py `BODY_C`,
/// `BODY_R`, Blender (x, y, z) as (x, z, -y)): its middle and its radii.
const BODY_C: Vec3 = Vec3::new(0.0, 0.42, 0.0);
const BODY_R: Vec3 = Vec3::new(0.330, 0.300, 0.312);
/// Where its upper half rides the crown (`melow_rig.body_weights`).
const CROWN_BLEND: (f32, f32) = (0.33, 0.53);

/// The clips that put a hand behind it on purpose (behind its head as it
/// lounges, is held or sleeps, behind its back with a juice box): the
/// build's `melow_clips.BEHIND`, and its sunbathe, propped on its hands
/// behind it (now drawn among the idle scenes).
const BEHIND_MEANT: [ClipId; 14] = [
    ClipId::GrabbedKick,
    ClipId::GrabbedDangle,
    ClipId::GrabbedChill,
    ClipId::SleepEnter,
    ClipId::SleepLoop,
    ClipId::SleepLounge,
    ClipId::WakeUp,
    ClipId::PetLoop,
    ClipId::HandsBehindHead,
    ClipId::YawnStretchCool,
    ClipId::IdleStretch,
    ClipId::SipJuice,
    ClipId::EatBerry,
    ClipId::Sunbathe,
];
/// Frames a hand may stay behind once such a clip has gone (its fade).
const BEHIND_FADE: usize = 15;
/// No palm deeper in the rind than this (m): a pat, a sip.
const IN_RIND: f32 = 0.03;
/// No palm farther behind the melon's middle than this (m) but there.
const BEHIND: f32 = 0.10;
/// No elbow's bend turning more than this in a frame (degrees, bent): the
/// build's 60 for a clip, a little more across a quick blend.
const ELBOW_FLIP: f32 = 70.0;
/// No hand turning more than this in a frame (degrees): a whirl (a quick
/// reach to its glasses turns it up to about 95).
const WHIRL: f32 = 100.0;
/// A palm's jerk off the melon (m per frame per frame), reported.
const POP: f32 = 0.12;

/// One arm's joints and its palm at rest.
struct Arm {
    upper: usize,
    fore: usize,
    hand: usize,
    palm: Vec3,
}

struct Probe {
    cog: usize,
    crown: usize,
    arms: [Arm; 2],
}

impl Probe {
    fn new(asset: &CreatureAsset) -> Self {
        let sk = &asset.skeleton;
        let find = |n: &str| sk.joints.iter().position(|j| j.name == n).unwrap();
        let arm = |s: &str| {
            let hand = find(&format!("hand_{s}"));
            let socket = asset.socket(&format!("socket_hand_{s}")).unwrap();
            let rest = sk.joints[hand].inverse_bind.inverse();
            Arm {
                upper: find(&format!("arm_{s}_01")),
                fore: find(&format!("arm_{s}_02")),
                hand,
                palm: (rest * socket.local.matrix()).transform_point3(Vec3::ZERO),
            }
        };
        Self {
            cog: find("cog"),
            crown: find("crown"),
            arms: [arm("L"), arm("R")],
        }
    }
}

/// A frame's arm: the shoulder, the elbow, the wrist, the palm, in the
/// creature's space.
#[derive(Clone, Copy, Debug)]
struct ArmPose {
    shoulder: Vec3,
    elbow: Vec3,
    wrist: Vec3,
    palm: Vec3,
    /// The palm in the melon's rest frame (through the cog).
    body_palm: Vec3,
    /// The hand's turn in the melon's rest frame.
    turn: Quat,
}

/// A point of the posed melon's rest space: through the cog's skin, or the
/// crown's for its upper half, blended as its weights are.
fn to_rest(p: Vec3, cog: &Mat4, crown: &Mat4) -> Vec3 {
    let a = cog.inverse().transform_point3(p);
    let b = crown.inverse().transform_point3(p);
    let t = ((a.y - CROWN_BLEND.0) / (CROWN_BLEND.1 - CROWN_BLEND.0)).clamp(0.0, 1.0);
    let w = t * t * (3.0 - 2.0 * t);
    a.lerp(b, w)
}

/// How far `p` is inside the melon, metres (negative: outside).
fn depth(p: Vec3, cog: &Mat4, crown: &Mat4) -> f32 {
    let q = (to_rest(p, cog, crown) - BODY_C) / BODY_R;
    (1.0 - q.length()) * BODY_R.min_element()
}

/// Whether the melon hides `p` from the viewer (in front of it, +Z), and
/// how far behind its middle `p` is.
fn hidden(p: Vec3, cog: &Mat4) -> (bool, f32) {
    let inv = cog.inverse();
    let o = (inv.transform_point3(p) - BODY_C) / BODY_R;
    let d = inv.transform_vector3(Vec3::Z) / BODY_R;
    // |o + d t| = 1 for some t > 0
    let (a, b, c) = (d.dot(d), 2.0 * o.dot(d), o.dot(o) - 1.0);
    let disc = b * b - 4.0 * a * c;
    let hit = disc > 0.0 && (-b + disc.sqrt()) / (2.0 * a) > 0.0 && c > -1.0;
    let centre = cog.transform_point3(BODY_C);
    (hit, centre.z - p.z)
}

#[derive(Debug, Default)]
struct Tally {
    frames: usize,
    palm_inside: Vec<(usize, f32, String)>,
    fore_inside: Vec<(usize, f32, String)>,
    palm_hidden: Vec<(usize, f32, String)>,
    palm_behind: Vec<(usize, f32, String)>,
    elbow_flip: Vec<(usize, f32, String)>,
    twist_flip: Vec<(usize, f32, String)>,
    pop: Vec<(usize, f32, String)>,
}

impl Tally {
    fn line(&self, name: &str) -> String {
        fn worst(v: &[(usize, f32, String)]) -> String {
            v.iter()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(f, x, c)| format!("{} (max {x:.3} f{f} {c})", v.len()))
                .unwrap_or_else(|| "0".into())
        }
        format!(
            "{name:10} {:5} f: palm in {}, fore in {}, palm hidden {}, behind {}, elbow flip {}, whirl {}, pop {}",
            self.frames,
            worst(&self.palm_inside),
            worst(&self.fore_inside),
            worst(&self.palm_hidden),
            worst(&self.palm_behind),
            worst(&self.elbow_flip),
            worst(&self.twist_flip),
            worst(&self.pop),
        )
    }
}

struct Run<'a> {
    asset: &'a CreatureAsset,
    probe: Probe,
    animator: Animator,
    scene: CreatureScene,
    last: Option<[ArmPose; 2]>,
    before: Option<[ArmPose; 2]>,
    frame: usize,
    /// The last frame a hand may be behind it (a clip that means it, and
    /// its fade).
    meant_until: usize,
}

impl Run<'_> {
    fn play(
        &mut self,
        seconds: f32,
        tally: &mut Tally,
        mut step: impl FnMut(&mut CreatureScene, f32),
    ) {
        let dt = 1.0 / FPS;
        let mut t = 0.0;
        while t < seconds {
            step(&mut self.scene, t);
            self.scene.tick += 1;
            self.scene.activity_time += dt;
            if let Some(r) = &mut self.scene.reaction {
                r.age += dt;
            }
            let frame = self.animator.update(dt, &self.scene);
            let world = frame.pose.world(&self.asset.skeleton);
            let (base, over) = self.animator.clips();
            let clips = format!("{base:?}/{over:?}");
            self.measure(&world, base, over, &clips, tally);
            t += dt;
        }
    }

    fn measure(
        &mut self,
        world: &[Mat4],
        base: Option<ClipId>,
        over: Option<ClipId>,
        clips: &str,
        tally: &mut Tally,
    ) {
        let sk = &self.asset.skeleton;
        let skin = |j: usize| world[j] * sk.joints[j].inverse_bind;
        let (cog, crown) = (skin(self.probe.cog), skin(self.probe.crown));
        let head = |j: usize| world[j].transform_point3(Vec3::ZERO);
        let poses = self.probe.arms.each_ref().map(|a| ArmPose {
            shoulder: head(a.upper),
            elbow: head(a.fore),
            wrist: head(a.hand),
            palm: skin(a.hand).transform_point3(a.palm),
            body_palm: cog
                .inverse()
                .transform_point3(skin(a.hand).transform_point3(a.palm)),
            turn: (cog.inverse() * world[a.hand])
                .to_scale_rotation_translation()
                .1,
        });
        if [base, over]
            .into_iter()
            .flatten()
            .any(|c| BEHIND_MEANT.contains(&c))
        {
            self.meant_until = self.frame + BEHIND_FADE;
        }
        let meant = self.frame <= self.meant_until;
        tally.frames += 1;
        let f = self.frame;
        if let Ok(span) = std::env::var("MELOW_ARMS_TRACE") {
            let (a, b) = span.split_once('-').unwrap();
            if (a.parse().unwrap()..=b.parse().unwrap()).contains(&f) {
                let p = &poses[0];
                let n = (p.elbow - p.shoulder).cross(p.wrist - p.elbow);
                let bend = (p.elbow - p.shoulder)
                    .angle_between(p.wrist - p.elbow)
                    .to_degrees();
                let turn = self
                    .last
                    .map_or(0.0, |l| l[0].turn.angle_between(p.turn).to_degrees());
                let turn_r = self
                    .last
                    .map_or(0.0, |l| l[1].turn.angle_between(poses[1].turn).to_degrees());
                eprintln!(
                    "trace f{f} {clips} bend {bend:.0} n {:.2} wrist {:.3} turn L {turn:.0} R {turn_r:.0}",
                    n.normalize(),
                    cog.inverse().transform_point3(p.wrist)
                );
            }
        }
        for (i, p) in poses.iter().enumerate() {
            let side = if i == 0 { "L" } else { "R" };
            let tag = format!("{side} {clips}");
            let d = depth(p.palm, &cog, &crown) - 0.019;
            if d > IN_RIND {
                tally.palm_inside.push((f, d, tag.clone()));
            }
            // Along the forearm, not only its middle.
            let d = [0.3, 0.5, 0.7]
                .map(|k| depth(p.elbow.lerp(p.wrist, k), &cog, &crown) - 0.022)
                .into_iter()
                .fold(f32::MIN, f32::max);
            if d > 0.03 {
                tally.fore_inside.push((f, d, tag.clone()));
            }
            let (hid, behind) = hidden(p.palm, &cog);
            if hid && behind > 0.02 {
                tally.palm_hidden.push((f, behind, tag.clone()));
            }
            // behind its back half, where no clip playing means it
            let back = BODY_C.z - p.body_palm.z;
            if back > BEHIND && !meant {
                tally.palm_behind.push((f, back, tag.clone()));
            }
            if let Some(last) = self.last {
                let q = last[i];
                let bend = |a: &ArmPose| (a.elbow - a.shoulder).cross(a.wrist - a.elbow);
                let (n0, n1) = (bend(&q), bend(p));
                let deg = |a: Vec3, b: Vec3| {
                    a.normalize()
                        .dot(b.normalize())
                        .clamp(-1.0, 1.0)
                        .acos()
                        .to_degrees()
                };
                let bent = |a: &ArmPose, n: Vec3| {
                    n.length() / ((a.elbow - a.shoulder).length() * (a.wrist - a.elbow).length())
                        > 0.42
                };
                if bent(&q, n0) && bent(p, n1) {
                    let a = deg(n0, n1);
                    if a > ELBOW_FLIP {
                        tally.elbow_flip.push((f, a, tag.clone()));
                    }
                }
                let a = q.turn.angle_between(p.turn).to_degrees();
                if a > WHIRL {
                    tally.twist_flip.push((f, a, tag.clone()));
                }
                if let Some(before) = self.before {
                    let acc = (before[i].body_palm - 2.0 * q.body_palm + p.body_palm).length();
                    if acc > POP {
                        tally.pop.push((f, acc, tag.clone()));
                    }
                }
            }
        }
        self.before = self.last;
        self.last = Some(poses);
        self.frame += 1;
    }
}

fn react(scene: &mut CreatureScene, reaction: Reaction) {
    if scene.reaction.is_none() {
        scene.reaction = Some(ActiveReaction { reaction, age: 0.0 });
    }
}

fn walking(s: &mut CreatureScene, speed: f32, facing: f32) {
    s.activity = SceneActivity::Walking;
    s.facing = facing;
    let v = speed * facing.signum() * PPM;
    s.velocity = Vec2::new(v, 0.0);
    s.position.x += v / FPS;
}

fn resting(s: &mut CreatureScene) {
    s.activity = SceneActivity::Idle;
    s.velocity = Vec2::ZERO;
    s.position.y = 0.0;
    s.held = None;
}

/// Every situation, its name and its tally.
fn situations(asset: &CreatureAsset, meta: &Meta) -> Vec<(&'static str, Tally)> {
    let mut run = Run {
        asset,
        probe: Probe::new(asset),
        animator: Animator::with_meta(asset, meta.clone()),
        scene: CreatureScene {
            size: 1.0,
            facing: 1.0,
            ..CreatureScene::default()
        },
        last: None,
        before: None,
        frame: 0,
        meant_until: 0,
    };
    let mut out = Vec::new();
    let mut t = Tally::default();
    run.play(1.0, &mut t, |s, _| resting(s));
    for speed in [0.18, 0.3, 0.45] {
        run.play(3.0, &mut t, |s, _| walking(s, speed, 1.0));
        run.play(2.0, &mut t, |s, _| resting(s));
        run.play(1.37, &mut t, |s, _| walking(s, speed, 1.0));
        run.play(2.0, &mut t, |s, _| resting(s));
    }
    out.push(("stroll", t));
    let mut t = Tally::default();
    run.play(3.0, &mut t, |s, _| walking(s, 0.9, 1.0));
    run.play(1.0, &mut t, |s, _| walking(s, 0.18, 1.0));
    run.play(3.0, &mut t, |s, tt| {
        walking(s, 0.18, (1.0 - (tt - 1.0).max(0.0) / 0.3).max(-1.0))
    });
    run.play(2.0, &mut t, |s, _| walking(s, 1.4, -1.0));
    run.play(2.0, &mut t, |s, _| resting(s));
    out.push(("jog, turn", t));
    let mut t = Tally::default();
    run.play(1.5, &mut t, |s, tt| {
        s.activity = SceneActivity::Held;
        s.held = Some(Held::default());
        s.position = Vec2::new(300.0 + (tt * 9.0).sin() * 120.0, 400.0);
    });
    run.play(2.5, &mut t, |_, _| {});
    out.push(("carried", t));
    let mut t = Tally::default();
    run.play(0.4, &mut t, |s, tt| {
        s.activity = SceneActivity::Falling;
        s.held = None;
        s.velocity = Vec2::new(0.0, -12.0 * PPM);
        s.position.y = (300.0 - tt * 12.0 * PPM).max(10.0);
    });
    run.play(3.0, &mut t, |s, _| resting(s));
    run.play(0.5, &mut t, |s, tt| {
        s.activity = SceneActivity::Falling;
        s.velocity = Vec2::new(0.0, -3.0 * PPM);
        s.position.y = (100.0 - tt * 3.0 * PPM).max(0.0);
    });
    run.play(2.0, &mut t, |s, _| resting(s));
    out.push(("thrown", t));
    let mut t = Tally::default();
    run.play(3.0, &mut t, |s, _| react(s, Reaction::Sleepy));
    run.scene.reaction = None;
    run.play(50.0, &mut t, |s, _| s.activity = SceneActivity::Sleeping);
    run.play(4.0, &mut t, |s, _| resting(s));
    out.push(("sleep", t));
    let mut t = Tally::default();
    for antic in Antic::IDLE {
        for _ in 0..2 {
            run.play(antic.seconds() as f32, &mut t, |s, _| s.antic = Some(antic));
            run.play(1.0, &mut t, |s, _| s.antic = None);
        }
    }
    out.push(("antics", t));
    let mut t = Tally::default();
    run.play(1.5, &mut t, |s, _| react(s, Reaction::Remark));
    run.scene.reaction = None;
    run.play(2.0, &mut t, |s, _| react(s, Reaction::MeetingSoon));
    run.scene.reaction = None;
    run.play(1.0, &mut t, |s, _| resting(s));
    out.push(("remark", t));
    let mut t = Tally::default();
    run.play(4.0, &mut t, |s, _| {
        s.pointer = Some(Vec2::new(0.8 * PPM, 0.8 * PPM))
    });
    run.play(4.0, &mut t, |s, _| {
        s.pointer = Some(Vec2::new(0.4 * PPM, 0.5 * PPM))
    });
    run.scene.pointer = None;
    out.push(("pointer", t));
    let mut t = Tally::default();
    run.play(8.0, &mut t, |s, _| {
        s.mood = Mood {
            music_bpm: Some(100.0),
            ..Mood::default()
        };
    });
    run.scene.mood = Mood::default();
    run.play(2.0, &mut t, |s, _| s.petting = 1.0);
    run.play(2.0, &mut t, |s, _| s.petting = 0.0);
    out.push(("music, pet", t));
    let mut t = Tally::default();
    run.play(900.0, &mut t, |s, _| resting(s));
    out.push(("long rest", t));
    // Each idle scene once, asked for in turn, with a rest after it.
    let mut t = Tally::default();
    for clip in run.animator.idle_scenes() {
        run.animator.play_scene(clip);
        let seconds = asset.clip(clip.name()).map_or(3.0, |c| c.duration);
        run.play(seconds + 1.5, &mut t, |s, _| resting(s));
    }
    out.push(("idle scenes", t));
    out
}

#[test]
fn its_arms_read_through_the_engine() {
    let Some((asset, mut meta)) = melow() else {
        return;
    };
    if std::env::var("MELOW_ARMS_BONE_BY_BONE").is_ok() {
        // the blends bone by bone, as before the meta listed its arms (to compare)
        meta.arms = None;
    }
    let mut fails = Vec::new();
    for (name, tally) in situations(&asset, &meta) {
        eprintln!("{}", tally.line(name));
        for (what, v) in [
            ("a palm in the rind", &tally.palm_inside),
            ("a forearm through the melon", &tally.fore_inside),
            (
                "a hand behind it where no clip means it",
                &tally.palm_behind,
            ),
            ("an elbow flipping", &tally.elbow_flip),
            ("a hand whirling", &tally.twist_flip),
        ] {
            if let Some((f, x, c)) = v.iter().max_by(|a, b| a.1.total_cmp(&b.1)) {
                fails.push(format!("{name}: {what} ({x:.3} at frame {f}, {c})"));
            }
        }
        if std::env::var("MELOW_ARMS_DETAIL").is_ok() {
            for (what, v) in [
                ("pop", &tally.pop),
                ("twist", &tally.twist_flip),
                ("elbow", &tally.elbow_flip),
                ("in", &tally.palm_inside),
                ("fore", &tally.fore_inside),
                ("hidden", &tally.palm_hidden),
                ("behind", &tally.palm_behind),
            ] {
                let mut v = v.clone();
                v.sort_by(|a, b| b.1.total_cmp(&a.1));
                for (f, x, c) in v.iter().take(6) {
                    eprintln!("    {what} f{f} {x:.3} {c}");
                }
            }
        }
    }
    assert!(fails.is_empty(), "its arms:\n  {}", fails.join("\n  "));
}
