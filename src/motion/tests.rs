use std::path::Path;

use super::*;
use crate::creature::asset::DEV_PATH;
use crate::creature::face::{EyeShape, FaceParams, MouthShape};
use crate::creature::frame::ParticleKind;
use crate::creature::pose::skin_matrices;
use crate::creature::scene::{ActiveReaction, Cling, ClingSide, Held, Mood, Talk};

const FIXTURE: &[u8] = include_bytes!("../../tests/fixtures/mini_jelly.glb");
const TICK: f32 = 1.0 / 30.0;

/// The built creature, when the asset track's build is there.
fn jelly() -> Option<CreatureAsset> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(DEV_PATH);
    path.is_file().then(|| CreatureAsset::load(&path).unwrap())
}

/// Runs `scene` for `seconds` at `dt`, the tick advancing; the last frame.
fn run(animator: &mut Animator, scene: &mut CreatureScene, seconds: f32, dt: f32) -> CreatureFrame {
    let steps = (seconds / dt).round().max(1.0) as usize;
    let mut frame = None;
    for _ in 0..steps {
        scene.tick += 1;
        if let Some(r) = &mut scene.reaction {
            r.age += dt;
        }
        scene.activity_time += dt;
        frame = Some(animator.update(dt, scene));
    }
    frame.unwrap()
}

fn react(reaction: Reaction) -> Option<ActiveReaction> {
    Some(ActiveReaction { reaction, age: 0.0 })
}

fn finite(frame: &CreatureFrame) -> bool {
    frame.skin.iter().all(|m| m.is_finite())
        && frame.model.is_finite()
        && frame
            .pose
            .locals
            .iter()
            .all(|t| t.t.is_finite() && t.r.is_finite() && t.s.is_finite())
        && frame.face.gaze.iter().all(|g| g.is_finite())
        && frame.face.pupil_scale.is_finite()
        && frame.film.coverage.is_finite()
        && frame.film.bulge.is_finite()
        && frame.shadow.height.is_finite()
        && frame.shadow.center.is_finite()
        && frame
            .particles
            .iter()
            .all(|p| p.position.is_finite() && p.velocity.is_finite())
        && frame.ripples.iter().all(|r| r.origin.is_finite())
}

#[test]
fn a_frame_has_a_skin_matrix_per_skin_joint() {
    let asset = CreatureAsset::from_glb(FIXTURE).unwrap();
    let frame = Animator::new(&asset).update(1.0 / 30.0, &CreatureScene::default());
    assert_eq!(frame.skin.len(), asset.skeleton.skin_joints);
    assert_eq!(frame.pose.locals.len(), asset.skeleton.joints.len());
    assert_eq!(frame.face, FaceParams::default());
}

#[test]
fn the_model_puts_the_origin_at_the_footprints_and_mirrors_facing_left() {
    let footprint = Footprint::jelly(1.0);
    let right = CreatureScene::default();
    let model = model_matrix(&right, &footprint);
    let origin = model.transform_point3(Vec3::ZERO);
    assert!((origin.x as f64 - footprint.origin.x).abs() < 1e-3);
    // The creature's left (+X, 0.1 m) is 15 pt to the viewer's right.
    let left_side = model.transform_point3(Vec3::new(0.1, 0.0, 0.0));
    assert!((left_side.x - origin.x - 15.0).abs() < 1e-3);
    let left = CreatureScene {
        facing: -1.0,
        ..right
    };
    let mirrored = model_matrix(&left, &footprint).transform_point3(Vec3::new(0.1, 0.0, 0.0));
    assert!((mirrored.x - origin.x + 15.0).abs() < 1e-3);
    assert!(
        model_matrix(&left, &footprint).determinant() < 0.0,
        "the winding flips"
    );
}

#[test]
fn a_poor_asset_falls_back_to_rest_without_panicking() {
    let mut asset = CreatureAsset::from_glb(FIXTURE).unwrap();
    asset.clips.clear();
    asset.sockets.clear();
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        activity: SceneActivity::Walking,
        velocity: Vec2::new(28.0, 0.0),
        reaction: react(Reaction::Done),
        pointer: Some(Vec2::new(40.0, 60.0)),
        ..CreatureScene::default()
    };
    for activity in [
        SceneActivity::Walking,
        SceneActivity::Held,
        SceneActivity::Falling,
        SceneActivity::Sleeping,
        SceneActivity::Idle,
    ] {
        scene.activity = activity;
        let frame = run(&mut animator, &mut scene, 1.0, TICK);
        assert!(finite(&frame));
        assert_eq!(frame.skin.len(), asset.skeleton.skin_joints);
    }
}

#[test]
fn the_fixtures_clips_play_through_the_engine() {
    let asset = CreatureAsset::from_glb(FIXTURE).unwrap();
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        mood: Mood {
            thinking: true,
            ..Mood::default()
        },
        ..CreatureScene::default()
    };
    let frame = run(&mut animator, &mut scene, 1.5, TICK);
    assert_eq!(animator.clips().0, Some(ClipId::ThinkLoop));
    assert!(finite(&frame));
}

// The built creature.

fn idle() -> CreatureScene {
    CreatureScene::default()
}

fn walking(speed: f32) -> CreatureScene {
    CreatureScene {
        activity: SceneActivity::Walking,
        velocity: Vec2::new(speed, 0.0),
        ..CreatureScene::default()
    }
}

#[test]
fn each_activity_gets_its_clip() {
    let Some(asset) = jelly() else { return };
    let cases: Vec<(&str, CreatureScene, ClipId)> = vec![
        ("idle", idle(), ClipId::IdleBreathe),
        ("walk", walking(28.0), ClipId::WalkWaddle),
        ("roll", walking(220.0), ClipId::RollLoop),
        (
            "rolling",
            CreatureScene {
                activity: SceneActivity::Rolling,
                velocity: Vec2::new(200.0, 0.0),
                ..idle()
            },
            ClipId::RollLoop,
        ),
        (
            "held",
            CreatureScene {
                activity: SceneActivity::Held,
                position: Vec2::new(0.0, 200.0),
                held: Some(Held::default()),
                ..idle()
            },
            ClipId::GrabbedDangle,
        ),
        (
            "falling",
            CreatureScene {
                activity: SceneActivity::Falling,
                position: Vec2::new(0.0, 300.0),
                velocity: Vec2::new(0.0, -200.0),
                ..idle()
            },
            ClipId::FallTumble,
        ),
        (
            "wall",
            CreatureScene {
                activity: SceneActivity::Clinging,
                position: Vec2::new(0.0, 200.0),
                cling: Some(Cling {
                    side: ClingSide::Right,
                    slide_speed: 0.0,
                    time: 0.0,
                }),
                ..idle()
            },
            ClipId::ClingWallLoop,
        ),
        (
            "top",
            CreatureScene {
                activity: SceneActivity::Clinging,
                position: Vec2::new(0.0, 600.0),
                cling: Some(Cling {
                    side: ClingSide::Top,
                    slide_speed: 0.0,
                    time: 0.0,
                }),
                ..idle()
            },
            ClipId::HangTopLoop,
        ),
        (
            "sleep",
            CreatureScene {
                activity: SceneActivity::Sleeping,
                ..idle()
            },
            ClipId::SleepLoop,
        ),
        (
            "eat",
            CreatureScene {
                activity: SceneActivity::Eating,
                ..idle()
            },
            ClipId::EatBerry,
        ),
        (
            "hack",
            CreatureScene {
                activity: SceneActivity::Hiccuping,
                ..idle()
            },
            ClipId::SudsHiccup,
        ),
        (
            "pet",
            CreatureScene {
                petting: 1.0,
                pointer: Some(Vec2::new(10.0, 80.0)),
                ..idle()
            },
            ClipId::PetLoop,
        ),
        (
            "think",
            CreatureScene {
                mood: Mood {
                    thinking: true,
                    ..Mood::default()
                },
                ..idle()
            },
            ClipId::ThinkLoop,
        ),
        (
            "dance",
            CreatureScene {
                mood: Mood {
                    music_bpm: Some(128.0),
                    ..Mood::default()
                },
                ..idle()
            },
            ClipId::DanceLoop,
        ),
        (
            // A stroke while the music plays: the pet, then back to dancing.
            "pet while dancing",
            CreatureScene {
                petting: 1.0,
                pointer: Some(Vec2::new(10.0, 80.0)),
                mood: Mood {
                    music_bpm: Some(128.0),
                    ..Mood::default()
                },
                ..idle()
            },
            ClipId::PetLoop,
        ),
        (
            "call",
            CreatureScene {
                mood: Mood {
                    in_call: true,
                    ..Mood::default()
                },
                ..idle()
            },
            ClipId::QuietCallLoop,
        ),
        (
            "focus",
            CreatureScene {
                mood: Mood {
                    focus: true,
                    ..Mood::default()
                },
                ..idle()
            },
            ClipId::FocusLoop,
        ),
    ];
    for (name, mut scene, clip) in cases {
        let mut animator = Animator::new(&asset);
        // Sleep is entered through sleep_enter (2 s), the rest settle fast.
        let seconds = if clip == ClipId::SleepLoop { 2.6 } else { 0.4 };
        let frame = run(&mut animator, &mut scene, seconds, TICK);
        assert_eq!(
            animator.clips().0,
            Some(clip),
            "{name}: {:?}",
            animator.base()
        );
        assert!(finite(&frame), "{name}");
    }
}

