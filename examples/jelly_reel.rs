//! The reel: the jelly through its real pipeline. Scripted `CreatureScene`
//! sequences (and, for the toys, the behaviour itself: `Live` shots) go
//! through the `Animator` and the Metal `Renderer`, offscreen, at 2x the
//! window size (or `--scale`), in the light and the dark theme. Each frame is kept as a transparent PNG (light theme; `--track` keeps the dark one
//! too, and where each frame goes), and each
//! shot is composited on a neutral stage (the window placed where the scene
//! puts the creature, a floor, screen edges where it clings) and encoded to
//! MP4 by `ffmpeg` (h264, yuv420p), with a label drawn by CoreText
//! (`tools/reel/label.swift`).
//!
//! `cargo run --release --example jelly_reel -- <out dir> [shot,shot…]
//! [--scale 1] [--size 0.6] [--kind caillou] [--variant 3] [--seconds 40]
//! [--fps 60] [--track]`
//!
//! `--fps` renders and encodes that many frames a second (30 by default,
//! 60 for the website): the same shots, the same motion, twice the frames.
//!
//! `--kind` plays that kind of wibble instead, in its own colours: the same
//! shots, its own clips where its asset has them (`shy`, `thud` and
//! `delight` are written for a caillou: a pointer that lingers by it, a
//! hard throw, its crystals lit; `amble`, `about`, `hurry` and `cool` for a
//! melow: its stroll as the behaviour walks it, a turn round under way, its
//! jog, a pointer resting by it; `parachute` a long drop, for a sprig's
//! leaves opened over it). `--variant` wears another of its colour
//! variants (0 the default, in the kind's order).
//!
//! `--closeup` also writes, for each frame, the light stage cropped round
//! the creature with a ruler under the floor every 5 points of the desktop
//! (`<out>/closeup/<shot>/NNNN.png`: feet that slide show against it), and
//! where its feet are (`<out>/feet/<shot>.csv`: the time, the activity,
//! each foot bone's x and y in desktop points, the frame's largest jerk and
//! its joint, and the base and overlay clips playing).
//!
//! `--track` also writes `<out>/frames-dark/<shot>/NNNN.png` and
//! `<out>/track/<shot>.csv`: for each frame, the time, where its window's
//! bottom left corner is (desktop points, right of where the shot starts
//! and above the floor) and the pointer's tip if the shot shows one, to
//! lay the frames on another backdrop.
//!
//! Needs `ffmpeg` (or `WIBBLE_FFMPEG`), `magick` (the cursor) and `swift` on
//! the PATH. Writes
//! `<out>/<theme>/<shot>.mp4`, `<out>/frames/<shot>/NNNN.png` and
//! `<out>/reel.json` (timings, and per shot the frames where the creature
//! touches its window's left, right and top edges: cut off on the
//! desktop).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Instant;

use glam::{DVec2, Mat4, Vec2, Vec3};
use wibble::behavior::{
    Attention, Creature, HOOP_CROUCH, PointerPlay, Side, TOY_PAD, TOY_WINDOW, World,
};
use wibble::creature::asset::{CreatureAsset, DEV_PATH};
use wibble::creature::footprint::Footprint;
use wibble::creature::kind::{self, JELLY, Kind, ToyPlay};
use wibble::creature::palette::Palette;
use wibble::creature::physics;
use wibble::creature::reaction::Reaction;
use wibble::creature::scene::{
    ActiveReaction, Antic, Cling, ClingSide, CreatureScene, Held, HideEdge, SceneActivity, Talk,
    ToyKind,
};
use wibble::motion::{Animator, ClipId, OWN_ANTICS, RECOLOR_WIPE_SECONDS, RECOLOR_WIPE_START};
use wibble::render::{
    Offscreen, Quality, Recolor, RenderSettings, Renderer, Theme, reel, toy_frame, write_png,
};

/// `--fps`: frames a second rendered and encoded (30 by default).
static FPS: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
/// Pixels per point (`--scale`, 2 by default: a Retina display) and the
/// creature's size setting (`--size`, 1 by default), set once by `main`.
static OPTIONS: std::sync::OnceLock<(u32, f32)> = std::sync::OnceLock::new();
static KIND: std::sync::OnceLock<&'static Kind> = std::sync::OnceLock::new();
/// `--variant N`: the colour variant the shots wear (the first by default).
static VARIANT: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
/// `--seconds`: every shot this long instead of its own length (a toy's play
/// played to its end).
static SECONDS: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
/// `--closeup`: the close crops and the feet's track (see the header).
static CLOSEUP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// `--track`: the dark frames and each frame's place (see the header).
static TRACK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
/// The kind's idle scenes and their lengths (seconds), for the `scenes` shot.
static SCENES: std::sync::OnceLock<Vec<(ClipId, f32)>> = std::sync::OnceLock::new();
/// Rest before each idle scene of the `scenes` shot, and after the last,
/// seconds.
const SCENE_GAP: f32 = 1.2;

/// The close crop round the creature, points: its width, and how far it
/// reaches under and over the floor.
const CLOSE: (f32, f32, f32) = (230.0, 26.0, 180.0);

/// A shot's title: a toy shot of a kind that plays that toy its own way
/// says which toy and its acts (its clips, the toy's word dropped), not
/// the jelly's story.
fn title(shot: &Shot) -> String {
    let balls = || kind().toys.iter().filter(|toy| toy.play == ToyPlay::Marble);
    let toy = match shot.name {
        "snack" => kind().toys.iter().find(|toy| toy.play == ToyPlay::Dish),
        "marble" => balls().next(),
        "ball" => balls().next_back(),
        _ => None,
    };
    let Some(book) = toy.and_then(|toy| kind().own_play().of(toy.look)) else {
        return shot.title.to_string();
    };
    let acts: Vec<String> = book
        .acts
        .iter()
        .map(|act| {
            let clip = act.beat.clip.as_str();
            let act = clip.split_once('_').map_or(clip, |(_, rest)| rest);
            act.replace('_', " ")
        })
        .collect();
    format!(
        "its {}, its own play: {}",
        book.toy.name().replace('_', " "),
        acts.join(", ")
    )
}

/// The kind of wibble the reel plays (`--kind`), the jelly by default.
/// Frames a second of the reel.
fn fps() -> f32 {
    FPS.get().copied().unwrap_or(reel::DEFAULT_FPS) as f32
}

/// Seconds a frame.
fn dt() -> f32 {
    1.0 / fps()
}

fn kind() -> &'static Kind {
    KIND.get().copied().unwrap_or(&JELLY)
}

/// Its colour variant `n` (the jelly's: periwinkle, matcha, apricot,
/// midnight).
fn variant(n: usize) -> Palette {
    kind().variant(n).palette
}

fn scale() -> u32 {
    OPTIONS.get().map_or(2, |o| o.0)
}

fn size() -> f32 {
    OPTIONS.get().map_or(1.0, |o| o.1)
}

/// Points per meter at the size setting, as the behaviour measures.
fn ppm() -> f32 {
    Footprint::jelly(f64::from(size())).points_per_meter as f32
}

/// The behaviour's gravity, points per second squared.
fn fall() -> f32 {
    physics::GRAVITY as f32 * ppm()
}
/// The stage, in points: a strip of desktop 640 x 360 (1280 x 720 pixels).
const STAGE: (f32, f32) = (640.0, 360.0);
/// The floor, points above the stage's bottom.
const FLOOR: f32 = 64.0;
/// The camera keeps the creature at least this far (points) from the
/// stage's sides, and its window under the stage's top.
const MARGIN_X: f32 = 150.0;
const MARGIN_TOP: f32 = 18.0;
/// Where the wipe has left the antenna's tip (see `CreatureStage`).
const WIPE_END: f32 = 1.06;

/// What a script can say besides the scene.
#[derive(Clone, Copy)]
struct Extra {
    /// The coat it wears now: a change starts a recolor.
    palette: Palette,
    /// A screen edge to draw: the right side's x, the top's y (screen points).
    wall: Option<f32>,
    ceiling: Option<f32>,
    /// The idle scene the shot asks for now (`scenes`).
    scene: Option<ClipId>,
}

/// The `scenes` shot's length: each idle scene of the kind after a rest.
fn scenes_seconds() -> f32 {
    let scenes = SCENES.get().map_or(&[][..], Vec::as_slice);
    SCENE_GAP + scenes.iter().map(|(_, s)| s + SCENE_GAP).sum::<f32>()
}

/// The idle scene asked for at `t` in the `scenes` shot: each in turn,
/// from the end of its rest to the end of its clip.
fn scene_at(t: f32, _: &mut CreatureScene, extra: &mut Extra) {
    let mut start = SCENE_GAP;
    extra.scene = None;
    for &(clip, seconds) in SCENES.get().map_or(&[][..], Vec::as_slice) {
        if (start..start + seconds).contains(&t) {
            extra.scene = Some(clip);
        }
        start += seconds + SCENE_GAP;
    }
}

struct Shot {
    name: &'static str,
    title: &'static str,
    seconds: f32,
    at: fn(f32, &mut CreatureScene, &mut Extra),
    /// Run by the behaviour itself (`Creature`), not a script: the scene and
    /// the toys are the app's.
    live: Option<Live>,
}

