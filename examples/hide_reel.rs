//! Contact sheets of the creature's antics and of its hiding, through its
//! real pipeline: the behaviour (`Creature`), the `Animator` and the Metal
//! `Renderer`, offscreen, composited on a small stage that stands for a
//! screen: the floor with a Dock band under it, and a screen edge with the
//! desk past it. While it hides, its window is cut at the edge as the app
//! cuts it (`app::hiding::cut_at`): nothing over the Dock, nothing past the
//! side. The pointer is a small ring.
//!
//! `cargo run --release --example hide_reel -- <out dir> [--scale 1] [--kind caillou]`
//! writes `<out>/<sheet>-<light|dark>.png`: `burrow` (the menu's "Hide for a
//! while": into the floor, the antenna's peek, rising to the pointer, the
//! jump back and the ta-da), `edge` (dropped past the right edge: the dive,
//! the peek round the edge, back), `fade` (the same with Reduce Motion) and
//! `antics` (every antic at its middle).

use std::path::PathBuf;

use glam::{DVec2, Vec2};
use wibble::behavior::{Attention, Creature, Liveliness, World};
use wibble::creature::asset::{CreatureAsset, DEV_PATH};
use wibble::creature::footprint::Footprint;
use wibble::creature::palette::PERIWINKLE;
use wibble::creature::scene::{Antic, HideEdge};
use wibble::motion::Animator;
use wibble::render::{Offscreen, Quality, RenderSettings, Renderer, Theme, write_png};

const FPS: f64 = 30.0;
/// The stage, points: the floor `FLOOR` up from its bottom.
const STAGE: (f32, f32) = (420.0, 280.0);
const FLOOR: f32 = 54.0;
/// The screen the creature lives on, points.
const SCREEN: (f64, f64) = (1000.0, 800.0);

#[derive(Clone, Copy)]
struct Look {
    backdrop: [u8; 3],
    floor: [u8; 3],
    dock: [u8; 3],
    desk: [u8; 3],
    pointer: [u8; 3],
    theme: Theme,
}

const LIGHT: Look = Look {
    backdrop: [0xEE, 0xEC, 0xE7],
    floor: [0xC9, 0xC4, 0xBA],
    dock: [0xDD, 0xD9, 0xD1],
    desk: [0x9C, 0x97, 0x8E],
    pointer: [0x2A, 0x28, 0x30],
    theme: Theme::Light,
};
const DARK: Look = Look {
    backdrop: [0x1C, 0x1D, 0x22],
    floor: [0x3A, 0x3B, 0x44],
    dock: [0x26, 0x27, 0x2D],
    desk: [0x08, 0x08, 0x0A],
    pointer: [0xF0, 0xEE, 0xF4],
    theme: Theme::Dark,
};

/// One frame of a sheet: the stage at that moment.
struct Stage {
    rgba: Vec<u8>,
    width: usize,
    height: usize,
    scale: f32,
}

impl Stage {
    fn new(look: &Look, scale: f32, right_edge: Option<f32>) -> Stage {
        let (width, height) = ((STAGE.0 * scale) as usize, (STAGE.1 * scale) as usize);
        let mut stage = Stage {
            rgba: [look.backdrop[0], look.backdrop[1], look.backdrop[2], 255]
                .repeat(width * height),
            width,
            height,
            scale,
        };
        stage.fill(0.0, 0.0, STAGE.0, FLOOR, look.dock);
        stage.fill(0.0, FLOOR - 1.0, STAGE.0, FLOOR, look.floor);
        if let Some(edge) = right_edge {
            stage.fill(edge, 0.0, STAGE.0, STAGE.1, look.desk);
        }
        stage
    }

    /// Fills a box given in stage points, y up from the bottom.
    fn fill(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, color: [u8; 3]) {
        let s = self.scale;
        let px = |x: f32| ((x * s).round().max(0.0) as usize).min(self.width);
        let py = |y: f32| (((STAGE.1 - y) * s).round().max(0.0) as usize).min(self.height);
        for y in py(y1)..py(y0) {
            for x in px(x0)..px(x1) {
                let o = (y * self.width + x) * 4;
                self.rgba[o..o + 3].copy_from_slice(&color);
            }
        }
    }

