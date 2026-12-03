//! Draws the welcome offscreen, every step from made-up answers (no
//! permission is asked, nothing of this Mac is read): the egg hatching
//! frame by frame, the name (empty and typed), the colours (each theme),
//! the modes (each one, and run again), each permission in each state
//! (not asked, asking, allowed, refused, out of reach), the tips (with
//! and without the shortcut), opening at login (proposed, put off, on
//! already), the keys over it; in light and dark,
//! English and French (said tu, and every step said vous in light), on a
//! roomy and a small screen; the tu or vous step with each chosen. Then
//! the Settings pages of the helpers that need a permission, with what
//! macOS allows, and Language and Brain with tu or vous and Character.
//! `cargo run --example welcome_snapshot` writes them in sRGB to
//! target/welcome-snapshots/ (or the folder given).
//! `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`) draws them in that kind's habitat.

use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2_app_kit::NSApplication;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::app::welcome::{Preview, preview};
use wibble::i18n::{self, Address, Lang, Strings, Tr};
use wibble::module::Module;
use wibble::modules;
use wibble::modules::access::{Access, Permission};
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{self, Mode};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail::flow::Place;
use wibble::ui::detail::{self, DetailHandlers, DetailWindow};
use wibble::ui::settings_page::{self, Given};

const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
const SMALL_SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(640.0, 500.0));
/// Where the wibble's head will be once it arrives, at the bottom middle
/// of the screen: the welcome opens from there while it waits out of
/// sight (`app::welcome`).
const CREATURE: NSPoint = NSPoint::new(756.0, 159.0);

/// Every table in `lang`, said by the kind of the habitat drawn.
fn tr(lang: Lang) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS, &i18n::welcome::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    let mut tr = Tr::new(lang, &tables);
    tr.set_kind(habitat::current().creature);
    tr
}

/// French, saying `address`.
fn french_as(address: Address) -> Tr {
    let mut tr = tr(Lang::Fr);
    tr.set_address(address);
    tr
}

fn names(tr: &Tr) -> Vec<(&'static str, String)> {
    modules::all()
        .iter()
        .map(|module| (module.id(), module.name(tr)))
        .collect()
}

fn write(dir: &str, name: &str, window: &DetailWindow) {
    let png = detail::png(window.view()).expect("draw the window");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write the snapshot");
    println!("{path}");
}

/// One shot: its name, the step, the mode, what macOS says.
struct Shot {
    name: &'static str,
    again: bool,
    mode: &'static str,
    step: &'static str,
    access: Vec<(Permission, Access)>,
    asked: bool,
    on: Vec<&'static str>,
    shortcut: bool,
    /// Opening at login: on now, chosen on its step (`None`: not offered).
    login: Option<(bool, bool)>,
    /// Who answers chosen on the brain's step.
    brain: usize,
}

impl Shot {
    fn new(name: &'static str, mode: &'static str, step: &'static str) -> Shot {
        Shot {
            name,
            again: false,
            mode,
            step,
            access: Vec::new(),
            asked: false,
            on: vec!["battery", "keep_awake", "note", "system", "timer"],
            shortcut: false,
            login: None,
            brain: 0,
        }
    }
}

