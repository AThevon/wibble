//! Draws what keeps Wibble around, offscreen and from made-up states
//! (nothing of this Mac is read, no login item is touched): Settings ›
//! General › Startup with the login item off, on, held for approval, not
//! found by macOS, from a disk image and from the checkout, the menu bar
//! switch on and off; Settings › General › Updates from a disk image; and
//! the menu bar icon of each kind as macOS tints its template, on a light
//! and on a dark bar, at its size and four times larger. The menu bar's
//! menu cannot be drawn offscreen: its rows are printed, for each place
//! the wibble can be, in English and French.
//! `cargo run --example startup_snapshot` writes them in sRGB to
//! target/startup-snapshots/ (or the folder given).

use std::rc::Rc;

use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSApplication, NSColor, NSImageView, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::app::menu_bar::{Entry, Whereabouts, entries};
use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::{ControlKey, Module, Page, Value};
use wibble::modules::login::{Login, Sample};
use wibble::modules::testing::{self, TestHost};
use wibble::modules::{self};
use wibble::ui::design::Icon;
use wibble::ui::design::motion;
use wibble::ui::design::palette::Mode;
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail::flow::Place;
use wibble::ui::detail::{self, DetailHandlers, DetailWindow};
use wibble::ui::settings_page::{self, Given};
use wibble::ui::status_item;

const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
const CREATURE: NSPoint = NSPoint::new(330.0, 110.0);

fn tr(lang: Lang) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS, &i18n::welcome::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    Tr::new(lang, &tables)
}

fn write(dir: &str, name: &str, view: &NSView) {
    let png = detail::png(view).expect("draw the view");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write the snapshot");
    println!("{path}");
}

/// The creature module on a test host, its menu bar switch `menu_bar`.
fn creature(french: bool, menu_bar: bool) -> Box<dyn Module> {
    let mut host = TestHost::new("creature");
    if french {
        host = host.french();
    }
    let mut look: Box<dyn Module> = Box::new(modules::creature::Look::new());
    look.start(&mut host);
    if !menu_bar {
        testing::press(
            look.as_mut(),
            &mut host,
            ControlKey::new("menu_bar"),
            Value::Set(false),
        );
    }
    look
}

/// Settings on `page`, from `modules`' sections.
fn show(window: &DetailWindow, tr: &Tr, modules: &[&dyn Module], page: Page) {
    let sections: Vec<_> = modules.iter().map(|m| (m.id(), m.settings(tr))).collect();
    let given: Vec<Given<'_>> = sections
        .iter()
        .map(|(id, sections)| Given {
            module: id,
            problem: None,
            sections,
        })
        .collect();
    let groups = settings_page::arrange(&given, tr);
    window.restring(tr);
    window.settings().restring(tr);
    window.settings().render(&groups, Rc::new(|_, _| {}));
    window.settings().select_page(page);
}

/// The menu bar icons: each kind's template at its size and four times
/// larger, on a light bar then on a dark one, tinted as macOS does.
fn icons(mtm: MainThreadMarker) -> objc2::rc::Retained<NSView> {
    let kinds = ["jelly", "caillou", "tiggy", "melow", "sprig"];
    let (cell, big) = (96.0, 4.0 * status_item::SIDE);
    let width = cell * kinds.len() as f64;
    let band = 120.0;
    let board = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, 2.0 * band)),
    );
    board.setWantsLayer(true);
    for (row, (bar, tint)) in [
        (
            NSColor::colorWithWhite_alpha(0.93, 1.0),
            NSColor::blackColor(),
        ),
        (
            NSColor::colorWithWhite_alpha(0.13, 1.0),
            NSColor::whiteColor(),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let strip = NSView::initWithFrame(
            NSView::alloc(mtm),
            NSRect::new(
                NSPoint::new(0.0, band * (1 - row) as f64),
                NSSize::new(width, band),
            ),
        );
        strip.setWantsLayer(true);
        if let Some(layer) = strip.layer() {
            layer.setBackgroundColor(Some(&bar.CGColor()));
        }
        for (at, kind) in kinds.iter().enumerate() {
            let icon = Icon::kind(kind);
            for (side, y) in [(status_item::SIDE, 92.0), (big, 10.0)] {
                let image = status_item::template_at(icon, side);
                let view = NSImageView::imageViewWithImage(&image, mtm);
                view.setContentTintColor(Some(&tint));
                view.setFrame(NSRect::new(
                    NSPoint::new(at as f64 * cell + (cell - side) / 2.0, y),
                    NSSize::new(side, side),
                ));
                strip.addSubview(&view);
            }
        }
        board.addSubview(&strip);
    }
    board
}

fn main() {
    // Before any module exists: no watcher, no permission prompt.
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/startup-snapshots".into());
    std::fs::create_dir_all(&dir).expect("make the output folder");
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
    motion::force(Some(false));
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
    window.set_places(&[Place::Settings], &english);
    window.present_at(CREATURE, SCREEN);
    window.present_place(Place::Settings);
    window.pin_sky(Some(SkyPhase::Day));

    // General › Startup: each state of the login item.
    let states = [
        ("off", Sample::Off),
        ("on", Sample::On),
        ("needs-approval", Sample::NeedsApproval),
        ("not-found", Sample::NotFound),
        ("disk-image", Sample::DiskImage),
        ("checkout", Sample::Checkout),
    ];
    for (look, tr, mode, is_french) in [
        ("en-light", &english, Mode::Light, false),
        ("fr-dark", &french, Mode::Dark, true),
    ] {
        window.set_appearance(mode.appearance().as_deref());
        for (name, sample) in states {
            let look_module = creature(is_french, true);
            let login = Login::sample(sample);
            show(&window, tr, &[look_module.as_ref(), &login], Page::Startup);
            write(&dir, &format!("startup-{name}-{look}"), window.view());
        }
        // The menu bar icon turned off.
        let look_module = creature(is_french, false);
        let login = Login::sample(Sample::On);
        show(&window, tr, &[look_module.as_ref(), &login], Page::Startup);
        write(&dir, &format!("startup-no-menu-bar-{look}"), window.view());
        // General › Updates, from a disk image.
        let updates = modules::updates::Updates::sample_on_disk_image();
        show(&window, tr, &[&updates], Page::Updates);
        write(&dir, &format!("updates-disk-image-{look}"), window.view());
    }

    // The menu bar icons.
    let board = icons(mtm);
    write(&dir, "menu-bar-icons", &board);

    // The menu bar's menu, row by row.
    let check = ControlKey::new("check");
    for (lang, tr) in [("en", &english), ("fr", &french)] {
        for (place, whereabouts) in [
            ("out", Whereabouts::Out),
            ("hidden", Whereabouts::Hidden),
            ("welcome", Whereabouts::Welcome),
        ] {
            let updates = tr.get("updates.menu").to_string();
            println!("menu ({lang}, {place}):");
            for entry in entries(tr, whereabouts, Some((check, &updates))) {
                match entry {
                    Entry::Gap => println!("  ----"),
                    Entry::Do { title, .. } => println!("  {title}"),
                }
            }
        }
    }
}
