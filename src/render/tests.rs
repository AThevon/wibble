use super::*;
use crate::creature::scene::CreatureScene;
use crate::motion::Animator;

const FIXTURE: &[u8] = include_bytes!("../../tests/fixtures/mini_jelly.glb");

/// The pad under the ground at size 1, in points (`Footprint::pad`).
const PAD: u32 = 27;

fn read_png(path: &std::path::Path) -> (u32, u32, Vec<u8>) {
    let decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    (info.width, info.height, pixels)
}

#[test]
fn renders_offscreen_to_a_png_transparent_around_the_creature() {
    if MTLCreateSystemDefaultDevice().is_none() {
        eprintln!("no Metal device: skipped");
        return;
    }
    let asset = CreatureAsset::from_glb(FIXTURE).unwrap();
    let frame = Animator::new(&asset).update(1.0 / 30.0, &CreatureScene::default());
    let path = std::env::temp_dir().join(format!("wibble-render-{}.png", std::process::id()));
    render_to_png(&asset, &frame, &RenderSettings::default(), 64, 80, &path).unwrap();
    let (width, height, pixels) = read_png(&path);
    assert_eq!((width, height), (64, 80));
    assert!(
        pixels.as_chunks::<4>().0.iter().any(|px| px[3] == 255),
        "the box is drawn"
    );
    for corner in [0, (width as usize - 1) * 4] {
        assert_eq!(
            pixels[corner..corner + 4],
            [0, 0, 0, 0],
            "fully transparent outside"
        );
    }
    std::fs::remove_file(path).unwrap();
}

/// The built creature, when it is there: opaque body, see-through hole,
/// for every quality and both themes, mirrored or not.
#[test]
fn the_built_creature_shows_its_porthole() {
    let Some(device) = MTLCreateSystemDefaultDevice() else {
        eprintln!("no Metal device: skipped");
        return;
    };
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(crate::creature::asset::DEV_PATH);
    if !path.is_file() {
        eprintln!("no built creature: skipped");
        return;
    }
    let asset = CreatureAsset::load(&path).unwrap();
    let mut renderer = Renderer::new(&device, &asset).unwrap();
    // The window at size 1 is 180 x 225 pt and its pad 27 under the
    // ground; at 1x, 1 px = 1 pt.
    let (width, height) = (180u32, 225u32 + PAD);
    renderer.set_offset(glam::Vec2::new(0.0, PAD as f32));
    for facing in [1.0, -1.0] {
        let scene = CreatureScene {
            facing,
            ..CreatureScene::default()
        };
        let frame = Animator::new(&asset).update(1.0 / 30.0, &scene);
        for quality in [Quality::Battery, Quality::Balanced, Quality::Effects] {
            for theme in [Theme::Light, Theme::Dark] {
                let settings = RenderSettings {
                    quality,
                    theme,
                    ..RenderSettings::default()
                };
                let bgra = render_offscreen(&device, width, height, |buffer, target| {
                    renderer.draw(buffer, target, &frame, &settings)
                })
                .unwrap();
                let at = |x: u32, y_up: f32| {
                    let y = height - 1 - PAD - (y_up * 150.0) as u32;
                    let o = ((y * width + x) * 4) as usize;
                    [bgra[o], bgra[o + 1], bgra[o + 2], bgra[o + 3]]
                };
                // The hole's centre is 0.31 m up; the crown 0.62 m.
                assert_eq!(
                    at(90, 0.31),
                    [0, 0, 0, 0],
                    "{quality:?} {theme:?}: the hole is empty"
                );
                assert_eq!(
                    at(90, 0.66)[3],
                    255,
                    "{quality:?} {theme:?}: the crown is opaque"
                );
                assert_eq!(at(2, 1.4), [0, 0, 0, 0], "the corner is empty");
                // The body reads as its palette colour, blue over red.
                let crown = at(70, 0.70);
                assert!(
                    crown[0] > crown[2],
                    "{quality:?} {theme:?}: periwinkle {crown:?}"
                );
            }
        }
    }
}

