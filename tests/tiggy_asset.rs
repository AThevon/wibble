//! Tiggy, the third kind of wibble, a cocky tiger cub, as its Blender build
//! exports it (tools/blender/build_tiggy.py): checked against its reference
//! the way Caillou's asset is, its meta read by the motion engine, and the
//! engine driving it through every activity and reaction without a hitch.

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
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/creatures/tiggy")
}

/// The built Tiggy, or `None` before the asset track has built it.
fn tiggy() -> Option<(CreatureAsset, Meta)> {
    let glb = dir().join("tiggy.glb");
    if !glb.is_file() {
        eprintln!("{} not built yet: skipped", glb.display());
        return None;
    }
    let asset = CreatureAsset::load(&glb).unwrap();
    let meta = Meta::load(&dir().join("tiggy.meta.json")).unwrap();
    Some((asset, meta))
}

/// tools/blender/tiggy_spec.py: every bone and its parent.
const BONES: [(&str, Option<&str>); 32] = [
    ("root", None),
    ("cog", Some("root")),
    ("crown", Some("cog")),
    ("cheek_L", Some("crown")),
    ("cheek_R", Some("crown")),
    ("eye_L", Some("crown")),
    ("eye_R", Some("crown")),
    ("ear_L", Some("crown")),
    ("ear_R", Some("crown")),
    ("whisker_L", Some("crown")),
    ("whisker_R", Some("crown")),
    ("arm_L_01", Some("cog")),
    ("hand_L", Some("arm_L_01")),
    ("arm_R_01", Some("cog")),
    ("hand_R", Some("arm_R_01")),
    ("leg_L", Some("cog")),
    ("foot_L", Some("leg_L")),
    ("leg_R", Some("cog")),
    ("foot_R", Some("leg_R")),
    ("tail_01", Some("cog")),
    ("tail_02", Some("tail_01")),
    ("tail_03", Some("tail_02")),
    ("tail_04", Some("tail_03")),
    ("tail_05", Some("tail_04")),
    ("pebble", Some("cog")),
    ("toy", Some("root")),
    ("ctrl_gaze", Some("root")),
    ("ctrl_lid_L", Some("root")),
    ("ctrl_lid_R", Some("root")),
    ("ctrl_mouth", Some("root")),
    ("ctrl_fx", Some("root")),
    ("ctrl_tail", Some("root")),
];

/// Each socket, its bone, where it is at rest in glTF space and, for a
/// contact, the way its +Y points. The jelly's nine names in Tiggy's
/// places (grabbed by the scruff, hung by its raised paws), the tip of its
/// tail, and its toy (its play holds the toy there: on the floor 0.30 m
/// ahead at rest, where an act finds it).
const SOCKETS: [(&str, &str, Vec3, Option<Vec3>); 11] = [
    ("socket_mouth", "crown", Vec3::new(0.0, 0.468, 0.2649), None),
    (
        "socket_hand_L",
        "hand_L",
        Vec3::new(0.2961, 0.1595, 0.1794),
        None,
    ),
    (
        "socket_hand_R",
        "hand_R",
        Vec3::new(-0.2961, 0.1595, 0.1794),
        None,
    ),
    ("socket_grab", "crown", Vec3::new(0.0, 0.7787, -0.04), None),
    (
        "socket_cling_L",
        "cog",
        Vec3::new(0.2794, 0.36, 0.0),
        Some(Vec3::new(1.0, 0.0, 0.0)),
    ),
    (
        "socket_cling_R",
        "cog",
        Vec3::new(-0.2794, 0.36, 0.0),
        Some(Vec3::new(-1.0, 0.0, 0.0)),
    ),
    (
        "socket_cling_top",
        "crown",
        Vec3::new(0.0, 0.845, 0.03),
        Some(Vec3::new(0.0, 1.0, 0.0)),
    ),
    ("socket_bubble", "crown", Vec3::new(0.0, 0.8457, 0.0), None),
    ("socket_chat", "cog", Vec3::new(0.0, 0.96, 0.0), None),
    (
        "socket_tail_tip",
        "tail_05",
        Vec3::new(-0.36, 0.45, -0.17),
        None,
    ),
    ("socket_toy", "toy", Vec3::new(0.30, 0.056, 0.0), None),
];

/// The clips only Tiggy has, and their frames (`fall_brace` and
/// `watch_glance` under the names the engine already plays where an asset
/// has them).
const OWN_CLIPS: [(&str, u32); 45] = [
    ("stalk_crouch", 40),
    ("butt_wiggle", 24),
    ("pounce", 60),
    ("pounce_catch", 60),
    ("strut", 32),
    ("prowl", 40),
    ("gallop", 14),
    ("land_cat", 40),
    ("land_overdo", 54),
    ("grabbed_cool", 60),
    ("grabbed_flail", 36),
    ("fall_brace", 8),
    ("wake_up", 84),
    ("tiny_roar", 66),
    ("sleep_curl", 90),
    ("ear_twitch", 16),
    ("tail_chase", 78),
    ("groom_paw", 84),
    ("knock_off", 90),
    ("flex", 60),
    ("stretch_cat", 75),
    ("yawn_big", 60),
    ("strut_lap", 84),
    ("swat", 24),
    ("watch_glance", 45),
    // Onto all fours, back up, a skid to a stop (docs/tiggy.md, "Its
    // gallop").
    ("gallop_drop", 14),
    ("gallop_rise", 20),
    ("gallop_skid", 40),
    // Its play with its yarn and its feather (tiggy.play.json).
    ("yarn_notice", 36),
    ("yarn_pounce", 66),
    ("yarn_bat", 84),
    ("yarn_kick", 90),
    ("yarn_done", 54),
    ("feather_notice", 42),
    ("feather_leap", 96),
    ("feather_swats", 100),
    ("feather_sneeze", 112),
    ("feather_trophy", 84),
    ("snub_turn", 120),
    ("sniff_stink", 126),
    ("crab_hop", 108),
    ("knead_biscuits", 136),
    ("fly_snap", 150),
    ("loaf_doze", 168),
    ("tail_scold", 144),
];