/// A shot the behaviour plays: `start` once on a fresh jelly, then `each`
/// every frame before its update (the pointer, the user's scrubs).
#[derive(Clone, Copy)]
struct Live {
    start: fn(&mut Creature, &World),
    each: fn(f32, &mut Creature, &mut Pointer),
}

/// The pointer a live shot moves, drawn where it is.
#[derive(Default)]
struct Pointer {
    at: Option<Vec2>,
}

/// A hoop leap launched at `vy` points a second: its height `f` seconds in
/// and how long it flies, with the behaviour's hang at the top.
fn hoop_flight(vy: f32, f: f32) -> (f32, f32) {
    let step = 1.0 / 480.0;
    let (mut y, mut v, mut t) = (0.0f32, vy, 0.0f32);
    let (gravity, hang_speed) = (fall(), physics::HOOP_HANG_SPEED as f32 * ppm());
    loop {
        let g = if v.abs() < hang_speed {
            gravity * physics::HOOP_HANG_GRAVITY as f32
        } else {
            gravity
        };
        v -= g * step;
        y += v * step;
        t += step;
        if y <= 0.0 {
            return (0.0, t);
        }
        if t >= f {
            return (y, t);
        }
    }
}

/// `reaction` started at `start`, while it plays (`until`).
fn react(s: &mut CreatureScene, reaction: Reaction, t: f32, start: f32, until: f32) {
    if (start..until).contains(&t) {
        s.reaction = Some(ActiveReaction {
            reaction,
            age: t - start,
        });
    }
}

/// From `from` to `to` over the behaviour's quarter-second turn, from `t0`.
fn turn(t: f32, t0: f32, from: f32, to: f32) -> f32 {
    from + (to - from) * ((t - t0) / 0.25).clamp(0.0, 1.0)
}

/// A stroll's legs: `(start, end, speed)`, seconds and points a second (a
/// negative speed goes left), each eased in and out over [`EASE`].
type Legs = &'static [(f32, f32, f32)];
const EASE: f32 = 0.3;

