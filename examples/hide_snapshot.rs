//! The ways to tuck the creature away, drawn offscreen: the pocket with
//! its "Hide" pebble beside "See all" (two and four sample cards, compact,
//! light and dark, English and French), and the creature menu with its
//! "Hide for a while" submenu open, and "Come back" while it hides.
//! `cargo run --example hide_snapshot -- <out dir>` (default
//! target/hide-snapshots). A safe boot: nothing is asked of macOS.
//! `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`) draws them in that kind's habitat.

use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2::MainThreadOnly;
use objc2_app_kit::{NSAppearanceCustomization, NSApplication, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::{Art, Card, CardAction, ControlKey, Gauge, Tone};
use wibble::modules;
use wibble::ui::creature_menu::{CreatureMenu, Glyph, Input, Item, Key};
use wibble::ui::design::Icon;
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{Mode, Palette};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail;
use wibble::ui::pocket::{PocketHandlers, PocketLook, PocketWindow};
use wibble::ui::settings_page::SendInput;

const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
const HEAD: NSPoint = NSPoint::new(330.0, 250.0);

fn tr(lang: Lang) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    Tr::new(lang, &tables)
}

fn card(
    key: &'static str,
    title: &str,
    reading: &str,
    button: Option<&str>,
    art: Art,
) -> (&'static str, Card) {
    (
        key,
        Card {
            key: ControlKey::new(key),
            title: title.to_string(),
            reading: reading.to_string(),
            detail: None,
            tone: Tone::Calm,
            urgency: 0,
            actions: button
                .map(|b| CardAction::press(ControlKey::new("go"), b))
                .into_iter()
                .collect(),
            art,
        },
    )
}

fn cards(french: bool) -> Vec<(&'static str, Card)> {
    let t = |en: &'static str, fr: &'static str| if french { fr } else { en };
    vec![
        card(
            "timer",
            t("Timer", "Minuteur"),
            "25:00",
            Some(t("Start", "Lancer")),
            Art::gauge(Gauge::Ring {
                fill: 0.0,
                label: String::new(),
            })
            .with_icon(Icon::Timer),
        ),
        card(
            "battery",
            t("Battery", "Batterie"),
            "82%",
            None,
            Art::gauge(Gauge::Battery {
                level: 0.82,
                charging: false,
            })
            .with_icon(Icon::BatteryFull),
        ),
        card(
            "agenda",
            t("Next", "Ensuite"),
            t("Stand-up in 12 min", "Point dans 12 min"),
            None,
            Art::gauge(Gauge::Span {
                from: 0.05,
                to: 0.17,
            })
            .with_icon(Icon::Calendar),
        ),
        card(
            "note",
            t("Note", "Note"),
            t("Buy oat milk", "Acheter du lait d’avoine"),
            None,
            Art {
                icon: Some(Icon::Note),
                gauge: None,
            },
        ),
    ]
}

fn paint(board: &NSView, mode: Mode) {
    let palette = Palette::new(habitat::current(), 0, mode);
    board.setAppearance(mode.appearance().as_deref());
    if let Some(layer) = board.layer() {
        layer.setBackgroundColor(Some(&palette.sky(SkyPhase::Day)[1].cg()));
    }
}

fn write(dir: &str, name: &str, board: &NSView) {
    let png = detail::png(board).expect("draw");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write");
    println!("{path}");
}

fn pockets(mtm: MainThreadMarker, dir: &str) {
    for (lang, french) in [(Lang::En, false), (Lang::Fr, true)] {
        let tr = tr(lang);
        let nothing: Rc<dyn Fn()> = Rc::new(|| {});
        let pocket = PocketWindow::new(
            mtm,
            &tr,
            PocketHandlers {
                escape: nothing.clone(),
                resigned: nothing.clone(),
                see_all: nothing.clone(),
                settings: Rc::new(|_| {}),
                ask: Rc::new(|_| {}),
                press: Rc::new(|_| {}),
                talk: nothing.clone(),
            },
        );
        pocket.set_hide(nothing);
        let send: SendInput = Rc::new(|_, _| {});
        let board = NSView::initWithFrame(NSView::alloc(mtm), SCREEN);
        board.setWantsLayer(true);
        board.addSubview(pocket.view());
        let lang = if french { "fr" } else { "en" };
        for (count, compact) in [(4, false), (2, false), (2, true)] {
            pocket.set_look(PocketLook {
                compact,
                ..PocketLook::default()
            });
            pocket.render(&[], &[], &send);
            pocket.render(&cards(french)[..count], &[], &send);
            pocket.present_at(HEAD, SCREEN);
            for mode in Mode::ALL {
                paint(&board, mode);
                pocket.set_appearance(mode.appearance().as_deref());
                let view = pocket.view();
                board.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), view.frame().size));
                view.setFrameOrigin(NSPoint::new(0.0, 0.0));
                let shape = if compact { "compact" } else { "comfortable" };
                write(
                    dir,
                    &format!("pocket-{count}-{shape}-{lang}-{}", mode.name()),
                    &board,
                );
            }
        }
    }
}