#[test]
fn the_built_tiggy_follows_its_reference() {
    let Some((asset, _)) = tiggy() else {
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
    // behaviour times the antics and the swap by it), and Tiggy's own.
    let table = Meta::default();
    let shared = ClipId::ALL
        .iter()
        .filter(|id| id.shared())
        .map(|&id| (id.name(), table.clip(id).frames));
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
    let shared = ClipId::ALL.iter().filter(|id| id.shared()).count();
    assert_eq!(asset.clips.len(), shared + OWN_CLIPS.len());
    // The one clip of Caillou's it has, the brace, is as long as the
    // engine's table says.
    assert_eq!(table.clip(ClipId::FallBrace).frames, 8);
    let materials: Vec<&MaterialKind> = asset.primitives.iter().map(|p| &p.material).collect();
    for kind in [
        MaterialKind::Body,
        MaterialKind::Feet,
        MaterialKind::Eye(Some(Side::Left)),
        MaterialKind::Eye(Some(Side::Right)),
        MaterialKind::Other("M_nose".into()),
        MaterialKind::Other("M_whisker".into()),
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
    // A soft body: its lower half on the cog, its head on the crown, the
    // two blended through the neck.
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
    assert!(on_cog > 1000 && on_crown > 1000 && blended > 500);
    let top = asset
        .primitives
        .iter()
        .flat_map(|p| p.positions.iter())
        .fold(f32::MIN, |top, p| top.max(p.y));
    assert!(
        (top - 0.8351).abs() <= 0.01,
        "0.84 m tall, ears included: {top}"
    );
}

#[test]
fn the_motion_engine_reads_tiggys_meta() {
    let Some((asset, meta)) = tiggy() else {
        return;
    };
    assert_eq!(meta.fps, FPS);
    assert!(meta.simulation_owned.is_empty(), "the clips bake its tail");
    assert_eq!(meta.walk_speed, 0.25);
    assert!(!meta.rigid, "a soft cub");
    let (low, high) = meta.squash_limits;
    assert!((low - 0.86).abs() < 1e-6 && (high - 1.14).abs() < 1e-6);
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
fn the_motion_engine_drives_tiggy_through_everything() {
    let Some((asset, meta)) = tiggy() else {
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
    let Some((asset, meta)) = tiggy() else {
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

/// Its dance is a phrase of its own, four bars at 120 bpm (docs/tiggy.md,
/// "Its dance"): the engine's spin comes once a phrase, on its last beat,
/// and the clip lands it on its frame 0.
#[test]
fn it_dances_a_four_bar_phrase() {
    let Some((asset, meta)) = tiggy() else {
        return;
    };
    let dance = meta.clip(ClipId::DanceLoop);
    assert_eq!(dance.frames, 240, "sixteen beats of 15 frames");
    assert!(ClipId::DanceLoop.keeps_length(dance.frames, 30));
    assert!(!ClipId::DanceLoop.keeps_length(225, 30), "a whole phrase");
    assert!(
        !ClipId::DanceLoop.keeps_length(90, 30),
        "the spin's 16 beats divide it"
    );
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
        // The turn starts on beat 15 (7.5 s) and is half way round before 7.7 s.
        assert!(
            (7.45..7.8).contains(&into),
            "spin {k} at {into} s into its phrase"
        );
    }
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

/// Every scene that brings out Tiggy's own clips, with the clips it should
/// bring out.
fn own_clip_scenes(animator: &mut Animator) -> Vec<(&'static str, Vec<ClipId>, Vec<ClipId>)> {
    let ppm = 150.0;
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    let mut out = Vec::new();
    play(animator, &mut scene, 1.0, |_, _| {});
    // In a hurry: a gallop on all fours where the jelly rolls, dropped
    // onto them, and a skid to a stop.
    let mut seen = play(animator, &mut scene, 2.0, |s, _| {
        s.activity = SceneActivity::Rolling;
        s.velocity = Vec2::new(1.6 * ppm, 0.0);
        s.position.x += 1.6 * ppm / 30.0;
    });
    seen.extend(play(animator, &mut scene, 1.0, |s, _| {
        s.activity = SceneActivity::Idle;
        s.velocity = Vec2::ZERO;
    }));
    out.push((
        "hurry",
        seen,
        vec![ClipId::GallopDrop, ClipId::Gallop, ClipId::GallopSkid],
    ));
    // A hunt: it runs, creeps the last stretch, waits coiled, pounces,
    // lands on its prey.
    let mut seen = play(animator, &mut scene, 0.8, |s, _| {
        s.activity = SceneActivity::Hunting;
        s.velocity = Vec2::new(1.05 * ppm, 0.0);
        s.position.x += 1.05 * ppm / 30.0;
    });
    seen.extend(play(animator, &mut scene, 1.5, |s, _| {
        s.velocity = Vec2::new(0.15 * ppm, 0.0);
        s.position.x += 0.15 * ppm / 30.0;
    }));
    seen.extend(play(animator, &mut scene, 1.0, |s, _| {
        s.velocity = Vec2::ZERO;
    }));
    let (up, g) = (3.0, 9.8);
    seen.extend(play(animator, &mut scene, 2.0 * up / g, |s, t| {
        s.activity = SceneActivity::Falling;
        s.velocity = Vec2::new(0.8 * ppm, (up - g * t) * ppm);
        s.position.x += 0.8 * ppm / 30.0;
        s.position.y = ((up * t - 0.5 * g * t * t) * ppm).max(1.0);
    }));
    seen.extend(play(animator, &mut scene, 1.5, |s, _| {
        s.activity = SceneActivity::Idle;
        s.velocity = Vec2::ZERO;
        s.position.y = 0.0;
    }));
    out.push((
        "hunt",
        seen,
        vec![
            ClipId::Gallop,
            ClipId::StalkCrouch,
            ClipId::ButtWiggle,
            ClipId::Pounce,
        ],
    ));
    assert!(
        !out[1].1.contains(&ClipId::PounceCatch),
        "a pounce that caught nothing peeks under its paws: {:?}",
        out[1].1
    );
    // Catch on: the pounce lands on the pointer, held in its paws: it
    // shows it caught it.
    let mut seen = play(animator, &mut scene, 1.0, |s, _| {
        s.activity = SceneActivity::Hunting;
        s.velocity = Vec2::ZERO;
    });
    seen.extend(play(animator, &mut scene, 2.0 * up / g, |s, t| {
        s.activity = SceneActivity::Falling;
        s.velocity = Vec2::new(0.8 * ppm, (up - g * t) * ppm);
        s.position.x += 0.8 * ppm / 30.0;
        s.position.y = ((up * t - 0.5 * g * t * t) * ppm).max(1.0);
        s.caught = t > 0.3;
    }));
    seen.extend(play(animator, &mut scene, 1.5, |s, t| {
        s.activity = SceneActivity::Idle;
        s.velocity = Vec2::ZERO;
        s.position.y = 0.0;
        s.caught = t < 1.0;
    }));
    out.push(("catch", seen, vec![ClipId::Pounce, ClipId::PounceCatch]));
    // Carried fast: a flail, then cool once carried slowly.
    let mut seen = play(animator, &mut scene, 1.5, |s, t| {
        s.activity = SceneActivity::Held;
        s.held = Some(Held::default());
        s.position = Vec2::new(300.0 + (t * 9.0).sin() * 120.0, 400.0);
    });
    seen.extend(play(animator, &mut scene, 1.5, |_, _| {}));
    out.push((
        "carried",
        seen,
        vec![ClipId::GrabbedFlail, ClipId::GrabbedCool],
    ));
    // Thrown down hard: it braces, and lands a superhero landing it
    // overdoes; a heavy one that is not so hard lands on its feet (or
    // overdoes it, now and then).
    let mut seen = play(animator, &mut scene, 0.4, |s, t| {
        s.activity = SceneActivity::Falling;
        s.held = None;
        s.velocity = Vec2::new(0.0, -12.0 * ppm);
        s.position.y = (300.0 - t * 12.0 * ppm).max(10.0);
    });
    seen.extend(play(animator, &mut scene, 3.0, |s, _| {
        s.activity = SceneActivity::Idle;
        s.velocity = Vec2::ZERO;
        s.position.y = 0.0;
    }));
    out.push(("thrown", seen, vec![ClipId::FallBrace, ClipId::LandOverdo]));
    let mut landings = Vec::new();
    for _ in 0..6 {
        play(animator, &mut scene, 0.3, |s, t| {
            s.activity = SceneActivity::Falling;
            s.velocity = Vec2::new(0.0, -7.0 * ppm);
            s.position.y = (150.0 - t * 7.0 * ppm).max(5.0);
        });
        landings.extend(play(animator, &mut scene, 2.0, |s, _| {
            s.activity = SceneActivity::Idle;
            s.velocity = Vec2::ZERO;
            s.position.y = 0.0;
        }));
    }
    out.push(("landed", landings, vec![ClipId::LandCat]));
    // Pleased with a job done, it struts off.
    let mut seen = play(animator, &mut scene, 2.0, |s, _| react(s, Reaction::Done));
    scene.reaction = None;
    seen.extend(play(animator, &mut scene, 2.0, |s, _| {
        s.activity = SceneActivity::Walking;
        s.velocity = Vec2::new(0.25 * ppm, 0.0);
        s.position.x += 0.25 * ppm / 30.0;
    }));
    out.push(("pleased", seen, vec![ClipId::Strut]));
    // Long after, a stroll round a pointer near it is a prowl.
    play(animator, &mut scene, 30.0, |s, _| {
        s.activity = SceneActivity::Idle;
        s.velocity = Vec2::ZERO;
    });
    let seen = play(animator, &mut scene, 2.0, |s, _| {
        s.pointer = Some(Vec2::new(0.6 * ppm, 0.3 * ppm));
        s.activity = SceneActivity::Walking;
        s.velocity = Vec2::new(0.2 * ppm, 0.0);
        s.position.x += 0.2 * ppm / 30.0;
    });
    scene.pointer = None;
    out.push(("prowl", seen, vec![ClipId::Prowl]));
    // Sleepy: its biggest yawn.
    let seen = play(animator, &mut scene, 2.0, |s, _| {
        s.activity = SceneActivity::Idle;
        s.velocity = Vec2::ZERO;
        react(s, Reaction::Sleepy);
    });
    scene.reaction = None;
    out.push(("sleepy", seen, vec![ClipId::YawnBig]));
    // A long sleep: it curls up tighter, and wakes its own way.
    let mut seen = play(animator, &mut scene, 50.0, |s, _| {
        s.activity = SceneActivity::Sleeping;
    });
    seen.extend(play(animator, &mut scene, 3.0, |s, _| {
        s.activity = SceneActivity::Idle;
    }));
    out.push(("asleep", seen, vec![ClipId::SleepCurl, ClipId::WakeUp]));
    // A long rest: its idle scenes, each once before any again.
    let seen = play(animator, &mut scene, 1800.0, |s, _| {
        s.activity = SceneActivity::Idle;
    });
    out.push((
        "idle",
        seen,
        vec![
            ClipId::GroomPaw,
            ClipId::SnubTurn,
            ClipId::SniffStink,
            ClipId::CrabHop,
            ClipId::KneadBiscuits,
            ClipId::FlySnap,
            ClipId::LoafDoze,
            ClipId::TailScold,
        ],
    ));
    // Its antics, each picked twice: the shared clip, then its own act.
    let mut seen = Vec::new();
    for antic in Antic::IDLE {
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
            ClipId::StretchCat,
            ClipId::Flex,
            ClipId::TinyRoar,
            ClipId::StrutLap,
            ClipId::TailChase,
            ClipId::KnockOff,
        ],
    ));
    // Coiled at a pointer in reach of its paw: a swat.
    let seen = play(animator, &mut scene, 2.0, |s, _| {
        s.activity = SceneActivity::Hunting;
        s.pointer = Some(Vec2::new(0.4 * ppm, 0.2 * ppm));
    });
    scene.pointer = None;
    scene.activity = SceneActivity::Idle;
    out.push(("swat", seen, vec![ClipId::ButtWiggle, ClipId::Swat]));
    // A meeting soon: a glance at its wrist.
    let seen = play(animator, &mut scene, 2.0, |s, _| {
        react(s, Reaction::MeetingSoon)
    });
    out.push(("meeting", seen, vec![ClipId::WatchGlance]));
    out
}

#[test]
fn tiggy_plays_its_own_clips_and_the_others_never_do() {
    let Some((asset, meta)) = tiggy() else {
        return;
    };
    let mut animator = Animator::with_meta(&asset, meta);
    for (name, seen, expected) in own_clip_scenes(&mut animator) {
        for clip in expected {
            assert!(seen.contains(&clip), "{name}: no {clip:?} in {seen:?}");
        }
    }
    let own = |clip: &ClipId| clip.index() >= ClipId::StalkCrouch.index();
    for other in ["jelly/jelly.glb", "caillou/caillou.glb"] {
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
                "{other} played a tiggy's clip ({name}): {seen:?}"
            );
        }
    }
}

/// The engine sways its tail when the body is moved, and its ears twitch
/// now and then while it rests: the pose leaves the clip's.
#[test]
fn its_tail_sways_and_its_ears_twitch() {
    let Some((asset, meta)) = tiggy() else {
        return;
    };
    let skeleton = &asset.skeleton;
    let tail = skeleton.find("tail_03").unwrap();
    let ear = skeleton.find("ear_L").unwrap();
    let mut animator = Animator::with_meta(&asset, meta);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    let dt = 1.0 / FPS;
    let mut ear_moved = 0.0f32;
    let mut last_ear = None;
    for _ in 0..(30.0 * FPS) as usize {
        scene.tick += 1;
        let frame = animator.update(dt, &scene);
        let r = frame.pose.locals[ear].r;
        if let Some(last) = last_ear {
            ear_moved = ear_moved.max(r.angle_between(last));
        }
        last_ear = Some(r);
    }
    assert!(ear_moved > 0.05, "the ears never twitched: {ear_moved}");
    // Yanked sideways, the tail swings away from its clip's pose.
    let still = animator.update(dt, &scene).pose.locals[tail].r;
    let mut swung = 0.0f32;
    for i in 0..30 {
        scene.tick += 1;
        scene.activity = SceneActivity::Held;
        scene.held = Some(Held::default());
        scene.position.x += if i < 5 { 30.0 } else { 0.0 };
        scene.position.y = 300.0;
        let frame = animator.update(dt, &scene);
        swung = swung.max(frame.pose.locals[tail].r.angle_between(still));
    }
    assert!(swung > 0.05, "the tail never swung: {swung}");
}

#[test]
fn its_tail_swings_across_when_it_turns_round() {
    let Some((asset, meta)) = tiggy() else {
        return;
    };
    let skeleton = &asset.skeleton;
    let tip = skeleton.find("tail_05").unwrap();
    let mut animator = Animator::with_meta(&asset, meta);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    let dt = 1.0 / FPS;
    // Where the tail's tip shows, window points from the creature's middle.
    let tip_x = |animator: &mut Animator, scene: &mut CreatureScene| {
        scene.tick += 1;
        let frame = animator.update(dt, scene);
        let world = frame.pose.world(skeleton);
        let middle = frame.model.transform_point3(glam::Vec3::ZERO).x;
        frame.model.transform_point3(world[tip].w_axis.truncate()).x - middle
    };
    let mut before = 0.0;
    for _ in 0..60 {
        before = tip_x(&mut animator, &mut scene);
    }
    assert!(
        before < -20.0,
        "facing right its tail shows on the left: {before}"
    );
    // Turned round at once: the model is mirrored, the tail does not jump.
    scene.facing = -1.0;
    let after = tip_x(&mut animator, &mut scene);
    assert!(
        (after - before).abs() < 25.0,
        "the tail jumped from {before} to {after} points"
    );
    let mut settled = after;
    for _ in 0..45 {
        settled = tip_x(&mut animator, &mut scene);
    }
    assert!(
        settled > 20.0,
        "it swung across to its other side: {settled}"
    );
}

/// Its own play (tiggy.play.json, docs/tiggy.md "Its play"): its yarn and
/// its feather each have their own clips, not the jelly's; every act finds
/// its toy on the floor where the approach leaves it (socket_toy at frame 0
/// on the floor `stand_m` ahead) and lets go of it; a yarn act sends it
/// rolling off, a feather act lets it down where it lay, so the next act
/// and the trophy finish pick it up there.
#[test]
fn tiggy_plays_its_toys_its_own_way() {
    use wibble::creature::kind::TIGGY;
    use wibble::creature::play::Action;
    use wibble::creature::scene::ToyLook;
    let Some((asset, _)) = tiggy() else {
        return;
    };
    let plays = TIGGY.own_play();
    let animator = Animator::new(&asset);
    let toy = ["socket_toy".to_string()];
    for look in [ToyLook::Yarn, ToyLook::Feather] {
        let book = plays
            .of(look)
            .unwrap_or_else(|| panic!("a play of {look:?}"));
        let name = look.name();
        assert!(book.acts.len() >= 3, "{name}: its acts");
        let own = |clip: &str| clip.starts_with(name) || clip == "groom_paw";
        for beat in book.notice.iter().chain(&book.finish).chain(&book.give_up) {
            assert!(own(&beat.clip), "{name}: {} is not its own", beat.clip);
        }
        let stand = book.approach.stand as f32;
        let floor = Vec3::new(stand, 0.056, 0.0);
        for act in &book.acts {
            let beat = &act.beat;
            assert!(beat.clip.starts_with(name), "{name}: {}", beat.clip);
            let start = animator
                .own_play_point(&beat.clip, 0.0, &toy, Vec3::ZERO)
                .unwrap();
            assert!(
                start.distance(floor) < 0.01,
                "{}: starts at {start}",
                beat.clip
            );
            let last = beat.cues.last().expect("its cues");
            let Action::Release { velocity } = last.action else {
                panic!("{}: ends holding the toy", beat.clip);
            };
            let at = Vec3::from(last.point);
            match look {
                ToyLook::Yarn => assert!(velocity[0] > 0.3, "{}: rolled off", beat.clip),
                _ => assert!(
                    velocity == [0.0, 0.0] && (at - floor).length() < 0.06,
                    "{}: down at {at}",
                    beat.clip
                ),
            }
        }
    }
}

/// Joints and points of its paws and feet, in window points with its
/// travel added back (where they are on the desktop), frame by frame, for
/// a run of `steps(frame) -> (activity, speed m/s)` at size 1: a speed
/// the other way turns it round as the behaviour does (its facing swung
/// through the front over its temperament's turn).
struct Run {
    clips: Vec<ClipId>,
    /// Per frame: the feet (ankles) and the paws (their centres), x and y
    /// in desktop points.
    contacts: Vec<[Vec2; 4]>,
    /// Per frame: every joint as drawn (mirrored when it faces left), in
    /// its window (meters).
    joints: Vec<Vec<Vec3>>,
    /// The joints' names, in `joints`' order.
    names: Vec<String>,
    /// Per frame: the clip leading the base layer.
    leads: Vec<ClipId>,
}

/// Seconds its facing takes to swing round (`Temperament::TIGGY`'s turn).
const TURN: f32 = 0.16;

fn run(
    asset: &CreatureAsset,
    meta: Meta,
    frames: usize,
    steps: impl Fn(usize) -> (SceneActivity, f32),
) -> Run {
    let skeleton = &asset.skeleton;
    let feet = [
        skeleton.find("foot_L").unwrap(),
        skeleton.find("foot_R").unwrap(),
    ];
    let paws: Vec<_> = ["socket_hand_L", "socket_hand_R"]
        .iter()
        .map(|name| {
            asset
                .sockets
                .iter()
                .find(|s| s.name == *name)
                .unwrap()
                .clone()
        })
        .collect();
    let mut animator = Animator::with_meta(asset, meta);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    let ppm = 150.0;
    let mut out = Run {
        clips: Vec::new(),
        contacts: Vec::new(),
        joints: Vec::new(),
        names: skeleton
            .joints
            .iter()
            .filter(|joint| !joint.name.starts_with("ctrl_"))
            .map(|joint| joint.name.clone())
            .collect(),
        leads: Vec::new(),
    };
    let mut way = 1.0f32;
    let mut turned = TURN;
    for i in 0..frames {
        let (activity, speed) = steps(i);
        if speed.abs() > 0.01 && speed.signum() != way {
            way = speed.signum();
            turned = 0.0;
        }
        turned += 1.0 / FPS;
        let k = (turned / TURN).clamp(0.0, 1.0);
        scene.facing = -way + 2.0 * way * k * k * (3.0 - 2.0 * k);
        scene.tick += 1;
        scene.activity = activity;
        scene.velocity = Vec2::new(speed * ppm, 0.0);
        scene.position.x += speed * ppm / FPS;
        let frame = animator.update(1.0 / FPS, &scene);
        let world = frame.pose.world(skeleton);
        let at = |p: Vec3| {
            let q = frame.model.transform_point3(p);
            Vec2::new(q.x + scene.position.x, q.y)
        };
        out.contacts.push([
            at(world[feet[0]].transform_point3(Vec3::ZERO)),
            at(world[feet[1]].transform_point3(Vec3::ZERO)),
            at(socket_position(&world, &paws[0])),
            at(socket_position(&world, &paws[1])),
        ]);
        // The body's bones (the data bones carry the face, not a place).
        out.joints.push(
            world
                .iter()
                .zip(&skeleton.joints)
                .filter(|(_, joint)| !joint.name.starts_with("ctrl_"))
                .map(|(m, _)| frame.model.transform_point3(m.transform_point3(Vec3::ZERO)) / ppm)
                .collect(),
        );
        let clip = animator.clips().0.unwrap();
        out.leads.push(clip);
        if out.clips.last() != Some(&clip) {
            out.clips.push(clip);
        }
    }
    out
}

/// How far (points) a paw or a foot moves along the desktop while it stands
/// on the floor, at most: the frames it is within 2.5 points of its lowest,
/// the first and last of each stand left out (it is landing, lifting).
fn slip(contacts: &[[Vec2; 4]], part: usize) -> f32 {
    let low = contacts
        .iter()
        .map(|c| c[part].y)
        .fold(f32::INFINITY, f32::min);
    let mut worst = 0.0f32;
    let mut stand: Vec<f32> = Vec::new();
    for c in contacts
        .iter()
        .chain(std::iter::once(&[Vec2::splat(1e9); 4]))
    {
        if c[part].y < low + 2.5 {
            stand.push(c[part].x);
            continue;
        }
        if stand.len() > 2 {
            let inner = &stand[1..stand.len() - 1];
            let (lo, hi) = inner
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), &x| {
                    (a.min(x), b.max(x))
                });
            worst = worst.max(hi - lo);
        }
        stand.clear();
    }
    worst
}

