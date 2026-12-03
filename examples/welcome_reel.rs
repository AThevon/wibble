//! The welcome's peeks and the arrival after it, through the creature's
//! real pipeline: the behaviour (`Creature`: backstage, `peek_from`,
//! `enter`), the `Animator` and the Metal `Renderer`, offscreen, on a
//! whole desktop at its size (1440 x 900 points, a menu bar, a Dock) with
//! the welcome's window figured as a pale card in its place. While part of
//! the creature is past an edge its window is cut there as the app cuts it
//! (`app::hiding::cut_at`): nothing over the Dock, the menu bar or past a
//! side.
//!
//! `cargo run --release --example welcome_reel -- <out dir> [--kind caillou] [--scale 2] [--fps 60]`
//! (`--fps`: frames a second rendered and encoded, 30 by default)
//! writes, for each sequence and theme (light, dark):
//! - `<seq>-<theme>.png`: close-ups round the creature at moments of it;
//! - `<seq>-screen-<theme>.png`: the whole desktop at those moments, half size;
//! - `<seq>-<theme>.mp4` with `WIBBLE_FFMPEG` (or `ffmpeg` on the PATH),
//!   the whole desktop at 1440 x 900.
//!
//! The sequences: `peeks` (one peek at each edge in turn: the bottom, the
//! right, the top beside the window, the left), `arrive` (the window
//! closes toward its spot, the kind's entrance, its bubble figured) and
//! `fade` (both with Reduce Motion).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use glam::Vec2;
use wibble::behavior::{
    Attention, Creature, Liveliness, PEEK_SECONDS, World, arrival_of, peek_reach,
};
use wibble::creature::asset::{CreatureAsset, DEV_PATH};
use wibble::creature::footprint::Footprint;
use wibble::creature::palette::PERIWINKLE;
use wibble::creature::scene::HideEdge;
use wibble::motion::Animator;
use wibble::render::{Offscreen, Quality, RenderSettings, Renderer, Theme, reel, write_png};

/// `--fps`: frames a second rendered and encoded (30 by default).
static FPS: std::sync::OnceLock<u32> = std::sync::OnceLock::new();

/// Frames a second of the reel.
fn fps() -> f64 {
    f64::from(FPS.get().copied().unwrap_or(reel::DEFAULT_FPS))
}
/// The display, points, and its menu bar and Dock.
const SCREEN: (f32, f32) = (1440.0, 900.0);
const MENU_BAR: f32 = 25.0;
const DOCK: f32 = 64.0;
/// The welcome's case, as the detail view places it over the creature's
/// head at the bottom middle of this screen (`opening::place`).
const CARD: [f32; 4] = [290.0, 235.0, 860.0, 620.0];
/// A close-up: points round its centre.
const CLOSE: (f32, f32) = (420.0, 300.0);

#[derive(Clone, Copy)]
struct Look {
    desk: [u8; 3],
    menu: [u8; 3],
    dock: [u8; 3],
    card: [u8; 3],
    card_edge: [u8; 3],
    bubble: [u8; 3],
    theme: Theme,
    name: &'static str,
}

const LIGHT: Look = Look {
    desk: [0xD9, 0xD5, 0xCC],
    menu: [0xEE, 0xEC, 0xE7],
    dock: [0xC4, 0xBF, 0xB5],
    card: [0xF7, 0xF4, 0xEE],
    card_edge: [0xB8, 0xB2, 0xA7],
    bubble: [0xFF, 0xFF, 0xFF],
    theme: Theme::Light,
    name: "light",
};
const DARK: Look = Look {
    desk: [0x22, 0x23, 0x29],
    menu: [0x30, 0x31, 0x38],
    dock: [0x2C, 0x2D, 0x34],
    card: [0x33, 0x34, 0x3B],
    card_edge: [0x4A, 0x4B, 0x55],
    bubble: [0x45, 0x46, 0x50],
    theme: Theme::Dark,
    name: "dark",
};

/// The desktop at one moment, `scale` pixels a point, y up from its
/// bottom in points.
struct Desk {
    rgba: Vec<u8>,
    width: usize,
    height: usize,
    scale: f32,
}

