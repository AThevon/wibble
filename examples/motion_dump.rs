//! Runs the motion engine over scripted scenes and writes what it makes:
//! a contact sheet per scene set (a small software rasterizer: the skinned
//! mesh, flat-lit, with the face, film, shadow and particles drawn roughly,
//! enough to judge poses and timing, not the real look) and the pose data
//! as JSON lines.
//!
//! `cargo run --release --example motion_dump -- [out_dir] [frames_per_row]`
//!
//! Each row is one scene, its frames left to right at even times; the row's
//! name is written at its left.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use glam::{Mat3, Mat4, Vec2, Vec3, Vec4};
use wibble::creature::asset::{CreatureAsset, DEV_PATH, MaterialKind, Primitive};
use wibble::creature::face::{EyeShape, FaceParams, MouthShape};
use wibble::creature::footprint::Footprint;
use wibble::creature::frame::{CreatureFrame, ParticleKind};
use wibble::creature::reaction::Reaction;
use wibble::creature::scene::{
    ActiveReaction, Cling, ClingSide, CreatureScene, Held, SceneActivity, Talk,
};
use wibble::motion::Animator;

const FPS: f32 = 30.0;
/// Pixels per window point in a tile.
const SCALE: f32 = 1.0;
/// Supersampling per axis.
const SS: usize = 2;

/// A scene script: its name, its length, and how the scene looks at `t`.
struct Script {
    name: &'static str,
    /// Seconds played before the first drawn frame.
    from: f32,
    seconds: f32,
    at: fn(f32, &mut CreatureScene),
}

