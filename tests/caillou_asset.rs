//! Caillou, the second kind of wibble, as its Blender build exports it
//! (tools/blender/build_caillou.py): checked against its reference the way
//! the jelly's asset is, its meta read by the motion engine, and the engine
//! driving it through every activity and reaction without a hitch.

use std::path::{Path, PathBuf};

use glam::{Vec2, Vec3};
use wibble::creature::asset::{CreatureAsset, MaterialKind, Side};
use wibble::creature::kind::CAILLOU;
use wibble::creature::play::Action;
use wibble::creature::pose::{Pose, socket_matrix, socket_position};
use wibble::creature::reaction::Reaction;
use wibble::creature::scene::{
    ActiveReaction, Antic, CreatureScene, Held, Mood, SceneActivity, ToyLook,
};
use wibble::motion::Animator;
use wibble::motion::meta::{ClipId, Meta};

const FPS: f32 = 30.0;

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/creatures/caillou")
}

/// The built Caillou, or `None` before the asset track has built it.
fn caillou() -> Option<(CreatureAsset, Meta)> {
    let glb = dir().join("caillou.glb");
    if !glb.is_file() {
        eprintln!("{} not built yet: skipped", glb.display());
        return None;
    }
    let asset = CreatureAsset::load(&glb).unwrap();
    let meta = Meta::load(&dir().join("caillou.meta.json")).unwrap();
    Some((asset, meta))
}

/// tools/blender/caillou_spec.py: every bone and its parent.
const BONES: [(&str, Option<&str>); 24] = [
    ("root", None),
    ("cog", Some("root")),
    ("geode", Some("cog")),
    ("crystal_mid", Some("geode")),
    ("crystal_L", Some("geode")),
    ("crystal_R", Some("geode")),
    ("crystal_back", Some("geode")),
    ("eye_L", Some("cog")),
    ("eye_R", Some("cog")),
    ("arm_L_01", Some("cog")),
    ("hand_L", Some("arm_L_01")),
    ("arm_R_01", Some("cog")),
    ("hand_R", Some("arm_R_01")),
    ("leg_L", Some("cog")),
    ("foot_L", Some("leg_L")),
    ("leg_R", Some("cog")),
    ("foot_R", Some("leg_R")),
    ("pebble", Some("cog")),
    ("ctrl_gaze", Some("root")),
    ("ctrl_lid_L", Some("root")),
    ("ctrl_lid_R", Some("root")),
    ("ctrl_mouth", Some("root")),
    ("ctrl_fx", Some("root")),
    ("ctrl_geode", Some("root")),
];

/// Each socket, its bone, where it is at rest in glTF space and, for a
/// contact, the way its +Y points. The jelly's nine names, Caillou's places,
/// and its palms, where it holds its toys in its own play.
const SOCKETS: [(&str, &str, Vec3, Option<Vec3>); 11] = [
    ("socket_mouth", "cog", Vec3::new(0.0, 0.372, 0.2496), None),
    (
        "socket_hand_L",
        "hand_L",
        Vec3::new(0.4299, 0.2281, 0.031),
        None,
    ),
    (
        "socket_hand_R",
        "hand_R",
        Vec3::new(-0.4299, 0.2281, 0.031),
        None,
    ),
    ("socket_grab", "cog", Vec3::new(0.0, 0.6, 0.0), None),
    (
        "socket_cling_L",
        "cog",
        Vec3::new(0.3412, 0.36, 0.0),
        Some(Vec3::new(1.0, 0.0, 0.0)),
    ),
    (
        "socket_cling_R",
        "cog",
        Vec3::new(-0.3412, 0.36, 0.0),
        Some(Vec3::new(-1.0, 0.0, 0.0)),
    ),
    (
        "socket_cling_top",
        "crystal_mid",
        Vec3::new(0.0, 0.8105, 0.0782),
        Some(Vec3::new(0.0, 1.0, 0.0)),
    ),
    (
        "socket_bubble",
        "geode",
        Vec3::new(0.0, 0.6774, 0.0631),
        None,
    ),
    ("socket_chat", "cog", Vec3::new(0.0, 0.9, 0.0), None),
    (
        "socket_palm_L",
        "hand_L",
        Vec3::new(0.3972, 0.254, 0.0264),
        None,
    ),
    (
        "socket_palm_R",
        "hand_R",
        Vec3::new(-0.3972, 0.254, 0.0264),
        None,
    ),
];