impl Desk {
    fn new(look: &Look, scale: f32, card: Option<f32>, bubble: Option<Vec2>) -> Desk {
        let (width, height) = ((SCREEN.0 * scale) as usize, (SCREEN.1 * scale) as usize);
        let mut desk = Desk {
            rgba: [look.desk[0], look.desk[1], look.desk[2], 255].repeat(width * height),
            width,
            height,
            scale,
        };
        desk.fill(0.0, 0.0, SCREEN.0, DOCK, look.dock);
        desk.fill(0.0, SCREEN.1 - MENU_BAR, SCREEN.0, SCREEN.1, look.menu);
        // The case, closing toward its anchor (the creature's head) as
        // `card` goes from 1 to 0.
        if let Some(k) = card.filter(|k| *k > 0.0) {
            let [x, y, w, h] = CARD;
            let anchor = Vec2::new(x + w / 2.0, y - 12.0);
            let (w, h) = (w * k, h * k);
            let x = anchor.x + (x - anchor.x) * k;
            let y = anchor.y + (y - anchor.y) * k;
            desk.rounded(
                x - 1.0,
                y - 1.0,
                w + 2.0,
                h + 2.0,
                26.0 * k + 1.0,
                look.card_edge,
            );
            desk.rounded(x, y, w, h, 26.0 * k, look.card);
        }
        // Its first line, figured: a pebble over its head with a tail.
        if let Some(tip) = bubble {
            let (w, h) = (250.0, 46.0);
            desk.rounded(tip.x - w / 2.0, tip.y + 8.0, w, h, 16.0, look.bubble);
            for i in 0..8 {
                let half = 8.0 - i as f32;
                desk.fill(
                    tip.x - half,
                    tip.y + i as f32,
                    tip.x + half,
                    tip.y + i as f32 + 1.0,
                    look.bubble,
                );
            }
            for line in 0..2 {
                let y = tip.y + 8.0 + 14.0 + line as f32 * 12.0;
                let len = if line == 0 { 190.0 } else { 120.0 };
                desk.fill(tip.x - 95.0, y, tip.x - 95.0 + len, y + 4.0, look.card_edge);
            }
        }
        desk
    }

    fn px(&self, x: f32) -> usize {
        ((x * self.scale).round().max(0.0) as usize).min(self.width)
    }

    fn py(&self, y: f32) -> usize {
        (((SCREEN.1 - y) * self.scale).round().max(0.0) as usize).min(self.height)
    }

    fn fill(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, color: [u8; 3]) {
        let (px0, px1, py0, py1) = (self.px(x0), self.px(x1), self.py(y1), self.py(y0));
        for y in py0..py1 {
            for x in px0..px1 {
                let o = (y * self.width + x) * 4;
                self.rgba[o..o + 3].copy_from_slice(&color);
            }
        }
    }

    fn rounded(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, color: [u8; 3]) {
        let s = self.scale;
        let (px0, px1, py0, py1) = (self.px(x), self.px(x + w), self.py(y + h), self.py(y));
        let r = r.min(w / 2.0).min(h / 2.0) * s;
        let (left, right) = (x * s, (x + w) * s);
        let (top, bottom) = ((SCREEN.1 - y - h) * s, (SCREEN.1 - y) * s);
        for py in py0..py1 {
            for px in px0..px1 {
                let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
                let cx = fx.clamp(left + r, right - r);
                let cy = fy.clamp(top + r, bottom - r);
                let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
                let a = (r - d + 0.5).clamp(0.0, 1.0);
                if a <= 0.0 {
                    continue;
                }
                let o = (py * self.width + px) * 4;
                for (dst, src) in self.rgba[o..o + 3].iter_mut().zip(color) {
                    *dst = (f32::from(src) * a + f32::from(*dst) * (1.0 - a)).round() as u8;
                }
            }
        }
    }