fn scripts() -> Vec<Script> {
    vec![
        Script {
            name: "idle",
            from: 0.0,
            seconds: 6.0,
            at: |_, _| {},
        },
        Script {
            name: "look at pointer",
            from: 0.0,
            seconds: 4.0,
            at: |t, s| {
                s.pointer = Some(Vec2::new(
                    160.0 * (t * 1.3).cos(),
                    90.0 + 60.0 * (t * 0.9).sin(),
                ));
            },
        },
        Script {
            name: "walk then stop",
            from: 0.0,
            seconds: 3.0,
            at: |t, s| {
                let walking = t < 2.0;
                s.activity = if walking {
                    SceneActivity::Walking
                } else {
                    SceneActivity::Idle
                };
                s.velocity = Vec2::new(if walking { 28.0 } else { 0.0 }, 0.0);
                s.position.x = 28.0 * t.min(2.0);
            },
        },
        Script {
            name: "turn round",
            from: 0.0,
            seconds: 1.5,
            at: |t, s| {
                s.facing = if t < 0.4 {
                    1.0
                } else {
                    (1.0 - (t - 0.4) / 0.125).max(-1.0)
                }
            },
        },
        Script {
            name: "roll",
            from: 0.0,
            seconds: 2.5,
            at: |t, s| {
                let rolling = t < 1.6;
                s.activity = if rolling {
                    SceneActivity::Rolling
                } else {
                    SceneActivity::Idle
                };
                s.velocity = Vec2::new(if rolling { 240.0 } else { 0.0 }, 0.0);
                s.position.x = 240.0 * t.min(1.6);
            },
        },
        Script {
            name: "grab and dangle",
            from: 0.0,
            seconds: 2.5,
            at: |t, s| {
                s.activity = SceneActivity::Held;
                s.position = Vec2::new(0.0, 200.0);
                let swing = 0.35 * (t * 4.0).sin() * (-t * 0.8).exp();
                s.held = Some(Held {
                    swing,
                    swing_velocity: 0.0,
                    kicking: t < 0.8,
                    time: t,
                });
            },
        },
        Script {
            name: "thrown fall land",
            from: 0.0,
            seconds: 2.6,
            at: |t, s| {
                let land = 0.55;
                if t < land {
                    s.activity = SceneActivity::Falling;
                    s.position = Vec2::new(500.0 * t, 700.0 - 0.5 * 2600.0 * t * t + 300.0 * t);
                    s.velocity = Vec2::new(500.0, 300.0 - 2600.0 * t);
                } else {
                    s.activity = SceneActivity::Idle;
                    s.position = Vec2::new(500.0 * land, 0.0);
                    s.velocity = Vec2::ZERO;
                }
                s.position.y = s.position.y.max(0.0);
            },
        },
        Script {
            name: "cling wall",
            from: 0.0,
            seconds: 2.4,
            at: |t, s| {
                if t < 1.8 {
                    s.activity = SceneActivity::Clinging;
                    s.position = Vec2::new(0.0, 300.0);
                    s.cling = Some(Cling {
                        side: ClingSide::Right,
                        slide_speed: 0.0,
                        time: t,
                    });
                } else {
                    s.activity = SceneActivity::Falling;
                    s.cling = None;
                    let f = t - 1.8;
                    s.position =
                        Vec2::new(-160.0 * f, (300.0 + 260.0 * f - 1300.0 * f * f).max(0.0));
                    s.velocity = Vec2::new(-160.0, 260.0 - 2600.0 * f);
                }
            },
        },
        Script {
            name: "hang top",
            from: 0.0,
            seconds: 2.4,
            at: |t, s| {
                if t < 1.8 {
                    s.activity = SceneActivity::Clinging;
                    s.position = Vec2::new(0.0, 600.0);
                    s.cling = Some(Cling {
                        side: ClingSide::Top,
                        slide_speed: 0.0,
                        time: t,
                    });
                } else {
                    s.activity = SceneActivity::Falling;
                    s.cling = None;
                    let f = t - 1.8;
                    s.position = Vec2::new(0.0, (600.0 - 1300.0 * f * f).max(0.0));
                    s.velocity = Vec2::new(0.0, -2600.0 * f);
                }
            },
        },
        Script {
            name: "pet",
            from: 0.0,
            seconds: 3.0,
            at: |t, s| {
                s.petting = (t / 0.8).min(1.0);
                s.pointer = Some(Vec2::new(40.0 * (t * 6.0).sin(), 95.0));
            },
        },
        Script {
            name: "sleep and wake",
            from: 0.0,
            seconds: 6.0,
            at: |t, s| {
                if t < 4.5 {
                    s.activity = SceneActivity::Sleeping;
                } else {
                    s.activity = SceneActivity::Idle;
                    s.reaction = Some(ActiveReaction {
                        reaction: Reaction::Wake,
                        age: t - 4.5,
                    });
                }
            },
        },
        Script {
            name: "think",
            from: 0.0,
            seconds: 3.0,
            at: |_, s| s.mood.thinking = true,
        },
        Script {
            name: "done proud",
            from: 0.0,
            seconds: 2.4,
            at: |t, s| {
                s.reaction = Some(ActiveReaction {
                    reaction: Reaction::Done,
                    age: t,
                })
            },
        },
        Script {
            name: "failed sad",
            from: 0.0,
            seconds: 3.0,
            at: |t, s| {
                s.reaction = Some(ActiveReaction {
                    reaction: Reaction::Failed,
                    age: t,
                })
            },
        },
        Script {
            name: "nudge",
            from: 0.0,
            seconds: 1.6,
            at: |t, s| {
                s.reaction = Some(ActiveReaction {
                    reaction: Reaction::Nudge,
                    age: t,
                })
            },
        },
        Script {
            name: "surprised",
            from: 0.0,
            seconds: 1.4,
            at: |t, s| {
                s.reaction = Some(ActiveReaction {
                    reaction: Reaction::Surprised,
                    age: t,
                })
            },
        },
        Script {
            name: "sleepy yawn",
            from: 0.0,
            seconds: 3.0,
            at: |t, s| {
                s.reaction = (t < 2.0).then_some(ActiveReaction {
                    reaction: Reaction::Sleepy,
                    age: t,
                })
            },
        },
        Script {
            name: "delighted",
            from: 0.0,
            seconds: 1.6,
            at: |t, s| {
                s.reaction = Some(ActiveReaction {
                    reaction: Reaction::Delighted,
                    age: t,
                })
            },
        },
        Script {
            name: "dance 128",
            from: 0.0,
            seconds: 4.0,
            at: |_, s| s.mood.music_bpm = Some(128.0),
        },
        Script {
            name: "dance spin",
            from: 7.2,
            seconds: 8.2,
            at: |_, s| s.mood.music_bpm = Some(120.0),
        },
        Script {
            name: "long chase",
            from: 1.4,
            seconds: 3.6,
            at: |t, s| {
                s.activity = SceneActivity::Chasing;
                s.velocity = Vec2::new(240.0, 0.0);
                s.position.x = 240.0 * t;
            },
        },
        Script {
            name: "thrown hang",
            from: 0.2,
            seconds: 2.6,
            at: |t, s| {
                if t < 0.2 {
                    s.activity = SceneActivity::Falling;
                    s.position = Vec2::new(-2500.0 * t, 600.0);
                    s.velocity = Vec2::new(-2500.0, 0.0);
                } else {
                    s.activity = SceneActivity::Clinging;
                    // One more frame of travel as it hooks on.
                    s.position = Vec2::new(-500.0, 600.0);
                    s.velocity = Vec2::ZERO;
                    s.cling = Some(Cling {
                        side: ClingSide::Top,
                        slide_speed: 0.0,
                        time: t - 0.2,
                    });
                }
            },
        },
        Script {
            name: "call",
            from: 0.0,
            seconds: 3.0,
            at: |_, s| s.mood.in_call = true,
        },
        Script {
            name: "focus",
            from: 0.0,
            seconds: 3.0,
            at: |_, s| s.mood.focus = true,
        },
        Script {
            name: "talk",
            from: 0.0,
            seconds: 2.5,
            at: |t, s| {
                let burst = ((t * FPS) as u32).is_multiple_of(20);
                s.mood.talking = Some(Talk {
                    chars_this_tick: if burst { 60 } else { 0 },
                    since: t,
                });
            },
        },
        Script {
            name: "eat",
            from: 0.0,
            seconds: 3.2,
            at: |_, s| s.activity = SceneActivity::Eating,
        },
        Script {
            name: "suds hiccup",
            from: 0.0,
            seconds: 2.0,
            at: |_, s| s.activity = SceneActivity::Hiccuping,
        },
        Script {
            name: "hoop chase",
            from: 0.0,
            seconds: 2.4,
            at: |t, s| {
                s.pointer = Some(Vec2::new(0.0, 120.0 - s.position.y));
                let (start, flight) = (0.4, 0.5);
                if t < start {
                    s.activity = SceneActivity::Hunting;
                } else if t < start + flight {
                    let f = t - start;
                    s.activity = SceneActivity::Falling;
                    s.position = Vec2::new(0.0, (650.0 * f - 1300.0 * f * f).max(0.0));
                    s.velocity = Vec2::new(0.0, 650.0 - 2600.0 * f);
                } else {
                    s.activity = SceneActivity::Hunting;
                    s.position = Vec2::ZERO;
                    s.velocity = Vec2::ZERO;
                }
                if let Some(p) = &mut s.pointer {
                    p.y = 120.0 - s.position.y;
                }
            },
        },
    ]
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().unwrap_or_else(|| "target/motion_dump".into()));
    let columns: usize = args.next().and_then(|a| a.parse().ok()).unwrap_or(8);
    let only: Option<String> = args.next();
    std::fs::create_dir_all(&out).expect("the output folder");
    let asset = CreatureAsset::load(Path::new(DEV_PATH))
        .expect("the built creature (run from the repo root)");
    let footprint = Footprint::jelly(1.0);
    let tile = (
        (footprint.window.x as f32 * SCALE) as usize,
        (footprint.window.y as f32 * SCALE) as usize,
    );
    let label = 110;
    let scripts: Vec<Script> = scripts()
        .into_iter()
        .filter(|s| {
            only.as_deref()
                .is_none_or(|o| o.split(',').any(|o| s.name.contains(o)))
        })
        .collect();
    let width = label + tile.0 * columns;
    let height = tile.1 * scripts.len();
    let mut sheet = Image::new(width, height, [246, 244, 240, 255]);
    let mut json = String::new();
    for (row, script) in scripts.iter().enumerate() {
        let mut animator = Animator::new(&asset);
        let mut scene = CreatureScene::default();
        let frames = (script.seconds * FPS).round() as usize;
        let skipped = (script.from * FPS).round() as usize;
        let every = (frames.saturating_sub(skipped) / columns).max(1);
        let mut particles: Vec<Particle> = Vec::new();
        let mut column = 0;
        for frame_index in 1..=frames {
            let t = frame_index as f32 / FPS;
            scene.tick += 1;
            scene.activity_time += 1.0 / FPS;
            (script.at)(t, &mut scene);
            let frame = animator.update(1.0 / FPS, &scene);
            step_particles(&mut particles, &frame, 1.0 / FPS);
            dump(&mut json, script.name, t, &animator, &frame, &asset);
            if frame_index > skipped
                && (frame_index - skipped).is_multiple_of(every)
                && column < columns
            {
                let picture = draw(&asset, &frame, &particles, &scene, tile);
                sheet.blit(&picture, label + column * tile.0, row * tile.1);
                column += 1;
            }
        }
        sheet.text(
            script.name,
            6,
            row * tile.1 + tile.1 / 2 - 4,
            [60, 56, 80, 255],
        );
        sheet.hline(row * tile.1, [220, 216, 210, 255]);
    }
    let png = out.join("motion_sheet.png");
    sheet.save(&png);
    std::fs::write(out.join("motion_dump.jsonl"), json).expect("the dump");
    println!("{}", png.display());
}

