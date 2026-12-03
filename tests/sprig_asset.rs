//! Sprig, the fifth kind of wibble, a little potted plant that walks, as its
//! Blender build exports it (tools/blender/build_sprig.py): checked against
//! its reference the way Melow's asset is, its meta read by the motion
//! engine, the engine driving it through every activity and reaction
//! without a hitch, its waddle and its hurry planting their feet on the
//! ground they go over, and its own play's file fitting its clips; and
//! the engine playing its own clips where they belong (its bloom when a
//! task is done, its hug of its rim, its parachute, its plop, its antics,
//! its bask in the pointer's light, its perk up), its lean toward the
//! light and its droop at night, and no other kind ever playing them.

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
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/creatures/sprig")
}

/// The built Sprig, or `None` before the asset track has built it.
fn sprig() -> Option<(CreatureAsset, Meta)> {
    let glb = dir().join("sprig.glb");
    if !glb.is_file() {
        eprintln!("{} not built yet: skipped", glb.display());
        return None;
    }
    let asset = CreatureAsset::load(&glb).unwrap();
    let meta = Meta::load(&dir().join("sprig.meta.json")).unwrap();
    Some((asset, meta))
}

/// tools/blender/sprig_spec.py: every bone and its parent.
const BONES: [(&str, Option<&str>); 46] = [
    ("root", None),
    ("cog", Some("root")),
    ("crown", Some("cog")),
    ("stem_01", Some("crown")),
    ("stem_02", Some("stem_01")),
    ("stem_03", Some("stem_02")),
    ("bud", Some("stem_03")),
    ("petal_1", Some("bud")),
    ("petal_2", Some("bud")),
    ("petal_3", Some("bud")),
    ("petal_4", Some("bud")),
    ("petal_5", Some("bud")),
    ("leaf_L_01", Some("crown")),
    ("leaf_L_02", Some("leaf_L_01")),
    ("leaf_R_01", Some("crown")),
    ("leaf_R_02", Some("leaf_R_01")),
    ("leaf_B_01", Some("crown")),
    ("leaf_B_02", Some("leaf_B_01")),
    ("eye_L", Some("crown")),
    ("eye_R", Some("crown")),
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
    ("toy", Some("root")),
    ("ctrl_gaze", Some("root")),
    ("ctrl_lid_L", Some("root")),
    ("ctrl_lid_R", Some("root")),
    ("ctrl_mouth", Some("root")),
    ("ctrl_fx", Some("root")),
    ("ctrl_bloom", Some("root")),
    ("ctrl_light", Some("root")),
];

/// Each socket, its bone, where it is at rest in glTF space and, for a
/// contact, the way its +Y points. The jelly's nine names in Sprig's places
/// (picked up by the top of its pot, hung by its stem hooked over the top
/// edge), its flower's heart, its soil, its two side leaves, and where its
/// own play has its toy.
const SOCKETS: [(&str, &str, Vec3, Option<Vec3>); 15] = [
    ("socket_mouth", "crown", Vec3::new(0.0, 0.252, 0.2834), None),
    (
        "socket_hand_L",
        "hand_L",
        Vec3::new(0.3101, 0.2043, 0.0587),
        None,
    ),
    (
        "socket_hand_R",
        "hand_R",
        Vec3::new(-0.3101, 0.2043, 0.0587),
        None,
    ),
    ("socket_grab", "crown", Vec3::new(0.0, 0.53, -0.02), None),
    (
        "socket_cling_L",
        "cog",
        Vec3::new(0.286, 0.27, 0.0),
        Some(Vec3::new(1.0, 0.0, 0.0)),
    ),
    (
        "socket_cling_R",
        "cog",
        Vec3::new(-0.286, 0.27, 0.0),
        Some(Vec3::new(-1.0, 0.0, 0.0)),
    ),
    (
        "socket_cling_top",
        "stem_03",
        Vec3::new(0.009, 0.726, 0.0),
        Some(Vec3::new(0.0, 1.0, 0.0)),
    ),
    ("socket_bubble", "crown", Vec3::new(0.0, 0.912, 0.0), None),
    ("socket_chat", "cog", Vec3::new(0.0, 1.0, 0.0), None),
    ("socket_bud", "bud", Vec3::new(0.0, 0.802, 0.002), None),
    ("socket_soil", "crown", Vec3::new(0.0, 0.512, 0.06), None),
    (
        "socket_leaf_L",
        "leaf_L_02",
        Vec3::new(0.1789, 0.6218, 0.0678),
        None,
    ),
    (
        "socket_leaf_R",
        "leaf_R_02",
        Vec3::new(-0.1656, 0.6592, 0.0616),
        None,
    ),
    ("socket_toy", "toy", Vec3::ZERO, None),
    // Its watering can's rose, as the can is held at socket_toy.
    ("socket_spout", "toy", Vec3::new(0.1323, 0.0878, 0.0), None),
];

