//! Draws three directions for the app icon, offscreen, from the wibbles'
//! own portraits (each kind at rest, drawn by the real renderer as the
//! Settings chooser's are), as 1024 px PNGs on Apple's macOS icon grid:
//! a rounded square of 824 px in a 1024 px canvas, 100 px of margin, a
//! soft shadow under it.
//!
//! 1. `icon-1-jelly-close-up.png`: the jelly's face, close, on its
//!    habitat's sky;
//! 2. `icon-2-five-peeking.png`: the five wibbles peeking from the bottom
//!    edge, on the jelly's ink;
//! 3. `icon-3-peeking-over.png`: the jelly peeking over the top edge of
//!    the square, lowered to its eyes, in the jelly's ink.
//!
//! And `family.png`, the five side by side on a transparent ground: the
//! README's picture, kept as `docs/images/wibbles.png`.
//!
//! `cargo run --release --example app_icon -- <out dir>` (default
//! target/app-icon). `scripts/icon.sh` turns one of them into
//! `packaging/AppIcon.icns`. A safe boot: nothing is asked of macOS.

use std::path::{Path, PathBuf};

use glam::Vec2;

use wibble::creature::footprint::Footprint;
use wibble::creature::kind::{self, Kind};
use wibble::creature::{CreatureAsset, CreatureScene};
use wibble::motion::Animator;
use wibble::render::{Offscreen, Quality, RenderSettings, Renderer, Theme, write_png};
use wibble::ui::design::color::Rgb;
use wibble::ui::design::habitat;
use wibble::ui::design::palette::{Mode, Palette, Token};
use wibble::ui::design::sky::SkyPhase;

/// The canvas, and the rounded square on it (Apple's macOS icon grid).
const CANVAS: usize = 1024;
const MARGIN: f32 = 100.0;
const SIDE: f32 = 824.0;
const RADIUS: f32 = 185.4;
/// The shadow under the square: how far down, how soft, how dark.
const SHADOW_DROP: f32 = 12.0;
const SHADOW_BLUR: usize = 14;
const SHADOW_DARK: f32 = 0.32;
/// Pixels per point the portraits are drawn at before they are sized.
const DRAWN_AT: f32 = 10.0;

/// An image, premultiplied RGBA in 0..1, rows from the top.
#[derive(Clone)]
struct Image {
    width: usize,
    height: usize,
    pixels: Vec<[f32; 4]>,
}

impl Image {
    fn clear(width: usize, height: usize) -> Image {
        Image {
            width,
            height,
            pixels: vec![[0.0; 4]; width * height],
        }
    }

    fn at(&self, x: usize, y: usize) -> [f32; 4] {
        self.pixels[y * self.width + x]
    }

    /// `over` drawn on this one where `mask` lets it (1: all of it), its
    /// top left corner at (`left`, `top`).
    fn draw(&mut self, over: &Image, left: i64, top: i64, mask: impl Fn(f32, f32) -> f32) {
        for y in 0..over.height {
            let to_y = top + y as i64;
            if to_y < 0 || to_y >= self.height as i64 {
                continue;
            }
            for x in 0..over.width {
                let to_x = left + x as i64;
                if to_x < 0 || to_x >= self.width as i64 {
                    continue;
                }
                let keep = mask(to_x as f32 + 0.5, to_y as f32 + 0.5);
                if keep <= 0.0 {
                    continue;
                }
                let src = over.at(x, y).map(|c| c * keep);
                let dst = &mut self.pixels[to_y as usize * self.width + to_x as usize];
                for c in 0..4 {
                    dst[c] = src[c] + dst[c] * (1.0 - src[3]);
                }
            }
        }
    }

    /// `color` drawn on this one where `cover` says, as dark as it says.
    fn fill(&mut self, color: [f32; 3], cover: impl Fn(f32, f32) -> f32) {
        for y in 0..self.height {
            for x in 0..self.width {
                let a = cover(x as f32 + 0.5, y as f32 + 0.5).clamp(0.0, 1.0);
                if a <= 0.0 {
                    continue;
                }
                let dst = &mut self.pixels[y * self.width + x];
                for c in 0..3 {
                    dst[c] = color[c] * a + dst[c] * (1.0 - a);
                }
                dst[3] = a + dst[3] * (1.0 - a);
            }
        }
    }