fn smooth(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn speed_of(t: f32, legs: Legs) -> f32 {
    legs.iter()
        .map(|&(a, b, v)| v * smooth((t - a) / EASE) * smooth((b - t) / EASE))
        .sum()
}

/// Walks the scene along `legs`: where it is at `t`, walking while it
/// moves, turned toward the next leg 0.4 s before it starts.
fn stroll(t: f32, s: &mut CreatureScene, legs: Legs) {
    let step: f32 = 1.0 / 240.0;
    let mut x = 0.0;
    let mut u = 0.0;
    while u < t {
        x += speed_of(u, legs) * step.min(t - u);
        u += step;
    }
    s.position.x = x;
    if speed_of(t, legs).abs() > 1.0 {
        s.activity = SceneActivity::Walking;
    }
    let mut facing = legs.first().map_or(1.0, |l| l.2.signum());
    for pair in legs.windows(2) {
        let (from, to) = (pair[0].2.signum(), pair[1].2.signum());
        if from != to {
            facing = if t < pair[1].0 - 0.4 {
                facing
            } else {
                turn(t, pair[1].0 - 0.4, from, to)
            };
        }
    }
    s.facing = facing;
}

/// A stroll as the behaviour walks it (`behavior::doing::Stroll`): each leg
/// `(start, end, points a second, eased in)` sets off at once or eased in
/// over its kind's `stroll_start` from 15% of its pace, stops dead at its
/// end, and turns it round over the kind's `turn` as it sets off the other
/// way.
fn amble(t: f32, s: &mut CreatureScene, legs: &[(f32, f32, f32, bool)]) {
    let temper = kind().temperament;
    let start = temper.stroll_start as f32;
    let speed = |u: f32| {
        legs.iter()
            .find(|l| (l.0..l.1).contains(&u))
            .map_or(0.0, |&(a, _, v, eased)| {
                if eased && start > 0.0 {
                    v * smooth((u - a) / start).max(0.15)
                } else {
                    v
                }
            })
    };
    let step: f32 = 1.0 / 240.0;
    let (mut x, mut u) = (0.0, 0.0);
    while u < t {
        x += speed(u) * step.min(t - u);
        u += step;
    }
    s.position.x = x;
    if legs.iter().any(|l| (l.0..l.1).contains(&t)) {
        s.activity = SceneActivity::Walking;
    }
    let mut facing = legs.first().map_or(1.0, |l| l.2.signum());
    for pair in legs.windows(2) {
        let (from, to) = (pair[0].2.signum(), pair[1].2.signum());
        if from != to && t >= pair[1].0 {
            facing = from + (to - from) * smooth((t - pair[1].0) / temper.turn as f32);
        }
    }
    s.facing = facing;
}

/// The antics' own shots (`antic_<name>`): each antic played `times` in a
/// row, a second apart (a kind may act an antic more than one way), the
/// pointer off to the side for those played at it.
const ANTIC_SHOTS: [(Antic, &str, &str, u32); 10] = [
    (Antic::Stretch, "antic_stretch", "antic: a big stretch", 1),
    (Antic::Wave, "antic_wave", "antic: a wave at the pointer", 1),
    (Antic::Sneeze, "antic_sneeze", "antic: a sneeze", 1),
    (
        Antic::PeekAround,
        "antic_peek",
        "antic: a peek round, twice",
        2,
    ),
    (Antic::Hop, "antic_hop", "antic: a happy hop", 1),
    (Antic::Hum, "antic_hum", "antic: humming", 1),
    (Antic::Trip, "antic_trip", "antic: a trip over nothing", 1),
    (
        Antic::Balance,
        "antic_balance",
        "antic: balancing, twice",
        2,
    ),
    (
        Antic::SlowBlink,
        "antic_blink",
        "antic: looked at a while",
        1,
    ),
    (Antic::CheckTime, "antic_time", "antic: a meeting soon", 1),
];
/// Idle before and after each play of an antic, seconds.
const ANTIC_GAP: f32 = 0.8;

/// How many times the shot plays its antic: twice where the kind has an act
/// of its own for it (a tiggy's or a melow's, `OWN_ANTICS`), so both show.
fn antic_times(n: usize) -> u32 {
    let (antic, _, _, times) = ANTIC_SHOTS[n];
    // A tiggy's own clips from its stalk to the melow's, a melow's from its
    // push-off to the sprig's, a sprig's from its bask on.
    let own = match kind().id {
        "tiggy" => ClipId::StalkCrouch.index()..ClipId::WalkStart.index(),
        "melow" => ClipId::WalkStart.index()..ClipId::BaskLoop.index(),
        "sprig" => ClipId::BaskLoop.index()..usize::MAX,
        _ => 0..0,
    };
    let its_own = OWN_ANTICS
        .iter()
        .any(|&(a, clip)| a == antic && own.contains(&clip.index()));
    if its_own { 2 } else { times }
}

fn antic_seconds(n: usize) -> f32 {
    let (antic, _, _, _) = ANTIC_SHOTS[n];
    ANTIC_GAP + antic_times(n) as f32 * (antic.seconds() as f32 + ANTIC_GAP)
}

fn antic_at<const N: usize>(t: f32, s: &mut CreatureScene, _: &mut Extra) {
    let (antic, _, _, _) = ANTIC_SHOTS[N];
    let times = antic_times(N);
    let length = antic.seconds() as f32;
    let u = t - ANTIC_GAP;
    let play = (u / (length + ANTIC_GAP)).floor();
    if u >= 0.0 && play < times as f32 && u - play * (length + ANTIC_GAP) < length {
        s.antic = Some(antic);
    }
    if matches!(antic, Antic::Wave | Antic::SlowBlink) {
        s.pointer = Some(Vec2::new(190.0, 120.0));
    }
}

fn antic_shot<const N: usize>() -> Shot {
    let (_, name, title, _) = ANTIC_SHOTS[N];
    Shot {
        live: None,
        name,
        title,
        seconds: antic_seconds(N),
        at: antic_at::<N>,
    }
}

fn shots() -> Vec<Shot> {
    let mut shots = vec![
        Shot {
            live: None,
            name: "idle",
            title: "idle: breathing, blinks, a look around",
            seconds: 9.0,
            at: |t, s, _| {
                if (2.0..5.2).contains(&t) {
                    let u = t - 2.0;
                    s.pointer = Some(Vec2::new(170.0 - 90.0 * u, 150.0 - 18.0 * u));
                }
                react(s, Reaction::Curious, t, 6.0, 7.5);
            },
        },
        Shot {
            live: None,
            name: "scenes",
            title: "idle scenes: each in turn",
            seconds: scenes_seconds(),
            at: scene_at,
        },
        Shot {
            live: None,
            name: "walk",
            title: "walk and turn",
            seconds: 8.5,
            at: |t, s, _| {
                let (x, walking, facing) = if t < 3.2 {
                    (28.0 * t, true, 1.0)
                } else if t < 3.8 {
                    (28.0 * 3.2, false, 1.0)
                } else if t < 7.6 {
                    (
                        28.0 * 3.2 - 28.0 * (t - 3.8),
                        t > 4.05,
                        turn(t, 3.8, 1.0, -1.0),
                    )
                } else {
                    (28.0 * 3.2 - 28.0 * 3.8, false, -1.0)
                };
                s.position.x = x;
                s.facing = facing;
                if walking {
                    s.activity = SceneActivity::Walking;
                }
            },
        },
        Shot {
            live: None,
            name: "roll",
            title: "a long walk starts as a roll",
            seconds: 7.0,
            at: |t, s, _| {
                let (roll_from, roll_to, walk_to) = (0.6, 2.6, 4.8);
                s.position.x = if t < roll_from {
                    0.0
                } else if t < roll_to {
                    240.0 * (t - roll_from)
                } else {
                    240.0 * (roll_to - roll_from) + 28.0 * (t.min(walk_to) - roll_to)
                };
                if (roll_from..walk_to).contains(&t) {
                    s.activity = SceneActivity::Walking;
                }
            },
        },
        Shot {
            live: None,
            name: "grab",
            title: "grabbed, dangled, thrown, landed",
            seconds: 8.0,
            at: |t, s, _| {
                let (grab, throw) = (1.0, 4.0);
                let held_at = |t: f32| {
                    let u = t - grab;
                    let lift = 150.0 * (u / 0.35).min(1.0);
                    let sway = if u > 0.6 {
                        70.0 * ((u - 0.6) * 2.4).sin()
                    } else {
                        0.0
                    };
                    Vec2::new(sway, lift)
                };
                if t < grab {
                    return;
                }
                if t < throw {
                    let u = t - grab;
                    s.activity = SceneActivity::Held;
                    s.position = held_at(t);
                    let vx = (held_at(t).x - held_at(t - dt()).x) / dt();
                    // The behaviour's pendulum, roughly: it trails the drag.
                    let swing = (-vx / 250.0).clamp(-3.0, 3.0) * 3.0 / 64.8;
                    s.held = Some(Held {
                        swing: swing.atan() * 0.8 + 0.25 * (u * 5.0).sin() * (-u * 1.5).exp(),
                        swing_velocity: 0.0,
                        kicking: u < 0.8,
                        time: u,
                    });
                    // The pointer that holds it, on its body.
                    s.pointer = Some(Vec2::new(0.0, 70.0 * size()));
                    return;
                }
                let start = held_at(throw);
                let f = t - throw;
                let (vx, vy) = (380.0, 520.0);
                let y = start.y + vy * f - 0.5 * fall() * f * f;
                if y > 0.0 {
                    s.activity = SceneActivity::Falling;
                    s.position = Vec2::new(start.x + vx * f, y);
                } else {
                    let land = (vy + (vy * vy + 2.0 * fall() * start.y).sqrt()) / fall();
                    s.position = Vec2::new(start.x + vx * land, 0.0);
                }
            },
        },
        Shot {
            live: None,
            name: "pet",
            title: "petted",
            seconds: 7.0,
            at: |t, s, _| {
                if (1.0..5.5).contains(&t) {
                    s.petting = ((t - 1.0) / 1.0).min(1.0);
                    s.pointer = Some(Vec2::new(45.0 * ((t - 1.0) * 5.5).sin(), 92.0));
                } else if t >= 5.5 {
                    s.petting = (1.0 - (t - 5.5) / 1.2).max(0.0);
                }
            },
        },
        Shot {
            live: None,
            name: "talk",
            title: "talking: a reply streams in",
            seconds: 8.0,
            at: |t, s, _| {
                s.mood.panel_open = true;
                s.mood.thinking = t < 1.2;
                if (1.2..6.4).contains(&t) {
                    // Written in thirtieths of a second: a burst lands on
                    // the frame that starts one, at any frame rate.
                    let frame = ((t - 1.2) * 30.0) as u32;
                    let index = (t * fps()).round() as usize;
                    let chars = match frame % 23 {
                        _ if !reel::starts_a_thirtieth(index, fps() as u32) => 0,
                        0 => 140,
                        9 => 60,
                        15 => 90,
                        _ => 0,
                    };
                    s.mood.talking = Some(Talk {
                        chars_this_tick: if frame < 130 { chars } else { 0 },
                        since: t - 1.2,
                    });
                }
                react(s, Reaction::Done, t, 6.6, 8.0);
            },
        },
        Shot {
            live: None,
            name: "think",
            title: "thinking",
            seconds: 7.0,
            at: |t, s, _| {
                s.mood.thinking = (0.3..6.0).contains(&t);
                s.mood.background_busy = s.mood.thinking;
                react(s, Reaction::Thinking, t, 0.3, 1.3);
            },
        },
        Shot {
            live: None,
            name: "proud",
            title: "done: the proud bubble",
            seconds: 6.0,
            at: |t, s, _| {
                react(s, Reaction::Done, t, 0.5, 2.3);
                s.mood.waiting = t > 2.6;
            },
        },
        Shot {
            live: None,
            name: "sad",
            title: "failed: a droop, cheered up by the pointer",
            seconds: 7.5,
            at: |t, s, _| {
                react(s, Reaction::Failed, t, 0.5, 4.6);
                if t > 3.8 {
                    let u = ((t - 3.8) / 0.8).min(1.0);
                    s.pointer = Some(Vec2::new(220.0 - 130.0 * u, 120.0));
                }
            },
        },
        Shot {
            live: None,
            name: "surprised",
            title: "surprised",
            seconds: 5.0,
            at: |t, s, _| {
                react(s, Reaction::Surprised, t, 0.6, 1.4);
                react(s, Reaction::Surprised, t, 3.0, 3.8);
            },
        },
        Shot {
            live: None,
            name: "nudge",
            title: "a knock on the glass, then a meeting soon",
            seconds: 7.0,
            at: |t, s, _| {
                react(s, Reaction::Nudge, t, 0.5, 1.5);
                react(s, Reaction::MeetingSoon, t, 3.6, 4.6);
            },
        },
        Shot {
            live: None,
            name: "remark",
            title: "a remark said: a glance up at its bubble, a nod",
            seconds: 5.0,
            at: |t, s, _| {
                react(s, Reaction::Remark, t, 0.8, 2.0);
                react(s, Reaction::Remark, t, 3.0, 4.2);
            },
        },
        Shot {
            live: None,
            name: "dance",
            title: "dancing at 120 bpm",
            seconds: 9.5,
            at: |t, s, _| {
                if t > 0.3 {
                    s.mood.music_bpm = Some(120.0);
                }
            },
        },
        Shot {
            live: None,
            name: "sleep",
            title: "a yawn, sleep, then awake",
            seconds: 11.0,
            at: |t, s, _| {
                react(s, Reaction::Sleepy, t, 0.3, 2.3);
                if (3.2..8.6).contains(&t) {
                    s.activity = SceneActivity::Sleeping;
                }
                react(s, Reaction::Wake, t, 8.6, 10.1);
            },
        },
        Shot {
            live: None,
            name: "focus",
            title: "focus mode",
            seconds: 7.0,
            at: |t, s, _| {
                s.mood.focus = t > 0.4;
                if (2.5..5.5).contains(&t) {
                    s.pointer = Some(Vec2::new(200.0 - 120.0 * (t - 2.5), 130.0));
                }
            },
        },
        Shot {
            live: None,
            name: "call",
            title: "quiet during a call",
            seconds: 6.0,
            at: |t, s, _| s.mood.in_call = t > 0.4,
        },
        Shot {
            live: None,
            name: "eat",
            title: "eating a bubbleberry",
            seconds: 6.5,
            at: |t, s, _| {
                if (0.4..6.0).contains(&t) {
                    s.activity = SceneActivity::Eating;
                }
            },
        },
        Shot {
            live: None,
            name: "hang",
            title: "thrown to the top, hung by the loop, dropped",
            seconds: 8.0,
            at: |t, s, extra| {
                let (throw, hook, drop) = (0.4, 0.9, 4.6);
                let top = 330.0;
                extra.ceiling = Some(top + 0.948 * 150.0);
                if t < throw {
                    return;
                }
                s.facing = -1.0;
                if t < hook {
                    let f = t - throw;
                    let vy = top / (hook - throw) + 0.5 * fall() * (hook - throw);
                    s.activity = SceneActivity::Falling;
                    s.position = Vec2::new(-260.0 * f, vy * f - 0.5 * fall() * f * f);
                    return;
                }
                let x = -260.0 * (hook - throw);
                if t < drop {
                    s.activity = SceneActivity::Clinging;
                    s.position = Vec2::new(x, top);
                    s.cling = Some(Cling {
                        side: ClingSide::Top,
                        slide_speed: 0.0,
                        time: t - hook,
                    });
                    return;
                }
                let f = t - drop;
                let y = top - 0.5 * fall() * f * f;
                s.position = Vec2::new(x, y.max(0.0));
                if y > 0.0 {
                    s.activity = SceneActivity::Falling;
                }
            },
        },
        Shot {
            live: None,
            name: "wall",
            title: "thrown at the edge: clings, slides down",
            seconds: 6.5,
            at: |t, s, extra| {
                let (throw, hit) = (0.3, 0.65);
                let wall = 200.0;
                extra.wall = Some(wall + 0.316 * 150.0);
                if t < throw {
                    return;
                }
                let vx = wall / (hit - throw);
                if t < hit {
                    let f = t - throw;
                    s.activity = SceneActivity::Falling;
                    s.position = Vec2::new(vx * f, 420.0 * f + 500.0 * f - 0.5 * fall() * f * f);
                    return;
                }
                let f = hit - throw;
                let y0 = 920.0 * f - 0.5 * fall() * f * f;
                let u = t - hit;
                let (still, accel, max) = (1.4, 160.0, 320.0);
                let slide = if u < still {
                    0.0
                } else {
                    let w = u - still;
                    (40.0 * w + 0.5 * accel * w * w).min(max * w)
                };
                let y = y0 - slide;
                if y > 0.0 {
                    s.activity = SceneActivity::Clinging;
                    s.position = Vec2::new(wall, y);
                    s.cling = Some(Cling {
                        side: ClingSide::Right,
                        slide_speed: if u < still {
                            0.0
                        } else {
                            (40.0 + accel * (u - still)).min(max)
                        },
                        time: u,
                    });
                } else {
                    // Down, it turns away from the wall.
                    s.position = Vec2::new(wall, 0.0);
                    s.facing = -1.0;
                }
            },
        },
        Shot {
            live: None,
            name: "hoop",
            title: "hoop chase: the pointer through the window",
            seconds: 6.0,
            at: |t, s, _| {
                let pointer = Vec2::new(150.0, 112.0);
                // It runs under the pointer, crouches, then leaps the last
                // few points, hanging at the top as the behaviour does.
                let (run, crouch) = (1.0, 2.0);
                let leap = crouch + HOOP_CROUCH as f32;
                let hole = 0.31 * 150.0;
                let apex = pointer.y - hole;
                let vy = (2.0 * fall() * apex).sqrt();
                let flight = hoop_flight(vy, f32::INFINITY).1;
                let run_to = 115.0 * (crouch - run);
                let x = if t < run {
                    0.0
                } else if t < crouch {
                    115.0 * (t - run)
                } else if t < leap {
                    run_to
                } else {
                    run_to + (pointer.x - run_to) * ((t - leap) / flight).min(1.0)
                };
                s.position.x = x;
                if (run..leap).contains(&t) {
                    s.activity = SceneActivity::ChasingHoop;
                } else if (leap..leap + flight).contains(&t) {
                    s.activity = SceneActivity::Falling;
                    s.position.y = hoop_flight(vy, t - leap).0;
                } else if t >= leap + flight {
                    s.activity = SceneActivity::Hunting;
                }
                if t > 0.2 {
                    s.pointer = Some(pointer - s.position);
                }
            },
        },
        Shot {
            live: None,
            name: "palettes",
            title: "its four colours",
            seconds: 11.0,
            at: |t, _, extra| {
                extra.palette = match t {
                    t if t < 1.0 => variant(0),
                    t if t < 3.6 => variant(1),
                    t if t < 6.2 => variant(2),
                    t if t < 8.8 => variant(3),
                    _ => variant(0),
                };
            },
        },
        Shot {
            live: None,
            name: "shy",
            title: "a pointer that lingers: a peek, hidden, a dared touch",
            seconds: 14.0,
            at: |t, s, _| {
                if t > 1.0 {
                    // Slides in, then stays by its side.
                    let u = ((t - 1.0) / 0.8).min(1.0);
                    s.pointer = Some(Vec2::new(150.0 - 70.0 * u, 95.0));
                }
            },
        },
        Shot {
            live: None,
            name: "delight",
            title: "delighted twice: crystals lit, sparkles",
            seconds: 6.0,
            at: |t, s, _| {
                react(s, Reaction::Delighted, t, 0.6, 2.4);
                react(s, Reaction::Delighted, t, 3.4, 5.2);
            },
        },
        Shot {
            live: None,
            name: "thud",
            title: "thrown down hard: a heavy landing, dusted off",
            seconds: 6.0,
            at: |t, s, _| {
                let (drop, from) = (0.6, 260.0);
                if t < drop {
                    return;
                }
                let f = t - drop;
                let y = from - 0.5 * fall() * 2.5 * f * f;
                if y > 0.0 {
                    s.activity = SceneActivity::Falling;
                    s.position = Vec2::new(0.0, y);
                    s.velocity = Vec2::new(0.0, -fall() * 2.5 * f);
                } else {
                    s.position = Vec2::ZERO;
                    s.velocity = Vec2::ZERO;
                }
            },
        },
        Shot {
            live: Some(Live {
                start: |_, _| {},
                each: |t, creature, _| {
                    // A new kind chosen: into the floor, then back up with a
                    // ta-da (here the same kind comes back).
                    if (1.0..1.1).contains(&t) {
                        creature.hide(HideEdge::Bottom, false);
                    }
                    if (3.2..3.3).contains(&t) {
                        creature.come_back();
                    }
                },
            }),
            name: "swap",
            title: "a new kind chosen: into the floor, back up, ta-da",
            seconds: 7.0,
            at: |_, _, _| {},
        },
        Shot {
            live: Some(Live {
                start: |creature, world| {
                    creature.serve_dish(world);
                },
                each: |_, _, _| {},
            }),
            name: "snack",
            title: "a bubbleberry: it hops in its hand, a toss, a gulp",
            seconds: 15.0,
            at: |_, _, _| {},
        },
        Shot {
            live: Some(Live {
                start: |creature, world| {
                    creature.roll_marble(world);
                },
                each: |_, _, _| {},
            }),
            name: "marble",
            title: "a marble: chased, threaded through, balanced, dropped",
            seconds: 28.0,
            at: |_, _, _| {},
        },
        Shot {
            live: Some(Live {
                start: |creature, world| {
                    // Its last ball (Tiggy's feather), else the first.
                    let ball = kind()
                        .toys
                        .iter()
                        .rev()
                        .find(|toy| toy.play == ToyPlay::Marble);
                    if let Some(ball) = ball {
                        creature.roll_ball(world, ball.look);
                    }
                },
                each: |_, _, _| {},
            }),
            name: "ball",
            title: "its other ball, if it has one: chased, batted, balanced",
            seconds: 28.0,
            at: |_, _, _| {},
        },
        Shot {
            live: Some(Live {
                start: |creature, _| {
                    creature.face(Side::Right);
                    creature.hiccup();
                },
                each: |t, creature, pointer| {
                    let pile = creature
                        .props()
                        .into_iter()
                        .find(|v| matches!(v.kind, ToyKind::Foam { .. }));
                    let Some(pile) = pile else {
                        pointer.at = None;
                        return;
                    };
                    if !(3.0..7.0).contains(&t) {
                        pointer.at = None;
                        return;
                    }
                    // Scrubbed with the button down, side to side.
                    let at = Vec2::new(pile.x as f32 + 22.0 * (t * 6.5).sin(), 10.0);
                    if let Some(was) = pointer.at {
                        creature.wipe_suds(f64::from((at - was).length()));
                    }
                    pointer.at = Some(at);
                },
            }),
            name: "suds",
            title: "a soap hiccup, then scrub the suds away",
            seconds: 9.0,
            at: |_, _, _| {},
        },
        Shot {
            live: Some(Live {
                start: |creature, _| creature.face(Side::Right),
                each: |t, _, pointer| {
                    // Jiggled on the spot out to its right for two seconds,
                    // then held still where it was: the hunt and the pounce
                    // (a tiggy stalks the last stretch, wiggles, pounces).
                    let centre = Vec2::new(990.0, 55.0);
                    pointer.at = (t > 0.4).then(|| {
                        let spin = if t < 2.4 { t * 40.0 } else { 2.4 * 40.0 };
                        centre + 22.0 * Vec2::new(spin.cos(), spin.sin())
                    });
                },
            }),
            name: "pounce",
            title: "a jiggled pointer: hunted, pounced on",
            seconds: 8.0,
            at: |_, _, _| {},
        },
        Shot {
            live: Some(Live {
                start: |creature, _| creature.face(Side::Right),
                each: |t, _, pointer| {
                    // Jiggled low out to its right for nine seconds: a
                    // tiggy's long pounce falls short, it plays it off,
                    // swats at the pointer in reach and pounces again.
                    let centre = Vec2::new(990.0, 50.0);
                    pointer.at = (t > 0.4).then(|| {
                        let spin = if t < 9.4 { t * 40.0 } else { 9.4 * 40.0 };
                        centre + 22.0 * Vec2::new(spin.cos(), spin.sin())
                    });
                },
            }),
            name: "hunt",
            title: "jiggled on and on: short, played off, a swat, again",
            seconds: 12.0,
            at: |_, _, _| {},
        },
        Shot {
            live: Some(Live {
                start: |creature, _| {
                    creature.face(Side::Right);
                    creature.set_pointer_play(PointerPlay::Catch);
                },
                each: |t, creature, pointer| {
                    // As "hunt", with Catch on: a pounce near enough lands
                    // on the pointer, which the app then holds in its paw.
                    if let Some(held) = creature.captured_pointer() {
                        pointer.at = Some(Vec2::new(held.x as f32, held.y as f32));
                        return;
                    }
                    let centre = Vec2::new(990.0, 50.0);
                    pointer.at = (t > 0.4).then(|| {
                        let spin = if t < 9.4 { t * 40.0 } else { 9.4 * 40.0 };
                        centre + 22.0 * Vec2::new(spin.cos(), spin.sin())
                    });
                },
            }),
            name: "catch",
            title: "Catch on, jiggled on and on: a pounce lands on it, held proudly",
            seconds: 12.0,
            at: |_, _, _| {},
        },
        Shot {
            live: None,
            name: "strut",
            title: "pleased with itself: a walk there and back",
            seconds: 9.5,
            at: |t, s, _| {
                react(s, Reaction::Done, t, 0.2, 1.4);
                stroll(t, s, &[(1.6, 5.0, 30.0), (5.8, 8.6, -30.0)]);
            },
        },
        Shot {
            live: None,
            name: "prowl",
            title: "a walk by a still pointer, there and back",
            seconds: 10.0,
            at: |t, s, _| {
                stroll(t, s, &[(0.6, 5.6, 18.0), (6.6, 9.2, -18.0)]);
                s.pointer = Some(Vec2::new(170.0, 45.0) - s.position);
            },
        },
        Shot {
            live: None,
            name: "scamper",
            title: "in a hurry: off, a stop, back",
            seconds: 7.0,
            at: |t, s, _| stroll(t, s, &[(0.6, 2.6, 165.0), (3.6, 5.4, -165.0)]),
        },
        Shot {
            live: None,
            name: "gallop",
            title: "a hunt's pace from a stand, a dead stop; back, slowed to a walk, a stop",
            seconds: 9.5,
            at: |t, s, _| {
                amble(
                    t,
                    s,
                    &[
                        (0.6, 2.8, 157.0, false),
                        (4.2, 5.8, -157.0, false),
                        (5.8, 8.0, -37.5, false),
                    ],
                )
            },
        },
        Shot {
            live: None,
            name: "dither",
            title: "a hurry on and off, quick; turned round at a gallop; walking into a run",
            seconds: 11.0,
            at: |t, s, _| {
                amble(
                    t,
                    s,
                    &[
                        (0.5, 1.6, 157.0, false),
                        (1.6, 2.0, 37.5, false),
                        (2.0, 2.7, 157.0, false),
                        (2.7, 3.5, 37.5, false),
                        (3.5, 3.7, 157.0, false),
                        (3.7, 4.6, 37.5, false),
                        (5.2, 6.4, 157.0, false),
                        (6.4, 7.6, -157.0, false),
                        (8.2, 9.2, -37.5, false),
                        (9.2, 10.4, -157.0, false),
                    ],
                )
            },
        },
        Shot {
            live: None,
            name: "amble",
            title: "strolls as the behaviour does: off, a stop, back, a stop",
            seconds: 12.0,
            at: |t, s, _| amble(t, s, &[(0.6, 5.0, 27.0, true), (6.4, 10.4, -27.0, true)]),
        },
        Shot {
            live: None,
            name: "about",
            title: "a stroll that turns round under way, and back again",
            seconds: 11.0,
            at: |t, s, _| {
                amble(
                    t,
                    s,
                    &[
                        (0.6, 4.0, 27.0, true),
                        (4.0, 7.0, -27.0, false),
                        (7.0, 9.6, 27.0, false),
                    ],
                )
            },
        },
        Shot {
            live: None,
            name: "hurry",
            title: "in a hurry: a chase off, a stop; a long stroll's burst, then a stroll on",
            seconds: 11.0,
            at: |t, s, _| {
                amble(
                    t,
                    s,
                    &[
                        (0.6, 3.0, 165.0, false),
                        (4.4, 6.0, -240.0, false),
                        (6.0, 9.0, -27.0, false),
                    ],
                )
            },
        },
        Shot {
            live: None,
            name: "cool",
            title: "a pointer that rests by it, then at its hand",
            seconds: 13.0,
            at: |t, s, _| {
                if t > 0.8 {
                    // Slides in and rests ahead of it, then at its hand.
                    let u = ((t - 0.8) / 0.6).min(1.0);
                    let rest = if t < 6.5 {
                        Vec2::new(120.0, 120.0)
                    } else {
                        Vec2::new(60.0, 75.0)
                    };
                    s.pointer = Some(Vec2::new(220.0, 160.0).lerp(rest, u));
                }
            },
        },
        Shot {
            live: None,
            name: "sun",
            title: "a pointer that drifts round it slowly, then rests by its leaves",
            seconds: 14.0,
            at: |t, s, _| {
                if t > 0.6 {
                    // Over it from its right, round to its left, slowly,
                    // then down to rest beside its leaves on its left.
                    let k = ((t - 0.6) / 6.0).min(1.0);
                    let a = std::f32::consts::PI * (0.9 - 0.8 * k);
                    let round = Vec2::new(170.0 * a.cos(), 90.0 + 110.0 * a.sin());
                    let rest = Vec2::new(75.0, 120.0);
                    let u = ((t - 6.8) / 0.8).clamp(0.0, 1.0);
                    s.pointer = Some(round.lerp(rest, u));
                }
            },
        },
        Shot {
            live: None,
            name: "sunplay",
            title: "a pointer that rests by its leaf, over its bud, then beside it",
            seconds: 12.0,
            at: |t, s, _| {
                if t > 0.5 {
                    // In to rest at its leaf's tip, then over its bud,
                    // then beside its leaves.
                    let leaf = Vec2::new(57.0, 95.0);
                    let bud = Vec2::new(0.0, 172.0);
                    let side = Vec2::new(75.0, 120.0);
                    let u = |from: f32| ((t - from) / 0.6).clamp(0.0, 1.0);
                    let p = Vec2::new(200.0, 140.0).lerp(leaf, u(0.5));
                    let p = p.lerp(bud, u(3.6));
                    s.pointer = Some(p.lerp(side, u(7.0)));
                }
            },
        },
        Shot {
            live: None,
            name: "night",
            title: "late at night: a little wilted, the pointer by it perks it up",
            seconds: 9.0,
            at: |t, s, _| {
                s.mood.night = t < 6.0;
                if t > 6.0 {
                    s.pointer = Some(Vec2::new(-140.0, 150.0));
                }
            },
        },
        Shot {
            live: None,
            name: "carry",
            title: "held still, carried fast, slowly, let go",
            seconds: 12.0,
            at: |t, s, _| {
                let (grab, fast, slow, release) = (0.6, 4.6, 6.8, 10.0);
                let high = 190.0;
                let held_at = |t: f32| {
                    let lift = high * ((t - grab) / 0.35).clamp(0.0, 1.0);
                    let x = if t < fast {
                        0.0
                    } else {
                        90.0 * ((t.min(slow) - fast) * 3.2).sin() + 12.0 * (t - slow).max(0.0)
                    };
                    Vec2::new(x, lift)
                };
                if t < grab {
                    return;
                }
                if t < release {
                    let u = t - grab;
                    s.activity = SceneActivity::Held;
                    s.position = held_at(t);
                    let vx = (held_at(t).x - held_at(t - dt()).x) / dt();
                    let swing = (-vx / 250.0).clamp(-3.0, 3.0) * 3.0 / 64.8;
                    s.held = Some(Held {
                        swing: swing.atan() * 0.8 + 0.25 * (u * 5.0).sin() * (-u * 1.5).exp(),
                        swing_velocity: 0.0,
                        kicking: u < 0.8,
                        time: u,
                    });
                    return;
                }
                let start = held_at(release);
                let f = t - release;
                let y = start.y - 0.5 * fall() * f * f;
                s.position = Vec2::new(start.x, y.max(0.0));
                if y > 0.0 {
                    s.activity = SceneActivity::Falling;
                }
            },
        },
        Shot {
            live: None,
            name: "drops",
            title: "dropped three times from 1.4 m: on its feet",
            seconds: 10.5,
            at: |t, s, _| {
                let from = 210.0;
                for drop in [0.6, 4.0, 7.4] {
                    let f = t - drop;
                    if (-0.4..0.0).contains(&f) {
                        s.activity = SceneActivity::Held;
                        s.position = Vec2::new(0.0, from);
                        s.held = Some(Held {
                            swing: 0.0,
                            swing_velocity: 0.0,
                            kicking: false,
                            time: f + 0.4,
                        });
                    }
                    let y = from - 0.5 * fall() * f * f;
                    if f >= 0.0 && y > 0.0 {
                        s.activity = SceneActivity::Falling;
                        s.position = Vec2::new(0.0, y);
                    }
                }
            },
        },
        Shot {
            live: None,
            name: "parachute",
            title: "let go high over the desktop, twice: a long fall, a landing",
            seconds: 7.0,
            at: |t, s, _| {
                let from = 700.0;
                for drop in [0.6, 3.8] {
                    let f = t - drop;
                    if (-0.5..0.0).contains(&f) {
                        s.activity = SceneActivity::Held;
                        s.position = Vec2::new(0.0, from);
                        s.held = Some(Held {
                            swing: 0.0,
                            swing_velocity: 0.0,
                            kicking: false,
                            time: f + 0.5,
                        });
                    }
                    let y = from - 0.5 * fall() * f * f;
                    if f >= 0.0 && y > 0.0 {
                        s.activity = SceneActivity::Falling;
                        s.position = Vec2::new(0.0, y);
                    }
                }
            },
        },
    ];
    shots.extend([
        antic_shot::<0>(),
        antic_shot::<1>(),
        antic_shot::<2>(),
        antic_shot::<3>(),
        antic_shot::<4>(),
        antic_shot::<5>(),
        antic_shot::<6>(),
        antic_shot::<7>(),
        antic_shot::<8>(),
        antic_shot::<9>(),
    ]);
    shots
}

/// A stage frame, RGB rows from the top.
struct Stage {
    rgb: Vec<u8>,
    width: usize,
    height: usize,
}

#[derive(Clone, Copy)]
struct Look {
    backdrop: [u8; 3],
    floor: [u8; 3],
    tick: [u8; 3],
    edge: [u8; 3],
    label: &'static str,
}

const LIGHT: Look = Look {
    backdrop: [0xEE, 0xEC, 0xE7],
    floor: [0xD9, 0xD5, 0xCD],
    tick: [0xC9, 0xC4, 0xBA],
    edge: [0xDE, 0xDA, 0xD2],
    label: "#55525c",
};
const DARK: Look = Look {
    backdrop: [0x1C, 0x1D, 0x22],
    floor: [0x2C, 0x2D, 0x34],
    tick: [0x3A, 0x3B, 0x44],
    edge: [0x25, 0x26, 0x2C],
    label: "#a9a6b4",
};

impl Stage {
    fn new(look: &Look) -> Self {
        let (width, height) = (
            (STAGE.0 as u32 * scale()) as usize,
            (STAGE.1 as u32 * scale()) as usize,
        );
        Self {
            rgb: look.backdrop.repeat(width * height),
            width,
            height,
        }
    }

    fn fill(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, color: [u8; 3]) {
        let s = scale() as f32;
        let (x0, x1) = (
            (x0 * s).max(0.0) as usize,
            ((x1 * s).max(0.0) as usize).min(self.width),
        );
        let (y0, y1) = (
            (y0 * s).max(0.0) as usize,
            ((y1 * s).max(0.0) as usize).min(self.height),
        );
        for y in y0..y1 {
            for x in x0..x1 {
                self.rgb[(y * self.width + x) * 3..][..3].copy_from_slice(&color);
            }
        }
    }

    /// The floor, its ticks and the screen edges, the camera at `camera`
    /// (the stage's bottom-left corner, screen points).
    fn backdrop(&mut self, look: &Look, camera: Vec2, extra: &Extra) {
        self.ground(look, camera);
        let floor_y = STAGE.1 - FLOOR + camera.y;
        if let Some(wall) = extra.wall {
            let sx = wall - camera.x;
            self.fill(sx, 0.0, STAGE.0, floor_y, look.edge);
            self.fill(sx, 0.0, sx + 1.0, floor_y, look.floor);
        }
        if let Some(ceiling) = extra.ceiling {
            let sy = STAGE.1 - FLOOR - (ceiling - camera.y);
            self.fill(0.0, 0.0, STAGE.0, sy, look.edge);
            self.fill(0.0, sy - 1.0, STAGE.0, sy, look.floor);
        }
    }

    /// Writes the stage round `middle` (stage points from its left) as a
    /// PNG of [`CLOSE`], with a ruler under the floor every 5 desktop points
    /// (`camera_x` places it), a longer tick every 20.
    fn closeup(&self, path: &Path, middle: f32, camera_x: f32, look: &Look) {
        let s = scale() as f32;
        let (w, h) = ((CLOSE.0 * s) as usize, ((CLOSE.1 + CLOSE.2) * s) as usize);
        let left = ((middle - CLOSE.0 / 2.0) * s).round() as i64;
        let floor = ((STAGE.1 - FLOOR) * s).round() as i64;
        let top = floor - (CLOSE.2 * s) as i64;
        let mut rgba = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let (sx, sy) = (left + x as i64, top + y as i64);
                let color = if sx >= 0
                    && sy >= 0
                    && (sx as usize) < self.width
                    && (sy as usize) < self.height
                {
                    let at = (sy as usize * self.width + sx as usize) * 3;
                    [self.rgb[at], self.rgb[at + 1], self.rgb[at + 2]]
                } else {
                    look.backdrop
                };
                rgba[(y * w + x) * 4..][..4].copy_from_slice(&[color[0], color[1], color[2], 255]);
            }
        }
        // The ruler, fixed to the desktop.
        let below = (floor - top) as usize + 2;
        let first = ((camera_x + middle - CLOSE.0 / 2.0) / 5.0).floor() as i64;
        for k in first..first + (CLOSE.0 / 5.0) as i64 + 2 {
            let x = ((k as f32 * 5.0 - camera_x - middle + CLOSE.0 / 2.0) * s).round() as i64;
            let long = if k % 4 == 0 { 12 } else { 5 };
            for dy in 0..long {
                for dx in 0..2 {
                    let (px, py) = (x + dx, (below + dy) as i64);
                    if px >= 0 && (px as usize) < w && (py as usize) < h {
                        rgba[(py as usize * w + px as usize) * 4..][..3]
                            .copy_from_slice(&[0x8A, 0x84, 0x7A]);
                    }
                }
            }
        }
        write_png(path, w as u32, h as u32, &rgba).expect("closeup png");
    }

    /// The floor and what is under it, with its ticks.
    fn ground(&mut self, look: &Look, camera: Vec2) {
        let floor_y = STAGE.1 - FLOOR + camera.y;
        self.fill(0.0, floor_y, STAGE.0, STAGE.1, look.backdrop);
        self.fill(0.0, floor_y, STAGE.0, floor_y + 1.0, look.floor);
        let step = 40.0;
        let first = (camera.x / step).floor() * step;
        let mut x = first;
        while x < camera.x + STAGE.0 + step {
            let sx = x - camera.x;
            self.fill(sx - 1.0, floor_y + 7.0, sx + 1.0, floor_y + 9.0, look.tick);
            x += step;
        }
    }

    /// Blends the window's straight RGBA (2x) with its bottom-left corner at
    /// `corner` (stage points, y up from the stage's bottom).
    fn blend(&mut self, rgba: &[u8], size: (usize, usize), corner: Vec2) {
        let s = scale() as f32;
        let left = (corner.x * s).round() as i64;
        let top = ((STAGE.1 - corner.y) * s).round() as i64 - size.1 as i64;
        for y in 0..size.1 {
            let sy = top + y as i64;
            if sy < 0 || sy >= self.height as i64 {
                continue;
            }
            for x in 0..size.0 {
                let sx = left + x as i64;
                if sx < 0 || sx >= self.width as i64 {
                    continue;
                }
                let px = &rgba[(y * size.0 + x) * 4..][..4];
                let a = u32::from(px[3]);
                if a == 0 {
                    continue;
                }
                let o = (sy as usize * self.width + sx as usize) * 3;
                for (dst, src) in self.rgb[o..o + 3].iter_mut().zip(px) {
                    let under = u32::from(*dst);
                    *dst = ((u32::from(*src) * a + under * (255 - a) + 127) / 255) as u8;
                }
            }
        }
    }
}

