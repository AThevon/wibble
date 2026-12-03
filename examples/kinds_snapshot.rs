//! The kinds of wibble, drawn offscreen: Settings > Customize with the
//! "Your wibble" chooser (each kind's portrait drawn by the real renderer,
//! its character under its name), each kind chosen in turn (its four
//! colours in the colour choice), in light and dark, English and French,
//! and on a small screen; then for each kind but the jelly a reel of the
//! swap from the jelly to it through the app's own pieces (the behaviour's
//! burrow and come back, `CreatureStage::load`, its renderer shared as a
//! window takes it, the kind's temperament given as `app::swap` gives it),
//! as frames and a contact sheet (`swap-<kind>-sheet.png`).
//!
//! While the caillou's asset is not built, a stand-in plays it: the jelly's
//! GLB, meta and masks copied under the caillou's names into the output
//! folder (`creature::kind::pretend`), worn in the caillou's colours. Once
//! `assets/creatures/caillou/caillou.glb` is there, it is the one drawn.
//!
//! `cargo run --release --example kinds_snapshot -- <out dir>` (default
//! target/kinds-snapshots). A safe boot: nothing is asked of macOS.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use glam::Vec2;
use objc2::MainThreadMarker;
use objc2_app_kit::NSApplication;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::behavior::{Attention, Creature, Liveliness, Temperament, World};
use wibble::creature::footprint::Footprint;
use wibble::creature::kind::{self, CAILLOU, JELLY, Kind};
use wibble::creature::scene::{HideEdge, HidePhase};
use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::{Control, Input, Module, Page, Section, Value};
use wibble::modules::{self, testing::TestHost};
use wibble::render::{Offscreen, Quality, RenderSettings, Theme, write_png};
use wibble::ui::creature_view::{CreatureStage, Share};
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{self, Mode};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail::{self, DetailHandlers, DetailWindow};
use wibble::ui::portraits;
use wibble::ui::settings_page::{self, Given};

const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
const SMALL_SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(640.0, 500.0));
const CREATURE: NSPoint = NSPoint::new(330.0, 110.0);

fn tr(lang: Lang) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    Tr::new(lang, &tables)
}

/// The caillou's GLB, or a stand-in made from the jelly's in `out`.
fn caillou_or_stand_in(out: &Path) -> bool {
    if CAILLOU.available() {
        return true;
    }
    let jelly = JELLY
        .asset_path()
        .expect("the jelly's asset (run from the checkout)");
    let dir = out.join("stand-in");
    std::fs::create_dir_all(&dir).expect("the stand-in's folder");
    let beside = |name: &str| jelly.with_file_name(name);
    for (from, to) in [
        (JELLY.glb, CAILLOU.glb),
        (JELLY.meta, CAILLOU.meta),
        (JELLY.masks, CAILLOU.masks),
    ] {
        std::fs::copy(beside(from), dir.join(to)).expect("copy the stand-in");
    }
    kind::pretend(CAILLOU.id, Some(dir.join(CAILLOU.glb)));
    false
}

/// The creature module alone, started with both kinds there.
fn look() -> (Box<dyn Module>, TestHost) {
    let mut look: Box<dyn Module> = Box::new(modules::creature::Look::new());
    let mut host = TestHost::new(look.id());
    look.start(&mut host);
    look.poll(&mut host, Instant::now());
    (look, host)
}

/// Its Looks page, drawn on the page.
fn render(window: &DetailWindow, look: &dyn Module, tr: &Tr) {
    let sections: Vec<Section> = look
        .settings(tr)
        .into_iter()
        .filter(|s| s.page == Page::Looks)
        .collect();
    let given = [Given {
        module: "creature",
        problem: None,
        sections: &sections,
    }];
    let groups = settings_page::arrange(&given, tr);
    window.restring(tr);
    window.settings().restring(tr);
    window.settings().render(&groups, Rc::new(|_, _| {}));
}

fn write(dir: &Path, name: &str, window: &DetailWindow) {
    let png = detail::png(window.view()).expect("draw the window");
    let path = dir.join(format!("{name}.png"));
    std::fs::write(&path, png).expect("write the snapshot");
    println!("{}", path.display());
}

