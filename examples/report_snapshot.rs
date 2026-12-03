//! Draws "Report a problem", offscreen and from made-up facts (nothing of
//! this Mac is read, no log is opened, nothing is copied): the report's
//! sheet with a short report in English on a light jelly and in French on
//! a dark one, with the report of a run that crashed (long: it scrolls)
//! on a tiggy's habitat, and Settings › General › About with the row that
//! opens it, as it comes and after a crash. The reports themselves are
//! printed too.
//! `cargo run --example report_snapshot` writes them in sRGB to
//! target/report-snapshots/ (or the folder given).

use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::app::report::words;
use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::log::{Mac, Who};
use wibble::module::{Module, Page};
use wibble::modules::report::Report;
use wibble::modules::testing::TestHost;
use wibble::modules::{self};
use wibble::report::{Facts, compose};
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::Mode;
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail::flow::Place;
use wibble::ui::detail::{self, DetailHandlers, DetailWindow};
use wibble::ui::report_sheet::ReportSheet;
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

/// A made-up Mac's facts; after a crash when `crashed`.
fn facts(crashed: bool) -> Facts {
    let mut log = vec![
        "== 2026-11-12 08:02:11Z Wibble 0.1.0, macOS 15.1 (24B83), Mac14,2, aarch64 ==".to_string(),
        "2026-11-12 08:02:12Z warn   updates: Sparkle 2.6.4 started".to_string(),
        "2026-11-12 18:40:03Z note   quit".to_string(),
        "== 2026-11-13 08:05:40Z Wibble 0.1.0, macOS 15.1 (24B83), Mac14,2, aarch64 ==".to_string(),
        "2026-11-13 08:05:41Z warn   updates: Sparkle 2.6.4 started".to_string(),
        "2026-11-13 09:12:30Z warn   the timer settings were not saved: could not write \
         /Users/ada/Library/Application Support/Wibble/settings.json (os error 28)"
            .to_string(),
        "2026-11-13 09:12:31Z warn   (said 3 more times)".to_string(),
    ];
    let crash = crashed.then(|| {
        let mut text = String::from(
            "2026-11-13 11:47:02Z crash  Wibble 0.1.0, macOS 15.1 (24B83), Mac14,2, aarch64\n  \
             thread: main\n  at: src/ui/pocket/layout.rs:412\n  \
             message: index out of bounds: the len is 4 but the index is 4\n",
        );
        for (n, frame) in [
            "std::backtrace::Backtrace::force_capture",
            "wibble::log::hook::{{closure}}",
            "std::panicking::rust_panic_with_hook",
            "core::panicking::panic_bounds_check",
            "wibble::ui::pocket::layout::arrange_grid",
            "wibble::ui::pocket::PocketWindow::render_in",
            "wibble::app::pocket::draw",
            "wibble::app::core::Core::render_pocket",
            "wibble::app::tick::<impl wibble::app::core::Core>::tick",
            "wibble::app::core::fire",
            "__CFRUNLOOP_IS_CALLING_OUT_TO_A_TIMER_CALLBACK_FUNCTION__",
            "-[NSApplication run]",
            "wibble::app::run",
            "wibble::main",
        ]
        .iter()
        .enumerate()
        {
            text.push_str(&format!("  {n:>2}: {frame}\n"));
        }
        text.push_str("-- stopped on signal 6");
        text
    });
    if let Some(crash) = &crash {
        log.extend(crash.lines().map(str::to_string));
        log.push(
            "== 2026-11-14 08:01:15Z Wibble 0.1.0, macOS 15.1 (24B83), Mac14,2, aarch64 =="
                .to_string(),
        );
    }
    Facts {
        version: "0.1.0".to_string(),
        mac: Mac {
            os: "15.1".to_string(),
            build: "24B83".to_string(),
            model: "Mac14,2".to_string(),
            arch: "aarch64".to_string(),
        },
        seat: "Applications".to_string(),
        safe_boot: false,
        choices: vec![
            ("Kind".to_string(), "jelly".to_string()),
            ("Language".to_string(), "fr".to_string()),
            ("Quality".to_string(), "balanced".to_string()),
            ("Size".to_string(), "1.00".to_string()),
            ("Hidden from captures".to_string(), "no".to_string()),
            ("Menu bar icon".to_string(), "yes".to_string()),
        ],
        on: ["agenda", "battery", "note", "timer"]
            .map(String::from)
            .to_vec(),
        off: [
            "agents",
            "apps",
            "brain",
            "calls",
            "clipboard",
            "disk",
            "keep_awake",
            "music",
            "network",
            "presence",
            "reminders",
            "system",
        ]
        .map(String::from)
        .to_vec(),
        crash,
        log,
    }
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

fn main() {
    // Before any module exists: no watcher, no permission prompt.
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/report-snapshots".into());
    std::fs::create_dir_all(&dir).expect("make the output folder");
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
    motion::force(Some(false));
    let english = tr(Lang::En);
    let french = tr(Lang::Fr);
    // Whose Mac the made-up log is from: its home folder must not show.
    let who = Who {
        home: "/Users/ada".to_string(),
        user: "ada".to_string(),
    };

    // The sheet.
    for (name, kind, tr, mode, crashed) in [
        ("sheet-en-light", "jelly", &english, Mode::Light, false),
        ("sheet-fr-dark", "jelly", &french, Mode::Dark, false),
        ("sheet-crash-fr-light", "tiggy", &french, Mode::Light, true),
        ("sheet-crash-en-dark", "caillou", &english, Mode::Dark, true),
    ] {
        habitat::set_current(kind);
        let text = compose(&facts(crashed), &who);
        // A made-up path: the button shows as it does in the app, never pressed.
        let log = std::path::PathBuf::from("/made/up/Logs/Wibble/wibble.log");
        let sheet = ReportSheet::new(mtm, &words(tr), &text, Some(log));
        sheet.set_appearance(mode.appearance().as_deref());
        write(&dir, name, sheet.view());
        if name == "sheet-en-light" || name == "sheet-crash-fr-light" {
            println!("---- the report ({name}) ----\n{text}----");
        }
    }
    habitat::set_current("jelly");

    // Settings › General › About, with the row that opens it.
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
        for (name, report) in [
            ("about", Report::default()),
            ("about-after-crash", Report::sample_after_crash()),
        ] {
            show(&window, tr, &[look_module.as_ref(), &report], Page::About);
            write(&dir, &format!("{name}-{look}"), window.view());
        }
    }
}
