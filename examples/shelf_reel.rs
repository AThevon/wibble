//! What the creature holds, through its real pipeline: the behaviour, the
//! motion engine and the Metal renderer offscreen, then the sheets and
//! their number drawn over it as its window draws them (`ui::held`), on a
//! small stage. One reel per kind, each kind its own way (docs/animations.md,
//! "Carrying"): a file is brought over it and it gets ready, it is dropped
//! and caught, held a while, five more are brought and caught, held, then
//! the pointer comes for the lot, takes it away, and it is left
//! empty-handed. The pointer is a ring, filled while it drags.
//!
//! `cargo run --release --example shelf_reel -- <out dir> [--scale 2] [--kind caillou|all] [--size 0.5]`
//! writes `<out>/<kind>-<light|dark>.png` (a contact sheet) and, with
//! `WIBBLE_FFMPEG` (or `ffmpeg` on the PATH), `<out>/<kind>-light.mp4` and
//! `<out>/<kind>-dark.mp4`.
//!
//! No file is touched but the ones written: what it holds here is a count.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use glam::{DVec2, Vec2};
use objc2::AllocAnyThread;
use objc2::rc::autoreleasepool;
use objc2_app_kit::{NSBitmapImageRep, NSDeviceRGBColorSpace, NSGraphicsContext};
use wibble::behavior::{Attention, Creature, Liveliness, Picks, PointerPlay, Temperament, World};
use wibble::creature::Reaction;
use wibble::creature::asset::{CreatureAsset, DEV_PATH};
use wibble::creature::footprint::Rect;
use wibble::creature::kind::{JELLY, KINDS, Kind};
use wibble::creature::palette::PERIWINKLE;
use wibble::module::carry::Sheet;
use wibble::render::{Offscreen, Quality, RenderSettings, Renderer, Theme, write_png};
use wibble::ui::creature_view::CreatureStage;
use wibble::ui::design::habitat;
use wibble::ui::held::{self, Anim, Look};

const FPS: f64 = 30.0;
/// The stage, points: the floor `FLOOR` up from its bottom.
const STAGE: (f32, f32) = (360.0, 300.0);
const FLOOR: f32 = 54.0;
const SCREEN: (f64, f64) = (1000.0, 800.0);
const SECONDS: f64 = 12.4;
/// The beats of the reel, seconds: a drag comes over it, one file is
/// dropped, a drag comes again, five are dropped, the pointer comes for the
/// lot, pulls it out, and something takes it.
const OVER_ONE: f64 = 0.7;
const DROP_ONE: f64 = 2.3;
const OVER_MANY: f64 = 4.7;
const DROP_MANY: f64 = 5.6;
const REACH: f64 = 8.6;
const PULL: f64 = 9.0;
const TAKEN: f64 = 9.7;
/// When a frame goes on the sheet: six a row, a row for the wait and the
/// first catch, one for holding it and the wait again, one for the catch of
/// five and holding them, one for the hand-off and its empty hands.
const SHOTS: [f64; 24] = [
    0.5, 1.2, 1.9, 2.4, 2.6, 2.8, 3.1, 3.5, 4.3, 5.0, 5.5, 5.7, 5.9, 6.1, 6.4, 6.9, 7.6, 8.4, 8.9,
    9.3, 9.9, 10.5, 11.1, 12.0,
];

#[derive(Clone, Copy)]
struct Backdrop {
    name: &'static str,
    back: [u8; 3],
    floor: [u8; 3],
    dock: [u8; 3],
    pointer: [u8; 3],
    theme: Theme,
}

const LIGHT: Backdrop = Backdrop {
    name: "light",
    back: [0xEE, 0xEC, 0xE7],
    floor: [0xC9, 0xC4, 0xBA],
    dock: [0xDD, 0xD9, 0xD1],
    pointer: [0x2A, 0x28, 0x30],
    theme: Theme::Light,
};
const DARK: Backdrop = Backdrop {
    name: "dark",
    back: [0x1C, 0x1D, 0x22],
    floor: [0x3A, 0x3B, 0x44],
    dock: [0x26, 0x27, 0x2D],
    pointer: [0xF0, 0xEE, 0xF4],
    theme: Theme::Dark,
};