/// One JSON line per frame: what the engine chose and where the main bones are.
fn dump(
    out: &mut String,
    scene: &str,
    t: f32,
    animator: &Animator,
    frame: &CreatureFrame,
    asset: &CreatureAsset,
) {
    let world = frame.pose.world(&asset.skeleton);
    let at = |name: &str| {
        asset
            .skeleton
            .find(name)
            .map(|i| {
                let p = world[i].w_axis;
                format!("[{:.4},{:.4},{:.4}]", p.x, p.y, p.z)
            })
            .unwrap_or_else(|| "null".into())
    };
    let (base, overlay) = animator.clips();
    let f = &frame.face;
    let _ = writeln!(
        out,
        "{{\"scene\":\"{scene}\",\"t\":{t:.3},\"base\":\"{:?}\",\"clip\":\"{}\",\"overlay\":\"{}\",\"cog\":{},\"crown\":{},\"loop\":{},\"foot_L\":{},\"gaze\":[{:.3},{:.3}],\"lids\":[{:.2},{:.2},{:.2},{:.2}],\"eye\":\"{:?}\",\"mouth\":\"{:?}\",\"open\":{:.2},\"film\":[{:.2},{:.2},\"{:?}\"],\"wet\":{},\"shadow_h\":{:.3},\"particles\":{},\"ripples\":{}}}",
        animator.base(),
        base.map(|c| c.name()).unwrap_or(""),
        overlay.map(|c| c.name()).unwrap_or(""),
        at("cog"),
        at("crown"),
        at("antenna_loop"),
        at("foot_L"),
        f.gaze[0],
        f.gaze[1],
        f.lid_left.upper,
        f.lid_left.lower,
        f.lid_left.tilt,
        f.lid_right.tilt,
        f.lid_left.shape,
        f.mouth,
        f.mouth_open,
        frame.film.coverage,
        frame.film.bulge,
        frame.film.mode,
        f.wet,
        frame.shadow.height,
        frame.particles.len(),
        frame.ripples.len(),
    );
}