fn shots() -> Vec<Shot> {
    let granted = |p| vec![(p, Access::Granted)];
    vec![
        Shot::new("01-hello", "sidekick", "hello"),
        Shot {
            again: true,
            ..Shot::new("01-hello-again", "keep", "hello")
        },
        Shot::new("01b-kind", "sidekick", "kind"),
        Shot::new("02-name", "sidekick", "name"),
        Shot::new("02b-address", "sidekick", "address"),
        Shot::new("03-colour", "sidekick", "colour"),
        Shot::new("04-pocket-essentials", "sidekick", "pocket"),
        Shot::new("04-pocket-creature", "creature", "pocket"),
        Shot::new("04-pocket-everything", "everything", "pocket"),
        Shot {
            again: true,
            ..Shot::new("04-pocket-again", "keep", "pocket")
        },
        // A crowded pocket: nine tiles, then every card.
        Shot {
            again: true,
            on: vec![
                "battery",
                "timer",
                "note",
                "system",
                "keep_awake",
                "agenda",
                "reminders",
                "clipboard",
            ],
            ..Shot::new("04-pocket-nine", "keep", "pocket")
        },
        Shot {
            again: true,
            on: vec![
                "battery",
                "timer",
                "note",
                "system",
                "keep_awake",
                "agenda",
                "reminders",
                "clipboard",
                "network",
                "disk",
                "agents",
            ],
            ..Shot::new("04-pocket-all", "keep", "pocket")
        },
        Shot::new("04b-brain", "sidekick", "brain"),
        Shot {
            brain: 1,
            ..Shot::new("04b-brain-local", "sidekick", "brain")
        },
        Shot {
            brain: 2,
            ..Shot::new("04b-brain-key", "sidekick", "brain")
        },
        Shot {
            brain: 3,
            ..Shot::new("04b-brain-claude", "sidekick", "brain")
        },
        Shot::new("05-calendars-not-yet", "everything", "calendars"),
        Shot {
            asked: true,
            ..Shot::new("05-calendars-asking", "everything", "calendars")
        },
        Shot {
            access: granted(Permission::Calendars),
            on: vec!["agenda", "battery"],
            ..Shot::new("05-calendars-granted", "everything", "calendars")
        },
        Shot {
            access: vec![(Permission::Calendars, Access::Denied)],
            ..Shot::new("05-calendars-denied", "everything", "calendars")
        },
        Shot {
            access: vec![(Permission::Calendars, Access::Unavailable)],
            ..Shot::new("05-calendars-unavailable", "everything", "calendars")
        },
        Shot::new("06-reminders-not-yet", "everything", "reminders"),
        Shot::new("07-clipboard-off", "everything", "clipboard"),
        Shot {
            on: vec!["clipboard"],
            ..Shot::new("07-clipboard-on", "everything", "clipboard")
        },
        Shot {
            access: vec![(Permission::Pasteboard, Access::Denied)],
            ..Shot::new("07-clipboard-denied", "everything", "clipboard")
        },
        Shot {
            login: Some((false, true)),
            ..Shot::new("07b-login", "sidekick", "login")
        },
        Shot {
            login: Some((false, false)),
            ..Shot::new("07b-login-not-now", "sidekick", "login")
        },
        Shot {
            again: true,
            login: Some((true, true)),
            ..Shot::new("07b-login-again-on", "keep", "login")
        },
        Shot::new("08-tips", "sidekick", "tips"),
        Shot {
            shortcut: true,
            ..Shot::new("08-tips-shortcut", "sidekick", "tips")
        },
    ]
}

fn show(window: &DetailWindow, shot: &Shot, tr: &Tr, theme: usize) {
    let screen = preview(
        &Preview {
            again: shot.again,
            mode: shot.mode,
            step: shot.step,
            access: &shot.access,
            asked: shot.asked,
            on: &shot.on,
            shortcut: shot.shortcut.then(|| "⌃⌥Space".to_string()),
            theme,
            login: shot.login,
            kinds: &wibble::app::welcome::every_kind(tr),
            kind: 0,
            brain: shot.brain,
            found: Default::default(),
        },
        tr,
        &names(tr),
    );
    window.restring(tr);
    window.welcome().render(&screen);
    // Its hatching over: the jelly out (the frames have their own shots).
    window.welcome().hatch_at(10.0);
    window.welcome().settle();
}

