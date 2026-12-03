//! Melow, the fourth kind of wibble, a cool melon in sunglasses, as its Blender
//! build exports it (tools/blender/build_melow.py): checked against its
//! reference the way Tiggy's asset is, its meta read by the motion engine,
//! and the engine driving it through every activity and reaction without a
//! hitch.

use std::path::{Path, PathBuf};

use glam::{Vec2, Vec3};
use wibble::creature::asset::{CreatureAsset, MaterialKind, Side};
use wibble::creature::pose::{Pose, socket_matrix, socket_position};
use wibble::creature::reaction::Reaction;
use wibble::creature::scene::{ActiveReaction, Antic, CreatureScene, Held, Mood, SceneActivity};
use wibble::motion::Animator;
use wibble::motion::meta::{ClipId, Meta};

const FPS: f32 = 30.0;

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/creatures/melow")
}

/// The built Melow, or `None` before the asset track has built it.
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

/// tools/blender/melow_spec.py: every bone and its parent.
const BONES: [(&str, Option<&str>); 38] = [
    ("root", None),
    ("cog", Some("root")),
    ("crown", Some("cog")),
    ("stem_01", Some("crown")),
    ("stem_02", Some("stem_01")),
    ("stem_03", Some("stem_02")),
    ("leaf", Some("stem_01")),
    ("eye_L", Some("crown")),
    ("eye_R", Some("crown")),
    ("brow_L", Some("crown")),
    ("brow_R", Some("crown")),
    ("glasses", Some("crown")),
    ("arm_L_01", Some("cog")),
    ("arm_L_02", Some("arm_L_01")),
    ("hand_L", Some("arm_L_02")),
    ("arm_R_01", Some("cog")),
    ("arm_R_02", Some("arm_R_01")),
    ("hand_R", Some("arm_R_02")),
    ("thumb_L", Some("hand_L")),
    ("index_L", Some("hand_L")),
    ("middle_L", Some("hand_L")),
    ("pinky_L", Some("hand_L")),
    ("thumb_R", Some("hand_R")),
    ("index_R", Some("hand_R")),
    ("middle_R", Some("hand_R")),
    ("pinky_R", Some("hand_R")),
    ("leg_L", Some("cog")),
    ("foot_L", Some("leg_L")),
    ("leg_R", Some("cog")),
    ("foot_R", Some("leg_R")),
    ("juice", Some("cog")),
    ("toy", Some("root")),
    ("ctrl_gaze", Some("root")),
    ("ctrl_lid_L", Some("root")),
    ("ctrl_lid_R", Some("root")),
    ("ctrl_mouth", Some("root")),
    ("ctrl_fx", Some("root")),
    ("ctrl_glasses", Some("root")),
];

/// Each socket, its bone, where it is at rest in glTF space and, for a
/// contact, the way its +Y points. The jelly's nine names in Melow's places
/// (picked up and hung by its stem), the bridge of its glasses and the tip of
/// its leaf, and where its own play has its toy.
const SOCKETS: [(&str, &str, Vec3, Option<Vec3>); 12] = [
    ("socket_mouth", "crown", Vec3::new(0.0, 0.366, 0.3068), None),
    (
        "socket_hand_L",
        "hand_L",
        Vec3::new(0.3883, 0.2358, 0.1188),
        None,
    ),
    (
        "socket_hand_R",
        "hand_R",
        Vec3::new(-0.3883, 0.2358, 0.1188),
        None,
    ),
    (
        "socket_grab",
        "stem_01",
        Vec3::new(0.004, 0.748, -0.002),
        None,
    ),
    (
        "socket_cling_L",
        "cog",
        Vec3::new(0.3269, 0.42, 0.0),
        Some(Vec3::new(1.0, 0.0, 0.0)),
    ),
    (
        "socket_cling_R",
        "cog",
        Vec3::new(-0.3269, 0.42, 0.0),
        Some(Vec3::new(-1.0, 0.0, 0.0)),
    ),
    (
        "socket_cling_top",
        "stem_03",
        Vec3::new(0.047, 0.792, -0.004),
        Some(Vec3::new(0.0, 1.0, 0.0)),
    ),
    ("socket_bubble", "crown", Vec3::new(0.0, 0.8651, 0.0), None),
    ("socket_chat", "cog", Vec3::new(0.0, 0.96, 0.0), None),
    (
        "socket_glasses",
        "glasses",
        Vec3::new(0.0, 0.5614, 0.3177),
        None,
    ),
    (
        "socket_leaf_tip",
        "leaf",
        Vec3::new(-0.152, 0.786, 0.044),
        None,
    ),
    ("socket_toy", "toy", Vec3::ZERO, None),
];

/// The clips only Melow has, and their frames (`fall_brace`, `wake_up` and
/// `watch_glance` under the names the engine already plays where an asset
/// has them).
const OWN_CLIPS: [(&str, u32); 32] = [
    ("walk_start", 36),
    ("jog", 20),
    ("walk_stop", 36),
    ("walk_stop_right", 36),
    ("walk_turn", 30),
    ("grabbed_chill", 60),
    ("grabbed_spin_grab_glasses", 36),
    ("land_cool", 48),
    ("fall_brace", 8),
    ("wake_up", 84),
    ("finger_guns", 40),
    ("shaka", 60),
    ("lazy_high_five", 40),
    ("snap_nod", 66),
    ("watch_glance", 45),
    ("hands_behind_head", 90),
    ("sleep_lounge", 90),
    ("glasses_peek", 54),
    ("leaf_flick", 36),
    ("yawn_stretch_cool", 75),
    ("sunbathe", 120),
    ("slow_dance", 120),
    ("air_guitar", 78),
    ("sip_juice", 90),
    ("moonwalk_lap", 84),
    ("remark_cool", 36),
    ("shades_polish", 152),
    ("belly_bongos", 120),
    ("doze_catch", 150),
    ("air_coin_flip", 126),
    ("nail_buff", 114),
    ("cloud_gaze", 165),
];