// The rough picture.

struct Particle {
    kind: ParticleKind,
    /// Window points.
    position: Vec3,
    velocity: Vec3,
    size: f32,
    age: f32,
    life: f32,
}

fn step_particles(particles: &mut Vec<Particle>, frame: &CreatureFrame, dt: f32) {
    for p in particles.iter_mut() {
        p.age += dt;
        p.position += p.velocity * dt;
        if matches!(p.kind, ParticleKind::Droplet | ParticleKind::Foam) {
            p.velocity.y -= 9.8 * 150.0 * dt;
        }
    }
    particles.retain(|p| p.age < p.life);
    for spawn in &frame.particles {
        let scale = frame.model.transform_vector3(Vec3::X).length();
        particles.push(Particle {
            kind: spawn.kind,
            position: frame.model.transform_point3(spawn.position),
            velocity: frame.model.transform_vector3(spawn.velocity),
            size: spawn.size * scale,
            age: 0.0,
            life: spawn.life,
        });
    }
}

struct Image {
    width: usize,
    height: usize,
    pixels: Vec<[u8; 4]>,
}

impl Image {
    fn new(width: usize, height: usize, fill: [u8; 4]) -> Self {
        Self {
            width,
            height,
            pixels: vec![fill; width * height],
        }
    }

    fn blit(&mut self, other: &Image, x0: usize, y0: usize) {
        for y in 0..other.height {
            for x in 0..other.width {
                let (tx, ty) = (x0 + x, y0 + y);
                if tx < self.width && ty < self.height {
                    self.pixels[ty * self.width + tx] = other.pixels[y * other.width + x];
                }
            }
        }
    }

    fn hline(&mut self, y: usize, color: [u8; 4]) {
        if y < self.height {
            for x in 0..self.width {
                self.pixels[y * self.width + x] = color;
            }
        }
    }

    fn text(&mut self, text: &str, x0: usize, y0: usize, color: [u8; 4]) {
        let mut x = x0;
        for c in text.chars() {
            let glyph = glyph(c);
            for (row, bits) in glyph.iter().enumerate() {
                for (col, bit) in bits.chars().enumerate() {
                    if bit == '#' {
                        for dy in 0..2 {
                            for dx in 0..2 {
                                let (px, py) = (x + col * 2 + dx, y0 + row * 2 + dy);
                                if px < self.width && py < self.height {
                                    self.pixels[py * self.width + px] = color;
                                }
                            }
                        }
                    }
                }
            }
            x += 8;
        }
    }

    fn save(&self, path: &Path) {
        let file = std::fs::File::create(path).expect("the sheet file");
        let mut encoder = png::Encoder::new(
            std::io::BufWriter::new(file),
            self.width as u32,
            self.height as u32,
        );
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("a PNG header");
        let bytes: Vec<u8> = self.pixels.iter().flatten().copied().collect();
        writer.write_image_data(&bytes).expect("the PNG data");
    }
}