#[test]
fn sequences_play_their_one_shots_and_respect_clip_ends() {
    let Some(asset) = jelly() else { return };
    // Picked up: the kick, then the dangle.
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        activity: SceneActivity::Held,
        position: Vec2::new(0.0, 200.0),
        held: Some(Held {
            kicking: true,
            ..Held::default()
        }),
        ..idle()
    };
    run(&mut animator, &mut scene, 0.2, TICK);
    assert_eq!(animator.clips().0, Some(ClipId::GrabbedKick));
    scene.held = Some(Held::default());
    run(&mut animator, &mut scene, 1.0, TICK);
    assert_eq!(animator.clips().0, Some(ClipId::GrabbedDangle));
    // Dropped: it falls, lands, and a hard landing makes it dizzy.
    scene.activity = SceneActivity::Falling;
    scene.held = None;
    scene.velocity = Vec2::new(0.0, -1600.0);
    run(&mut animator, &mut scene, 0.2, TICK);
    assert_eq!(animator.clips().0, Some(ClipId::FallTumble));
    scene.activity = SceneActivity::Idle;
    scene.position = Vec2::ZERO;
    scene.velocity = Vec2::ZERO;
    let frame = run(&mut animator, &mut scene, TICK, TICK);
    assert_eq!(animator.clips().0, Some(ClipId::LandBounce));
    assert!(!frame.ripples.is_empty(), "the impact ripples");
    run(&mut animator, &mut scene, 0.4, TICK);
    assert_eq!(
        animator.clips().0,
        Some(ClipId::LandBounce),
        "the landing plays out"
    );
    run(&mut animator, &mut scene, 0.5, TICK);
    assert_eq!(animator.clips().0, Some(ClipId::Dizzy));
    run(&mut animator, &mut scene, 1.6, TICK);
    assert_eq!(animator.clips().0, Some(ClipId::IdleBreathe));

    // Off the top edge: the snap drop; off a wall: the hop down.
    for (side, clip) in [
        (ClingSide::Top, ClipId::HangSnapDrop),
        (ClingSide::Left, ClipId::WallHopDown),
    ] {
        let mut animator = Animator::new(&asset);
        let mut scene = CreatureScene {
            activity: SceneActivity::Clinging,
            position: Vec2::new(0.0, 300.0),
            facing: if side == ClingSide::Left { -1.0 } else { 1.0 },
            cling: Some(Cling {
                side,
                slide_speed: 0.0,
                time: 0.0,
            }),
            ..idle()
        };
        run(&mut animator, &mut scene, 0.5, TICK);
        scene.activity = SceneActivity::Falling;
        scene.cling = None;
        run(&mut animator, &mut scene, TICK, TICK);
        assert_eq!(animator.clips().0, Some(clip), "{side:?}");
    }

    // A pounce at the pointer is the hoop chase.
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        activity: SceneActivity::Hunting,
        pointer: Some(Vec2::new(0.0, 150.0)),
        ..idle()
    };
    run(&mut animator, &mut scene, 0.5, TICK);
    scene.activity = SceneActivity::Falling;
    scene.velocity = Vec2::new(0.0, 500.0);
    scene.position = Vec2::new(0.0, 10.0);
    run(&mut animator, &mut scene, TICK, TICK);
    assert_eq!(animator.clips().0, Some(ClipId::ChaseHoopJump));

    // A plain pounce lands like a jump; a hoop chase plays its whole tail.
    for (before, tail) in [
        (SceneActivity::Hunting, false),
        (SceneActivity::ChasingHoop, true),
    ] {
        let mut animator = Animator::new(&asset);
        let mut scene = CreatureScene {
            activity: before,
            pointer: Some(Vec2::new(300.0, 400.0)),
            ..idle()
        };
        run(&mut animator, &mut scene, 0.5, TICK);
        scene.activity = SceneActivity::Falling;
        let mut vy = 400.0;
        let mut y = 0.0;
        while y >= 0.0 {
            y += vy * TICK;
            vy -= (crate::creature::physics::GRAVITY * crate::creature::footprint::POINTS_PER_METER)
                as f32
                * TICK;
            scene.position = Vec2::new(0.0, y.max(0.0));
            scene.velocity = Vec2::new(0.0, vy);
            run(&mut animator, &mut scene, TICK, TICK);
            assert_eq!(animator.base(), Base::Hoop);
        }
        scene.activity = SceneActivity::Idle;
        scene.velocity = Vec2::ZERO;
        run(&mut animator, &mut scene, TICK, TICK);
        let base = animator.base();
        assert_eq!(base == Base::Hoop, tail, "{before:?}: {base:?}");
        let mut puzzled = false;
        for _ in 0..60 {
            run(&mut animator, &mut scene, TICK, TICK);
            puzzled |= animator.puzzled.is_some();
        }
        assert_eq!(
            puzzled, tail,
            "{before:?}: missed, puzzled only in a hoop chase"
        );
    }

    // Sleep: entered, looped, left backwards.
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        activity: SceneActivity::Sleeping,
        ..idle()
    };
    run(&mut animator, &mut scene, 0.5, TICK);
    assert_eq!(animator.base(), Base::SleepEnter);
    let frame = run(&mut animator, &mut scene, 6.0, TICK);
    assert_eq!(animator.base(), Base::Sleep);
    let eyes = frame.face.lid_left.shape;
    assert!(
        matches!(eyes, EyeShape::Closed | EyeShape::Happy),
        "{eyes:?}"
    );
    scene.activity = SceneActivity::Idle;
    scene.reaction = react(Reaction::Wake);
    run(&mut animator, &mut scene, TICK, TICK);
    assert_eq!(animator.base(), Base::WakeUp);
    run(&mut animator, &mut scene, 1.6, TICK);
    assert_eq!(animator.clips().0, Some(ClipId::IdleBreathe));

    // A walk stops on a foot-down phase, within a quarter second.
    let mut animator = Animator::new(&asset);
    let mut scene = walking(28.0);
    run(&mut animator, &mut scene, 1.1, TICK);
    scene.velocity = Vec2::ZERO;
    scene.activity = SceneActivity::Idle;
    run(&mut animator, &mut scene, 0.3, TICK);
    assert_eq!(animator.clips().0, Some(ClipId::IdleBreathe));
}

#[test]
fn rolls_are_short() {
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let mut scene = walking(220.0);
    run(&mut animator, &mut scene, 1.0, TICK);
    assert_eq!(animator.base(), Base::Roll);
    let frame = run(&mut animator, &mut scene, 0.1, TICK);
    let spun = frame.model.transform_vector3(Vec3::Y);
    assert!(spun.x.abs() > 1e-3 || spun.y < 0.0, "it rolls: {spun}");
    run(&mut animator, &mut scene, 1.5, TICK);
    assert_eq!(animator.base(), Base::Walk, "at most two seconds of roll");
    scene.velocity = Vec2::ZERO;
    scene.activity = SceneActivity::Idle;
    let frame = run(&mut animator, &mut scene, 2.5, TICK);
    let up = frame.model.transform_vector3(Vec3::Y).normalize();
    assert!((up - Vec3::Y).length() < 1e-3, "upright again: {up}");
}

#[test]
fn long_rolls_recharge_after_a_stop_or_a_slow_stretch() {
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let rolled = |animator: &mut Animator, scene: &mut CreatureScene, seconds: f32| {
        let mut rolled = 0.0;
        let mut t = 0.0;
        while t < seconds {
            run(animator, scene, TICK, TICK);
            if animator.base() == Base::Roll {
                rolled += TICK;
            }
            t += TICK;
        }
        rolled
    };
    // Three long fast walks with rests between: each one rolls.
    for walk in 0..3 {
        let mut scene = walking(240.0);
        let time = rolled(&mut animator, &mut scene, 2.5);
        assert!((1.8..=2.3).contains(&time), "walk {walk} rolled {time} s");
        scene.velocity = Vec2::ZERO;
        scene.activity = SceneActivity::Idle;
        run(&mut animator, &mut scene, 6.0, TICK);
    }
    // A long chase rolls, waddles, slows down for a moment, rolls again.
    let mut scene = walking(240.0);
    rolled(&mut animator, &mut scene, 3.0);
    assert_eq!(animator.base(), Base::Walk);
    scene.velocity = Vec2::new(40.0, 0.0);
    run(&mut animator, &mut scene, 0.5, TICK);
    scene.velocity = Vec2::new(240.0, 0.0);
    let time = rolled(&mut animator, &mut scene, 1.0);
    assert!(time > 0.8, "rolled again {time} s");
}

#[test]
fn the_waddle_keeps_up_with_the_ground() {
    let Some(asset) = jelly() else { return };
    // (size, points per second): a stroll at size 3, a walk, a long chase.
    for (size, speed) in [(3.0, 28.0), (1.0, 28.0), (1.0, 170.0)] {
        let mut animator = Animator::new(&asset);
        let mut scene = walking(speed);
        scene.size = size;
        run(&mut animator, &mut scene, 3.0, TICK);
        assert_eq!(animator.base(), Base::Walk, "{size} {speed}");
        let track = animator.mixer.base.current().unwrap();
        let stride = track.speed * animator.meta.walk_speed;
        let ground = speed / (150.0 * size);
        assert!(
            (stride - ground).abs() < ground * 0.05,
            "size {size} at {speed} pt/s: stride {stride} m/s, ground {ground} m/s"
        );
    }
}

#[test]
fn each_reaction_gets_its_clip_or_its_procedural_move() {
    let Some(asset) = jelly() else { return };
    let clips = [
        (Reaction::Done, Some(ClipId::ProudBubble)),
        (Reaction::Failed, Some(ClipId::SadDroop)),
        (Reaction::Nudge, Some(ClipId::NudgeKnock)),
        (Reaction::MeetingSoon, Some(ClipId::NudgeKnock)),
        (Reaction::Surprised, Some(ClipId::SurprisedPop)),
        (Reaction::Sleepy, Some(ClipId::SleepyYawn)),
        (Reaction::Curious, Some(ClipId::IdleLookaround)),
        (Reaction::Thinking, Some(ClipId::ThinkLoop)),
        (Reaction::Delighted, None),
        (Reaction::Wake, None),
        (Reaction::Calm, None),
        (Reaction::Dance { bpm: 120 }, None),
    ];
    for (reaction, clip) in clips {
        let mut animator = Animator::new(&asset);
        let mut scene = idle();
        run(&mut animator, &mut scene, 0.5, TICK);
        scene.reaction = react(reaction);
        let frame = run(&mut animator, &mut scene, 0.3, TICK);
        assert_eq!(animator.clips().1, clip, "{reaction:?}");
        assert!(finite(&frame));
    }
    // While it walks, a reaction plays over the upper body only.
    let mut animator = Animator::new(&asset);
    let mut scene = walking(28.0);
    run(&mut animator, &mut scene, 0.5, TICK);
    scene.reaction = react(Reaction::Done);
    run(&mut animator, &mut scene, 0.3, TICK);
    assert_eq!(
        animator.clips(),
        (Some(ClipId::WalkWaddle), Some(ClipId::ProudBubble))
    );
    // Asleep, it does not react (but Wake).
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        activity: SceneActivity::Sleeping,
        ..idle()
    };
    run(&mut animator, &mut scene, 3.0, TICK);
    scene.reaction = react(Reaction::Surprised);
    run(&mut animator, &mut scene, 0.3, TICK);
    assert_eq!(animator.clips().1, None);
}

