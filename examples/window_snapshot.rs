//! Draws the detail view offscreen on its Settings page, filled by the
//! modules (a few of them turned on, so their options show): every theme
//! and mode at 7 h, 10 h, 19 h and 23 h, every entry of the page's list in
//! light, the first of each group in dark, a few in French, the window on
//! a small screen, a long name saved (small screen and French too),
//! frames of its opening with the creature's head marked, frames of a
//! choice's sheet growing out of its row,
//! Reduce Motion, the bubbles over the creature, the creature's
//! right-click menu with Play open, and the pocket: sample cards from a
//! fixture (not readings of this Mac) at each count, light and dark, its
//! empty state, in French, the longest texts the cards meet, the keep
//! awake card off, on, pressed, focused and frames of it turning on and
//! off, frames of the cards coming out, and the coding agents' page and
//! cards from the module's sample looks.
//! `cargo run --example window_snapshot` writes them in sRGB to
//! target/window-snapshots/ (or the folder given).
//!
//! It runs as a safe boot: the modules start on test hosts, so no watcher
//! starts and nothing asks macOS for a permission.
//!
//! The case's soft halo (the window's only blurred shadow) is a layer
//! shadow under the case, the same in every state of the window; the
//! offscreen drawing does not always capture it (the opening frames and the
//! smaller sizes show it, the others leave it out).
//! `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`) draws them in that kind's habitat.

use std::rc::Rc;
use std::time::Instant;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAppearanceCustomization, NSApplication, NSGraphicsContext, NSImage, NSImageView, NSView,
};
use objc2_core_foundation::CGPoint;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::{
    Card, CardAction, Control, ControlKey, Group, MenuKind, Module, Page, Section, Tone, Value,
};
use wibble::modules::{self, testing, testing::TestHost};
use wibble::ui::creature_menu::{CreatureMenu, Input, Item, Key};
use wibble::ui::design::Icon;
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{self, Mode, Palette};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::design::thought::{self, Thought};
use wibble::ui::design::views::State;
use wibble::ui::detail::{self, DetailHandlers, DetailWindow};
use wibble::ui::pocket::{PocketHandlers, PocketWindow};
use wibble::ui::settings_page::{self, EntryId, Given, SendInput, SettingsGroup};
use wibble::ui::top_down::TopDownView;

/// A 14-inch screen's visible frame, the creature near its bottom left.
const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
/// A small screen, where the case shrinks to fit.
const SMALL_SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(640.0, 500.0));
/// A screen a little narrower than the window.
const MIDDLE_SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(780.0, 640.0));
const CREATURE: NSPoint = NSPoint::new(330.0, 110.0);

/// The modules turned on for the snapshots, the others left off.
const TURNED_ON: [&str; 9] = [
    "agenda",
    "agents",
    "calls",
    "clipboard",
    "disk",
    "keep_awake",
    "network",
    "reminders",
    "system",
];

/// The modules, started on test hosts and polled once, as the app has
/// them a moment after launch.
struct Started {
    modules: Vec<Box<dyn Module>>,
    hosts: Vec<TestHost>,
}

impl Started {
    fn new() -> Started {
        let mut modules = modules::all();
        // The coding agents with a made-up look: this Mac's files are not read.
        for module in &mut modules {
            if module.id() == "agents" {
                *module = Box::new(modules::agents::Agents::sample(false));
            }
        }
        let mut hosts: Vec<TestHost> = modules.iter().map(|m| TestHost::new(m.id())).collect();
        let now = Instant::now();
        for (module, host) in modules.iter_mut().zip(&mut hosts) {
            module.start(host);
            module.poll(host, now);
        }
        let mut started = Started { modules, hosts };
        started.turn_on(&tr(Lang::En));
        started
    }

    /// Flips on the first switch of each module of [`TURNED_ON`], as the
    /// user would.
    fn turn_on(&mut self, tr: &Tr) {
        for (module, host) in self.modules.iter_mut().zip(&mut self.hosts) {
            if !TURNED_ON.contains(&module.id()) {
                continue;
            }
            let first = module.settings(tr).into_iter().find_map(|section| {
                section
                    .controls
                    .into_iter()
                    .find_map(|control| match control {
                        Control::Switch { key, .. } => Some(key),
                        _ => None,
                    })
            });
            if let Some(key) = first {
                testing::press(module.as_mut(), host, key, Value::Set(true));
            }
        }
    }

    /// Flips off the first switch of `id`, as the user would.
    fn turn_off(&mut self, id: &str, tr: &Tr) {
        for (module, host) in self.modules.iter_mut().zip(&mut self.hosts) {
            if module.id() != id {
                continue;
            }
            let first = module.settings(tr).into_iter().find_map(|section| {
                section.main.or_else(|| {
                    section
                        .controls
                        .into_iter()
                        .find_map(|control| match control {
                            Control::Switch { key, .. } => Some(key),
                            _ => None,
                        })
                })
            });
            if let Some(key) = first {
                testing::press(module.as_mut(), host, key, Value::Set(false));
            }
        }
    }

    /// Uses the `creature` module's control `key` with `Value::Pick(at)`,
    /// as the user would (the kind chosen, its colour).
    fn pick(&mut self, key: &'static str, at: usize) {
        for (module, host) in self.modules.iter_mut().zip(&mut self.hosts) {
            if module.id() == "creature" {
                testing::press(module.as_mut(), host, ControlKey::new(key), Value::Pick(at));
            }
        }
    }

    /// Every module's sections, in `tr`'s language.
    fn sections(&self, tr: &Tr) -> Vec<Vec<Section>> {
        self.modules.iter().map(|m| m.settings(tr)).collect()
    }

    /// The problem each module last told its host.
    fn problems(&self) -> Vec<Option<String>> {
        self.hosts
            .iter()
            .map(|host| host.problems.last().cloned().flatten())
            .collect()
    }
}

/// The core's table and every module's, in `lang`.
fn tr(lang: Lang) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    Tr::new(lang, &tables)
}

/// The page's groups as the app arranges them (`settings_page::arrange`).
fn arrange<'a>(
    started: &Started,
    sections: &'a [Vec<Section>],
    problems: &'a [Option<String>],
    tr: &Tr,
) -> Vec<SettingsGroup<'a>> {
    let given: Vec<Given<'a>> = sections
        .iter()
        .enumerate()
        .map(|(i, sections)| Given {
            module: started.modules[i].id(),
            problem: problems[i].as_deref(),
            sections,
        })
        .collect();
    settings_page::arrange(&given, tr)
}

/// An entry's name in a snapshot's: its page, and its module on a page
/// of tiles.
fn entry_name(entry: EntryId) -> String {
    match entry.module {
        Some(module) => format!("{}-{module}", entry.page.id()),
        None => entry.page.id().to_string(),
    }
}

/// Draws the Settings page in `tr`'s language.
fn render(window: &DetailWindow, started: &Started, tr: &Tr) {
    let sections = started.sections(tr);
    let problems = started.problems();
    let groups = arrange(started, &sections, &problems, tr);
    window.restring(tr);
    window.settings().restring(tr);
    window.settings().render(&groups, Rc::new(|_, _| {}));
}

/// The coding agents' page in each look of its status line
/// (`Agents::sample_at`), its folds open: in English, light and dark, and
/// in French, light.
fn agents_page_snapshots(mtm: MainThreadMarker, dir: &str) {
    use wibble::ui::detail::flow::Place;
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let english = tr(Lang::En);
    let french = tr(Lang::Fr);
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
    window.present_at(CREATURE, SCREEN);
    window.set_places(&[Place::Settings], &english);
    palette::set_theme(habitat::current().themes[0].name);
    window.pin_sky(Some(SkyPhase::Day));
    let looks = [
        "ready",
        "shared",
        "connected",
        "shared-connected",
        "old",
        "old-shared",
    ];
    for at in looks {
        let mut started = Started::new();
        for (module, host) in started.modules.iter_mut().zip(&mut started.hosts) {
            if module.id() == "agents" {
                *module = Box::new(modules::agents::Agents::sample_at(at));
                module.start(host);
                testing::press(
                    module.as_mut(),
                    host,
                    ControlKey::new("on"),
                    Value::Set(true),
                );
            }
        }
        for (lang, tr, mode) in [
            ("en", &english, Mode::Light),
            ("en", &english, Mode::Dark),
            ("fr", &french, Mode::Light),
        ] {
            render(&window, &started, tr);
            window.set_appearance(mode.appearance().as_deref());
            window.present_place(Place::Settings);
            window.settings().select(EntryId {
                page: Page::Services,
                module: Some("agents"),
            });
            window.settings().open_folds();
            write(dir, &format!("agents-{at}-{lang}-{}", mode.name()), &window);
        }
    }
}