fn main() {
    // Before any module exists: no watcher, no permission prompt.
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/welcome-snapshots".into());
    // Names after the folder (`-- <folder> 01-hello-again,08-tips`): only
    // those steps, in every look, and nothing else.
    let only: Option<Vec<String>> = std::env::args()
        .nth(2)
        .map(|names| names.split(',').map(|n| n.trim().to_string()).collect());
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
    let french_vous = french_as(Address::Vous);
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
    window.set_places(&[Place::Welcome], &english);
    window.present_at(CREATURE, SCREEN);
    window.present_place(Place::Welcome);
    window.pin_sky(Some(SkyPhase::Day));

    let looks = [
        ("en-light", &english, Mode::Light),
        ("en-dark", &english, Mode::Dark),
        ("fr-light", &french, Mode::Light),
        ("fr-dark", &french, Mode::Dark),
        ("fr-vous-light", &french_vous, Mode::Light),
    ];
    for (look, tr, mode) in looks {
        window.set_appearance(mode.appearance().as_deref());
        for shot in shots() {
            if only
                .as_ref()
                .is_some_and(|names| !names.iter().any(|n| n == shot.name))
            {
                continue;
            }
            show(&window, &shot, tr, 0);
            write(&dir, &format!("welcome-{}-{look}", shot.name), &window);
        }
    }
    if only.is_some() {
        return;
    }

    // Tu or vous: each chosen, the page said that way.
    for (address, name) in [(Address::Tu, "tu"), (Address::Vous, "vous")] {
        let tr = french_as(address);
        for mode in Mode::ALL {
            window.set_appearance(mode.appearance().as_deref());
            show(
                &window,
                &Shot::new("address", "sidekick", "address"),
                &tr,
                0,
            );
            write(
                &dir,
                &format!("welcome-02b-address-{name}-fr-{}", mode.name()),
                &window,
            );
        }
    }

    // The name typed, its pebble under the jelly following it.
    window.set_appearance(Mode::Light.appearance().as_deref());
    show(&window, &Shot::new("name", "sidekick", "name"), &english, 0);
    window.welcome().type_name("Plume");
    write(&dir, "welcome-02-name-typed-en-light", &window);

    // Each colour, the window wearing it.
    let themes = habitat::current().themes;
    for (theme, name) in themes.iter().map(|theme| theme.name).enumerate() {
        palette::set_theme(name);
        for mode in Mode::ALL {
            window.set_appearance(mode.appearance().as_deref());
            show(
                &window,
                &Shot::new("colour", "sidekick", "colour"),
                &english,
                theme,
            );
            write(
                &dir,
                &format!(
                    "welcome-03-colour-{}-{}",
                    name.to_lowercase().replace(' ', "_"),
                    mode.name()
                ),
                &window,
            );
        }
    }
    palette::set_theme(themes[0].name);

    // The egg hatching, frame by frame.
    window.set_appearance(Mode::Light.appearance().as_deref());
    show(
        &window,
        &Shot::new("hello", "sidekick", "hello"),
        &english,
        0,
    );
    for t in [0.1, 0.3, 0.7, 1.1, 1.36, 1.6, 1.8, 1.95, 2.15, 2.48, 2.7] {
        window.welcome().hatch_at(t);
        write(
            &dir,
            &format!("welcome-hatch-{:03}", (t * 100.0) as u32),
            &window,
        );
    }

    // The keys over the page.
    show(
        &window,
        &Shot::new("pocket", "sidekick", "pocket"),
        &english,
        0,
    );
    window.welcome().show_keys();
    write(&dir, "welcome-keys-en-light", &window);
    window.welcome().show_keys();

    // A small screen: the drawing over the words, the words scrolling.
    window.present_at(NSPoint::new(320.0, 80.0), SMALL_SCREEN);
    for (look, tr, mode) in [
        ("en-light", &english, Mode::Light),
        ("fr-dark", &french, Mode::Dark),
    ] {
        window.set_appearance(mode.appearance().as_deref());
        for shot in shots() {
            show(&window, &shot, tr, 0);
            write(&dir, &format!("small-{}-{look}", shot.name), &window);
        }
    }
    window.set_appearance(Mode::Light.appearance().as_deref());
    show(
        &window,
        &Shot::new("address", "sidekick", "address"),
        &french_as(Address::Vous),
        0,
    );
    write(&dir, "small-02b-address-vous-fr-light", &window);

    // Settings: what macOS allows each helper that needs it.
    window.present_at(CREATURE, SCREEN);
    window.set_places(&[Place::Settings], &english);
    window.present_place(Place::Settings);
    for (look, tr, mode) in [
        ("en-light", &english, Mode::Light),
        ("fr-dark", &french, Mode::Dark),
    ] {
        window.set_appearance(mode.appearance().as_deref());
        let french = std::ptr::eq(tr, &french);
        let mut agenda = modules::agenda::Agenda::sample(french);
        let mut reminders = modules::reminders::Reminders::sample(french);
        let mut clipboard = modules::clipboard::Clipboard::sample(french);
        let helpers: Vec<&mut dyn Module> = vec![&mut agenda, &mut clipboard, &mut reminders];
        let sections: Vec<_> = helpers.iter().map(|m| (m.id(), m.settings(tr))).collect();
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
        for entry in window.settings().entries() {
            window.settings().select(entry);
            write(
                &dir,
                &format!(
                    "settings-access-{}-{look}",
                    entry.module.unwrap_or(entry.page.id())
                ),
                &window,
            );
        }
    }

    // Settings: General › Language (tu or vous in French) and AI › Brain
    // turned on (its Character), from modules on test hosts.
    for (look, tr, mode) in [
        ("en-light", tr(Lang::En), Mode::Light),
        ("fr-light", french_as(Address::Tu), Mode::Light),
        ("fr-vous-dark", french_as(Address::Vous), Mode::Dark),
    ] {
        window.set_appearance(mode.appearance().as_deref());
        voice_settings(&window, &dir, &tr, look);
    }
}

