//! Draws where the licences are said, offscreen (nothing is opened, no
//! engine is asked): Settings › General › About with the row that leads
//! there, the Licences page it opens (what is Wibble's, the fonts, the
//! update framework and the crates by name under each licence, the button to
//! the full texts), and AI › Brain as it comes when turned on (a local
//! model first) and with Claude Code picked, where the line about
//! Anthropic is. The page's rows are printed too.
//! `cargo run --example licences_snapshot` writes them in sRGB to
//! target/licences-snapshots/ (or the folder given).

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::{ControlKey, Input, Module, Page, Value};
use wibble::modules::brain::{Brain, Canned, Engine, InMemory, Memory, Parts};
use wibble::modules::licences::Licences;
use wibble::modules::report::Report;
use wibble::modules::testing::{TestHost, outline};
use wibble::modules::{self};
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::Mode;
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail::flow::Place;
use wibble::ui::detail::{self, DetailHandlers, DetailWindow};
use wibble::ui::settings_page::{self, Given};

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

/// A brain turned on, its engine as it comes or the one at `engine`, on
/// a test host: nothing is looked for, no engine is asked.
fn brain(engine: Option<usize>, french: bool, memory_dir: &std::path::Path) -> Brain {
    let parts = Parts {
        secrets: Arc::new(InMemory::default()),
        memory: Memory::in_dir(Some(memory_dir)),
        dir: None,
        make: Box::new(|_| Box::new(Canned(Ok(String::new()))) as Box<dyn Engine>),
        find: Arc::new(|_, _| None),
        plan: Arc::new(|_, _, _| None),
        home: None,
        inherited: None,
        status: Arc::new(|_, _, _, _| None),
        scout: wibble::modules::brain::Scout::bare(),
    };
    let mut brain = Brain::with(parts);
    let mut host = TestHost::new("brain");
    // Its page on view: this (made-up) Mac is looked at.
    host.page_shown = Some(Page::Mind);
    if french {
        host = host.french();
    }
    brain.start(&mut host);
    let mut inputs = vec![("on", Value::Set(true))];
    // A local model unless another is asked for: nobody is picked as
    // it comes.
    inputs.push(("engine", Value::Pick(engine.unwrap_or(0))));
    for (key, value) in inputs {
        brain.input(
            Input {
                key: ControlKey::new(key),
                value,
            },
            &mut host,
        );
    }
    for _ in 0..20 {
        brain.poll(&mut host, Instant::now());
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    brain
}

fn main() {
    // Before any module exists: no watcher, no permission prompt.
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/licences-snapshots".into());
    std::fs::create_dir_all(&dir).expect("make the output folder");
    let memory_dir = std::env::temp_dir().join(format!("wibble-licences-{}", std::process::id()));
    std::fs::create_dir_all(&memory_dir).expect("make the memory folder");
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
    motion::force(Some(false));
    habitat::set_current("jelly");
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

    // A made-up path: the button shows as it does in the app, never pressed.
    let licences = Licences::with(
        Some(PathBuf::from("/made/up/THIRD-PARTY-NOTICES.txt")),
        Box::new(|_| {}),
    );
    println!("---- the Licences page ----");
    print!("{}", outline(&licences.settings(&english)));
    println!("----");

    for (look, tr, mode, is_french) in [
        ("en-light", &english, Mode::Light, false),
        ("fr-dark", &french, Mode::Dark, true),
    ] {
        window.set_appearance(mode.appearance().as_deref());
        let mut host = TestHost::new("creature");
        if is_french {
            host = host.french();
        }
        let mut look_module: Box<dyn Module> = Box::new(modules::creature::Look::new());
        look_module.start(&mut host);
        let report = Report::default();
        let about: [&dyn Module; 3] = [look_module.as_ref(), &licences, &report];
        show(&window, tr, &about, Page::About);
        write(&dir, &format!("about-{look}"), window.view());
        show(&window, tr, &about, Page::Licences);
        write(&dir, &format!("licences-{look}"), window.view());

        let fresh = brain(None, is_french, &memory_dir);
        show(&window, tr, &[&fresh], Page::Mind);
        write(&dir, &format!("brain-as-it-comes-{look}"), window.view());
        let claude = brain(Some(2), is_french, &memory_dir);
        show(&window, tr, &[&claude], Page::Mind);
        write(&dir, &format!("brain-claude-code-{look}"), window.view());
    }
    let _ = std::fs::remove_dir_all(&memory_dir);
}
