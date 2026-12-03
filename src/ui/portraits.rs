//! Small still portraits of the kinds of wibble, for the Settings chooser
//! (`Control::Kinds`): each kind at rest in its first colour variant, drawn
//! offscreen by the real pipeline (its asset, the `Animator`, the Metal
//! `Renderer`) on a worker thread, trimmed to the creature, and kept here
//! by kind id for the option rows to show ([`get`]). A kind without its
//! asset has none (it is not offered either).
//!
//! [`request`] starts the drawing once, when the chooser is first built
//! (never at launch: a wibble nobody looks at the chooser of compiles no
//! extra renderer); the main thread takes the results with [`collect`]
//! (the core, each tick until they are in), and every view that listens to
//! the palette redraws when one arrives.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use glam::Vec2;
use objc2_core_foundation::CFRetained;
use objc2_core_graphics::{
    CGBitmapContextCreate, CGBitmapContextCreateImage, CGColorSpace, CGImage, CGImageAlphaInfo,
    kCGColorSpaceSRGB,
};

use crate::creature::footprint::Footprint;
use crate::creature::kind::Kind;
use crate::creature::{CreatureAsset, CreatureScene};
use crate::motion::Animator;
use crate::render::{Offscreen, Quality, RenderSettings, Renderer, Theme};

/// Pixels per point the portraits are drawn at (sharp on a Retina display).
const SCALE: f32 = 2.0;
/// Seconds of rest before the still is taken: the breath settles.
const SETTLE: f32 = 1.2;
/// Transparent room kept round the creature when trimming, in pixels.
const MARGIN: usize = 6;