/// As `slip`, the first and last frame of each stand counted.
fn slip_all(contacts: &[[Vec2; 4]], part: usize) -> f32 {
    let low = contacts
        .iter()
        .map(|c| c[part].y)
        .fold(f32::INFINITY, f32::min);
    let mut worst = 0.0f32;
    let mut stand: Vec<f32> = Vec::new();
    for c in contacts
        .iter()
        .chain(std::iter::once(&[Vec2::splat(1e9); 4]))
    {
        if c[part].y < low + 2.5 {
            stand.push(c[part].x);
            continue;
        }
        let (lo, hi) = stand
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), &x| {
                (a.min(x), b.max(x))
            });
        if stand.len() > 1 {
            worst = worst.max(hi - lo);
        }
        stand.clear();
    }
    worst
}

/// On all fours its paws and feet stand still on the desktop while it
/// gallops, slow, at a hunt's pace and at a roll's: the clip's ground goes
/// by at the pace the engine plays it.
#[test]
fn its_gallop_keeps_its_paws_and_feet_on_the_ground() {
    let Some((asset, meta)) = tiggy() else {
        return;
    };
    for speed in [0.7, 1.05, 1.6] {
        let r = run(&asset, meta.clone(), 150, |_| {
            (SceneActivity::Walking, speed)
        });
        assert!(r.clips.contains(&ClipId::Gallop), "{speed}: {:?}", r.clips);
        let steady = &r.contacts[45..];
        for (part, name) in ["left foot", "right foot", "left paw", "right paw"]
            .iter()
            .enumerate()
        {
            let s = slip(steady, part);
            assert!(
                s < 1.5,
                "{speed} m/s: its {name} slides {s:.2} points on the floor"
            );
        }
        // Its hind feet come off the floor straight up and down onto it
        // straight down: the frames they land and lift counted too.
        for (part, name) in ["left foot", "right foot"].iter().enumerate() {
            let s = slip_all(steady, part);
            assert!(
                s < 0.5,
                "{speed} m/s: its {name} slides {s:.2} points as it lands or lifts"
            );
        }
    }
}