/// A 3 x 5 font, enough for the row names.
fn glyph(c: char) -> [&'static str; 5] {
    match c.to_ascii_uppercase() {
        'A' => [".#.", "#.#", "###", "#.#", "#.#"],
        'B' => ["##.", "#.#", "##.", "#.#", "##."],
        'C' => [".##", "#..", "#..", "#..", ".##"],
        'D' => ["##.", "#.#", "#.#", "#.#", "##."],
        'E' => ["###", "#..", "##.", "#..", "###"],
        'F' => ["###", "#..", "##.", "#..", "#.."],
        'G' => [".##", "#..", "#.#", "#.#", ".##"],
        'H' => ["#.#", "#.#", "###", "#.#", "#.#"],
        'I' => ["###", ".#.", ".#.", ".#.", "###"],
        'J' => ["..#", "..#", "..#", "#.#", ".#."],
        'K' => ["#.#", "#.#", "##.", "#.#", "#.#"],
        'L' => ["#..", "#..", "#..", "#..", "###"],
        'M' => ["#.#", "###", "###", "#.#", "#.#"],
        'N' => ["##.", "#.#", "#.#", "#.#", "#.#"],
        'O' => [".#.", "#.#", "#.#", "#.#", ".#."],
        'P' => ["##.", "#.#", "##.", "#..", "#.."],
        'Q' => [".#.", "#.#", "#.#", "##.", ".##"],
        'R' => ["##.", "#.#", "##.", "#.#", "#.#"],
        'S' => [".##", "#..", ".#.", "..#", "##."],
        'T' => ["###", ".#.", ".#.", ".#.", ".#."],
        'U' => ["#.#", "#.#", "#.#", "#.#", "###"],
        'V' => ["#.#", "#.#", "#.#", "#.#", ".#."],
        'W' => ["#.#", "#.#", "###", "###", "#.#"],
        'X' => ["#.#", "#.#", ".#.", "#.#", "#.#"],
        'Y' => ["#.#", "#.#", ".#.", ".#.", ".#."],
        'Z' => ["###", "..#", ".#.", "#..", "###"],
        '0' => ["###", "#.#", "#.#", "#.#", "###"],
        '1' => [".#.", "##.", ".#.", ".#.", "###"],
        '2' => ["##.", "..#", ".#.", "#..", "###"],
        '3' => ["##.", "..#", ".#.", "..#", "##."],
        '4' => ["#.#", "#.#", "###", "..#", "..#"],
        '5' => ["###", "#..", "##.", "..#", "##."],
        '6' => [".##", "#..", "###", "#.#", "###"],
        '7' => ["###", "..#", ".#.", ".#.", ".#."],
        '8' => ["###", "#.#", "###", "#.#", "###"],
        '9' => ["###", "#.#", "###", "..#", "##."],
        _ => ["...", "...", "...", "...", "..."],
    }
}

/// Colours of the default palette (docs/creature.md), sRGB 0..1.
fn rgb(hex: u32) -> Vec3 {
    Vec3::new(
        ((hex >> 16) & 255) as f32 / 255.0,
        ((hex >> 8) & 255) as f32 / 255.0,
        (hex & 255) as f32 / 255.0,
    )
}

struct Raster {
    width: usize,
    height: usize,
    color: Vec<Vec4>,
    depth: Vec<f32>,
}

/// A vertex after skinning and placing: window pixels (y down), depth, and
/// what the shading needs.
#[derive(Clone, Copy)]
struct Shaded {
    screen: Vec3,
    normal: Vec3,
    uv0: Vec2,
    uv1: Vec2,
    creature: Vec3,
}

fn draw(
    asset: &CreatureAsset,
    frame: &CreatureFrame,
    particles: &[Particle],
    scene: &CreatureScene,
    tile: (usize, usize),
) -> Image {
    let (w, h) = (tile.0 * SS, tile.1 * SS);
    let mut raster = Raster {
        width: w,
        height: h,
        color: vec![Vec4::ZERO; w * h],
        depth: vec![f32::NEG_INFINITY; w * h],
    };
    let pixel = SCALE * SS as f32;
    // The camera: pitched 6 degrees down about the window's middle.
    let pitch = Mat4::from_rotation_x(6f32.to_radians());
    let view = |p: Vec3| {
        let q = pitch.transform_point3(p);
        Vec3::new(q.x * pixel, h as f32 - q.y * pixel, q.z)
    };
    let model = frame.model;
    let normal_matrix = Mat3::from_mat4(pitch * model).inverse().transpose();
    // The contact shadow, on the floor of the window.
    if scene.position.y < 5.0 || frame.shadow.height < 0.05 {
        let k = 1.0 / (1.0 + frame.shadow.height / 0.30);
        let alpha = 0.30 * (-frame.shadow.height / 0.40).exp();
        let center =
            model.transform_point3(Vec3::new(frame.shadow.center.x, 0.0, frame.shadow.center.y));
        let ppm = model.transform_vector3(Vec3::X).length();
        let (rx, ry) = (0.28 * ppm * k * pixel, 0.05 * ppm * k * pixel);
        let c = Vec2::new(center.x * pixel, h as f32 - ry - 1.0);
        for y in 0..h {
            for x in 0..w {
                let d = (Vec2::new(x as f32, y as f32) - c) / Vec2::new(rx, ry);
                let r2 = d.length_squared();
                if r2 < 1.0 {
                    let a = alpha * (1.0 - r2).powi(2);
                    let px = &mut raster.color[y * w + x];
                    *px = blend(*px, rgb(0x1A1830), a);
                }
            }
        }
    }
    let mut film: Vec<&Primitive> = Vec::new();
    for primitive in &asset.primitives {
        if primitive.material == MaterialKind::Film {
            film.push(primitive);
            continue;
        }
        let shaded = skin(primitive, frame, &model, &view, &normal_matrix);
        for tri in primitive.indices.as_chunks::<3>().0 {
            let v = [
                shaded[tri[0] as usize],
                shaded[tri[1] as usize],
                shaded[tri[2] as usize],
            ];
            raster_triangle(
                &mut raster,
                v,
                |s| shade(&primitive.material, s, &frame.face),
                false,
            );
        }
    }
    for primitive in film {
        let shaded = skin(primitive, frame, &model, &view, &normal_matrix);
        for tri in primitive.indices.as_chunks::<3>().0 {
            let v = [
                shaded[tri[0] as usize],
                shaded[tri[1] as usize],
                shaded[tri[2] as usize],
            ];
            raster_triangle(&mut raster, v, |s| film_color(s, frame), true);
        }
    }
    for p in particles {
        let at = view(p.position);
        let r = (p.size * 0.5 * pixel).max(1.5);
        let fade = 1.0 - (p.age / p.life).clamp(0.0, 1.0) * 0.6;
        let (color, alpha, ring) = match p.kind {
            ParticleKind::Sparkle => (rgb(0xFFF7EC), 1.0, false),
            ParticleKind::Foam => (rgb(0xF4F7FF), 1.0, false),
            ParticleKind::Droplet => (rgb(0x9FC8FF), 0.9, false),
            ParticleKind::ZBubble => (rgb(0x5560D0), 0.6, true),
            ParticleKind::PopRing => (Vec3::ONE, 0.6, true),
            _ => (rgb(0xB8D8FF), 0.7, true),
        };
        disc(
            &mut raster,
            Vec2::new(at.x, at.y),
            r,
            color,
            alpha * fade,
            ring,
        );
    }
    // Down to the tile, over a light checker so the transparent hole shows.
    let mut image = Image::new(tile.0, tile.1, [0, 0, 0, 0]);
    for y in 0..tile.1 {
        for x in 0..tile.0 {
            let mut sum = Vec4::ZERO;
            for dy in 0..SS {
                for dx in 0..SS {
                    sum += raster.color[(y * SS + dy) * w + x * SS + dx];
                }
            }
            let c = sum / (SS * SS) as f32;
            let checker = if (x / 8 + y / 8) % 2 == 0 { 0.97 } else { 0.91 };
            let rgb = c.truncate() + Vec3::splat(checker) * (1.0 - c.w);
            let to = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            image.pixels[y * tile.0 + x] = [to(rgb.x), to(rgb.y), to(rgb.z), 255];
        }
    }
    image
}