/// Caillou, when its asset is built: an opaque stone of its variant's
/// warm grey (not lit through, not tinted by its crystals), crystals of its
/// crystal colour over it, for every variant, quality and theme.
#[test]
fn caillou_is_a_stone_with_crystals() {
    let Some(device) = MTLCreateSystemDefaultDevice() else {
        eprintln!("no Metal device: skipped");
        return;
    };
    let kind = &crate::creature::kind::CAILLOU;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(kind.dev_path());
    if !path.is_file() {
        eprintln!("no built caillou: skipped");
        return;
    }
    let asset = CreatureAsset::load(&path).unwrap();
    let mut renderer = Renderer::new(&device, &asset).unwrap();
    assert!(
        renderer.meshes.iter().all(|m| !m.thickness),
        "nothing to see through"
    );
    assert!(renderer.meshes.iter().any(|m| m.shader == Shader::Crystal));
    let (width, height) = (180u32, 225u32 + PAD);
    renderer.set_offset(glam::Vec2::new(0.0, PAD as f32));
    let frame = Animator::new(&asset).update(1.0 / 30.0, &CreatureScene::default());
    for variant in kind.variants {
        for quality in [Quality::Battery, Quality::Balanced] {
            for theme in [Theme::Light, Theme::Dark] {
                let settings = RenderSettings {
                    quality,
                    theme,
                    palette: variant.palette,
                    ..RenderSettings::default()
                };
                let bgra = render_offscreen(&device, width, height, |buffer, target| {
                    renderer.draw(buffer, target, &frame, &settings)
                })
                .unwrap();
                let rgba = |x: u32, y_up: f32| {
                    let y = height - 1 - PAD - (y_up * 150.0) as u32;
                    let o = ((y * width + x) * 4) as usize;
                    [bgra[o + 2], bgra[o + 1], bgra[o], bgra[o + 3]].map(i32::from)
                };
                let what = format!("{} {quality:?} {theme:?}", variant.id);
                // The stone between the eyes and the mouth: opaque, near
                // its own colour, far less saturated than its crystals.
                let stone = rgba(90, 0.40);
                assert_eq!(stone[3], 255, "{what}: opaque {stone:?}");
                let [r, g, b] = variant.palette.body.map(i32::from);
                let off = (stone[0] - r).abs() + (stone[1] - g).abs() + (stone[2] - b).abs();
                assert!(off < 120, "{what}: the stone's colour {stone:?}");
                let spread =
                    |c: [i32; 4]| c[..3].iter().max().unwrap() - c[..3].iter().min().unwrap();
                let own = r.max(g).max(b) - r.min(g).min(b);
                assert!(
                    spread(stone) < own + 25,
                    "{what}: as grey as its stone {stone:?}"
                );
                // The tallest crystal's middle: its colour, saturated.
                let crystal = (0..9)
                    .map(|i| rgba(90, 0.68 + 0.01 * i as f32))
                    .filter(|c| c[3] == 255)
                    .max_by_key(|c| spread(*c));
                let crystal = crystal.unwrap_or_else(|| panic!("{what}: no crystal"));
                assert!(spread(crystal) > spread(stone) + 30, "{what}: {crystal:?}");
            }
        }
    }
}

/// Tiggy, when its asset is built: opaque plush fur, nothing seen through
/// and no ripples, its own fur, whisker and eye shaders; a cream belly
/// (never the dark core a thickness pass would show), its fur, its
/// stripes, for every variant, quality and theme.
#[test]
fn tiggy_is_plush_fur() {
    let Some(device) = MTLCreateSystemDefaultDevice() else {
        eprintln!("no Metal device: skipped");
        return;
    };
    let kind = &crate::creature::kind::TIGGY;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(kind.dev_path());
    if !path.is_file() {
        eprintln!("no built tiggy: skipped");
        return;
    }
    let asset = CreatureAsset::load(&path).unwrap();
    let mut renderer = Renderer::new(&device, &asset).unwrap();
    assert!(
        renderer.meshes.iter().all(|m| !m.thickness),
        "nothing to see through"
    );
    assert!(
        renderer.meshes.iter().all(|m| m.info.options[0] == 0.0),
        "fur does not ripple"
    );
    for shader in [Shader::Fur, Shader::Whisker, Shader::FurEye] {
        assert!(
            renderer.meshes.iter().any(|m| m.shader == shader),
            "{shader:?}"
        );
    }
    assert!(!renderer.meshes.iter().any(|m| m.shader == Shader::Jelly));
    let (width, height) = (180u32, 225u32 + PAD);
    renderer.set_offset(glam::Vec2::new(0.0, PAD as f32));
    let frame = Animator::new(&asset).update(1.0 / 30.0, &CreatureScene::default());
    for variant in kind.variants {
        for quality in [Quality::Battery, Quality::Balanced] {
            for theme in [Theme::Light, Theme::Dark] {
                let settings = RenderSettings {
                    quality,
                    theme,
                    palette: variant.palette,
                    ..RenderSettings::default()
                };
                let bgra = render_offscreen(&device, width, height, |buffer, target| {
                    renderer.draw(buffer, target, &frame, &settings)
                })
                .unwrap();
                let rgba = |x: u32, y_up: f32| {
                    let y = height - 1 - PAD - (y_up * 150.0) as u32;
                    let o = ((y * width + x) * 4) as usize;
                    [bgra[o + 2], bgra[o + 1], bgra[o], bgra[o + 3]].map(i32::from)
                };
                let what = format!("{} {quality:?} {theme:?}", variant.id);
                let near = |c: [i32; 4], to: [u8; 3]| {
                    c.iter()
                        .zip(to)
                        .map(|(a, b)| (a - i32::from(b)).abs())
                        .sum::<i32>()
                };
                let belly = rgba(90, 0.25);
                assert_eq!(belly[3], 255, "{what}: opaque {belly:?}");
                assert!(
                    near(belly, variant.palette.lining) < 150,
                    "{what}: a cream belly {belly:?}"
                );
                // Its flank, its fur's colour, lit.
                let flank = rgba(64, 0.30);
                assert_eq!(flank[3], 255, "{what}: opaque {flank:?}");
                assert!(
                    near(flank, variant.palette.body) < 110,
                    "{what}: its fur {flank:?}"
                );
            }
        }
    }
}