/// The clips of its own play with its toys (`melow.play.json`), which the
/// engine knows by the meta's names alone (`ClipId::OWN`), and their frames.
const PLAY_CLIPS: [(&str, u32); 11] = [
    ("ball_notice", 54),
    ("ball_flick_up", 72),
    ("ball_headers", 120),
    ("ball_backhand", 60),
    ("ball_foot_lounge", 156),
    ("ball_done", 60),
    ("juice_notice", 54),
    ("juice_settle", 60),
    ("juice_sip", 112),
    ("juice_toast", 112),
    ("juice_done", 84),
];

/// The clips of other kinds the engine plays wherever an asset has them:
/// Melow has these three, and none of the others' own.
const SLOTS: [ClipId; 3] = [ClipId::FallBrace, ClipId::WakeUp, ClipId::WatchGlance];

#[test]
fn the_built_melow_follows_its_reference() {
    let Some((asset, _)) = melow() else {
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
    // behaviour times the antics and the swap by it), and Melow's own.
    let table = Meta::default();
    let shared = ClipId::ALL
        .iter()
        .filter(|id| id.shared())
        .map(|&id| (id.name(), table.clip(id).frames));
    for (name, frames) in shared.chain(OWN_CLIPS).chain(PLAY_CLIPS) {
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
    let shared = ClipId::ALL.iter().filter(|id| id.shared()).count();
    assert_eq!(
        asset.clips.len(),
        shared + OWN_CLIPS.len() + PLAY_CLIPS.len()
    );
    // The slots it shares with the others and its own are as long as the
    // engine's table says, and it has no other kind's own clip (the
    // director would play it).
    for id in ClipId::ALL.into_iter().filter(|id| !id.shared()) {
        let has = asset.clip(id.name()).is_some();
        // Melow's own run from its push-off to its remark (Sprig's after).
        let its_own =
            (ClipId::WalkStart.index()..=ClipId::RemarkCool.index()).contains(&id.index());
        assert_eq!(has, SLOTS.contains(&id) || its_own, "{}", id.name());
        if has {
            let frames = OWN_CLIPS
                .iter()
                .find(|(name, _)| *name == id.name())
                .unwrap()
                .1;
            assert_eq!(table.clip(id).frames, frames, "{}", id.name());
        }
    }
    let materials: Vec<&MaterialKind> = asset.primitives.iter().map(|p| &p.material).collect();
    for kind in [
        MaterialKind::Body,
        MaterialKind::Feet,
        MaterialKind::Eye(Some(Side::Left)),
        MaterialKind::Eye(Some(Side::Right)),
        MaterialKind::Other("M_brow".into()),
        MaterialKind::Other("M_stem".into()),
        MaterialKind::Other("M_leaf".into()),
        MaterialKind::Other("M_glasses_frame".into()),
        MaterialKind::Other("M_glasses_lens".into()),
        MaterialKind::Other("M_prop".into()),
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
    let lens = asset
        .primitives
        .iter()
        .find(|p| p.material == MaterialKind::Other("M_glasses_lens".into()))
        .unwrap();
    assert!(!lens.uv1.is_empty(), "the lenses' UV1, across both");
    // A soft melon: its lower half on the cog, its upper half on the crown,
    // the two blended through its middle.
    let cog = skeleton.find("cog").unwrap() as u16;
    let crown = skeleton.find("crown").unwrap() as u16;
    let (mut on_cog, mut on_crown, mut blended) = (0, 0, 0);
    for (joints, weights) in body.joints.iter().zip(&body.weights) {
        let w = |j: u16| {
            (0..4)
                .filter(|&k| joints[k] == j)
                .map(|k| weights[k])
                .sum::<f32>()
        };
        let (a, b) = (w(cog), w(crown));
        on_cog += usize::from(a > 0.999);
        on_crown += usize::from(b > 0.999);
        blended += usize::from(a > 0.05 && b > 0.05);
    }
    assert!(on_cog > 1000 && on_crown > 1000 && blended > 1000);
    // The glasses, frame and lenses, ride their own bone.
    let glasses = skeleton.find("glasses").unwrap() as u16;
    for p in asset
        .primitives
        .iter()
        .filter(|p| matches!(&p.material, MaterialKind::Other(m) if m.starts_with("M_glasses")))
    {
        assert!(
            p.joints
                .iter()
                .zip(&p.weights)
                .all(|(j, w)| (0..4).all(|k| w[k] < 1e-4 || j[k] == glasses)),
            "the glasses ride the glasses bone"
        );
    }
    let top = asset
        .primitives
        .iter()
        .flat_map(|p| p.positions.iter())
        .fold(f32::MIN, |top, p| top.max(p.y));
    assert!(
        (top - 0.8151).abs() <= 0.01,
        "0.82 m tall, stem and leaf included: {top}"
    );
}

#[test]
fn the_motion_engine_reads_melows_meta() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    assert_eq!(meta.fps, FPS);
    assert!(meta.simulation_owned.is_empty(), "the clips bake its stem");
    assert_eq!(
        meta.walk_speed, 0.3,
        "its stroll's 1x: two steps of 0.12 m in 0.8 s"
    );
    assert!(!meta.rigid, "a soft melon");
    assert!(meta.tail.is_none(), "no tail to sway");
    let (low, high) = meta.squash_limits;
    assert!((low - 0.88).abs() < 1e-6 && (high - 1.12).abs() < 1e-6);
    assert!((meta.roll_radius - 0.31).abs() < 1e-6);
    let table = Meta::default();
    for id in ClipId::ALL.into_iter().filter(|id| id.shared()) {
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
    assert!(meta.clip(ClipId::FallBrace).hold_last);
    // Its play's clips each in a slot of its own, by name, as long as made.
    let names: Vec<&str> = PLAY_CLIPS.iter().map(|(name, _)| *name).collect();
    assert_eq!(meta.own, names);
    for (name, frames) in PLAY_CLIPS {
        let id = meta
            .find(name)
            .unwrap_or_else(|| panic!("{name} in a slot"));
        assert!(id.is_own());
        assert_eq!(meta.clip(id).frames, frames, "{name}");
        assert_eq!(meta.name_of(id), name);
    }
    // No clip squashes it past its limits.
    let skeleton = &asset.skeleton;
    let cog = skeleton.find("cog").unwrap();
    let mut pose = Pose::rest(skeleton);
    for clip in &asset.clips {
        let mut t = 0.0;
        while t <= clip.duration {
            clip.sample(t, &mut pose);
            let s = pose.locals[cog].s;
            assert!(
                s.min_element() >= low - 1e-3 && s.max_element() <= high + 1e-3,
                "{} squashes it to {s} at {t}",
                clip.name
            );
            t += 1.0 / FPS;
        }
    }
}

#[test]
fn the_motion_engine_drives_melow_through_everything() {
    let Some((asset, meta)) = melow() else {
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

/// Thrown hard at the floor, it braces with its own clip, the slot the
/// engine fills for any asset that has `fall_brace`.
#[test]
fn it_braces_for_the_floor() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    let mut animator = Animator::with_meta(&asset, meta);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    let ppm = 150.0;
    let mut braced = false;
    let dt = 1.0 / FPS;
    let mut t = 0.0;
    while t < 0.4 {
        scene.tick += 1;
        scene.activity = SceneActivity::Falling;
        scene.velocity = Vec2::new(0.0, -12.0 * ppm);
        scene.position.y = (300.0 - t * 12.0 * ppm).max(10.0);
        animator.update(dt, &scene);
        let (base, over) = animator.clips();
        braced |= [base, over].contains(&Some(ClipId::FallBrace));
        t += dt;
    }
    assert!(braced, "no brace before the floor");
}

/// Plays `seconds` of scenes `step` makes, at 30 frames a second, and
/// returns the clips seen on the base and the overlay, in order.
fn play(
    animator: &mut Animator,
    scene: &mut CreatureScene,
    seconds: f32,
    mut step: impl FnMut(&mut CreatureScene, f32),
) -> Vec<ClipId> {
    let dt = 1.0 / FPS;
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

/// A reaction on stage from now, unless one already is.
fn react(scene: &mut CreatureScene, reaction: Reaction) {
    if scene.reaction.is_none() {
        scene.reaction = Some(ActiveReaction { reaction, age: 0.0 });
    }
}

/// A stroll at `speed` (m/s) for `seconds`, facing as `facing` says.
fn stroll(
    animator: &mut Animator,
    scene: &mut CreatureScene,
    seconds: f32,
    speed: f32,
    facing: impl Fn(f32) -> f32,
) -> Vec<ClipId> {
    let ppm = 150.0;
    play(animator, scene, seconds, |s, t| {
        s.activity = SceneActivity::Walking;
        s.facing = facing(t);
        let v = speed * s.facing.signum() * ppm;
        s.velocity = Vec2::new(v, 0.0);
        s.position.x += v / FPS;
    })
}

/// At rest for `seconds`.
fn rest(animator: &mut Animator, scene: &mut CreatureScene, seconds: f32) -> Vec<ClipId> {
    play(animator, scene, seconds, |s, _| {
        s.activity = SceneActivity::Idle;
        s.velocity = Vec2::ZERO;
        s.position.y = 0.0;
    })
}

/// Every scene that brings out Melow's own clips, with the clips it should
/// bring out.
fn own_clip_scenes(animator: &mut Animator) -> Vec<(&'static str, Vec<ClipId>, Vec<ClipId>)> {
    let ppm = 150.0;
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    let mut out = Vec::new();
    rest(animator, &mut scene, 1.0);
    // A stroll from a standstill: its first steps, its walk, and it
    // settles onto one hip as it stops.
    let mut seen = stroll(animator, &mut scene, 4.0, 0.18, |_| 1.0);
    seen.extend(rest(animator, &mut scene, 2.0));
    out.push((
        "stroll",
        seen,
        vec![ClipId::WalkStart, ClipId::WalkWaddle, ClipId::WalkStop],
    ));
    // In a hurry it jogs; turned round under way, it pivots.
    let mut seen = stroll(animator, &mut scene, 3.0, 0.9, |_| 1.0);
    seen.extend(stroll(animator, &mut scene, 3.0, 0.18, |t| {
        (1.0 - (t - 1.0).max(0.0) / 0.3).max(-1.0)
    }));
    seen.extend(rest(animator, &mut scene, 2.0));
    out.push(("jog", seen, vec![ClipId::Jog, ClipId::WalkTurn]));
    // Carried fast: it grabs its glasses, then chills once carried slowly.
    let mut seen = play(animator, &mut scene, 1.5, |s, t| {
        s.activity = SceneActivity::Held;
        s.held = Some(Held::default());
        s.position = Vec2::new(300.0 + (t * 9.0).sin() * 120.0, 400.0);
    });
    seen.extend(play(animator, &mut scene, 1.5, |_, _| {}));
    out.push((
        "carried",
        seen,
        vec![ClipId::GrabbedSpinGrabGlasses, ClipId::GrabbedChill],
    ));
    // Thrown down hard: it braces, and lands it cool.
    let mut seen = play(animator, &mut scene, 0.4, |s, t| {
        s.activity = SceneActivity::Falling;
        s.held = None;
        s.velocity = Vec2::new(0.0, -12.0 * ppm);
        s.position.y = (300.0 - t * 12.0 * ppm).max(10.0);
    });
    seen.extend(rest(animator, &mut scene, 3.0));
    out.push(("thrown", seen, vec![ClipId::FallBrace, ClipId::LandCool]));
    // Sleepy: a yawn into a stretch.
    let seen = play(animator, &mut scene, 3.0, |s, _| react(s, Reaction::Sleepy));
    scene.reaction = None;
    out.push(("sleepy", seen, vec![ClipId::YawnStretchCool]));
    // A long sleep: it stirs in its lounge, and wakes its own way.
    let mut seen = play(animator, &mut scene, 50.0, |s, _| {
        s.activity = SceneActivity::Sleeping;
    });
    seen.extend(rest(animator, &mut scene, 3.5));
    out.push(("asleep", seen, vec![ClipId::SleepLounge, ClipId::WakeUp]));
    // Its antics, each picked twice: the shared clip, then its own act.
    let mut seen = Vec::new();
    for antic in Antic::IDLE {
        for _ in 0..2 {
            seen.extend(play(
                animator,
                &mut scene,
                antic.seconds() as f32,
                |s, _| s.antic = Some(antic),
            ));
            seen.extend(play(animator, &mut scene, 1.0, |s, _| s.antic = None));
        }
    }
    out.push((
        "antics",
        seen,
        vec![
            ClipId::YawnStretchCool,
            ClipId::Shaka,
            ClipId::SnapNod,
            ClipId::MoonwalkLap,
            ClipId::LeafFlick,
            ClipId::SlowDance,
            ClipId::AirGuitar,
            ClipId::SipJuice,
            ClipId::GlassesPeek,
        ],
    ));
    // A remark said: it glances at its bubble over its glasses and points.
    let seen = play(animator, &mut scene, 1.5, |s, _| react(s, Reaction::Remark));
    scene.reaction = None;
    out.push(("remark", seen, vec![ClipId::RemarkCool]));
    // A pointer that rests by it: finger guns or a shaka; at its hand, a
    // lazy high five.
    let mut seen = play(animator, &mut scene, 4.0, |s, _| {
        s.pointer = Some(Vec2::new(0.8 * ppm, 0.8 * ppm));
    });
    seen.extend(play(animator, &mut scene, 4.0, |s, _| {
        s.pointer = Some(Vec2::new(0.4 * ppm, 0.5 * ppm));
    }));
    scene.pointer = None;
    out.push((
        "pointer",
        seen,
        vec![ClipId::FingerGuns, ClipId::LazyHighFive],
    ));
    // Music: a slow dance first, then it dances.
    let seen = play(animator, &mut scene, 5.0, |s, _| {
        s.mood = Mood {
            music_bpm: Some(100.0),
            ..Mood::default()
        };
    });
    scene.mood = Mood::default();
    out.push(("music", seen, vec![ClipId::SlowDance, ClipId::DanceLoop]));
    // Petted, then left: it smooths its leaf back.
    let mut seen = play(animator, &mut scene, 2.0, |s, _| s.petting = 1.0);
    seen.extend(play(animator, &mut scene, 2.0, |s, _| s.petting = 0.0));
    out.push(("petted", seen, vec![ClipId::PetLoop, ClipId::LeafFlick]));
    // A long rest: its idle scenes, each once before any again.
    let seen = rest(animator, &mut scene, 1800.0);
    out.push((
        "idle",
        seen,
        vec![
            ClipId::HandsBehindHead,
            ClipId::Sunbathe,
            ClipId::ShadesPolish,
            ClipId::BellyBongos,
            ClipId::DozeCatch,
            ClipId::AirCoinFlip,
            ClipId::NailBuff,
            ClipId::CloudGaze,
        ],
    ));
    // A meeting soon: a glance at its wrist.
    let seen = play(animator, &mut scene, 2.0, |s, _| {
        react(s, Reaction::MeetingSoon)
    });
    out.push(("meeting", seen, vec![ClipId::WatchGlance]));
    out
}

#[test]
fn melow_plays_its_own_clips_and_the_others_never_do() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    let mut animator = Animator::with_meta(&asset, meta);
    for (name, seen, expected) in own_clip_scenes(&mut animator) {
        for clip in expected {
            assert!(seen.contains(&clip), "{name}: no {clip:?} in {seen:?}");
        }
    }
    let own = |clip: &ClipId| clip.index() >= ClipId::WalkStart.index();
    for other in ["jelly/jelly.glb", "caillou/caillou.glb", "tiggy/tiggy.glb"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets/creatures")
            .join(other);
        if !path.is_file() {
            continue;
        }
        let mut animator = Animator::new(&CreatureAsset::load(&path).unwrap());
        for (name, seen, _) in own_clip_scenes(&mut animator) {
            assert!(
                !seen.iter().any(own),
                "{other} played a melow's clip ({name}): {seen:?}"
            );
        }
    }
}

/// Strolling, it turns round without the jelly's hop: an easy pivot, its
/// feet on the floor.
#[test]
fn it_pivots_round_without_a_hop() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    let root = asset.skeleton.find("root").unwrap();
    let mut animator = Animator::with_meta(&asset, meta);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    stroll(&mut animator, &mut scene, 3.0, 0.18, |_| 1.0);
    let dt = 1.0 / FPS;
    let mut highest = 0.0f32;
    let mut carved = false;
    for i in 0..30 {
        let t = i as f32 * dt;
        scene.tick += 1;
        scene.activity = SceneActivity::Walking;
        scene.facing = (1.0 - t / 0.3).max(-1.0);
        scene.velocity = Vec2::new(0.18 * 150.0 * scene.facing.signum(), 0.0);
        scene.position.x += scene.velocity.x / FPS;
        let frame = animator.update(dt, &scene);
        highest = highest.max(frame.pose.locals[root].t.y);
        carved |= animator.clips().0 == Some(ClipId::WalkTurn);
    }
    assert!(carved, "no pivot");
    assert!(highest < 0.01, "it hopped {highest} m");
}

/// Its stem sways away from its clip's pose when the body is moved.
#[test]
fn its_stem_sways() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    let stem = asset.skeleton.find("stem_02").unwrap();
    let mut animator = Animator::with_meta(&asset, meta);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    let dt = 1.0 / FPS;
    scene.activity = SceneActivity::Held;
    scene.held = Some(Held::default());
    scene.position.y = 300.0;
    for _ in 0..60 {
        scene.tick += 1;
        animator.update(dt, &scene);
    }
    let still = animator.update(dt, &scene).pose.locals[stem].r;
    let mut swung = 0.0f32;
    for i in 0..30 {
        scene.tick += 1;
        scene.position.x += if i < 5 { 30.0 } else { 0.0 };
        let frame = animator.update(dt, &scene);
        swung = swung.max(frame.pose.locals[stem].r.angle_between(still));
    }
    assert!(swung > 0.03, "the stem never swayed: {swung}");
}

/// The drops of juice a fall at `speed` (m/s) onto the floor throws.
fn juice_from_a_fall(asset: &CreatureAsset, meta: &Meta, speed: f32) -> usize {
    use wibble::creature::frame::ParticleKind;
    let ppm = 150.0;
    let dt = 1.0 / FPS;
    let mut animator = Animator::with_meta(asset, meta.clone());
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    let mut drops = 0;
    let mut y: f32 = 260.0;
    for _ in 0..90 {
        scene.tick += 1;
        if y > 0.0 {
            scene.activity = SceneActivity::Falling;
            scene.velocity = Vec2::new(0.0, -speed * ppm);
            y -= speed * ppm * dt;
            scene.position = Vec2::new(0.0, y.max(0.0));
        } else {
            scene.activity = SceneActivity::Idle;
            scene.velocity = Vec2::ZERO;
            scene.position = Vec2::ZERO;
        }
        let frame = animator.update(dt, &scene);
        drops += frame
            .particles
            .iter()
            .filter(|p| p.kind == ParticleKind::Droplet)
            .count();
    }
    drops
}

/// A hard landing (6 m/s or more, the one it lands cool) throws a few drops
/// of juice, a softer one none; the music's snaps let notes
/// float up (sparkles the renderer draws as notes). The other kinds never
/// get either: their events do not ask for them.
#[test]
fn it_splashes_juice_and_snaps_notes() {
    use wibble::creature::frame::ParticleKind;
    let Some((asset, meta)) = melow() else {
        return;
    };
    let dt = 1.0 / FPS;
    let drops = juice_from_a_fall(&asset, &meta, 10.0);
    assert!(drops >= 3, "a few drops of juice: {drops}");
    let soft = juice_from_a_fall(&asset, &meta, 4.5);
    assert_eq!(soft, 0, "juice from a soft landing");

    let mut animator = Animator::with_meta(&asset, meta);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    scene.mood = Mood {
        music_bpm: Some(120.0),
        ..scene.mood
    };
    let mut notes = 0;
    for _ in 0..(8.0 * FPS) as usize {
        scene.tick += 1;
        scene.activity_time += dt;
        let frame = animator.update(dt, &scene);
        notes += frame
            .particles
            .iter()
            .filter(|p| {
                p.kind == ParticleKind::Sparkle && matches!(p.glyph, Some('\u{266A}' | '\u{266B}'))
            })
            .count();
    }
    assert!(notes >= 2, "notes as it dances: {notes}");
}

/// Its dance is a phrase of its own, four bars at 120 bpm (docs/melow.md,
/// "Its dance"): the engine turns it round once a phrase, slowly over the
/// last bar (`LAZY_SPIN`), and it lies back through the turn, both hands
/// laced behind its head.
#[test]
fn it_dances_a_four_bar_phrase() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    let dance = meta.clip(ClipId::DanceLoop);
    assert_eq!(dance.frames, 240, "sixteen beats of 15 frames");
    assert!(ClipId::DanceLoop.keeps_length(dance.frames, 30));
    let skeleton = &asset.skeleton;
    let clip = asset.clip("dance_loop").expect("dance_loop");
    let hands = ["socket_hand_L", "socket_hand_R"]
        .map(|name| asset.socket(name).unwrap_or_else(|| panic!("{name}")));
    // The engine's turn runs from frame 210 to 236 (beat 14 to 15.75): laced
    // up behind its head through its first 18 frames, the most of the turn;
    // it lets go from frame 226 on, to land with its hands down.
    for f in 210..228 {
        let mut pose = Pose::rest(skeleton);
        clip.sample(f as f32 / FPS, &mut pose);
        let world = pose.world(skeleton);
        for hand in &hands {
            let palm = socket_position(&world, hand);
            assert!(
                palm.y > 0.55 && palm.z < -0.1,
                "frame {f}: a hand off the back of its head at {palm}"
            );
        }
    }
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
    while t < 21.0 {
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
    // Its slow dance opens the music, then the phrase.
    let started = started.expect("it dances");
    assert!(started > 3.5, "the slow dance first: {started} s");
    let phrase = 240.0 / FPS;
    assert_eq!(
        flips.len(),
        1,
        "the spin is rare: once, in the second phrase: {flips:?}"
    );
    for (k, flip) in flips.iter().enumerate() {
        let into = flip - started - (k + 1) as f32 * phrase;
        // The turn starts on beat 14 (7 s) and is a third of the way round
        // a little before 7.4 s: slower than the others' whip.
        assert!(
            (7.25..7.5).contains(&into),
            "spin {k} at {into} s into its phrase"
        );
    }
}

/// Turning round under way, it is square to the viewer where the facing
/// flips (the mirror swaps its sides there): its hands and feet sit where
/// the other side's will, so the flip never shows as a jump.
#[test]
fn its_pivot_is_square_where_the_facing_flips() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    let joints = ["hand_L", "hand_R", "foot_L", "foot_R"].map(|n| asset.skeleton.find(n).unwrap());
    let mut animator = Animator::with_meta(&asset, meta);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    stroll(&mut animator, &mut scene, 3.0, 0.18, |_| 1.0);
    let dt = 1.0 / FPS;
    let mut flips = 0;
    // The behaviour's turn: 2 units in its temperament's 0.34 s.
    for i in 0..20 {
        let t = i as f32 * dt;
        scene.tick += 1;
        scene.activity = SceneActivity::Walking;
        let was = scene.facing;
        scene.facing = (1.0 - t * 2.0 / 0.34).max(-1.0);
        scene.velocity = Vec2::new(0.18 * 150.0 * scene.facing.signum(), 0.0);
        scene.position.x += scene.velocity.x / FPS;
        let frame = animator.update(dt, &scene);
        if was >= 0.0 && scene.facing < 0.0 {
            flips += 1;
            let world = frame.pose.world(&asset.skeleton);
            let at = |j: usize| world[j].w_axis.truncate();
            for (l, r) in [(joints[0], joints[1]), (joints[2], joints[3])] {
                let (l, r) = (at(l), at(r));
                let off = Vec2::new(l.x + r.x, l.y - r.y).length();
                assert!(off < 0.04, "lopsided by {off} m where it flips");
            }
        }
    }
    assert_eq!(flips, 1);
}

/// In a hurry it jogs, never rolls: a long fast stroll (the behaviour's
/// roll) and a pointer chase both play its easy jog, never `roll_loop`,
/// and slowed down it walks again.
#[test]
fn in_a_hurry_it_jogs_and_never_rolls() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    let mut animator = Animator::with_meta(&asset, meta);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    rest(&mut animator, &mut scene, 1.0);
    let mut seen = play(&mut animator, &mut scene, 2.0, |s, _| {
        s.activity = SceneActivity::Rolling;
        s.velocity = Vec2::new(1.6 * 150.0, 0.0);
        s.position.x += 1.6 * 150.0 / FPS;
    });
    seen.extend(stroll(&mut animator, &mut scene, 2.0, 1.1, |_| 1.0));
    assert!(seen.contains(&ClipId::Jog), "{seen:?}");
    assert!(!seen.contains(&ClipId::WalkWaddle), "{seen:?}");
    assert!(
        !seen.contains(&ClipId::RollLoop) && !seen.contains(&ClipId::RollStart),
        "{seen:?}"
    );
    stroll(&mut animator, &mut scene, 2.0, 0.18, |_| 1.0);
    assert_eq!(animator.clips().0, Some(ClipId::WalkWaddle));
}