fn blend(dst: Vec4, color: Vec3, alpha: f32) -> Vec4 {
    (color * alpha).extend(alpha) + dst * (1.0 - alpha)
}

fn skin(
    primitive: &Primitive,
    frame: &CreatureFrame,
    model: &Mat4,
    view: &dyn Fn(Vec3) -> Vec3,
    normal_matrix: &Mat3,
) -> Vec<Shaded> {
    (0..primitive.positions.len())
        .map(|i| {
            let p = primitive.positions[i];
            let n = primitive.normals.get(i).copied().unwrap_or(Vec3::Z);
            let matrix = if primitive.is_skinned() {
                let joints = primitive.joints[i];
                let weights = primitive.weights[i];
                let mut m = Mat4::ZERO;
                for k in 0..4 {
                    if weights[k] > 0.0
                        && let Some(skin) = frame.skin.get(joints[k] as usize)
                    {
                        m += *skin * weights[k];
                    }
                }
                m
            } else {
                primitive.world
            };
            let creature = matrix.transform_point3(p);
            let normal = (*normal_matrix * Mat3::from_mat4(matrix).inverse().transpose() * n)
                .normalize_or_zero();
            Shaded {
                screen: view(model.transform_point3(creature)),
                normal,
                uv0: primitive.uv0.get(i).copied().unwrap_or_default(),
                uv1: primitive.uv1.get(i).copied().unwrap_or_default(),
                creature,
            }
        })
        .collect()
}

fn raster_triangle(
    raster: &mut Raster,
    v: [Shaded; 3],
    color: impl Fn(&Shaded) -> Vec4,
    translucent: bool,
) {
    let (a, b, c) = (v[0].screen, v[1].screen, v[2].screen);
    let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    if area.abs() < 1e-6 {
        return;
    }
    let min_x = a.x.min(b.x).min(c.x).floor().max(0.0) as usize;
    let max_x = (a.x.max(b.x).max(c.x).ceil() as usize).min(raster.width.saturating_sub(1));
    let min_y = a.y.min(b.y).min(c.y).floor().max(0.0) as usize;
    let max_y = (a.y.max(b.y).max(c.y).ceil() as usize).min(raster.height.saturating_sub(1));
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let w0 = ((b.x - p.x) * (c.y - p.y) - (b.y - p.y) * (c.x - p.x)) / area;
            let w1 = ((c.x - p.x) * (a.y - p.y) - (c.y - p.y) * (a.x - p.x)) / area;
            let w2 = 1.0 - w0 - w1;
            if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                continue;
            }
            let z = a.z * w0 + b.z * w1 + c.z * w2;
            let index = y * raster.width + x;
            if z <= raster.depth[index] {
                continue;
            }
            let lerp = Shaded {
                screen: Vec3::new(p.x, p.y, z),
                normal: (v[0].normal * w0 + v[1].normal * w1 + v[2].normal * w2)
                    .normalize_or_zero(),
                uv0: v[0].uv0 * w0 + v[1].uv0 * w1 + v[2].uv0 * w2,
                uv1: v[0].uv1 * w0 + v[1].uv1 * w1 + v[2].uv1 * w2,
                creature: v[0].creature * w0 + v[1].creature * w1 + v[2].creature * w2,
            };
            let rgba = color(&lerp);
            if translucent {
                let dst = raster.color[index];
                raster.color[index] = rgba + dst * (1.0 - rgba.w);
            } else {
                raster.depth[index] = z;
                raster.color[index] = rgba;
            }
        }
    }
}

