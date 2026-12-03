//! Draws the brain's page of Settings as it is turned on for the first
//! time, offscreen, from made-up parts (this Mac is not looked at, no
//! server is asked, nothing is opened, run or downloaded): the three
//! engines with what Wibble "finds" (nothing ready, Claude Code found and
//! not picked, Ollama ready and picked, a key saved and picked, still
//! looking), then the guide to Ollama under the local model in each of
//! its states (not installed, installed and closed, opening, its command
//! alone, without the model, other models held, looked at again, the
//! model coming, its file checked, a download that broke, the disk full,
//! a model unknown, ready), in light and dark, English and French; and
//! what the wibble says in the chat when nobody is chosen or Ollama is
//! missing, closed or without its model, in English, tu and vous.
//! `cargo run --example start_snapshot` writes them in sRGB to
//! target/start-snapshots/ (or the folder given).
//! `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`) draws them in that
//! kind's habitat.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::i18n::{self, Address, Lang, Strings, Tr};
use wibble::module::{ControlKey, Conversation, Input, Long, Module, Page, Speaker, Turn, Value};
use wibble::modules::brain::{
    Brain, Canned, Engine, Findings, Found, InMemory, Isolation, Memory, OllamaState, Parts, Plan,
    Progress, Scout,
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

/// How far down the page is drawn for the guide: it sits right under the
/// engines, over the server and the model.
const GUIDE: f64 = 330.0;

/// The engines, in the page's order.
const LOCAL: usize = 0;

/// Every table in `lang`, said by the kind of the habitat drawn.
fn tr(lang: Lang) -> Tr {
    tr_as(lang, Address::Tu)
}

/// The same, said tu or vous.
fn tr_as(lang: Lang, address: Address) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    let mut tr = Tr::new(lang, &tables);
    tr.set_kind(habitat::current().creature);
    tr.set_address(address);
    tr
}

/// A question, and what the wibble says stands in the way of an answer.
fn chat(tr: &Tr, french: bool, said: String) -> Conversation {
    let asked = if french {
        "Comment va mon Mac ?"
    } else {
        "How's my Mac doing?"
    };
    Conversation {
        ask: ControlKey::new("ask"),
        hint: tr.with("brain.hint", &[]),
        turns: vec![
            Turn::new(Speaker::User, asked),
            Turn {
                trouble: true,
                ..Turn::new(Speaker::Creature, said)
            },
        ],
        thinking: false,
        streaming: false,
        activity: None,
        long: Long::Move,
        fresh: Some(ControlKey::new("fresh_talk")),
        history: None,
        confirm: None,
        voice: None,
        shortcut: true,
        shortcut_switch: None,
    }
}

fn write(dir: &str, name: &str, view: &NSView) {
    let png = detail::png(view).expect("draw the view");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write the snapshot");
    println!("{path}");
}

/// What a made-up download does once asked for.
#[derive(Clone)]
enum Coming {
    /// It stays at this point until it is stopped.
    At(Progress),
    /// It ends at once, this way.
    Ends(Result<(), String>),
}

/// A brain and its host on a made-up Mac.
struct Made {
    brain: Brain,
    host: TestHost,
}

impl Made {
    /// `look`: what a look at the Mac finds (`None`: a look that never
    /// ends).
    fn new(look: Option<Findings>, coming: Coming) -> Made {
        Made::saved(None, look, coming)
    }