#[test]
fn reactions_leave_their_marks() {
    let Some(asset) = jelly() else { return };
    // Done: the proud bubble with its "!" floats up.
    let mut animator = Animator::new(&asset);
    let mut scene = idle();
    scene.reaction = react(Reaction::Done);
    let mut proud = false;
    for _ in 0..60 {
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        proud |= frame
            .particles
            .iter()
            .any(|p| p.kind == ParticleKind::ProudBubble && p.glyph == Some('!'));
    }
    assert!(proud);
    // Failed: the droop holds, eyes wet, until the reaction ends.
    let mut animator = Animator::new(&asset);
    let mut scene = idle();
    scene.reaction = react(Reaction::Failed);
    let frame = run(&mut animator, &mut scene, 3.0, TICK);
    assert!(frame.face.wet);
    assert_eq!(animator.clips().1, Some(ClipId::SadDroop));
    scene.reaction = None;
    run(&mut animator, &mut scene, TICK, TICK);
    assert!(animator.sniff.is_some(), "it recovers with a sniff");
    let frame = run(&mut animator, &mut scene, 1.5, TICK);
    assert!(!frame.face.wet);
    assert_eq!(animator.clips().1, None);
    // Delighted: happy eyes and sparkles, with no clip of its own.
    let mut animator = Animator::new(&asset);
    let mut scene = idle();
    scene.reaction = react(Reaction::Delighted);
    let mut sparkles = 0;
    let mut happy = false;
    for _ in 0..30 {
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        sparkles += frame
            .particles
            .iter()
            .filter(|p| p.kind == ParticleKind::Sparkle)
            .count();
        happy |= frame.face.lid_left.shape == EyeShape::Happy;
    }
    assert!((1..=5).contains(&sparkles) && happy, "{sparkles} {happy}");
}

#[test]
fn sleep_blows_z_bubbles_and_talking_blows_the_chat_bubble() {
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        activity: SceneActivity::Sleeping,
        ..idle()
    };
    let mut z = 0;
    for _ in 0..(10.0 / TICK) as usize {
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        z += frame
            .particles
            .iter()
            .filter(|p| p.kind == ParticleKind::ZBubble)
            .count();
    }
    assert!((2..=4).contains(&z), "{z}");

    let mut animator = Animator::new(&asset);
    let mut scene = idle();
    run(&mut animator, &mut scene, 0.5, TICK);
    scene.mood.talking = Some(Talk {
        chars_this_tick: 120,
        since: 0.0,
    });
    let frame = run(&mut animator, &mut scene, TICK, TICK);
    assert!(
        frame
            .particles
            .iter()
            .any(|p| p.kind == ParticleKind::ChatBubble)
    );
    scene.mood.talking = Some(Talk::default());
    let mut open = 0.0f32;
    for _ in 0..60 {
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        open = open.max(frame.face.mouth_open);
    }
    assert!(open > 0.4, "the mouth runs syllables: {open}");
}

#[test]
fn the_face_looks_blinks_and_never_averages_its_shapes() {
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        pointer: Some(Vec2::new(300.0, 120.0)),
        ..idle()
    };
    let mut gaze = 0.0f32;
    let mut blink = 0.0f32;
    for i in 0..(8.0 / TICK) as usize {
        // The pointer moves: it holds the eyes.
        scene.pointer = Some(Vec2::new(300.0 + (i % 20) as f32, 120.0));
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        gaze = gaze.max(frame.face.gaze[0]);
        blink = blink.max(frame.face.lid_left.upper);
    }
    assert!(gaze > 0.3, "{gaze}");
    assert!(blink > 0.6, "{blink}");
    // Facing left, the same pointer is on its other side.
    let mut animator = Animator::new(&asset);
    scene.facing = -1.0;
    let mut frame = run(&mut animator, &mut scene, TICK, TICK);
    for i in 0..30 {
        scene.pointer = Some(Vec2::new(300.0 + (i % 20) as f32, 120.0));
        frame = run(&mut animator, &mut scene, TICK, TICK);
    }
    assert!(frame.face.gaze[0] < -0.3, "{:?}", frame.face.gaze);

    // Through many crossfades, no eye shape shows that no clip asked for.
    let mut animator = Animator::new(&asset);
    let mut scene = idle();
    let reactions = [
        Reaction::Surprised,
        Reaction::Done,
        Reaction::Failed,
        Reaction::Sleepy,
        Reaction::Nudge,
    ];
    for (i, r) in reactions.iter().cycle().take(20).enumerate() {
        scene.reaction = react(*r);
        scene.petting = if i % 3 == 0 { 1.0 } else { 0.0 };
        for _ in 0..12 {
            let frame = run(&mut animator, &mut scene, TICK, TICK);
            let dizzy = animator.mixer.base.weight_of(ClipId::Dizzy)
                + animator.mixer.overlay.weight_of(ClipId::Dizzy);
            if dizzy < 0.01 {
                assert_ne!(frame.face.lid_left.shape, EyeShape::Dizzy, "{r:?}");
            }
        }
    }
}

#[test]
fn squash_keeps_the_window_open_and_the_feet_down() {
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        activity: SceneActivity::Falling,
        position: Vec2::new(0.0, 400.0),
        velocity: Vec2::new(0.0, -2500.0),
        ..idle()
    };
    run(&mut animator, &mut scene, 0.3, TICK);
    scene.activity = SceneActivity::Idle;
    scene.position = Vec2::ZERO;
    scene.velocity = Vec2::ZERO;
    let cog = asset.skeleton.find("cog").unwrap();
    let hole = asset.skeleton.find("hole").unwrap();
    let foot = asset.skeleton.find("foot_L").unwrap();
    let rest = Pose::rest(&asset.skeleton).world(&asset.skeleton);
    let mut lowest = f32::MAX;
    for _ in 0..30 {
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        let world = frame.pose.world(&asset.skeleton);
        let (s, _, _) = world[cog].to_scale_rotation_translation();
        lowest = lowest.min(s.y);
        // The hole's aperture: its world scale across the creature's X and Y
        // (its local X and Z).
        let (h, _, _) = world[hole].to_scale_rotation_translation();
        assert!(h.x >= 0.59 && h.z >= 0.59, "the window stays open: {h}");
        let foot_y = world[foot].w_axis.y;
        assert!(
            foot_y > rest[foot].w_axis.y - 0.01,
            "the foot stays out of the ground: {foot_y}"
        );
    }
    assert!(lowest < 0.93, "the landing squashes: {lowest}");
}

/// The same motion at 120, 30 and 12 frames per second, for the same
/// smooth scene: a second of walk between two rests, the pointer drifting.
#[test]
fn the_motion_does_not_depend_on_the_frame_rate() {
    let Some(asset) = jelly() else { return };
    let crown = asset.skeleton.find("crown").unwrap();
    let tip = asset.skeleton.find("antenna_loop").unwrap();
    let script = |dt: f32| {
        let mut animator = Animator::new(&asset);
        let mut scene = idle();
        let mut out = Vec::new();
        let frames = (3.0 / dt).round() as usize;
        let every = (1.0 / 6.0 / dt).round() as usize;
        for frame in 1..=frames {
            let t = frame as f32 * dt;
            scene.tick = frame as u64;
            let walking = (0.5..1.5).contains(&t);
            scene.activity = if walking {
                SceneActivity::Walking
            } else {
                SceneActivity::Idle
            };
            scene.velocity = Vec2::new(if walking { 60.0 } else { 0.0 }, 0.0);
            scene.position.x = 60.0 * (t - 0.5).clamp(0.0, 1.0);
            scene.pointer = Some(Vec2::new(200.0 - 60.0 * t, 90.0));
            let frame_out = animator.update(dt, &scene);
            if frame % every == 0 {
                let world = frame_out.pose.world(&asset.skeleton);
                out.push((
                    t,
                    world[crown].w_axis.truncate(),
                    world[tip].w_axis.truncate(),
                ));
            }
        }
        out
    };
    let fine = script(1.0 / 120.0);
    for dt in [1.0 / 30.0, 1.0 / 12.0] {
        let coarse = script(dt);
        let mut worst = (0.0f32, 0.0);
        for ((t, a, b), (_, c, d)) in fine.iter().zip(&coarse) {
            let gap = (*a - *c).length().max((*b - *d).length());
            if gap > worst.0 {
                worst = (gap, *t);
            }
        }
        // At 30 fps under 6 mm (under a point at size 1) on a creature a
        // meter tall; at 12 fps a 4 Hz waddle cannot stop on the same
        // frame, under 3 cm.
        let bound = if dt > 0.05 { 0.03 } else { 0.006 };
        assert!(worst.0 < bound, "dt {dt}: {} m at {} s", worst.0, worst.1);
    }
}