/// The clips of its own play with its toys (docs/caillou.md, "Its play"),
/// each in a slot of `ClipId::OWN`, and their frames.
const PLAY_CLIPS: [(&str, u32); 12] = [
    ("pebble_notice", 54),
    ("pebble_poke", 72),
    ("pebble_roll", 96),
    ("pebble_polish", 150),
    ("pebble_cuddle", 132),
    ("pebble_bye", 66),
    ("toy_sigh", 48),
    ("shards_notice", 54),
    ("shard_nibble", 102),
    ("shard_light", 114),
    ("shard_secret", 108),
    ("shards_glow", 72),
];

/// The clips only Caillou has, and their frames.
const OWN_CLIPS: [(&str, u32); 26] = [
    ("roll_start", 14),
    ("roll_stop", 24),
    ("stumble_catch", 40),
    ("land_heavy", 40),
    ("shy_peek", 84),
    ("shy_hide_loop", 60),
    ("dare_touch", 72),
    ("happy_glow", 48),
    ("blush_shy", 54),
    ("delighted_bristle", 36),
    ("grabbed_panic_loop", 24),
    ("dust_off", 60),
    ("sleep_turn", 90),
    ("idle_polish", 96),
    ("idle_rock_back", 90),
    ("fall_brace", 8),
    ("wake_shy", 66),
    ("idle_juggle", 90),
    ("idle_roll_fun", 84),
    ("watch_glance", 45),
    ("idle_crystal_count", 165),
    ("idle_nod_off", 156),
    ("idle_rumble_blame", 144),
    ("idle_wave_mistake", 132),
    ("idle_growth_spurt", 150),
    ("idle_just_a_rock", 168),
];