#[test]
fn melow_is_a_fruit_in_sunglasses() {
    let Some(device) = MTLCreateSystemDefaultDevice() else {
        eprintln!("no Metal device: skipped");
        return;
    };
    let kind = &crate::creature::kind::MELOW;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(kind.dev_path());
    if !path.is_file() {
        eprintln!("no built melow: skipped");
        return;
    }
    let asset = CreatureAsset::load(&path).unwrap();
    let mut renderer = Renderer::new(&device, &asset).unwrap();
    assert!(
        renderer.meshes.iter().all(|m| !m.thickness),
        "nothing to see through"
    );
    assert!(
        renderer.meshes.iter().all(|m| m.info.options[0] == 0.0),
        "a rind does not ripple"
    );
    for shader in [Shader::Rind, Shader::RindEye, Shader::Lens] {
        assert!(
            renderer.meshes.iter().any(|m| m.shader == shader),
            "{shader:?}"
        );
    }
    assert!(!renderer.meshes.iter().any(|m| m.shader == Shader::Jelly));
    let (width, height) = (180u32, 225u32 + PAD);
    renderer.set_offset(glam::Vec2::new(0.0, PAD as f32));
    let frame = Animator::new(&asset).update(1.0 / 30.0, &CreatureScene::default());
    let mut clear = frame.clone();
    clear.face.glasses_clear = 1.0;
    let near = |c: [i32; 4], to: [u8; 3]| {
        c.iter()
            .zip(to)
            .map(|(a, b)| (a - i32::from(b)).abs())
            .sum::<i32>()
    };
    for variant in kind.variants {
        for quality in [Quality::Battery, Quality::Balanced] {
            for theme in [Theme::Light, Theme::Dark] {
                let settings = RenderSettings {
                    quality,
                    theme,
                    palette: variant.palette,
                    ..RenderSettings::default()
                };
                let mut draw = |frame: &CreatureFrame| {
                    render_offscreen(&device, width, height, |buffer, target| {
                        renderer.draw(buffer, target, frame, &settings)
                    })
                    .unwrap()
                };
                let (worn, seen) = (draw(&frame), draw(&clear));
                let rgba = |bgra: &[u8], x: u32, y_up: f32| {
                    let y = height - 1 - PAD - (y_up * 150.0) as u32;
                    let o = ((y * width + x) * 4) as usize;
                    [bgra[o + 2], bgra[o + 1], bgra[o], bgra[o + 3]].map(i32::from)
                };
                let what = format!("{} {quality:?} {theme:?}", variant.id);
                // Its flank, its rind (or its stripe, or its net), lit.
                let flank = rgba(&worn, 64, 0.30);
                assert_eq!(flank[3], 255, "{what}: opaque {flank:?}");
                let rind = [
                    variant.palette.body,
                    variant.palette.freckle,
                    variant.palette.lining,
                ]
                .into_iter()
                .map(|c| near(flank, c))
                .min()
                .unwrap();
                assert!(rind < 150, "{what}: its rind {flank:?}");
                // A lens: mirror glass, a dark sea under its horizon and a
                // warm sunset over it, whatever the rind round it.
                let sea = rgba(&worn, 103, 0.49);
                assert_eq!(sea[3], 255, "{what}: opaque {sea:?}");
                assert!(
                    sea[0] + sea[1] + sea[2] < 3 * 70,
                    "{what}: a dark sea in the lens {sea:?}"
                );
                let sunset = rgba(&worn, 103, 0.555);
                assert!(
                    sunset[0] > 90 && sunset[0] > sunset[2] + 30,
                    "{what}: a sunset in the lens {sunset:?}"
                );
                // See-through, the eye behind shows.
                let lens = rgba(&worn, 107, 0.56);
                let through = rgba(&seen, 107, 0.56);
                assert!(
                    near(through, [lens[0], lens[1], lens[2]].map(|c| c as u8)) > 30,
                    "{what}: the eye through the lens {through:?} against {lens:?}"
                );
            }
        }
    }
}

