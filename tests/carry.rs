//! What each kind plays as something is brought to it, caught, and taken
//! back (docs/animations.md, "Carrying"), on the built assets: the clips
//! come from what each asset has, the jelly's (and any new kind's) from the
//! shared ones.

use std::path::Path;

use wibble::creature::asset::CreatureAsset;
use wibble::creature::kind::KINDS;
use wibble::creature::reaction::Reaction;
use wibble::creature::scene::{ActiveReaction, CreatureScene};
use wibble::motion::Animator;
use wibble::motion::meta::ClipId;

const FPS: f32 = 30.0;

/// The overlay clips seen while `reaction` is on stage for `seconds`.
fn acted(animator: &mut Animator, reaction: Reaction, seconds: f32) -> Vec<ClipId> {
    let mut scene = CreatureScene::default();
    // It settles at rest first, then the reaction comes on stage.
    for _ in 0..30 {
        scene.tick += 1;
        animator.update(1.0 / FPS, &scene);
    }
    scene.reaction = Some(ActiveReaction { reaction, age: 0.0 });
    let mut seen = Vec::new();
    for _ in 0..(seconds * FPS) as usize {
        scene.tick += 1;
        if let Some(r) = &mut scene.reaction {
            r.age += 1.0 / FPS;
        }
        animator.update(1.0 / FPS, &scene);
        if let (_, Some(clip)) = animator.clips()
            && !seen.contains(&clip)
        {
            seen.push(clip);
        }
    }
    seen
}

#[test]
fn each_kind_expects_catches_and_gives_its_own_way() {
    use ClipId::*;
    // Expecting, Catch, CatchMany, Gave.
    let acts: [(&str, [Option<ClipId>; 4]); 5] = [
        (
            "jelly",
            [None, Some(IdleHop), Some(ComeBackTada), Some(IdleWave)],
        ),
        (
            "caillou",
            [
                Some(ShyPeek),
                Some(DelightedBristle),
                Some(HappyGlow),
                Some(BlushShy),
            ],
        ),
        (
            "tiggy",
            [
                Some(ButtWiggle),
                Some(Swat),
                Some(PounceCatch),
                Some(GroomPaw),
            ],
        ),
        (
            "melow",
            [
                Some(GlassesPeek),
                Some(LazyHighFive),
                Some(FingerGuns),
                Some(Shaka),
            ],
        ),
        (
            "sprig",
            [
                Some(LeanToLight),
                Some(LeafHighFive),
                Some(PerkUp),
                Some(LeafWave),
            ],
        ),
    ];
    assert_eq!(acts.len(), KINDS.len(), "a kind without its row here");
    let reactions = [
        Reaction::Expecting,
        Reaction::Catch,
        Reaction::CatchMany,
        Reaction::Gave,
    ];
    for kind in KINDS {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(kind.dev_path());
        let Ok(asset) = CreatureAsset::load(&path) else {
            eprintln!("{} not built yet: skipped", path.display());
            continue;
        };
        let (_, wanted) = acts.iter().find(|(id, _)| *id == kind.id).expect("its row");
        for (reaction, clip) in reactions.into_iter().zip(wanted) {
            let mut animator = Animator::new(&asset);
            let seen = acted(&mut animator, reaction, 1.0);
            let expected: Vec<ClipId> = clip.iter().copied().collect();
            assert_eq!(seen, expected, "{}: {reaction:?}", kind.id);
        }
    }
}

#[test]
fn it_waits_as_long_as_the_drag_stays_then_lets_go() {
    for kind in KINDS {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(kind.dev_path());
        let Ok(asset) = CreatureAsset::load(&path) else {
            continue;
        };
        let mut animator = Animator::new(&asset);
        let mut scene = CreatureScene {
            reaction: Some(ActiveReaction {
                reaction: Reaction::Expecting,
                age: 0.0,
            }),
            ..CreatureScene::default()
        };
        // Long past the end of any clip: a kind with a clip for it still
        // holds it (a tiggy wiggles on, a sprig stays leant).
        let mut held = None;
        for _ in 0..(6.0 * FPS) as usize {
            scene.tick += 1;
            if let Some(r) = &mut scene.reaction {
                r.age += 1.0 / FPS;
            }
            let frame = animator.update(1.0 / FPS, &scene);
            held = animator.clips().1;
            // A jelly keeps a film taut on its window all the while.
            if kind.id == "jelly" && scene.reaction.is_some_and(|r| r.age > 1.0) {
                assert!(frame.film.coverage > 0.8, "{}", frame.film.coverage);
            }
        }
        let has_clip = kind.id != "jelly";
        assert_eq!(held.is_some(), has_clip, "{}", kind.id);
        // The drag went away: back to itself within a second, the film gone.
        scene.reaction = None;
        let mut frame = animator.update(1.0 / FPS, &scene);
        for _ in 0..FPS as usize {
            scene.tick += 1;
            frame = animator.update(1.0 / FPS, &scene);
        }
        assert_eq!(animator.clips().1, None, "{}", kind.id);
        assert!(frame.film.coverage < 0.05, "{}", kind.id);
    }
}