fn pages(mtm: MainThreadMarker, out: &Path) {
    let english = tr(Lang::En);
    let french = tr(Lang::Fr);
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let window = DetailWindow::new(
        mtm,
        &english,
        DetailHandlers {
            close: nothing.clone(),
            escape: nothing.clone(),
            resigned: nothing,
            talk: wibble::ui::talk_page::TalkHandlers {
                send: Rc::new(|_| {}),
                press: Rc::new(|_| {}),
            },
        },
    );
    window.pin_sky(Some(SkyPhase::Day));
    let (mut look, mut host) = look();
    for (chosen, who) in kind::offered().iter().map(|k| k.id).enumerate() {
        let key = look
            .settings(&english)
            .iter()
            .flat_map(|s| s.controls.clone())
            .find_map(|c| match c {
                Control::Kinds { key, .. } => Some(key),
                _ => None,
            })
            .expect("the chooser, with the kinds there");
        look.input(
            Input {
                key,
                value: Value::Pick(chosen),
            },
            &mut host,
        );
        let setup = host.setups.last().expect("a setup").clone();
        let wears = kind::of(setup.kind).expect("a kind");
        // The windows wear the chosen kind's habitat and colour.
        habitat::set_current(wears.id);
        palette::set_theme(wears.variant(setup.theme).id);
        window.take_habitat(false);
        for (screen, size) in [(SCREEN, ""), (SMALL_SCREEN, "-small")] {
            window.present_at(CREATURE, screen);
            for (lang, tr) in [("en", &english), ("fr", &french)] {
                render(&window, look.as_ref(), tr);
                for mode in Mode::ALL {
                    if !size.is_empty() && mode == Mode::Dark {
                        continue;
                    }
                    window.set_appearance(mode.appearance().as_deref());
                    let name = format!("customize-{who}-{lang}-{}{size}", mode.name());
                    write(out, &name, &window);
                }
            }
        }
    }
    habitat::set_current(JELLY.id);
}

/// The swap, frame by frame.
const FPS: f64 = 30.0;
/// The stage, points: the floor `FLOOR` up from its bottom.
const STAGE: (f32, f32) = (300.0, 260.0);
const FLOOR: f32 = 40.0;

struct Sheet {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

impl Sheet {
    fn new(width: usize, height: usize, rgb: [u8; 3]) -> Sheet {
        let mut rgba = Vec::with_capacity(width * height * 4);
        for _ in 0..width * height {
            rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
        Sheet {
            width,
            height,
            rgba,
        }
    }

    fn fill(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, rgb: [u8; 3]) {
        for y in y0..y1.min(self.height) {
            for x in x0..x1.min(self.width) {
                let o = (y * self.width + x) * 4;
                self.rgba[o..o + 3].copy_from_slice(&rgb);
            }
        }
    }

    /// `rgba` (straight alpha, `size`) with its top-left at `at`, nothing
    /// drawn below `floor` (rows from the top) when `cut`.
    fn blend(&mut self, rgba: &[u8], size: (usize, usize), at: (i64, i64), cut: Option<i64>) {
        for y in 0..size.1 {
            let sy = at.1 + y as i64;
            if sy < 0 || sy >= self.height as i64 || cut.is_some_and(|c| sy >= c) {
                continue;
            }
            for x in 0..size.0 {
                let sx = at.0 + x as i64;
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
                    let under = u32::from(*dst);
                    *dst = ((u32::from(*src) * a + under * (255 - a) + 127) / 255) as u8;
                }
            }
        }
    }

