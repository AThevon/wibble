//! Draws the choice of Claude Code's account, offscreen, from made-up
//! parts: a made-up home folder in the temporary folder with made-up
//! account folders, and a made-up Claude Code that says a plan per folder
//! name (no command is looked for or run, nothing is read from this Mac,
//! the real home folder is never listed). The brain's page of Settings
//! with the accounts being read, read, the row's sheet, another account
//! picked, "Another folder" and its field (empty, a folder elsewhere, one
//! that does not exist), and Claude Code missing; in light and dark,
//! English and French.
//! `cargo run --example account_snapshot` writes them in sRGB to
//! target/account-snapshots/ (or the folder given).

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::i18n::{self, Address, Lang, Strings, Tr};
use wibble::module::{ControlKey, Input, Module, Page, Value};
use wibble::modules::brain::{
    Brain, Canned, Engine, Found, InMemory, Isolation, Memory, Parts, Plan, Status,
};
use wibble::modules::testing::TestHost;
use wibble::modules::{self};
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{self, Mode};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail::flow::Place;
use wibble::ui::detail::{self, DetailHandlers, DetailWindow};
use wibble::ui::settings_page::{self, EntryId, Given};

const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
const CREATURE: NSPoint = NSPoint::new(330.0, 110.0);
/// How far down the brain's page the account's row is drawn.
const ACCOUNT_AT: f64 = 620.0;

/// The made-up accounts beside the default one, in the row's order.
const ACCOUNTS: [&str; 3] = [".claude-atelier", ".claude-essai", ".claude-maison"];
const MAISON: usize = 3;
/// "Another folder", after them.
const OTHER: usize = 4;
/// A made-up folder elsewhere, under the made-up home folder.
const ELSEWHERE: &str = "Travail/claude-equipe";

/// Every table in `lang`, said by the kind of the habitat drawn.
fn tr(lang: Lang, address: Address) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    let mut tr = Tr::new(lang, &tables);
    tr.set_kind(habitat::current().creature);
    tr.set_address(address);
    tr
}

fn write(dir: &str, name: &str, view: &NSView) {
    let png = detail::png(view).expect("draw the view");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write the snapshot");
    println!("{path}");
}