#[test]
fn long_random_runs_stay_finite_at_any_frame_rate() {
    let Some(asset) = jelly() else { return };
    let mut rng = Rng::new(42);
    let activities = [
        SceneActivity::Walking,
        SceneActivity::Idle,
        SceneActivity::Sleeping,
        SceneActivity::Held,
        SceneActivity::Falling,
        SceneActivity::Clinging,
        SceneActivity::Eating,
        SceneActivity::Chasing,
        SceneActivity::Hunting,
        SceneActivity::Hiccuping,
        SceneActivity::Rolling,
        SceneActivity::ChasingHoop,
    ];
    let reactions = [
        Reaction::Thinking,
        Reaction::Done,
        Reaction::Failed,
        Reaction::Nudge,
        Reaction::Surprised,
        Reaction::Sleepy,
        Reaction::Wake,
        Reaction::Delighted,
        Reaction::Curious,
        Reaction::Calm,
    ];
    let pick = |rng: &mut Rng, n: usize| ((rng.next() * n as f32) as usize).min(n - 1);
    for dt in [1.0 / 120.0, 1.0 / 30.0, 1.0 / 12.0, 0.0] {
        let mut animator = Animator::new(&asset);
        let mut scene = idle();
        let mut alive_sparkles: Vec<f32> = Vec::new();
        let mut clock = 0.0;
        for step in 0..4000 {
            let dt = if dt == 0.0 { rng.range(0.0, 0.2) } else { dt };
            clock += dt;
            if step % 37 == 0 {
                scene.activity = activities[pick(&mut rng, activities.len())];
                scene.activity_time = 0.0;
                let high = if rng.chance(0.5) {
                    0.0
                } else {
                    rng.range(0.0, 800.0)
                };
                scene.position = Vec2::new(rng.range(0.0, 1500.0), high);
                scene.velocity = Vec2::new(rng.range(-2500.0, 2500.0), rng.range(-2500.0, 2500.0));
                scene.facing = rng.range(-1.0, 1.0);
                scene.held = (scene.activity == SceneActivity::Held).then(|| Held {
                    swing: rng.range(-0.6, 0.6),
                    swing_velocity: rng.range(-3.0, 3.0),
                    kicking: rng.chance(0.5),
                    time: 0.0,
                });
                scene.cling = (scene.activity == SceneActivity::Clinging).then(|| Cling {
                    side: [ClingSide::Left, ClingSide::Right, ClingSide::Top][step % 3],
                    slide_speed: rng.range(0.0, 300.0),
                    time: 0.0,
                });
                scene.petting = if rng.chance(0.3) { rng.next() } else { 0.0 };
                let bpm = rng.range(60.0, 180.0);
                let chars = (rng.next() * 400.0) as u32;
                scene.mood = Mood {
                    thinking: rng.chance(0.3),
                    focus: rng.chance(0.1),
                    in_call: rng.chance(0.1),
                    music_bpm: rng.chance(0.15).then_some(bpm),
                    talking: rng.chance(0.3).then_some(Talk {
                        chars_this_tick: chars,
                        since: 0.0,
                    }),
                    ..Mood::default()
                };
                scene.size = rng.range(0.5, 3.0);
            }
            if step % 53 == 0 {
                let reaction = reactions[pick(&mut rng, reactions.len())];
                scene.reaction = rng
                    .chance(0.7)
                    .then_some(ActiveReaction { reaction, age: 0.0 });
            }
            let pointer = Vec2::new(rng.range(-400.0, 400.0), rng.range(-100.0, 400.0));
            scene.pointer = rng.chance(0.8).then_some(pointer);
            scene.position += scene.velocity * dt * 0.1;
            scene.tick += 1;
            if let Some(r) = &mut scene.reaction {
                r.age += dt;
            }
            let frame = animator.update(dt, &scene);
            assert!(finite(&frame), "dt {dt} step {step} {:?}", animator.base());
            assert!(frame.ripples.len() <= crate::creature::frame::MAX_RIPPLES);
            assert!(frame.ripples.iter().all(|r| r.amplitude <= 0.006));
            assert!((0.0..=1.0).contains(&frame.film.coverage));
            for p in &frame.particles {
                if p.kind == ParticleKind::Sparkle {
                    alive_sparkles.push(clock + p.life);
                }
            }
            alive_sparkles.retain(|&end| end > clock);
            assert!(alive_sparkles.len() <= 5);
        }
    }
}

/// Wall-clock timing, so it can fail on a loaded machine: run it on its
/// own, `cargo test --release an_update_is_fast -- --ignored --nocapture`.
#[test]
#[ignore = "timing depends on the machine's load"]
fn an_update_is_fast() {
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        pointer: Some(Vec2::new(50.0, 80.0)),
        reaction: react(Reaction::Done),
        ..walking(28.0)
    };
    run(&mut animator, &mut scene, 1.0, TICK);
    let n = 300;
    let start = std::time::Instant::now();
    for _ in 0..n {
        scene.tick += 1;
        std::hint::black_box(animator.update(TICK, &scene));
    }
    let each = start.elapsed().as_secs_f64() / n as f64;
    println!("motion update: {:.1} us", each * 1e6);
    // Release builds measure well under 0.5 ms; debug builds are far slower.
    let budget = if cfg!(debug_assertions) { 0.02 } else { 0.0005 };
    assert!(each < budget, "{:.3} ms an update", each * 1e3);
}

#[test]
fn the_dance_follows_the_tempo() {
    use super::director::dance_speed;
    assert_eq!(dance_speed(Some(120.0)), 1.0);
    assert_eq!(dance_speed(Some(90.0)), 0.75);
    assert_eq!(dance_speed(Some(60.0)), 1.0, "half time dances at 120");
    assert_eq!(
        dance_speed(Some(200.0)),
        200.0 / 240.0,
        "double time halves"
    );
    assert_eq!(dance_speed(None), 1.0);
    assert_eq!(dance_speed(Some(f32::NAN)), 1.0);
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        mood: Mood {
            music_bpm: Some(96.0),
            ..Mood::default()
        },
        ..idle()
    };
    run(&mut animator, &mut scene, 2.0, TICK);
    let track = animator.mixer.base.current().unwrap();
    assert_eq!(track.clip, ClipId::DanceLoop);
    assert!((track.speed - 0.8).abs() < 1e-5, "{}", track.speed);

    // A whole turn in the screen plane at the end of the second phrase,
    // face always forward.
    let mut animator = Animator::new(&asset);
    scene.mood.music_bpm = Some(120.0);
    let root = asset
        .skeleton
        .joints
        .iter()
        .position(|j| j.name == "root")
        .unwrap();
    let mut tilted = 0.0f32;
    for _ in 0..(18.0 / TICK) as usize {
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        let up = frame.model.transform_vector3(Vec3::Y).normalize();
        tilted = tilted.max(up.angle_between(Vec3::Y));
        let ahead = frame.pose.locals[root].r * Vec3::Z;
        assert!(ahead.z > 0.3, "the face stays to the viewer: {ahead}");
        assert!(frame.model.transform_vector3(Vec3::Z).z > 0.0);
    }
    assert!(tilted > 2.5, "it spun in the plane: {tilted}");
}

/// The jelly's dance is a phrase of four bars at 120 bpm (docs/creature.md,
/// "Its dance"): the spin is rare, never in the first phrase, then on the
/// last beat of the second, and the clip lands it on its frame 0.
#[test]
fn the_jelly_dances_a_four_bar_phrase() {
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    assert_eq!(
        animator.meta.clip(ClipId::DanceLoop).frames,
        240,
        "sixteen beats of 15 frames"
    );
    let mut scene = CreatureScene {
        mood: Mood {
            music_bpm: Some(120.0),
            ..Mood::default()
        },
        ..idle()
    };
    // Upside down (the spin's middle) at these times, seconds.
    let (mut flips, mut started, mut t) = (Vec::new(), None, 0.0);
    while t < 17.0 {
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        if started.is_none() && animator.clips().0 == Some(ClipId::DanceLoop) {
            started = Some(t);
        }
        let up = frame.model.transform_vector3(Vec3::Y).normalize();
        if up.y < -0.5 && flips.last().is_none_or(|&f: &f32| t - f > 1.0) {
            flips.push(t);
        }
        t += TICK;
    }
    let started = started.expect("it dances");
    assert_eq!(flips.len(), 1, "one spin, in the second phrase: {flips:?}");
    for flip in &flips {
        let into = flip - started - 8.0;
        // The turn starts on beat 15 (7.5 s) and is half way round before 7.7 s.
        assert!(
            (7.45..7.8).contains(&into),
            "the spin at {into} s into its phrase"
        );
    }
}

/// The music stops in the middle of the spin (beat 15.2 of the second
/// phrase): it finishes the turn it began as the dance fades, never unwinds
/// it.
#[test]
fn a_spin_cut_short_finishes_its_turn() {
    use std::f32::consts::{PI, TAU};
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        mood: Mood {
            music_bpm: Some(120.0),
            ..Mood::default()
        },
        ..idle()
    };
    let mut started = None;
    let (mut t, mut last, mut angle) = (0.0f32, 0.0f32, 0.0f32);
    let mut steps = Vec::new();
    while t < 22.0 {
        if let Some(s) = started
            && t >= s + 15.6
        {
            scene.mood.music_bpm = None;
        }
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        if started.is_none() && animator.clips().0 == Some(ClipId::DanceLoop) {
            started = Some(t);
        }
        let up = frame.model.transform_vector3(Vec3::Y);
        let a = (-up.x).atan2(up.y);
        let step = (a - last + PI).rem_euclid(TAU) - PI;
        last = a;
        angle += step;
        if started.is_some_and(|s| t >= s + 15.6) {
            steps.push(step);
        }
        t += TICK;
    }
    assert!(started.is_some(), "it danced");
    let turned = steps.iter().sum::<f32>();
    // Back the other way: no more than the springy overshoot settling.
    let back = steps
        .iter()
        .map(|s| (-s * turned.signum()).max(0.0))
        .sum::<f32>();
    assert!(
        turned.abs() > PI / 2.0,
        "it went on round: {} deg",
        turned.to_degrees()
    );
    assert!(
        back < 20f32.to_radians(),
        "never back the way it came: {} deg",
        back.to_degrees()
    );
    let whole = angle / TAU;
    assert!(
        (whole - whole.round()).abs() < 0.01,
        "upright again: {} turns",
        whole
    );
}

/// Each skinned part's lowest and highest drawn point, window points.
fn drawn_extents(asset: &CreatureAsset, frame: &CreatureFrame) -> Vec<(String, (Vec3, Vec3))> {
    let world = frame.pose.world(&asset.skeleton);
    let skin = skin_matrices(&world, &asset.skeleton);
    asset
        .primitives
        .iter()
        .filter(|part| part.joints.len() == part.positions.len())
        .map(|part| {
            let bounds = part
                .positions
                .iter()
                .zip(&part.joints)
                .zip(&part.weights)
                .map(|((p, j), w)| {
                    let m = (0..4).fold(Mat4::ZERO, |m, k| m + skin[j[k] as usize] * w[k]);
                    frame.model.transform_point3(m.transform_point3(*p))
                })
                .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), p| {
                    (lo.min(p), hi.max(p))
                });
            (part.mesh.clone(), bounds)
        })
        .collect()
}

#[test]
fn hung_by_the_loop_it_swings_inside_its_window() {
    let Some(asset) = jelly() else { return };
    let footprint = Footprint::jelly(1.0);
    let width = footprint.window.x as f32;
    for throw in [-2500.0, 0.0, 2500.0] {
        let mut animator = Animator::new(&asset);
        // Thrown hard across the screen, it hooks the top edge.
        let mut scene = CreatureScene {
            activity: SceneActivity::Falling,
            position: Vec2::new(400.0, 600.0),
            velocity: Vec2::new(throw, 200.0),
            ..idle()
        };
        for _ in 0..6 {
            scene.position += scene.velocity * TICK;
            run(&mut animator, &mut scene, TICK, TICK);
        }
        // The frame it hooks on, it still moves.
        scene.position += scene.velocity * TICK;
        scene.activity = SceneActivity::Clinging;
        scene.velocity = Vec2::ZERO;
        scene.cling = Some(Cling {
            side: ClingSide::Top,
            slide_speed: 0.0,
            time: 0.0,
        });
        let mut widest = (0.0f32, String::new());
        let mut late = 0.0f32;
        for i in 0..(12.0 / TICK) as usize {
            let frame = run(&mut animator, &mut scene, TICK, TICK);
            if i > 240 {
                late = late.max(animator.hang.value.abs());
            }
            assert_eq!(animator.base(), Base::HangTop);
            if i % 2 == 1 {
                continue;
            }
            for (part, (min, max)) in drawn_extents(&asset, &frame) {
                let out = (-min.x).max(max.x - width);
                if out > widest.0 {
                    widest = (out, part);
                }
            }
        }
        assert!(
            (0.03..0.15).contains(&late),
            "the paddling keeps a gentle sway, not a resonance: {late} rad"
        );
        assert!(
            widest.0 < 1.0,
            "thrown at {throw} pt/s, {} leaves the window by {} pt",
            widest.1,
            widest.0
        );
    }
}