/// The yardstick for a pop on the way into or out of its gallop is its
/// gallop's own (meters), for every joint but these: its tail, which its
/// way down from a stand whips round, and its left foot, which its skid
/// sets down hard. They keep the old gallop's biggest jump, this much (its
/// hind feet's swing, before they came off and down onto the floor
/// straight up and down): known jumps to bring down (docs/tiggy.md).
const GALLOP_POP: f32 = 0.0863;
const WHIPPED: [&str; 2] = ["tail_", "foot_L"];

/// A pop on the way in or out of its gallop, from frame `from` to `to`
/// of `r`, against its gallop's own (`own`): the worst of the other joints
/// and of [`WHIPPED`], each against its yardstick; `None` if none jumps
/// more than a quarter past it.
fn gallop_pop(r: &Run, from: usize, to: usize, own: f32) -> Option<String> {
    let mut worst = (0.0f32, 0.0f32, String::new());
    for (i, name) in r.names.iter().enumerate() {
        let whipped = WHIPPED.iter().any(|w| name.starts_with(w));
        let yardstick = if whipped { GALLOP_POP.max(own) } else { own };
        for f in from.max(1)..to.min(r.joints.len() - 1) {
            let (a, b, c) = (r.joints[f - 1][i], r.joints[f][i], r.joints[f + 1][i]);
            let pop = ((a + c) * 0.5 - b).length();
            if pop / yardstick > worst.0 {
                worst = (pop / yardstick, pop, format!("{name} at frame {f}"));
            }
        }
    }
    (worst.0 > 1.25).then(|| {
        format!(
            "{:.4} m ({}), its gallop's own {own:.4} m",
            worst.1, worst.2
        )
    })
}