/// A made-up home folder of its own, with the made-up accounts.
fn made_up_home() -> PathBuf {
    let home = std::env::temp_dir().join(format!("wibble-account-shots-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    for folder in ACCOUNTS.iter().chain(&[".claude", ELSEWHERE]) {
        std::fs::create_dir_all(home.join(folder)).expect("make the made-up home folder");
    }
    home
}

/// What the made-up Claude Code says of an account, by its folder's name.
fn said_of(config: Option<&Path>) -> Option<Status> {
    let name = config.and_then(|dir| dir.file_name()?.to_str());
    let (signed_in, plan) = match name {
        None => (true, Plan::Team),
        Some(".claude-maison") => (true, Plan::Max),
        Some(".claude-atelier") => (true, Plan::Pro),
        Some("claude-equipe") => (true, Plan::Enterprise),
        _ => (false, Plan::Unknown),
    };
    Some(Status {
        signed_in: Some(signed_in),
        plan,
    })
}

/// A brain and its host in the made-up home folder; Claude Code "found"
/// (or not), answering at once or never (`reading`).
struct Made {
    brain: Brain,
    host: TestHost,
}

impl Made {
    fn new(home: &Path, found: bool, reading: bool) -> Made {
        let bin = home.join(".local/bin");
        let parts = Parts {
            secrets: Arc::new(InMemory::default()),
            memory: Memory::in_dir(None),
            dir: None,
            make: Box::new(|_| Box::new(Canned(Ok(String::new()))) as Box<dyn Engine>),
            find: Arc::new(move |tool, _| {
                found.then(|| Found {
                    path: bin.join(tool.binary()),
                    isolation: Isolation::SafeMode,
                    auth: true,
                })
            }),
            plan: Arc::new(move |_, config, _| {
                if reading {
                    std::thread::sleep(Duration::from_secs(3600));
                }
                said_of(config).map(|status| status.plan)
            }),
            home: Some(home.to_path_buf()),
            inherited: None,
            status: Arc::new(move |_, config, _, _| {
                if reading {
                    std::thread::sleep(Duration::from_secs(3600));
                }
                said_of(config)
            }),
            scout: wibble::modules::brain::Scout::bare(),
        };
        let mut brain = Brain::with(parts);
        let mut host = TestHost::new("brain");
        brain.start(&mut host);
        Made { brain, host }
    }

    fn press(&mut self, key: &'static str, value: Value) {
        self.brain.input(
            Input {
                key: ControlKey::new(key),
                value,
            },
            &mut self.host,
        );
    }

    /// The lookup, the accounts' look and the plan's read (all on
    /// threads) given the time to end.
    fn settle(&mut self) {
        for _ in 0..60 {
            self.brain.poll(&mut self.host, Instant::now());
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Turned on with its page on view.
    fn on(mut self) -> Made {
        self.host.page_shown = Some(Page::Mind);
        self.press("on", Value::Set(true));
        // Claude Code, chosen: nobody is picked as it comes.
        self.press("engine", Value::Pick(2));
        self.settle();
        self
    }

    fn pick(mut self, at: usize) -> Made {
        self.press("claude_account", Value::Pick(at));
        self.settle();
        self
    }

    fn write(mut self, folder: &str) -> Made {
        self.press("claude_config", Value::Text(folder.to_string()));
        self.settle();
        self
    }
}

/// The Settings page holding only the brain's sections.
fn settings(window: &DetailWindow, brain: &Brain, tr: &Tr) {
    let sections = brain.settings(tr);
    let given = [Given {
        module: "brain",
        problem: None,
        sections: &sections,
    }];
    let groups = settings_page::arrange(&given, tr);
    window.restring(tr);
    window.settings().restring(tr);
    window.settings().render(&groups, Rc::new(|_, _| {}));
    window.settings().select(EntryId::page(Page::Mind));
}

fn main() {
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/model-snapshots".into());
    std::fs::create_dir_all(&dir).expect("make the output folder");
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
    if let Ok(kind) = std::env::var("WIBBLE_KIND") {
        habitat::set_current(&kind);
    }
    motion::force(Some(false));
    palette::set_theme(habitat::current().themes[0].name);
    let english = tr(Lang::En, Address::Tu);
    let tu = tr(Lang::Fr, Address::Tu);
    let vous = tr(Lang::Fr, Address::Vous);

    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let window = DetailWindow::new(
        mtm,
        &english,
        DetailHandlers {
            close: nothing.clone(),
            escape: nothing.clone(),
            resigned: nothing.clone(),
            talk: wibble::ui::talk_page::TalkHandlers {
                send: Rc::new(|_| {}),
                press: Rc::new(|_| {}),
            },
        },
    );
    window.set_places(&[Place::Talk, Place::Settings], &english);
    window.present_at(CREATURE, SCREEN);
    window.pin_sky(Some(SkyPhase::Day));
    window.present_place(Place::Settings);

    let shoot = |name: &str, made: &Made, tr: &Tr, mode: Mode| {
        window.set_appearance(mode.appearance().as_deref());
        settings(&window, &made.brain, tr);
        // Past the engines, stacked on the page: down to the account.
        window.settings().scroll_pane_to(ACCOUNT_AT);
        write(&dir, &format!("{name}-{}", mode.name()), window.view());
    };
    let home = made_up_home();

    // Turned on: the accounts named, Claude Code being asked about each.
    let reading = Made::new(&home, true, true).on();
    shoot("1-reading-fr-vous", &reading, &vous, Mode::Light);
    shoot("1-reading-en", &reading, &english, Mode::Dark);

    // Each said: the default one chosen, its plan at the row's end.
    let read = Made::new(&home, true, false).on();
    for (tr, lang) in [(&english, "en"), (&tu, "fr-tu"), (&vous, "fr-vous")] {
        for mode in Mode::ALL {
            shoot(&format!("2-default-{lang}"), &read, tr, mode);
        }
    }

    // The accounts, in the row's sheet (the second choice of the page
    // that opens one, after the model: the engines are stacked on it).
    for (tr, lang) in [(&english, "en"), (&vous, "fr-vous")] {
        for mode in Mode::ALL {
            window.set_appearance(mode.appearance().as_deref());
            settings(&window, &read.brain, tr);
            window.settings().scroll_pane_to(ACCOUNT_AT);
            window.settings().open_choice(1);
            window.settings().pose_sheet(None);
            write(
                &dir,
                &format!("3-accounts-{lang}-{}", mode.name()),
                window.view(),
            );
            window.settings().escape();
        }
    }
    for mode in Mode::ALL {
        window.set_appearance(mode.appearance().as_deref());
        settings(&window, &reading.brain, &vous);
        window.settings().scroll_pane_to(ACCOUNT_AT);
        window.settings().open_choice(1);
        window.settings().pose_sheet(None);
        write(
            &dir,
            &format!("3-accounts-reading-fr-vous-{}", mode.name()),
            window.view(),
        );
        window.settings().escape();
    }

    // Another account picked: its plan, and Auto's model from it.
    let maison = read.pick(MAISON);
    shoot("4-picked-fr-vous", &maison, &vous, Mode::Light);
    shoot("4-picked-en", &maison, &english, Mode::Dark);

    // "Another folder": its field, the account unchanged until a folder
    // is written; one elsewhere, one that does not exist.
    let other = maison.pick(OTHER);
    shoot("5-other-empty-fr-vous", &other, &vous, Mode::Light);
    shoot("5-other-empty-en", &other, &english, Mode::Light);
    let elsewhere = other.write(&format!("~/{ELSEWHERE}"));
    shoot("5-other-elsewhere-fr-vous", &elsewhere, &vous, Mode::Light);
    shoot("5-other-elsewhere-en", &elsewhere, &english, Mode::Dark);
    let missing = elsewhere.write("~/Travail/nulle-part");
    shoot("5-other-missing-fr-vous", &missing, &vous, Mode::Light);

    // Claude Code not on this Mac: the accounts named, nothing asked.
    let bare = Made::new(&home, false, false).on();
    shoot("6-no-claude-fr-vous", &bare, &vous, Mode::Light);

    let _ = std::fs::remove_dir_all(&home);
}