fn light(normal: Vec3) -> f32 {
    let key = Vec3::new(-0.45, 0.70, 0.55).normalize();
    let wrap = ((normal.dot(key) + 0.45) / 1.45).clamp(0.0, 1.0);
    0.35 + 0.75 * wrap
}

fn shade(material: &MaterialKind, s: &Shaded, face: &FaceParams) -> Vec4 {
    let base = match material {
        MaterialKind::Body | MaterialKind::AntennaStem => body_color(s, face),
        MaterialKind::Feet => rgb(0x3D3A8C),
        MaterialKind::AntennaLoop => rgb(0xC8F06B),
        MaterialKind::Eye(side) => {
            eye_color(s, face, *side == Some(wibble::creature::asset::Side::Right))
        }
        _ => rgb(0xAAAAAA),
    };
    let lit = if matches!(material, MaterialKind::Eye(_)) {
        1.0
    } else {
        light(s.normal)
    };
    (base * lit).extend(1.0)
}

fn body_color(s: &Shaded, face: &FaceParams) -> Vec3 {
    let mut color = rgb(0x8C9BF2);
    let front = s.normal.z > 0.2;
    // The lining ring round the porthole.
    let hole = Vec2::new(s.creature.x, s.creature.y - 0.31).length();
    if hole < 0.15 {
        color = rgb(0xFFC9A8);
    }
    if front {
        // Freckles: twelve rivets round the hole, lit while it thinks.
        let d = Vec2::new(s.creature.x, s.creature.y - 0.31);
        let angle = d.y.atan2(d.x);
        let i = ((angle / std::f32::consts::TAU * 12.0).round() as i32).rem_euclid(12);
        let a = i as f32 / 12.0 * std::f32::consts::TAU;
        let center = Vec2::new(a.cos(), a.sin()) * 0.195;
        if (d - center).length() < 0.013 && s.creature.z > 0.1 {
            let level = match face.freckle_chase {
                Some(phase) => {
                    let lead = (phase - i as f32 / 12.0).rem_euclid(1.0);
                    (1.0 - lead * 3.0).max(0.0)
                }
                None => face.freckles,
            };
            color = rgb(0x5560D0).lerp(rgb(0xA9B1FF), level);
        }
        // UV1 is meters from the mouth, its V flipped by the export.
        let m = Vec2::new(s.uv1.x, 1.0 - s.uv1.y);
        // Blush.
        for side in [-1.0f32, 1.0] {
            let c = (Vec2::new(m.x - side * 0.135, m.y - 0.025)) / Vec2::new(0.03, 0.0175);
            if c.length() < 1.0 {
                color = color.lerp(rgb(0xFF8FA3), 0.7 * face.blush);
            }
        }
        // The mouth decal.
        let width = 0.025 * (1.0 + 0.4 * face.mouth_curve);
        let ink = rgb(0x17142B);
        let plum = rgb(0x5B2340);
        let open = face.mouth_open.max(0.0);
        let stroke = 0.004;
        let hit = match face.mouth {
            MouthShape::O => {
                let r = 0.010 + 0.012 * open;
                let d = (m / Vec2::new(r * 0.85, r)).length();
                if d < 1.0 {
                    Some(if d > 0.7 { ink } else { plum })
                } else {
                    None
                }
            }
            MouthShape::Yawn | MouthShape::Roar => {
                let d = (m / Vec2::new(0.035, 0.045 * (0.4 + 0.6 * open))).length();
                if d < 1.0 {
                    Some(if d > 0.85 { ink } else { plum })
                } else {
                    None
                }
            }
            MouthShape::OpenSmile => {
                let depth = 0.012 + 0.02 * open;
                let inside = m.y < 0.0 && (m / Vec2::new(width, depth)).length() < 1.0;
                inside.then_some(
                    if (m / Vec2::new(width, depth)).length() > 0.8 || m.y > -0.003 {
                        ink
                    } else {
                        plum
                    },
                )
            }
            MouthShape::Flat => (m.x.abs() < width && m.y.abs() < stroke * 0.5).then_some(ink),
            MouthShape::Wobbly => {
                let y = 0.004 * (m.x * 400.0).sin();
                (m.x.abs() < width && (m.y - y).abs() < stroke * 0.5).then_some(ink)
            }
            MouthShape::Pout => {
                let d = (m / Vec2::new(0.010, 0.008)).length();
                (d < 1.0).then_some(if d > 0.6 { ink } else { plum })
            }
            MouthShape::Smile | MouthShape::Chew => {
                let curve = 0.012 * (1.0 + face.mouth_curve);
                let y = -curve * (1.0 - (m.x / width).powi(2));
                let open_part = open > 0.05
                    && m.y < y + 0.0
                    && m.y > y - 0.02 * open
                    && m.x.abs() < width * 0.8;
                if m.x.abs() < width && (m.y - y).abs() < stroke * 0.5 {
                    Some(ink)
                } else if open_part {
                    Some(plum)
                } else {
                    None
                }
            }
        };
        if let Some(c) = hit {
            return c;
        }
    }
    color
}