#[test]
fn sprig_is_a_potted_plant() {
    let Some(device) = MTLCreateSystemDefaultDevice() else {
        eprintln!("no Metal device: skipped");
        return;
    };
    let kind = &crate::creature::kind::SPRIG;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(kind.dev_path());
    if !path.is_file() {
        eprintln!("no built sprig: skipped");
        return;
    }
    let asset = CreatureAsset::load(&path).unwrap();
    let mut renderer = Renderer::new(&device, &asset).unwrap();
    assert!(
        renderer.meshes.iter().all(|m| !m.thickness),
        "nothing to see through"
    );
    assert!(
        renderer.meshes.iter().all(|m| m.info.options[0] == 0.0),
        "clay does not ripple"
    );
    for shader in [Shader::Plant, Shader::PlantEye] {
        assert!(
            renderer.meshes.iter().any(|m| m.shader == shader),
            "{shader:?}"
        );
    }
    // Its own all through: none of the jelly's, none of Melow's.
    assert!(
        renderer
            .meshes
            .iter()
            .all(|m| matches!(m.shader, Shader::Plant | Shader::PlantEye)),
        "{:?}",
        renderer.meshes.iter().map(|m| m.shader).collect::<Vec<_>>()
    );
    let (width, height) = (180u32, 225u32 + PAD);
    renderer.set_offset(glam::Vec2::new(0.0, PAD as f32));
    let frame = Animator::new(&asset).update(1.0 / 30.0, &CreatureScene::default());
    let near = |c: [i32; 4], to: [u8; 3]| {
        c.iter()
            .zip(to)
            .map(|(a, b)| (a - i32::from(b)).abs())
            .sum::<i32>()
    };
    for variant in kind.variants {
        for quality in [Quality::Battery, Quality::Balanced] {
            for theme in [Theme::Light, Theme::Dark] {
                let settings = RenderSettings {
                    quality,
                    theme,
                    palette: variant.palette,
                    ..RenderSettings::default()
                };
                let bgra = render_offscreen(&device, width, height, |buffer, target| {
                    renderer.draw(buffer, target, &frame, &settings)
                })
                .unwrap();
                let rgba = |x: u32, y_up: f32| {
                    let y = height - 1 - PAD - (y_up * 150.0) as u32;
                    let o = ((y * width + x) * 4) as usize;
                    [bgra[o + 2], bgra[o + 1], bgra[o], bgra[o + 3]].map(i32::from)
                };
                let what = format!("{} {quality:?} {theme:?}", variant.id);
                // Its pot's flank, its clay (never the jelly's gummy brown).
                let flank = rgba(70, 0.30);
                assert_eq!(flank[3], 255, "{what}: opaque {flank:?}");
                assert!(
                    near(flank, variant.palette.body) < 150,
                    "{what}: its pot {flank:?} for {:?}",
                    variant.palette.body
                );
            }
        }
    }
}

/// A whisker's ribbon: each vertex knows the way from the ribbon's middle
/// to it, its partner across (not its twin on the other face, nor the next
/// along) the other way.
#[test]
fn a_whiskers_vertices_find_their_partner_across() {
    let vertex = |x: f32, y: f32, z: f32| GpuVertex {
        position: [x, y, z],
        ..GpuVertex::default()
    };
    // Two faces 0.8 mm apart in z, the ribbon 4 mm wide in y, 2 cm along x.
    let mut vertices = Vec::new();
    for z in [0.5, 0.5008] {
        for x in [0.0, 0.02] {
            vertices.push(vertex(x, 0.002, z));
            vertices.push(vertex(x, -0.002, z));
        }
    }
    hairline(&mut vertices);
    for v in &vertices {
        let [dx, dy] = v.uv1;
        assert!(dx.abs() < 1e-6, "across, not along: {dx}");
        assert!((dy.abs() - 0.002).abs() < 1e-6, "half the width: {dy}");
        assert_eq!(dy > 0.0, v.position[1] > 0.0, "out from the middle");
    }
}