/// Every page of the window as the nav reaches it, Talk among them (the
/// AI on), in light and dark, in English and French: each group's pages,
/// the Services page and three services' own pages, the memories, a
/// choice's sheet open, the agents' fold open, a tile hovered and focused;
/// then the nav without Talk, and the window on a small screen.
fn page_snapshots(mtm: MainThreadMarker, dir: &str) {
    use wibble::ui::detail::flow::Place;
    let mut started = Started::new();
    let kind = wibble::creature::kind::of(habitat::current().creature)
        .unwrap_or(&wibble::creature::kind::JELLY);
    let offered = wibble::creature::kind::offered();
    if let Some(at) = offered.iter().position(|k| *k == kind) {
        started.pick("kind", at);
    }
    for each in &offered {
        if let Ok(Some(still)) = wibble::ui::portraits::draw(each) {
            wibble::ui::portraits::set(each.id, &still);
        }
    }
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let english = tr(Lang::En);
    let french = tr(Lang::Fr);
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
    window.present_at(CREATURE, SCREEN);
    window.set_places(&[Place::Talk, Place::Settings], &english);
    palette::set_theme(habitat::current().themes[0].name);
    window.pin_sky(Some(SkyPhase::Day));
    // The sticky note off: its tile offers to turn it on, its page keeps
    // the link to its card.
    started.turn_off("note", &english);
    let services = ["agenda", "agents", "battery", "clipboard", "music", "note"];
    for (lang, tr) in [("en", &english), ("fr", &french)] {
        render(&window, &started, tr);
        for mode in Mode::ALL {
            window.set_appearance(mode.appearance().as_deref());
            let at = |name: &str| format!("{lang}-{}-{name}", mode.name());
            window.present_place(Place::Talk);
            write(dir, &at("00-talk"), &window);
            window.present_place(Place::Settings);
            for (index, entry) in window.settings().entries().into_iter().enumerate() {
                // The Pocket's pages are drawn with their data by
                // `pocket_editor_snapshot`: here they would be empty.
                if entry.module.is_some_and(|m| !services.contains(&m))
                    || entry.page.pocket().is_some()
                {
                    continue;
                }
                window.settings().select(entry);
                write(
                    dir,
                    &at(&format!("{:02}-{}", index + 1, entry_name(entry))),
                    &window,
                );
            }
            for page in [Page::Character, Page::Looks] {
                window.settings().select(EntryId::page(page));
                window.settings().open_first_choice();
                write(dir, &at(&format!("sheet-{}", page.id())), &window);
                window.settings().escape();
            }
            window.settings().select(EntryId {
                page: Page::Services,
                module: Some("agents"),
            });
            window.settings().open_folds();
            write(dir, &at("fold-agents"), &window);
            window.settings().select(EntryId::page(Page::Services));
            window
                .settings()
                .show_tile("agenda", wibble::ui::design::views::State::Hover);
            window
                .settings()
                .show_tile("battery", wibble::ui::design::views::State::Focus);
            write(dir, &at("tiles-states"), &window);
            // Its last shelf, a tile turned off with its "Turn on".
            window.settings().scroll_pane_to(2000.0);
            write(dir, &at("tiles-end"), &window);
            touch_snapshots(&window, &at);
        }
    }
    // A small window: every page, in French (the longer words) light and
    // in English dark.
    window.present_at(NSPoint::new(320.0, 60.0), SMALL_SCREEN);
    for (lang, tr, mode) in [("fr", &french, Mode::Light), ("en", &english, Mode::Dark)] {
        render(&window, &started, tr);
        window.set_appearance(mode.appearance().as_deref());
        window.present_place(Place::Settings);
        for (index, entry) in window.settings().entries().into_iter().enumerate() {
            if entry.module.is_some_and(|m| !services.contains(&m)) || entry.page.pocket().is_some()
            {
                continue;
            }
            window.settings().select(entry);
            write(
                dir,
                &format!(
                    "small-{lang}-{}-{:02}-{}",
                    mode.name(),
                    index + 1,
                    entry_name(entry)
                ),
                &window,
            );
        }
    }
    window.present_at(CREATURE, SCREEN);
    // The AI off: Talk leaves the nav, nothing else moves.
    window.set_appearance(Mode::Light.appearance().as_deref());
    render(&window, &started, &english);
    window.set_places(&[Place::Settings], &english);
    window.settings().select(EntryId::page(Page::Character));
    write(dir, "en-light-no-talk", &window);
    // A small screen: the nav scrolls, the tiles go two abreast.
    window.present_at(NSPoint::new(320.0, 60.0), SMALL_SCREEN);
    window.settings().select(EntryId::page(Page::Services));
    write(dir, "en-light-small-services", &window);
    window.settings().select(EntryId::page(Page::Captures));
    write(dir, "en-light-small-captures", &window);
}

/// The window's touches posed mid-way (`at` names each): the portrait
/// blinking, the shared screen's wibble going, the reactions' bubbles
/// up, the waiting dots' rings out on the tiles and a service's page, and
/// the sticky note's tile turning on.
fn touch_snapshots(window: &DetailWindow, at: &dyn Fn(&str) -> String) {
    let settings = window.settings();
    for (page, t, name) in [
        (EntryId::page(Page::Looks), 0.13, "touch-looks-blink"),
        (
            EntryId::page(Page::Reactions),
            0.6,
            "touch-reactions-bubbles",
        ),
        (EntryId::page(Page::Captures), 0.2, "touch-captures-fade"),
        (EntryId::page(Page::Services), 0.2, "touch-services-pulse"),
        (
            EntryId {
                page: Page::Services,
                module: Some("agenda"),
            },
            0.2,
            "touch-agenda-pulse",
        ),
    ] {
        settings.select(page);
        settings.pose_touches(t);
        write_to(window, &at(name));
        settings.pose_touches(0.0);
    }
    settings.select(EntryId::page(Page::Services));
    settings.scroll_pane_to(2000.0);
    for t in [0.08, 0.2] {
        settings.pose_tile_turn("note", Some(t));
        write_to(
            window,
            &at(&format!("touch-tile-turn-{:03}", (t * 1000.0) as u32)),
        );
    }
    settings.pose_tile_turn("note", None);
}

/// [`write`] to the folder the snapshots go to.
fn write_to(window: &DetailWindow, name: &str) {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/window-snapshots".into());
    write(&dir, name, window);
}

/// The `creature` module's switch for screenshots and sharing, on (the
/// default) and off, light and dark, in English and French.
fn privacy_snapshots(mtm: MainThreadMarker, dir: &str) {
    let mut started = Started::new();
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let english = tr(Lang::En);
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
    window.present_at(CREATURE, SCREEN);
    palette::set_theme(habitat::current().themes[0].name);
    window.pin_sky(Some(SkyPhase::Day));
    for on in [true, false] {
        for (module, host) in started.modules.iter_mut().zip(&mut started.hosts) {
            if module.id() == "creature" {
                testing::press(
                    module.as_mut(),
                    host,
                    ControlKey::new("shielded"),
                    Value::Set(on),
                );
            }
        }
        for (lang, tr) in [("en", tr(Lang::En)), ("fr", tr(Lang::Fr))] {
            render(&window, &started, &tr);
            window.settings().select(EntryId::page(Page::Captures));
            for mode in [Mode::Light, Mode::Dark] {
                window.set_appearance(mode.appearance().as_deref());
                let state = if on { "on" } else { "off" };
                write(
                    dir,
                    &format!("privacy-{state}-{lang}-{}", mode.name()),
                    &window,
                );
            }
        }
    }
}

/// Draws a page of made-up sections (not this Mac's): Keep awake on, its
/// note with its button; a clipboard history with a long title, a switch
/// explained on two lines before a note, and a box of four lines; Battery
/// off; Calls on, with a problem, a note and the buttons under it.
fn fixture_page(window: &DetailWindow, tr: &Tr) {
    let switch = |id, title: &str, on, about: &str| Control::Switch {
        key: ControlKey::new(id),
        title: title.to_string(),
        on,
        about: Some(about.to_string()),
    };
    let press = |id, item, title: &str| Control::Press {
        key: ControlKey::new(id).item(item),
        title: title.to_string(),
    };
    let section = |page, title: &str, controls: Vec<Control>| {
        let main = match controls.first() {
            Some(Control::Switch { key, .. }) => Some(*key),
            _ => None,
        };
        Section {
            main,
            ..Section::new(page, title, controls)
        }
    };
    let awake = section(
        Page::Services,
        "Keep awake",
        vec![
            switch(
                "on",
                "Offer to keep the Mac awake",
                true,
                "A card in the pocket and a switch in Wibble's menu.",
            ),
            Control::Say("The Mac may sleep. It is off again each time Wibble starts.".into()),
            press("awake", 0, "Keep the Mac awake"),
            Control::Pick {
                key: ControlKey::new("length"),
                title: "For how long".into(),
                options: vec![
                    "Until I turn it off".into(),
                    "1 hour".into(),
                    "3 hours".into(),
                ],
                chosen: Some(0),
                about: None,
                style: wibble::module::PickStyle::Row(wibble::module::Drawings::None),
            },
        ],
    );
    let battery = section(
        Page::Services,
        "Battery",
        vec![switch(
            "on",
            "Show the battery",
            false,
            "Its level and how long it lasts, as macOS tells it.",
        )],
    );
    let calls = section(
        Page::Reactions,
        "Calls",
        vec![
            switch(
                "on",
                "Quiet during calls",
                true,
                "While a microphone or a camera is in use, by any app.",
            ),
            Control::Say("In a call now: Zoom, Microsoft Teams.".into()),
            press("ignore", 0, "Ignore Zoom"),
            press("ignore", 1, "Ignore Microsoft Teams"),
            Control::Say("Ignored: FaceTime.".into()),
            press("count_all", 0, "Count them all again"),
        ],
    );
    // A title too long for the list, a switch whose explanation takes two
    // lines right before a note, and a box of four lines.
    let history = section(
        Page::Services,
        "Historique du presse-papiers",
        vec![
            switch(
                "on",
                "Garder ce que je copie",
                true,
                "Les 20 derniers textes copiés, jamais les mots de passe, seulement sur ce \
                 Mac.",
            ),
            switch(
                "keep",
                "Garder l’historique quand Wibble quitte",
                false,
                "Désactivé, il est oublié quand Wibble quitte. Activé, il reste sur ce Mac.",
            ),
            Control::Say("3 textes gardés.".into()),
            press("clear", 0, "Effacer l’historique"),
            Control::Write {
                key: ControlKey::new("pinned"),
                title: "À garder sous la main".into(),
                hint: "Une adresse, un numéro".into(),
                value: "12 rue des Lilas\n75011 Paris".into(),
                about: Some("Maj et Entrée passent à la ligne.".into()),
                lines: 4,
                max: 0,
            },
        ],
    );
    let awake = [awake];
    let history = [history];
    let battery = [battery];
    let calls = [calls];
    let given = [
        Given {
            module: "sample_awake",
            problem: None,
            sections: &awake,
        },
        Given {
            module: "sample_history",
            problem: None,
            sections: &history,
        },
        Given {
            module: "sample_battery",
            problem: None,
            sections: &battery,
        },
        Given {
            module: "sample_calls",
            problem: Some("Settings could not be read; the defaults are used."),
            sections: &calls,
        },
    ];
    let groups = settings_page::arrange(&given, tr);
    window.settings().render(&groups, Rc::new(|_, _| {}));
}

/// The bubbles over the creature on a strip of day sky: "…" with each dot
/// swollen in turn, then the `!`.
fn bubbles(mtm: MainThreadMarker, mode: Mode) -> Retained<TopDownView> {
    let palette = Palette::new(habitat::current(), 0, mode);
    let board = TopDownView::new(
        mtm,
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(290.0, 110.0)),
    );
    board.setWantsLayer(true);
    board.setAppearance(mode.appearance().as_deref());
    if let Some(layer) = board.layer() {
        layer.setBackgroundColor(Some(&palette.sky(SkyPhase::Day)[1].cg()));
    }
    let thoughts = [
        Thought::Dots(1),
        Thought::Dots(2),
        Thought::Dots(3),
        Thought::Bang,
    ];
    for (index, thought) in thoughts.into_iter().enumerate() {
        let size = NSSize::new(70.0, 64.0);
        let handler = RcBlock::new(move |_rect: NSRect| -> Bool {
            if let Some(context) = NSGraphicsContext::currentContext() {
                let tip = CGPoint::new(35.0, 8.0);
                thought::draw(&context.CGContext(), thought, tip, &palette);
            }
            Bool::YES
        });
        let image = NSImage::imageWithSize_flipped_drawingHandler(size, false, &handler);
        let view = NSImageView::imageViewWithImage(&image, mtm);
        view.setFrame(NSRect::new(
            NSPoint::new(10.0 + index as f64 * 68.0, 20.0),
            size,
        ));
        board.addSubview(&view);
    }
    board
}

