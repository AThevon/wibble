//! What one tick of the live loop allocates once it runs: the motion engine
//! (`Animator`) and the frame it builds.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::path::Path;

use glam::Vec2;
use wibble::creature::asset::{CreatureAsset, DEV_PATH};
use wibble::creature::reaction::Reaction;
use wibble::creature::scene::{ActiveReaction, CreatureScene, SceneActivity, Talk};
use wibble::motion::Animator;

struct Counting;

thread_local! {
    static COUNT: Cell<Option<usize>> = const { Cell::new(None) };
}

// SAFETY: forwards to the system allocator, only counting on the threads
// that asked to.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = COUNT.try_with(|c| {
            if let Some(n) = c.get() {
                c.set(Some(n + 1));
            }
        });
        // SAFETY: the caller's layout, as given.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: allocated above with this layout.
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let _ = COUNT.try_with(|c| {
            if let Some(n) = c.get() {
                c.set(Some(n + 1));
            }
        });
        // SAFETY: as allocated above.
        unsafe { System.realloc(ptr, layout, size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn counted(run: impl FnOnce()) -> usize {
    COUNT.with(|c| c.set(Some(0)));
    run();
    COUNT.with(|c| c.replace(None)).unwrap_or(0)
}

fn jelly() -> Option<CreatureAsset> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(DEV_PATH);
    path.is_file().then(|| CreatureAsset::load(&path).unwrap())
}

/// A scene that plays on: what changes each tick.
struct Case {
    name: &'static str,
    scene: CreatureScene,
    tick: fn(&mut CreatureScene, u64),
}

fn still(_: &mut CreatureScene, _: u64) {}

fn cases() -> Vec<Case> {
    let base = CreatureScene {
        pointer: Some(Vec2::new(120.0, 80.0)),
        ..CreatureScene::default()
    };
    let with = |f: fn(&mut CreatureScene)| {
        let mut scene = base;
        f(&mut scene);
        scene
    };
    vec![
        Case {
            name: "idle",
            scene: base,
            tick: still,
        },
        Case {
            name: "walk",
            scene: with(|s| {
                s.activity = SceneActivity::Walking;
                s.velocity = Vec2::new(40.0, 0.0);
            }),
            tick: |s, _| s.position.x += 40.0 / 30.0,
        },
        Case {
            name: "sleep",
            scene: with(|s| s.activity = SceneActivity::Sleeping),
            tick: still,
        },
        Case {
            name: "pet",
            scene: with(|s| s.petting = 1.0),
            tick: |s, t| s.pointer = Some(Vec2::new(-20.0 + (t % 20) as f32 * 2.0, 60.0)),
        },
        Case {
            name: "talk",
            scene: base,
            tick: |s, t| {
                s.mood.talking = Some(Talk {
                    chars_this_tick: (t % 7) as u32 * 3,
                    since: 0.0,
                })
            },
        },
        Case {
            name: "dance",
            scene: with(|s| s.mood.music_bpm = Some(120.0)),
            tick: still,
        },
        Case {
            name: "think",
            scene: with(|s| {
                s.reaction = Some(ActiveReaction {
                    reaction: Reaction::Thinking,
                    age: 0.0,
                })
            }),
            tick: |s, _| {
                if let Some(r) = &mut s.reaction {
                    r.age += 1.0 / 30.0;
                }
            },
        },
    ]
}

#[test]
fn a_steady_tick_allocates_nothing() {
    let Some(asset) = jelly() else { return };
    for case in cases() {
        let mut animator = Animator::new(&asset);
        let mut scene = case.scene;
        let mut frame = animator.update(1.0 / 30.0, &scene);
        // Settle into it: the clips start, the buffers grow once.
        for _ in 0..120 {
            scene.tick += 1;
            let tick = scene.tick;
            (case.tick)(&mut scene, tick);
            animator.update_into(1.0 / 30.0, &scene, &mut frame);
        }
        let mut worst = 0;
        for _ in 0..300 {
            scene.tick += 1;
            let tick = scene.tick;
            (case.tick)(&mut scene, tick);
            let n = counted(|| animator.update_into(1.0 / 30.0, &scene, &mut frame));
            worst = worst.max(n);
        }
        assert_eq!(worst, 0, "{}: {worst} allocations in a tick", case.name);
    }
}