/// The biggest jump of any joint between two frames, against the frames
/// before and after (meters): a pop.
fn pops(joints: &[Vec<Vec3>], from: usize, to: usize) -> f32 {
    let mut worst = 0.0f32;
    for f in from.max(1)..to.min(joints.len() - 1) {
        for ((a, b), c) in joints[f - 1].iter().zip(&joints[f]).zip(&joints[f + 1]) {
            worst = worst.max(((*a + *c) * 0.5 - *b).length());
        }
    }
    worst
}

/// Its upright walk stays its walk: at a walk's pace it never drops.
/// In a hurry it drops onto all fours, slowed to a walk it rises back onto
/// its hind legs and walks on, stopped dead it skids and gets up; a hurry
/// on and off quickly never flickers between them; and nothing pops on the
/// way in or out (no joint jumps more than in its gallop itself).
#[test]
fn it_drops_onto_all_fours_and_gets_back_up_smoothly() {
    let Some((asset, meta)) = tiggy() else {
        return;
    };
    for speed in [0.1, 0.25, 0.38] {
        let r = run(&asset, meta.clone(), 120, |_| {
            (SceneActivity::Walking, speed)
        });
        assert_eq!(r.clips, [ClipId::WalkWaddle], "{speed} m/s");
    }
    let steady = run(&asset, meta.clone(), 120, |_| {
        (SceneActivity::Walking, 1.05)
    });
    let gallop = pops(&steady.joints, 45, 120);
    // Off from a stand, a dead stop; off again, slowed to a walk, a stop.
    let r = run(&asset, meta.clone(), 330, |i| match i {
        0..15 => (SceneActivity::Idle, 0.0),
        15..75 => (SceneActivity::Walking, 1.05),
        75..150 => (SceneActivity::Idle, 0.0),
        150..210 => (SceneActivity::Walking, 1.05),
        210..270 => (SceneActivity::Walking, 0.25),
        _ => (SceneActivity::Idle, 0.0),
    });
    assert_eq!(
        r.clips,
        [
            ClipId::IdleBreathe,
            ClipId::GallopDrop,
            ClipId::Gallop,
            ClipId::GallopSkid,
            ClipId::IdleBreathe,
            ClipId::GallopDrop,
            ClipId::Gallop,
            ClipId::GallopRise,
            ClipId::WalkWaddle,
            ClipId::IdleBreathe,
        ]
    );
    if let Some(pop) = gallop_pop(&r, 1, 330, gallop) {
        panic!("a pop on the way in or out: {pop}");
    }
    // A hurry on and off every few frames: it brakes and bounds on, never
    // all the way up and down again, and never pops.
    let r = run(&asset, meta, 240, |i| {
        let fast = i >= 15 && (i / 9) % 2 == 0;
        (SceneActivity::Walking, if fast { 1.05 } else { 0.25 })
    });
    assert!(
        !r.clips[2..].contains(&ClipId::WalkWaddle) && !r.clips[2..].contains(&ClipId::GallopDrop),
        "up and down again: {:?}",
        r.clips
    );
    if let Some(pop) = gallop_pop(&r, 1, 240, gallop) {
        panic!("a pop as it brakes and bounds on: {pop}");
    }
}