/// A portrait, straight-alpha RGBA rows from the top.
#[derive(Clone, Debug, PartialEq)]
pub struct Still {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

/// A portrait drawn on the worker thread, by kind id (`None`: it could not be).
type Drawn = (&'static str, Option<Still>);

thread_local! {
    static PORTRAITS: RefCell<HashMap<&'static str, CFRetained<CGImage>>> =
        RefCell::new(HashMap::new());
    static PENDING: RefCell<Option<Receiver<Drawn>>> =
        const { RefCell::new(None) };
    /// Kinds whose portrait could not be drawn: never asked again.
    static FAILED: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

/// The portrait of the kind `id`, once drawn.
pub fn get(id: &str) -> Option<CFRetained<CGImage>> {
    PORTRAITS.with(|portraits| portraits.borrow().get(id).cloned())
}

/// Keeps `still` as the portrait of the kind `id` (the snapshots give
/// theirs at once), and redraws the views that show it.
pub fn set(id: &'static str, still: &Still) {
    if keep(id, still) {
        crate::ui::design::palette::redraw();
    }
}

/// Keeps `still` as the portrait of `id`, without redrawing; true when kept.
fn keep(id: &'static str, still: &Still) -> bool {
    let Some(image) = image(still) else {
        return false;
    };
    PORTRAITS.with(|portraits| portraits.borrow_mut().insert(id, image));
    true
}

/// Starts drawing the portraits of the kinds called `ids` (unknown ones
/// left out), as [`request`].
pub fn request_ids<'a>(ids: impl IntoIterator<Item = &'a str>) {
    let kinds: Vec<&'static Kind> = ids
        .into_iter()
        .filter_map(crate::creature::kind::of)
        .collect();
    request(&kinds);
}

/// Starts drawing the portraits of `kinds` that are not drawn yet, on a
/// worker thread, once: a request while one runs changes nothing.
pub fn request(kinds: &[&'static Kind]) {
    if PENDING.with(|pending| pending.borrow().is_some()) {
        return;
    }
    let wanted: Vec<&'static Kind> = kinds
        .iter()
        .copied()
        .filter(|kind| get(kind.id).is_none())
        .filter(|kind| !FAILED.with(|failed| failed.borrow().contains(&kind.id)))
        .collect();
    if wanted.is_empty() {
        return;
    }
    let (sender, receiver) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("wibble-portraits".into())
        .spawn(move || {
            for kind in wanted {
                let still = objc2::rc::autoreleasepool(|_| draw(kind)).unwrap_or_else(|error| {
                    crate::log::warning!("portrait of {}: {error}", kind.id);
                    None
                });
                if sender.send((kind.id, still)).is_err() {
                    return;
                }
            }
        });
    match spawned {
        Ok(_) => PENDING.with(|pending| pending.replace(Some(receiver))),
        Err(error) => {
            crate::log::warning!("portraits: no thread to draw on: {error}");
            None
        }
    };
}

/// Takes the portraits drawn since the last call; true while some are
/// still to come. The views redraw once, after every borrow here is let
/// go: a view that lays out again may ask for portraits ([`request`]).
pub fn collect() -> bool {
    let mut drawn: Vec<Drawn> = Vec::new();
    let waiting = PENDING.with(|pending| {
        let mut pending = pending.borrow_mut();
        let Some(receiver) = pending.as_ref() else {
            return false;
        };
        loop {
            match receiver.try_recv() {
                Ok(item) => drawn.push(item),
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => {
                    *pending = None;
                    return false;
                }
            }
        }
    });
    let mut kept = false;
    for (id, still) in drawn {
        match still {
            Some(still) if keep(id, &still) => kept = true,
            _ => FAILED.with(|failed| failed.borrow_mut().push(id)),
        }
    }
    if kept {
        crate::ui::design::palette::redraw();
    }
    waiting
}

/// Draws the kind's portrait: `None` without its asset.
pub fn draw(kind: &Kind) -> Result<Option<Still>, String> {
    let Some(path) = kind.asset_path() else {
        return Ok(None);
    };
    let asset = CreatureAsset::load(&path)?;
    let palette = kind.variants[0].palette;
    draw_asset(&asset, palette).map(Some)
}

/// `asset` at rest in `palette`, trimmed to what it draws.
pub fn draw_asset(
    asset: &CreatureAsset,
    palette: crate::creature::Palette,
) -> Result<Still, String> {
    let footprint = Footprint::jelly(1.0);
    let canvas = footprint.canvas();
    let (width, height) = (
        (canvas.x as f32 * SCALE).round() as u32,
        (canvas.y as f32 * SCALE).round() as u32,
    );
    // The integrated GPU when there are two, as the creature's windows:
    // a portrait is no reason to wake the discrete one.
    let device = crate::ui::creature_view::low_power_device().ok_or("no Metal device")?;
    let offscreen = Offscreen::on(device, width, height)?;
    let mut renderer = Renderer::new(offscreen.device(), asset)?;
    renderer.set_offset(Vec2::new(0.0, footprint.pad as f32));
    let mut animator = Animator::new(asset);
    let scene = CreatureScene::default();
    let step = 1.0 / 30.0;
    let mut frame = animator.update(step, &scene);
    for _ in 0..(SETTLE / step) as usize {
        animator.update_into(step, &scene, &mut frame);
    }
    let settings = RenderSettings {
        theme: Theme::Light,
        quality: Quality::Balanced,
        size: 1.0,
        time: 2.0,
        palette,
        recolor: None,
    };
    let rendered = offscreen.render(&mut renderer, &frame, &settings, true)?;
    Ok(trim(&Still {
        width: width as usize,
        height: height as usize,
        rgba: rendered.rgba,
    }))
}

/// `still` cut to a square round what is not transparent, with a margin.
pub fn trim(still: &Still) -> Still {
    let (w, h) = (still.width, still.height);
    let alpha = |x: usize, y: usize| still.rgba[(y * w + x) * 4 + 3];
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if alpha(x, y) > 8 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    if x0 >= x1 || y0 >= y1 {
        return still.clone();
    }
    let side = (x1 - x0).max(y1 - y0) + 2 * MARGIN;
    let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
    let mut rgba = vec![0u8; side * side * 4];
    for y in 0..side {
        let sy = (cy + y).checked_sub(side / 2);
        for x in 0..side {
            let sx = (cx + x).checked_sub(side / 2);
            if let (Some(sx), Some(sy)) = (sx, sy)
                && sx < w
                && sy < h
            {
                let from = (sy * w + sx) * 4;
                let to = (y * side + x) * 4;
                rgba[to..to + 4].copy_from_slice(&still.rgba[from..from + 4]);
            }
        }
    }
    Still {
        width: side,
        height: side,
        rgba,
    }
}

/// `still` as an sRGB image.
fn image(still: &Still) -> Option<CFRetained<CGImage>> {
    if still.width == 0 || still.height == 0 {
        return None;
    }
    // Core Graphics draws premultiplied.
    let mut data: Vec<u8> = still
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| {
            let a = u16::from(p[3]);
            let k = |c: u8| ((u16::from(c) * a + 127) / 255) as u8;
            [k(p[0]), k(p[1]), k(p[2]), p[3]]
        })
        .collect();
    // SAFETY: an immutable constant Core Graphics exports.
    let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
    // SAFETY: `data` is width x height pixels of 4 bytes, alive for the
    // context's whole life (the image copies it).
    let context = unsafe {
        CGBitmapContextCreate(
            data.as_mut_ptr().cast(),
            still.width,
            still.height,
            8,
            still.width * 4,
            Some(&space),
            CGImageAlphaInfo::PremultipliedLast.0,
        )
    }?;
    CGBitmapContextCreateImage(Some(&context))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_portrait_that_failed_is_not_asked_again_and_collect_lets_go_first() {
        let (sender, receiver) = mpsc::channel();
        sender.send(("jelly", None)).unwrap();
        drop(sender);
        PENDING.with(|pending| pending.replace(Some(receiver)));
        // Nothing is still to come, and nothing is held: asking again here
        // (as a view laying out after a redraw does) must not panic.
        assert!(!collect());
        assert!(PENDING.with(|pending| pending.try_borrow_mut().is_ok()));
        assert!(FAILED.with(|failed| failed.borrow().contains(&"jelly")));
        request_ids(["jelly"]);
        assert!(PENDING.with(|pending| pending.borrow().is_none()));
    }

    #[test]
    fn a_still_is_trimmed_to_a_square_round_what_it_draws() {
        let (w, h) = (40, 30);
        let mut rgba = vec![0u8; w * h * 4];
        for y in 10..20 {
            for x in 5..9 {
                rgba[(y * w + x) * 4 + 3] = 255;
            }
        }
        let trimmed = trim(&Still {
            width: w,
            height: h,
            rgba,
        });
        assert_eq!(
            (trimmed.width, trimmed.height),
            (10 + 2 * MARGIN, 10 + 2 * MARGIN)
        );
        let opaque = trimmed
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] == 255)
            .count();
        assert_eq!(opaque, 40);
    }
}