#[test]
fn the_built_caillou_follows_its_reference() {
    let Some((asset, meta)) = caillou() else {
        return;
    };
    let skeleton = &asset.skeleton;
    for (bone, parent) in BONES {
        let joint = skeleton.find(bone).unwrap_or_else(|| panic!("bone {bone}"));
        let found = skeleton.joints[joint]
            .parent
            .map(|p| skeleton.joints[p].name.as_str());
        assert_eq!(found, parent, "{bone}'s parent");
    }
    assert_eq!(skeleton.joints.len(), BONES.len(), "no other bones");
    assert_eq!(skeleton.skin_joints, BONES.len(), "every bone in the skin");
    let world = Pose::rest(skeleton).world(skeleton);
    for (name, bone, at, normal) in SOCKETS {
        let socket = asset
            .socket(name)
            .unwrap_or_else(|| panic!("socket {name}"));
        assert_eq!(skeleton.joints[socket.joint].name, bone, "{name}'s bone");
        let found = socket_position(&world, socket);
        assert!((found - at).length() < 1e-3, "{name} at {found}, not {at}");
        if let Some(normal) = normal {
            let up = socket_matrix(&world, socket)
                .transform_vector3(Vec3::Y)
                .normalize_or_zero();
            assert!(up.dot(normal) > 0.999, "{name}'s +Y is {up}, not {normal}");
        }
    }
    // Every clip of the jelly's table, as long as the table says (the
    // behaviour times the antics by it), and Caillou's own.
    let table = Meta::default();
    let shared = ClipId::ALL
        .iter()
        .filter(|id| id.shared())
        .map(|&id| (id.name(), table.clip(id).frames));
    // The engine knows Caillou's own clips, as long as they are (from its
    // roll's start; Tiggy's come after them).
    let own: Vec<_> = ClipId::ALL
        .iter()
        .filter(|id| (ClipId::RollStart.index()..ClipId::StalkCrouch.index()).contains(&id.index()))
        .map(|&id| (id.name(), table.clip(id).frames))
        .collect();
    assert_eq!(own, OWN_CLIPS);
    for (name, frames) in shared.chain(OWN_CLIPS) {
        let clip = asset.clip(name).unwrap_or_else(|| panic!("clip {name}"));
        let expected = frames as f32 / FPS;
        // Its dance is a phrase of its own length (ClipId::keeps_length).
        let built = (clip.duration * FPS).round() as u32;
        let phrase = name == "dance_loop" && ClipId::DanceLoop.keeps_length(built, frames);
        assert!(
            phrase || (clip.duration - expected).abs() <= 1.0 / FPS,
            "{name}: {}",
            clip.duration
        );
    }
    for (name, frames) in PLAY_CLIPS {
        let clip = asset.clip(name).unwrap_or_else(|| panic!("clip {name}"));
        let expected = frames as f32 / FPS;
        // Its dance is a phrase of its own length (ClipId::keeps_length).
        let built = (clip.duration * FPS).round() as u32;
        let phrase = name == "dance_loop" && ClipId::DanceLoop.keeps_length(built, frames);
        assert!(
            phrase || (clip.duration - expected).abs() <= 1.0 / FPS,
            "{name}: {}",
            clip.duration
        );
        assert!(meta.find(name).is_some_and(ClipId::is_own), "{name}'s slot");
    }
    let shared = ClipId::ALL.iter().filter(|id| id.shared()).count();
    assert_eq!(
        asset.clips.len(),
        shared + OWN_CLIPS.len() + PLAY_CLIPS.len()
    );
    let materials: Vec<&MaterialKind> = asset.primitives.iter().map(|p| &p.material).collect();
    for kind in [
        MaterialKind::Body,
        MaterialKind::Feet,
        MaterialKind::Eye(Some(Side::Left)),
        MaterialKind::Eye(Some(Side::Right)),
        MaterialKind::Other("M_crystal".into()),
    ] {
        assert!(materials.contains(&&kind), "material {kind:?}");
    }
    let body = asset
        .primitives
        .iter()
        .find(|p| p.material == MaterialKind::Body)
        .unwrap();
    assert!(
        !body.uv1.is_empty() && !body.colors.is_empty(),
        "body UV1 and COLOR_0"
    );
    // A stone: the whole shell rides the cog alone.
    let cog = skeleton.find("cog").unwrap() as u16;
    for (joints, weights) in body.joints.iter().zip(&body.weights) {
        let main = (0..4)
            .max_by(|&a, &b| weights[a].total_cmp(&weights[b]))
            .unwrap();
        assert!(
            joints[main] == cog && weights[main] > 0.999,
            "the shell is rigid"
        );
    }
    let crystals = asset
        .primitives
        .iter()
        .find(|p| p.material == MaterialKind::Other("M_crystal".into()))
        .unwrap();
    assert!(
        !crystals.colors.is_empty(),
        "the crystals carry their ids in COLOR_0"
    );
    let top = asset
        .primitives
        .iter()
        .flat_map(|p| p.positions.iter())
        .fold(f32::MIN, |top, p| top.max(p.y));
    assert!(
        (top - 0.812).abs() <= 0.01,
        "0.81 m tall, crystals included: {top}"
    );
    // No clip squashes the shell past 3 percent.
    let (low, high) = meta.squash_limits;
    assert!((low - 0.97).abs() < 1e-6 && (high - 1.03).abs() < 1e-6);
    let mut pose = Pose::rest(skeleton);
    for clip in &asset.clips {
        let mut t = 0.0;
        while t <= clip.duration {
            clip.sample(t, &mut pose);
            let s = pose.locals[cog as usize].s;
            assert!(
                s.min_element() >= low - 1e-3 && s.max_element() <= high + 1e-3,
                "{} squashes the stone to {s} at {t}",
                clip.name
            );
            t += 1.0 / FPS;
        }
    }
}

#[test]
fn the_motion_engine_reads_caillous_meta() {
    let Some((_, meta)) = caillou() else {
        return;
    };
    assert_eq!(meta.fps, FPS);
    assert!(meta.simulation_owned.is_empty(), "no springs on a stone");
    assert_eq!(meta.walk_speed, 0.25);
    assert_eq!((meta.hole_counter, meta.eye_counter), (0.0, 0.0));
    let table = Meta::default();
    // The slots hold its own play's clips, as long as they are.
    for id in ClipId::ALL.into_iter().filter(|id| !id.is_own()) {
        let (built, documented) = (meta.clip(id), table.clip(id));
        assert!(
            id.keeps_length(built.frames, documented.frames),
            "{}: {}",
            id.name(),
            built.frames
        );
        assert_eq!(built.looping, documented.looping, "{}", id.name());
        assert_eq!(built.layers, documented.layers, "{}", id.name());
    }
    assert!(meta.clip(ClipId::SadDroop).hold_last);
    for (name, frames) in PLAY_CLIPS {
        let id = meta.find(name).unwrap_or_else(|| panic!("{name}"));
        assert_eq!(meta.clip(id).frames, frames, "{name}");
        assert!(!meta.clip(id).looping, "{name}");
    }
}