#[test]
fn a_rolling_body_stays_on_the_ground_inside_its_window() {
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    assert!(
        animator.outline.floor().abs() < 0.01,
        "upright, on its soles"
    );
    assert_eq!(animator.outline.support(0.0, 0.33), 0.0);
    for i in 0..64 {
        let angle = i as f32 / 64.0 * std::f32::consts::TAU;
        let lift = animator.outline.support(angle, 0.33);
        assert!((0.0..0.2).contains(&lift), "{angle}: {lift}");
    }
    let mut scene = walking(240.0);
    let footprint = Footprint::jelly(1.0);
    let mut worst = (f32::INFINITY, String::new());
    // Two whole seconds of roll, about one and a half turns: the body, the
    // feet, the antenna and its loop all stay above the window's floor.
    for _ in 0..62 {
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        for (part, (min, _)) in drawn_extents(&asset, &frame) {
            if min.y < worst.0 {
                worst = (min.y, part);
            }
        }
    }
    let ground = footprint.origin.y as f32;
    assert!(
        worst.0 > ground - 1.5,
        "the whole creature stays in its window: {} at {} pt",
        worst.1,
        worst.0
    );
    assert!(
        worst.0 < ground + 3.0,
        "and it rolls on the floor, not above it: {} at {} pt",
        worst.1,
        worst.0
    );
}

#[test]
fn a_hard_throw_tumbles_a_whole_turn_and_lands_upright() {
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let mut scene = idle();
    run(&mut animator, &mut scene, 0.3, TICK);
    let mut turned = 0.0f32;
    let mut last = 0.0f32;
    for i in 1..=18 {
        let t = i as f32 * TICK;
        scene.activity = SceneActivity::Falling;
        scene.position = Vec2::new(500.0 * t, (700.0 + 300.0 * t - 1300.0 * t * t).max(0.0));
        scene.velocity = Vec2::new(500.0, 300.0 - 2600.0 * t);
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        let up = frame.model.transform_vector3(Vec3::Y);
        let angle = up.y.atan2(up.x) - std::f32::consts::FRAC_PI_2;
        let step = (angle - last + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        turned += step;
        last = angle;
    }
    assert!(turned.abs() > 4.0, "it tumbles: {turned} rad");
    scene.activity = SceneActivity::Idle;
    scene.position.y = 0.0;
    scene.velocity = Vec2::ZERO;
    let frame = run(&mut animator, &mut scene, 2.0, TICK);
    let up = frame.model.transform_vector3(Vec3::Y).normalize();
    assert!((up - Vec3::Y).length() < 1e-3, "upright: {up}");
}

#[test]
fn a_turn_passes_through_the_front_without_a_jump() {
    let Some(asset) = jelly() else { return };
    let eye = asset.skeleton.find("eye_L").unwrap();
    let mut animator = Animator::new(&asset);
    let mut scene = walking(28.0);
    run(&mut animator, &mut scene, 1.0, TICK);
    let mut last: Option<Vec3> = None;
    let mut worst = 0.0f32;
    let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
    for i in 0..30 {
        scene.facing = (1.0 - i as f32 * TICK / 0.125).max(-1.0);
        scene.velocity.x = 28.0 * scene.facing.signum();
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        let world = frame.pose.world(&asset.skeleton);
        // The eyes' middle: the left eye and its mirror twin.
        let p = frame.model.transform_point3(world[eye].w_axis.truncate());
        let twin = asset.skeleton.find("eye_R").unwrap();
        let q = frame.model.transform_point3(world[twin].w_axis.truncate());
        let middle = (p + q) / 2.0;
        // Across: the mirror's flip would pop it sideways. Up and down is
        // the turn's crouch and hop.
        if let Some(was) = last {
            worst = worst.max((middle.x - was.x).abs());
        }
        low = low.min(middle.y);
        high = high.max(middle.y);
        last = Some(middle);
    }
    assert!(worst < 6.0, "the face moves at most {worst} pt a frame");
    assert!(high - low > 6.0, "it crouches and hops: {} pt", high - low);
}

#[test]
fn a_meeting_soon_rings_the_antenna_and_a_pet_ends_the_drowse() {
    let Some(asset) = jelly() else { return };
    let tip = asset.skeleton.find("antenna_loop").unwrap();
    let root = asset.skeleton.find("antenna_01").unwrap();
    let sway = |reaction: Reaction| {
        let mut animator = Animator::new(&asset);
        let mut scene = idle();
        run(&mut animator, &mut scene, 0.5, TICK);
        scene.reaction = react(reaction);
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for _ in 0..30 {
            let frame = run(&mut animator, &mut scene, TICK, TICK);
            let world = frame.pose.world(&asset.skeleton);
            // Side to side over its root: the knock moves the whole body.
            let x = world[tip].w_axis.x - world[root].w_axis.x;
            lo = lo.min(x);
            hi = hi.max(x);
        }
        hi - lo
    };
    let (knock, ring) = (sway(Reaction::Nudge), sway(Reaction::MeetingSoon));
    assert!(
        ring > knock * 1.5 && ring > 0.02,
        "knock {knock} m, ring {ring} m"
    );
    // Drowsy after a yawn; a stroke shakes it off.
    let mut animator = Animator::new(&asset);
    let mut scene = idle();
    scene.reaction = react(Reaction::Sleepy);
    run(&mut animator, &mut scene, 3.0, TICK);
    scene.reaction = None;
    run(&mut animator, &mut scene, 1.0, TICK);
    assert!(animator.drowsy > 0.0);
    scene.petting = 1.0;
    run(&mut animator, &mut scene, TICK, TICK);
    assert_eq!(animator.drowsy, 0.0);
}

#[test]
fn a_new_theme_plays_the_recolor_wash() {
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let mut scene = idle();
    run(&mut animator, &mut scene, 0.5, TICK);
    animator.recolor();
    run(&mut animator, &mut scene, 0.2, TICK);
    assert_eq!(animator.clips().1, Some(ClipId::RecolorWash));
    run(&mut animator, &mut scene, 2.0, TICK);
    assert_eq!(animator.clips().1, None, "once");
}

fn dish_scene(berries: u8) -> CreatureScene {
    use crate::creature::scene::{SceneToy, ToyKind};
    CreatureScene {
        activity: SceneActivity::Eating,
        facing: -1.0,
        toy: Some(SceneToy {
            kind: ToyKind::Dish { berries },
            position: Vec2::new(72.0, 0.0),
            velocity: Vec2::ZERO,
            held: true,
            beat: None,
        }),
        ..CreatureScene::default()
    }
}

#[test]
fn a_berry_hops_from_the_dish_to_the_hand_then_into_the_mouth() {
    use crate::creature::frame::Toy;
    use crate::creature::pose::socket_position;
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let mut scene = dish_scene(3);
    let (mut near_hand, mut near_mouth, mut flashes) = (false, false, Vec::new());
    let mut dish_counts = Vec::new();
    let mut closest = f32::MAX;
    for _ in 0..(11.0 / TICK) as usize {
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        let hand = socket_position(&animator.world, animator.sockets.hand_r.as_ref().unwrap());
        let mouth = socket_position(&animator.world, animator.sockets.mouth.as_ref().unwrap());
        // The dish on the hand's side: facing left, at +x in creature space.
        let dish = frame.toys.iter().find_map(|t| match t.toy {
            Toy::Dish { berries } => Some((t.position, berries.iter().filter(|b| **b).count())),
            _ => None,
        });
        let (at, count) = dish.expect("the dish is drawn while it eats");
        assert!(
            (at.x - (-72.0 / 150.0)).abs() < 1e-4,
            "mirrored to the hand: {at}"
        );
        assert!(at.x * hand.x > 0.0, "the hand reaches over the dish");
        if dish_counts.last() != Some(&count) {
            dish_counts.push(count);
        }
        if let Some(berry) = frame.toys.iter().find(|t| matches!(t.toy, Toy::Berry(_))) {
            near_hand |= berry.position.distance(hand) < 0.05;
            let centre = berry.position + Vec3::Y * super::toys::BERRY_RADIUS * berry.scale.y;
            closest = closest.min(centre.distance(mouth));
            near_mouth |= centre.distance(mouth) < 0.06;
        }
        if let Some(flash) = frame.film.flash {
            flashes.push(flash);
        }
    }
    assert!(near_hand, "in the hand");
    assert!(near_mouth, "in the mouth: {closest}");
    assert_eq!(dish_counts, vec![3, 2, 1, 0]);
    assert!(!flashes.is_empty(), "the film flashes the berry's colour");
}

#[test]
fn the_marble_goes_through_the_hole_and_up_onto_the_loop() {
    use crate::creature::frame::Toy;
    use crate::creature::scene::{SceneToy, ToyKind, ToyLook};
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        activity: SceneActivity::Playing,
        toy: Some(SceneToy {
            kind: ToyKind::Marble {
                look: ToyLook::Marble,
            },
            position: Vec2::new(-63.0, 0.0),
            velocity: Vec2::ZERO,
            held: true,
            beat: None,
        }),
        ..CreatureScene::default()
    };
    let (mut through, mut on_loop, mut drawn) = (false, false, 0);
    for _ in 0..(2.5 / TICK) as usize {
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        let Some(marble) = frame
            .toys
            .iter()
            .find(|t| matches!(t.toy, Toy::Marble { .. }))
        else {
            continue;
        };
        drawn += 1;
        let r = 0.04 * crate::creature::frame::MARBLE_SCALE;
        let center = marble.position + Vec3::Y * r * marble.scale.y;
        through |= center.x.abs() < 0.02 && (center.y - 0.31).abs() < 0.03 && center.z.abs() < 0.05;
        on_loop |= center.y > 0.95;
    }
    assert_eq!(drawn, (2.5 / TICK) as usize);
    assert!(through && on_loop);
    assert_eq!(animator.director.base, Base::Play);
}