/// The slots the engine already fills with a kind's own clip where an asset
/// has it: Sprig plays its brace, its wake, its glance at its mitten and
/// its walk's start, stop, turn and hurry (`jog`) there, as made.
const SLOTS: [ClipId; 7] = [
    ClipId::FallBrace,
    ClipId::WakeUp,
    ClipId::WatchGlance,
    ClipId::WalkStart,
    ClipId::Jog,
    ClipId::WalkStop,
    ClipId::WalkTurn,
];

/// The clips of its own play with its toys (`sprig.play.json`), which the
/// engine knows by the meta's names alone (`ClipId::OWN`), and their frames:
/// the only clips of its the engine does not know, so they take its slots.
const PLAY_CLIPS: [(&str, u32); 11] = [
    ("puff_notice", 54),
    ("puff_blow", 66),
    ("puff_toss_catch", 72),
    ("puff_sneeze", 66),
    ("puff_flick", 54),
    ("puff_done", 100),
    ("can_notice", 54),
    ("can_water", 100),
    ("can_drink", 96),
    ("can_shower", 96),
    ("can_done", 66),
];

/// Its own clips, which the engine knows by name (docs/sprig.md, "Clips";
/// `ClipId::BaskLoop` on), and their frames.
const OWN_CLIPS: [(&str, u32); 28] = [
    ("bask_loop", 120),
    ("lean_to_light", 48),
    ("bloom", 150),
    ("droop", 60),
    ("perk_up", 45),
    ("morning_stretch", 75),
    ("pollen_sneeze", 66),
    ("leaf_shake", 36),
    ("leaf_wave", 60),
    ("hug_rim", 60),
    ("parachute_fall", 30),
    ("plop_land", 48),
    ("sleep_fold", 90),
    ("leaf_count", 90),
    ("breeze_sway", 120),
    ("ladybug_peek", 84),
    ("sun_soak", 54),
    ("bloom_show", 78),
    ("remark_leaf", 36),
    ("leaf_high_five", 40),
    ("sun_hop", 36),
    ("stem_twirl", 132),
    ("leaf_flop", 162),
    ("soil_check", 138),
    ("leaf_fan", 126),
    ("bud_sniff", 126),
    ("root_wiggle", 114),
    ("leaf_polish", 120),
];

