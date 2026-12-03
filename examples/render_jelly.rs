//! Renders the real creature with the Metal renderer, offscreen, for looking
//! at: poses sampled from its clips (a minimal sampler: the clip alone, no
//! procedural layers), each quality and palette, on light and dark
//! backdrops, plus a contact sheet and the GPU time per quality.
//!
//! `cargo run --release --example render_jelly -- <out dir> [scale]
//! [--kind caillou]` (scale: pixels per point, 2 by default, a Retina
//! display). With `--kind`, that kind of wibble is drawn in its own colour
//! variants, and the clips only it has get a sheet of their own
//! (`contact_own.png`: each clip at a quarter, half and three quarters of
//! the way and near its end). `contact_turn.png` shows it from every side
//! and from above. `--clip <name>@<at>[,<at>…]` draws only that clip at
//! those fractions of its length, a row each, every variant on light and
//! dark (`clip_<name>.png`), to look at one moment closely. `--timing`
//! only measures the GPU time.

use std::path::{Path, PathBuf};

use glam::{Vec2, Vec3};
use wibble::creature::asset::CreatureAsset;
use wibble::creature::face::{EyeShape, FaceRig, MouthShape};
use wibble::creature::footprint::Footprint;
use wibble::creature::frame::{
    CreatureFrame, FilmState, ParticleKind, ParticleSpawn, Ripple, ShadowParams,
};
use wibble::creature::kind::{self, JELLY, Kind};
use wibble::creature::palette::Palette;
use wibble::creature::pose::{Pose, skin_matrices};
use wibble::creature::scene::CreatureScene;
use wibble::motion::meta::ClipId;
use wibble::motion::model_matrix;
use wibble::render::{Offscreen, Quality, RenderSettings, Renderer, Theme, write_png};

/// One still: a clip at a time, and what the motion engine would add.
#[derive(Clone)]
struct Still {
    name: &'static str,
    clip: Option<&'static str>,
    time: f32,
    facing: f32,
    tweak: fn(&mut CreatureFrame),
    /// Particles spawned at the start of the sequence, then aged.
    spawns: fn() -> Vec<ParticleSpawn>,
    /// How long the sequence runs before the still is taken.
    run: f32,
}

fn nothing(_: &mut CreatureFrame) {}
fn none() -> Vec<ParticleSpawn> {
    Vec::new()
}

fn spawn(
    kind: ParticleKind,
    position: Vec3,
    velocity: Vec3,
    size: f32,
    life: f32,
    seed: u32,
) -> ParticleSpawn {
    ParticleSpawn {
        kind,
        position,
        velocity,
        size,
        life,
        seed,
        glyph: None,
    }
}