#[test]
fn the_motion_engine_drives_caillou_through_everything() {
    let Some((asset, meta)) = caillou() else {
        return;
    };
    let mut animator = Animator::with_meta(&asset, meta);
    let activities = [
        SceneActivity::Idle,
        SceneActivity::Walking,
        SceneActivity::Rolling,
        SceneActivity::Sleeping,
        SceneActivity::Held,
        SceneActivity::Falling,
        SceneActivity::Eating,
        SceneActivity::Chasing,
        SceneActivity::Hiccuping,
        SceneActivity::ChasingHoop,
        SceneActivity::Playing,
    ];
    let reactions = [
        None,
        Some(Reaction::Surprised),
        Some(Reaction::Delighted),
        Some(Reaction::Done),
        Some(Reaction::Nudge),
        Some(Reaction::Sleepy),
        Some(Reaction::Thinking),
    ];
    let dt = 1.0 / 60.0;
    let mut scene = CreatureScene::default();
    for (i, activity) in activities.iter().enumerate() {
        scene.activity = *activity;
        scene.activity_time = 0.0;
        scene.velocity = if *activity == SceneActivity::Walking {
            Vec2::new(0.25 * 150.0, 0.0)
        } else {
            Vec2::ZERO
        };
        scene.held = (*activity == SceneActivity::Held).then(Held::default);
        scene.reaction =
            reactions[i % reactions.len()].map(|reaction| ActiveReaction { reaction, age: 0.0 });
        scene.mood = Mood::default();
        for _ in 0..120 {
            scene.tick += 1;
            scene.activity_time += dt;
            if let Some(r) = &mut scene.reaction {
                r.age += dt;
            }
            let frame = animator.update(dt, &scene);
            assert_eq!(frame.skin.len(), asset.skeleton.skin_joints);
            assert!(
                frame.skin.iter().all(|m| m.is_finite()) && frame.model.is_finite(),
                "{activity:?}: a matrix went wild"
            );
            assert!(
                frame
                    .pose
                    .locals
                    .iter()
                    .all(|t| t.t.is_finite() && t.r.is_finite() && t.s.is_finite()),
                "{activity:?}: a bone went wild"
            );
            assert!(frame.face.gaze.iter().all(|g| g.is_finite()));
        }
    }
}

/// Runs `scene` for `seconds` at 30 fps, `step` changing it each frame,
/// and gathers every clip the base and the overlay played.
fn play(
    animator: &mut Animator,
    scene: &mut CreatureScene,
    seconds: f32,
    mut step: impl FnMut(&mut CreatureScene, f32),
) -> Vec<ClipId> {
    let dt = 1.0 / 30.0;
    let mut seen = Vec::new();
    let mut t = 0.0;
    while t < seconds {
        step(scene, t);
        scene.tick += 1;
        scene.activity_time += dt;
        if let Some(r) = &mut scene.reaction {
            r.age += dt;
        }
        animator.update(dt, scene);
        let (base, over) = animator.clips();
        for clip in [base, over].into_iter().flatten() {
            if !seen.contains(&clip) {
                seen.push(clip);
            }
        }
        t += dt;
    }
    seen
}