/// A limb's tile is the one its triangles lie in, even for a vertex on a
/// tile's border (a tube's seam).
#[test]
fn a_seam_vertex_keeps_its_triangles_tile() {
    let vertex = |u: f32, v: f32| GpuVertex {
        uv0: [u, v],
        ..GpuVertex::default()
    };
    // An arm's last column at u 0.75 (the border with the paw's tile), and
    // a paw's first, also at 0.75.
    let mut vertices = vec![
        vertex(0.70, 0.30),
        vertex(0.75, 0.30),
        vertex(0.75, 0.35),
        vertex(0.75, 0.30),
        vertex(0.80, 0.30),
        vertex(0.75, 0.35),
    ];
    atlas_tiles(&mut vertices, &[0, 1, 2, 3, 4, 5], 0.25);
    assert!(
        vertices[..3].iter().all(|v| v.uv1 == [0.5, 0.25]),
        "the arm's"
    );
    assert!(
        vertices[3..].iter().all(|v| v.uv1 == [0.75, 0.25]),
        "the paw's"
    );
}

#[test]
fn the_target_is_read_back_from_the_gpu_in_rgba_order() {
    let Some(device) = MTLCreateSystemDefaultDevice() else {
        eprintln!("no Metal device: skipped");
        return;
    };
    // Opaque orange, so a buffer left as it was (zeros) cannot pass.
    let orange = MTLClearColor {
        red: 1.0,
        green: 0.5,
        blue: 0.0,
        alpha: 1.0,
    };
    let bgra = render_offscreen(&device, 4, 2, |command_buffer, target| {
        clear(command_buffer, target, orange)
    })
    .unwrap();
    assert_eq!(bgra.len(), 4 * 2 * 4);
    for px in bgra.as_chunks::<4>().0 {
        assert_eq!(*px, [0, 128, 255, 255], "B, G, R, A");
    }
    assert_eq!(straight_rgba(&bgra)[..4], [255, 128, 0, 255]);
}

#[test]
fn premultiplied_pixels_are_unmultiplied() {
    // BGRA premultiplied: half-transparent pure red is (0, 0, 128, 128).
    assert_eq!(straight_rgba(&[0, 0, 128, 128]), [255, 0, 0, 128]);
    assert_eq!(straight_rgba(&[9, 9, 9, 0]), [0, 0, 0, 0]);
}

#[test]
fn an_empty_target_is_an_error() {
    let asset = CreatureAsset::from_glb(FIXTURE).unwrap();
    let frame = Animator::new(&asset).update(0.0, &CreatureScene::default());
    let path = std::env::temp_dir().join("wibble-never-written.png");
    assert!(render_to_png(&asset, &frame, &RenderSettings::default(), 0, 10, &path).is_err());
}

/// Each window gets a share of one compiled renderer: it draws the same
/// picture, with its own targets, at its own size.
#[test]
fn a_shared_renderer_draws_the_same_picture() {
    let Some(device) = MTLCreateSystemDefaultDevice() else {
        eprintln!("no Metal device: skipped");
        return;
    };
    let asset = CreatureAsset::from_glb(FIXTURE).unwrap();
    let frame = Animator::new(&asset).update(1.0 / 30.0, &CreatureScene::default());
    let settings = RenderSettings::default();
    let mut first = Renderer::new(&device, &asset).unwrap();
    let mut second = first.share();
    let draw = |renderer: &mut Renderer, width, height| {
        render_offscreen(&device, width, height, |buffer, target| {
            renderer.draw(buffer, target, &frame, &settings)
        })
        .unwrap()
    };
    let a = draw(&mut first, 64, 80);
    let b = draw(&mut second, 64, 80);
    assert_eq!(a, b);
    // A different size (a Retina window) does not disturb the other.
    assert_eq!(draw(&mut second, 128, 160).len(), 128 * 160 * 4);
    assert_eq!(draw(&mut first, 64, 80), a);
}