fn stills() -> Vec<Still> {
    vec![
        Still {
            name: "rest",
            clip: None,
            time: 0.0,
            facing: 1.0,
            tweak: nothing,
            spawns: none,
            run: 0.0,
        },
        Still {
            name: "idle",
            clip: Some("idle_breathe"),
            time: 1.0,
            facing: 1.0,
            tweak: |f| f.face.gaze = [0.35, 0.15],
            spawns: none,
            run: 0.0,
        },
        Still {
            name: "walk_left",
            clip: Some("walk_waddle"),
            time: 0.27,
            facing: -1.0,
            tweak: nothing,
            spawns: none,
            run: 0.0,
        },
        Still {
            name: "pet",
            clip: Some("pet_loop"),
            time: 0.45,
            facing: 1.0,
            tweak: |f| {
                f.ripples.push(Ripple {
                    origin: Vec3::new(-0.12, 0.62, 0.15),
                    amplitude: 0.005,
                    age: 0.22,
                });
            },
            spawns: || {
                vec![
                    spawn(
                        ParticleKind::PetBubble,
                        Vec3::new(0.2, 0.62, 0.2),
                        Vec3::new(0.0, 0.32, 0.0),
                        0.05,
                        1.4,
                        1,
                    ),
                    spawn(
                        ParticleKind::PetBubble,
                        Vec3::new(-0.24, 0.5, 0.2),
                        Vec3::new(0.0, 0.25, 0.0),
                        0.04,
                        1.6,
                        2,
                    ),
                ]
            },
            run: 0.5,
        },
        Still {
            name: "think",
            clip: Some("think_loop"),
            time: 1.2,
            facing: 1.0,
            tweak: nothing,
            spawns: none,
            run: 0.0,
        },
        Still {
            name: "proud",
            clip: Some("proud_bubble"),
            time: 1.2,
            facing: 1.0,
            tweak: nothing,
            spawns: || {
                let mut bubble = spawn(
                    ParticleKind::ProudBubble,
                    Vec3::new(0.0, 0.32, 0.12),
                    Vec3::new(0.0, 0.5, 0.0),
                    0.14,
                    3.0,
                    9,
                );
                bubble.glyph = Some('!');
                vec![
                    bubble,
                    spawn(
                        ParticleKind::Sparkle,
                        Vec3::new(0.27, 0.72, 0.2),
                        Vec3::ZERO,
                        0.04,
                        0.5,
                        3,
                    ),
                    spawn(
                        ParticleKind::Sparkle,
                        Vec3::new(-0.3, 0.6, 0.2),
                        Vec3::ZERO,
                        0.03,
                        0.6,
                        4,
                    ),
                ]
            },
            run: 0.6,
        },
        Still {
            name: "sad",
            clip: Some("sad_droop"),
            time: 1.5,
            facing: 1.0,
            tweak: |f| f.face.wet = true,
            spawns: none,
            run: 0.0,
        },
        Still {
            name: "sleep",
            clip: Some("sleep_loop"),
            time: 1.0,
            facing: 1.0,
            tweak: nothing,
            spawns: || {
                vec![spawn(
                    ParticleKind::ZBubble,
                    Vec3::new(0.18, 0.78, 0.1),
                    Vec3::new(0.02, 0.12, 0.0),
                    0.045,
                    2.0,
                    5,
                )]
            },
            run: 0.8,
        },
        Still {
            name: "surprised",
            clip: Some("surprised_pop"),
            time: 0.3,
            facing: 1.0,
            tweak: nothing,
            spawns: || {
                (0..5)
                    .map(|i| {
                        let a = i as f32 * 1.1 + 0.3;
                        spawn(
                            ParticleKind::Droplet,
                            Vec3::new(0.0, 0.31, 0.05),
                            Vec3::new(a.cos() * 0.5, 0.6 + 0.2 * a.sin(), 0.1),
                            0.014,
                            1.0,
                            i,
                        )
                    })
                    .collect()
            },
            run: 0.2,
        },
        Still {
            name: "talk",
            clip: Some("idle_breathe"),
            time: 0.4,
            facing: 1.0,
            tweak: |f| {
                f.face.mouth = MouthShape::OpenSmile;
                f.face.mouth_open = 0.7;
                f.face.blush = 0.4;
            },
            spawns: none,
            run: 0.0,
        },
        Still {
            name: "chat",
            clip: Some("idle_breathe"),
            time: 0.6,
            facing: -1.0,
            tweak: |f| {
                f.face.mouth = MouthShape::O;
                f.face.mouth_open = 0.4;
            },
            spawns: || {
                // Blown from the hole, on its way up past the crown.
                vec![spawn(
                    ParticleKind::ChatBubble,
                    Vec3::new(0.0, 0.31, 0.0),
                    Vec3::new(0.0, 0.75, 0.0),
                    0.10,
                    2.0,
                    7,
                )]
            },
            run: 0.45,
        },
        Still {
            name: "yawn",
            clip: Some("sleepy_yawn"),
            time: 0.9,
            facing: 1.0,
            tweak: nothing,
            spawns: none,
            run: 0.0,
        },
        Still {
            name: "dance",
            clip: Some("dance_loop"),
            time: 0.25,
            facing: 1.0,
            tweak: |f| {
                f.face.lid_left.shape = EyeShape::Happy;
                f.face.lid_right.shape = EyeShape::Happy;
            },
            spawns: none,
            run: 0.0,
        },
    ]
}