/// Every scene that brings out one of Caillou's own clips, with the
/// clips it should bring out.
fn own_clip_scenes(animator: &mut Animator) -> Vec<(&'static str, Vec<ClipId>, Vec<ClipId>)> {
    let ppm = 150.0;
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    let mut out = Vec::new();
    play(animator, &mut scene, 1.0, |_, _| {});
    // In a hurry: tucked in, rolled, popped out.
    let mut seen = play(animator, &mut scene, 2.0, |s, _| {
        s.activity = SceneActivity::Rolling;
        s.velocity = Vec2::new(1.6 * ppm, 0.0);
        s.position.x += 1.6 * ppm / 30.0;
    });
    seen.extend(play(animator, &mut scene, 1.5, |s, _| {
        s.activity = SceneActivity::Idle;
        s.velocity = Vec2::ZERO;
    }));
    out.push((
        "roll",
        seen,
        vec![ClipId::RollStart, ClipId::RollLoop, ClipId::RollStop],
    ));
    // Carried fast: panic, then a dangle once carried slowly.
    let mut seen = play(animator, &mut scene, 1.5, |s, t| {
        s.activity = SceneActivity::Held;
        s.held = Some(Held::default());
        s.position = Vec2::new(300.0 + (t * 9.0).sin() * 120.0, 400.0);
    });
    seen.extend(play(animator, &mut scene, 1.5, |_, _| {}));
    out.push((
        "carried",
        seen,
        vec![ClipId::GrabbedPanicLoop, ClipId::GrabbedDangle],
    ));
    // Thrown down hard: it braces for the floor, a heavy landing, then it
    // dusts itself off.
    let mut seen = play(animator, &mut scene, 0.4, |s, t| {
        s.activity = SceneActivity::Falling;
        s.held = None;
        s.velocity = Vec2::new(0.0, -12.0 * ppm);
        s.position.y = (300.0 - t * 12.0 * ppm).max(10.0);
    });
    seen.extend(play(animator, &mut scene, 4.0, |s, _| {
        s.activity = SceneActivity::Idle;
        s.velocity = Vec2::ZERO;
        s.position.y = 0.0;
    }));
    out.push((
        "thrown",
        seen,
        vec![ClipId::FallBrace, ClipId::LandHeavy, ClipId::DustOff],
    ));
    // Petted: a blush, the pet, a glow after.
    let mut seen = play(animator, &mut scene, 4.0, |s, _| s.petting = 1.0);
    seen.extend(play(animator, &mut scene, 2.5, |s, _| s.petting = 0.0));
    out.push((
        "petted",
        seen,
        vec![ClipId::BlushShy, ClipId::PetLoop, ClipId::HappyGlow],
    ));
    // A pointer that lingers by it: a peek, its face hidden, a dared touch.
    let seen = play(animator, &mut scene, 12.0, |s, _| {
        s.pointer = Some(Vec2::new(0.45 * ppm, 0.5 * ppm));
    });
    out.push((
        "shy",
        seen,
        vec![ClipId::ShyPeek, ClipId::ShyHideLoop, ClipId::DareTouch],
    ));
    scene.pointer = None;
    // Delighted: the crystals bristle open.
    let seen = play(animator, &mut scene, 1.5, |s, _| {
        if s.reaction.is_none() {
            s.reaction = Some(ActiveReaction {
                reaction: Reaction::Delighted,
                age: 0.0,
            });
        }
    });
    scene.reaction = None;
    out.push(("delighted", seen, vec![ClipId::DelightedBristle]));
    // A long sleep: it stirs, and wakes up shy.
    let mut seen = play(animator, &mut scene, 50.0, |s, _| {
        s.activity = SceneActivity::Sleeping;
    });
    seen.extend(play(animator, &mut scene, 3.0, |s, _| {
        s.activity = SceneActivity::Idle;
    }));
    out.push(("asleep", seen, vec![ClipId::SleepTurn, ClipId::WakeShy]));
    // A meeting soon: a glance at its wrist.
    let seen = play(animator, &mut scene, 1.8, |s, _| {
        if s.reaction.is_none() {
            s.reaction = Some(ActiveReaction {
                reaction: Reaction::MeetingSoon,
                age: 0.0,
            });
        }
    });
    scene.reaction = None;
    out.push(("meeting", seen, vec![ClipId::WatchGlance]));
    // The behaviour picks the same antics again: its own acts take turns
    // with the shared ones (a juggle where the jelly balances, a roll for
    // fun where it peeks round).
    let mut seen = Vec::new();
    for antic in [Antic::Balance, Antic::PeekAround] {
        for _ in 0..2 {
            seen.extend(play(
                animator,
                &mut scene,
                antic.seconds() as f32,
                |s, _| {
                    s.antic = Some(antic);
                },
            ));
            seen.extend(play(animator, &mut scene, 1.0, |s, _| s.antic = None));
        }
    }
    out.push((
        "antics",
        seen,
        vec![
            ClipId::IdleBalance,
            ClipId::IdleJuggle,
            ClipId::IdlePeek,
            ClipId::IdleRollFun,
        ],
    ));
    // A long rest: its idle scenes, each once before any again.
    let seen = play(animator, &mut scene, 1800.0, |s, _| {
        s.activity = SceneActivity::Idle;
    });
    out.push((
        "idle",
        seen,
        vec![
            ClipId::IdlePolish,
            ClipId::IdleRockBack,
            ClipId::IdleCrystalCount,
            ClipId::IdleNodOff,
            ClipId::IdleRumbleBlame,
            ClipId::IdleWaveMistake,
            ClipId::IdleGrowthSpurt,
            ClipId::IdleJustARock,
        ],
    ));
    // A long walk: a stumble.
    let seen = play(animator, &mut scene, 120.0, |s, _| {
        s.activity = SceneActivity::Walking;
        s.velocity = Vec2::new(0.25 * ppm, 0.0);
        s.position.x += 0.25 * ppm / 30.0;
    });
    out.push(("walk", seen, vec![ClipId::StumbleCatch]));
    out
}