    /// This image `width` pixels wide, each pixel the average of what it
    /// covers (only ever made smaller).
    fn sized(&self, width: usize) -> Image {
        let height = (self.height * width).div_ceil(self.width).max(1);
        let (fx, fy) = (
            self.width as f32 / width as f32,
            self.height as f32 / height as f32,
        );
        let mut out = Image::clear(width, height);
        for y in 0..height {
            let (y0, y1) = (y as f32 * fy, ((y + 1) as f32 * fy).min(self.height as f32));
            for x in 0..width {
                let (x0, x1) = (x as f32 * fx, ((x + 1) as f32 * fx).min(self.width as f32));
                let (mut sum, mut area) = ([0.0f32; 4], 0.0f32);
                for sy in y0.floor() as usize..(y1.ceil() as usize).min(self.height) {
                    let wy = (y1.min(sy as f32 + 1.0) - y0.max(sy as f32)).max(0.0);
                    for sx in x0.floor() as usize..(x1.ceil() as usize).min(self.width) {
                        let wx = (x1.min(sx as f32 + 1.0) - x0.max(sx as f32)).max(0.0);
                        let p = self.at(sx, sy);
                        for c in 0..4 {
                            sum[c] += p[c] * wx * wy;
                        }
                        area += wx * wy;
                    }
                }
                if area > 0.0 {
                    out.pixels[y * width + x] = sum.map(|c| c / area);
                }
            }
        }
        out
    }

    /// Cut to what is not transparent.
    fn trimmed(&self) -> Image {
        let (mut x0, mut y0, mut x1, mut y1) = (self.width, self.height, 0, 0);
        for y in 0..self.height {
            for x in 0..self.width {
                if self.at(x, y)[3] > 0.03 {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x + 1);
                    y1 = y1.max(y + 1);
                }
            }
        }
        if x0 >= x1 || y0 >= y1 {
            return self.clone();
        }
        let mut out = Image::clear(x1 - x0, y1 - y0);
        for y in y0..y1 {
            for x in x0..x1 {
                out.pixels[(y - y0) * out.width + (x - x0)] = self.at(x, y);
            }
        }
        out
    }

    /// Straight-alpha RGBA bytes, as a PNG holds them.
    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.pixels.len() * 4);
        for p in &self.pixels {
            let a = p[3].clamp(0.0, 1.0);
            for c in &p[..3] {
                let straight = if a > 0.0 { c / a } else { 0.0 };
                out.push((straight.clamp(0.0, 1.0) * 255.0).round() as u8);
            }
            out.push((a * 255.0).round() as u8);
        }
        out
    }
}

/// How much of the pixel at (`x`, `y`) a rounded rectangle covers: its
/// corner at (`left`, `top`), `width` by `height`, corners of `radius`.
fn rounded(x: f32, y: f32, left: f32, top: f32, width: f32, height: f32, radius: f32) -> f32 {
    let (cx, cy) = (left + width / 2.0, top + height / 2.0);
    let (dx, dy) = (
        (x - cx).abs() - (width / 2.0 - radius),
        (y - cy).abs() - (height / 2.0 - radius),
    );
    let outside = Vec2::new(dx.max(0.0), dy.max(0.0)).length();
    let inside = dx.max(dy).min(0.0);
    (0.5 - (outside + inside - radius)).clamp(0.0, 1.0)
}

/// The grid's rounded square.
fn square(x: f32, y: f32) -> f32 {
    rounded(x, y, MARGIN, MARGIN, SIDE, SIDE, RADIUS)
}