    /// Blends straight RGBA `size` pixels with its bottom-left corner at
    /// `corner` (points), only inside `clip` (points: x0, y0, x1, y1).
    fn blend(&mut self, rgba: &[u8], size: (usize, usize), corner: Vec2, clip: [f32; 4], k: f32) {
        let s = self.scale;
        let left = (corner.x * s).round() as i64;
        let top = ((SCREEN.1 - corner.y) * s).round() as i64 - size.1 as i64;
        let (cx0, cx1) = ((clip[0] * s) as i64, (clip[2] * s) as i64);
        let (cy0, cy1) = (
            ((SCREEN.1 - clip[3]) * s) as i64,
            ((SCREEN.1 - clip[1]) * s) as i64,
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
                let p = &rgba[(y * size.0 + x) * 4..][..4];
                let a = (f32::from(p[3]) * k).round() as u32;
                if a == 0 {
                    continue;
                }
                let o = (sy as usize * self.width + sx as usize) * 4;
                for (dst, src) in self.rgba[o..o + 3].iter_mut().zip(p) {
                    let under = u32::from(*dst);
                    *dst = ((u32::from(*src) * a + under * (255 - a) + 127) / 255) as u8;
                }
            }
        }
    }

    /// The part round `centre` (points), `CLOSE` big, as its own image.
    fn crop(&self, centre: Vec2) -> (Vec<u8>, usize, usize) {
        let x0 = (centre.x - CLOSE.0 / 2.0).clamp(0.0, SCREEN.0 - CLOSE.0);
        let y0 = (centre.y - CLOSE.1 / 2.0).clamp(0.0, SCREEN.1 - CLOSE.1);
        let (px0, py0) = (self.px(x0), self.py(y0 + CLOSE.1));
        let (w, h) = (
            (CLOSE.0 * self.scale) as usize,
            (CLOSE.1 * self.scale) as usize,
        );
        let mut out = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            let o = ((py0 + y) * self.width + px0) * 4;
            out.extend_from_slice(&self.rgba[o..o + w * 4]);
        }
        (out, w, h)
    }

    /// The whole desktop at `1 / n` size.
    fn shrunk(&self, n: usize) -> (Vec<u8>, usize, usize) {
        let (w, h) = (self.width / n, self.height / n);
        let mut out = vec![255u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let mut sum = [0u32; 3];
                for dy in 0..n {
                    for dx in 0..n {
                        let o = ((y * n + dy) * self.width + x * n + dx) * 4;
                        for (total, value) in sum.iter_mut().zip(&self.rgba[o..o + 3]) {
                            *total += u32::from(*value);
                        }
                    }
                }
                let o = (y * w + x) * 4;
                for (dst, total) in out[o..o + 3].iter_mut().zip(sum) {
                    *dst = (total / (n * n) as u32) as u8;
                }
            }
        }
        (out, w, h)
    }

    fn rgb(&self) -> Vec<u8> {
        self.rgba
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect()
    }
}

/// Images side by side, `columns` wide, with a thin gap.
fn sheet(
    frames: &[(Vec<u8>, usize, usize)],
    columns: usize,
    gap_color: [u8; 3],
) -> (Vec<u8>, usize, usize) {
    let (w, h) = (frames[0].1, frames[0].2);
    let gap = 8;
    let rows = frames.len().div_ceil(columns);
    let (width, height) = (
        columns * w + (columns + 1) * gap,
        rows * h + (rows + 1) * gap,
    );
    let mut out = [gap_color[0], gap_color[1], gap_color[2], 255].repeat(width * height);
    for (i, (rgba, _, _)) in frames.iter().enumerate() {
        let (col, row) = (i % columns, i / columns);
        let (x0, y0) = (gap + col * (w + gap), gap + row * (h + gap));
        for y in 0..h {
            let o = ((y0 + y) * width + x0) * 4;
            out[o..o + w * 4].copy_from_slice(&rgba[y * w * 4..(y + 1) * w * 4]);
        }
    }
    (out, width, height)
}

/// What a sequence does at each tick, from its time; it says how far the
/// card is open (1 open, 0 gone).
type Script = dyn Fn(f64, &mut Creature, &World) -> f32;

struct Sequence {
    name: &'static str,
    seconds: f64,
    shots: Vec<f64>,
    reduced: bool,
    script: Box<Script>,
}

/// The tick at `at` seconds.
fn near(t: f64, at: f64) -> bool {
    (t - at).abs() < 0.5 / fps()
}