fn eye_color(s: &Shaded, face: &FaceParams, right: bool) -> Vec3 {
    let lid = if right {
        &face.lid_right
    } else {
        &face.lid_left
    };
    // Lens space, -1..1, y up.
    let p = Vec2::new(s.uv0.x * 2.0 - 1.0, 1.0 - s.uv0.y * 2.0);
    let sclera = rgb(0xFFF7EC);
    let ink = rgb(0x17142B);
    let lid_color = rgb(0x8C9BF2) * 0.9;
    let rot = Vec2::from_angle(-lid.tilt).rotate(p);
    match lid.shape {
        EyeShape::Closed => {
            let y = -0.15 - 0.25 * rot.x * rot.x;
            return if (rot.y - y).abs() < 0.08 {
                ink
            } else {
                lid_color
            };
        }
        EyeShape::Happy => {
            let y = 0.05 + 0.45 * (1.0 - rot.x.abs() * 1.4);
            return if (rot.y - y).abs() < 0.1 && rot.x.abs() < 0.75 {
                ink
            } else {
                lid_color
            };
        }
        _ => {}
    }
    if rot.y > 1.0 - 2.0 * lid.upper || rot.y < -1.0 + 2.0 * lid.lower {
        return lid_color;
    }
    let gaze = Vec2::new(face.gaze[0], face.gaze[1]) * 0.45;
    let iris = (p - gaze).length();
    let pupil = face.pupil_radius()
        * if lid.shape == EyeShape::Wide {
            0.6
        } else {
            1.0
        };
    let mut color = if iris < pupil {
        ink
    } else if iris < 0.42 {
        rgb(0xF5B83D) * (1.0 - 0.3 * iris / 0.42)
    } else {
        sclera
    };
    if lid.shape == EyeShape::Dizzy {
        let r = iris;
        let a = (p - gaze).y.atan2((p - gaze).x);
        if ((r * 14.0 - a / std::f32::consts::PI).rem_euclid(2.0)) < 0.5 && r < 0.6 {
            color = ink;
        }
    }
    // Highlights fixed in view.
    let big = if lid.shape == EyeShape::Sparkle {
        0.22
    } else {
        0.16
    };
    if (p - Vec2::new(-0.25, 0.30)).length() < big || (p - Vec2::new(0.20, -0.20)).length() < 0.06 {
        color = sclera;
    }
    if face.wet && (p.y + 0.55).abs() < 0.06 && p.x.abs() < 0.4 {
        color = sclera;
    }
    color
}

fn film_color(s: &Shaded, frame: &CreatureFrame) -> Vec4 {
    let film = &frame.film;
    let r = Vec2::new(s.uv0.x - 0.5, s.uv0.y - 0.5).length() * 2.0;
    let mut coverage = film.coverage;
    if let Some(pop) = film.pop {
        let d = (s.uv0 - pop.origin).length();
        if d < pop.age / 0.14 * 1.2 {
            coverage = 0.0;
        }
    }
    if r < 1.0 - coverage || coverage <= 0.0 {
        return Vec4::ZERO;
    }
    let tint = match film.flash {
        Some(c) => c,
        None => Vec3::new(0.75, 0.86 + 0.08 * (r * 9.0).sin(), 1.0),
    };
    let alpha = 0.18 + 0.4 * r * r;
    (tint * alpha).extend(alpha)
}

fn disc(raster: &mut Raster, center: Vec2, r: f32, color: Vec3, alpha: f32, ring: bool) {
    let (w, h) = (raster.width, raster.height);
    let x0 = (center.x - r - 1.0).max(0.0) as usize;
    let y0 = (center.y - r - 1.0).max(0.0) as usize;
    let x1 = ((center.x + r + 1.0) as usize).min(w.saturating_sub(1));
    let y1 = ((center.y + r + 1.0) as usize).min(h.saturating_sub(1));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - center).length();
            let inside = if ring {
                (d - r).abs() < 1.2 || d < r * 0.3 && d > r * 0.2
            } else {
                d < r
            };
            if inside {
                let px = &mut raster.color[y * w + x];
                *px = blend(*px, color, alpha);
            }
        }
    }
}