/// Its feet never slide: walking at its stroll, at a brisk pace and at
/// size 3, and jogging slow and fast, a foot on the floor stays where it
/// is on the screen (within half a point) as long as it is down, its
/// stride and its playback tied to the ground it goes over.
#[test]
fn its_feet_stay_put_on_the_floor_while_it_walks_and_jogs() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    let feet = ["foot_L", "foot_R"].map(|name| asset.skeleton.find(name).unwrap());
    for (size, speed, clip) in [
        (1.0, 0.18, ClipId::WalkWaddle),
        (1.0, 0.45, ClipId::WalkWaddle),
        (3.0, 0.18, ClipId::WalkWaddle),
        (1.0, 0.8, ClipId::Jog),
        (1.0, 1.6, ClipId::Jog),
    ] {
        let mut animator = Animator::with_meta(&asset, meta.clone());
        let mut scene = CreatureScene {
            size,
            facing: 1.0,
            ..CreatureScene::default()
        };
        let ppm = 150.0 * size;
        let step = |animator: &mut Animator, scene: &mut CreatureScene| {
            scene.tick += 1;
            scene.activity = SceneActivity::Walking;
            scene.velocity = Vec2::new(speed * ppm, 0.0);
            scene.position.x += speed * ppm / FPS;
            let frame = animator.update(1.0 / FPS, scene);
            let world = frame.pose.world(&asset.skeleton);
            // On the desktop: the window goes with its origin.
            let desk = Vec3::new(scene.position.x, scene.position.y, 0.0);
            feet.map(|j| frame.model.transform_point3(world[j].w_axis.truncate()) + desk)
        };
        for _ in 0..90 {
            step(&mut animator, &mut scene);
        }
        assert_eq!(animator.clips().0, Some(clip), "{size} {speed}");
        // A foot flat on the floor, its ankle within a millimetre of where
        // it is standing, is down (rolling onto its heel or its toe the
        // ankle goes round the shoe's sole).
        let mut track = Vec::new();
        for _ in 0..120 {
            track.push(step(&mut animator, &mut scene));
        }
        let flat = 0.052 * ppm + frame_floor(&asset, &meta, size);
        let mut downs = 0;
        for side in 0..2 {
            let mut held: Option<f32> = None;
            for at in &track {
                let p = at[side];
                if (p.y - flat).abs() > 0.001 * ppm {
                    held = None;
                    continue;
                }
                let from = *held.get_or_insert(p.x);
                downs += 1;
                assert!(
                    (p.x - from).abs() < 0.5,
                    "size {size} at {speed} m/s: a planted foot slid {} pt",
                    p.x - from
                );
            }
        }
        // A jog's foot is flat a moment only, between landing and pushing off.
        let least = if clip == ClipId::Jog { 6 } else { 40 };
        assert!(
            downs > least,
            "size {size} at {speed} m/s: its feet hardly touch the floor ({downs})"
        );
    }
}