    /// A ring where the pointer is.
    fn ring(&mut self, at: Vec2, color: [u8; 3]) {
        let s = self.scale;
        let (cx, cy) = (at.x * s, (STAGE.1 - at.y) * s);
        let r = 5.0 * s;
        for y in (cy - r - 2.0) as i64..=(cy + r + 2.0) as i64 {
            for x in (cx - r - 2.0) as i64..=(cx + r + 2.0) as i64 {
                if x < 0 || y < 0 || x >= self.width as i64 || y >= self.height as i64 {
                    continue;
                }
                let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
                if (d - r).abs() <= 1.2 * s {
                    let o = (y as usize * self.width + x as usize) * 4;
                    self.rgba[o..o + 3].copy_from_slice(&color);
                }
            }
        }
    }

    /// Blends straight RGBA `size` pixels with its bottom-left corner at
    /// `corner` (stage points), only inside `clip` (stage points:
    /// x0, y0, x1, y1), at `opacity`.
    fn blend(
        &mut self,
        rgba: &[u8],
        size: (usize, usize),
        corner: Vec2,
        clip: [f32; 4],
        opacity: f32,
    ) {
        let s = self.scale;
        let left = (corner.x * s).round() as i64;
        let top = ((STAGE.1 - corner.y) * s).round() as i64 - size.1 as i64;
        let (cx0, cx1) = ((clip[0] * s) as i64, (clip[2] * s) as i64);
        let (cy0, cy1) = (
            ((STAGE.1 - clip[3]) * s) as i64,
            ((STAGE.1 - clip[1]) * s) as i64,
        );
        for y in 0..size.1 {
            let sy = top + y as i64;
            if sy < 0 || sy >= self.height as i64 || sy < cy0 || sy >= cy1 {
                continue;
            }
            for x in 0..size.0 {
                let sx = left + x as i64;
                if sx < 0 || sx >= self.width as i64 || sx < cx0 || sx >= cx1 {
                    continue;
                }
                let px = &rgba[(y * size.0 + x) * 4..][..4];
                let a = (f32::from(px[3]) * opacity).round() as u32;
                if a == 0 {
                    continue;
                }
                let o = (sy as usize * self.width + sx as usize) * 4;
                for (dst, src) in self.rgba[o..o + 3].iter_mut().zip(px) {
                    let under = u32::from(*dst);
                    *dst = ((u32::from(*src) * a + under * (255 - a) + 127) / 255) as u8;
                }
            }
        }
    }
}

/// A sheet: frames side by side, `columns` wide, with a thin gap.
fn sheet(frames: &[Stage], columns: usize, look: &Look) -> (Vec<u8>, usize, usize) {
    let (w, h) = (frames[0].width, frames[0].height);
    let gap = (4.0 * frames[0].scale) as usize;
    let rows = frames.len().div_ceil(columns);
    let (width, height) = (
        columns * w + (columns + 1) * gap,
        rows * h + (rows + 1) * gap,
    );
    let back = [look.floor[0], look.floor[1], look.floor[2], 255];
    let mut out = back.repeat(width * height);
    for (i, frame) in frames.iter().enumerate() {
        let (col, row) = (i % columns, i / columns);
        let (x0, y0) = (gap + col * (w + gap), gap + row * (h + gap));
        for y in 0..h {
            let from = &frame.rgba[y * w * 4..(y + 1) * w * 4];
            let o = ((y0 + y) * width + x0) * 4;
            out[o..o + w * 4].copy_from_slice(from);
        }
    }
    (out, width, height)
}

/// What a sequence does at each tick, from its time.
type Script = dyn Fn(f64, &mut Creature, &World, &mut Option<DVec2>);

struct Sequence {
    name: &'static str,
    start_x: f64,
    seconds: f64,
    /// Seconds at which a frame goes on the sheet.
    shots: Vec<f64>,
    /// The stage's left, screen points.
    camera_x: f64,
    /// The screen's right edge shows on the stage.
    edge: bool,
    reduced: bool,
    script: Box<Script>,
}