/// The biggest jump between two frames (meters, against the frames before
/// and after) of the joints whose names start with `prefix`.
fn pops_of(r: &Run, prefix: &str, from: usize, to: usize) -> f32 {
    let picked: Vec<usize> = r
        .names
        .iter()
        .enumerate()
        .filter(|(_, n)| n.starts_with(prefix))
        .map(|(i, _)| i)
        .collect();
    let mut worst = 0.0f32;
    for f in from.max(1)..to.min(r.joints.len() - 1) {
        for &i in &picked {
            let (a, b, c) = (r.joints[f - 1][i], r.joints[f][i], r.joints[f + 1][i]);
            worst = worst.max(((a + c) * 0.5 - b).length());
        }
    }
    worst
}

/// Turned round at a gallop, its tail does not jump to its other side nor
/// swing round over its head: it stays out behind it as it whips round,
/// moving no more from one frame to the next than in its stride.
#[test]
fn turned_round_at_a_gallop_its_tail_stays_behind_it() {
    let Some((asset, meta)) = tiggy() else {
        return;
    };
    let steady = run(&asset, meta.clone(), 120, |_| {
        (SceneActivity::Walking, 1.05)
    });
    let stride = pops_of(&steady, "tail_", 45, 120);
    let r = run(&asset, meta, 150, |i| {
        let way = if i < 75 { 1.0 } else { -1.0 };
        (SceneActivity::Walking, 1.05 * way)
    });
    assert!(
        !r.clips[2..].contains(&ClipId::GallopRise) && !r.clips[2..].contains(&ClipId::GallopSkid),
        "it turns round on all fours: {:?}",
        r.clips
    );
    let turn = pops_of(&r, "tail_", 70, 100);
    // It whips round with its body (which jumps as much), never on its own.
    assert!(
        turn <= stride * 2.0,
        "its tail jumps {turn:.4} m as it turns round, {stride:.4} m in its stride"
    );
    // Over its head: above its ears, neither off to a side nor well
    // behind them (up behind it, it shows over its back as it whips round).
    let ears = r.names.iter().position(|n| n == "ear_L").unwrap();
    let tip = r.names.iter().position(|n| n == "tail_05").unwrap();
    for f in 72..100 {
        let (t, e) = (r.joints[f][tip], r.joints[f][ears]);
        assert!(
            t.y < e.y + 0.05 || (t.x - e.x).abs() > 0.15 || t.z < e.z - 0.15,
            "frame {f}: its tail over its head ({t} against its ear {e})"
        );
    }
}