/// Where its window's floor is, in its window's points, at `size`.
fn frame_floor(asset: &CreatureAsset, meta: &Meta, size: f32) -> f32 {
    let mut animator = Animator::with_meta(asset, meta.clone());
    let scene = CreatureScene {
        size,
        facing: 1.0,
        ..CreatureScene::default()
    };
    animator
        .update(1.0 / FPS, &scene)
        .model
        .transform_point3(Vec3::ZERO)
        .y
}

/// Its stroll's playback follows the ground: playback times the meta's
/// speed at 1x is the travel (the clip's own stride is checked against
/// that speed in `its_clips_plant_their_feet_on_the_ground_they_go_over`).
#[test]
fn its_walk_keeps_up_with_the_ground() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    for (speed, clip) in [(0.18, ClipId::WalkWaddle), (1.2, ClipId::Jog)] {
        let at1x = if clip == ClipId::WalkWaddle {
            meta.walk_speed
        } else {
            meta.clip(clip).gait_speed.expect("the jog's speed")
        };
        let mut animator = Animator::with_meta(&asset, meta.clone());
        let mut scene = CreatureScene {
            size: 1.0,
            facing: 1.0,
            ..CreatureScene::default()
        };
        stroll(&mut animator, &mut scene, 3.0, speed, |_| 1.0);
        assert_eq!(animator.clips().0, Some(clip));
        let rate = animator.base_speed().unwrap();
        assert!(
            (rate * at1x - speed).abs() < speed * 0.02,
            "{rate} x {at1x} m/s for {speed} m/s"
        );
    }
}