/// `cover` as a soft shadow: dropped, blurred, as dark as [`SHADOW_DARK`].
fn shadow(cover: impl Fn(f32, f32) -> f32) -> Image {
    let mut alpha = vec![0.0f32; CANVAS * CANVAS];
    for y in 0..CANVAS {
        for x in 0..CANVAS {
            alpha[y * CANVAS + x] = cover(x as f32 + 0.5, y as f32 + 0.5 - SHADOW_DROP);
        }
    }
    // Three box blurs come close to a Gaussian one.
    for _ in 0..3 {
        for horizontal in [true, false] {
            let from = alpha.clone();
            for y in 0..CANVAS {
                for x in 0..CANVAS {
                    let (mut sum, mut count) = (0.0, 0.0);
                    for d in -(SHADOW_BLUR as i64)..=SHADOW_BLUR as i64 {
                        let (sx, sy) = if horizontal {
                            (x as i64 + d, y as i64)
                        } else {
                            (x as i64, y as i64 + d)
                        };
                        if (0..CANVAS as i64).contains(&sx) && (0..CANVAS as i64).contains(&sy) {
                            sum += from[sy as usize * CANVAS + sx as usize];
                        }
                        count += 1.0;
                    }
                    alpha[y * CANVAS + x] = sum / count;
                }
            }
        }
    }
    let mut out = Image::clear(CANVAS, CANVAS);
    for (pixel, a) in out.pixels.iter_mut().zip(alpha) {
        *pixel = [0.0, 0.0, 0.0, a * SHADOW_DARK];
    }
    out
}

fn color(rgb: Rgb) -> [f32; 3] {
    [rgb.r, rgb.g, rgb.b].map(|c| f32::from(c) / 255.0)
}

/// The kind at rest in its first colours, drawn big and cut to itself.
fn portrait(kind: &Kind) -> Result<Image, String> {
    let path = Some(kind.dev_path())
        .filter(|p| p.is_file())
        .or_else(|| kind.asset_path())
        .ok_or_else(|| format!("no asset for the {}", kind.id))?;
    let asset = CreatureAsset::load(&path)?;
    let footprint = Footprint::jelly(1.0);
    let canvas = footprint.canvas();
    let (width, height) = (
        (canvas.x as f32 * DRAWN_AT).round() as u32,
        (canvas.y as f32 * DRAWN_AT).round() as u32,
    );
    let offscreen = Offscreen::new(width, height)?;
    let mut renderer = Renderer::new(offscreen.device(), &asset)?;
    renderer.set_offset(Vec2::new(0.0, footprint.pad as f32));
    let mut animator = Animator::new(&asset);
    let scene = CreatureScene::default();
    let step = 1.0 / 30.0;
    let mut frame = animator.update(step, &scene);
    for _ in 0..36 {
        animator.update_into(step, &scene, &mut frame);
    }
    let settings = RenderSettings {
        theme: Theme::Light,
        quality: Quality::Effects,
        size: 1.0,
        time: 2.0,
        palette: kind.variants[0].palette,
        recolor: None,
    };
    let rendered = offscreen.render(&mut renderer, &frame, &settings, true)?;
    let pixels = rendered
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| {
            let a = f32::from(p[3]) / 255.0;
            [
                f32::from(p[0]) / 255.0 * a,
                f32::from(p[1]) / 255.0 * a,
                f32::from(p[2]) / 255.0 * a,
                a,
            ]
        })
        .collect();
    Ok(Image {
        width: width as usize,
        height: height as usize,
        pixels,
    }
    .trimmed())
}

fn write(dir: &Path, name: &str, image: &Image) {
    let path = dir.join(name);
    write_png(
        &path,
        image.width as u32,
        image.height as u32,
        &image.bytes(),
    )
    .expect("write the icon");
    println!("{}", path.display());
}

/// 1: the jelly's face, close, on its habitat's sky.
fn close_up(jelly: &Image, sky: [f32; 3]) -> Image {
    let mut icon = shadow(square);
    icon.fill(sky, square);
    // Wider than the square: its sides and its feet are cut by the edge.
    let big = jelly.sized((SIDE * 1.06) as usize);
    let left = (CANVAS as i64 - big.width as i64) / 2;
    let top = (MARGIN + SIDE * 0.17) as i64;
    icon.draw(&big, left, top, square);
    icon
}