fn sequences(fp: &Footprint, kind: &'static str) -> Vec<Sequence> {
    let middle = fp.body.center_x();
    let home = f64::from(CARD[0] + CARD[2] / 2.0) - middle;
    const GAP: f64 = 0.9;
    let at = |i: usize| 0.6 + i as f64 * (PEEK_SECONDS + GAP);
    let peeks = vec![
        (HideEdge::Bottom, 1010.0 - middle),
        (HideEdge::Right, 260.0),
        (HideEdge::Top, 150.0 - middle),
        (HideEdge::Left, 420.0),
    ];
    let shot = |i: usize| {
        let t = at(i);
        [t + 0.3, t + 0.75, t + 1.4, t + 2.15]
    };
    let peek_shots: Vec<f64> = (0..4).flat_map(shot).collect();
    let arrival = arrival_of(kind);
    let reach = peek_reach(kind);
    let arrive_at = 0.7;
    let peeks_script = {
        let peeks = peeks.clone();
        move |reduced: bool| {
            let peeks = peeks.clone();
            Box::new(move |t: f64, c: &mut Creature, _w: &World| {
                if t < 1e-6 {
                    c.go_backstage(home, reach, false, reduced);
                }
                for (i, (edge, along)) in peeks.iter().enumerate() {
                    if near(t, at(i)) {
                        c.peek_from(*edge, *along, reduced);
                    }
                }
                1.0f32
            }) as Box<Script>
        }
    };
    let arrive_script = move |reduced: bool| {
        Box::new(move |t: f64, c: &mut Creature, world: &World| {
            if t < 1e-6 {
                c.go_backstage(home, reach, false, reduced);
            }
            if near(t, arrive_at) {
                c.enter(home, arrival, world, reduced);
            }
            // The window goes back toward its spot as it closes.
            let k = ((t - arrive_at + 0.35) / 0.35).clamp(0.0, 1.0);
            1.0 - k as f32
        }) as Box<Script>
    };
    let travel_end = 7.0;
    vec![
        Sequence {
            name: "peeks",
            seconds: at(4) + 0.4,
            shots: peek_shots,
            reduced: false,
            script: peeks_script(false),
        },
        Sequence {
            name: "arrive",
            seconds: travel_end + 2.0,
            shots: (0..16).map(|i| 0.5 + i as f64 * 0.42).collect(),
            reduced: false,
            script: arrive_script(false),
        },
        Sequence {
            name: "fade",
            seconds: 6.2,
            shots: vec![0.7, 0.85, 1.2, 2.0, 2.9, 3.05, 3.3, 3.8],
            reduced: true,
            script: Box::new(move |t, c, world| {
                if t < 1e-6 {
                    c.go_backstage(home, reach, false, true);
                }
                if near(t, 0.6) {
                    c.peek_from(HideEdge::Bottom, 1010.0 - middle, true);
                }
                if near(t, 3.6) {
                    c.enter(home, arrival, world, true);
                }
                let k = ((t - 3.6 + 0.35) / 0.35).clamp(0.0, 1.0);
                1.0 - k as f32
            }),
        },
    ]
}