/// The clips alone, no engine: while a foot of its walk or its jog is flat
/// on the floor, it goes back at the meta's speed along its travel (25
/// degrees toward the viewer from +X, the runtime's yaw), the ground going
/// by under it: its stride and the speed the engine plays it for agree.
#[test]
fn its_clips_plant_their_feet_on_the_ground_they_go_over() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    let skeleton = &asset.skeleton;
    let feet = ["foot_L", "foot_R"].map(|name| skeleton.find(name).unwrap());
    let yaw = 25f32.to_radians();
    // Blender's (cos, -sin, 0) in glTF's axes.
    let travel = Vec3::new(yaw.cos(), 0.0, yaw.sin());
    let rest = Pose::rest(skeleton).world(skeleton);
    // A jog's shoe is flat only a moment between its heel and its toe: the
    // frames either side of it, within a millimetre, roll a little.
    for (name, speed, least, band, within) in [
        ("walk_waddle", meta.walk_speed, 4, 0.0005, 0.03),
        (
            "jog",
            meta.clip(ClipId::Jog).gait_speed.unwrap(),
            1,
            0.001,
            0.12,
        ),
    ] {
        let clip = asset.clip(name).unwrap();
        let frames = (clip.duration * FPS).round() as usize;
        let at: Vec<[Vec3; 2]> = (0..=frames)
            .map(|f| {
                let mut pose = Pose::rest(skeleton);
                clip.sample(f as f32 / FPS, &mut pose);
                let world = pose.world(skeleton);
                feet.map(|j| world[j].w_axis.truncate())
            })
            .collect();
        for side in 0..2 {
            // Flat: its ankle at its height standing (rolling onto its heel
            // or its toe the ankle goes round the sole).
            let floor = rest[feet[side]].w_axis.y;
            let mut planted = 0;
            for pair in at.windows(2) {
                let (a, b) = (pair[0][side], pair[1][side]);
                if (a.y - floor).abs() > band || (b.y - floor).abs() > band {
                    continue;
                }
                planted += 1;
                let went = (b - a) * FPS;
                assert!(
                    (went + travel * speed).length() < within * speed,
                    "{name} foot {side}: a planted foot goes {went} m/s, the ground {speed} m/s"
                );
            }
            assert!(
                planted >= least,
                "{name} foot {side}: {planted} planted frames"
            );
        }
    }
}

