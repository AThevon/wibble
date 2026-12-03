//! Each kind's toys close up, with the real renderer, offscreen: every toy
//! of its Play menu as its own window draws it (the dish full, a bite on its
//! own, each ball at rest and turned), in each colour variant, on the light
//! and the dark theme. One sheet per kind (`toys-<kind>.png`).
//!
//! `cargo run --release --example toys_snapshot -- <out dir> [scale]
//! [--kind tiggy]` (scale: pixels per point, 3 by default).

use std::path::PathBuf;

use glam::{Mat4, Quat, Vec2, Vec3};
use wibble::creature::asset::{CreatureAsset, DEV_PATH};
use wibble::creature::frame::{Toy, ToyPose};
use wibble::creature::kind::{self, JELLY, Kind, ToyPlay};
use wibble::render::{Offscreen, Quality, RenderSettings, Renderer, Theme, toy_frame, write_png};

/// One cell: a toy pose, in a window this many meters wide and tall.
const CELL: (f32, f32) = (0.32, 0.22);
/// Points per meter at size 1.
const PPM: f32 = 150.0;

fn poses(kind: &Kind) -> Vec<ToyPose> {
    let at = |toy: Toy, rotation: Quat| ToyPose {
        toy,
        position: Vec3::ZERO,
        rotation,
        scale: Vec3::ONE,
        shadow: 1.0,
    };
    let mut out = Vec::new();
    for toy in kind.toys {
        match toy.play {
            ToyPlay::Dish => {
                out.push(at(Toy::dish(3), Quat::IDENTITY));
                out.push(at(Toy::Berry(1), Quat::from_rotation_z(0.4)));
            }
            ToyPlay::Marble => {
                out.push(at(Toy::Marble { look: toy.look }, toy.look.turn(0.0)));
                out.push(at(Toy::Marble { look: toy.look }, toy.look.turn(2.3)));
            }
            ToyPlay::Hiccup => out.push(at(Toy::Foam { left: 11 }, Quat::IDENTITY)),
        }
    }
    out
}

fn main() {
    let mut positional = Vec::new();
    let mut only: Option<&'static Kind> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--kind" {
            let id = args.next().expect("--kind <id>");
            only = Some(kind::of(&id).unwrap_or_else(|| panic!("no kind {id}")));
        } else {
            positional.push(arg);
        }
    }
    let out = PathBuf::from(
        positional
            .first()
            .cloned()
            .unwrap_or_else(|| "target/toys_snapshot".into()),
    );
    let scale: u32 = positional.get(1).and_then(|s| s.parse().ok()).unwrap_or(3);
    std::fs::create_dir_all(&out).expect("out dir");
    let (cw, ch) = (
        (CELL.0 * PPM).round() as u32 * scale,
        (CELL.1 * PPM).round() as u32 * scale,
    );
    let window = Vec2::new(CELL.0 * PPM, CELL.1 * PPM);
    let offscreen = Offscreen::new(cw, ch).expect("Metal");
    for kind in kind::KINDS
        .iter()
        .copied()
        .filter(|k| only.is_none_or(|o| o == *k))
    {
        let path = if kind.id == JELLY.id {
            PathBuf::from(DEV_PATH)
        } else {
            kind.dev_path()
        };
        let asset =
            CreatureAsset::load(&path).expect("the built creature (run from the repo root)");
        let mut renderer = Renderer::new(offscreen.device(), &asset).expect("renderer");
        let poses = poses(kind);
        let rows = kind.variants.len() * 2;
        let (w, h) = (cw * poses.len() as u32, ch * rows as u32);
        let mut sheet = vec![0u8; (w * h * 4) as usize];
        for (v, variant) in kind.variants.iter().enumerate() {
            for (t, theme) in [Theme::Light, Theme::Dark].into_iter().enumerate() {
                let settings = RenderSettings {
                    theme,
                    quality: Quality::Effects,
                    size: 1.0,
                    time: 2.0,
                    palette: variant.palette,
                    recolor: None,
                };
                let bg: [u8; 3] = if t == 0 {
                    [236, 233, 228]
                } else {
                    [38, 38, 44]
                };
                for (i, pose) in poses.iter().enumerate() {
                    // The toy's bottom centre a little above the cell's bottom.
                    let model = Mat4::from_translation(Vec3::new(window.x / 2.0, 6.0, 0.0))
                        * Mat4::from_scale(Vec3::splat(PPM));
                    let frame = toy_frame(vec![*pose], model);
                    let drawn = offscreen
                        .render_toys(&mut renderer, &frame, &settings, window)
                        .expect("toy render");
                    let (x0, y0) = (i as u32 * cw, (v * 2 + t) as u32 * ch);
                    for y in 0..ch {
                        for x in 0..cw {
                            let s = ((y * cw + x) * 4) as usize;
                            let d = (((y0 + y) * w + x0 + x) * 4) as usize;
                            let a = f32::from(drawn.rgba[s + 3]) / 255.0;
                            for c in 0..3 {
                                let over = f32::from(drawn.rgba[s + c]);
                                sheet[d + c] = (over * a + f32::from(bg[c]) * (1.0 - a)) as u8;
                            }
                            sheet[d + 3] = 255;
                        }
                    }
                }
            }
        }
        let file = out.join(format!("toys-{}.png", kind.id));
        write_png(&file, w, h, &sheet).expect("png");
        println!("{}", file.display());
    }
}