/// Keeps the creature's window on the stage: the camera moves only when it
/// would leave (a dead zone), so the floor's ticks show the travel.
fn follow(camera: &mut Vec2, position: Vec2, window: Vec2) {
    let left = position.x - camera.x;
    if left < MARGIN_X {
        camera.x = position.x - MARGIN_X;
    } else if left > STAGE.0 - MARGIN_X {
        camera.x = position.x - (STAGE.0 - MARGIN_X);
    }
    let room = STAGE.1 - FLOOR - MARGIN_TOP;
    let top = position.y + window.y - camera.y;
    if top > room {
        camera.y = position.y + window.y - room;
    } else if camera.y > 0.0 && top < room - 40.0 {
        camera.y = (position.y + window.y - (room - 40.0)).max(0.0);
    }
}

fn encoder(ffmpeg: &str, label: &Path, out: &Path) -> Child {
    Command::new(ffmpeg)
        .args([
            "-y",
            "-loglevel",
            "error",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-s",
        ])
        .arg(format!(
            "{}x{}",
            STAGE.0 as u32 * scale(),
            STAGE.1 as u32 * scale()
        ))
        .args(reel::input_rate(fps() as u32))
        .args(["-i", "-", "-i"])
        .arg(label)
        .args([
            "-filter_complex",
            "[0][1]overlay=0:0",
            "-c:v",
            "libx264",
            "-preset",
            "slow",
            "-crf",
            "17",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
        ])
        .arg(out)
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg")
}