/// How fast (m a frame) the top of its head comes down at most, from a
/// stand into its gallop.
fn crush(r: &Run, from: usize, to: usize) -> f32 {
    let top = |f: usize| {
        r.names
            .iter()
            .zip(&r.joints[f])
            .filter(|(n, _)| !n.starts_with("tail_") && *n != "toy" && *n != "pebble")
            .map(|(_, p)| p.y)
            .fold(f32::NEG_INFINITY, f32::max)
    };
    (from.max(1)..to)
        .map(|f| top(f - 1) - top(f))
        .fold(0.0, f32::max)
}

/// Off from a stand either way (to the left it turns round as it goes) it
/// goes down onto all fours over a few frames, never crushed in one; its
/// feet hold on the floor as it sets off, and nothing pops.
#[test]
fn it_drops_onto_all_fours_as_smoothly_either_way() {
    let Some((asset, meta)) = tiggy() else {
        return;
    };
    let steady = run(&asset, meta.clone(), 120, |_| {
        (SceneActivity::Walking, 1.05)
    });
    let gallop = pops(&steady.joints, 45, 120);
    let mut crushes = Vec::new();
    for way in [1.0, -1.0] {
        let r = run(&asset, meta.clone(), 75, |i| {
            if i < 15 {
                (SceneActivity::Idle, 0.0)
            } else {
                (SceneActivity::Walking, 1.05 * way)
            }
        });
        assert_eq!(
            &r.clips[..3],
            [ClipId::IdleBreathe, ClipId::GallopDrop, ClipId::Gallop],
            "{way}"
        );
        crushes.push(crush(&r, 14, 27));
        // Turning round the model is drawn mirrored: a joint of one side
        // swaps with its other; the body's own pops are those facing on.
        if way > 0.0
            && let Some(pop) = gallop_pop(&r, 1, 75, gallop)
        {
            panic!("a pop dropping onto all fours: {pop}");
        }
    }
    eprintln!("crushes {crushes:?}");
    for (c, way) in crushes.iter().zip(["right", "left"]) {
        assert!(
            *c < 0.05,
            "toward the {way}: its head comes down {c:.4} m in a frame"
        );
    }
    assert!(
        crushes[1] < crushes[0] * 1.5 + 0.002,
        "down harder to the left than to the right: {crushes:?}"
    );
}

/// Stopped late in its rise back onto its hind legs, it gets up through
/// its skid's get-up: no pop, and its feet stay put on the floor once it
/// has stopped (the rise's ground no longer goes by under them): a shuffle
/// as the skid's stance comes in, then they hold.
#[test]
fn stopped_as_it_rises_it_gets_up_with_its_feet_planted() {
    let Some((asset, meta)) = tiggy() else {
        return;
    };
    let steady = run(&asset, meta.clone(), 120, |_| {
        (SceneActivity::Walking, 1.05)
    });
    let gallop = pops(&steady.joints, 45, 120);
    let stop = 78;
    let r = run(&asset, meta, 150, |i| match i {
        0..60 => (SceneActivity::Walking, 1.05),
        60..78 => (SceneActivity::Walking, 0.25),
        _ => (SceneActivity::Idle, 0.0),
    });
    let rise = r.clips.iter().position(|c| *c == ClipId::GallopRise);
    let skid = r.clips.iter().position(|c| *c == ClipId::GallopSkid);
    assert!(
        rise.is_some() && skid > rise,
        "a rise, then up through its skid: {:?}",
        r.clips
    );
    if let Some(pop) = gallop_pop(&r, 1, 150, gallop) {
        panic!("a pop as it stops while rising: {pop}");
    }
    for (part, name) in ["left foot", "right foot"].iter().enumerate() {
        let s = slip(&r.contacts[stop + 1..], part);
        assert!(s < 2.5, "stopped, its {name} slides {s:.2} points");
        let s = slip(&r.contacts[stop + 4..stop + 18], part);
        assert!(
            s < 0.5,
            "up through its skid, its {name} slides {s:.2} points"
        );
    }
}

/// Chasing its toy at a gallop, a stop of a frame or two (the toy rolled
/// back at it) and then its beat: the beat's clip comes in over its fade
/// at once, its paws in time with the toy, not after a whole skid.
#[test]
fn a_gallop_that_stops_for_its_toy_plays_the_beat_at_once() {
    use wibble::creature::kind::TIGGY;
    use wibble::creature::scene::{SceneBeat, SceneToy, ToyKind, ToyLook};
    let Some((asset, meta)) = tiggy() else {
        return;
    };
    let book = TIGGY.own_play().of(ToyLook::Yarn).expect("its yarn");
    let beat = &book.acts[0].beat;
    let clip = meta.find(&beat.clip).expect("a clip it has");
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    let ppm = 150.0;
    play(&mut animator, &mut scene, 0.5, |_, _| {});
    play(&mut animator, &mut scene, 1.5, |s, _| {
        s.activity = SceneActivity::Chasing;
        s.velocity = Vec2::new(1.05 * ppm, 0.0);
        s.position.x += 1.05 * ppm / FPS;
    });
    assert_eq!(animator.clips().0, Some(ClipId::Gallop));
    play(&mut animator, &mut scene, 2.0 / FPS, |s, _| {
        s.velocity = Vec2::ZERO;
    });
    let yarn = |time: f32| SceneToy {
        kind: ToyKind::Marble {
            look: ToyLook::Yarn,
        },
        position: Vec2::new(45.0, 0.0),
        velocity: Vec2::ZERO,
        held: false,
        beat: Some(SceneBeat {
            beat,
            serial: 1,
            time,
            hold: None,
        }),
    };
    let seen = play(&mut animator, &mut scene, 0.25, |s, t| {
        s.activity = SceneActivity::Playing;
        s.toy = Some(yarn(t));
    });
    assert!(seen.contains(&clip), "its beat: {seen:?}");
    assert_eq!(animator.clips().0, Some(clip), "{seen:?}");
}

