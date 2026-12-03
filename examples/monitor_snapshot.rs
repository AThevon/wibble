//! Draws the system module's live monitor and a pocket of every kind of
//! card offscreen, from made-up readings (not this Mac's): the monitor
//! busy and calm, in English and French, light and dark, on a small
//! screen; the pocket full of cards that each look like their helper
//! (the timer's ring, the battery as full as it is, the disk's bar, the
//! processor's last minutes, the next meeting on the hours ahead, the
//! coding agents' rings named "5 h" and "wk", their own icons), light
//! and dark, English and French, comfortable and compact, words first.
//! `cargo run --example monitor_snapshot` writes them in sRGB to
//! target/monitor-snapshots/ (or the folder given).
//!
//! It runs as a safe boot: the modules start on test hosts, so no watcher
//! starts and nothing asks macOS for a permission.
//! `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`) draws them in that kind's habitat.

use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2::MainThreadOnly;
use objc2_app_kit::{NSAppearanceCustomization, NSApplication, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::app::pocket::draw;
use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::pocket::{CardId, Density, Grid, Lead, Pocket, Profile, Slot, Tint};
use wibble::module::{Art, Card, CardAction, ControlKey, Gauge, Module, Panel, Tone, Value};
use wibble::modules::{self, testing, testing::TestHost};
use wibble::ui::design::Icon;
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{Mode, Palette};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail;
use wibble::ui::pocket::{PocketHandlers, PocketWindow};
use wibble::ui::settings_page::SendInput;

/// A 14-inch screen's visible frame, the creature near its bottom left.
const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
/// A small screen.
const SMALL_SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(640.0, 500.0));
const CREATURE: NSPoint = NSPoint::new(560.0, 110.0);

fn tr(lang: Lang) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    Tr::new(lang, &tables)
}

/// The pocket over the day's sky in `mode`, written as `name`.
fn write(dir: &str, name: &str, pocket: &PocketWindow, board: &NSView, mode: Mode) {
    let palette = Palette::new(habitat::current(), 0, mode);
    board.setAppearance(mode.appearance().as_deref());
    pocket.set_appearance(mode.appearance().as_deref());
    if let Some(layer) = board.layer() {
        layer.setBackgroundColor(Some(&palette.sky(SkyPhase::Day)[1].cg()));
    }
    let view = pocket.view();
    let size = view.frame().size;
    board.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
    view.setFrameOrigin(NSPoint::new(0.0, 0.0));
    let png = detail::png(board).expect("draw the pocket");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write the snapshot");
    println!("{path}");
}

/// A card made up for a helper that has no sample of its own.
fn card(key: &'static str, title: &str, reading: &str, detail: &str, art: Art) -> Card {
    Card {
        key: ControlKey::new(key),
        title: title.to_string(),
        reading: reading.to_string(),
        detail: (!detail.is_empty()).then(|| detail.to_string()),
        tone: Tone::Calm,
        urgency: 0,
        actions: Vec::new(),
        art,
    }
}