fn menu_items(tr: &Tr, hidden: bool) -> Vec<Item> {
    let toys = [
        ("core.menu.dish", Glyph::Berry),
        ("core.menu.marble", Glyph::Marble),
        ("core.menu.hiccup", Glyph::Soap),
    ];
    let play = toys
        .iter()
        .map(|(key, glyph)| Item::action(tr.get(key), Some(*glyph), || {}))
        .collect();
    let mut items = vec![Item::submenu(
        tr.get("core.menu.play"),
        Some(Glyph::Play),
        play,
    )];
    if hidden {
        items.push(Item::action(
            tr.get("core.menu.come_back"),
            Some(Glyph::Peek),
            || {},
        ));
    } else {
        let lengths = [
            "core.menu.hide.quarter",
            "core.menu.hide.hour",
            "core.menu.hide.until_called",
        ];
        let hide = lengths
            .iter()
            .map(|key| Item::action(tr.get(key), None, || {}))
            .collect();
        items.push(Item::submenu(
            tr.get("core.menu.hide"),
            Some(Glyph::Peek),
            hide,
        ));
    }
    items.push(Item::gap());
    items.push(Item::action(
        tr.get("core.menu.settings"),
        Some(Glyph::Icon(Icon::Settings)),
        || {},
    ));
    items.push(Item::action(
        tr.get("core.menu.quit"),
        Some(Glyph::Quit),
        || {},
    ));
    items
}

fn menus(mtm: MainThreadMarker, dir: &str) {
    let open = [Key::Down, Key::Down, Key::Right];
    let creature = NSRect::new(NSPoint::new(330.0, 110.0), NSSize::new(120.0, 140.0));
    for (lang, name) in [(Lang::En, "en"), (Lang::Fr, "fr")] {
        let tr = tr(lang);
        for (hidden, keys, shot) in [(false, &open[..], "hide"), (true, &[][..], "come-back")] {
            for mode in Mode::ALL {
                let menu = CreatureMenu::new(mtm, Rc::new(|| {}));
                menu.set_items(menu_items(&tr, hidden), String::new());
                let board = NSView::initWithFrame(NSView::alloc(mtm), SCREEN);
                board.setWantsLayer(true);
                paint(&board, mode);
                let view = menu.view();
                board.addSubview(&view);
                let pointer = NSPoint::new(390.0, 200.0);
                menu.stage(creature, pointer, SCREEN);
                for key in keys {
                    menu.send(Input::Key(key.clone()));
                }
                let around = 24.0;
                let size = view.frame().size;
                board.setFrame(NSRect::new(
                    NSPoint::new(0.0, 0.0),
                    NSSize::new(size.width + 2.0 * around, size.height + 2.0 * around),
                ));
                view.setFrameOrigin(NSPoint::new(around, around));
                write(dir, &format!("menu-{shot}-{name}-{}", mode.name()), &board);
            }
        }
    }
}

fn main() {
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/hide-snapshots".into());
    std::fs::create_dir_all(&dir).expect("the output folder");
    let mtm = MainThreadMarker::new().expect("the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
    // `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`): drawn in that kind of wibble's habitat.
    if let Ok(kind) = std::env::var("WIBBLE_KIND") {
        wibble::ui::design::habitat::set_current(&kind);
    }
    motion::force(Some(false));
    pockets(mtm, &dir);
    menus(mtm, &dir);
}