#[test]
fn a_toy_out_of_its_hands_is_only_looked_at() {
    use crate::creature::scene::{SceneToy, ToyKind, ToyLook};
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene {
        activity: SceneActivity::Chasing,
        toy: Some(SceneToy {
            kind: ToyKind::Marble {
                look: ToyLook::Marble,
            },
            position: Vec2::new(200.0, 0.0),
            velocity: Vec2::new(-80.0, 0.0),
            held: false,
            beat: None,
        }),
        ..CreatureScene::default()
    };
    let frame = run(&mut animator, &mut scene, 0.5, TICK);
    assert!(frame.toys.is_empty());
    assert!(animator.toys.focus.is_some_and(|f| f.x > 1.0));
}

/// Thrown and landing, the chain swings hard: the loop still faces the
/// viewer (its ring's axis within 30 degrees of the view), never a stroke.
#[test]
fn the_loop_keeps_facing_the_viewer_through_a_throw() {
    let Some(asset) = jelly() else { return };
    let ring = asset.skeleton.find("antenna_loop").unwrap();
    let mut animator = Animator::new(&asset);
    let mut scene = idle();
    let frame = run(&mut animator, &mut scene, 1.0, TICK);
    let rest = frame.pose.world(&asset.skeleton)[ring];
    // The ring's axis: the loop bone's local axis that faces the view at
    // rest.
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    let axis = axes
        .into_iter()
        .max_by(|a, b| {
            let ta = rest.transform_vector3(*a).normalize().z.abs();
            let tb = rest.transform_vector3(*b).normalize().z.abs();
            ta.total_cmp(&tb)
        })
        .unwrap();
    let mut worst = 0.0f32;
    for i in 0..60 {
        let f = i as f32 * TICK;
        let y = 150.0 + 520.0 * f - 0.5 * 2600.0 * f * f;
        scene.activity = if y > 0.0 {
            SceneActivity::Falling
        } else {
            SceneActivity::Idle
        };
        scene.position = Vec2::new(380.0 * f.min(0.62), y.max(0.0));
        scene.velocity = if y > 0.0 {
            Vec2::new(380.0, 520.0 - 2600.0 * f)
        } else {
            Vec2::ZERO
        };
        scene.tick += 1;
        scene.activity_time += TICK;
        let frame = animator.update(TICK, &scene);
        let world = frame.pose.world(&asset.skeleton)[ring];
        let n = world.transform_vector3(axis).normalize();
        worst = worst.max(n.z.abs().clamp(0.0, 1.0).acos());
    }
    assert!(
        worst < 30f32.to_radians(),
        "the ring turns {}°",
        worst.to_degrees()
    );
}

/// Each suds bubble popped under the user's hand: a quick wince, then
/// the eyes open again.
#[test]
fn a_popped_suds_bubble_makes_it_wince() {
    use crate::creature::scene::{SceneToy, ToyKind};
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let pile = |left| SceneToy {
        kind: ToyKind::Foam { left },
        position: Vec2::new(70.0, 0.0),
        velocity: Vec2::ZERO,
        held: false,
        beat: None,
    };
    let mut scene = CreatureScene {
        toy: Some(pile(9)),
        ..idle()
    };
    let calm = run(&mut animator, &mut scene, 1.0, TICK);
    scene.toy = Some(pile(8));
    let wince = run(&mut animator, &mut scene, 0.15, TICK);
    let after = run(&mut animator, &mut scene, 0.6, TICK);
    let lids = |f: &CreatureFrame| f.face.lid_left.lower;
    assert!(
        lids(&wince) > lids(&calm) + 0.2,
        "{} {}",
        lids(&wince),
        lids(&calm)
    );
    assert!(lids(&after) < lids(&calm) + 0.05);
}

#[test]
fn an_antic_plays_once_then_the_idle_comes_back() {
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let mut scene = CreatureScene::default();
    run(&mut animator, &mut scene, 1.0, TICK);
    scene.antic = Some(crate::creature::scene::Antic::Hop);
    run(&mut animator, &mut scene, 0.2, TICK);
    assert_eq!(animator.clips().0, Some(ClipId::IdleHop));
    // Still asked for past its end (the behaviour a tick late): not again.
    run(&mut animator, &mut scene, 1.6, TICK);
    assert_eq!(animator.base(), Base::Rest(Rest::Idle));
    scene.antic = None;
    run(&mut animator, &mut scene, 0.5, TICK);
    // A new one plays again.
    scene.antic = Some(crate::creature::scene::Antic::Sneeze);
    let frame = run(&mut animator, &mut scene, 1.2, TICK);
    assert_eq!(animator.clips().0, Some(ClipId::IdleSneeze));
    assert!(finite(&frame));
}

#[test]
fn every_antic_has_its_clip_and_stays_sane() {
    use crate::creature::scene::Antic;
    let Some(asset) = jelly() else { return };
    for antic in Antic::IDLE.iter().copied().chain([Antic::Tada]) {
        let mut animator = Animator::new(&asset);
        let mut scene = CreatureScene {
            antic: Some(antic),
            ..CreatureScene::default()
        };
        let frame = run(&mut animator, &mut scene, 0.5, TICK);
        assert_eq!(animator.base(), Base::Antic(antic), "{antic:?}");
        for _ in 0..(antic.seconds() / 0.1) as usize {
            let frame = run(&mut animator, &mut scene, 0.1, TICK);
            assert!(finite(&frame), "{antic:?}");
        }
        assert!(finite(&frame));
    }
}

#[test]
fn a_hide_burrows_peeks_and_pops_back_out() {
    use crate::creature::scene::{HideEdge, HidePhase, SceneHide};
    let Some(asset) = jelly() else { return };
    let hide = |edge, phase| SceneHide {
        edge,
        phase,
        time: 0.0,
        peek: 0.0,
        quiet: false,
    };
    for (edge, going, peek, back) in [
        (
            HideEdge::Bottom,
            ClipId::HideBurrow,
            ClipId::PeekLoop,
            ClipId::HideBurrow,
        ),
        (
            HideEdge::Right,
            ClipId::HideDive,
            ClipId::PeekSideLoop,
            ClipId::HideDive,
        ),
    ] {
        let mut animator = Animator::new(&asset);
        let mut scene = CreatureScene::default();
        run(&mut animator, &mut scene, 0.5, TICK);
        scene.activity = SceneActivity::Hiding;
        scene.hide = Some(hide(edge, HidePhase::Leaving));
        run(&mut animator, &mut scene, 0.3, TICK);
        assert_eq!(animator.clips().0, Some(going), "{edge:?}");
        scene.hide = Some(hide(edge, HidePhase::Peeking));
        run(&mut animator, &mut scene, 1.0, TICK);
        assert_eq!(animator.clips().0, Some(peek), "{edge:?}");
        // A reaction while it hides does not show.
        scene.reaction = react(Reaction::Surprised);
        run(&mut animator, &mut scene, 0.3, TICK);
        assert_eq!(animator.clips().1, None);
        scene.reaction = None;
        scene.hide = Some(hide(edge, HidePhase::Returning));
        let frame = run(&mut animator, &mut scene, 0.2, TICK);
        assert_eq!(animator.clips().0, Some(back), "{edge:?}");
        assert!(finite(&frame));
        // Its "coucou": eyes "^" and an open smile on the way up...
        assert_eq!(frame.face.lid_left.shape, EyeShape::Happy, "{edge:?}");
        assert_eq!(frame.face.mouth, MouthShape::OpenSmile, "{edge:?}");
        // ...then its eyes open on you, smiling, back on its feet.
        scene.hide = None;
        scene.activity = SceneActivity::Idle;
        let frame = run(&mut animator, &mut scene, 1.0, TICK);
        assert_eq!(frame.face.lid_left.shape, EyeShape::Open, "{edge:?}");
        assert_eq!(frame.face.mouth, MouthShape::Smile, "{edge:?}");
        // And nothing of it afterwards.
        let frame = run(&mut animator, &mut scene, 2.0, TICK);
        assert_ne!(frame.face.lid_left.shape, EyeShape::Happy, "{edge:?}");
    }
}

/// Melow's built asset, when it is there.
fn melow() -> Option<CreatureAsset> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/creatures/melow/melow.glb");
    path.is_file().then(|| CreatureAsset::load(&path).unwrap())
}

/// Its glasses lowered all the way by the engine (from the meta) are where
/// its clips put them (`glasses_peek` holds them down from 0.6 s to 1.1 s).
#[test]
fn a_melows_glasses_lowered_by_the_engine_are_its_clips_lowered() {
    let Some(asset) = melow() else { return };
    let animator = Animator::new(&asset);
    let (bone, lowered) = animator.rig.glasses.expect("a melow's glasses");
    let mut pose = Pose::rest(&asset.skeleton);
    animator
        .library
        .sample(ClipId::GlassesPeek, 0.85, &animator.rest, &mut pose);
    let keyed = pose.locals[bone];
    assert!(keyed.t.distance(lowered.t) < 1e-3, "{keyed:?} {lowered:?}");
    assert!(
        keyed.r.dot(lowered.r).abs() > 0.99999,
        "{keyed:?} {lowered:?}"
    );
    assert_eq!(animator.rig.brows.iter().flatten().count(), 2);
}