#[test]
fn caillou_plays_its_own_clips_and_the_jelly_never_does() {
    let Some((asset, meta)) = caillou() else {
        return;
    };
    let mut animator = Animator::with_meta(&asset, meta);
    for (name, seen, expected) in own_clip_scenes(&mut animator) {
        for clip in expected {
            assert!(seen.contains(&clip), "{name}: no {clip:?} in {seen:?}");
        }
    }
    let jelly = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/creatures/jelly/jelly.glb");
    if !jelly.is_file() {
        return;
    }
    let mut animator = Animator::new(&CreatureAsset::load(&jelly).unwrap());
    for (name, seen, _) in own_clip_scenes(&mut animator) {
        assert!(
            seen.iter()
                .all(|clip| clip.index() < ClipId::RollStart.index()),
            "the jelly played a caillou's clip ({name}): {seen:?}"
        );
    }
}

#[test]
fn a_stone_rocks_on_its_feet_when_it_stops_then_settles() {
    let Some((asset, meta)) = caillou() else {
        return;
    };
    let mut animator = Animator::with_meta(&asset, meta);
    let root = asset.skeleton.find("root").unwrap();
    let ppm = 150.0;
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    // Its lean in the screen plane: where its root's up points.
    let lean = |animator: &mut Animator, scene: &CreatureScene| {
        let frame = animator.update(1.0 / FPS, scene);
        let up = frame.pose.world(&asset.skeleton)[root].y_axis;
        (-up.x).atan2(up.y)
    };
    for _ in 0..60 {
        scene.activity = SceneActivity::Walking;
        scene.velocity = Vec2::new(0.25 * ppm, 0.0);
        scene.position.x += 0.25 * ppm / FPS;
        lean(&mut animator, &scene);
    }
    scene.activity = SceneActivity::Idle;
    scene.velocity = Vec2::ZERO;
    let after: Vec<f32> = (0..75).map(|_| lean(&mut animator, &scene)).collect();
    let most = after[..12].iter().cloned().fold(0.0f32, |m, a| m.max(-a));
    assert!(
        most > 1.5f32.to_radians(),
        "its top runs on past the stop: {most}"
    );
    assert!(
        after[60..].iter().all(|a| a.abs() < 0.3f32.to_radians()),
        "and it settles: {:?}",
        &after[60..]
    );
}

/// Its feet never go through the floor once they are out: after a roll,
/// as it pops out onto them (the shell lowered by the roll eases back up
/// as the legs unfold), and through the dance's spin.
#[test]
fn its_feet_stay_on_the_floor_after_a_roll_and_in_the_dance() {
    let Some((asset, meta)) = caillou() else {
        return;
    };
    let feet = ["foot_L", "foot_R"].map(|name| asset.skeleton.find(name).unwrap());
    // The lowest foot bone's height in window points, over its height
    // standing still.
    let lowest = |animator: &mut Animator, scene: &CreatureScene| {
        let frame = animator.update(1.0 / FPS, scene);
        let world = frame.pose.world(&asset.skeleton);
        feet.iter()
            .map(|&j| frame.model.transform_point3(world[j].w_axis.truncate()).y)
            .fold(f32::INFINITY, f32::min)
    };
    let mut animator = Animator::with_meta(&asset, meta.clone());
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    let standing = lowest(&mut animator, &scene);
    let tick = |scene: &mut CreatureScene, vx: f32| {
        scene.tick += 1;
        scene.velocity = Vec2::new(vx, 0.0);
        scene.position.x += vx / FPS;
    };
    // A long walk at 240 pt/s rolls, then slows to a waddle and stops.
    for _ in 0..60 {
        tick(&mut scene, 240.0);
        scene.activity = SceneActivity::Walking;
        lowest(&mut animator, &scene);
    }
    let mut worst = f32::INFINITY;
    for i in 0..90 {
        let vx = if i < 60 { 28.0 } else { 0.0 };
        tick(&mut scene, vx);
        scene.activity = if i < 60 {
            SceneActivity::Walking
        } else {
            SceneActivity::Idle
        };
        let y = lowest(&mut animator, &scene);
        if animator.base() != wibble::motion::Base::Roll {
            worst = worst.min(y - standing);
        }
    }
    assert!(
        worst > -3.0,
        "after the roll, a foot {worst} pt under the floor"
    );
    // Dancing at 120 bpm: two spins.
    let mut animator = Animator::with_meta(&asset, meta);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    scene.mood.music_bpm = Some(120.0);
    let mut worst = f32::INFINITY;
    for _ in 0..(18.0 * FPS) as usize {
        scene.tick += 1;
        worst = worst.min(lowest(&mut animator, &scene) - standing);
    }
    assert!(worst > -3.0, "dancing, a foot {worst} pt under the floor");
}