/// 2: the five wibbles peeking from the bottom edge.
fn five(portraits: &[(&'static str, Image)], ground: [f32; 3]) -> Image {
    let mut icon = shadow(square);
    icon.fill(ground, square);
    // From the back to the front: the outer ones first, the jelly last
    // and in the middle. (kind, centre x, width, how far its top is from
    // the square's top).
    let row: [(&str, f32, f32, f32); 5] = [
        ("caillou", 0.15, 0.42, 0.60),
        ("sprig", 0.85, 0.42, 0.49),
        ("tiggy", 0.31, 0.47, 0.46),
        ("melow", 0.69, 0.47, 0.46),
        ("jelly", 0.50, 0.52, 0.31),
    ];
    for (id, centre, width, from_top) in row {
        let Some((_, image)) = portraits.iter().find(|(kind, _)| *kind == id) else {
            continue;
        };
        let sized = image.sized((SIDE * width) as usize);
        let left = (MARGIN + SIDE * centre - sized.width as f32 / 2.0) as i64;
        let top = (MARGIN + SIDE * from_top) as i64;
        icon.draw(&sized, left, top, square);
    }
    icon
}

/// 3: the jelly peeking over the top edge of the square, lowered to
/// leave it room.
fn peeking(jelly: &Image, wall: [f32; 3]) -> Image {
    // The square keeps its width and its foot; its top comes down to
    // just under the jelly's eyes.
    let top = MARGIN + SIDE * 0.40;
    let tile = move |x: f32, y: f32| rounded(x, y, MARGIN, top, SIDE, MARGIN + SIDE - top, RADIUS);
    let sized = jelly.sized((SIDE * 0.80) as usize);
    let left = (CANVAS as i64 - sized.width as i64) / 2;
    let mut icon = shadow(tile);
    // Behind the tile: only what is above its edge shows.
    icon.draw(&sized, left, 30, |_, _| 1.0);
    icon.fill(wall, tile);
    icon
}

/// The five side by side, standing on one line, on nothing: the
/// README's picture (`docs/images/wibbles.png`).
fn family(portraits: &[(&'static str, Image)]) -> Image {
    const WIDTH: usize = 1600;
    const EACH: usize = 272;
    const GAP: usize = 48;
    let order = ["jelly", "caillou", "tiggy", "melow", "sprig"];
    let sized: Vec<Image> = order
        .iter()
        .filter_map(|id| portraits.iter().find(|(kind, _)| kind == id))
        .map(|(_, image)| image.sized(EACH))
        .collect();
    let height = sized.iter().map(|image| image.height).max().unwrap_or(1) + 2 * GAP;
    let row = sized.len() * EACH + sized.len().saturating_sub(1) * GAP;
    let mut out = Image::clear(WIDTH, height);
    let mut left = (WIDTH.saturating_sub(row) / 2) as i64;
    for image in &sized {
        let top = (height - GAP - image.height) as i64;
        out.draw(image, left, top, |_, _| 1.0);
        left += (EACH + GAP) as i64;
    }
    out
}

fn main() {
    wibble::safe_boot::force();
    let dir = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "target/app-icon".into()),
    );
    std::fs::create_dir_all(&dir).expect("make the output folder");
    let mut portraits = Vec::new();
    for kind in kind::KINDS {
        match portrait(kind) {
            Ok(image) => portraits.push((kind.id, image)),
            Err(why) => eprintln!("app_icon: the {} is left out: {why}", kind.id),
        }
    }
    let jelly = &portraits
        .iter()
        .find(|(id, _)| *id == kind::JELLY.id)
        .expect("the jelly's portrait")
        .1;
    let palette = Palette::new(habitat::of(kind::JELLY.id), 0, Mode::Light);
    let sky = color(palette.sky(SkyPhase::Day)[1]);
    let ink = color(palette.rgb(Token::Ink));

    write(&dir, "icon-1-jelly-close-up.png", &close_up(jelly, sky));
    write(&dir, "icon-2-five-peeking.png", &five(&portraits, ink));
    write(&dir, "icon-3-peeking-over.png", &peeking(jelly, ink));
    write(&dir, "family.png", &family(&portraits));
}