/// Back from hiding, a melow peeks over its glasses for its coucou: down
/// as it comes up, its "^ ^" over the frame, then back up with a ting.
#[test]
fn a_melow_peeks_over_its_glasses_coming_back() {
    use crate::creature::scene::{HideEdge, HidePhase, SceneHide};
    let Some(asset) = melow() else { return };
    let hide = |phase| SceneHide {
        edge: HideEdge::Bottom,
        phase,
        time: 0.0,
        peek: 0.0,
        quiet: false,
    };
    let mut animator = Animator::new(&asset);
    let (bone, lowered) = animator.rig.glasses.expect("a melow's glasses");
    let down = |animator: &Animator| {
        let t = animator.pose.locals[bone].t;
        let rest = animator.rest.locals[bone].t;
        (t - rest).length() / (lowered.t - rest).length()
    };
    let mut scene = CreatureScene::default();
    run(&mut animator, &mut scene, 0.5, TICK);
    scene.activity = SceneActivity::Hiding;
    scene.hide = Some(hide(HidePhase::Leaving));
    run(&mut animator, &mut scene, 1.0, TICK);
    scene.hide = Some(hide(HidePhase::Peeking));
    run(&mut animator, &mut scene, 1.0, TICK);
    scene.hide = Some(hide(HidePhase::Returning));
    let frame = run(&mut animator, &mut scene, 0.6, TICK);
    assert!(down(&animator) > 0.95, "{}", down(&animator));
    assert_eq!(frame.face.lid_left.shape, EyeShape::Happy);
    scene.hide = None;
    scene.activity = SceneActivity::Idle;
    let frame = run(&mut animator, &mut scene, 0.5, TICK);
    assert!(down(&animator) > 0.95);
    assert_eq!(frame.face.lid_left.shape, EyeShape::Open);
    // Pushed back up, a ting across the lenses as they reach the top.
    let mut tinged = false;
    for _ in 0..16 {
        let frame = run(&mut animator, &mut scene, TICK, TICK);
        tinged |= frame.face.glasses_glint > 1.0;
    }
    assert!(tinged);
    assert!(down(&animator) < 0.05, "{}", down(&animator));
}

#[test]
fn a_beat_of_its_own_play_plays_its_clip_and_holds_the_toy_at_its_socket() {
    use crate::creature::frame::Toy;
    use crate::creature::play::Plays;
    use crate::creature::scene::{SceneBeat, SceneToy, ToyKind, ToyLook};
    let Some(asset) = melow() else { return };
    let plays: &'static Plays = Box::leak(Box::new(
        Plays::parse(
            r#"{"toys":{"beach_ball":{"acts":[
                {"name":"spin","clip":"shaka","frames":60,"cues":[
                    {"frame":0,"hold":"socket_hand_L","offset_m":[0,0.07,0],"spin_rad_s":14}]},
                {"name":"nothing","clip":"no_such_clip","frames":30}
            ]}}}"#,
            None,
        )
        .unwrap(),
    ));
    let book = plays.of(ToyLook::BeachBall).unwrap();
    let (spin, nothing) = (&book.acts[0].beat, &book.acts[1].beat);
    let mut animator = Animator::new(&asset);
    let ball = |beat, serial, time: f32, hold: bool| SceneToy {
        kind: ToyKind::Marble {
            look: ToyLook::BeachBall,
        },
        position: Vec2::new(60.0, 0.0),
        velocity: Vec2::ZERO,
        held: true,
        beat: Some(SceneBeat {
            beat,
            serial,
            time,
            hold: hold.then(|| (&beat.cues[0], time)),
        }),
    };
    let mut scene = CreatureScene {
        activity: SceneActivity::Playing,
        toy: Some(ball(spin, 1, 0.0, true)),
        ..CreatureScene::default()
    };
    let mut turns = Vec::new();
    let mut frame = run(&mut animator, &mut scene, TICK, TICK);
    for i in 1..30 {
        let t = i as f32 * TICK;
        scene.toy = Some(ball(spin, 1, t, true));
        frame = run(&mut animator, &mut scene, TICK, TICK);
        let drawn = frame
            .toys
            .iter()
            .find(|p| matches!(p.toy, Toy::Marble { .. }));
        turns.push(drawn.expect("drawn with it").rotation);
    }
    assert_eq!(animator.director.base, Base::Beat(ClipId::Shaka, 1));
    // In its hand once it has glided there: on the socket, the offset up.
    let hand = asset.socket("socket_hand_L").unwrap();
    let socket =
        crate::creature::pose::socket_position(&animator.world, hand) + Vec3::new(0.0, 0.07, 0.0);
    let pose = frame
        .toys
        .iter()
        .find(|p| matches!(p.toy, Toy::Marble { .. }))
        .unwrap();
    let centre = pose.position + Vec3::Y * toys::MARBLE_RADIUS;
    assert!(centre.distance(socket) < 0.005, "{centre} {socket}");
    assert_eq!(pose.shadow.max(0.0), pose.shadow);
    // Spun on it.
    assert!(turns[10].angle_between(turns[20]) > 0.5);
    // The same beat again (the behaviour's count): its clip from the start.
    scene.toy = Some(ball(spin, 2, 0.0, true));
    run(&mut animator, &mut scene, TICK, TICK);
    assert_eq!(animator.director.base, Base::Beat(ClipId::Shaka, 2));
    let track = animator.mixer.base.current().unwrap();
    assert!(track.time < 2.0 * TICK, "{}", track.time);
    // Out of its window (its own draws it): not drawn here.
    let mut away = ball(spin, 2, 0.1, false);
    away.held = false;
    scene.toy = Some(away);
    let frame = run(&mut animator, &mut scene, TICK, TICK);
    assert!(frame.toys.is_empty());
    // A clip it has not got: it stands and breathes.
    scene.toy = Some(ball(nothing, 3, 0.0, false));
    run(&mut animator, &mut scene, TICK, TICK);
    assert_eq!(animator.director.base, Base::Beat(ClipId::IdleBreathe, 3));
    assert_eq!(animator.clips().0, Some(ClipId::IdleBreathe));
}

#[test]
fn let_go_the_toy_eases_from_the_hand_onto_its_flight() {
    use crate::creature::frame::Toy;
    use crate::creature::play::Plays;
    use crate::creature::scene::{SceneBeat, SceneToy, ToyKind, ToyLook};
    let Some(asset) = melow() else { return };
    let plays: &'static Plays = Box::leak(Box::new(
        Plays::parse(
            r#"{"toys":{"beach_ball":{"acts":[{"clip":"shaka","frames":60,"cues":[
                {"frame":0,"hold":"socket_hand_L"}]}]}}}"#,
            None,
        )
        .unwrap(),
    ));
    let beat = &plays.of(ToyLook::BeachBall).unwrap().acts[0].beat;
    let mut animator = Animator::new(&asset);
    let toy = |position: Vec2, hold: bool, time: f32| SceneToy {
        kind: ToyKind::Marble {
            look: ToyLook::BeachBall,
        },
        position,
        velocity: Vec2::ZERO,
        held: true,
        beat: Some(SceneBeat {
            beat,
            serial: 1,
            time,
            hold: hold.then(|| (&beat.cues[0], time)),
        }),
    };
    let mut scene = CreatureScene {
        activity: SceneActivity::Playing,
        toy: Some(toy(Vec2::new(60.0, 0.0), true, 0.0)),
        ..CreatureScene::default()
    };
    let centre = |frame: &CreatureFrame| {
        let pose = frame
            .toys
            .iter()
            .find(|p| matches!(p.toy, Toy::Marble { .. }))
            .unwrap();
        pose.position + Vec3::Y * toys::MARBLE_RADIUS
    };
    let mut frame = run(&mut animator, &mut scene, TICK, TICK);
    for i in 1..12 {
        scene.toy = Some(toy(Vec2::new(60.0, 0.0), true, i as f32 * TICK));
        frame = run(&mut animator, &mut scene, TICK, TICK);
    }
    let in_hand = centre(&frame);
    // Let go: the behaviour has it a little off the hand (100 pt up).
    let free = Vec2::new(10.0, 100.0);
    scene.toy = Some(toy(free, false, 0.4));
    let first = centre(&run(&mut animator, &mut scene, TICK, TICK));
    let thrown = Vec3::new(free.x / 150.0, free.y / 150.0, 0.0) + Vec3::Y * toys::MARBLE_RADIUS;
    // No jump: it leaves from the hand, and is on its flight soon after.
    assert!(
        first.distance(in_hand) < first.distance(thrown),
        "{first} {in_hand} {thrown}"
    );
    let later = centre(&run(&mut animator, &mut scene, 0.3, TICK));
    assert!(later.distance(thrown) < 0.01, "{later} {thrown}");
}

#[test]
fn from_one_hold_to_the_next_the_toy_glides_from_where_it_is() {
    use crate::creature::frame::Toy;
    use crate::creature::play::Plays;
    use crate::creature::scene::{SceneBeat, SceneToy, ToyKind, ToyLook};
    let Some(asset) = melow() else { return };
    let plays: &'static Plays = Box::leak(Box::new(
        Plays::parse(
            r#"{"toys":{"beach_ball":{"acts":[{"clip":"shaka","frames":60,"cues":[
                {"frame":0,"hold":"socket_hand_L"},
                {"frame":12,"hold":"socket_hand_R"}]}]}}}"#,
            None,
        )
        .unwrap(),
    ));
    let beat = &plays.of(ToyLook::BeachBall).unwrap().acts[0].beat;
    let mut animator = Animator::new(&asset);
    let toy = |cue: usize, time: f32, since: f32| SceneToy {
        kind: ToyKind::Marble {
            look: ToyLook::BeachBall,
        },
        position: Vec2::new(60.0, 0.0),
        velocity: Vec2::ZERO,
        held: true,
        beat: Some(SceneBeat {
            beat,
            serial: 1,
            time,
            hold: Some((&beat.cues[cue], since)),
        }),
    };
    let mut scene = CreatureScene {
        activity: SceneActivity::Playing,
        toy: Some(toy(0, 0.0, 0.0)),
        ..CreatureScene::default()
    };
    let centre = |frame: &CreatureFrame| {
        let pose = frame
            .toys
            .iter()
            .find(|p| matches!(p.toy, Toy::Marble { .. }))
            .unwrap();
        pose.position + Vec3::Y * toys::MARBLE_RADIUS
    };
    let mut frame = run(&mut animator, &mut scene, TICK, TICK);
    for i in 1..12 {
        let t = i as f32 * TICK;
        scene.toy = Some(toy(0, t, t));
        frame = run(&mut animator, &mut scene, TICK, TICK);
    }
    let in_left = centre(&frame);
    let picked_up = Vec3::new(60.0 / 150.0, 0.0, 0.0) + Vec3::Y * toys::MARBLE_RADIUS;
    // Into the other hand: it leaves from the first, not from where it was
    // picked up, and is in the second once it has glided there.
    scene.toy = Some(toy(1, 12.0 * TICK, 0.0));
    let first = centre(&run(&mut animator, &mut scene, TICK, TICK));
    assert!(
        first.distance(in_left) < 0.02 && first.distance(picked_up) > 0.05,
        "{first} {in_left} {picked_up}"
    );
    for i in 1..12 {
        scene.toy = Some(toy(1, (12 + i) as f32 * TICK, i as f32 * TICK));
        frame = run(&mut animator, &mut scene, TICK, TICK);
    }
    let right = asset.socket("socket_hand_R").unwrap();
    let socket = crate::creature::pose::socket_position(&animator.world, right);
    assert!(centre(&frame).distance(socket) < 0.005);
}