fn frame_for(asset: &CreatureAsset, rig: &FaceRig, still: &Still, size: f32) -> CreatureFrame {
    let mut pose = Pose::rest(&asset.skeleton);
    if let Some(clip) = still.clip.and_then(|name| asset.clip(name)) {
        clip.sample(still.time.min(clip.duration), &mut pose);
    }
    let world = pose.world(&asset.skeleton);
    let face = rig.decode(&pose, &asset.skeleton);
    let scene = CreatureScene {
        facing: still.facing,
        size,
        ..CreatureScene::default()
    };
    let footprint = Footprint::jelly(f64::from(size));
    let hop = asset.skeleton.find("root").map_or(0.0, |root| {
        (pose.locals[root].t.y - asset.skeleton.joints[root].rest.t.y).max(0.0)
    });
    let mut frame = CreatureFrame {
        skin: skin_matrices(&world, &asset.skeleton),
        model: model_matrix(&scene, &footprint),
        film: FilmState {
            coverage: face.film_coverage,
            bulge: face.film_bulge,
            mode: face.film_mode,
            pop: None,
            flash: None,
        },
        face,
        pose,
        particles: Vec::new(),
        ripples: Vec::new(),
        toys: Vec::new(),
        shadow: ShadowParams {
            height: hop,
            center: Vec2::ZERO,
            feet_planted: hop < 0.005,
        },
    };
    (still.tweak)(&mut frame);
    frame
}

/// Renders `still`, running its particles for `still.run` seconds first.
fn render_still(
    offscreen: &Offscreen,
    renderer: &mut Renderer,
    asset: &CreatureAsset,
    rig: &FaceRig,
    still: &Still,
    settings: RenderSettings,
) -> Vec<u8> {
    let frame = frame_for(asset, rig, still, settings.size);
    let steps = (still.run * 30.0).round() as usize;
    let start = settings.time - steps as f32 / 30.0;
    for step in 0..steps {
        let mut f = frame.clone();
        if step == 0 {
            f.particles = (still.spawns)();
        }
        let s = RenderSettings {
            time: start + step as f32 / 30.0,
            ..settings
        };
        offscreen.render(renderer, &f, &s, false).expect("render");
    }
    let mut last = frame;
    if steps == 0 {
        last.particles = (still.spawns)();
    }
    offscreen
        .render(renderer, &last, &settings, true)
        .expect("render")
        .rgba
}

/// A soft checker, like a desktop seen through.
fn backdrop(width: u32, height: u32, dark: bool) -> Vec<u8> {
    let (a, b) = if dark {
        ([30, 31, 36], [38, 39, 45])
    } else {
        ([238, 239, 243], [226, 228, 234])
    };
    let mut out = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let c = if ((x / 20) + (y / 20)) % 2 == 0 { a } else { b };
            out.extend_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    out
}

/// Straight-alpha `top` over the opaque `under`, in sRGB as the window
/// server blends.
fn over(under: &mut [u8], top: &[u8]) {
    for (u, t) in under
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(top.as_chunks::<4>().0)
    {
        let a = f32::from(t[3]) / 255.0;
        for i in 0..3 {
            u[i] = (f32::from(t[i]) * a + f32::from(u[i]) * (1.0 - a)).round() as u8;
        }
    }
}

struct Sheet {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Sheet {
    fn new(width: u32, height: u32, color: [u8; 3]) -> Self {
        let rgba = (0..width * height)
            .flat_map(|_| [color[0], color[1], color[2], 255])
            .collect();
        Self {
            width,
            height,
            rgba,
        }
    }

    fn paste(&mut self, x: u32, y: u32, w: u32, h: u32, rgba: &[u8]) {
        for row in 0..h {
            if y + row >= self.height {
                break;
            }
            for col in 0..w {
                if x + col >= self.width {
                    break;
                }
                let src = ((row * w + col) * 4) as usize;
                let dst = (((y + row) * self.width + x + col) * 4) as usize;
                self.rgba[dst..dst + 4].copy_from_slice(&rgba[src..src + 4]);
            }
        }
    }