fn sequences(footprint: &Footprint) -> Vec<Sequence> {
    let world = World::for_area(0.0, SCREEN.0, SCREEN.1, footprint);
    let right = world.right;
    vec![
        Sequence {
            name: "burrow",
            start_x: 400.0,
            seconds: 10.0,
            shots: vec![
                0.4, 0.75, 0.95, 1.15, 1.35, 1.6, 3.0, 4.6, 6.2, 6.45, 6.65, 6.85, 7.05, 7.3, 7.7,
                8.2,
            ],
            camera_x: 300.0,
            edge: false,
            reduced: false,
            script: Box::new(|t, c, _world, pointer| {
                if (0.45..0.47).contains(&t) {
                    c.hide(HideEdge::Bottom, false);
                }
                // The pointer comes near the peek, then goes.
                *pointer = if (3.5..5.2).contains(&t) {
                    Some(DVec2::new(c.position().x + 130.0, 60.0))
                } else {
                    None
                };
                if (6.0..6.02).contains(&t) {
                    c.come_back();
                }
            }),
        },
        Sequence {
            name: "edge",
            start_x: right - 260.0,
            seconds: 10.0,
            shots: vec![
                0.2, 0.6, 0.9, 1.2, 1.45, 1.7, 2.0, 3.0, 4.5, 6.2, 6.45, 6.7, 6.95, 7.3, 7.8, 8.6,
            ],
            camera_x: SCREEN.0 - 360.0,
            edge: true,
            reduced: false,
            script: Box::new(move |t, c, _world, pointer| {
                // Carried past the right edge, held there, let go.
                let past = right + 70.0;
                if t < 0.02 {
                    c.lift();
                }
                if t < 1.0 {
                    let u = (t / 0.6).min(1.0);
                    let x = right - 260.0 + (past - (right - 260.0)) * u;
                    c.carry_to(x, 90.0);
                } else if (1.0..1.02).contains(&t) {
                    c.let_go();
                }
                *pointer = if t < 1.0 {
                    Some(c.position() + c.footprint().grab)
                } else if (3.8..5.0).contains(&t) {
                    Some(DVec2::new(right - 40.0, 150.0))
                } else {
                    None
                };
                if (6.0..6.02).contains(&t) {
                    c.come_back();
                }
            }),
        },
        Sequence {
            name: "fade",
            start_x: 400.0,
            seconds: 4.0,
            shots: vec![
                0.3, 0.55, 0.65, 0.8, 1.0, 1.4, 2.1, 2.25, 2.4, 2.55, 2.7, 3.2,
            ],
            camera_x: 300.0,
            edge: false,
            reduced: true,
            script: Box::new(|t, c, _world, _pointer| {
                if (0.45..0.47).contains(&t) {
                    c.hide(HideEdge::Bottom, true);
                }
                if (2.0..2.02).contains(&t) {
                    c.come_back();
                }
            }),
        },
    ]
}