fn write(dir: &str, name: &str, window: &DetailWindow) {
    let png = detail::png(window.view()).expect("draw the window");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write the snapshot");
    println!("{path}");
}

fn main() {
    // Before any module exists: no watcher, no permission prompt.
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/window-snapshots".into());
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

    // `pocket` after the folder: only the pocket and its panels.
    if std::env::args().nth(2).as_deref() == Some("pocket") {
        let english = tr(Lang::En);
        pocket_snapshots(mtm, &dir, &english, &tr(Lang::Fr));
        grid_snapshots(mtm, &dir, &english, &tr(Lang::Fr));
        custom_snapshots(mtm, &dir, &english, &tr(Lang::Fr));
        panel_snapshots(mtm, &dir, &english, &tr(Lang::Fr));
        module_panel_snapshots(mtm, &dir, &english, &tr(Lang::Fr));
        return;
    }
    // `custom` after the folder: only the pocket as its profile shapes it.
    if std::env::args().nth(2).as_deref() == Some("panels") {
        module_panel_snapshots(mtm, &dir, &tr(Lang::En), &tr(Lang::Fr));
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("custom") {
        custom_snapshots(mtm, &dir, &tr(Lang::En), &tr(Lang::Fr));
        return;
    }
    // `privacy` after the folder: only the screenshots switch, on and off.
    if std::env::args().nth(2).as_deref() == Some("privacy") {
        privacy_snapshots(mtm, &dir);
        return;
    }
    // `pages` after the folder: every page of the window, as its nav
    // reaches them.
    if std::env::args().nth(2).as_deref() == Some("pages") {
        page_snapshots(mtm, &dir);
        return;
    }
    // `agents` after the folder: only the coding agents' page, in each
    // look of its status line.
    if std::env::args().nth(2).as_deref() == Some("agents") {
        agents_page_snapshots(mtm, &dir);
        return;
    }
    // `menu` after the folder: only the creature's right-click menu, in
    // English, then in French under `fr/`.
    if std::env::args().nth(2).as_deref() == Some("menu") {
        let mut started = Started::new();
        // The Wibble submenu of the habitat's kind: that kind chosen.
        let kind = wibble::creature::kind::of(habitat::current().creature)
            .unwrap_or(&wibble::creature::kind::JELLY);
        if let Some(at) = wibble::creature::kind::offered()
            .iter()
            .position(|k| *k == kind)
        {
            started.pick("kind", at);
        }
        creature_menu_snapshots(mtm, &dir, &started, &tr(Lang::En));
        let french = format!("{dir}/fr");
        std::fs::create_dir_all(&french).expect("make the output folder");
        creature_menu_snapshots(mtm, &french, &started, &tr(Lang::Fr));
        return;
    }
    // `panels` after the folder: only the modules' panels.
    if std::env::args().nth(2).as_deref() == Some("panels") {
        module_panel_snapshots(mtm, &dir, &tr(Lang::En), &tr(Lang::Fr));
        return;
    }

    let mut started = Started::new();
    let english = tr(Lang::En);
    // The chooser as a user of the habitat's kind sees it: that kind
    // chosen (saved as the app saves it), the portraits drawn.
    let kind = wibble::creature::kind::of(habitat::current().creature)
        .unwrap_or(&wibble::creature::kind::JELLY);
    let offered = wibble::creature::kind::offered();
    if let Some(at) = offered.iter().position(|k| *k == kind) {
        started.pick("kind", at);
    }
    for each in &offered {
        if let Ok(Some(still)) = wibble::ui::portraits::draw(each) {
            wibble::ui::portraits::set(each.id, &still);
        }
    }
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
    window.present_at(CREATURE, SCREEN);
    render(&window, &started, &english);

    let themes = habitat::current().themes;
    let hours = [
        (7, SkyPhase::Dawn),
        (10, SkyPhase::Day),
        (19, SkyPhase::Dusk),
        (23, SkyPhase::Night),
    ];
    for (at, theme) in themes.iter().enumerate() {
        // Chosen as the user would: the swatch checked on it.
        started.pick("theme", at);
        render(&window, &started, &english);
        for mode in Mode::ALL {
            palette::set_theme(theme.name);
            window.set_appearance(mode.appearance().as_deref());
            for (hour, phase) in hours {
                window.pin_sky(Some(phase));
                let name = format!("{}-{}-{hour}h", theme.name.to_lowercase(), mode.name());
                write(&dir, &name, &window);
            }
        }
    }

    // The first theme at 10 h for the rest.
    started.pick("theme", 0);
    render(&window, &started, &english);
    palette::set_theme(themes[0].name);
    window.set_appearance(Mode::Light.appearance().as_deref());
    window.pin_sky(Some(SkyPhase::Day));

    // Every entry of the list, in light.
    let entries = window.settings().entries();
    for (index, entry) in entries.iter().enumerate() {
        window.settings().select(*entry);
        let name = format!("settings-{index:02}-{}-light", entry_name(*entry));
        write(&dir, &name, &window);
    }
    // The first entry of each group, in dark.
    window.set_appearance(Mode::Dark.appearance().as_deref());
    for group in Group::ALL {
        window.settings().select_group(group);
        write(&dir, &format!("settings-{}-dark", group.id()), &window);
    }
    window.set_appearance(Mode::Light.appearance().as_deref());
    // A choice's sheet open over its page, and the agents' fold opened;
    // light and dark, in English and French.
    for (lang, tr) in [("en", &english), ("fr", &tr(Lang::Fr))] {
        render(&window, &started, tr);
        for mode in Mode::ALL {
            window.set_appearance(mode.appearance().as_deref());
            for page in [Page::Character, Page::Looks] {
                window.settings().select(EntryId::page(page));
                window.settings().open_first_choice();
                write(
                    &dir,
                    &format!("settings-sheet-{}-{lang}-{}", page.id(), mode.name()),
                    &window,
                );
                // Frames of it growing out of its row.
                if lang == "en" && page == Page::Character {
                    for t in [0.0, 0.03, 0.06, 0.1, 0.16, 0.24] {
                        window.settings().pose_sheet(Some(t));
                        write(
                            &dir,
                            &format!(
                                "settings-sheet-grow-{:03}ms-{}",
                                (t * 1000.0) as u32,
                                mode.name()
                            ),
                            &window,
                        );
                    }
                    window.settings().pose_sheet(None);
                }
                window.settings().escape();
            }
            window.settings().select(EntryId {
                page: Page::Services,
                module: Some("agents"),
            });
            window.settings().open_folds();
            write(
                &dir,
                &format!("settings-fold-agents-{lang}-{}", mode.name()),
                &window,
            );
        }
    }
    window.set_appearance(Mode::Light.appearance().as_deref());
    render(&window, &started, &english);

    // In French, the selection kept across the change, then back.
    let french = tr(Lang::Fr);
    window.settings().select_group(Group::Services);
    render(&window, &started, &french);
    write(&dir, "settings-fr-services-light", &window);
    window.settings().select(EntryId::page(Page::Reactions));
    write(&dir, "settings-fr-reactions-light", &window);
    window.set_appearance(Mode::Dark.appearance().as_deref());
    window.settings().select_group(Group::Wibble);
    write(&dir, "settings-fr-wibble-dark", &window);
    // The helpers' own pages in dark, then in French.
    let helpers = ["agents", "disk", "network", "note", "timer"];
    for (lang, tr) in [
        ("dark", &english),
        ("fr-dark", &french),
        ("fr-light", &french),
    ] {
        let mode = if lang.ends_with("light") {
            Mode::Light
        } else {
            Mode::Dark
        };
        window.set_appearance(mode.appearance().as_deref());
        render(&window, &started, tr);
        for entry in window.settings().entries() {
            if let Some(module) = entry.module.filter(|m| helpers.contains(m)) {
                window.settings().select(entry);
                write(&dir, &format!("settings-{module}-{lang}"), &window);
            }
        }
    }
    window.set_appearance(Mode::Light.appearance().as_deref());
    render(&window, &started, &english);
    window.settings().select_group(Group::Wibble);

    // The fixture page: a main switch on with its options (a note and its
    // button, buttons under a note), one off, a problem; light and dark.
    for mode in Mode::ALL {
        window.set_appearance(mode.appearance().as_deref());
        fixture_page(&window, &english);
        for entry in window.settings().entries() {
            window.settings().select(entry);
            let name = format!("settings-fixture-{}-{}", entry_name(entry), mode.name());
            write(&dir, &name, &window);
        }
    }
    window.set_appearance(Mode::Light.appearance().as_deref());
    // The clipboard history on a small screen and a middling one: its
    // explanations wrap on two lines and more, its title in the list too.
    fixture_page(&window, &english);
    for (name, screen) in [("small", SMALL_SCREEN), ("middle", MIDDLE_SCREEN)] {
        window.present_at(NSPoint::new(320.0, 60.0), screen);
        for entry in window.settings().entries() {
            if entry.module == Some("sample_history") {
                window.settings().select(entry);
                write(
                    &dir,
                    &format!("settings-fixture-sample_history-{name}"),
                    &window,
                );
            }
        }
    }
    window.present_at(CREATURE, SCREEN);
    render(&window, &started, &english);
    window.settings().select_group(Group::Wibble);

    // A small screen: the case shrinks to fit.
    window.present_at(NSPoint::new(320.0, 60.0), SMALL_SCREEN);
    write(&dir, "settings-small-screen", &window);
    window.settings().select_group(Group::Services);
    write(&dir, "settings-small-screen-helpers", &window);
    window.settings().select_group(Group::Wibble);
    window.present_at(CREATURE, SCREEN);

    // A long name written and saved: its box at the row's end, "Saved."
    // under it; on the small screen, then in French.
    window.settings().write_and_save("Bartholomew the Brave");
    write(&dir, "settings-name-saved-light", &window);
    window.present_at(NSPoint::new(320.0, 60.0), SMALL_SCREEN);
    write(&dir, "settings-name-saved-small-screen", &window);
    window.present_at(CREATURE, SCREEN);
    render(&window, &started, &french);
    window.settings().write_and_save("Barthélemy le Brave");
    write(&dir, "settings-name-saved-fr-light", &window);
    window.set_appearance(Mode::Dark.appearance().as_deref());
    write(&dir, "settings-name-saved-fr-dark", &window);
    window.set_appearance(Mode::Light.appearance().as_deref());
    render(&window, &started, &english);
    // Another entry, then back: "Saved." goes, the name is the module's.
    window.settings().select_group(Group::Services);
    window.settings().select_group(Group::Wibble);

    window.mark_creature(true);
    for t in [0.05, 0.1, 0.2, 0.35] {
        window.show_opening_at(Some(t));
        write(&dir, &format!("opening-{t:.2}s"), &window);
    }
    window.show_opening_at(None);
    window.mark_creature(false);

    // Reduce Motion: the reeds still, the pulses still.
    motion::force(Some(true));
    write(&dir, "reduce-motion", &window);
    motion::force(Some(false));

    // Increase contrast: the quiet inks closer to the ink.
    wibble::ui::design::palette::force_contrast(Some(true));
    write(&dir, "more-contrast", &window);
    wibble::ui::design::palette::force_contrast(None);

    for mode in Mode::ALL {
        let board = bubbles(mtm, mode);
        let png = detail::png(&board).expect("draw the bubbles");
        let path = format!("{dir}/bubbles-{}.png", mode.name());
        std::fs::write(&path, png).expect("write the bubbles");
        println!("{path}");
    }

    // Near the right edge: the case stays on screen.
    window.present_at(NSPoint::new(1500.0, 110.0), SCREEN);
    window.mark_creature(true);
    window.show_opening_at(Some(0.2));
    write(&dir, "opening-edge-0.20s", &window);
    window.show_opening_at(None);
    window.mark_creature(false);

    creature_menu_snapshots(mtm, &dir, &started, &english);
    pocket_snapshots(mtm, &dir, &english, &tr(Lang::Fr));
    grid_snapshots(mtm, &dir, &english, &tr(Lang::Fr));
    custom_snapshots(mtm, &dir, &english, &tr(Lang::Fr));
    panel_snapshots(mtm, &dir, &english, &tr(Lang::Fr));
    module_panel_snapshots(mtm, &dir, &english, &tr(Lang::Fr));
    helper_snapshots(mtm, &dir, &english, &tr(Lang::Fr));
    agents_snapshots(mtm, &dir, &started, &english, &tr(Lang::Fr));
}

/// A sample card of the fixture.
fn sample(
    key: &'static str,
    title: &str,
    reading: &str,
    detail: Option<&str>,
    tone: Tone,
    action: Option<(&'static str, &str, MenuKind)>,
) -> Card {
    Card {
        art: Default::default(),
        key: ControlKey::new(key),
        title: title.to_string(),
        reading: reading.to_string(),
        detail: detail.map(str::to_string),
        tone,
        urgency: 0,
        actions: action
            .map(|(key, title, kind)| CardAction {
                kind,
                ..CardAction::press(ControlKey::new(key), title)
            })
            .into_iter()
            .collect(),
    }
}

/// `card` with the timer's − and + after its button, as the module has
/// them.
fn with_steppers(mut card: Card, french: bool) -> Card {
    let t = |en: &'static str, fr: &'static str| if french { fr } else { en };
    card.actions.extend([
        CardAction::press(
            ControlKey::new("less"),
            t("5\u{a0}minutes less", "5\u{a0}minutes de moins"),
        )
        .icon(wibble::module::Icon::Minus),
        CardAction::press(
            ControlKey::new("more"),
            t("5\u{a0}minutes more", "5\u{a0}minutes de plus"),
        )
        .icon(wibble::module::Icon::Plus),
    ]);
    card
}

/// The fixture: six sample cards from made-up modules, in English or
/// French, one of each tone and action.
fn samples(french: bool) -> Vec<(&'static str, Card)> {
    let t = |en: &'static str, fr: &'static str| if french { fr } else { en };
    vec![
        (
            "sample_power",
            sample(
                "charge",
                t("Battery", "Batterie"),
                t("82%", "82\u{a0}%"),
                Some(t(
                    "On battery, about 3\u{a0}h\u{a0}10\u{a0}min left",
                    "Sur batterie, encore 3\u{a0}h\u{a0}10 environ",
                )),
                Tone::Calm,
                None,
            ),
        ),
        (
            "sample_awake",
            sample(
                "awake",
                t("Keep awake", "Rester éveillé"),
                t("Wide awake", "Bien réveillé"),
                Some(t("Until you turn it off", "Jusqu’à nouvel ordre")),
                Tone::Active,
                Some((
                    "on",
                    t("Keep awake", "Rester éveillé"),
                    MenuKind::Switch(true),
                )),
            ),
        ),
        (
            "sample_system",
            sample(
                "cpu",
                t("Processor", "Processeur"),
                t("Busy", "Occupé"),
                Some(t("One app is working hard", "Une app travaille dur")),
                Tone::Notice,
                None,
            ),
        ),
        (
            "sample_system",
            sample(
                "memory",
                t("Memory", "Mémoire"),
                t("Plenty free", "Largement libre"),
                None,
                Tone::Calm,
                None,
            ),
        ),
        (
            "sample_timer",
            with_steppers(
                sample(
                    "tea",
                    t("Timer", "Minuteur"),
                    "4:12",
                    Some(t("Tea", "Thé")),
                    Tone::Active,
                    Some(("stop", t("Stop", "Arrêter"), MenuKind::Do)),
                ),
                french,
            ),
        ),
        (
            "sample_system",
            sample(
                "disk",
                t("Disk", "Disque"),
                "212 GB free",
                None,
                Tone::Calm,
                None,
            ),
        ),
    ]
}

/// The keep awake card, on or off, as the module words it.
fn keep_awake(on: bool, french: bool) -> (&'static str, Card) {
    let t = |en: &'static str, fr: &'static str| if french { fr } else { en };
    let (reading, detail) = if on {
        (
            t("Wide awake", "Bien réveillé"),
            t("Until you turn it off", "Jusqu’à nouvel ordre"),
        )
    } else {
        (
            t("Sleeps as usual", "Peut s’endormir"),
            t("One click keeps it awake", "Un clic et il reste éveillé"),
        )
    };
    (
        "keep_awake",
        sample(
            "keep_awake",
            t("Keep awake", "Rester éveillé"),
            reading,
            Some(detail),
            if on { Tone::Active } else { Tone::Calm },
            Some((
                "awake",
                t("Keep awake", "Rester éveillé"),
                MenuKind::Switch(on),
            )),
        ),
    )
}

/// The longest texts the cards meet: a long app name, a battery that says
/// how long it charges, a long song, in English or French.
fn long_samples(french: bool) -> Vec<(&'static str, Card)> {
    let t = |en: &'static str, fr: &'static str| if french { fr } else { en };
    vec![
        (
            "system",
            sample(
                "cpu",
                t("Your Mac", "Votre Mac"),
                t("Working hard, 100%", "À fond, 100\u{a0}%"),
                Some(t(
                    "Microsoft Teams (work or school) is the busiest",
                    "Microsoft Teams (work or school) s’active le plus",
                )),
                Tone::Notice,
                None,
            ),
        ),
        keep_awake(false, french),
        (
            "battery",
            sample(
                "battery",
                t("Battery", "Batterie"),
                t("37%", "37\u{a0}%"),
                Some(t(
                    "Charging, full in 1\u{a0}h\u{a0}20\u{a0}min",
                    "En charge, pleine dans 1\u{a0}h\u{a0}20",
                )),
                Tone::Calm,
                None,
            ),
        ),
        (
            "sample_music",
            sample(
                "song",
                t("Now playing", "En écoute"),
                "Bohemian Rhapsody",
                Some("Queen, A Night at the Opera"),
                Tone::Calm,
                None,
            ),
        ),
        (
            "sample_timer",
            with_steppers(
                sample(
                    "tea",
                    t("Timer", "Minuteur"),
                    "4:12",
                    Some(t("Green tea, then a walk", "Thé vert, puis une balade")),
                    Tone::Active,
                    Some(("stop", t("Stop", "Arrêter"), MenuKind::Do)),
                ),
                french,
            ),
        ),
        (
            "sample_system",
            sample(
                "memory",
                t("Memory", "Mémoire"),
                t("Getting a bit full", "Commence à se remplir"),
                None,
                Tone::Calm,
                None,
            ),
        ),
    ]
}

/// The pocket over a patch of day sky, as the cards are now.
fn write_pocket(dir: &str, name: &str, pocket: &PocketWindow, board: &NSView, mode: Mode) {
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
    std::fs::write(&path, png).expect("write the pocket");
    println!("{path}");
}

/// The pocket laid out by its model: grids of three and four columns with
/// wide and tall cards, the dynamic cell, a grid cut to a small screen, in
/// French and in dark.
fn grid_snapshots(mtm: MainThreadMarker, dir: &str, english: &Tr, french: &Tr) {
    use wibble::module::pocket::{self, CardId, Grid, Offered, Profile, Size, Slot};
    use wibble::ui::pocket::layout::{self, Spot};
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let pocket = PocketWindow::new(
        mtm,
        english,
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
    board.addSubview(pocket.view());
    /// A snapshot's name, grid, cards chosen (a sample's place and its
    /// size), whether in French, its mode and its screen.
    type Shot<'a> = (&'a str, Grid, &'a [(usize, Size)], bool, Mode, NSRect);
    let shots: [Shot; 5] = [
        (
            "grid-3x2-light",
            Grid::any(3, 2),
            &[(0, Size::WIDE), (3, Size::TALL)],
            false,
            Mode::Light,
            SCREEN,
        ),
        (
            "grid-3x3-dark",
            Grid::any(3, 3),
            &[(1, Size::TALL), (2, Size::WIDE)],
            false,
            Mode::Dark,
            SCREEN,
        ),
        (
            "grid-4x2-fr-light",
            Grid::any(4, 2),
            &[],
            true,
            Mode::Light,
            SCREEN,
        ),
        (
            "grid-4x3-small-dark",
            Grid::any(4, 3),
            &[(0, Size::WIDE)],
            false,
            Mode::Dark,
            SMALL_SCREEN,
        ),
        (
            "grid-2x3-fr-small-light",
            Grid::any(2, 3),
            &[(4, Size::WIDE)],
            true,
            Mode::Light,
            SMALL_SCREEN,
        ),
    ];
    for (name, grid, chosen, in_french, mode, screen) in shots {
        let cards = samples(in_french);
        pocket.restring(if in_french { french } else { english });
        let ids: Vec<CardId> = cards
            .iter()
            .map(|(module, card)| CardId::new(module, card.key))
            .collect();
        let offered: Vec<Offered> = ids
            .iter()
            .zip(&cards)
            .map(|(card, (_, shown))| Offered {
                card,
                urgency: shown.urgency,
            })
            .collect();
        let mut profile = Profile {
            grid,
            slots: chosen
                .iter()
                .map(|(at, size)| Slot {
                    size: *size,
                    ..Slot::new(ids[*at].clone())
                })
                .collect(),
            ..Profile::default()
        };
        // The cards chosen in order, the free cells Wibble's choice.
        profile.slots = pocket::place::fit_into(&profile.slots, grid).0;
        pocket::place::fill_with_choices(&mut profile);
        let room = layout::room(
            screen.size.width - 16.0,
            screen.size.height - CREATURE.y - 120.0,
            88.0,
        );
        let room = Grid::any(room.0, room.1);
        let solved = pocket::solve(&profile, room, &offered, pocket::How::default());
        let shown: Vec<(&'static str, Card)> = solved
            .placed
            .iter()
            .map(|p| cards[ids.iter().position(|id| *id == p.card).unwrap()].clone())
            .collect();
        let spots: Vec<Spot> = solved
            .placed
            .iter()
            .map(|p| {
                let (wide, tall) = p.span();
                Spot {
                    column: p.column.into(),
                    row: p.row.into(),
                    wide: wide.into(),
                    tall: tall.into(),
                }
            })
            .collect();
        pocket.render_at(&shown, &spots, &[], &[], &send);
        pocket.present_at(CREATURE, screen);
        write_pocket(dir, &format!("pocket-{name}"), &pocket, &board, mode);
    }
}

/// The pocket: 4 cards (the default) in light and dark, then 2, 3, 5 and 6,
/// in French, its empty state, frames of the cards coming out of the
/// creature, and near the screen's right edge.
fn pocket_snapshots(mtm: MainThreadMarker, dir: &str, english: &Tr, french: &Tr) {
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let pocket = PocketWindow::new(
        mtm,
        english,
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
    board.addSubview(pocket.view());
    let cards = samples(false);
    let head = CREATURE;

    pocket.render(&cards[..4], &[], &send);
    pocket.present_at(head, SCREEN);
    for mode in Mode::ALL {
        write_pocket(
            dir,
            &format!("pocket-4-{}", mode.name()),
            &pocket,
            &board,
            mode,
        );
    }
    for (count, mode) in [
        (2, Mode::Light),
        (3, Mode::Dark),
        (5, Mode::Light),
        (6, Mode::Dark),
    ] {
        pocket.render(&cards[..count], &[], &send);
        pocket.present_at(head, SCREEN);
        write_pocket(
            dir,
            &format!("pocket-{count}-{}", mode.name()),
            &pocket,
            &board,
            mode,
        );
    }

    pocket.restring(french);
    pocket.render(&samples(true)[..5], &[], &send);
    pocket.present_at(head, SCREEN);
    write_pocket(dir, "pocket-fr-light", &pocket, &board, Mode::Light);
    pocket.render(&[], &[], &send);
    pocket.present_at(head, SCREEN);
    write_pocket(dir, "pocket-empty-fr-dark", &pocket, &board, Mode::Dark);
    pocket.restring(english);
    pocket.render(&[], &[], &send);
    pocket.present_at(head, SCREEN);
    for mode in Mode::ALL {
        write_pocket(
            dir,
            &format!("pocket-empty-{}", mode.name()),
            &pocket,
            &board,
            mode,
        );
    }

    // The longest texts, wrapped and never cut, at each count.
    for (count, mode) in [
        (2, Mode::Light),
        (3, Mode::Dark),
        (4, Mode::Light),
        (5, Mode::Dark),
        (6, Mode::Light),
    ] {
        fresh(&pocket, &long_samples(false)[..count], &send, head);
        write_pocket(
            dir,
            &format!("pocket-long-{count}-{}", mode.name()),
            &pocket,
            &board,
            mode,
        );
    }
    pocket.restring(french);
    for mode in Mode::ALL {
        fresh(&pocket, &long_samples(true), &send, head);
        write_pocket(
            dir,
            &format!("pocket-long-fr-{}", mode.name()),
            &pocket,
            &board,
            mode,
        );
    }
    pocket.restring(english);

    // The keep awake card, off and on, pressed, focused, and turning.
    let battery = samples(false)[0].clone();
    for mode in Mode::ALL {
        for on in [false, true] {
            fresh(
                &pocket,
                &[battery.clone(), keep_awake(on, false)],
                &send,
                head,
            );
            let state = if on { "on" } else { "off" };
            write_pocket(
                dir,
                &format!("pocket-awake-{state}-{}", mode.name()),
                &pocket,
                &board,
                mode,
            );
        }
        // The whole pocket in French.
        pocket.restring(french);
        fresh(
            &pocket,
            &[samples(true)[0].clone(), keep_awake(true, true)],
            &send,
            head,
        );
        write_pocket(
            dir,
            &format!("pocket-awake-on-fr-{}", mode.name()),
            &pocket,
            &board,
            mode,
        );
        pocket.restring(english);
        for (state, name) in [(State::Pressed, "pressed"), (State::Focus, "focus")] {
            fresh(
                &pocket,
                &[battery.clone(), keep_awake(false, false)],
                &send,
                head,
            );
            pocket.show_switch_state(state);
            write_pocket(
                dir,
                &format!("pocket-awake-{name}-{}", mode.name()),
                &pocket,
                &board,
                mode,
            );
        }
        for on in [true, false] {
            fresh(
                &pocket,
                &[battery.clone(), keep_awake(on, false)],
                &send,
                head,
            );
            let turn = if on { "turn-on" } else { "turn-off" };
            for t in [Some(0.05), Some(0.12), Some(0.25), None] {
                pocket.pose_switches(t);
                let at = t.map_or("done".to_string(), |t| format!("{t:.2}s"));
                write_pocket(
                    dir,
                    &format!("pocket-awake-{turn}-{at}-{}", mode.name()),
                    &pocket,
                    &board,
                    mode,
                );
            }
        }
    }

    utility_snapshots(dir, &pocket, &board, &send, english, french);

    pocket.render(&cards[..4], &[], &send);
    pocket.present_at(head, SCREEN);
    pocket.mark_creature(true);
    // The new cards drawn once first: AppKit sets their layers as their
    // views stand the first time it draws them, which would undo the
    // first frame's scales.
    write_pocket(dir, "pocket-opening-open", &pocket, &board, Mode::Light);
    for t in [0.04, 0.1, 0.2, 0.35] {
        pocket.show_opening_at(Some(t));
        write_pocket(
            dir,
            &format!("pocket-opening-{t:.2}s"),
            &pocket,
            &board,
            Mode::Light,
        );
    }
    pocket.show_opening_at(None);
    pocket.present_at(NSPoint::new(1500.0, head.y), SCREEN);
    pocket.mark_creature(true);
    write_pocket(dir, "pocket-edge-light", &pocket, &board, Mode::Light);
    pocket.mark_creature(false);
}

/// The timer, note, network and disk cards: the timer and the note from
/// their modules (running, done, written, empty), the network and the
/// disk in their own words over made-up readings (a safe boot reads
/// nothing of this Mac), in English and French, light and dark.
fn utility_snapshots(
    dir: &str,
    pocket: &PocketWindow,
    board: &NSView,
    send: &SendInput,
    english: &Tr,
    french: &Tr,
) {
    use wibble::modules::{note::Note, timer::Timer};
    let key = |id: &'static str| ControlKey::new(id);
    for (lang, tr) in [("en", english), ("fr", french)] {
        let first = |module: &dyn Module, host: &TestHost| -> Card {
            module.cards(&host.tr).into_iter().next().expect("a card")
        };
        let host = |id: &'static str| {
            let host = TestHost::new(id);
            if lang == "fr" { host.french() } else { host }
        };
        let mut timer_host = host("timer");
        let mut timer = Timer::new();
        timer.start(&mut timer_host);
        let idle = first(&timer, &timer_host);
        testing::press(&mut timer, &mut timer_host, key("start"), Value::Press);
        timer.poll(
            &mut timer_host,
            Instant::now() + std::time::Duration::from_secs(347),
        );
        let running = first(&timer, &timer_host);
        timer.poll(
            &mut timer_host,
            Instant::now() + std::time::Duration::from_secs(1500),
        );
        let done = first(&timer, &timer_host);
        let mut note_host = host("note");
        let mut note = Note::new();
        note.start(&mut note_host);
        let empty = first(&note, &note_host);
        let text = if lang == "fr" {
            "Rappeler Léa pour le déjeuner de dimanche, et acheter du pain en rentrant"
        } else {
            "Call Grandma back about Sunday lunch, and buy bread on the way home"
        };
        testing::press(
            &mut note,
            &mut note_host,
            key("text"),
            Value::Text(text.into()),
        );
        let written = first(&note, &note_host);
        let network = |online: bool| {
            let (reading, detail, tone, urgency) = if online {
                let rate = |n: &str, unit: &'static str| tr.with(unit, &[("n", n)]);
                let (down, up) = if lang == "fr" {
                    ("1,2", "80")
                } else {
                    ("1.2", "80")
                };
                let detail = tr.with(
                    "network.rates",
                    &[
                        ("down", &rate(down, "network.mb")),
                        ("up", &rate(up, "network.kb")),
                    ],
                );
                (tr.get("network.online"), detail, Tone::Calm, 0)
            } else {
                (
                    tr.get("network.offline"),
                    tr.get("network.watching").to_string(),
                    Tone::Notice,
                    2,
                )
            };
            (
                "network",
                Card {
                    art: Default::default(),
                    key: key("network"),
                    title: tr.get("network.title").to_string(),
                    reading: reading.to_string(),
                    detail: Some(detail),
                    tone,
                    urgency,
                    actions: Vec::new(),
                },
            )
        };
        let disk = |full: bool| {
            let (free, word) = if full {
                ("4,2", "disk.almost_full")
            } else {
                ("212", "disk.plenty")
            };
            let free = if lang == "fr" {
                free.to_string()
            } else {
                free.replace(',', ".")
            };
            let gb = |n: &str| tr.with("disk.gb", &[("n", n)]);
            (
                "disk",
                Card {
                    art: Default::default(),
                    key: key("disk"),
                    title: tr.get("disk.title").to_string(),
                    reading: tr.get(word).to_string(),
                    detail: Some(
                        tr.with("disk.free", &[("free", &gb(&free)), ("total", &gb("494"))]),
                    ),
                    tone: if full { Tone::Notice } else { Tone::Calm },
                    urgency: u8::from(full),
                    actions: Vec::new(),
                },
            )
        };
        pocket.restring(tr);
        let sets = [
            (
                "busy",
                vec![
                    ("timer", running),
                    ("note", written),
                    network(true),
                    disk(true),
                ],
            ),
            (
                "calm",
                vec![
                    ("timer", idle),
                    ("note", empty),
                    network(false),
                    disk(false),
                ],
            ),
            ("done", vec![("timer", done)]),
        ];
        for (name, cards) in &sets {
            for mode in Mode::ALL {
                fresh(pocket, cards, send, CREATURE);
                write_pocket(
                    dir,
                    &format!("pocket-utils-{name}-{lang}-{}", mode.name()),
                    pocket,
                    board,
                    mode,
                );
            }
        }
    }
    pocket.restring(english);
}

/// The cards' panels, open in the pocket: the note's and the timer's from
/// their modules (empty, written and saved; waiting, running), with the
/// keep awake card off among the others, frames of the note's card
/// growing into its panel and of the timer's shrinking back, in English
/// and French, light and dark, and with Reduce Motion.
fn panel_snapshots(mtm: MainThreadMarker, dir: &str, english: &Tr, french: &Tr) {
    use wibble::module::Panel;
    use wibble::modules::{note::Note, timer::Timer};
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let pocket = PocketWindow::new(
        mtm,
        english,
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
    board.addSubview(pocket.view());
    let key = |id: &'static str| ControlKey::new(id);
    for (lang, tr) in [("en", english), ("fr", french)] {
        let french = lang == "fr";
        let host = |id: &'static str| {
            let host = TestHost::new(id);
            if french { host.french() } else { host }
        };
        let mut timer_host = host("timer");
        let mut timer = Timer::new();
        timer.start(&mut timer_host);
        let idle = (timer.cards(&timer_host.tr), timer.panel(&timer_host.tr));
        testing::press(&mut timer, &mut timer_host, key("start"), Value::Press);
        timer.poll(
            &mut timer_host,
            Instant::now() + std::time::Duration::from_secs(347),
        );
        let running = (timer.cards(&timer_host.tr), timer.panel(&timer_host.tr));
        let mut note_host = host("note");
        let mut note = Note::new();
        note.start(&mut note_host);
        let empty = (note.cards(&note_host.tr), note.panel(&note_host.tr));
        let text = if french {
            "Courses\nLait d’avoine, œufs, café en grains\nRappeler Léa pour dimanche"
        } else {
            "Shopping\nOat milk, eggs, coffee beans\nCall Grandma back about Sunday"
        };
        testing::press(
            &mut note,
            &mut note_host,
            key("text"),
            Value::Text(text.into()),
        );
        let written = (note.cards(&note_host.tr), note.panel(&note_host.tr));
        let battery = samples(french)[0].clone();
        pocket.restring(tr);
        let set = |timer: &(Vec<Card>, Option<Panel>), note: &(Vec<Card>, Option<Panel>)| {
            let cards = vec![
                ("timer", timer.0[0].clone()),
                ("note", note.0[0].clone()),
                keep_awake(false, french),
                battery.clone(),
            ];
            let panels: Vec<(&'static str, Panel)> = [("timer", &timer.1), ("note", &note.1)]
                .into_iter()
                .filter_map(|(module, panel)| Some((module, panel.clone()?)))
                .collect();
            (cards, panels)
        };
        for mode in Mode::ALL {
            let name = |what: &str| format!("panel-{what}-{lang}-{}", mode.name());
            // The cards, the keep awake card off among them.
            let (cards, panels) = set(&idle, &written);
            fresh_with(&pocket, &cards, &panels, &send, CREATURE);
            write_pocket(dir, &name("cards"), &pocket, &board, mode);
            // The note, written, then saved.
            pocket.open_card(1);
            pocket.present_at(CREATURE, SCREEN);
            write_pocket(dir, &name("note"), &pocket, &board, mode);
            pocket.write_in_panel(None, true);
            write_pocket(dir, &name("note-saved"), &pocket, &board, mode);
            // The note, empty.
            let (cards, panels) = set(&idle, &empty);
            fresh_with(&pocket, &cards, &panels, &send, CREATURE);
            pocket.open_card(1);
            pocket.present_at(CREATURE, SCREEN);
            write_pocket(dir, &name("note-empty"), &pocket, &board, mode);
            // The timer, waiting, then running.
            for (state, timer) in [("timer", &idle), ("timer-running", &running)] {
                let (cards, panels) = set(timer, &written);
                fresh_with(&pocket, &cards, &panels, &send, CREATURE);
                pocket.open_card(0);
                pocket.present_at(CREATURE, SCREEN);
                write_pocket(dir, &name(state), &pocket, &board, mode);
            }
            // The running card's buttons, on the card.
            let (cards, panels) = set(&running, &written);
            fresh_with(&pocket, &cards, &panels, &send, CREATURE);
            write_pocket(dir, &name("cards-running"), &pocket, &board, mode);
        }
        if french {
            continue;
        }
        // The note's card growing into its panel, then the timer's going back.
        let (cards, panels) = set(&idle, &written);
        fresh_with(&pocket, &cards, &panels, &send, CREATURE);
        pocket.mark_creature(false);
        write_pocket(dir, "panel-opening-cards", &pocket, &board, Mode::Light);
        pocket.open_card(1);
        pocket.present_at(CREATURE, SCREEN);
        for t in [0.0, 0.05, 0.1, 0.16, 0.25, 0.4] {
            pocket.pose_panel(Some(t));
            write_pocket(
                dir,
                &format!("panel-opening-{t:.2}s"),
                &pocket,
                &board,
                Mode::Light,
            );
        }
        pocket.pose_panel(None);
        write_pocket(dir, "panel-opening-open", &pocket, &board, Mode::Light);
        // Reduce Motion: the cards fading out, then the panel fading in.
        motion::force(Some(true));
        for (t, at) in [(0.03, "cards"), (0.09, "panel")] {
            pocket.pose_panel(Some(t));
            write_pocket(
                dir,
                &format!("panel-reduce-motion-{at}"),
                &pocket,
                &board,
                Mode::Light,
            );
        }
        motion::force(Some(false));
        pocket.pose_panel(None);
    }
    pocket.restring(english);
}

/// The panels of the modules that read the Mac, each open from its card
/// among three others, from the modules' made-up samples (reminders,
/// agenda, clipboard, your Mac, coding agents, battery), in English and
/// French, light and dark.
fn module_panel_snapshots(mtm: MainThreadMarker, dir: &str, english: &Tr, french: &Tr) {
    use wibble::module::Panel;
    use wibble::modules::{
        agenda::Agenda, agents::Agents, battery::Battery, clipboard::Clipboard, disk::Disk,
        keep_awake::KeepAwake, network::Network, reminders::Reminders, shelf::Shelf,
        system::System,
    };
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let pocket = PocketWindow::new(
        mtm,
        english,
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
    board.addSubview(pocket.view());
    for (lang, tr) in [("en", english), ("fr", french)] {
        let french = lang == "fr";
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
        let modules: Vec<(&'static str, &'static str, Box<dyn Module>)> = vec![
            (
                "reminders",
                "reminders",
                Box::new(Reminders::sample(french)),
            ),
            ("agenda", "agenda", Box::new(Agenda::sample(french))),
            (
                "clipboard",
                "clipboard",
                Box::new(Clipboard::sample(french)),
            ),
            ("system", "system", Box::new(System::sample())),
            ("agents", "agents", Box::new(agents)),
            ("battery", "battery", Box::new(Battery::sample())),
            (
                "keep_awake",
                "keep_awake",
                Box::new(KeepAwake::sample(Some(42))),
            ),
            (
                "keep_awake_off",
                "keep_awake",
                Box::new(KeepAwake::sample(None)),
            ),
            ("network", "network", Box::new(Network::sample())),
            ("disk", "disk", Box::new(Disk::sample())),
            (
                "shelf",
                "shelf",
                Box::new(Shelf::sample(
                    french,
                    Some(std::path::Path::new("docs/images/readme/kind-sprig.png")),
                )),
            ),
        ];
        pocket.restring(tr);
        let others = samples(french);
        for (name, id, module) in &modules {
            let card = module.cards(tr).into_iter().next().expect("a card");
            let panel: Panel = module.panel(tr).expect("a panel");
            let cards = vec![
                (*id, card),
                others[1].clone(),
                others[2].clone(),
                others[3].clone(),
            ];
            let panels = vec![(*id, panel)];
            for mode in Mode::ALL {
                fresh_with(&pocket, &cards, &panels, &send, CREATURE);
                pocket.open_card(0);
                pocket.present_at(CREATURE, SCREEN);
                write_pocket(
                    dir,
                    &format!("panel-{name}-{lang}-{}", mode.name()),
                    &pocket,
                    &board,
                    mode,
                );
                // The longest lists on a small screen: cut between rows.
                if ["agenda", "reminders", "system"].contains(name) {
                    fresh_with(&pocket, &cards, &panels, &send, CREATURE);
                    pocket.present_at(CREATURE, SMALL_SCREEN);
                    if *name == "agenda" {
                        write_pocket(
                            dir,
                            &format!("pocket-small-{lang}-{}", mode.name()),
                            &pocket,
                            &board,
                            mode,
                        );
                    }
                    pocket.open_card(0);
                    pocket.present_at(CREATURE, SMALL_SCREEN);
                    write_pocket(
                        dir,
                        &format!("panel-{name}-small-{lang}-{}", mode.name()),
                        &pocket,
                        &board,
                        mode,
                    );
                }
            }
        }
    }
    pocket.restring(english);
}

/// The pocket drawn anew with `cards` and the `panels` they open.
fn fresh_with(
    pocket: &PocketWindow,
    cards: &[(&'static str, Card)],
    panels: &[(&'static str, wibble::module::Panel)],
    send: &SendInput,
    head: NSPoint,
) {
    pocket.render(&[], &[], send);
    pocket.render(cards, panels, send);
    pocket.present_at(head, SCREEN);
}

/// The pocket drawn anew with `cards` (no view kept from before, so
/// nothing is still moving), over a head at `head`.
fn fresh(pocket: &PocketWindow, cards: &[(&'static str, Card)], send: &SendInput, head: NSPoint) {
    pocket.render(&[], &[], send);
    pocket.render(cards, &[], send);
    pocket.present_at(head, SCREEN);
}

/// The creature menu as the app fills it (`app::menu::creature_items`):
/// its kind's toys (the kind of `WIBBLE_KIND`), the modules' rows in
/// their groups, hiding completely. Nothing chosen reaches the app.
fn menu_items(started: &Started, tr: &Tr) -> Vec<Item> {
    let kind = wibble::creature::kind::of(habitat::current().creature)
        .unwrap_or(&wibble::creature::kind::JELLY);
    let offered: Vec<wibble::app::menu::Offered> = started
        .modules
        .iter()
        .map(|m| (m.id(), m.name(tr), m.menu(tr)))
        .collect();
    let (_inbox, post) = wibble::app::signals::Inbox::new();
    wibble::app::menu::creature_items(tr, kind.toys, &offered, &post, false, true).0
}

/// The creature's right-click menu over a patch of sky: closed, a row
/// chosen from the keyboard, Play opened from the keyboard, in light and
/// dark, and near the screen's right edge, where it and its submenu open
/// leftward.
fn creature_menu_snapshots(mtm: MainThreadMarker, dir: &str, started: &Started, tr: &Tr) {
    let play = [Key::Type("p".to_string(), 0.0), Key::Right, Key::Down];
    // The Brain and Wibble submenus, opened from the keyboard by their
    // titles' first letters.
    let opening = |title: &str| {
        let start: String = title.to_lowercase().chars().take(2).collect();
        [Key::Type(start, 0.0), Key::Right]
    };
    let brain = opening(tr.get("core.menu.brain"));
    let looks = opening(tr.get("core.menu.looks"));
    let middle = NSRect::new(NSPoint::new(330.0, 110.0), NSSize::new(120.0, 140.0));
    let edge = NSRect::new(NSPoint::new(1370.0, 110.0), NSSize::new(120.0, 140.0));
    let scenes: [(&str, Mode, NSRect, &[Key]); 11] = [
        ("menu-brain-light", Mode::Light, middle, &brain),
        ("menu-brain-dark", Mode::Dark, middle, &brain),
        ("menu-looks-light", Mode::Light, middle, &looks),
        ("menu-looks-dark", Mode::Dark, middle, &looks),
        ("menu-light", Mode::Light, middle, &[]),
        ("menu-first-dark", Mode::Dark, middle, &[Key::Down]),
        ("menu-last-light", Mode::Light, middle, &[Key::Up]),
        ("menu-play-light", Mode::Light, middle, &play),
        ("menu-play-dark", Mode::Dark, middle, &play),
        ("menu-edge-light", Mode::Light, edge, &play),
        ("menu-edge-dark", Mode::Dark, edge, &play),
    ];
    for (name, mode, creature, keys) in scenes {
        let menu = CreatureMenu::new(mtm, Rc::new(|| {}));
        menu.set_items(menu_items(started, tr), String::new());
        let palette = Palette::new(habitat::current(), 0, mode);
        let board = NSView::initWithFrame(NSView::alloc(mtm), SCREEN);
        board.setWantsLayer(true);
        board.setAppearance(mode.appearance().as_deref());
        if let Some(layer) = board.layer() {
            layer.setBackgroundColor(Some(&palette.sky(SkyPhase::Day)[1].cg()));
        }
        let view = menu.view();
        board.addSubview(&view);
        // The pointer on the creature, a third of the way down.
        let pointer = NSPoint::new(
            creature.origin.x + creature.size.width / 2.0,
            creature.origin.y + creature.size.height * 2.0 / 3.0,
        );
        menu.stage(creature, pointer, SCREEN);
        for key in keys {
            menu.send(Input::Key(key.clone()));
        }
        // Only the menu and some sky around it.
        let around = 24.0;
        let size = view.frame().size;
        board.setFrame(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(size.width + 2.0 * around, size.height + 2.0 * around),
        ));
        view.setFrameOrigin(NSPoint::new(around, around));
        let png = detail::png(&board).expect("draw the menu");
        let path = format!("{dir}/{name}.png");
        std::fs::write(&path, png).expect("write the menu");
        println!("{path}");
    }
}

/// The agenda, reminders and clipboard cards, as those modules word them
/// (fixtures, not this Mac's calendar, reminders or clipboard), in
/// English or French.
fn helpers(french: bool) -> Vec<(&'static str, Card)> {
    let t = |en: &'static str, fr: &'static str| if french { fr } else { en };
    let mut agenda = sample(
        "agenda",
        "Agenda",
        t(
            "Design review in 4\u{a0}min",
            "Revue de design dans 4\u{a0}min",
        ),
        Some(t("2:30\u{a0}pm, Work", "14\u{a0}h\u{a0}30, Travail")),
        Tone::Notice,
        None,
    );
    agenda.urgency = 2;
    let reminders = sample(
        "reminders",
        t("Reminders", "Rappels"),
        t(
            "Call the bakery, due 4\u{a0}pm",
            "Appeler la boulangerie, à 16\u{a0}h",
        ),
        Some(t("2 more today", "Encore 2 aujourd’hui")),
        Tone::Calm,
        Some(("done", t("Done", "Fait"), MenuKind::Do)),
    );
    let clipboard = sample(
        "clipboard",
        t("Clipboard", "Presse-papiers"),
        "https://example.com/a/very/lo…",
        Some(t("19 more", "19 autres")),
        Tone::Calm,
        Some(("again", t("Copy again", "Recopier"), MenuKind::Do)),
    );
    let free = sample(
        "agenda",
        "Agenda",
        t("Free until 3\u{a0}pm", "Libre jusqu’à 15\u{a0}h"),
        Some(t(
            "Lunch with Camille, Home",
            "Déjeuner avec Camille, Maison",
        )),
        Tone::Calm,
        None,
    );
    let refused = sample(
        "reminders",
        t("Reminders", "Rappels"),
        t("Cannot see your reminders", "Ne voit pas vos rappels"),
        Some(t("Allow it in Settings", "Autorisez-le dans les réglages")),
        Tone::Calm,
        None,
    );
    let empty = sample(
        "clipboard",
        t("Clipboard", "Presse-papiers"),
        t("Nothing copied yet", "Rien de copié pour l’instant"),
        Some(t(
            "Copy some text and it shows here",
            "Copiez un texte et il s’affiche ici",
        )),
        Tone::Calm,
        None,
    );
    vec![
        ("agenda", agenda),
        ("reminders", reminders),
        ("clipboard", clipboard),
        ("agenda", free),
        ("reminders", refused),
        ("clipboard", empty),
    ]
}

/// The helpers' cards in the pocket, light and dark, then in French.
fn helper_snapshots(mtm: MainThreadMarker, dir: &str, english: &Tr, french: &Tr) {
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let pocket = PocketWindow::new(
        mtm,
        english,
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
    board.addSubview(pocket.view());
    for mode in Mode::ALL {
        fresh(&pocket, &helpers(false), &send, CREATURE);
        write_pocket(
            dir,
            &format!("pocket-helpers-{}", mode.name()),
            &pocket,
            &board,
            mode,
        );
    }
    pocket.restring(french);
    fresh(&pocket, &helpers(true), &send, CREATURE);
    write_pocket(dir, "pocket-helpers-fr-light", &pocket, &board, Mode::Light);
}

/// The coding agents' cards (the module's sample looks, not this Mac's
/// agents): Claude Code's quota, its tokens before the install, Codex's
/// quota, and the keep awake card; light and dark, then in French.
fn agents_snapshots(
    mtm: MainThreadMarker,
    dir: &str,
    started: &Started,
    english: &Tr,
    french: &Tr,
) {
    let Some(before) = started.modules.iter().find(|m| m.id() == "agents") else {
        return;
    };
    let mut installed = modules::agents::Agents::sample(true);
    let mut host = TestHost::new("agents");
    installed.start(&mut host);
    testing::press(
        &mut installed,
        &mut host,
        ControlKey::new("on"),
        Value::Set(true),
    );
    let cards = |tr: &Tr, french: bool| -> Vec<(&'static str, Card)> {
        let quota = installed.cards(tr);
        let tokens = before.cards(tr);
        let mut cards: Vec<(&'static str, Card)> = [quota.first(), tokens.first(), quota.get(1)]
            .into_iter()
            .flatten()
            .map(|card| ("agents", card.clone()))
            .collect();
        cards.push(keep_awake(false, french));
        cards
    };
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let pocket = PocketWindow::new(
        mtm,
        english,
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
    board.addSubview(pocket.view());
    for mode in Mode::ALL {
        fresh(&pocket, &cards(english, false), &send, CREATURE);
        write_pocket(
            dir,
            &format!("pocket-agents-{}", mode.name()),
            &pocket,
            &board,
            mode,
        );
    }
    pocket.restring(french);
    fresh(&pocket, &cards(french, true), &send, CREATURE);
    write_pocket(dir, "pocket-agents-fr-light", &pocket, &board, Mode::Light);
}

/// One snapshot of the pocket as a profile shapes it.
struct Custom<'a> {
    name: &'a str,
    grid: wibble::module::pocket::Grid,
    /// The cards chosen: a sample's place, its size, lead, icon and tint.
    chosen: &'a [(
        usize,
        wibble::module::pocket::Size,
        wibble::module::pocket::Lead,
        bool,
        wibble::module::pocket::Tint,
    )],
    compact: bool,
    position: wibble::module::pocket::Position,
    french: bool,
    mode: Mode,
    screen: NSRect,
    /// Drawn on its screen, beside the creature, rather than alone.
    scene: bool,
    help: bool,
    /// The card with the keyboard, if any.
    focus: Option<usize>,
}

/// The icon a sample card's module shows.
fn sample_icon(module: &str) -> Icon {
    match module {
        "sample_power" | "battery" => Icon::Battery,
        "sample_awake" => Icon::Cup,
        "sample_timer" => Icon::Timer,
        "sample_music" => Icon::Music,
        _ => Icon::Chip,
    }
}

/// The pocket shaped by its profile: grids up to 4 x 3 with wide and tall
/// cards, compact and comfortable, the cards' looks (words first, icons,
/// tints), above, on the left, on the right and where there is room (on
/// its screen, beside the creature), the keys over it, a card with the
/// keyboard; light and dark, English and French, a small screen.
fn custom_snapshots(mtm: MainThreadMarker, dir: &str, english: &Tr, french: &Tr) {
    use wibble::module::pocket::{
        self, CardId, Grid, Lead, Offered, Position, Profile, Size, Slot, Tint,
    };
    use wibble::ui::pocket::layout::Spot;
    use wibble::ui::pocket::{CardLook, PocketLook};
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let pocket = PocketWindow::new(
        mtm,
        english,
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
    board.addSubview(pocket.view());
    let body_view = NSView::initWithFrame(NSView::alloc(mtm), NSRect::ZERO);
    body_view.setWantsLayer(true);
    board.addSubview(&body_view);
    let one = |at: usize| (at, Size::ONE, Lead::Figure, false, Tint::Plain);
    let wide = |at: usize| (at, Size::WIDE, Lead::Figure, false, Tint::Plain);
    let tall = |at: usize| (at, Size::TALL, Lead::Figure, false, Tint::Plain);
    let looks = [
        (0, Size::ONE, Lead::Figure, true, Tint::Moss),
        (4, Size::WIDE, Lead::Words, true, Tint::Accent),
        (2, Size::ONE, Lead::Figure, true, Tint::Loop),
        (5, Size::ONE, Lead::Words, false, Tint::Soil),
        (3, Size::ONE, Lead::Figure, true, Tint::Plain),
    ];
    let spans_2x2 = [wide(0), one(2), one(3)];
    let spans_3x3 = [tall(4), wide(0), one(2), one(3), wide(5)];
    let spans_4x3 = [wide(4), tall(0), one(2), one(3), tall(5), wide(7)];
    let few = [one(0), one(4)];
    let base = Custom {
        name: "",
        grid: Grid::any(2, 2),
        chosen: &[],
        compact: false,
        position: Position::Above,
        french: false,
        mode: Mode::Light,
        screen: SCREEN,
        scene: false,
        help: false,
        focus: None,
    };
    let shots = [
        Custom {
            name: "custom-2x2-spans-light",
            chosen: &spans_2x2,
            ..base
        },
        Custom {
            name: "custom-2x2-spans-compact-light",
            chosen: &spans_2x2,
            compact: true,
            ..base
        },
        Custom {
            name: "custom-3x3-spans-dark",
            grid: Grid::any(3, 3),
            chosen: &spans_3x3,
            mode: Mode::Dark,
            ..base
        },
        Custom {
            name: "custom-3x3-spans-compact-fr-light",
            grid: Grid::any(3, 3),
            chosen: &spans_3x3,
            compact: true,
            french: true,
            ..base
        },
        Custom {
            name: "custom-4x3-spans-light",
            grid: Grid::any(4, 3),
            chosen: &spans_4x3,
            ..base
        },
        Custom {
            name: "custom-4x3-spans-compact-dark",
            grid: Grid::any(4, 3),
            chosen: &spans_4x3,
            compact: true,
            mode: Mode::Dark,
            ..base
        },
        Custom {
            name: "custom-4x3-small-light",
            grid: Grid::any(4, 3),
            chosen: &spans_4x3,
            screen: SMALL_SCREEN,
            ..base
        },
        Custom {
            name: "custom-looks-light",
            grid: Grid::any(3, 2),
            chosen: &looks,
            ..base
        },
        Custom {
            name: "custom-looks-dark",
            grid: Grid::any(3, 2),
            chosen: &looks,
            mode: Mode::Dark,
            ..base
        },
        Custom {
            name: "custom-looks-compact-fr-light",
            grid: Grid::any(3, 2),
            chosen: &looks,
            compact: true,
            french: true,
            ..base
        },
        Custom {
            name: "custom-looks-compact-fr-dark",
            grid: Grid::any(3, 2),
            chosen: &looks,
            compact: true,
            french: true,
            mode: Mode::Dark,
            ..base
        },
        Custom {
            name: "custom-scene-above-light",
            chosen: &few,
            scene: true,
            screen: MIDDLE_SCREEN,
            ..base
        },
        Custom {
            name: "custom-scene-right-light",
            chosen: &few,
            position: Position::Right,
            scene: true,
            screen: MIDDLE_SCREEN,
            ..base
        },
        Custom {
            name: "custom-scene-left-dark",
            chosen: &few,
            position: Position::Left,
            scene: true,
            screen: MIDDLE_SCREEN,
            mode: Mode::Dark,
            ..base
        },
        Custom {
            name: "custom-scene-auto-small-light",
            grid: Grid::any(2, 3),
            chosen: &few,
            position: Position::Auto,
            scene: true,
            screen: SMALL_SCREEN,
            ..base
        },
        Custom {
            name: "custom-keys-light",
            chosen: &few,
            help: true,
            ..base
        },
        Custom {
            name: "custom-keys-fr-dark",
            chosen: &few,
            help: true,
            french: true,
            mode: Mode::Dark,
            ..base
        },
        Custom {
            name: "custom-keys-compact-small-light",
            grid: Grid::any(2, 1),
            chosen: &few,
            help: true,
            compact: true,
            screen: SMALL_SCREEN,
            ..base
        },
        Custom {
            name: "custom-focus-light",
            chosen: &few,
            focus: Some(2),
            ..base
        },
    ];
    for shot in shots {
        let mut cards = samples(shot.french);
        cards.extend(long_samples(shot.french));
        let tr = if shot.french { french } else { english };
        pocket.restring(tr);
        let ids: Vec<CardId> = cards
            .iter()
            .map(|(module, card)| CardId::new(module, card.key))
            .collect();
        let offered: Vec<Offered> = ids
            .iter()
            .zip(&cards)
            .map(|(card, (_, shown))| Offered {
                card,
                urgency: shown.urgency,
            })
            .collect();
        let mut profile = Profile {
            grid: shot.grid,
            slots: shot
                .chosen
                .iter()
                .map(|(at, size, lead, icon, tint)| Slot {
                    size: *size,
                    lead: *lead,
                    icon: *icon,
                    tint: *tint,
                    ..Slot::new(ids[*at].clone())
                })
                .collect(),
            ..Profile::default()
        };
        // The cards chosen in order, the free cells Wibble's choice.
        profile.slots = pocket::place::fit_into(&profile.slots, shot.grid).0;
        pocket::place::fill_with_choices(&mut profile);
        let head = NSPoint::new(
            shot.screen.size.width * if shot.scene { 0.45 } else { 0.4 },
            CREATURE.y,
        );
        let body = NSRect::new(
            NSPoint::new(head.x - 55.0, head.y - 120.0),
            NSSize::new(110.0, 120.0),
        );
        pocket.set_body(Some(body));
        pocket.set_look(PocketLook {
            compact: shot.compact,
            position: shot.position,
            ..PocketLook::default()
        });
        pocket.show_help(false);
        // The screen's room, as the core asks it.
        let room = pocket.grid_room_in(head, shot.screen);
        // The grid as the core gets it: cut by the screen, the columns it
        // cuts given back as rows.
        let room = pocket::Grid::any(room.0, room.1);
        let solved = pocket::solve(&profile, room, &offered, pocket::How::default());
        let shown: Vec<(&'static str, Card)> = solved
            .placed
            .iter()
            .map(|p| cards[ids.iter().position(|id| *id == p.card).unwrap()].clone())
            .collect();
        let spots: Vec<Spot> = solved
            .placed
            .iter()
            .map(|p| {
                let (wide, tall) = p.span();
                Spot {
                    column: p.column.into(),
                    row: p.row.into(),
                    wide: wide.into(),
                    tall: tall.into(),
                }
            })
            .collect();
        let looks: Vec<CardLook> = solved
            .placed
            .iter()
            .zip(&shown)
            .map(|(p, (module, _))| match p.source {
                pocket::Source::Chosen(slot) => {
                    let slot = &profile.slots[slot];
                    CardLook {
                        compact: false,
                        lead: slot.lead,
                        icon: slot.icon.then(|| sample_icon(module)),
                        tint: slot.tint,
                        span: p.size.span(),
                        hue: Tint::Plain,
                        no_gauge: !slot.gauge,
                        stand_in: false,
                    }
                }
                _ => CardLook::default(),
            })
            .collect();
        pocket.render(&[], &[], &send);
        pocket.render_at(&shown, &spots, &looks, &[], &send);
        pocket.present_at(head, shot.screen);
        if shot.help {
            pocket.show_help(true);
            pocket.present_at(head, shot.screen);
        }
        pocket.show_switch_state(State::Default);
        if let Some(index) = shot.focus {
            pocket.show_card_state(index, State::Focus);
        }
        if shot.scene {
            write_scene(
                dir,
                &format!("pocket-{}", shot.name),
                &pocket,
                &board,
                (&body_view, body),
                shot.mode,
                shot.screen,
            );
        } else {
            body_view.setHidden(true);
            write_pocket(
                dir,
                &format!("pocket-{}", shot.name),
                &pocket,
                &board,
                shot.mode,
            );
        }
    }
    pocket.show_help(false);
}

/// The pocket on its screen (`screen`, the sky behind), where its panel
/// would be, the creature's body drawn as a moss pebble.
fn write_scene(
    dir: &str,
    name: &str,
    pocket: &PocketWindow,
    board: &NSView,
    (body_view, body): (&NSView, NSRect),
    mode: Mode,
    screen: NSRect,
) {
    let palette = Palette::new(habitat::current(), 0, mode);
    board.setAppearance(mode.appearance().as_deref());
    pocket.set_appearance(mode.appearance().as_deref());
    if let Some(layer) = board.layer() {
        layer.setBackgroundColor(Some(&palette.sky(SkyPhase::Day)[1].cg()));
    }
    board.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), screen.size));
    let view = pocket.view();
    view.setFrameOrigin(pocket.panel().frame().origin);
    body_view.setHidden(false);
    body_view.setFrame(body);
    if let Some(layer) = body_view.layer() {
        layer.setBackgroundColor(Some(&palette.cg(wibble::ui::design::palette::Token::Moss)));
        layer.setCornerRadius(40.0);
    }
    let png = detail::png(board).expect("draw the scene");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write the scene");
    println!("{path}");
    body_view.setHidden(true);
}