/// Every helper's cards, from the modules' samples where they have one,
/// made up for the others, in `lang`.
fn offered(tr: &Tr, french: bool, how: &str) -> Vec<(&'static str, Vec<Card>, Option<Panel>)> {
    use modules::{
        agenda::Agenda, agents::Agents, battery::Battery, clipboard::Clipboard,
        reminders::Reminders, system::System,
    };
    let t = |en: &'static str, fr: &'static str| if french { fr } else { en };
    let mut agents_host = TestHost::new("agents");
    if french {
        agents_host = agents_host.french();
    }
    let mut agents = Agents::sample(true);
    agents.start(&mut agents_host);
    testing::press(
        &mut agents,
        &mut agents_host,
        ControlKey::new("on"),
        Value::Set(true),
    );
    let system = match how {
        "calm" => System::sample_calm(),
        "hot" => System::sample_hot(),
        _ => System::sample(),
    };
    let real: Vec<(&'static str, Box<dyn Module>)> = vec![
        ("agenda", Box::new(Agenda::sample(french))),
        ("agents", Box::new(agents)),
        ("battery", Box::new(Battery::sample())),
        ("clipboard", Box::new(Clipboard::sample(french))),
        ("reminders", Box::new(Reminders::sample(french))),
        ("system", Box::new(system)),
    ];
    let mut all: Vec<(&'static str, Vec<Card>, Option<Panel>)> = real
        .iter()
        .map(|(id, module)| (*id, module.cards(tr), module.panel(tr)))
        .collect();
    let mut timer = card(
        "timer",
        t("Timer", "Minuteur"),
        "16:12",
        t("Running", "En cours"),
        Art::gauge(Gauge::Ring {
            fill: 0.35,
            label: String::new(),
        }),
    );
    timer.tone = Tone::Active;
    timer.actions = vec![
        CardAction::press(ControlKey::new("stop"), t("Stop", "Arrêter")),
        CardAction::press(ControlKey::new("less"), "-").icon(Icon::Minus),
        CardAction::press(ControlKey::new("more"), "+").icon(Icon::Plus),
    ];
    all.push(("timer", vec![timer], None));
    all.push((
        "disk",
        vec![card(
            "disk",
            t("Disk", "Disque"),
            t("Plenty of room", "De la place"),
            t(
                "212 GB free of 494 GB",
                "212\u{a0}Go libres sur 494\u{a0}Go",
            ),
            Art::gauge(Gauge::Bar { fill: 0.57 }),
        )],
        None,
    ));
    all.push((
        "network",
        vec![card(
            "network",
            t("Network", "Réseau"),
            t("Online", "En ligne"),
            t(
                "↓ 1.2\u{a0}MB/s  ↑ 40\u{a0}KB/s",
                "↓ 1,2\u{a0}Mo/s  ↑ 40\u{a0}Ko/s",
            ),
            Art::gauge(Gauge::Spark(
                (0..30)
                    .map(|i| {
                        let t = i as f32;
                        (0.35 + 0.25 * (t / 4.0).sin() + 0.1 * (t / 1.7).cos()).clamp(0.0, 1.0)
                    })
                    .collect(),
            )),
        )],
        None,
    ));
    all.push((
        "note",
        vec![card(
            "note",
            t("Note", "Note"),
            t("Call the vet", "Appeler le véto"),
            t("Written today", "Écrite aujourd’hui"),
            Art::default(),
        )],
        None,
    ));
    let mut awake = card(
        "keep_awake",
        t("Keep awake", "Rester éveillé"),
        t("Sleeps as usual", "Dort comme d’habitude"),
        "",
        Art::default(),
    );
    awake.actions = vec![CardAction::switch(
        ControlKey::new("on"),
        t("Keep awake", "Rester éveillé"),
        false,
    )];
    all.push(("keep_awake", vec![awake], None));
    // In registry order, as the core hands them over.
    all.sort_by_key(|(id, ..)| {
        modules::all()
            .iter()
            .position(|m| m.id() == *id)
            .unwrap_or(usize::MAX)
    });
    all
}

/// A pocket of one profile: `grid`, filled in pocket order, the first
/// `chosen` cards shown as `lead` and `tint` says.
fn pocket_of(grid: Grid, compact: bool, chosen: &[(&str, Lead, Tint)]) -> Pocket {
    let profile = Profile {
        grid,
        density: if compact {
            Density::Compact
        } else {
            Density::Comfortable
        },
        slots: chosen
            .iter()
            .filter_map(|(id, lead, tint)| {
                Some(Slot {
                    lead: *lead,
                    tint: *tint,
                    ..Slot::new(CardId::parse(id)?)
                })
            })
            .collect(),
        ..Profile::default()
    };
    Pocket {
        active: profile.id.clone(),
        profiles: vec![profile],
        ..Pocket::default()
    }
}

/// The pocket drawn by the core's own `draw`, its panels from `all`.
fn show(
    window: &PocketWindow,
    all: &[(&'static str, Vec<Card>, Option<Panel>)],
    pocket: &Pocket,
    screen: NSRect,
    send: &SendInput,
) {
    let offered: Vec<(&'static str, Vec<Card>)> = all
        .iter()
        .map(|(id, cards, _)| (*id, cards.clone()))
        .collect();
    // Nothing kept from before, so nothing is still moving.
    window.render(&[], &[], send);
    draw(
        window,
        &offered,
        pocket,
        false,
        None,
        |w| w.grid_room_in(CREATURE, screen),
        |shown| {
            all.iter()
                .filter(|(id, ..)| shown.iter().any(|(m, _)| m == id))
                .filter_map(|(id, _, panel)| Some((*id, panel.clone()?)))
                .collect()
        },
        |_, _| Vec::new(),
        send,
    );
    window.present_at(CREATURE, screen);
}

fn main() {
    // Before any module exists: no watcher, no permission prompt.
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/monitor-snapshots".into());
    std::fs::create_dir_all(&dir).expect("make the output folder");
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
    // `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`): drawn in that kind of wibble's habitat.
    if let Ok(kind) = std::env::var("WIBBLE_KIND") {
        wibble::ui::design::habitat::set_current(&kind);
    }
    motion::force(Some(false));
    let english = tr(Lang::En);
    let french = tr(Lang::Fr);
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let window = PocketWindow::new(
        mtm,
        &english,
        PocketHandlers {
            escape: nothing.clone(),
            resigned: nothing.clone(),
            see_all: nothing,
            settings: Rc::new(|_| {}),
            ask: Rc::new(|_| {}),
            press: Rc::new(|_| {}),
            talk: Rc::new(|| {}),
        },
    );
    let send: SendInput = Rc::new(|_, _| {});
    let board = NSView::initWithFrame(NSView::alloc(mtm), SCREEN);
    board.setWantsLayer(true);
    board.addSubview(window.view());

    // Every kind of card at once: four by three, filled in pocket order.
    let full = pocket_of(Grid::any(4, 3), false, &[]);
    let compact = pocket_of(Grid::any(4, 3), true, &[]);
    // Words first and tinted, for a few.
    let looks = pocket_of(
        Grid::any(3, 2),
        false,
        &[
            ("agents/claude", Lead::Words, Tint::Plain),
            ("battery/battery", Lead::Figure, Tint::Moss),
            ("system/cpu", Lead::Words, Tint::Loop),
            ("timer/timer", Lead::Figure, Tint::Soil),
            ("disk/disk", Lead::Words, Tint::Accent),
            ("agents/codex", Lead::Figure, Tint::Moss),
        ],
    );
    for (lang, tr) in [("en", &english), ("fr", &french)] {
        let is_french = lang == "fr";
        window.restring(tr);
        let busy = offered(tr, is_french, "busy");
        let calm = offered(tr, is_french, "calm");
        let hot = offered(tr, is_french, "hot");
        for mode in Mode::ALL {
            let m = mode.name();
            show(&window, &busy, &full, SCREEN, &send);
            write(&dir, &format!("cards-{lang}-{m}"), &window, &board, mode);
            show(&window, &busy, &compact, SCREEN, &send);
            write(
                &dir,
                &format!("cards-compact-{lang}-{m}"),
                &window,
                &board,
                mode,
            );
            show(&window, &busy, &looks, SCREEN, &send);
            write(
                &dir,
                &format!("cards-looks-{lang}-{m}"),
                &window,
                &board,
                mode,
            );
            // The monitor: open from the processor's card.
            for (name, all) in [("busy", &busy), ("calm", &calm), ("hot", &hot)] {
                let two = pocket_of(
                    Grid::any(2, 2),
                    false,
                    &[("system/cpu", Lead::Figure, Tint::Plain)],
                );
                show(&window, all, &two, SCREEN, &send);
                window.open_card(0);
                window.present_at(CREATURE, SCREEN);
                write(
                    &dir,
                    &format!("monitor-{name}-{lang}-{m}"),
                    &window,
                    &board,
                    mode,
                );
                window.scroll_panel_to_end();
                write(
                    &dir,
                    &format!("monitor-{name}-end-{lang}-{m}"),
                    &window,
                    &board,
                    mode,
                );
            }
            // A small screen: the monitor scrolls inside.
            let two = pocket_of(
                Grid::any(2, 2),
                false,
                &[("system/cpu", Lead::Figure, Tint::Plain)],
            );
            show(&window, &busy, &two, SMALL_SCREEN, &send);
            window.open_card(0);
            window.present_at(CREATURE, SMALL_SCREEN);
            write(
                &dir,
                &format!("monitor-small-{lang}-{m}"),
                &window,
                &board,
                mode,
            );
        }
    }
}