/// A bubble blown inside the crown (the proud bubble starts there) is drawn
/// over the body, never hidden by it; a drop in the same place is.
#[test]
fn a_bubble_in_the_crown_shows_over_the_body() {
    let Some(device) = MTLCreateSystemDefaultDevice() else {
        eprintln!("no Metal device: skipped");
        return;
    };
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(crate::creature::asset::DEV_PATH);
    if !path.is_file() {
        eprintln!("no built creature: skipped");
        return;
    }
    use crate::creature::frame::{ParticleKind, ParticleSpawn};
    let asset = CreatureAsset::load(&path).unwrap();
    let still = Animator::new(&asset).update(1.0 / 30.0, &CreatureScene::default());
    let (width, height) = (180u32, 225u32 + PAD);
    let picture = |kind: Option<ParticleKind>| {
        let mut renderer = Renderer::new(&device, &asset).unwrap();
        renderer.set_offset(glam::Vec2::new(0.0, PAD as f32));
        let mut born = still.clone();
        born.particles = kind
            .into_iter()
            .map(|kind| ParticleSpawn {
                kind,
                // High in the crown: a drop falls 16 cm in the 0.25 s step
                // and stays above the hole.
                position: glam::Vec3::new(0.0, 0.72, 0.05),
                velocity: glam::Vec3::ZERO,
                size: 0.14,
                life: 3.0,
                seed: 9,
                glyph: Some('!'),
            })
            .collect();
        let mut draw = |frame: &CreatureFrame, time: f32| {
            let settings = RenderSettings {
                time,
                ..RenderSettings::default()
            };
            render_offscreen(&device, width, height, |buffer, target| {
                renderer.draw(buffer, target, frame, &settings)
            })
            .unwrap()
        };
        draw(&born, 0.0);
        // Grown to its size.
        draw(&still, 0.3)
    };
    let changed = |a: &[u8], b: &[u8]| {
        a.as_chunks::<4>()
            .0
            .iter()
            .zip(b.as_chunks::<4>().0)
            .filter(|(p, q)| p.iter().zip(q.iter()).any(|(x, y)| x.abs_diff(*y) > 12))
            .count()
    };
    let plain = picture(None);
    let bubble = picture(Some(ParticleKind::ProudBubble));
    // About a third of its 21 px disc at least: its rim, highlights, glyph.
    assert!(
        changed(&plain, &bubble) > 100,
        "the bubble shows: {} pixels",
        changed(&plain, &bubble)
    );
    let drop = picture(Some(ParticleKind::Droplet));
    assert_eq!(
        changed(&plain, &drop),
        0,
        "a drop inside the body is hidden"
    );
}