/// Slowed from a gallop to a crawl, its rise is played slowly (at the pace
/// of its travel): it still gets up at once, its chest coming up as its
/// hind feet land, never lingering crouched on its paws.
#[test]
fn slowed_to_a_crawl_it_rises_at_once() {
    let Some((asset, meta)) = tiggy() else {
        return;
    };
    for slow in [0.12, 0.18] {
        let r = run(&asset, meta.clone(), 120, |i| {
            if i < 60 {
                (SceneActivity::Walking, 1.05)
            } else {
                (SceneActivity::Walking, slow)
            }
        });
        assert!(
            r.clips.contains(&ClipId::GallopRise),
            "{slow}: {:?}",
            r.clips
        );
        let crown = r.names.iter().position(|n| n == "crown").unwrap();
        let ys: Vec<f32> = r.joints.iter().map(|j| j[crown].y).collect();
        let low = (62..100).min_by(|&a, &b| ys[a].total_cmp(&ys[b])).unwrap();
        let up = (low..120).find(|&f| ys[f] > 0.44).unwrap_or(120);
        let crouched = (60..up).filter(|&f| ys[f] < 0.40).count();
        assert!(
            up - low <= 6 && crouched <= 5,
            "{slow} m/s: up {} frames after its lowest, crouched {crouched} frames",
            up - low
        );
        // Up steadily: its crown never comes down again on its way up.
        for f in low..up {
            assert!(
                ys[f + 1] > ys[f],
                "{slow} m/s: frame {f}, a hitch on its way up"
            );
        }
    }
}

/// How far (points) its hind feet move along the desktop as it sets off
/// onto all fours at frame `from`: each foot from the frame before (or,
/// lifted then, from the frame it comes down) until its clip lifts it off
/// the floor (within 2.5 points of it), every frame's move added up.
/// Turning round, the mirror swaps its feet: they are paired as they stand.
fn setting_off(r: &Run, from: usize) -> [f32; 2] {
    let low = |p: usize| {
        r.contacts
            .iter()
            .map(|c| c[p].y)
            .fold(f32::INFINITY, f32::min)
    };
    let lows = [low(0), low(1)];
    let down = |f: usize, p: usize| r.contacts[f][p].y < lows[p] + 2.5;
    let mut moved = [0.0f32; 2];
    let mut stood = [down(from - 1, 0), down(from - 1, 1)];
    let mut done = [false; 2];
    for f in from..r.contacts.len() {
        let (a, b) = (r.contacts[f - 1], r.contacts[f]);
        let same = (b[0].x - a[0].x).abs() + (b[1].x - a[1].x).abs();
        let swapped = (b[0].x - a[1].x).abs() + (b[1].x - a[0].x).abs();
        // was[p]: the foot drawn as foot p in the frame before.
        let was = if swapped < same { [1, 0] } else { [0, 1] };
        let before = stood;
        for p in 0..2 {
            if done[was[p]] {
                continue;
            }
            let now = down(f, p);
            if before[was[p]] && now {
                moved[p] += (b[p].x - a[was[p]].x).abs();
            } else if before[was[p]] && !now {
                done[was[p]] = true;
            }
            stood[p] = now;
        }
        if swapped < same {
            moved.swap(0, 1);
            done.swap(0, 1);
        }
        if done == [true, true] {
            break;
        }
    }
    moved
}

/// Onto all fours its hind feet stand where they are until they push off:
/// from its rest, its walk or its creep at the pointer, coiled at it, from
/// a rise it bounds on from, at a crawl's pace, a hunt's and a roll's, and
/// turned round as it goes. The body sets off from them (held back off its
/// travel a moment, its legs as its clip has them), never they along the
/// floor (docs/tiggy.md, "Onto all fours").
#[test]
fn it_sets_off_onto_all_fours_with_its_feet_planted() {
    let Some((asset, meta)) = tiggy() else {
        return;
    };
    type Steps = Box<dyn Fn(usize) -> (SceneActivity, f32)>;
    let (idle, walk, hunt) = (
        SceneActivity::Idle,
        SceneActivity::Walking,
        SceneActivity::Hunting,
    );
    let off = |at: usize, before: (SceneActivity, f32), after: (SceneActivity, f32)| -> Steps {
        Box::new(move |i| if i < at { before } else { after })
    };
    let cases: Vec<(&str, usize, Steps, ClipId)> = vec![
        (
            "from its rest",
            15,
            off(15, (idle, 0.0), (walk, 1.05)),
            ClipId::GallopDrop,
        ),
        (
            "from its rest, slow",
            15,
            off(15, (idle, 0.0), (walk, 0.7)),
            ClipId::GallopDrop,
        ),
        (
            "from its rest, a roll's pace",
            15,
            off(15, (idle, 0.0), (walk, 1.6)),
            ClipId::GallopDrop,
        ),
        (
            "from its rest, turned round",
            15,
            off(15, (idle, 0.0), (walk, -1.05)),
            ClipId::GallopDrop,
        ),
        (
            "from its walk",
            45,
            off(45, (walk, 0.3), (walk, 1.05)),
            ClipId::GallopDrop,
        ),
        (
            "from its walk, turned round",
            45,
            off(45, (walk, -0.3), (walk, 1.05)),
            ClipId::GallopDrop,
        ),
        (
            "coiled at the pointer",
            30,
            off(30, (hunt, 0.0), (hunt, 1.05)),
            ClipId::Gallop,
        ),
        (
            "creeping at the pointer",
            45,
            off(45, (hunt, 0.1), (hunt, 1.05)),
            ClipId::Gallop,
        ),
    ];
    for (name, at, steps, into) in cases {
        let r = run(&asset, meta.clone(), at + 40, steps);
        assert_eq!(r.leads[at], into, "{name}: {:?}", r.clips);
        let moved = setting_off(&r, at);
        eprintln!("{name}: {moved:.2?} points");
        for (s, foot) in moved.iter().zip(["left", "right"]) {
            assert!(
                *s < 1.0,
                "{name}: its {foot} foot slides {s:.2} points as it sets off"
            );
        }
    }
}