/// One frame: the stage at that moment, RGBA, rows from the top.
struct Stage {
    rgba: Vec<u8>,
    width: usize,
    height: usize,
    scale: f32,
}

impl Stage {
    fn new(look: &Backdrop, scale: f32) -> Stage {
        let (width, height) = ((STAGE.0 * scale) as usize, (STAGE.1 * scale) as usize);
        let mut stage = Stage {
            rgba: [look.back[0], look.back[1], look.back[2], 255].repeat(width * height),
            width,
            height,
            scale,
        };
        stage.fill(0.0, 0.0, STAGE.0, FLOOR, look.dock);
        stage.fill(0.0, FLOOR - 1.0, STAGE.0, FLOOR, look.floor);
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

    /// A ring where the pointer is, filled while it drags something.
    fn ring(&mut self, at: Vec2, color: [u8; 3], dragging: bool) {
        let s = self.scale;
        let (cx, cy) = (at.x * s, (STAGE.1 - at.y) * s);
        let r = 5.0 * s;
        for y in (cy - r - 2.0) as i64..=(cy + r + 2.0) as i64 {
            for x in (cx - r - 2.0) as i64..=(cx + r + 2.0) as i64 {
                if x < 0 || y < 0 || x >= self.width as i64 || y >= self.height as i64 {
                    continue;
                }
                let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
                if (d - r).abs() <= 1.2 * s || (dragging && d < r * 0.45) {
                    let o = (y as usize * self.width + x as usize) * 4;
                    self.rgba[o..o + 3].copy_from_slice(&color);
                }
            }
        }
    }

    /// Blends `rgba` (`size` pixels, rows from the top) with its
    /// bottom-left corner at `corner` (stage points); `premultiplied` or
    /// straight alpha.
    fn blend(&mut self, rgba: &[u8], size: (usize, usize), corner: Vec2, premultiplied: bool) {
        let s = self.scale;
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
                let o = (sy as usize * self.width + sx as usize) * 4;
                for (dst, src) in self.rgba[o..o + 3].iter_mut().zip(px) {
                    let under = u32::from(*dst) * (255 - a);
                    let over = if premultiplied {
                        u32::from(*src) * 255
                    } else {
                        u32::from(*src) * a
                    };
                    *dst = ((over + under + 127) / 255).min(255) as u8;
                }
            }
        }
    }

    fn rgb(&self) -> Vec<u8> {
        self.rgba
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|px| [px[0], px[1], px[2]])
            .collect()
    }
}

/// A sheet: frames side by side, `columns` wide, with a thin gap.
fn sheet(frames: &[Stage], columns: usize, look: &Backdrop) -> (Vec<u8>, usize, usize) {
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

/// What it holds drawn as `pose` says on a canvas `size` pixels (window
/// points times `scale`), premultiplied RGBA, rows from the top.
fn held_layer(
    look: &Look,
    pose: &held::Pose,
    sheet: (f64, f64),
    size: (usize, usize),
    scale: f64,
    pad: f64,
) -> Vec<u8> {
    autoreleasepool(|_| {
        // SAFETY: no planes are given (AppKit makes them); 8 bits a
        // sample, RGBA, in the device's RGB.
        let rep = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                size.0 as isize,
                size.1 as isize,
                8,
                4,
                true,
                false,
                NSDeviceRGBColorSpace,
                (size.0 * 4) as isize,
                32,
            )
        }
        .expect("a bitmap");
        let context =
            NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep).expect("a context");
        let cg = context.CGContext();
        let c = Some(&*cg);
        objc2_core_graphics::CGContext::scale_ctm(c, scale, scale);
        objc2_core_graphics::CGContext::translate_ctm(c, 0.0, pad);
        // Light paper on both backdrops, as in its window.
        held::draw(&cg, look, pose, sheet, &held::paper_palette());
        context.flushGraphics();
        // SAFETY: the rep holds `size.0 * size.1` RGBA pixels, 4 bytes each,
        // in rows of `size.0 * 4` bytes, as it was made.
        unsafe { std::slice::from_raw_parts(rep.bitmapData(), size.0 * size.1 * 4) }.to_vec()
    })
}