    /// The same, with `saved` as the brain's settings of an earlier run.
    fn saved(saved: Option<serde_json::Value>, look: Option<Findings>, coming: Coming) -> Made {
        let scout = Scout {
            look: Arc::new(move |_| match &look {
                Some(findings) => findings.clone(),
                None => {
                    std::thread::sleep(Duration::from_secs(3600));
                    Findings {
                        ollama: OllamaState::Absent,
                        models: Vec::new(),
                        claude: false,
                    }
                }
            }),
            installed: Arc::new(|| false),
            pull: Arc::new(move |_, progress, stop| match &coming {
                Coming::At(now) => {
                    progress(*now);
                    while !stop.is_stopped() {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    Err("stopped".to_string())
                }
                Coming::Ends(end) => end.clone(),
            }),
            // Nothing is ever opened from a snapshot.
            open: Arc::new(|_| {}),
        };
        let parts = Parts {
            secrets: Arc::new(InMemory::default()),
            memory: Memory::in_dir(None),
            dir: None,
            make: Box::new(|_| Box::new(Canned(Ok(String::new()))) as Box<dyn Engine>),
            // Never asked: Claude Code is not chosen here.
            find: Arc::new(|tool, _| {
                Some(Found {
                    path: PathBuf::from(format!("/made/up/{}", tool.binary())),
                    isolation: Isolation::SafeMode,
                    auth: true,
                })
            }),
            plan: Arc::new(|_, _, _| Some(Plan::Unknown)),
            home: None,
            inherited: None,
            status: Arc::new(|_, _, _, _| None),
            scout,
        };
        let mut brain = Brain::with(parts);
        let mut host = TestHost::new("brain");
        if let Some(saved) = saved {
            host.prefs
                .write("brain", &saved)
                .expect("write the made-up settings");
        }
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
        self.settle();
    }

    /// The looks and the downloads (on threads) given the time to say
    /// what they have to.
    fn settle(&mut self) {
        for _ in 0..40 {
            self.brain.poll(&mut self.host, Instant::now());
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Turned on, its page on view.
    fn on(mut self) -> Made {
        self.press("on", Value::Set(true));
        self
    }

    /// A local model chosen: the guide shows.
    fn local(mut self) -> Made {
        self.press("engine", Value::Pick(LOCAL));
        self
    }

    /// "Download the model" pressed.
    fn pull(mut self) -> Made {
        self.press("ollama_pull", Value::Press);
        self
    }
}

fn found(ollama: OllamaState, claude: bool) -> Option<Findings> {
    Some(Findings {
        ollama,
        models: Vec::new(),
        claude,
    })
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
        .unwrap_or_else(|| "target/start-snapshots".into());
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
    let english = tr(Lang::En);
    let french = tr(Lang::Fr);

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

    // Each state in English and French, light and dark; `scroll`: how far
    // down the page is drawn.
    let shoot = |name: &str, made: &Made, scroll: f64| {
        for (tr, lang) in [(&english, "en"), (&french, "fr")] {
            for mode in Mode::ALL {
                window.set_appearance(mode.appearance().as_deref());
                settings(&window, &made.brain, tr);
                window.settings().scroll_pane_to(scroll);
                write(
                    &dir,
                    &format!("{name}-{lang}-{}", mode.name()),
                    window.view(),
                );
            }
        }
    };
    let never = Coming::Ends(Err("stopped".to_string()));

    // The step: the brain turned on for the first time.
    let looking = Made::new(None, never.clone()).on();
    shoot("1-step-looking", &looking, 0.0);
    let nothing_ready = Made::new(found(OllamaState::Absent, false), never.clone()).on();
    shoot("1-step-nothing-ready", &nothing_ready, 0.0);
    let claude_found = Made::new(found(OllamaState::Absent, true), never.clone()).on();
    shoot("1-step-claude-code-found-not-picked", &claude_found, 0.0);
    let ready = Made::new(found(OllamaState::Ready, true), never.clone()).on();
    shoot("1-step-ollama-ready-picked", &ready, 0.0);
    shoot("1-step-ollama-ready-picked-guide", &ready, GUIDE);
    // A key saved by an earlier Wibble that never had its brain on.
    let key = Made::saved(
        Some(serde_json::json!({"keys": ["anthropic"]})),
        found(OllamaState::Absent, true),
        never.clone(),
    )
    .on();
    shoot("1-step-key-saved-picked", &key, 0.0);

    // The guide to Ollama, under the local model once it is chosen.
    let states = [
        ("2-guide-not-installed", OllamaState::Absent),
        ("2-guide-closed", OllamaState::Closed { app: true }),
        ("2-guide-closed-command", OllamaState::Closed { app: false }),
        ("2-guide-no-model", OllamaState::NoModel),
        ("2-guide-ready", OllamaState::Ready),
    ];
    for (name, state) in states {
        let made = Made::new(found(state, false), never.clone()).on().local();
        shoot(name, &made, GUIDE);
    }
    shoot(
        "2-guide-not-installed-top",
        &Made::new(found(OllamaState::Absent, false), never.clone())
            .on()
            .local(),
        0.0,
    );
    // Ollama works already, with other models than the one wanted.
    let others = Findings {
        ollama: OllamaState::NoModel,
        models: vec!["qwen2.5:7b".into(), "llama3.2:1b".into()],
        claude: false,
    };
    shoot(
        "2-guide-no-model-others-held",
        &Made::new(Some(others), never.clone()).on().local(),
        GUIDE,
    );
    // "Open Ollama" pressed: it starts, looked at again by itself.
    let mut opening = Made::new(
        found(OllamaState::Closed { app: true }, false),
        never.clone(),
    )
    .on()
    .local();
    opening.press("ollama_open", Value::Press);
    shoot("2-guide-opening", &opening, GUIDE);
    // "Check again" pressed: it says it looks, for a moment at least.
    let mut again = Made::new(found(OllamaState::Absent, false), never.clone())
        .on()
        .local();
    again.press("ollama_get_check", Value::Press);
    shoot("2-guide-looking-again", &again, GUIDE);
    let coming = Coming::At(Progress {
        done: 840_000_000,
        total: 2_019_000_000,
        checking: false,
    });
    let pulling = Made::new(found(OllamaState::NoModel, false), coming)
        .on()
        .local()
        .pull();
    shoot("3-guide-downloading", &pulling, GUIDE);
    let broke = Coming::Ends(Err(
        "curl: (56) Recv failure: Connection reset by peer".to_string()
    ));
    let failed = Made::new(found(OllamaState::NoModel, false), broke)
        .on()
        .local()
        .pull();
    shoot("3-guide-download-broke", &failed, GUIDE);
    let unknown = Coming::Ends(Err("pull model manifest: file does not exist".to_string()));
    let no_such = Made::new(found(OllamaState::NoModel, false), unknown)
        .on()
        .local()
        .pull();
    shoot("3-guide-model-unknown", &no_such, GUIDE);
    let checking = Coming::At(Progress {
        done: 2_019_000_000,
        total: 2_019_000_000,
        checking: true,
    });
    let checked = Made::new(found(OllamaState::NoModel, false), checking)
        .on()
        .local()
        .pull();
    shoot("3-guide-checking-the-file", &checked, GUIDE);
    let full = Coming::Ends(Err(
        "write /Users/someone/.ollama/models/blobs/sha256-0123-partial: no space left on device"
            .to_string(),
    ));
    let no_room = Made::new(found(OllamaState::NoModel, false), full)
        .on()
        .local()
        .pull();
    shoot("3-guide-disk-full", &no_room, GUIDE);

    // What the wibble says in the chat when a question finds nobody to
    // think with, or Ollama missing, closed or without its model: in
    // English, tu and vous.
    window.present_place(Place::Talk);
    let voices = [
        ("en", tr(Lang::En), false),
        ("fr-tu", tr(Lang::Fr), true),
        ("fr-vous", tr_as(Lang::Fr, Address::Vous), true),
    ];
    let troubles: [(&str, &'static str); 4] = [
        ("4-chat-nobody-chosen", "brain.err_no_engine"),
        ("4-chat-ollama-not-found", "brain.trouble_ollama_absent"),
        ("4-chat-ollama-closed", "brain.trouble_ollama_closed"),
        ("4-chat-ollama-no-model", "brain.trouble_ollama_model"),
    ];
    for (name, key) in troubles {
        for (voice, tr, is_french) in &voices {
            // The window's own words follow the voice too.
            settings(&window, &ready.brain, tr);
            window.present_place(Place::Talk);
            let said = tr.with(key, &[("model", "llama3.2")]);
            let talk = chat(tr, *is_french, said);
            for mode in Mode::ALL {
                window.set_appearance(mode.appearance().as_deref());
                window.restring(tr);
                window.talk().render(&talk, tr);
                write(
                    &dir,
                    &format!("{name}-{voice}-{}", mode.name()),
                    window.view(),
                );
            }
        }
    }
}