fn label(path: &Path, text: &str, color: &str) {
    // Drawn by CoreText: an ImageMagick without FreeType cannot draw text.
    let (w, h) = (STAGE.0 as u32 * scale(), STAGE.1 as u32 * scale());
    let drawn = Command::new("swift")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/reel/label.swift"))
        .arg(path)
        .args([text, color, &w.to_string(), &h.to_string()])
        .status()
        .is_ok_and(|status| status.success());
    if !drawn {
        eprintln!("jelly_reel: no label for {text} (swift could not draw it)");
        write_png(path, w, h, &vec![0; (w * h * 4) as usize]).expect("a clear label");
    }
}

/// The macOS arrow, drawn by ImageMagick at 2x: straight RGBA, its size.
fn cursor(path: &Path) -> (Vec<u8>, (usize, usize)) {
    let status = Command::new("magick")
        .args([
            "-size",
            "30x42",
            "xc:none",
            "-fill",
            "black",
            "-stroke",
            "white",
            "-strokewidth",
            "2.5",
            "-draw",
            "polygon 3,3 3,33 10,26 15.5,38 20.5,35.5 15,24.5 25,24.5",
        ])
        .arg(format!("PNG32:{}", path.display()))
        .status()
        .expect("magick");
    assert!(status.success(), "magick failed for the cursor");
    let decoder = png::Decoder::new(std::io::BufReader::new(
        std::fs::File::open(path).expect("the cursor"),
    ));
    let mut reader = decoder.read_info().expect("the cursor's header");
    let mut rgba = vec![0; reader.output_buffer_size().expect("its size")];
    let info = reader.next_frame(&mut rgba).expect("the cursor's pixels");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    (rgba, (info.width as usize, info.height as usize))
}