/// How far a foot within 4 mm of the floor slides on the screen (points),
/// the worst over every stretch it stays down, from `from` seconds on, as
/// `step(t)` moves it: (speed m/s, activity, facing).
fn slide(
    asset: &CreatureAsset,
    meta: &Meta,
    size: f32,
    seconds: f32,
    from: f32,
    step: impl Fn(f32) -> (f32, SceneActivity, f32),
) -> (f32, String) {
    let feet = ["foot_L", "foot_R"].map(|name| asset.skeleton.find(name).unwrap());
    let mut animator = Animator::with_meta(asset, meta.clone());
    let mut scene = CreatureScene {
        size,
        facing: 1.0,
        ..CreatureScene::default()
    };
    let ppm = 150.0 * size;
    let flat = 0.052 * ppm + frame_floor(asset, meta, size);
    let dt = 1.0 / FPS;
    let mut runs: [Option<(f32, f32)>; 2] = [None; 2];
    let mut worst = (0.0f32, String::new());
    let mut t = 0.0;
    while t < seconds {
        let (speed, activity, facing) = step(t);
        if facing.signum() != scene.facing.signum() {
            // Mirrored: its feet swap sides.
            runs = [None; 2];
        }
        if activity != scene.activity {
            scene.activity_time = 0.0;
        }
        scene.tick += 1;
        scene.activity_time += dt;
        scene.activity = activity;
        scene.facing = facing;
        scene.velocity = Vec2::new(speed * ppm, 0.0);
        scene.position.x += speed * ppm * dt;
        let frame = animator.update(dt, &scene);
        let world = frame.pose.world(&asset.skeleton);
        let desk = Vec3::new(scene.position.x, scene.position.y, 0.0);
        for (side, run) in runs.iter_mut().enumerate() {
            let p = frame
                .model
                .transform_point3(world[feet[side]].w_axis.truncate())
                + desk;
            if p.y - flat > 0.004 * ppm {
                *run = None;
                continue;
            }
            let (low, high) = run.get_or_insert((p.x, p.x));
            *low = low.min(p.x);
            *high = high.max(p.x);
            if t >= from && *high - *low > worst.0 {
                worst = (*high - *low, format!("{t:.2} s, {:?}", animator.clips().0));
            }
        }
        t += dt;
    }
    worst
}