/// Its dance is a phrase of its own, four bars at 120 bpm (docs/caillou.md,
/// "Its dance"): the engine's heavy spin comes once a phrase, turning from
/// beat 14 to 15.5 (`STONE_SPIN`), and the clip lands it on its frame 0.
#[test]
fn it_dances_a_four_bar_phrase() {
    let Some((asset, meta)) = caillou() else {
        return;
    };
    let dance = meta.clip(ClipId::DanceLoop);
    assert_eq!(dance.frames, 240, "sixteen beats of 15 frames");
    assert!(ClipId::DanceLoop.keeps_length(dance.frames, 30));
    let mut animator = Animator::with_meta(&asset, meta);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        mood: Mood {
            music_bpm: Some(120.0),
            ..Mood::default()
        },
        ..CreatureScene::default()
    };
    // Upside down (the spin's middle) at these times, seconds.
    let dt = 1.0 / FPS;
    let mut flips = Vec::new();
    let mut started = None;
    let mut t = 0.0;
    while t < 17.0 {
        scene.tick += 1;
        let frame = animator.update(dt, &scene);
        if started.is_none() && animator.clips().0 == Some(ClipId::DanceLoop) {
            started = Some(t);
        }
        let up = frame.model.transform_vector3(Vec3::Y).normalize();
        if up.y < -0.5 && flips.last().is_none_or(|&f: &f32| t - f > 1.0) {
            flips.push(t);
        }
        t += dt;
    }
    let started = started.expect("it dances");
    let phrase = 240.0 / FPS;
    assert_eq!(
        flips.len(),
        1,
        "the spin is rare: once, in the second phrase: {flips:?}"
    );
    for (k, flip) in flips.iter().enumerate() {
        let into = flip - started - (k + 1) as f32 * phrase;
        // The heavy turn starts on beat 14 (7 s), half way round about
        // beat 14.75.
        assert!(
            (7.1..7.6).contains(&into),
            "spin {k} at {into} s into its phrase"
        );
    }
}

/// Thrown to the top, it hangs by a mitten: the left mitten's tip
/// (`socket_hand_L`) 0.03 m over the top edge, gripping over it, where the
/// footprint's ceiling puts the edge (0.948 m over its origin), and its
/// crystals' tallest point (`socket_cling_top`) under the edge.
#[test]
fn it_hangs_from_the_top_edge_by_a_mitten() {
    use wibble::creature::scene::{Cling, ClingSide};
    let Some((asset, meta)) = caillou() else {
        return;
    };
    let hand = asset.socket("socket_hand_L").unwrap();
    let crystal = asset.socket("socket_cling_top").unwrap();
    // Where its origin is in the window, standing.
    let origin = Animator::with_meta(&asset, meta.clone())
        .update(1.0 / FPS, &CreatureScene::default())
        .model
        .transform_point3(Vec3::ZERO)
        .y;
    let mut animator = Animator::with_meta(&asset, meta);
    let mut scene = CreatureScene {
        activity: SceneActivity::Clinging,
        cling: Some(Cling {
            side: ClingSide::Top,
            slide_speed: 0.0,
            time: 0.0,
        }),
        ..CreatureScene::default()
    };
    let edge = 0.948 * 150.0;
    for i in 0..60 {
        scene.tick += 1;
        scene.activity_time = i as f32 / FPS;
        let frame = animator.update(1.0 / FPS, &scene);
        let world = frame.pose.world(&asset.skeleton);
        let at = |socket| {
            frame
                .model
                .transform_point3(socket_position(&world, socket))
                .y
                - origin
        };
        if i >= 30 {
            let (tip, point) = (at(hand), at(crystal));
            assert!(
                (tip - edge - 0.03 * 150.0).abs() < 6.0,
                "its mitten's tip {tip:.1} pt over its origin, the edge at {edge:.1}"
            );
            assert!(
                point < edge,
                "its crystal's point {point:.1} pt over the edge"
            );
        }
    }
}