fn main() {
    let mut out = PathBuf::from("target/hide-reel");
    let mut scale = 2.0f32;
    let mut kind = &wibble::creature::kind::JELLY;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--scale" => scale = args.next().and_then(|v| v.parse().ok()).expect("--scale N"),
            "--kind" => {
                let id = args.next().expect("--kind <id>");
                kind = wibble::creature::kind::of(&id).unwrap_or_else(|| panic!("no kind {id}"));
            }
            other => out = PathBuf::from(other),
        }
    }
    std::fs::create_dir_all(&out).expect("the output folder");
    let path = if kind.id == wibble::creature::kind::JELLY.id {
        PathBuf::from(DEV_PATH)
    } else {
        kind.dev_path()
    };
    let palette = if kind.id == wibble::creature::kind::JELLY.id {
        PERIWINKLE
    } else {
        kind.variant(0).palette
    };
    let asset = CreatureAsset::load(&path).expect("the built creature (repo root)");
    let footprint = kind.footprint(1.0);
    let canvas = footprint.canvas();
    let (w, h) = (
        (canvas.x as f32 * scale) as usize,
        (canvas.y as f32 * scale) as usize,
    );
    let offscreen = Offscreen::new(w as u32, h as u32).expect("Metal");
    let base = Renderer::new(offscreen.device(), &asset).expect("the renderer");
    let pad = Vec2::new(0.0, footprint.pad as f32);
    let origin = Vec2::new(footprint.origin.x as f32, footprint.origin.y as f32);
    let world = World::for_area(0.0, SCREEN.0, SCREEN.1, &footprint);
    let screen_right = (world.right + footprint.wall_right.x) as f32;

    for sequence in sequences(&footprint) {
        let mut creature = Creature::new(sequence.start_x, footprint, kind.temperament, 5);
        creature.set_liveliness(Liveliness::Calm);
        creature.set_reduced_motion(sequence.reduced);
        let mut animator = Animator::new(&asset);
        let mut renderers = [base.share(), base.share()];
        for renderer in &mut renderers {
            renderer.set_offset(pad);
        }
        let mut sheets: [Vec<Stage>; 2] = [Vec::new(), Vec::new()];
        let ticks = (sequence.seconds * FPS).round() as usize;
        let mut next_shot = 0;
        let mut pointer = None;
        let camera_x = sequence.camera_x as f32;
        for index in 0..ticks {
            let t = index as f64 / FPS;
            (sequence.script)(t, &mut creature, &world, &mut pointer);
            creature.see_pointer(pointer);
            creature.tick(1.0 / FPS, &world, Attention::default());
            let scene = creature.scene(Attention::default());
            let frame = animator.update((1.0 / FPS) as f32, &scene);
            if next_shot >= sequence.shots.len() || t + 1e-6 < sequence.shots[next_shot] {
                continue;
            }
            next_shot += 1;
            let corner =
                scene.position - origin - pad - Vec2::new(camera_x, 0.0) + Vec2::new(0.0, FLOOR);
            // The app's cut while it hides: never under the floor, never past the side.
            let mut clip = [0.0, 0.0, STAGE.0, STAGE.1];
            if let Some((edge, _)) = creature.hiding() {
                match edge {
                    HideEdge::Bottom => clip[1] = FLOOR,
                    HideEdge::Right => clip[2] = screen_right - camera_x,
                    HideEdge::Left | HideEdge::Top => {}
                }
            }
            let opacity = creature.opacity() as f32;
            for (i, look) in [LIGHT, DARK].iter().enumerate() {
                let settings = RenderSettings {
                    theme: look.theme,
                    quality: Quality::Balanced,
                    size: 1.0,
                    time: t as f32 + 2.0,
                    palette,
                    recolor: None,
                };
                let rendered = offscreen
                    .render(&mut renderers[i], &frame, &settings, true)
                    .expect("render");
                let edge = sequence.edge.then_some(screen_right - camera_x);
                let mut stage = Stage::new(look, scale, edge);
                stage.blend(&rendered.rgba, (w, h), corner, clip, opacity);
                if let Some(p) = pointer {
                    let at = Vec2::new(p.x as f32 - camera_x, p.y as f32 + FLOOR);
                    stage.ring(at, look.pointer);
                }
                sheets[i].push(stage);
            }
        }
        for (i, (look, theme)) in [(LIGHT, "light"), (DARK, "dark")].iter().enumerate() {
            let (rgba, width, height) = sheet(&sheets[i], 4, look);
            let path = out.join(format!("{}-{theme}.png", sequence.name));
            write_png(&path, width as u32, height as u32, &rgba).expect("png");
            println!("{}", path.display());
        }
    }

    // Every antic at a few moments of its clip: a row each.
    let mut rows: [Vec<Stage>; 2] = [Vec::new(), Vec::new()];
    for antic in Antic::IDLE.iter().copied().chain([Antic::Tada]) {
        let mut creature = Creature::new(400.0, footprint, kind.temperament, 3);
        let mut animator = Animator::new(&asset);
        let mut renderers = [base.share(), base.share()];
        for renderer in &mut renderers {
            renderer.set_offset(pad);
        }
        let length = antic.seconds();
        let shots = [0.2, 0.4, 0.6, 0.8].map(|f| f * length);
        let ticks = ((length + 0.2) * FPS) as usize;
        let mut next = 0;
        for index in 0..ticks {
            let t = index as f64 / FPS;
            if index == 3 {
                creature.play_antic(antic);
            }
            // The pointer near, for the wave and the slow blink.
            creature.see_pointer(Some(DVec2::new(560.0, 80.0)));
            creature.tick(1.0 / FPS, &world, Attention::default());
            let scene = creature.scene(Attention::default());
            let frame = animator.update((1.0 / FPS) as f32, &scene);
            if next >= shots.len() || t + 1e-6 < shots[next] + 0.1 {
                continue;
            }
            next += 1;
            let corner =
                scene.position - origin - pad - Vec2::new(280.0, 0.0) + Vec2::new(0.0, FLOOR);
            for (i, look) in [LIGHT, DARK].iter().enumerate() {
                let settings = RenderSettings {
                    theme: look.theme,
                    quality: Quality::Balanced,
                    size: 1.0,
                    time: t as f32 + 2.0,
                    palette,
                    recolor: None,
                };
                let rendered = offscreen
                    .render(&mut renderers[i], &frame, &settings, true)
                    .expect("render");
                let mut stage = Stage::new(look, scale, None);
                stage.blend(
                    &rendered.rgba,
                    (w, h),
                    corner,
                    [0.0, 0.0, STAGE.0, STAGE.1],
                    1.0,
                );
                rows[i].push(stage);
            }
        }
    }
    for (i, (look, theme)) in [(LIGHT, "light"), (DARK, "dark")].iter().enumerate() {
        let (rgba, width, height) = sheet(&rows[i], 4, look);
        let path = out.join(format!("antics-{theme}.png"));
        write_png(&path, width as u32, height as u32, &rgba).expect("png");
        println!("{}", path.display());
    }
}