fn smooth(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Off from a standstill at a chase's pace, a hunt's or a roll's (it jogs
/// then), its feet never slide from the first frame: held where the idle
/// had them until its clip lifts them, stepping after it when the body has
/// gone too far.
#[test]
fn its_feet_stay_put_setting_off_at_pace() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    for size in [1.0, 2.0] {
        for (speed, activity) in [
            (0.5, SceneActivity::Chasing),
            (0.8, SceneActivity::Hunting),
            (1.6, SceneActivity::Rolling),
        ] {
            let (slid, at) = slide(&asset, &meta, size, 2.5, 0.0, |t| {
                if t < 0.5 {
                    (0.0, SceneActivity::Idle, 1.0)
                } else {
                    (speed, activity, 1.0)
                }
            });
            assert!(
                slid < 0.8 * size,
                "size {size}, off at {speed} m/s {activity:?}: a foot slid {slid} pt at {at}"
            );
        }
    }
}

/// Stopped dead out of its eased stroll at any point of its step, its feet
/// stay where they stand through its settle and on into the idle (a second
/// and more after it), never eased along the floor.
#[test]
fn its_feet_stay_put_as_it_stops_at_any_step() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    let mut stop = 3.5;
    while stop < 4.5 {
        let (slid, at) = slide(&asset, &meta, 1.0, stop + 2.5, 1.6, |t| {
            if (0.5..stop).contains(&t) {
                let pace = 0.18 * smooth((t - 0.5) / 0.8).max(0.15);
                (pace, SceneActivity::Walking, 1.0)
            } else {
                (0.0, SceneActivity::Idle, 1.0)
            }
        });
        assert!(
            slid < 1.2,
            "stopped at {stop:.2} s: a foot slid {slid} pt at {at}"
        );
        stop += 1.0 / 15.0;
    }
}