    fn paste(&mut self, other: &Sheet, at: (usize, usize)) {
        for y in 0..other.height {
            let o = ((at.1 + y) * self.width + at.0) * 4;
            let from = y * other.width * 4;
            self.rgba[o..o + other.width * 4]
                .copy_from_slice(&other.rgba[from..from + other.width * 4]);
        }
    }
}

fn reel(out: &Path, to: &'static Kind) {
    let scale = 2.0_f32;
    let footprint = Footprint::jelly(1.0);
    let canvas = footprint.canvas();
    let (w, h) = (
        (canvas.x as f32 * scale) as usize,
        (canvas.y as f32 * scale) as usize,
    );
    let offscreen = Offscreen::new(w as u32, h as u32).expect("Metal");
    let world = World::for_area(0.0, 1000.0, 800.0, &footprint);
    let start_x = 300.0;
    let mut creature = Creature::new(start_x, footprint, &Temperament::JELLY, 7);
    creature.set_liveliness(Liveliness::Calm);
    let jelly_palette = JELLY.variants[0].palette;
    let mut stage = CreatureStage::of_kind(&JELLY, jelly_palette);
    let frames_dir = out.join(format!("swap-{}-frames", to.id));
    std::fs::create_dir_all(&frames_dir).expect("the frames' folder");
    let mut renderer = None;
    let mut generation = u64::MAX;
    let mut cells: Vec<(f64, Sheet)> = Vec::new();
    let mut step = 0;
    let mut gone_at = None;
    let mut arrived_at = None;
    let ticks = (5.0 * FPS) as usize;
    for index in 0..ticks {
        let t = index as f64 / FPS;
        // The swap's steps, as `app::swap` takes them.
        let hiding = creature.hiding().map(|(_, phase)| phase);
        match step {
            0 if t >= 0.5 => {
                creature.hide(HideEdge::Bottom, false);
                step = 1;
            }
            1 if hiding == Some(HidePhase::Peeking) => {
                let variant = to.variant(0);
                stage.load(to, variant.palette);
                creature.set_temperament(to.temperament);
                gone_at = Some(t);
                step = 2;
            }
            2 if stage.ready() => {
                creature.come_back();
                step = 3;
            }
            3 if hiding.is_none() => {
                arrived_at = Some(t);
                step = 4;
            }
            _ => {}
        }
        creature.tick(1.0 / FPS, &world, Attention::default());
        let scene = creature.scene(Attention::default());
        stage.update(1.0 / FPS, &scene);
        // A window's share of the stage's renderer, made anew for each
        // creature, as `CreatureWindow` does.
        if generation != stage.generation() {
            renderer = None;
            generation = stage.generation();
        }
        if renderer.is_none() {
            renderer = match stage.renderer() {
                Share::Ready(mut r) => {
                    r.set_offset(Vec2::new(0.0, footprint.pad as f32));
                    Some(r)
                }
                Share::Compiling | Share::Unavailable => None,
            };
        }
        let mut cell = Sheet::new(
            (STAGE.0 * scale) as usize,
            (STAGE.1 * scale) as usize,
            [0xEE, 0xEC, 0xE6],
        );
        let floor_row = ((STAGE.1 - FLOOR) * scale) as usize;
        cell.fill(0, floor_row, cell.width, cell.height, [0xD8, 0xD4, 0xCA]);
        cell.fill(0, floor_row, cell.width, floor_row + 2, [0x9A, 0x94, 0x88]);
        if let (Some(renderer), Some(frame)) = (renderer.as_mut(), stage.frame()) {
            let settings = RenderSettings {
                theme: Theme::Light,
                quality: Quality::Balanced,
                size: 1.0,
                time: t as f32 + 2.0,
                palette: stage.palette(),
                recolor: None,
            };
            let rendered = offscreen
                .render(renderer, frame, &settings, true)
                .expect("render");
            let pos = creature.position();
            let left = ((pos.x as f32 - start_x as f32 + (STAGE.0 - canvas.x as f32) / 2.0) * scale)
                .round() as i64;
            let bottom = (STAGE.1 - FLOOR - pos.y as f32 + footprint.pad as f32) * scale;
            let top = bottom.round() as i64 - h as i64;
            let cut = creature.hiding().map(|_| floor_row as i64);
            cell.blend(&rendered.rgba, (w, h), (left, top), cut);
        }
        write_png(
            &frames_dir.join(format!("{index:04}.png")),
            cell.width as u32,
            cell.height as u32,
            &cell.rgba,
        )
        .expect("a frame");
        cells.push((t, cell));
    }
    // The contact sheet: every 4th frame from the start of the burrow.
    let picked: Vec<&(f64, Sheet)> = cells
        .iter()
        .filter(|(t, _)| *t >= 0.4)
        .step_by(4)
        .take(24)
        .collect();
    let cols = 6;
    let rows = picked.len().div_ceil(cols);
    let (cw, ch) = (picked[0].1.width, picked[0].1.height);
    let mut sheet = Sheet::new(cols * cw, rows * ch, [255, 255, 255]);
    for (i, (_, cell)) in picked.iter().enumerate() {
        sheet.paste(cell, ((i % cols) * cw, (i / cols) * ch));
    }
    let path = out.join(format!("swap-{}-sheet.png", to.id));
    write_png(&path, sheet.width as u32, sheet.height as u32, &sheet.rgba).expect("the sheet");
    println!("{}", path.display());
    println!(
        "swap to {}: underground and loaded at {:.2} s, landed at {:.2} s, at x {:.1} (started at {start_x})",
        to.id,
        gone_at.unwrap_or(f64::NAN),
        arrived_at.unwrap_or(f64::NAN),
        creature.position().x
    );
}

fn main() {
    wibble::safe_boot::force();
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "target/kinds-snapshots".into()),
    );
    std::fs::create_dir_all(&out).expect("make the output folder");
    let real = caillou_or_stand_in(&out);
    println!(
        "caillou: {}",
        if real {
            "its own asset"
        } else {
            "a stand-in (the jelly's GLB in the caillou's colours)"
        }
    );
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
    motion::force(Some(false));
    // The portraits as the app draws them, here at once.
    for kind in kind::offered() {
        let still = portraits::draw(kind)
            .expect("draw a portrait")
            .expect("its asset");
        let path = out.join(format!("portrait-{}.png", kind.id));
        write_png(&path, still.width as u32, still.height as u32, &still.rgba).expect("write");
        println!("{}", path.display());
        portraits::set(kind.id, &still);
    }
    pages(mtm, &out);
    if std::env::args().nth(2).as_deref() != Some("pages") {
        for to in kind::offered().into_iter().filter(|k| k.id != JELLY.id) {
            reel(&out, to);
        }
    }
}