/// The Language and Brain pages, the brain on with made-up parts (no
/// Keychain, no engine, no command looked for).
fn voice_settings(window: &DetailWindow, dir: &str, tr: &Tr, look: &str) {
    use std::sync::Arc;
    use wibble::module::{ControlKey, Value};
    use wibble::modules::brain::{Brain, Canned, Engine, InMemory, Memory, Parts, Plan};
    use wibble::modules::testing::{self, TestHost};
    let mut look_host = TestHost::new("creature");
    look_host.tr = self::tr(tr.lang());
    let mut creature = modules::creature::Look::new();
    creature.start(&mut look_host);
    if tr.address() == Address::Vous {
        testing::press(
            &mut creature,
            &mut look_host,
            ControlKey::new("address"),
            Value::Pick(1),
        );
    }
    let mut brain = Brain::with(Parts {
        secrets: Arc::new(InMemory::default()),
        memory: Memory::in_dir(None),
        dir: None,
        make: Box::new(|_| Box::new(Canned(Ok(String::new()))) as Box<dyn Engine>),
        find: Arc::new(|_, _| None),
        plan: Arc::new(|_, _, _| Some(Plan::Unknown)),
        home: None,
        inherited: None,
        status: Arc::new(|_, _, _, _| None),
        scout: wibble::modules::brain::Scout::bare(),
    });
    let mut brain_host = TestHost::new("brain");
    brain.start(&mut brain_host);
    testing::press(
        &mut brain,
        &mut brain_host,
        ControlKey::new("on"),
        Value::Set(true),
    );
    testing::press(
        &mut brain,
        &mut brain_host,
        ControlKey::new("engine"),
        Value::Pick(0),
    );
    let modules: Vec<&dyn Module> = vec![&creature, &brain];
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
    for page in [wibble::module::Page::Language, wibble::module::Page::Mind] {
        window
            .settings()
            .select(wibble::ui::settings_page::EntryId::page(page));
        write(dir, &format!("settings-voice-{}-{look}", page.id()), window);
    }
    // Down to Character and Long answers.
    window.settings().scroll_pane_to(520.0);
    write(dir, &format!("settings-voice-mind-lower-{look}"), window);
}