    fn save(&self, path: &Path) {
        write_png(path, self.width, self.height, &self.rgba).expect("png");
    }
}

/// `rgba` composited on the light and the dark backdrop, side by side.
fn pair(width: u32, height: u32, light: &[u8], dark: &[u8]) -> Vec<u8> {
    let mut l = backdrop(width, height, false);
    over(&mut l, light);
    let mut d = backdrop(width, height, true);
    over(&mut d, dark);
    let mut out = Vec::with_capacity(l.len() * 2);
    for row in 0..height as usize {
        let span = width as usize * 4;
        out.extend_from_slice(&l[row * span..(row + 1) * span]);
        out.extend_from_slice(&d[row * span..(row + 1) * span]);
    }
    out
}

fn main() {
    let mut kind: &'static Kind = &JELLY;
    let mut positional = Vec::new();
    let mut clip: Option<(String, Vec<f32>)> = None;
    let mut timing = false;
    let mut all = std::env::args().skip(1);
    while let Some(arg) = all.next() {
        if arg == "--kind" {
            let id = all.next().expect("--kind <id>");
            kind = kind::of(&id).unwrap_or_else(|| panic!("no kind {id}"));
        } else if arg == "--timing" {
            timing = true;
        } else if arg == "--clip" {
            let spec = all.next().expect("--clip <name>@<at>,<at>");
            let (name, at) = spec.split_once('@').unwrap_or((&spec, "0.5"));
            let at = at.split(',').filter_map(|a| a.parse().ok()).collect();
            clip = Some((name.to_string(), at));
        } else {
            positional.push(arg);
        }
    }
    let mut args = positional.into_iter();
    let out = PathBuf::from(args.next().unwrap_or_else(|| "wibble-render".into()));
    let scale: f32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let only: Option<String> = args.next();
    std::fs::create_dir_all(&out).expect("out dir");
    let path = if kind.id == JELLY.id {
        CreatureAsset::default_path()
    } else {
        Some(kind.dev_path())
            .filter(|p| p.is_file())
            .or_else(|| kind.asset_path())
    }
    .expect("no creature asset");
    let asset = CreatureAsset::load(&path).expect("asset");
    let rig = FaceRig::new(&asset.skeleton);
    let size = 1.0;
    let footprint = Footprint::jelly(f64::from(size));
    let (width, height) = (
        (footprint.canvas().x as f32 * scale).round() as u32,
        (footprint.canvas().y as f32 * scale).round() as u32,
    );
    // The ground sits the pad up from the canvas's bottom.
    let pad = glam::Vec2::new(0.0, footprint.pad as f32);
    let offscreen = Offscreen::new(width, height).expect("offscreen");
    let palettes: Vec<(&str, Palette)> = kind
        .variants
        .iter()
        .map(|variant| (variant.id, variant.palette))
        .collect();
    let qualities = [
        ("battery", Quality::Battery),
        ("balanced", Quality::Balanced),
        ("effects", Quality::Effects),
    ];
    let stills = stills();
    let base = RenderSettings {
        size,
        time: 2.0,
        palette: kind.variants[0].palette,
        ..RenderSettings::default()
    };
    let render = |still: &Still, settings: RenderSettings| {
        let mut renderer = Renderer::new(offscreen.device(), &asset).expect("renderer");
        renderer.set_offset(pad);
        render_still(&offscreen, &mut renderer, &asset, &rig, still, settings)
    };
    let both = |still: &Still, settings: RenderSettings| {
        let light = render(still, settings);
        let dark = render(
            still,
            RenderSettings {
                theme: Theme::Dark,
                ..settings
            },
        );
        pair(width, height, &light, &dark)
    };

    // With `--timing` and another kind than the jelly, the jelly is timed
    // beside it, frame by frame in turn, so both see the same GPU clock.
    let jelly = (timing && kind.id != JELLY.id)
        .then(|| CreatureAsset::default_path().and_then(|p| CreatureAsset::load(&p).ok()))
        .flatten();
    let time_gpu = || {
        // GPU time per quality, redrawn as the live view would: the idle pose,
        // the think pose (the film, the costliest shader) and the sleep pose
        // (the calm path, redrawn the longest). Qualities (and kinds) take
        // turns frame by frame so the GPU's clock state treats them alike.
        let mut kinds = vec![(kind.id, &asset, base.palette)];
        if let Some(jelly) = &jelly {
            kinds.push((JELLY.id, jelly, JELLY.variants[0].palette));
        }
        for still in [&stills[1], &stills[4], &stills[7]] {
            let mut runs = Vec::new();
            for (id, asset, palette) in &kinds {
                let rig = FaceRig::new(&asset.skeleton);
                let frame = frame_for(asset, &rig, still, size);
                for (name, quality) in &qualities {
                    let mut renderer = Renderer::new(offscreen.device(), asset).expect("renderer");
                    renderer.set_offset(pad);
                    runs.push((
                        *id,
                        *name,
                        *quality,
                        *palette,
                        frame.clone(),
                        renderer,
                        Vec::new(),
                    ));
                }
            }
            for i in 0..300 {
                for (_, _, quality, palette, frame, renderer, times) in &mut runs {
                    let settings = RenderSettings {
                        quality: *quality,
                        palette: *palette,
                        time: i as f32 / 30.0,
                        ..base
                    };
                    let rendered = offscreen
                        .render(renderer, frame, &settings, false)
                        .expect("render");
                    if i >= 60 {
                        times.push(rendered.gpu_ms);
                    }
                }
            }
            for (id, name, _, _, _, _, mut t) in runs {
                t.sort_by(f64::total_cmp);
                let median = t[t.len() / 2];
                let p95 = t[t.len() * 95 / 100];
                let who = if kinds.len() > 1 {
                    format!("{id} ")
                } else {
                    String::new()
                };
                println!(
                    "{who}{} {name}: GPU median {median:.3} ms, p95 {p95:.3} ms at {width} x {height} px",
                    still.name
                );
            }
        }
    };
    if timing {
        time_gpu();
        return;
    }
    if let Some((name, at)) = &clip {
        let name: &'static str = Box::leak(name.clone().into_boxed_str());
        let duration = asset
            .clip(name)
            .unwrap_or_else(|| panic!("no clip {name}"))
            .duration;
        let mut sheet = Sheet::new(
            palettes.len() as u32 * width * 2,
            at.len() as u32 * height,
            [255, 255, 255],
        );
        for (r, k) in at.iter().enumerate() {
            let still = Still {
                name,
                clip: Some(name),
                time: duration * k,
                facing: 1.0,
                tweak: nothing,
                spawns: none,
                run: 0.0,
            };
            for (c, (_, palette)) in palettes.iter().enumerate() {
                let img = both(
                    &still,
                    RenderSettings {
                        palette: *palette,
                        ..base
                    },
                );
                sheet.paste(
                    c as u32 * width * 2,
                    r as u32 * height,
                    width * 2,
                    height,
                    &img,
                );
            }
        }
        sheet.save(&out.join(format!("clip_{name}.png")));
        return;
    }

    // Every still, Balanced, Periwinkle: one pair each and the contact sheet.
    let cols = 4u32;
    let rows = (stills.len() as u32).div_ceil(cols);
    let mut sheet = Sheet::new(cols * width * 2, rows * height, [255, 255, 255]);
    for (i, still) in stills.iter().enumerate() {
        if only.as_deref().is_some_and(|o| o != still.name) {
            continue;
        }
        let img = both(still, base);
        if let Some(probe) = wibble::env::var("PROBE") {
            let dark = wibble::env::var("PROBE_DARK").is_some();
            let theme = if dark { Theme::Dark } else { Theme::Light };
            let raw = render(still, RenderSettings { theme, ..base });
            for point in probe.split(';') {
                let xy: Vec<u32> = point.split(',').filter_map(|v| v.parse().ok()).collect();
                if let [x, y] = xy[..] {
                    let o = ((y * width + x) * 4) as usize;
                    println!("{x},{y}: {:?}", &raw[o..o + 4]);
                }
            }
        }
        write_png(
            &out.join(format!("pose_{}.png", still.name)),
            width * 2,
            height,
            &img,
        )
        .expect("png");
        let (c, r) = (i as u32 % cols, i as u32 / cols);
        sheet.paste(c * width * 2, r * height, width * 2, height, &img);
    }
    if only.is_some() {
        return;
    }
    sheet.save(&out.join("contact_poses.png"));

    // The clips only this kind has: a row each, in the light theme.
    let own: Vec<&'static str> = ClipId::ALL
        .iter()
        .filter(|id| !id.shared())
        .map(|id| id.name())
        .filter(|name| asset.clip(name).is_some())
        .collect();
    if !own.is_empty() {
        let at = [0.25, 0.5, 0.75, 0.95];
        let mut sheet = Sheet::new(at.len() as u32 * width, own.len() as u32 * height, [0; 3]);
        for (r, name) in own.iter().enumerate() {
            let duration = asset.clip(name).map_or(1.0, |c| c.duration);
            for (c, k) in at.iter().enumerate() {
                let still = Still {
                    name,
                    clip: Some(name),
                    time: duration * k,
                    facing: 1.0,
                    tweak: nothing,
                    spawns: none,
                    run: 0.0,
                };
                let mut img = backdrop(width, height, false);
                over(&mut img, &render(&still, base));
                sheet.paste(c as u32 * width, r as u32 * height, width, height, &img);
            }
        }
        sheet.save(&out.join("contact_own.png"));
    }

    // The rest pose turned round its middle, and tipped toward the viewer
    // (the top and the back the stills never show): `contact_turn.png`.
    let mut sheet = Sheet::new(8 * width, 2 * height, [0; 3]);
    for (r, tip) in [0.0f32, 35.0].into_iter().enumerate() {
        for c in 0..8u32 {
            let still = &stills[0];
            let mut frame = frame_for(&asset, &rig, still, size);
            let middle = Vec3::new(0.0, 0.35, 0.0);
            frame.model = frame.model
                * glam::Mat4::from_translation(middle)
                * glam::Mat4::from_rotation_x(tip.to_radians())
                * glam::Mat4::from_rotation_y((c as f32 * 45.0).to_radians())
                * glam::Mat4::from_translation(-middle);
            let mut renderer = Renderer::new(offscreen.device(), &asset).expect("renderer");
            renderer.set_offset(pad);
            let theme = if c % 2 == 0 {
                Theme::Light
            } else {
                Theme::Dark
            };
            let rgba = offscreen
                .render(
                    &mut renderer,
                    &frame,
                    &RenderSettings { theme, ..base },
                    true,
                )
                .expect("render")
                .rgba;
            let mut img = backdrop(width, height, c % 2 == 1);
            over(&mut img, &rgba);
            sheet.paste(c * width, r as u32 * height, width, height, &img);
        }
    }
    sheet.save(&out.join("contact_turn.png"));

    // Palettes and qualities on the rest pose and one expressive pose.
    let showcase = [&stills[1], &stills[3]];
    let mut sheet = Sheet::new(
        palettes.len() as u32 * width * 2,
        2 * height,
        [255, 255, 255],
    );
    for (c, (name, palette)) in palettes.iter().enumerate() {
        for (r, still) in showcase.iter().enumerate() {
            let img = both(
                still,
                RenderSettings {
                    palette: *palette,
                    ..base
                },
            );
            if r == 0 {
                write_png(
                    &out.join(format!("palette_{name}.png")),
                    width * 2,
                    height,
                    &img,
                )
                .expect("png");
            }
            sheet.paste(
                c as u32 * width * 2,
                r as u32 * height,
                width * 2,
                height,
                &img,
            );
        }
    }
    sheet.save(&out.join("contact_palettes.png"));
    let mut sheet = Sheet::new(3 * width * 2, 2 * height, [255, 255, 255]);
    for (c, (name, quality)) in qualities.iter().enumerate() {
        for (r, still) in showcase.iter().enumerate() {
            let img = both(
                still,
                RenderSettings {
                    quality: *quality,
                    ..base
                },
            );
            if r == 0 {
                write_png(
                    &out.join(format!("quality_{name}.png")),
                    width * 2,
                    height,
                    &img,
                )
                .expect("png");
            }
            sheet.paste(
                c as u32 * width * 2,
                r as u32 * height,
                width * 2,
                height,
                &img,
            );
        }
    }
    sheet.save(&out.join("contact_qualities.png"));

    time_gpu();
}