#[test]
fn the_built_sprig_follows_its_reference() {
    let Some((asset, _)) = sprig() else {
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
    // behaviour times the antics and the swap by it), the slots it fills,
    // its play's and its own.
    let table = Meta::default();
    let shared = ClipId::ALL
        .iter()
        .filter(|id| id.shared() || SLOTS.contains(id))
        .map(|&id| (id.name(), table.clip(id).frames));
    for (name, frames) in shared.chain(PLAY_CLIPS).chain(OWN_CLIPS) {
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
        shared + SLOTS.len() + PLAY_CLIPS.len() + OWN_CLIPS.len()
    );
    // No other kind's own clip (the director would play it as theirs).
    for id in ClipId::ALL
        .into_iter()
        .filter(|id| !id.shared() && !id.is_own())
    {
        let its_own = id.index() >= ClipId::BaskLoop.index();
        assert_eq!(
            asset.clip(id.name()).is_some(),
            SLOTS.contains(&id) || its_own,
            "{}",
            id.name()
        );
    }
    let materials: Vec<&MaterialKind> = asset.primitives.iter().map(|p| &p.material).collect();
    for kind in [
        MaterialKind::Body,
        MaterialKind::Feet,
        MaterialKind::Eye(Some(Side::Left)),
        MaterialKind::Eye(Some(Side::Right)),
        MaterialKind::Other("M_soil".into()),
        MaterialKind::Other("M_stem".into()),
        MaterialKind::Other("M_leaf".into()),
        MaterialKind::Other("M_bud".into()),
        MaterialKind::Other("M_petal".into()),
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
    // A clay pot, a little soft: its lower half on the cog, its upper half
    // (the rim and all that grows out of it) on the crown, blended through
    // its belly.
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
    // Each petal rides its own bone, so the bud opens into a flower.
    let petals = asset
        .primitives
        .iter()
        .find(|p| p.material == MaterialKind::Other("M_petal".into()))
        .unwrap();
    let petal_bones: Vec<u16> = (1..=5)
        .map(|k| skeleton.find(&format!("petal_{k}")).unwrap() as u16)
        .collect();
    assert!(
        petals
            .joints
            .iter()
            .zip(&petals.weights)
            .all(|(j, w)| (0..4).all(|k| w[k] < 1e-4 || petal_bones.contains(&j[k]))),
        "the petals ride their bones"
    );
    let top = asset
        .primitives
        .iter()
        .flat_map(|p| p.positions.iter())
        .fold(f32::MIN, |top, p| top.max(p.y));
    assert!(
        (top - 0.8565).abs() <= 0.01,
        "0.86 m tall, its bud included: {top}"
    );
}

#[test]
fn the_motion_engine_reads_sprigs_meta() {
    let Some((asset, meta)) = sprig() else {
        return;
    };
    assert_eq!(meta.fps, FPS);
    assert!(meta.simulation_owned.is_empty(), "the clips bake its plant");
    assert!(
        (meta.walk_speed - 0.2125).abs() < 1e-6,
        "its waddle's 1x: two steps of 0.085 m in 0.8 s"
    );
    assert!(!meta.rigid, "a clay pot, a little soft");
    assert!(meta.tail.is_none(), "no tail to sway");
    let (low, high) = meta.squash_limits;
    assert!((low - 0.93).abs() < 1e-6 && (high - 1.07).abs() < 1e-6);
    assert!((meta.roll_radius - 0.30).abs() < 1e-6);
    let table = Meta::default();
    for id in ClipId::ALL
        .into_iter()
        .filter(|id| id.shared() || SLOTS.contains(id))
    {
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
    // Its hurry waddle, the engine's jog: two steps of 0.24 m a 20-frame loop.
    let jog = meta
        .clip(ClipId::Jog)
        .gait_speed
        .expect("its hurry's speed");
    assert!((jog - 0.72).abs() < 1e-5, "{jog}");
    // Its stem sways on the meta's spring, its bud last.
    let stem = meta.stem.clone().expect("its stem");
    assert_eq!(stem.bones, ["stem_01", "stem_02", "stem_03", "bud"]);
    // Its play's clips each in a slot of its own, by name, as long as made,
    // and nothing else: its own clips the engine knows by name.
    let names: Vec<&str> = PLAY_CLIPS.iter().map(|(name, _)| *name).collect();
    assert_eq!(meta.own, names);
    for (name, frames) in OWN_CLIPS {
        let id = ClipId::from_name(name).unwrap_or_else(|| panic!("{name} known"));
        assert_eq!(meta.find(name), Some(id));
        let (built, documented) = (meta.clip(id), table.clip(id));
        assert_eq!(
            (built.frames, documented.frames),
            (frames, frames),
            "{name}"
        );
        assert_eq!(built.looping, documented.looping, "{name}");
        assert_eq!(built.layers, documented.layers, "{name}");
        assert_eq!(built.hold_last, documented.hold_last, "{name}");
        let sorted = |events: &[(wibble::motion::meta::Event, f32)]| {
            let mut e: Vec<_> = events.iter().map(|(e, t)| (*t, format!("{e:?}"))).collect();
            e.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            e
        };
        assert_eq!(sorted(&built.events), sorted(&documented.events), "{name}");
    }
    // Its lean toward the light, and its leaves.
    let light = meta.light.clone().expect("its lean toward the light");
    assert_eq!(light.across.len(), 10);
    assert_eq!(light.up.len(), 3);
    assert_eq!(light.leaves.len(), 3);
    assert!(
        light.droop.iter().all(|d| d.x < 0.0),
        "a droop sinks each leaf"
    );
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
fn the_motion_engine_drives_sprig_through_everything() {
    let Some((asset, meta)) = sprig() else {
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

/// Its dance is a phrase of its own, four bars at 120 bpm (docs/sprig.md,
/// "Its dance"): the engine's spin comes once a phrase, on its last beat,
/// and it holds its rim through the turn, both mittens up on it.
#[test]
fn it_dances_a_four_bar_phrase() {
    let Some((asset, meta)) = sprig() else {
        return;
    };
    let dance = meta.clip(ClipId::DanceLoop);
    assert_eq!(dance.frames, 240, "sixteen beats of 15 frames");
    assert!(ClipId::DanceLoop.keeps_length(dance.frames, 30));
    let skeleton = &asset.skeleton;
    let clip = asset.clip("dance_loop").expect("dance_loop");
    let hands = ["socket_hand_L", "socket_hand_R"]
        .map(|name| asset.socket(name).unwrap_or_else(|| panic!("{name}")));
    // The engine's turn, frames 225 to 240 (beat 15 to 16).
    for f in 225..238 {
        let mut pose = Pose::rest(skeleton);
        clip.sample(f as f32 / FPS, &mut pose);
        let world = pose.world(skeleton);
        for hand in &hands {
            let palm = socket_position(&world, hand);
            assert!(
                palm.y > 0.40 && palm.x.abs() < 0.27,
                "frame {f}: a mitten off its rim at {palm}"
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

/// A stroll at `speed` (m/s) for `seconds`, facing right.
fn stroll(
    animator: &mut Animator,
    scene: &mut CreatureScene,
    seconds: f32,
    speed: f32,
) -> Vec<ClipId> {
    let ppm = 150.0;
    play(animator, scene, seconds, |s, _| {
        s.activity = SceneActivity::Walking;
        s.facing = 1.0;
        let v = speed * ppm;
        s.velocity = Vec2::new(v, 0.0);
        s.position.x += v / FPS;
    })
}

/// It waddles off from a standstill, hurries along as a hurry waddle (never
/// a roll), and settles with its feet together as it stops: the walk's
/// slots the engine plays wherever an asset has them.
#[test]
fn it_waddles_hurries_and_never_rolls() {
    let Some((asset, meta)) = sprig() else {
        return;
    };
    let mut animator = Animator::with_meta(&asset, meta);
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    play(&mut animator, &mut scene, 1.0, |s, _| {
        s.activity = SceneActivity::Idle;
        s.velocity = Vec2::ZERO;
    });
    let mut seen = stroll(&mut animator, &mut scene, 4.0, 0.17);
    seen.extend(play(&mut animator, &mut scene, 2.0, |s, _| {
        s.activity = SceneActivity::Idle;
        s.velocity = Vec2::ZERO;
    }));
    for clip in [ClipId::WalkStart, ClipId::WalkWaddle, ClipId::WalkStop] {
        assert!(seen.contains(&clip), "no {clip:?} in {seen:?}");
    }
    let mut seen = play(&mut animator, &mut scene, 2.0, |s, _| {
        s.activity = SceneActivity::Rolling;
        s.velocity = Vec2::new(1.6 * 150.0, 0.0);
        s.position.x += 1.6 * 150.0 / FPS;
    });
    seen.extend(stroll(&mut animator, &mut scene, 2.0, 1.1));
    assert!(seen.contains(&ClipId::Jog), "{seen:?}");
    assert!(
        !seen.contains(&ClipId::RollLoop) && !seen.contains(&ClipId::RollStart),
        "{seen:?}"
    );
}

/// The clips alone, no engine: while a foot of its waddle or its hurry is
/// flat on the floor, it goes back at the meta's speed along its travel (25
/// degrees toward the viewer from +X, the runtime's yaw), the ground going
/// by under it: its stride and the speed the engine plays it for agree.
#[test]
fn its_clips_plant_their_feet_on_the_ground_they_go_over() {
    let Some((asset, meta)) = sprig() else {
        return;
    };
    let skeleton = &asset.skeleton;
    let feet = ["foot_L", "foot_R"].map(|name| skeleton.find(name).unwrap());
    let yaw = 25f32.to_radians();
    let travel = Vec3::new(yaw.cos(), 0.0, yaw.sin());
    let rest = Pose::rest(skeleton).world(skeleton);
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

/// Its feet never slide: waddling at its stroll, at a brisk pace and at
/// size 3, and hurrying slow and fast, a foot on the floor stays where it is
/// on the screen (within half a point) as long as it is down, its stride and
/// its playback tied to the ground it goes over.
#[test]
fn its_feet_stay_put_on_the_floor_while_it_waddles_and_hurries() {
    let Some((asset, meta)) = sprig() else {
        return;
    };
    let feet = ["foot_L", "foot_R"].map(|name| asset.skeleton.find(name).unwrap());
    let ankle = Pose::rest(&asset.skeleton).world(&asset.skeleton)[feet[0]]
        .w_axis
        .y;
    for (size, speed, clip) in [
        (1.0, 0.17, ClipId::WalkWaddle),
        (1.0, 0.4, ClipId::WalkWaddle),
        (3.0, 0.17, ClipId::WalkWaddle),
        (1.0, 0.8, ClipId::Jog),
        (1.0, 1.4, ClipId::Jog),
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
            let desk = Vec3::new(scene.position.x, scene.position.y, 0.0);
            feet.map(|j| frame.model.transform_point3(world[j].w_axis.truncate()) + desk)
        };
        for _ in 0..90 {
            step(&mut animator, &mut scene);
        }
        assert_eq!(animator.clips().0, Some(clip), "{size} {speed}");
        let mut track = Vec::new();
        for _ in 0..120 {
            track.push(step(&mut animator, &mut scene));
        }
        let flat = ankle * ppm + frame_floor(&asset, &meta, size);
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
        let least = if clip == ClipId::Jog { 6 } else { 40 };
        assert!(
            downs > least,
            "size {size} at {speed} m/s: its feet hardly touch the floor ({downs})"
        );
    }
}

/// Plays `seconds` with the scene as `step` leaves it, from a fresh rest.
fn fresh(asset: &CreatureAsset, meta: &Meta) -> (Animator, CreatureScene) {
    let mut animator = Animator::with_meta(asset, meta.clone());
    let mut scene = CreatureScene {
        size: 1.0,
        facing: 1.0,
        ..CreatureScene::default()
    };
    play(&mut animator, &mut scene, 1.0, |s, _| {
        s.activity = SceneActivity::Idle;
    });
    (animator, scene)
}

/// The scenes that call each of its own clips, the clips seen in each, and
/// those that must be there.
fn own_clip_scenes(
    asset: &CreatureAsset,
    meta: &Meta,
) -> Vec<(&'static str, Vec<ClipId>, Vec<ClipId>)> {
    let mut out = Vec::new();
    // A task done: it blooms.
    let (mut a, mut s) = fresh(asset, meta);
    let seen = play(&mut a, &mut s, 5.5, |s, t| {
        s.reaction = (t < 1.8).then_some(ActiveReaction {
            reaction: Reaction::Done,
            age: t,
        });
    });
    out.push(("done", seen, vec![ClipId::Bloom]));
    // Picked up: a kick, then it hugs its rim.
    let (mut a, mut s) = fresh(asset, meta);
    let seen = play(&mut a, &mut s, 3.0, |s, t| {
        s.activity = SceneActivity::Held;
        s.position.y = 150.0;
        s.held = Some(Held {
            kicking: t < 0.6,
            time: t,
            ..Held::default()
        });
    });
    out.push(("held", seen, vec![ClipId::HugRim]));
    // Dropped from high: under its leaves, then a plop on its feet.
    let (mut a, mut s) = fresh(asset, meta);
    let from = 800.0;
    let seen = play(&mut a, &mut s, 3.0, |s, t| {
        let g = 16.5 * 150.0;
        let y = from - 0.5 * g * t * t;
        if y > 0.0 {
            s.activity = SceneActivity::Falling;
            s.position.y = y;
            s.velocity = Vec2::new(0.0, -g * t);
        } else {
            s.activity = SceneActivity::Idle;
            s.position.y = 0.0;
            s.velocity = Vec2::ZERO;
        }
    });
    out.push(("drop", seen, vec![ClipId::ParachuteFall, ClipId::PlopLand]));
    // Its antics, each twice: the shared act, then its own.
    for (antic, clip) in [
        (Antic::Stretch, ClipId::MorningStretch),
        (Antic::Sneeze, ClipId::PollenSneeze),
        (Antic::Hop, ClipId::LeafShake),
        (Antic::Wave, ClipId::LeafWave),
        (Antic::Balance, ClipId::LeafCount),
        (Antic::Hum, ClipId::BreezeSway),
        (Antic::PeekAround, ClipId::LadybugPeek),
        (Antic::SlowBlink, ClipId::SunSoak),
        (Antic::Trip, ClipId::BloomShow),
    ] {
        let (mut a, mut s) = fresh(asset, meta);
        let length = antic.seconds() as f32;
        let seen = play(&mut a, &mut s, 2.0 * length + 3.0, |s, t| {
            let u = t - 0.5;
            let on = (0.0..length).contains(&u) || (length + 1.0..2.0 * length + 1.0).contains(&u);
            s.antic = on.then_some(antic);
        });
        out.push(("antic", seen, vec![clip]));
    }
    // The pointer resting by its leaves: it turns to it and basks.
    let (mut a, mut s) = fresh(asset, meta);
    let seen = play(&mut a, &mut s, 6.0, |s, _| {
        s.pointer = Some(Vec2::new(0.45 * 150.0, 0.8 * 150.0));
    });
    out.push(("sun", seen, vec![ClipId::LeanToLight, ClipId::BaskLoop]));
    // The pointer resting by its leaf: a leaf high five; over its bud: a
    // hop up to it.
    for (name, at, clip) in [
        ("five", Vec2::new(0.38, 0.6), ClipId::LeafHighFive),
        ("hop", Vec2::new(0.0, 1.15), ClipId::SunHop),
    ] {
        let (mut a, mut s) = fresh(asset, meta);
        let seen = play(&mut a, &mut s, 3.0, |s, _| {
            s.pointer = Some(at * 150.0);
        });
        out.push((name, seen, vec![clip]));
    }
    // A long rest, the pointer away: its idle scenes, each once before
    // any again.
    let (mut a, mut s) = fresh(asset, meta);
    let seen = play(&mut a, &mut s, 1800.0, |s, _| {
        s.activity = SceneActivity::Idle;
        s.pointer = None;
    });
    out.push((
        "idle",
        seen,
        vec![
            ClipId::LeafShake,
            ClipId::StemTwirl,
            ClipId::LeafFlop,
            ClipId::SoilCheck,
            ClipId::LeafFan,
            ClipId::BudSniff,
            ClipId::RootWiggle,
            ClipId::LeafPolish,
        ],
    ));
    // A remark said: its leaf pointed at its bubble, a nod.
    let (mut a, mut s) = fresh(asset, meta);
    let seen = play(&mut a, &mut s, 2.0, |s, t| {
        s.reaction = (t < 1.2).then_some(ActiveReaction {
            reaction: Reaction::Remark,
            age: t,
        });
    });
    out.push(("remark", seen, vec![ClipId::RemarkLeaf]));
    out
}

/// It plays its own clips where they belong, and the other kinds never do.
#[test]
fn sprig_plays_its_own_clips_and_the_others_never_do() {
    let Some((asset, meta)) = sprig() else {
        return;
    };
    for (name, seen, expected) in own_clip_scenes(&asset, &meta) {
        for clip in expected {
            assert!(seen.contains(&clip), "{name}: no {clip:?} in {seen:?}");
        }
    }
    let own = |clip: &ClipId| clip.index() >= ClipId::BaskLoop.index() && !clip.is_own();
    for other in ["jelly", "caillou", "tiggy", "melow"] {
        let path = dir().with_file_name(other).join(format!("{other}.glb"));
        if !path.is_file() {
            continue;
        }
        let other_asset = CreatureAsset::load(&path).unwrap();
        let other_meta = Meta::load(&path.with_extension("meta.json")).unwrap_or_default();
        for (name, seen, _) in own_clip_scenes(&other_asset, &other_meta) {
            assert!(
                !seen.iter().any(own),
                "{other} played a sprig's clip ({name}): {seen:?}"
            );
        }
    }
}

/// Held up, then let go from `from` points: the clips seen from the moment
/// it is let go.
fn let_go(asset: &CreatureAsset, meta: &Meta, from: f32) -> Vec<ClipId> {
    let (mut a, mut s) = fresh(asset, meta);
    play(&mut a, &mut s, 1.5, |s, t| {
        s.activity = SceneActivity::Held;
        s.position.y = from;
        s.held = Some(Held {
            kicking: t < 0.6,
            time: t,
            ..Held::default()
        });
    });
    s.held = None;
    play(&mut a, &mut s, 4.0, |s, t| {
        let g = 16.5 * 150.0;
        let y = from - 0.5 * g * t * t;
        if y > 0.0 {
            s.activity = SceneActivity::Falling;
            s.position.y = y;
            s.velocity = Vec2::new(0.0, -g * t);
        } else {
            s.activity = SceneActivity::Idle;
            s.position.y = 0.0;
            s.velocity = Vec2::ZERO;
        }
    })
}

/// Let go, it lands and shakes its leaves out; a short drop is too short
/// for its parachute, a long one opens it; dropped without being held
/// first, it does not shake.
#[test]
fn let_go_it_shakes_its_leaves_out_and_opens_them_on_a_long_fall() {
    let Some((asset, meta)) = sprig() else {
        return;
    };
    let low = let_go(&asset, &meta, 150.0);
    assert!(low.contains(&ClipId::LeafShake), "{low:?}");
    assert!(!low.contains(&ClipId::ParachuteFall), "{low:?}");
    let high = let_go(&asset, &meta, 400.0);
    for clip in [ClipId::ParachuteFall, ClipId::LeafShake] {
        assert!(high.contains(&clip), "{clip:?} not in {high:?}");
    }
    let drop = own_clip_scenes(&asset, &meta)
        .into_iter()
        .find(|(name, ..)| *name == "drop")
        .map(|(_, seen, _)| seen)
        .unwrap();
    assert!(!drop.contains(&ClipId::LeafShake), "{drop:?}");
}

/// Let go, the pointer left resting by its leaf: its leaves are shaken out
/// to the end before the leaf high five, never cut short by it.
#[test]
fn a_pointer_resting_by_its_leaf_waits_for_its_leaf_shake() {
    let Some((asset, meta)) = sprig() else {
        return;
    };
    let shake = asset
        .clips
        .iter()
        .find(|c| c.name == "leaf_shake")
        .map(|c| c.duration)
        .unwrap();
    let leaf = Vec2::new(0.38, 0.6) * 150.0;
    let mut bases = Vec::new();
    let (mut a, mut s) = fresh(&asset, &meta);
    play(&mut a, &mut s, 1.5, |s, t| {
        s.activity = SceneActivity::Held;
        s.position.y = 150.0;
        s.held = Some(Held {
            kicking: t < 0.6,
            time: t,
            ..Held::default()
        });
    });
    s.held = None;
    let dt = 1.0 / FPS;
    let mut t = 0.0;
    while t < 6.0 {
        let g = 16.5 * 150.0;
        let y = 150.0 - 0.5 * g * t * t;
        s.pointer = Some(leaf);
        if y > 0.0 {
            s.activity = SceneActivity::Falling;
            s.position.y = y;
            s.velocity = Vec2::new(0.0, -g * t);
        } else {
            s.activity = SceneActivity::Idle;
            s.position.y = 0.0;
            s.velocity = Vec2::ZERO;
        }
        s.tick += 1;
        s.activity_time += dt;
        a.update(dt, &s);
        bases.push(a.clips().0);
        t += dt;
    }
    let first = bases.iter().position(|c| *c == Some(ClipId::LeafShake));
    let first = first.expect("no leaf shake once let go");
    let run = bases[first..]
        .iter()
        .take_while(|c| **c == Some(ClipId::LeafShake))
        .count();
    assert!(
        run as f32 >= (shake * FPS).round() - 2.0,
        "its leaf shake cut after {run} frames of {}",
        shake * FPS
    );
}

/// While its puff rides its leaf, the clip owns its leaves (`ctrl_light.z`
/// 1): the engine's lean toward the pointer, or its droop at night, never
/// turns that leaf out from under the puff.
#[test]
fn its_puff_on_its_leaf_holds_its_leaves_from_the_light() {
    let Some((asset, _)) = sprig() else {
        return;
    };
    let skeleton = &asset.skeleton;
    let light = skeleton.find("ctrl_light").unwrap();
    let rest = Pose::rest(skeleton);
    // Each clip and the frames the puff is on its leaf (sprig_clips_toys.py).
    for (name, from, to) in [
        ("puff_toss_catch", 40, 72),
        ("puff_sneeze", 0, 28),
        ("puff_flick", 0, 20),
        ("puff_done", 0, 12),
    ] {
        let clip = asset.clip(name).unwrap();
        for f in from..=to {
            let mut pose = Pose::rest(skeleton);
            clip.sample(f as f32 / FPS, &mut pose);
            let held = pose.locals[light].t.z - rest.locals[light].t.z;
            assert!(held > 0.99, "{name} frame {f}: ctrl_light.z {held}");
        }
    }
}

/// Left alone a long while, then the pointer comes back by it: it perks up.
#[test]
fn left_alone_it_perks_up_when_the_pointer_comes_back() {
    let Some((asset, meta)) = sprig() else {
        return;
    };
    let (mut a, mut s) = fresh(&asset, &meta);
    s.pointer = None;
    // Long steps through the wait: nothing happens but rests and fidgets.
    for _ in 0..(9 * 60 * 2) {
        s.tick += 1;
        a.update(0.5, &s);
    }
    let seen = play(&mut a, &mut s, 2.0, |s, _| {
        s.pointer = Some(Vec2::new(150.0, 100.0));
    });
    assert!(seen.contains(&ClipId::PerkUp), "{seen:?}");
}

/// The bud's top, creature space, after `seconds` of the scene `step` sets.
fn bud_after(
    asset: &CreatureAsset,
    meta: &Meta,
    seconds: f32,
    step: impl FnMut(&mut CreatureScene, f32),
) -> (Vec3, Vec3) {
    let (mut a, mut s) = fresh(asset, meta);
    play(&mut a, &mut s, seconds, step);
    let frame = a.update(1.0 / FPS, &s);
    let world = frame.pose.world(&asset.skeleton);
    let bud = asset.skeleton.find("bud").unwrap();
    let leaf = asset.socket("socket_leaf_L").unwrap();
    (world[bud].w_axis.truncate(), socket_position(&world, leaf))
}

/// Its stem and its bud lean toward a pointer resting on either side of
/// it (whichever way it faces), toward the sky with none near; late at
/// night its leaves sink a little.
#[test]
fn it_leans_toward_the_light_and_droops_at_night() {
    let Some((asset, meta)) = sprig() else {
        return;
    };
    // Off the edge of its sunny side so it does not bask: the lean alone.
    let calm = |s: &mut CreatureScene| s.antic = None;
    let (sky, _) = bud_after(&asset, &meta, 2.0, |s, _| calm(s));
    let (right, _) = bud_after(&asset, &meta, 2.0, |s, _| {
        calm(s);
        s.pointer = Some(Vec2::new(1.3 * 150.0, 0.7 * 150.0));
    });
    let (left, _) = bud_after(&asset, &meta, 2.0, |s, _| {
        calm(s);
        s.pointer = Some(Vec2::new(-1.3 * 150.0, 0.7 * 150.0));
    });
    assert!(
        right.x > sky.x + 0.02,
        "toward its left: {right} from {sky}"
    );
    assert!(left.x < sky.x - 0.02, "toward its right: {left} from {sky}");
    // Facing left, the pointer on the screen's right is on its right.
    let (mirrored, _) = bud_after(&asset, &meta, 2.0, |s, _| {
        calm(s);
        s.facing = -1.0;
        s.pointer = Some(Vec2::new(1.3 * 150.0, 0.7 * 150.0));
    });
    assert!(mirrored.x < sky.x - 0.02, "{mirrored} from {sky}");
    // At night its leaves sink.
    let (_, day) = bud_after(&asset, &meta, 4.0, |s, _| calm(s));
    let (_, night) = bud_after(&asset, &meta, 4.0, |s, _| {
        calm(s);
        s.mood.night = true;
    });
    assert!(
        night.y < day.y - 0.01,
        "a leaf at night {night}, by day {day}"
    );
}

/// Its watering can (docs/sprig.md, "Its play"): held up on its mitten,
/// tipped so its long spout's rose is up over its leaves and in toward its
/// bud while it pours on itself (`can_water`, `can_shower`); down at its
/// rim over its soil while it drinks (`can_drink`). The can sits on its
/// palm all the while: socket_toy keeps its distance from the mitten.
#[test]
fn its_can_pours_over_its_bud_from_up_on_its_mitten() {
    let Some((asset, meta)) = sprig() else {
        return;
    };
    let skeleton = &asset.skeleton;
    let socket = |name: &str| asset.socket(name).unwrap_or_else(|| panic!("{name}"));
    let (toy, spout, hand) = (
        socket("socket_toy"),
        socket("socket_spout"),
        socket("socket_hand_L"),
    );
    let bud = socket("socket_bud");
    let pours = |name: &str| -> Vec<f32> {
        let id = meta.find(name).unwrap_or_else(|| panic!("no clip {name}"));
        meta.clip(id)
            .events
            .iter()
            .filter(|(e, _)| format!("{e:?}") == "Pour")
            .map(|(_, f)| *f)
            .collect()
    };
    for (name, over) in [
        ("can_water", true),
        ("can_shower", true),
        ("can_drink", false),
    ] {
        let clip = asset.clip(name).unwrap();
        let frames = pours(name);
        assert!(
            frames.len() >= 8,
            "{name}: a stream, {} pours",
            frames.len()
        );
        let mut grip: Option<f32> = None;
        for f in frames {
            let mut pose = Pose::rest(skeleton);
            clip.sample(f / FPS, &mut pose);
            let world = pose.world(skeleton);
            let (can, rose) = (socket_position(&world, toy), socket_position(&world, spout));
            let palm = socket_position(&world, hand);
            let d = (can - palm).length();
            let g = *grip.get_or_insert(d);
            assert!(
                (d - g).abs() < 0.004,
                "{name} frame {f}: the can slips, {d} from {g}"
            );
            assert!(rose.x < can.x, "{name} frame {f}: its spout in toward it");
            if over {
                let top = socket_position(&world, bud);
                assert!(rose.y > can.y + 0.02, "{name} frame {f}: its rose up");
                assert!(
                    rose.y > 0.62 && rose.x - top.x < 0.26,
                    "{name} frame {f}: rose at {rose}"
                );
            } else {
                assert!(
                    rose.y < 0.66 && rose.x.abs() < 0.2,
                    "{name} frame {f}: over its soil, {rose}"
                );
            }
        }
    }
}