fn encoder(ffmpeg: &str, size: (usize, usize), out: &Path) -> std::process::Child {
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
        .arg(format!("{}x{}", size.0, size.1))
        .args(reel::input_rate(fps() as u32))
        .args(["-i", "-", "-vf", "scale=1440:900:flags=lanczos"])
        .args([
            "-c:v",
            "libx264",
            "-preset",
            "medium",
            "-crf",
            "18",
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

fn main() {
    let mut out = PathBuf::from("target/welcome-reel");
    let mut scale = 2.0f32;
    let mut kind = &wibble::creature::kind::JELLY;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--scale" => scale = args.next().and_then(|v| v.parse().ok()).expect("--scale N"),
            "--fps" => {
                let n = reel::fps_option(args.next().as_deref()).unwrap_or_else(|e| panic!("{e}"));
                FPS.set(n).expect("one frame rate");
            }
            "--kind" => {
                let id = args.next().expect("--kind <id>");
                kind = wibble::creature::kind::of(&id).unwrap_or_else(|| panic!("no kind {id}"));
            }
            other => out = PathBuf::from(other),
        }
    }
    std::fs::create_dir_all(&out).expect("the output folder");
    let jelly = kind.id == wibble::creature::kind::JELLY.id;
    let path = if jelly {
        PathBuf::from(DEV_PATH)
    } else {
        kind.dev_path()
    };
    let palette = if jelly {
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
    let world = World::for_area(
        0.0,
        f64::from(SCREEN.0),
        f64::from(SCREEN.1 - MENU_BAR - DOCK),
        &footprint,
    );
    let ffmpeg = wibble::env::var("FFMPEG").unwrap_or_else(|| "ffmpeg".into());
    let chat = Vec2::new(footprint.chat.x as f32, footprint.chat.y as f32);

    for sequence in sequences(&footprint, kind.id) {
        let mut creature = Creature::new(400.0, footprint, kind.temperament, 7);
        creature.set_liveliness(Liveliness::Calm);
        creature.set_reduced_motion(sequence.reduced);
        let mut animator = Animator::new(&asset);
        let mut renderers = [base.share(), base.share()];
        for renderer in &mut renderers {
            renderer.set_offset(pad);
        }
        let looks = [LIGHT, DARK];
        let size = ((SCREEN.0 * scale) as usize, (SCREEN.1 * scale) as usize);
        let mut videos: Vec<_> = looks
            .iter()
            .map(|look| {
                let path = out.join(format!("{}-{}.mp4", sequence.name, look.name));
                (encoder(&ffmpeg, size, &path), path)
            })
            .collect();
        let mut close: [Vec<(Vec<u8>, usize, usize)>; 2] = [Vec::new(), Vec::new()];
        let mut whole: [Vec<(Vec<u8>, usize, usize)>; 2] = [Vec::new(), Vec::new()];
        let mut next_shot = 0;
        let mut bubble_until = None;
        let ticks = (sequence.seconds * fps()).round() as usize;
        for index in 0..ticks {
            let t = index as f64 / fps();
            let card = (sequence.script)(t, &mut creature, &world);
            creature.tick(1.0 / fps(), &world, Attention::default());
            if creature.just_arrived() && !sequence.reduced {
                bubble_until = Some(t + 2.5);
            }
            let scene = creature.scene(Attention::default());
            let frame = animator.update((1.0 / fps()) as f32, &scene);
            let corner = scene.position - origin - pad + Vec2::new(0.0, DOCK);
            // Its window never goes over the menu bar; cut at an edge, it
            // stops there (the sides are the screen's).
            let mut clip = [0.0, 0.0, SCREEN.0, SCREEN.1 - MENU_BAR];
            if creature.cut_edge() == Some(HideEdge::Bottom) {
                clip[1] = DOCK;
            }
            let opacity = creature.opacity() as f32;
            let head = corner + pad + chat;
            let bubble = bubble_until
                .filter(|until| t < *until)
                .map(|_| head + Vec2::new(0.0, 6.0));
            let shoot = next_shot < sequence.shots.len() && t + 1e-6 >= sequence.shots[next_shot];
            if shoot {
                next_shot += 1;
            }
            for (i, look) in looks.iter().enumerate() {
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
                let mut desk = Desk::new(look, scale, Some(card), bubble);
                if opacity > 0.0 {
                    desk.blend(&rendered.rgba, (w, h), corner, clip, opacity);
                }
                videos[i]
                    .0
                    .stdin
                    .as_mut()
                    .expect("ffmpeg's input")
                    .write_all(&desk.rgb())
                    .expect("ffmpeg takes the frame");
                if shoot {
                    let centre = Vec2::new(
                        (corner.x + pad.x + origin.x).clamp(0.0, SCREEN.0),
                        (corner.y + pad.y + 60.0).clamp(0.0, SCREEN.1),
                    );
                    close[i].push(desk.crop(centre));
                    whole[i].push(desk.shrunk(2 * scale as usize));
                }
            }
        }
        for (child, path) in videos.iter_mut() {
            drop(child.stdin.take());
            assert!(child.wait().expect("ffmpeg").success(), "ffmpeg failed");
            println!("{}", path.display());
        }
        for (i, look) in looks.iter().enumerate() {
            for (frames, suffix, columns) in [(&close[i], "", 4), (&whole[i], "-screen", 4)] {
                if frames.is_empty() {
                    continue;
                }
                let (rgba, width, height) = sheet(frames, columns, look.menu);
                let path = out.join(format!("{}{suffix}-{}.png", sequence.name, look.name));
                write_png(&path, width as u32, height as u32, &rgba).expect("png");
                println!("{}", path.display());
            }
        }
    }
}