/// A mask file the renderer cannot use leaves the creature without masks
/// (said on stderr) instead of failing; grey and 16 bit files are read.
#[test]
fn masks_in_other_formats_are_read_or_skipped() {
    let Some(device) = MTLCreateSystemDefaultDevice() else {
        eprintln!("no Metal device: skipped");
        return;
    };
    let dir = std::env::temp_dir().join(format!("wibble-masks-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let masks = dir.join("jelly_masks.png");
    let mut asset = CreatureAsset::from_glb(FIXTURE).unwrap();
    asset.path = Some(dir.join("jelly.glb"));

    // Grey, 16 bit.
    {
        let file = std::fs::File::create(&masks).unwrap();
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), 4, 4);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Sixteen);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[0x80; 4 * 4 * 2]).unwrap();
    }
    load_mask(&device, &masks).expect("a grey 16 bit mask loads");
    assert!(Renderer::new(&device, &asset).is_ok());

    // Not a PNG at all.
    std::fs::write(&masks, b"not a png").unwrap();
    assert!(load_mask(&device, &masks).is_err());
    assert!(
        Renderer::new(&device, &asset).is_ok(),
        "a bad mask does not stop the creature"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn grey_masks_fill_the_colour_channels() {
    assert_eq!(mask_rgba(&[7, 9], 2), [7, 7, 7, 9]);
    assert_eq!(mask_rgba(&[5], 1), [5, 5, 5, 0]);
    assert_eq!(mask_rgba(&[1, 2, 3], 3), [1, 2, 3, 0]);
}

/// A theme change sweeps out from the hole: half way, the flank by the hole
/// wears the new theme and the crown still the old one.
#[test]
fn a_recolor_sweeps_out_from_the_hole() {
    let Some(device) = MTLCreateSystemDefaultDevice() else {
        eprintln!("no Metal device: skipped");
        return;
    };
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(crate::creature::asset::DEV_PATH);
    if !path.is_file() {
        eprintln!("no built creature: skipped");
        return;
    }
    let asset = CreatureAsset::load(&path).unwrap();
    let mut renderer = Renderer::new(&device, &asset).unwrap();
    renderer.set_offset(glam::Vec2::new(0.0, PAD as f32));
    let frame = Animator::new(&asset).update(1.0 / 30.0, &CreatureScene::default());
    let (width, height) = (180, 225 + PAD);
    let mut shot = |progress: Option<f32>| {
        let settings = RenderSettings {
            palette: crate::creature::palette::MATCHA,
            recolor: progress.map(|progress| Recolor {
                from: crate::creature::palette::PERIWINKLE,
                progress,
            }),
            ..RenderSettings::default()
        };
        let bgra = render_offscreen(&device, width, height, |buffer, target| {
            renderer.draw(buffer, target, &frame, &settings)
        })
        .unwrap();
        let at = |x: u32, y_up: f32| {
            let y = height - 1 - PAD - (y_up * 150.0) as u32;
            let o = ((y * width + x) * 4) as usize;
            [bgra[o], bgra[o + 1], bgra[o + 2]]
        };
        // Blue over green is the periwinkle, green over blue the matcha.
        let green = |[b, g, _]: [u8; 3]| g > b;
        (green(at(122, 0.31)), green(at(70, 0.70)))
    };
    assert_eq!(shot(Some(0.0)), (false, false), "not started");
    assert_eq!(shot(Some(0.6)), (true, false), "half way");
    assert_eq!(shot(Some(1.1)), (true, true), "done");
    assert_eq!(shot(None), (true, true), "no recolor");
}

/// Caillou's crystals lit: their halo fades smoothly to nothing round
/// them on a light desktop, no circle where it ends and no stepped rings.
#[test]
fn the_crystals_halo_fades_out_smoothly() {
    let Some(device) = MTLCreateSystemDefaultDevice() else {
        eprintln!("no Metal device: skipped");
        return;
    };
    let kind = &crate::creature::kind::CAILLOU;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(kind.dev_path());
    if !path.is_file() {
        eprintln!("no built caillou: skipped");
        return;
    }
    let asset = CreatureAsset::load(&path).unwrap();
    let mut renderer = Renderer::new(&device, &asset).unwrap();
    let (width, height) = (180u32, 225u32 + PAD);
    renderer.set_offset(glam::Vec2::new(0.0, PAD as f32));
    let mut frame = Animator::new(&asset).update(1.0 / 30.0, &CreatureScene::default());
    frame.face.freckles = 1.0;
    let mut bgra = Vec::new();
    // The light eases up over a few frames.
    for i in 0..20 {
        let settings = RenderSettings {
            theme: Theme::Light,
            palette: kind.variants[0].palette,
            time: i as f32 / 30.0,
            ..RenderSettings::default()
        };
        bgra = render_offscreen(&device, width, height, |buffer, target| {
            renderer.draw(buffer, target, &frame, &settings)
        })
        .unwrap();
    }
    // Out from the middle over the crystals, along a row above them.
    let y = height - 1 - PAD - (0.86 * 150.0) as u32;
    let alpha: Vec<i32> = (90..width)
        .map(|x| i32::from(bgra[((y * width + x) * 4 + 3) as usize]))
        .collect();
    assert!(alpha[0] > 12, "a halo over the crystals: {alpha:?}");
    for pair in alpha.windows(2) {
        assert!(
            !(pair[0] > 3 && pair[1] == 0),
            "no edge where the halo ends: {alpha:?}"
        );
        assert!(pair[1] <= pair[0] + 3, "it only fades outward: {alpha:?}");
    }
}

/// The toys, each in a window of its own: drawn where they stand, nothing
/// of the creature; a scrubbed suds bubble pops. Every kind built has the
/// meshes of each of its own toys.
#[test]
fn each_toy_is_drawn_in_its_own_window() {
    use crate::creature::frame::{ParticleKind, Toy, ToyPose};
    use crate::creature::kind::ToyPlay;
    if MTLCreateSystemDefaultDevice().is_none() {
        eprintln!("no Metal device: skipped");
        return;
    }
    for kind in crate::creature::kind::KINDS {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(kind.dev_path());
        if !path.is_file() {
            eprintln!("no built {}: skipped", kind.id);
            continue;
        }
        let asset = CreatureAsset::load(&path).unwrap();
        let (w, h) = (105u32, 206u32);
        let offscreen = Offscreen::new(w * 2, h * 2).unwrap();
        let mut renderer = Renderer::new(offscreen.device(), &asset).unwrap();
        assert!(renderer.has_toys(), "{}: toys", kind.id);
        assert!(renderer.has_every_toy(), "{}: every toy", kind.id);
        renderer.set_offset(Vec2::new(0.0, 18.0));
        let model = Mat4::from_translation(Vec3::new(w as f32 / 2.0, 0.0, 0.0))
            * Mat4::from_scale(Vec3::splat(150.0));
        let window = Vec2::new(w as f32, h as f32);
        let toys = kind.toys.iter().map(|toy| match toy.play {
            ToyPlay::Dish => Toy::dish(3),
            ToyPlay::Marble => Toy::Marble { look: toy.look },
            ToyPlay::Hiccup => Toy::Foam { left: 11 },
        });
        for toy in toys {
            let frame = toy_frame(vec![ToyPose::at(toy, Vec3::ZERO)], model);
            let drawn = offscreen
                .render_toys(&mut renderer, &frame, &RenderSettings::default(), window)
                .unwrap();
            let alpha = |x: u32, y: u32| drawn.rgba[((y * w * 2 + x) * 4 + 3) as usize];
            // Opaque just over the ground in the middle; empty up high.
            let ground = (h - 18) * 2;
            assert!(
                alpha(w, ground - 8) > 40,
                "{}: {toy:?} drawn on the ground",
                kind.id
            );
            // More than its shadow: drawn a few points up too (the
            // marble is glass).
            assert!(
                alpha(w, ground - 16) > 60,
                "{}: {toy:?} more than a shadow",
                kind.id
            );
            assert_eq!(alpha(w, 20), 0, "{}: {toy:?}: nothing up high", kind.id);
            assert_eq!(
                alpha(4, ground - 8),
                0,
                "{}: {toy:?}: nothing at the side",
                kind.id
            );
        }
        if !kind.plays(ToyPlay::Hiccup) {
            continue;
        }
        // Scrubbing pops the bubbles that go.
        let pile = |left| toy_frame(vec![ToyPose::at(Toy::Foam { left }, Vec3::ZERO)], model);
        assert!(renderer.foam_pops(&pile(11)).is_empty());
        let pops = renderer.foam_pops(&pile(8));
        assert_eq!(pops.len(), 3);
        assert!(pops.iter().all(|p| p.kind == ParticleKind::PopRing));
        let last = renderer.foam_pops(&pile(0));
        assert!(last.iter().any(|p| p.kind == ParticleKind::Sparkle));
    }
}

/// The rind's ribs (`rib_at` in `shaders/melow.metal`) lie where the build
/// carved them (`tools/blender/melow_spec.py`): as many, the seam's azimuth,
/// the melon's middle and half height; and the ting runs across the lenses
/// as wide as the build made them.
#[test]
fn melows_ribs_follow_its_build() {
    let spec_path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/blender/melow_spec.py");
    let Ok(spec) = std::fs::read_to_string(&spec_path) else {
        eprintln!("no melow build: skipped");
        return;
    };
    // The numbers after `<name> =` up to a `#`, brackets dropped.
    let spec_numbers = |name: &str| -> Vec<f32> {
        let line = spec
            .lines()
            .find(|l| l.starts_with(&format!("{name} ")))
            .unwrap_or_else(|| panic!("{name} in melow_spec.py"));
        let value = line.split('=').nth(1).unwrap().split('#').next().unwrap();
        value
            .trim_matches(|c: char| c.is_whitespace() || c == '(' || c == ')')
            .split(',')
            .map(|n| n.trim().parse().unwrap())
            .collect()
    };
    let shader = include_str!("shaders/melow.metal");
    let constant = |name: &str| -> f32 {
        let line = shader
            .lines()
            .find(|l| l.starts_with(&format!("constant float {name} =")))
            .unwrap_or_else(|| panic!("{name} in melow.metal"));
        line.split('=')
            .nth(1)
            .unwrap()
            .trim()
            .trim_end_matches(';')
            .parse()
            .unwrap()
    };
    let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
    assert!(near(constant("RIB_N"), spec_numbers("RIB_N")[0]));
    assert!(near(
        constant("RIB_SEAM"),
        spec_numbers("U_SEAM_DEG")[0].to_radians()
    ));
    assert!(near(constant("RIB_CENTER_Y"), spec_numbers("BODY_C")[2]));
    assert!(near(constant("RIB_HALF_HEIGHT"), spec_numbers("BODY_R")[2]));
    // The ting's sweep runs past the lenses' outer edges.
    assert!(near(
        constant("LENS_REACH"),
        spec_numbers("LENS_X")[0] + spec_numbers("LENS_W, LENS_H")[0] / 2.0
    ));
}
