//! Draws the model Claude Code answers with, offscreen, from made-up
//! parts (no command is looked for or run, nothing is read from this
//! Mac): the brain's page of Settings before it is turned on, right after
//! (its plan being read), with Auto and each plan, the choice's sheet, a
//! model chosen, the warning the wibble says before Opus or Fable, in tu
//! and in vous, and a heavy one applied; in light and dark, English and
//! French.
//! `cargo run --example model_snapshot` writes them in sRGB to
//! target/model-snapshots/ (or the folder given).
//! `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`) draws them in that
//! kind's habitat, the warning in its words.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::i18n::{self, Address, Lang, Strings, Tr};
use wibble::module::{ControlKey, Input, Module, Page, Value};
use wibble::modules::brain::{
    Brain, Canned, Engine, Found, InMemory, Isolation, Memory, Parts, Plan,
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

/// How far down the brain's page the model's row is drawn.
const MODEL_AT: f64 = 330.0;

/// The choices of the model's row, in its order.
const HAIKU: usize = 1;
const SONNET: usize = 2;
const OPUS: usize = 3;
const FABLE: usize = 4;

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

/// A brain and its host, Claude Code "found" in a made-up folder, its
/// plan read as `plan` (`None`: a read that never ends).
struct Made {
    brain: Brain,
    host: TestHost,
}

impl Made {
    fn new(plan: Option<Plan>) -> Made {
        let parts = Parts {
            secrets: Arc::new(InMemory::default()),
            memory: Memory::in_dir(None),
            dir: None,
            make: Box::new(|_| Box::new(Canned(Ok(String::new()))) as Box<dyn Engine>),
            find: Arc::new(|tool, _| {
                Some(Found {
                    path: PathBuf::from(format!(
                        "{}/.local/bin/{}",
                        std::env::var("HOME").unwrap_or_default(),
                        tool.binary()
                    )),
                    isolation: Isolation::SafeMode,
                    auth: true,
                })
            }),
            plan: Arc::new(move |_, _, _| {
                if plan.is_none() {
                    std::thread::sleep(Duration::from_secs(3600));
                }
                plan
            }),
            // No home folder: the default account alone, nothing listed.
            home: None,
            inherited: None,
            status: Arc::new(|_, _, _, _| None),
            scout: wibble::modules::brain::Scout::bare(),
        };
        let mut brain = Brain::with(parts);
        let mut host = TestHost::new("brain");
        brain.start(&mut host);
        host.page_shown = Some(Page::Mind);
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

    /// Turned on, the lookup and the plan's read (both on threads) given
    /// the time to end.
    fn on(mut self) -> Made {
        self.press("on", Value::Set(true));
        // Claude Code, chosen: nobody is picked as it comes.
        self.press("engine", Value::Pick(2));
        for _ in 0..60 {
            self.brain.poll(&mut self.host, Instant::now());
            std::thread::sleep(Duration::from_millis(5));
        }
        self
    }

    fn pick(mut self, at: usize) -> Made {
        self.press("claude_model", Value::Pick(at));
        self
    }

    fn yes(mut self) -> Made {
        self.press("claude_model_yes", Value::Press);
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
        // Past the engines, stacked on the page: down to the model.
        window.settings().scroll_pane_to(MODEL_AT);
        write(&dir, &format!("{name}-{}", mode.name()), window.view());
    };
    let langs = [(&english, "en"), (&tu, "fr-tu"), (&vous, "fr-vous")];

    // Before it is turned on, and the moment it is: the model's row is
    // there with the engine, Auto chosen, the plan being read.
    let off = Made::new(Some(Plan::Max));
    shoot("0-off-fr-tu", &off, &tu, Mode::Light);
    let reading = Made::new(None).on();
    for (tr, lang) in [(&english, "en"), (&tu, "fr-tu")] {
        for mode in Mode::ALL {
            shoot(&format!("1-turned-on-reading-{lang}"), &reading, tr, mode);
        }
    }

    // Auto, the plan read.
    let max = Made::new(Some(Plan::Max)).on();
    for (tr, lang) in [(&english, "en"), (&tu, "fr-tu")] {
        for mode in Mode::ALL {
            shoot(&format!("2-auto-max-{lang}"), &max, tr, mode);
        }
    }
    let pro = Made::new(Some(Plan::Pro)).on();
    shoot("2-auto-pro-fr-tu", &pro, &tu, Mode::Light);
    let unknown = Made::new(Some(Plan::Unknown)).on();
    shoot("2-auto-unknown-en", &unknown, &english, Mode::Light);
    shoot("2-auto-unknown-fr-tu", &unknown, &tu, Mode::Light);

    // The choices, in the row's sheet (the first choice of the page that
    // opens one: the engines are stacked on it).
    for mode in Mode::ALL {
        window.set_appearance(mode.appearance().as_deref());
        settings(&window, &max.brain, &tu);
        window.settings().scroll_pane_to(MODEL_AT);
        window.settings().open_choice(0);
        window.settings().pose_sheet(None);
        write(
            &dir,
            &format!("3-choices-fr-tu-{}", mode.name()),
            window.view(),
        );
        window.settings().escape();
    }

    // One chosen: applied at once.
    let sonnet = Made::new(Some(Plan::Pro)).on().pick(SONNET);
    shoot("4-chosen-sonnet-fr-tu", &sonnet, &tu, Mode::Light);
    let haiku = Made::new(Some(Plan::Max)).on().pick(HAIKU);
    shoot("4-chosen-haiku-en", &haiku, &english, Mode::Light);

    // Opus or Fable: the wibble's warning first, nothing applied.
    let opus = Made::new(Some(Plan::Max)).on().pick(OPUS);
    for (tr, lang) in langs {
        for mode in Mode::ALL {
            shoot(&format!("5-warn-opus-{lang}"), &opus, tr, mode);
        }
    }
    let fable = Made::new(Some(Plan::Max)).on().pick(FABLE);
    shoot("5-warn-fable-fr-tu", &fable, &tu, Mode::Light);
    shoot("5-warn-fable-en", &fable, &english, Mode::Light);

    // Taken anyway: the page says what it costs.
    let taken = fable.yes();
    shoot("6-heavy-fable-fr-tu", &taken, &tu, Mode::Light);
    shoot("6-heavy-fable-en", &taken, &english, Mode::Dark);
}