/// The pointer lingering by it: it peeks, hides, then dares a touch that
/// meets the pointer (its mitten on it), not a wave short of it.
#[test]
fn its_dared_touch_meets_the_pointer() {
    let Some((asset, meta)) = caillou() else {
        return;
    };
    let hand = asset.socket("socket_hand_L").unwrap();
    let mut animator = Animator::with_meta(&asset, meta);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    let pointer = Vec2::new(80.0, 95.0);
    let mut closest = f32::INFINITY;
    let mut dared = false;
    for i in 0..(14.0 * FPS) as usize {
        scene.tick += 1;
        scene.activity_time = i as f32 / FPS;
        scene.pointer = Some(pointer);
        let frame = animator.update(1.0 / FPS, &scene);
        let world = frame.pose.world(&asset.skeleton);
        let origin = frame.model.transform_point3(Vec3::ZERO);
        let at = frame.model.transform_point3(socket_position(&world, hand)) - origin;
        dared |= format!("{:?}", animator.base()).contains("Dare");
        closest = closest.min((Vec2::new(at.x, at.y) - pointer).length());
    }
    assert!(dared, "it dares a touch");
    // The mitten's middle (socket_hand_L) within its radius (0.042 m, 6.3
    // pt) and a few points of the pointer: its tip on it.
    assert!(
        closest < 12.0,
        "its mitten {closest:.1} pt from the pointer at best"
    );
}

/// Its toys are played its own way (`caillou.play.json`, docs/caillou.md,
/// "Its play"): every beat one of its play clips, never the jelly's
/// scripts; a pebble it takes is taken where it lies and put back down or
/// let go, never left in its mitten; each shard taken is eaten.
#[test]
fn caillou_plays_each_of_its_toys_its_own_way() {
    if caillou().is_none() {
        return;
    }
    let plays = CAILLOU.own_play();
    let names: Vec<&str> = PLAY_CLIPS.iter().map(|(name, _)| *name).collect();
    for look in [ToyLook::Pebble, ToyLook::Crystals] {
        let book = plays
            .of(look)
            .unwrap_or_else(|| panic!("no play for {look:?}"));
        assert!(book.notice.is_some() && book.finish.is_some() && book.give_up.is_some());
        assert!(book.acts.len() >= 3, "{look:?}: {} acts", book.acts.len());
        let beats = book
            .notice
            .iter()
            .chain(book.acts.iter().map(|act| &act.beat))
            .chain(&book.finish)
            .chain(&book.give_up);
        for beat in beats {
            assert!(names.contains(&beat.clip.as_str()), "{}", beat.clip);
        }
        for act in &book.acts {
            let cues = &act.beat.cues;
            assert!(!cues.is_empty(), "{}: does nothing with it", act.beat.name);
            let holds = cues
                .iter()
                .filter(|c| matches!(c.action, Action::Hold { .. }))
                .count();
            let last = &cues[cues.len() - 1].action;
            match look {
                // Free again at the end of each act.
                ToyLook::Pebble => assert!(matches!(last, Action::Release { .. })),
                // One shard a time, eaten.
                _ => assert!(holds == 1 && matches!(last, Action::Eat)),
            }
            // Taken from where it lies (the pebble at its stand, on the floor).
            if look == ToyLook::Pebble {
                for cue in cues
                    .iter()
                    .filter(|c| matches!(c.action, Action::Hold { .. }))
                {
                    let at = Vec3::from(cue.point);
                    let lies = Vec3::new(book.approach.stand as f32, 0.056, 0.0);
                    assert!(
                        at.distance(lies) < 0.005,
                        "{}: taken at {at}",
                        act.beat.name
                    );
                }
            }
        }
    }
}