/// A melow stopping on or just past a foot-down enters that foot's stop as
/// far in as the walk is past it; before one, it waits for it and starts
/// that stop from its first frame; nearer the last one, it stops at once.
#[test]
fn a_melow_stops_from_the_foot_nearest_as_far_in_as_it_is_past_it() {
    let close = |a: f32, b: f32| (a - b).abs() < 1e-5;
    // Its left foot just down.
    let (right, past, waits) = director::stop_foot(0.04);
    assert!(!right && close(past, 0.04) && waits);
    // Its right foot down this very frame: its stop from the start.
    let (right, past, waits) = director::stop_foot(0.5);
    assert!(right && close(past, 0.0) && waits);
    // Its right foot just down: that far into its stop.
    for phase in [0.52, 0.55, 0.57] {
        let (right, past, waits) = director::stop_foot(phase);
        assert!(right && close(past, phase - 0.5) && waits, "{phase}");
    }
    // Its right foot about to land: waited for, its stop from the start.
    let (right, past, waits) = director::stop_foot(0.4);
    assert!(right && close(past, 0.0) && waits);
    // Its right foot about to lift, the left far off: at once from it.
    let (right, past, waits) = director::stop_foot(0.6);
    assert!(right && close(past, 0.1) && !waits);
    // Its left foot about to land: waited for.
    let (right, past, waits) = director::stop_foot(0.9);
    assert!(!right && close(past, 0.0) && waits);
    // Its left foot well off, the right far: at once from the left.
    let (right, past, waits) = director::stop_foot(0.15);
    assert!(!right && close(past, 0.15) && !waits);
}

/// After the welcome, each kind's own flourish plays at once as it is
/// shown (Tiggy's lands its pounce, overdone), once, from its own clip.
#[test]
fn each_kind_arrives_with_its_own_flourish() {
    use crate::creature::scene::Antic;
    use director::{Base as B, arrive_clip};
    for (id, clip) in [
        ("jelly", ClipId::ComeBackTada),
        ("caillou", ClipId::ShyPeek),
        ("tiggy", ClipId::LandOverdo),
        ("melow", ClipId::GlassesPeek),
        ("sprig", ClipId::BloomShow),
    ] {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("assets/creatures/{id}/{id}.glb"));
        if !path.is_file() {
            continue;
        }
        let asset = CreatureAsset::load(&path).unwrap();
        let mut animator = Animator::new(&asset);
        assert_eq!(arrive_clip(&animator.library), clip, "{id}");
        // A leap, then the landing frame with the flourish.
        let mut scene = CreatureScene::default();
        run(&mut animator, &mut scene, 0.4, TICK);
        scene.activity = SceneActivity::Falling;
        scene.position.y = 60.0;
        run(&mut animator, &mut scene, 0.3, TICK);
        scene.activity = SceneActivity::Idle;
        scene.position.y = 0.0;
        scene.antic = Some(Antic::Arrive);
        run(&mut animator, &mut scene, TICK, TICK);
        assert_eq!(animator.base(), B::Antic(Antic::Arrive), "{id}");
        assert_eq!(
            animator.mixer.base.current().map(|t| t.clip),
            Some(clip),
            "{id}"
        );
        // Played out, it rests: never twice.
        run(&mut animator, &mut scene, 3.2, TICK);
        assert_ne!(animator.base(), B::Antic(Antic::Arrive), "{id}");
    }
}

/// A built kind's asset, when it is there.
fn kind_asset(kind: &str) -> Option<CreatureAsset> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("assets/creatures/{kind}/{kind}.glb"));
    path.is_file().then(|| CreatureAsset::load(&path).unwrap())
}

/// The spin is rare: never in a dance's first phrase, once a dance at most,
/// and three minutes at least after the last one.
#[test]
fn the_dance_spin_is_rare() {
    use super::body::{SPIN_COOLDOWN, spins_in};
    assert!(!spins_in(0.0, false, 10.0, None), "not in the first phrase");
    assert!(spins_in(1.0, false, 10.0, None));
    assert!(!spins_in(2.0, true, 500.0, None), "once a dance");
    assert!(!spins_in(1.0, false, 100.0, Some(10.0)), "cooling down");
    assert!(spins_in(1.0, false, 10.0 + SPIN_COOLDOWN, Some(10.0)));
}

/// Six minutes of one dance spin once; dances after it spin once each,
/// unless the last spin was less than three minutes before.
#[test]
fn minutes_of_dancing_spin_once_a_dance_at_most() {
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    let dt = 0.1;
    let mut scene = idle();
    let spins = |animator: &mut Animator, scene: &mut CreatureScene, seconds: f32, music: bool| {
        scene.mood.music_bpm = music.then_some(120.0);
        let mut count = 0;
        let mut last = animator.last_dance_spin;
        let mut t = 0.0;
        while t < seconds {
            run(animator, scene, dt, dt);
            if animator.last_dance_spin != last {
                count += 1;
                last = animator.last_dance_spin;
            }
            t += dt;
        }
        count
    };
    assert_eq!(
        spins(&mut animator, &mut scene, 360.0, true),
        1,
        "one in six minutes"
    );
    assert_eq!(spins(&mut animator, &mut scene, 3.0, false), 0);
    assert_eq!(
        spins(&mut animator, &mut scene, 30.0, true),
        1,
        "a new dance, long after"
    );
    assert_eq!(spins(&mut animator, &mut scene, 3.0, false), 0);
    assert_eq!(
        spins(&mut animator, &mut scene, 60.0, true),
        0,
        "too soon after"
    );
    assert_eq!(spins(&mut animator, &mut scene, 200.0, false), 0);
    assert_eq!(
        spins(&mut animator, &mut scene, 30.0, true),
        1,
        "cooled down"
    );
}

/// With Reduce Motion it dances on but never spins: no turn, no hop.
#[test]
fn with_reduce_motion_the_dance_never_spins() {
    let Some(asset) = jelly() else { return };
    let mut animator = Animator::new(&asset);
    animator.set_reduced_motion(true);
    let dt = 0.1;
    let mut scene = idle();
    scene.mood.music_bpm = Some(120.0);
    let mut t = 0.0;
    while t < 360.0 {
        run(&mut animator, &mut scene, dt, dt);
        assert!(animator.dance_air.is_none(), "a hop at {t:.1} s");
        t += dt;
    }
    assert_eq!(animator.last_dance_spin, None, "a spin in six minutes");
}

/// The spin hops: over the turn the lift follows one smooth arc (no jolt
/// from the outline's corners on the floor), clears the floor, and it
/// lands upright.
#[test]
fn the_dance_spin_hops_on_a_smooth_arc() {
    for kind in ["jelly", "caillou", "melow", "sprig", "tiggy"] {
        let Some(asset) = kind_asset(kind) else {
            continue;
        };
        let mut animator = Animator::new(&asset);
        let mut scene = CreatureScene {
            mood: Mood {
                music_bpm: Some(120.0),
                ..Mood::default()
            },
            ..idle()
        };
        let mut lifts = Vec::new();
        let mut t = 0.0;
        while t < 45.0 && (lifts.is_empty() || animator.dance_air.is_some()) {
            let frame = run(&mut animator, &mut scene, TICK, TICK);
            if animator.dance_air.is_some() {
                lifts.push(animator.lift);
                for (part, (low, _)) in drawn_extents(&asset, &frame) {
                    assert!(low.y > -2.0, "{kind}: {part} through the floor: {}", low.y);
                }
            }
            t += TICK;
        }
        assert!(lifts.len() >= 4, "{kind}: it spun: {lifts:?}");
        let peak = lifts.iter().copied().fold(0.0f32, f32::max);
        assert!(peak > 0.05, "{kind}: it leaves the floor: {peak}");
        // One arc: the change of speed from frame to frame stays about the
        // same over the hop (a parabola), never a jolt.
        let d2: Vec<f32> = lifts.windows(3).map(|w| w[2] - 2.0 * w[1] + w[0]).collect();
        let mean = d2.iter().sum::<f32>() / d2.len() as f32;
        for (k, d) in d2.iter().enumerate() {
            assert!(
                (d - mean).abs() < 0.03,
                "{kind}: a jolt at frame {k} of the hop: {d2:?}"
            );
        }
        let frame = run(&mut animator, &mut scene, 1.0, TICK);
        let up = frame.model.transform_vector3(Vec3::Y).normalize();
        assert!(up.y > 0.99, "{kind}: upright again");
    }
}

/// The idle scenes a jelly plays over `seconds` of rest, Reduce Motion on or
/// off.
fn idle_scenes_over(seconds: f32, reduced: bool) -> Vec<ClipId> {
    let Some(asset) = jelly() else {
        return Vec::new();
    };
    let mut animator = Animator::new(&asset);
    animator.set_reduced_motion(reduced);
    let mut scene = idle();
    let dt = 1.0 / 30.0;
    let mut seen = Vec::new();
    let mut t = 0.0;
    while t < seconds {
        run(&mut animator, &mut scene, dt, dt);
        if let (Some(clip), _) = animator.clips()
            && !seen.contains(&clip)
        {
            seen.push(clip);
        }
        t += dt;
    }
    seen
}

/// A long rest: each of the jelly's idle scenes plays, each once before any
/// again; with Reduce Motion the lively ones never do.
#[test]
fn a_long_rest_plays_every_idle_scene_but_the_lively_ones_with_reduce_motion() {
    let scenes = [
        ClipId::FilmPoke,
        ClipId::SpeckCatch,
        ClipId::AntennaPropeller,
        ClipId::FrecklePiano,
        ClipId::MeltPuddle,
        ClipId::JiggleStartle,
    ];
    let lively = [
        ClipId::AntennaPropeller,
        ClipId::JiggleStartle,
        ClipId::MeltPuddle,
    ];
    let seen = idle_scenes_over(1800.0, false);
    if seen.is_empty() {
        return;
    }
    for clip in scenes {
        assert!(seen.contains(&clip), "no {clip:?} in {seen:?}");
    }
    let calm = idle_scenes_over(1800.0, true);
    for clip in scenes {
        assert_eq!(
            calm.contains(&clip),
            !lively.contains(&clip),
            "{clip:?} in {calm:?}"
        );
    }
}