fn encoder(ffmpeg: &str, size: (usize, usize), out: &Path) -> Option<std::process::Child> {
    Command::new(ffmpeg)
        .args(["-y", "-loglevel", "error", "-f", "rawvideo"])
        .args(["-pix_fmt", "rgb24", "-s"])
        .arg(format!("{}x{}", size.0, size.1))
        .args([
            "-r", "30", "-i", "-", "-c:v", "libx264", "-preset", "medium",
        ])
        .args([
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
        .ok()
}

fn reel(kind: &'static Kind, out: &Path, scale: f32, size: f64) {
    let (path, creature_palette) = if kind.id == JELLY.id {
        (PathBuf::from(DEV_PATH), PERIWINKLE)
    } else {
        (kind.dev_path(), kind.variant(0).palette)
    };
    let asset = CreatureAsset::load(&path).expect("the built creature (repo root)");
    habitat::set_current(kind.id);
    let footprint = kind.footprint(size);
    let canvas = footprint.canvas();
    let (w, h) = (
        (canvas.x as f32 * scale) as usize,
        (canvas.y as f32 * scale) as usize,
    );
    let offscreen = Offscreen::new(w as u32, h as u32).expect("Metal");
    let base = Renderer::new(offscreen.device(), &asset).expect("the renderer");
    let pad = Vec2::new(0.0, footprint.pad as f32);
    let origin = Vec2::new(footprint.origin.x as f32, footprint.origin.y as f32);
    // A narrow room, as wide as the stage: it stays in the picture.
    let room = f64::from(STAGE.0) / 2.0 - 30.0;
    let middle = 400.0 + footprint.origin.x;
    let world = World::for_area(middle - room, middle + room, SCREEN.1, &footprint);
    let sheet_size = held::sheet_size(&footprint);

    // For the reel it stays up and stays put: no nap, no stroll, no toy;
    // its fidgets and its antics go on.
    let stays: &'static Temperament = Box::leak(Box::new(Temperament {
        next: Picks {
            stroll: 0.0,
            doze: 0.0,
            dish: 0.0,
            marble: 0.0,
            hiccup: 0.0,
            ..kind.temperament.next
        },
        ..*kind.temperament
    }));
    let mut creature = Creature::new(400.0, footprint, stays, 5);
    creature.set_liveliness(Liveliness::Calm);
    // The reel shows what it does with files: it does not run after the
    // pointer that brings them.
    creature.set_pointer_play(PointerPlay::Off);
    let mut stage = CreatureStage::empty();
    stage.load_path(Some(path), creature_palette);
    let looks = [LIGHT, DARK];
    let mut renderers = [base.share(), base.share()];
    for renderer in &mut renderers {
        renderer.set_offset(pad);
    }
    let camera_x = 400.0 + footprint.origin.x as f32 - STAGE.0 / 2.0;
    let ffmpeg = wibble::env::var("FFMPEG").unwrap_or_else(|| "ffmpeg".into());
    let video_size = ((STAGE.0 * scale) as usize, (STAGE.1 * scale) as usize);
    let video_paths = looks.map(|look| out.join(format!("{}-{}.mp4", kind.id, look.name)));
    let mut videos = [0, 1].map(|i| encoder(&ffmpeg, video_size, &video_paths[i]));

    // What it holds, as the window keeps it.
    let mut count = 0usize;
    let mut anim: Option<Anim> = None;
    let mut at: Option<DVec2> = None;
    let mut side: Option<f64> = None;
    let mut hidden = false;
    let mut offer = 0.0f64;
    let mut sheets: [Vec<Stage>; 2] = [Vec::new(), Vec::new()];
    let mut next_shot = 0;
    let ticks = (SECONDS * FPS).round() as usize;
    for index in 0..ticks {
        let t = index as f64 / FPS;
        let during = |from: f64| (from..from + 1.0 / FPS).contains(&t);
        let body = creature.position();
        // The pointer, window points: it brings files from the upper
        // right, twice, hovering over the creature before it lets go;
        // then it comes for what is held and takes it away to the right.
        let over = DVec2::new(
            footprint.body.center_x() + 0.3 * footprint.body.width,
            footprint.body.top() + 14.0,
        );
        let far = DVec2::new(footprint.window.x + 60.0, 230.0);
        let glide = |from: DVec2, to: DVec2, start: f64, len: f64| {
            let u = ((t - start) / len).clamp(0.0, 1.0);
            from.lerp(to, u * u * (3.0 - 2.0 * u))
        };
        let lot = at.unwrap_or(over);
        let away = lot + DVec2::new(150.0, 60.0);
        let (pointer, dragging) = if t < DROP_ONE {
            (Some(glide(far, over, 0.0, OVER_ONE + 0.1)), true)
        } else if t < DROP_ONE + 0.5 {
            (Some(glide(over, far, DROP_ONE, 0.5)), false)
        } else if (OVER_MANY - 0.7..DROP_MANY).contains(&t) {
            (Some(glide(far, over, OVER_MANY - 0.7, 0.8)), true)
        } else if (DROP_MANY..DROP_MANY + 0.5).contains(&t) {
            (Some(glide(over, far, DROP_MANY, 0.5)), false)
        } else if (REACH - 0.6..PULL).contains(&t) {
            (Some(glide(far, lot, REACH - 0.6, 0.6)), false)
        } else if (PULL..TAKEN).contains(&t) {
            (Some(glide(lot, away, PULL, 0.6)), true)
        } else if (TAKEN..TAKEN + 0.6).contains(&t) {
            (
                Some(glide(away, away + DVec2::new(80.0, 40.0), TAKEN, 0.6)),
                false,
            )
        } else {
            (None, false)
        };
        // As the core does (`app/carry.rs`): it expects what comes over
        // it, catches what is dropped, is left empty-handed.
        if during(OVER_ONE) || during(OVER_MANY) {
            creature.expect(true);
        }
        for (when, coming) in [(DROP_ONE, 1), (DROP_MANY, 5)] {
            if during(when) {
                anim = Some(Anim::Arrive {
                    from: over,
                    at: t,
                    before: count,
                    coming,
                });
                count += coming;
                creature.expect(false);
                creature.react(if coming == 1 {
                    Reaction::Catch
                } else {
                    Reaction::CatchMany
                });
            }
        }
        if during(PULL) {
            hidden = true;
        }
        if during(TAKEN) {
            count = 0;
            creature.react(Reaction::Gave);
        }
        let hover = (REACH..PULL).contains(&t);
        offer += ((if hover { 1.0 } else { 0.0 }) - offer).clamp(-0.24, 0.24);

        creature.see_pointer(pointer.map(|p| body + p));
        creature.tick(1.0 / FPS, &world, Attention::default());
        let scene = creature.scene(Attention::default());
        stage.update(1.0 / FPS, &scene);
        let Some(frame) = stage.frame() else {
            continue;
        };
        let right = scene.facing >= 0.0;
        let turned = match side {
            Some(side) => held::turn(side, right, 1.0 / FPS),
            None if right => 1.0,
            None => -1.0,
        };
        side = Some(turned);
        let rest = held::rest(&footprint, stage.grip(right), turned, t, false);
        let now_at = held::follow(at, rest.at, 1.0 / FPS);
        let lag = rest.at - now_at;
        at = Some(now_at);
        let rest = held::carried(&rest, now_at, lag, offer);
        let pose = if hidden && count > 0 {
            // Dragged out: the drag's own picture of the lot rides the
            // pointer (the system draws it; here it is drawn the same).
            pointer.map(|p| {
                let riding = held::Rest {
                    at: p + DVec2::new(6.0, -10.0),
                    scale: 1.0,
                    tilt: 0.0,
                    ..rest
                };
                held::pose(None, t, &riding, count, false)
            })
        } else {
            // As its window does: never cut by its edge, nor under the ground.
            let bounds = Rect::new(0.0, -footprint.pad, canvas.x, canvas.y);
            (count > 0).then(|| {
                let pose = held::pose(anim, t, &rest, count, false);
                held::kept_in(pose, sheet_size, bounds, 0.0)
            })
        };
        if pose.is_some_and(|pose| pose.done) {
            anim = None;
        }

        let shot = next_shot < SHOTS.len() && t + 1e-6 >= SHOTS[next_shot];
        if shot {
            next_shot += 1;
        }
        if !shot && videos.iter().all(Option::is_none) {
            continue;
        }
        let corner =
            scene.position - origin - pad - Vec2::new(camera_x, 0.0) + Vec2::new(0.0, FLOOR);
        for (i, look) in looks.iter().enumerate() {
            if !shot && videos[i].is_none() {
                continue;
            }
            let settings = RenderSettings {
                theme: look.theme,
                quality: Quality::Balanced,
                size: size as f32,
                time: t as f32 + 2.0,
                palette: creature_palette,
                recolor: None,
            };
            let rendered = offscreen
                .render(&mut renderers[i], frame, &settings, true)
                .expect("render");
            let mut drawn = Stage::new(look, scale);
            drawn.blend(&rendered.rgba, (w, h), corner, false);
            if let Some(pose) = &pose {
                let seen = Look {
                    count,
                    first: Sheet::File,
                    thumb: None,
                };
                let layer = held_layer(
                    &seen,
                    pose,
                    sheet_size,
                    (w, h),
                    f64::from(scale),
                    footprint.pad,
                );
                drawn.blend(&layer, (w, h), corner, true);
            }
            if let Some(p) = pointer {
                let on_stage = corner + pad + Vec2::new(p.x as f32, p.y as f32);
                drawn.ring(on_stage, look.pointer, dragging);
            }
            if let Some(child) = videos[i].as_mut()
                && let Some(stdin) = child.stdin.as_mut()
                && stdin.write_all(&drawn.rgb()).is_err()
            {
                videos[i] = None;
            }
            if shot {
                sheets[i].push(drawn);
            }
        }
    }
    for (i, look) in looks.iter().enumerate() {
        let (rgba, width, height) = sheet(&sheets[i], 6, look);
        let path = out.join(format!("{}-{}.png", kind.id, look.name));
        write_png(&path, width as u32, height as u32, &rgba).expect("png");
        println!("{}", path.display());
    }
    for (video, path) in videos.into_iter().zip(&video_paths) {
        let Some(mut child) = video else { continue };
        drop(child.stdin.take());
        if child.wait().is_ok_and(|status| status.success()) {
            println!("{}", path.display());
        }
    }
}

fn main() {
    wibble::safe_boot::force();
    let mut out = PathBuf::from("target/shelf-reel");
    let mut scale = 2.0f32;
    let mut size = 1.0f64;
    let mut kinds: Vec<&'static Kind> = vec![&JELLY];
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--scale" => scale = args.next().and_then(|v| v.parse().ok()).expect("--scale N"),
            "--size" => size = args.next().and_then(|v| v.parse().ok()).expect("--size N"),
            "--kind" => {
                let id = args.next().expect("--kind <id>");
                kinds = if id == "all" {
                    KINDS.to_vec()
                } else {
                    vec![wibble::creature::kind::of(&id).unwrap_or_else(|| panic!("no kind {id}"))]
                };
            }
            other => out = PathBuf::from(other),
        }
    }
    std::fs::create_dir_all(&out).expect("the output folder");
    for kind in kinds {
        reel(kind, &out, scale, size);
    }
}