/// Its glasses wrap round its round face: pitched far over (lowered a long
/// way round the melon, or on a face bowed away) their middle drops well
/// below their ends and the frame reads as folded at the bridge. On its
/// face (near where they sit), no clip bows them past 22 degrees, a
/// sneeze's jolt (once 37) and its sleep included.
#[test]
fn its_glasses_never_tip_into_a_fold() {
    let Some((asset, _)) = melow() else {
        return;
    };
    let skeleton = &asset.skeleton;
    let glasses = skeleton.find("glasses").unwrap();
    let rest = Pose::rest(skeleton).world(skeleton);
    let rest_at = rest[glasses].w_axis.truncate();
    let mut pose = Pose::rest(skeleton);
    let mut worst = (0.0f32, String::new());
    for clip in &asset.clips {
        let mut t = 0.0;
        while t <= clip.duration {
            clip.sample(t, &mut pose);
            let world = pose.world(skeleton);
            let m = world[glasses] * rest[glasses].inverse();
            let on_face = (world[glasses].w_axis.truncate() - rest_at).length() < 0.12;
            let up = m.transform_vector3(Vec3::Y).normalize();
            // + bowed toward the viewer (their middle dropping below their
            // ends); thrown back, a yawn's, they show their underside.
            let pitch = up.z.atan2(up.y).to_degrees();
            if on_face && pitch > worst.0 {
                worst = (pitch, format!("{} at {t:.2} s", clip.name));
            }
            t += 1.0 / FPS;
        }
    }
    eprintln!(
        "its glasses pitched {:.1} degrees at most ({})",
        worst.0, worst.1
    );
    assert!(
        worst.0 <= 22.0,
        "its glasses pitched {:.1} degrees ({})",
        worst.0,
        worst.1
    );
}

/// Stopped out of its stroll at any point of its step, it settles from
/// there: its back foot comes through and its front one shifts in, each
/// once (a foot in the air as it stops lands first), never a foot down and
/// straight back up to catch up with a stop from the other foot.
#[test]
fn it_settles_from_wherever_it_stops() {
    let Some((asset, meta)) = melow() else {
        return;
    };
    let feet = ["foot_L", "foot_R"].map(|name| asset.skeleton.find(name).unwrap());
    let ppm = 150.0;
    let flat = 0.052 * ppm + frame_floor(&asset, &meta, 1.0);
    let dt = 1.0 / FPS;
    let mut stop = 3.5;
    while stop < 4.9 {
        let mut animator = Animator::with_meta(&asset, meta.clone());
        let mut scene = CreatureScene {
            size: 1.0,
            facing: 1.0,
            ..CreatureScene::default()
        };
        let mut t = 0.0;
        // Each foot: in the air (from where on the screen), or not.
        let mut up = [None::<Option<f32>>; 2];
        let mut lifts = [0; 2];
        let mut clips = Vec::new();
        while t < stop + 2.0 {
            let (speed, activity) = if (0.5..stop).contains(&t) {
                let pace = 0.18 * smooth((t - 0.5) / 0.8).max(0.15);
                (pace, SceneActivity::Walking)
            } else {
                (0.0, SceneActivity::Idle)
            };
            if activity != scene.activity {
                scene.activity_time = 0.0;
            }
            scene.tick += 1;
            scene.activity_time += dt;
            scene.activity = activity;
            scene.velocity = Vec2::new(speed * ppm, 0.0);
            scene.position.x += speed * ppm * dt;
            let frame = animator.update(dt, &scene);
            let world = frame.pose.world(&asset.skeleton);
            if t >= stop {
                let clip = animator.clips().0;
                if clips.last() != Some(&clip) {
                    clips.push(clip);
                }
                for side in 0..2 {
                    let p = frame
                        .model
                        .transform_point3(world[feet[side]].w_axis.truncate());
                    // A step goes somewhere: its loose foot rolled onto its
                    // ball stays where it is.
                    let lifted = p.y - flat > 0.012 * ppm;
                    let x = p.x + scene.position.x;
                    up[side] = match (up[side], lifted) {
                        (Some(None), true) => Some(Some(x)),
                        (Some(Some(from)), false) => {
                            if (x - from).abs() > 5.0 {
                                lifts[side] += 1;
                            }
                            Some(None)
                        }
                        // In the air as it stops: its last step, not counted.
                        (None, true) => None,
                        (None, false) => Some(None),
                        (held, _) => held,
                    };
                }
            }
            t += dt;
        }
        assert!(
            lifts[0] <= 1 && lifts[1] <= 1,
            "stopped at {stop:.2} s: its feet lift {lifts:?} times ({clips:?})"
        );
        stop += 1.0 / 30.0;
    }
}