fn main() {
    let mut positional = Vec::new();
    let (mut pixels, mut size_setting) = (2u32, 1.0f32);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--scale" => pixels = args.next().and_then(|v| v.parse().ok()).expect("--scale N"),
            "--size" => size_setting = args.next().and_then(|v| v.parse().ok()).expect("--size F"),
            "--closeup" => {
                CLOSEUP.set(true).expect("once");
            }
            "--fps" => {
                let n = reel::fps_option(args.next().as_deref()).unwrap_or_else(|e| panic!("{e}"));
                FPS.set(n).expect("one frame rate");
            }
            "--track" => {
                TRACK.set(true).expect("once");
            }
            "--variant" => {
                let n = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .expect("--variant N");
                VARIANT.set(n).expect("one variant");
            }
            "--seconds" => {
                let n = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .expect("--seconds S");
                SECONDS.set(n).expect("one length");
            }
            "--kind" => {
                let id = args.next().expect("--kind <id>");
                let found = kind::of(&id).unwrap_or_else(|| panic!("no kind {id}"));
                KIND.set(found).expect("one kind");
            }
            _ => positional.push(arg),
        }
    }
    OPTIONS
        .set((pixels, size_setting))
        .expect("options set once");
    let mut positional = positional.into_iter();
    let out = PathBuf::from(
        positional
            .next()
            .unwrap_or_else(|| "target/jelly_reel".into()),
    );
    let only: Option<String> = positional.next();
    let ffmpeg = wibble::env::var("FFMPEG").unwrap_or_else(|| "ffmpeg".into());
    let path = if kind().id == JELLY.id {
        PathBuf::from(DEV_PATH)
    } else {
        kind().dev_path()
    };
    let asset = CreatureAsset::load(&path).expect("the built creature (run from the repo root)");
    let lengths = Animator::new(&asset)
        .idle_scenes()
        .into_iter()
        .map(|clip| (clip, asset.clip(clip.name()).map_or(3.0, |c| c.duration)))
        .collect();
    SCENES.set(lengths).expect("scenes once");
    let footprint = kind().footprint(f64::from(size()));
    let window = Vec2::new(footprint.window.x as f32, footprint.window.y as f32);
    // What is drawn: the window and its pad under the ground, as on screen.
    let canvas = Vec2::new(footprint.canvas().x as f32, footprint.canvas().y as f32);
    let pad = Vec2::new(0.0, footprint.pad as f32);
    let origin = Vec2::new(footprint.origin.x as f32, footprint.origin.y as f32);
    let (w, h) = (
        (canvas.x as u32 * scale()) as usize,
        (canvas.y as u32 * scale()) as usize,
    );
    let offscreen = Offscreen::new(w as u32, h as u32).expect("Metal");
    // A toy's own window, as the app makes it.
    let ppm = footprint.points_per_meter as f32;
    let toy_size = Vec2::new(
        (TOY_WINDOW.0 * f64::from(ppm)).round() as f32,
        ((TOY_WINDOW.1 + TOY_PAD) * f64::from(ppm)).round() as f32,
    );
    let toy_pad = (TOY_PAD * f64::from(ppm)).round() as f32;
    let toy_pixels = (
        (toy_size.x as u32 * scale()) as usize,
        (toy_size.y as u32 * scale()) as usize,
    );
    let toy_offscreen = Offscreen::new(toy_pixels.0 as u32, toy_pixels.1 as u32).expect("Metal");
    let made = Instant::now();
    let base = Renderer::new(offscreen.device(), &asset).expect("renderer");
    let compile_ms = made.elapsed().as_secs_f64() * 1000.0;
    std::fs::create_dir_all(out.join("labels")).expect("labels");
    let (arrow, arrow_size) = cursor(&out.join("labels").join("cursor.png"));
    let mut report = Vec::new();
    for shot in shots().into_iter().filter(|s| {
        only.as_deref()
            .is_none_or(|o| o.split(',').any(|o| o == s.name))
    }) {
        let started = Instant::now();
        let frames_dir = out.join("frames").join(shot.name);
        std::fs::create_dir_all(&frames_dir).expect("frames folder");
        let track = TRACK.get().copied().unwrap_or(false);
        let dark_dir = out.join("frames-dark").join(shot.name);
        let mut places = String::from("t,x,y,pointer_x,pointer_y\n");
        if track {
            std::fs::create_dir_all(&dark_dir).expect("dark frames folder");
        }
        let made = Instant::now();
        let mut animator = Animator::new(&asset);
        let animator_ms = made.elapsed().as_secs_f64() * 1000.0;
        let mut renderers = [base.share(), base.share()];
        for renderer in &mut renderers {
            renderer.set_offset(pad);
        }
        let mut encoders = Vec::new();
        for (look, theme) in [(LIGHT, "light"), (DARK, "dark")] {
            let dir = out.join(theme);
            std::fs::create_dir_all(&dir).expect("theme folder");
            let label_path = out
                .join("labels")
                .join(format!("{}_{theme}.png", shot.name));
            std::fs::create_dir_all(label_path.parent().unwrap()).expect("labels");
            label(&label_path, &title(&shot), look.label);
            encoders.push(encoder(
                &ffmpeg,
                &label_path,
                &dir.join(format!("{}.mp4", shot.name)),
            ));
        }
        let mut scene = CreatureScene::default();
        let mut extra = Extra {
            palette: variant(VARIANT.get().copied().unwrap_or(0)),
            wall: None,
            ceiling: None,
            scene: None,
        };
        let mut scene_on = None;
        let mut recolor: Option<(Palette, f32)> = None;
        let mut camera = Vec2::new(-(STAGE.0 / 2.0), 0.0);
        // A live shot: the jelly on a screen 1400 pt wide, its toys in windows
        // of their own (each its own renderer: particles, pops).
        let world = World::for_area(0.0, 1400.0, 900.0, &footprint);
        let mut creature = Creature::new(650.0, footprint, kind().temperament, 11);
        creature.set_toys(kind().toys);
        creature.set_own_play(kind().own_play());
        let mut pointer = Pointer::default();
        if let Some(live) = shot.live {
            (live.start)(&mut creature, &world);
            camera.x = creature.scene(Attention::default()).position.x - STAGE.0 / 2.0;
        }
        let mut toy_renderers: Vec<[Renderer; 2]> = (0..2)
            .map(|_| {
                let mut pair = [base.share(), base.share()];
                for r in &mut pair {
                    r.set_offset(Vec2::new(0.0, toy_pad));
                }
                pair
            })
            .collect();
        let closeup = CLOSEUP.get().copied().unwrap_or(false);
        let close_dir = out.join("closeup").join(shot.name);
        let mut feet_track =
            String::from("t,activity,left_x,left_y,right_x,right_y,jerk,jerk_joint,clip,overlay\n");
        // Every joint's place (window points) the two frames before: the
        // largest second difference is a pop.
        let mut joints_before: [Vec<Vec2>; 2] = [Vec::new(), Vec::new()];
        if closeup {
            std::fs::create_dir_all(&close_dir).expect("closeup folder");
        }
        let feet = ["foot_L", "foot_R"].map(|name| asset.skeleton.find(name));
        let mut last_position = Vec2::ZERO;
        let mut last_activity = SceneActivity::Idle;
        let (mut update_us, mut gpu_ms) = (Vec::new(), Vec::new());
        // Frames where it touches its window's left, right or top edge (cut
        // off by it on the desktop).
        let mut edges = [0usize; 3];
        let frames = (SECONDS.get().copied().unwrap_or(shot.seconds) * fps()).round() as usize;
        for index in 0..frames {
            let t = index as f32 * dt();
            // The behaviour's scene, from the script.
            let mut next = CreatureScene {
                tick: scene.tick + 1,
                size: size(),
                ..CreatureScene::default()
            };
            let before = extra.palette;
            (shot.at)(t, &mut next, &mut extra);
            if extra.scene != scene_on {
                if let Some(clip) = extra.scene {
                    animator.play_scene(clip);
                }
                scene_on = extra.scene;
            }
            if let Some(live) = shot.live {
                (live.each)(t, &mut creature, &mut pointer);
                if let Some(at) = pointer.at {
                    creature.see_pointer(Some(DVec2::new(f64::from(at.x), f64::from(at.y))));
                }
                creature.tick(f64::from(dt()), &world, Attention::default());
                next = creature.scene(Attention::default());
            }
            next.velocity = if shot.live.is_some() {
                next.velocity
            } else if index == 0 {
                Vec2::ZERO
            } else {
                (next.position - last_position) / dt()
            };
            next.activity_time = if shot.live.is_some() {
                next.activity_time
            } else if next.activity == last_activity {
                scene.activity_time + dt()
            } else {
                0.0
            };
            last_position = next.position;
            last_activity = next.activity;
            scene = next;
            if extra.palette != before {
                recolor = Some((before, t));
                animator.recolor();
            }
            let wipe = recolor.and_then(|(from, start)| {
                let progress =
                    ((t - start - RECOLOR_WIPE_START) / RECOLOR_WIPE_SECONDS * WIPE_END).max(0.0);
                (progress < WIPE_END).then_some(Recolor { from, progress })
            });
            let clock = Instant::now();
            let frame = animator.update(dt(), &scene);
            update_us.push(clock.elapsed().as_secs_f64() * 1e6);
            if closeup {
                let world = frame.pose.world(&asset.skeleton);
                let at = |joint: Option<usize>| {
                    joint.map_or(Vec2::ZERO, |j| {
                        let p = frame.model.transform_point3(world[j].w_axis.truncate());
                        scene.position - origin + Vec2::new(p.x, p.y)
                    })
                };
                let (left, right) = (at(feet[0]), at(feet[1]));
                let joints: Vec<Vec2> = world
                    .iter()
                    .map(|m| {
                        let p = frame.model.transform_point3(m.w_axis.truncate());
                        Vec2::new(p.x, p.y)
                    })
                    .collect();
                let (mut jerk, mut which) = (0.0f32, 0usize);
                if joints_before[1].len() == joints.len() {
                    for (j, p) in joints.iter().enumerate() {
                        // The data bones carry values, not places.
                        if asset.skeleton.joints[j].name.starts_with("ctrl_") {
                            continue;
                        }
                        let d = (*p - 2.0 * joints_before[0][j] + joints_before[1][j]).length();
                        if d > jerk {
                            (jerk, which) = (d, j);
                        }
                    }
                }
                joints_before.swap(0, 1);
                joints_before[0] = joints;
                let (clip, overlay) = animator.clips();
                let name = |c: Option<ClipId>| c.map_or(String::new(), |c| format!("{c:?}"));
                feet_track.push_str(&format!(
                    "{t:.4},{:?},{:.2},{:.2},{:.2},{:.2},{jerk:.2},{},{},{}\n",
                    scene.activity,
                    left.x,
                    left.y,
                    right.x,
                    right.y,
                    asset.skeleton.joints[which].name,
                    name(clip),
                    name(overlay)
                ));
            }
            follow(&mut camera, scene.position, window);
            if track {
                let place = scene.position - origin - pad;
                let tip = scene
                    .pointer
                    .map(|p| scene.position + p)
                    .map_or(String::from(","), |p| format!("{:.2},{:.2}", p.x, p.y));
                places.push_str(&format!("{t:.4},{:.2},{:.2},{tip}\n", place.x, place.y));
            }
            let corner = scene.position - origin - pad - camera + Vec2::new(0.0, FLOOR);
            for (i, (look, theme)) in [(LIGHT, Theme::Light), (DARK, Theme::Dark)]
                .into_iter()
                .enumerate()
            {
                let settings = RenderSettings {
                    theme,
                    quality: Quality::Balanced,
                    size: size(),
                    time: t + 2.0,
                    palette: extra.palette,
                    recolor: wipe,
                };
                let rendered = offscreen
                    .render(&mut renderers[i], &frame, &settings, true)
                    .expect("render");
                gpu_ms.push(rendered.gpu_ms);
                if i == 0 {
                    for (k, touched) in edge_touch(w, h, &rendered.rgba).into_iter().enumerate() {
                        edges[k] += usize::from(touched);
                    }
                    write_png(
                        &frames_dir.join(format!("{:04}.png", index + 1)),
                        w as u32,
                        h as u32,
                        &rendered.rgba,
                    )
                    .expect("png");
                } else if track {
                    write_png(
                        &dark_dir.join(format!("{:04}.png", index + 1)),
                        w as u32,
                        h as u32,
                        &rendered.rgba,
                    )
                    .expect("png");
                }
                let mut stage = Stage::new(&look);
                stage.backdrop(&look, camera, &extra);
                // The toys out of its hands, in their windows, behind it.
                if shot.live.is_some() {
                    for view in creature.props().into_iter().filter(|v| !v.held) {
                        let slot = usize::from(matches!(view.kind, ToyKind::Foam { .. }));
                        let toy = toy_frame(
                            vec![view.pose(f64::from(ppm))],
                            Mat4::from_translation(Vec3::new(toy_size.x / 2.0, 0.0, 0.0))
                                * Mat4::from_scale(Vec3::splat(ppm)),
                        );
                        let drawn = toy_offscreen
                            .render_toys(&mut toy_renderers[slot][i], &toy, &settings, toy_size)
                            .expect("toy render");
                        let corner = Vec2::new(
                            view.x as f32 - toy_size.x / 2.0 - camera.x,
                            FLOOR - toy_pad - camera.y,
                        );
                        stage.blend(&drawn.rgba, toy_pixels, corner);
                    }
                }
                stage.blend(&rendered.rgba, (w, h), corner);
                if scene.activity == SceneActivity::Hiding {
                    // Cut at the floor, as the app cuts its window.
                    stage.ground(&look, camera);
                }
                // The pointer the scene follows, its tip where it points.
                let shown = if shot.live.is_some() {
                    pointer.at.map(|at| at - scene.position)
                } else {
                    scene.pointer
                };
                if let Some(pointer) = shown {
                    let tip = scene.position + pointer - camera + Vec2::new(0.0, FLOOR);
                    let tall = arrow_size.1 as f32 / scale() as f32;
                    stage.blend(&arrow, arrow_size, tip + Vec2::new(-1.5, 1.5 - tall));
                }
                if closeup && i == 0 {
                    stage.closeup(
                        &close_dir.join(format!("{:04}.png", index + 1)),
                        scene.position.x - camera.x,
                        camera.x,
                        &look,
                    );
                }
                encoders[i]
                    .stdin
                    .as_mut()
                    .expect("ffmpeg's input")
                    .write_all(&stage.rgb)
                    .expect("ffmpeg takes the frame");
            }
        }
        for mut child in encoders {
            drop(child.stdin.take());
            assert!(child.wait().expect("ffmpeg").success(), "ffmpeg failed");
        }
        if track {
            std::fs::create_dir_all(out.join("track")).expect("track folder");
            std::fs::write(
                out.join("track").join(format!("{}.csv", shot.name)),
                &places,
            )
            .expect("the frames' places");
        }
        if closeup {
            std::fs::create_dir_all(out.join("feet")).expect("feet folder");
            std::fs::write(
                out.join("feet").join(format!("{}.csv", shot.name)),
                &feet_track,
            )
            .expect("the feet's track");
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
        let max = |v: &[f64]| v.iter().cloned().fold(0.0, f64::max);
        println!(
            "{:10} {frames:4} frames  update {:6.1} us (max {:6.1})  gpu {:5.2} ms (max {:5.2})  {:5.1} s  edges L {} R {} T {}",
            shot.name,
            mean(&update_us),
            max(&update_us),
            mean(&gpu_ms),
            max(&gpu_ms),
            started.elapsed().as_secs_f64(),
            edges[0],
            edges[1],
            edges[2]
        );
        report.push(format!(
            "{{\"shot\":\"{}\",\"frames\":{frames},\"animator_new_ms\":{animator_ms:.2},\"update_us_mean\":{:.1},\"update_us_max\":{:.1},\"gpu_ms_mean\":{:.3},\"gpu_ms_max\":{:.3},\"edge_frames\":[{},{},{}]}}",
            shot.name,
            mean(&update_us),
            max(&update_us),
            mean(&gpu_ms),
            max(&gpu_ms),
            edges[0],
            edges[1],
            edges[2]
        ));
    }
    std::fs::write(
        out.join("reel.json"),
        format!(
            "{{\"shader_compile_ms\":{compile_ms:.1},\"fps\":{},\"shots\":[\n{}\n]}}\n",
            fps() as u32,
            report.join(",\n")
        ),
    )
    .expect("the report");
}

/// Whether a frame's creature touches its window's left, right and top
/// edges: an opaque pixel in the outermost two columns or rows.
fn edge_touch(w: usize, h: usize, rgba: &[u8]) -> [bool; 3] {
    let alpha = |x: usize, y: usize| rgba[(y * w + x) * 4 + 3] > 80;
    let column = |x: usize| (0..h).any(|y| alpha(x, y));
    let row = |y: usize| (0..w).any(|x| alpha(x, y));
    if w < 2 || h < 2 {
        return [false; 3];
    }
    [
        column(0) || column(1),
        column(w - 1) || column(w - 2),
        row(0) || row(1),
    ]
}
