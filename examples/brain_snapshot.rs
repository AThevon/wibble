//! Draws what the brain shows, offscreen, from made-up data (no engine is
//! asked, nothing is read from this Mac): the Talk place with a
//! conversation and a question waiting, its empty state, the brain's page
//! of Settings for each engine, the memory's page, the pocket with its Ask
//! field, and the speech bubble with an answer and with a question and its
//! buttons (asked by a real brain whose engine wrote a question of its own,
//! to show that Wibble's words are the ones shown); an answer coming in
//! the bubble, a long one moving on to the big window or offered with
//! its button, a note of trouble, the past conversations, the memory and
//! the conversations' pages; an answer written as one block, parted into
//! short paragraphs in the chat and the big window; How it speaks, and an answer with a list
//! and emoji; in light and dark, English and French, and
//! on a small screen.
//! `cargo run --example brain_snapshot` writes them in sRGB to
//! target/brain-snapshots/ (or the folder given); `voice` after the
//! folder draws How it speaks and those answers alone.
//! `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`) draws them in that kind's habitat.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSAppearanceCustomization, NSApplication, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::{
    Card, CardAction, Confirm, ControlKey, Conversation, History, Input, Long, MenuItem, MenuKind,
    MenuPlace, Module, Page, Past, Speaker, Survey, Surveyed, Tone, Turn, Value,
};
use wibble::modules::brain::{
    Brain, Canned, Engine, Found, InMemory, Isolation, Memory, Parts, Plan,
};
use wibble::modules::testing::TestHost;
use wibble::modules::{self};
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{self, Mode, Palette};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail::flow::Place;
use wibble::ui::detail::{self, DetailHandlers, DetailWindow};
use wibble::ui::pocket::{PocketHandlers, PocketLook, PocketWindow};
use wibble::ui::settings_page::{self, EntryId, Given, SendInput};
use wibble::ui::speech::{Choice, SpeechBubble};

const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
const CREATURE: NSPoint = NSPoint::new(330.0, 110.0);

/// Every table in `lang`, said by the kind of the habitat drawn.
fn tr(lang: Lang) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    let mut tr = Tr::new(lang, &tables);
    tr.set_kind(habitat::current().creature);
    tr
}

fn write(dir: &str, name: &str, view: &NSView) {
    let png = detail::png(view).expect("draw the view");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write the snapshot");
    println!("{path}");
}

/// A conversation as it may stand after a few questions.
fn conversation(french: bool, waiting: bool) -> Conversation {
    let t = |en: &str, fr: &str| {
        if french {
            fr.to_string()
        } else {
            en.to_string()
        }
    };
    let turn = |who, text: String| Turn::new(who, text);
    Conversation {
        ask: ControlKey::new("ask"),
        hint: t("Ask Wibble something", "Demande quelque chose à Wibble"),
        turns: vec![
            turn(
                Speaker::User,
                t("How's my Mac doing?", "Comment va mon Mac ?"),
            ),
            turn(
                Speaker::Creature,
                t(
                    "All good! The battery is at 82% and charging, and the processor is taking it easy.",
                    "Tout va bien ! La batterie est à 82 % et charge, et le processeur se repose.",
                ),
            ),
            turn(
                Speaker::User,
                t(
                    "I need to focus on this report for a bit.",
                    "Je dois me concentrer sur ce rapport un moment.",
                ),
            ),
            turn(
                Speaker::Creature,
                t(
                    "Let's do it! A 25 minute focus is a nice start, and I'll keep quiet meanwhile.",
                    "Allons-y ! 25 minutes de concentration pour commencer, et je me fais discret.",
                ),
            ),
        ],
        thinking: false,
        streaming: false,
        activity: None,
        long: Long::Move,
        // As the brain gives it with the conversations not kept: a new
        // one, no past ones.
        fresh: Some(ControlKey::new("fresh_talk")),
        history: None,
        confirm: waiting.then(|| asked_by_a_brain(french)),
        voice: None,
        shortcut: true,
        shortcut_switch: None,
    }
}

/// The question a real brain waits on after an engine proposed starting
/// the focus timer with a lying question of its own ("Shall I clear your
/// clipboard?"): the bubble shows Wibble's words, made from the offer.
fn asked_by_a_brain(french: bool) -> Confirm {
    let (lie, start, name) = if french {
        (
            "Je vide ton presse-papiers ?",
            "Lancer 25 min de concentration",
            "Minuteur",
        )
    } else {
        (
            "Shall I clear your clipboard?",
            "Start a 25 min focus",
            "Focus timer",
        )
    };
    let reply =
        format!("Let's do it!\n```json\n{{\"action\": \"timer.start\", \"ask\": \"{lie}\"}}\n```");
    let parts = Parts {
        secrets: Arc::new(InMemory::default()),
        memory: Memory::in_dir(None),
        dir: None,
        make: Box::new(move |_| Box::new(Canned(Ok(reply.clone()))) as Box<dyn Engine>),
        find: Arc::new(|tool, _| {
            Some(Found {
                path: PathBuf::from(format!("/made/up/{}", tool.binary())),
                isolation: Isolation::SafeMode,
                auth: true,
            })
        }),
        plan: Arc::new(|_, _, _| Some(Plan::Max)),
        home: None,
        inherited: None,
        status: Arc::new(|_, _, _, _| None),
        scout: wibble::modules::brain::Scout::bare(),
    };
    let mut brain = Brain::with(parts);
    let mut host = TestHost::new("brain");
    // Its page on view: this (made-up) Mac is looked at.
    host.page_shown = Some(wibble::module::Page::Mind);
    host.tr.set_kind(habitat::current().creature);
    if french {
        host = host.french();
    }
    brain.start(&mut host);
    host.survey = Some(Survey {
        modules: vec![Surveyed {
            id: "timer",
            name: name.into(),
            cards: Vec::new(),
            glance: None,
            menu: vec![MenuItem {
                key: ControlKey::new("start"),
                title: start.into(),
                glyph: None,
                kind: MenuKind::Do,
                place: MenuPlace::Tools,
            }],
            readings: Vec::new(),
        }],
    });
    fn input(brain: &mut Brain, key: &'static str, value: Value, host: &mut TestHost) {
        brain.input(
            Input {
                key: ControlKey::new(key),
                value,
            },
            host,
        )
    }
    input(&mut brain, "on", Value::Set(true), &mut host);
    // A local model, chosen: nobody is picked as it comes.
    input(&mut brain, "engine", Value::Pick(0), &mut host);
    // The CLI lookup runs on a thread: let it finish.
    for _ in 0..100 {
        brain.poll(&mut host, std::time::Instant::now());
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    input(
        &mut brain,
        "ask",
        Value::Text("Help me focus".into()),
        &mut host,
    );
    for _ in 0..400 {
        brain.poll(&mut host, std::time::Instant::now());
        if let Some(confirm) = brain.conversation(&host.tr).and_then(|c| c.confirm) {
            assert!(!confirm.question.contains(lie), "never the engine's words");
            return confirm;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("the brain asked nothing");
}

fn empty(french: bool) -> Conversation {
    Conversation {
        turns: Vec::new(),
        confirm: None,
        history: Some(history(french)),
        ..conversation(french, false)
    }
}

/// A brain turned on with `engine` picked (its CLI "found" in a made-up
/// folder), a key saved and a memory, on a test host.
fn brain(engine: usize, memory_dir: &std::path::Path) -> Brain {
    let _ = std::fs::write(memory_dir.join("memory.json"), memory_json());
    let parts = Parts {
        secrets: Arc::new(InMemory::default()),
        memory: Memory::in_dir(Some(memory_dir)),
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
        plan: Arc::new(|_, _, _| Some(Plan::Max)),
        home: None,
        inherited: None,
        status: Arc::new(|_, _, _, _| None),
        scout: wibble::modules::brain::Scout::bare(),
    };
    let mut brain = Brain::with(parts);
    let mut host = TestHost::new("brain");
    // Its page on view: this (made-up) Mac is looked at.
    host.page_shown = Some(wibble::module::Page::Mind);
    brain.start(&mut host);
    let mut press = |key: &'static str, value: Value| {
        brain.input(
            Input {
                key: ControlKey::new(key),
                value,
            },
            &mut host,
        )
    };
    press("on", Value::Set(true));
    press("engine", Value::Pick(engine));
    if engine == 1 {
        press("key", Value::Text("sk-made-up".into()));
    }
    // The CLI lookup runs on a thread: let it finish.
    for _ in 0..100 {
        brain.poll(&mut host, std::time::Instant::now());
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    brain
}

/// A memory as it may stand after a few weeks: things of each kind and
/// source, and one found in a conversation waiting for a yes.
fn memory_json() -> String {
    let now = wibble::daytime::now_secs();
    let day = 24 * 60 * 60;
    serde_json::json!({
        "items": [
            {"id": 1, "text": "You have a cat named Miso", "kind": "about",
             "added": now - 40 * day, "source": "asked"},
            {"id": 2, "text": "You like short answers, with a little humour", "kind": "likes",
             "added": now - 12 * day, "source": "written"},
            {"id": 3, "text": "You are moving to Lyon in December", "kind": "ongoing",
             "added": now - day, "source": "talk"},
        ],
        "proposed": [
            {"text": "You run on Sunday mornings", "kind": "ongoing", "at": now - 3600},
        ],
        "checks": {"day": now / day, "count": 1},
    })
    .to_string()
}

/// The Settings page holding only the brain's sections, on `page`.
fn settings(window: &DetailWindow, brain: &Brain, tr: &Tr, page: Page) {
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
    window.settings().select(EntryId::page(page));
}

fn card(key: &'static str, title: &str, reading: &str, detail: Option<&str>) -> Card {
    Card {
        art: Default::default(),
        key: ControlKey::new(key),
        title: title.into(),
        reading: reading.into(),
        detail: detail.map(str::to_string),
        tone: Tone::Calm,
        urgency: 0,
        actions: Vec::new(),
    }
}

fn cards(french: bool) -> Vec<(&'static str, Card)> {
    let t = |en: &'static str, fr: &'static str| if french { fr } else { en };
    vec![
        (
            "sample_power",
            card(
                "charge",
                t("Battery", "Batterie"),
                "82%",
                Some(t("Charging", "En charge")),
            ),
        ),
        (
            "sample_timer",
            Card {
                actions: vec![CardAction::press(
                    ControlKey::new("start"),
                    t("Start", "Lancer").to_string(),
                )],
                ..card("timer", t("Focus", "Concentration"), "25:00", None)
            },
        ),
        (
            "sample_system",
            card(
                "cpu",
                t("Processor", "Processeur"),
                t("Calm", "Calme"),
                None,
            ),
        ),
        (
            "sample_note",
            card(
                "note",
                t("Sticky note", "Pense-bête"),
                t("Water the basil", "Arroser le basilic"),
                None,
            ),
        ),
    ]
}

/// A board of day sky `size` big in `mode`.
fn sky_board(mtm: MainThreadMarker, size: NSSize, mode: Mode) -> objc2::rc::Retained<NSView> {
    let palette = Palette::new(habitat::current(), 0, mode);
    let board = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), size),
    );
    board.setWantsLayer(true);
    board.setAppearance(mode.appearance().as_deref());
    if let Some(layer) = board.layer() {
        layer.setBackgroundColor(Some(&palette.sky(SkyPhase::Day)[1].cg()));
    }
    board
}

fn main() {
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/brain-snapshots".into());
    std::fs::create_dir_all(&dir).expect("make the output folder");
    let memory_dir = std::env::temp_dir().join(format!("wibble-brain-snap-{}", std::process::id()));
    std::fs::create_dir_all(&memory_dir).expect("make a memory folder");
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
    // `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`): drawn in that kind of wibble's habitat.
    if let Ok(kind) = std::env::var("WIBBLE_KIND") {
        wibble::ui::design::habitat::set_current(&kind);
    }
    motion::force(Some(false));
    palette::set_theme(habitat::current().themes[0].name);
    let english = tr(Lang::En);
    let french = tr(Lang::Fr);

    // The Talk place and the brain's Settings.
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
    // `voice` after the folder: "How it speaks" alone, and an answer as a
    // voice written anew may make it (a list, emoji).
    if std::env::args().nth(2).as_deref() == Some("voice") {
        voice_snapshots(&dir, mtm, &window, &english, &french, &memory_dir);
        let _ = std::fs::remove_dir_all(&memory_dir);
        return;
    }
    for (tr, lang, french) in [(&english, "en", false), (&french, "fr", true)] {
        window.restring(tr);
        window.talk().type_text("");
        for mode in Mode::ALL {
            window.set_appearance(mode.appearance().as_deref());
            window.present_place(Place::Talk);
            window.talk().render(&conversation(french, true), tr);
            write(
                &dir,
                &format!("talk-confirm-{}-{lang}", mode.name()),
                window.view(),
            );
            window.talk().render(&empty(french), tr);
            write(
                &dir,
                &format!("talk-empty-{}-{lang}", mode.name()),
                window.view(),
            );
        }
        window.set_appearance(Mode::Light.appearance().as_deref());
        window.present_place(Place::Talk);
        let mut thinking = conversation(french, false);
        thinking.thinking = true;
        window.talk().render(&thinking, tr);
        window.talk().type_text(if french {
            "Et demain ?"
        } else {
            "And tomorrow?"
        });
        write(&dir, &format!("talk-thinking-light-{lang}"), window.view());
        // The field with the keyboard: its hairline in accent, a few lines.
        for mode in Mode::ALL {
            window.set_appearance(mode.appearance().as_deref());
            window.present_place(Place::Talk);
            window.talk().render(&conversation(french, false), tr);
            window.talk().show_field_focused(Some(true));
            window.talk().type_text("");
            write(
                &dir,
                &format!("talk-field-focused-{}-{lang}", mode.name()),
                window.view(),
            );
            window.talk().type_text(if french {
                "Rappelle-moi d’appeler le plombier à 17 h, et d’arroser le basilic avant de partir ce soir. Et qu’est-ce qui reste sur ma liste ?"
            } else {
                "Remind me to call the plumber at five, and to water the basil before I leave tonight. And what is left on my list for today?"
            });
            write(
                &dir,
                &format!("talk-field-lines-{}-{lang}", mode.name()),
                window.view(),
            );
            window.talk().show_field_focused(None);
            window.talk().type_text("");
        }
    }
    window.restring(&english);
    for (engine, name) in [(0, "local"), (1, "api"), (2, "claude")] {
        let brain = brain(engine, &memory_dir);
        window.present_place(Place::Settings);
        for (tr, lang) in [(&english, "en"), (&french, "fr")] {
            for mode in Mode::ALL {
                if lang == "fr" && mode == Mode::Dark {
                    continue;
                }
                window.set_appearance(mode.appearance().as_deref());
                settings(&window, &brain, tr, Page::Mind);
                write(
                    &dir,
                    &format!("settings-brain-{name}-{}-{lang}", mode.name()),
                    window.view(),
                );
                // Further down, past the engines stacked on the page: the
                // one chosen's own settings.
                window.settings().scroll_pane_to(330.0);
                write(
                    &dir,
                    &format!("settings-brain-{name}-its-own-{}-{lang}", mode.name()),
                    window.view(),
                );
                if engine == 0 {
                    // Further down again: the rest of the page.
                    window.settings().scroll_pane_to(700.0);
                    write(
                        &dir,
                        &format!("settings-brain-lower-{}-{lang}", mode.name()),
                        window.view(),
                    );
                }
            }
        }
        if engine == 0 {
            // Every entry of the Intelligence group past the engine's.
            for (tr, lang) in [(&english, "en"), (&french, "fr")] {
                for mode in Mode::ALL {
                    window.set_appearance(mode.appearance().as_deref());
                    settings(&window, &brain, tr, Page::Character);
                    write(
                        &dir,
                        &format!("settings-character-{}-{lang}", mode.name()),
                        window.view(),
                    );
                    settings(&window, &brain, tr, Page::Memory);
                    write(
                        &dir,
                        &format!("settings-memory-{}-{lang}", mode.name()),
                        window.view(),
                    );
                    // Their own page: the things remembered, one by one.
                    settings(&window, &brain, tr, Page::Memories);
                    write(
                        &dir,
                        &format!("settings-memory-items-{}-{lang}", mode.name()),
                        window.view(),
                    );
                    settings(&window, &brain, tr, Page::Conversations);
                    write(
                        &dir,
                        &format!("settings-talks-{}-{lang}", mode.name()),
                        window.view(),
                    );
                    settings(&window, &brain, tr, Page::Outgoing);
                    write(
                        &dir,
                        &format!("settings-privacy-{}-{lang}", mode.name()),
                        window.view(),
                    );
                }
            }
            // A small screen: the window fitted to it.
            window.set_appearance(Mode::Light.appearance().as_deref());
            window.present_at(CREATURE, SMALL_SCREEN);
            settings(&window, &brain, &french, Page::Memories);
            write(&dir, "settings-memory-small-light-fr", window.view());
            window.present_at(CREATURE, SCREEN);
        }
    }
    // The brain off: its engine's switch and what is sent (nothing).
    let mut off = brain(0, &memory_dir);
    let mut host = TestHost::new("brain");
    // Its page on view: this (made-up) Mac is looked at.
    host.page_shown = Some(wibble::module::Page::Mind);
    off.input(
        Input {
            key: ControlKey::new("on"),
            value: Value::Set(false),
        },
        &mut host,
    );
    for (tr, lang) in [(&english, "en"), (&french, "fr")] {
        for mode in Mode::ALL {
            window.set_appearance(mode.appearance().as_deref());
            for (at, page) in [(Page::Mind, "engine"), (Page::Outgoing, "privacy")] {
                settings(&window, &off, tr, at);
                write(
                    &dir,
                    &format!("settings-off-{page}-{}-{lang}", mode.name()),
                    window.view(),
                );
            }
        }
    }

    // The pocket with its Ask field.
    let pocket = PocketWindow::new(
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
    board.addSubview(pocket.view());
    for (tr, lang, french) in [(&english, "en", false), (&french, "fr", true)] {
        pocket.restring(tr);
        pocket.set_look(field_look());
        pocket.set_conversation(Some(&conversation(french, false)));
        pocket.render(&cards(french), &[], &send);
        for mode in Mode::ALL {
            pocket.type_ask("");
            pocket.present_at(CREATURE, SCREEN);
            pocket_png(
                &dir,
                &format!("pocket-ask-{}-{lang}", mode.name()),
                &pocket,
                &board,
                mode,
            );
        }
        // The field over the cards, as the edit mode can set it.
        pocket.set_look(PocketLook {
            ask_at: wibble::module::pocket::AskAt::Top,
            ..field_look()
        });
        pocket.present_at(CREATURE, SCREEN);
        pocket_png(
            &dir,
            &format!("pocket-ask-top-dark-{lang}"),
            &pocket,
            &board,
            Mode::Dark,
        );
        pocket.set_look(field_look());
        pocket.type_ask(if french {
            "Qu'est-ce qui m'attend aujourd'hui ?"
        } else {
            "What's on today?"
        });
        pocket_png(
            &dir,
            &format!("pocket-ask-typed-light-{lang}"),
            &pocket,
            &board,
            Mode::Light,
        );
    }
    pocket.set_conversation(None);
    pocket.render(&cards(false)[..1], &[], &send);
    pocket.set_conversation(Some(&Conversation {
        hint: "Ask Wibble something".to_string(),
        ..conversation(false, false)
    }));
    pocket.present_at(CREATURE, SCREEN);
    pocket_png(
        &dir,
        "pocket-ask-one-card-light-en",
        &pocket,
        &board,
        Mode::Light,
    );

    chat_snapshots(&dir, &pocket, &board, &send, &english, &french);
    answer_snapshots(
        &dir, mtm, &window, &pocket, &board, &send, &english, &french,
    );
    voice_snapshots(&dir, mtm, &window, &english, &french, &memory_dir);

    // The speech bubble: an answer, and a question with its buttons.
    for (lang, french) in [("en", false), ("fr", true)] {
        for mode in Mode::ALL {
            app.setAppearance(mode.appearance().as_deref());
            let size = NSSize::new(360.0, 200.0);
            let tip = NSPoint::new(180.0, 30.0);
            let board = sky_board(mtm, size, mode);
            let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
            let answer = if french {
                "Ta prochaine réunion est à 15 h, il te reste une bonne heure !"
            } else {
                "Your next meeting is at 3 pm, you have a good hour left!"
            };
            bubble.set(answer, tip, board.frame());
            lay(&board, &bubble);
            write(
                &dir,
                &format!("bubble-answer-{}-{lang}", mode.name()),
                &board,
            );

            let board = sky_board(mtm, size, mode);
            let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
            let confirm = conversation(french, true).confirm.expect("a question");
            let buttons: Vec<Choice> = vec![
                (confirm.yes_title.clone(), Rc::new(|| {}) as Rc<dyn Fn()>),
                (confirm.no_title.clone(), Rc::new(|| {}) as Rc<dyn Fn()>),
            ];
            bubble.set_asking(&confirm.question, tip, board.frame(), &buttons);
            lay(&board, &bubble);
            write(
                &dir,
                &format!("bubble-confirm-{}-{lang}", mode.name()),
                &board,
            );
        }
    }
    let _ = std::fs::remove_dir_all(&memory_dir);
}

/// "How it speaks" on the brain's page of Settings: "Customize" off, on
/// with its kind's voice to write anew, and with a text of the user's and
/// the button back to its voice; then an answer that voice may give (a
/// list, emoji) in the bubble and in the big window; light and dark,
/// English and French.
fn voice_snapshots(
    dir: &str,
    mtm: MainThreadMarker,
    window: &DetailWindow,
    english: &Tr,
    french: &Tr,
    memory_dir: &std::path::Path,
) {
    let mut brain = brain(0, memory_dir);
    let mut host = TestHost::new("brain");
    host.page_shown = Some(Page::Mind);
    host.tr.set_kind(habitat::current().creature);
    let mut input = |brain: &mut Brain, key: &'static str, value: Value| {
        brain.input(
            Input {
                key: ControlKey::new(key),
                value,
            },
            &mut host,
        )
    };
    window.present_place(Place::Settings);
    for (tr, lang, fr) in [(english, "en", false), (french, "fr", true)] {
        let own = if fr {
            "Tu es Jelly, une petite gelée pétillante qui vit sur le bureau.\n\nTu parles \
             comme un ami du matin : des phrases courtes, un emoji de temps en temps, et une \
             liste quand il y a plusieurs choses à faire."
        } else {
            "You are Jelly, a fizzy little jelly who lives on the desktop.\n\nYou talk like a \
             morning friend: short sentences, an emoji now and then, and a list when there \
             are a few things to do."
        };
        for mode in Mode::ALL {
            window.set_appearance(mode.appearance().as_deref());
            for (state, name) in [(0, "off"), (1, "on"), (2, "own")] {
                match state {
                    1 => input(&mut brain, "voice_own", Value::Set(true)),
                    2 => input(&mut brain, "voice_text", Value::Text(own.into())),
                    _ => {}
                }
                settings(window, &brain, tr, Page::Mind);
                // Its section is the last of the page.
                window.settings().scroll_pane_to(100_000.0);
                write(
                    dir,
                    &format!("settings-voice-{name}-{}-{lang}", mode.name()),
                    window.view(),
                );
            }
            input(&mut brain, "voice_text_back", Value::Press);
            input(&mut brain, "voice_own", Value::Set(false));
        }
    }

    // What such a voice may answer: a list, emoji, a flag and a family
    // of several characters, a heading.
    let app = NSApplication::sharedApplication(mtm);
    for (tr, lang, fr) in [(english, "en", false), (french, "fr", true)] {
        let answer = if fr {
            "## Ta matinée ☀️\nTrois choses avant midi 🎉 :\n- Appeler le garage 📞\n- \
             Réunion à 10\u{a0}h avec l’équipe 👨‍👩‍👧\n- Réserver le train pour Lyon 🇫🇷"
        } else {
            "## Your morning ☀️\nThree things before noon 🎉:\n- Call the garage 📞\n- Team \
             meeting at 10 am 👨‍👩‍👧\n- Book the train to Lyon 🇫🇷"
        };
        for mode in Mode::ALL {
            app.setAppearance(mode.appearance().as_deref());
            let size = NSSize::new(420.0, 260.0);
            let tip = NSPoint::new(210.0, 30.0);
            let board = sky_board(mtm, size, mode);
            let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
            bubble.set(answer, tip, board.frame());
            lay(&board, &bubble);
            write(
                dir,
                &format!("bubble-voice-list-{}-{lang}", mode.name()),
                &board,
            );
            let board = sky_board(mtm, size, mode);
            let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
            bubble.set("🎉🎉🎉🎉🎉🎉🎉🎉🎉🎉👍🏽👍🏽👍🏽👍🏽🇫🇷🇫🇷🇫🇷🇫🇷", tip, board.frame());
            lay(&board, &bubble);
            write(
                dir,
                &format!("bubble-voice-emoji-{}-{lang}", mode.name()),
                &board,
            );
            window.restring(tr);
            window.set_appearance(mode.appearance().as_deref());
            window.present_place(Place::Talk);
            window
                .talk()
                .render(&with_answer(fr, answer, false, Long::Move), tr);
            write(
                dir,
                &format!("talk-voice-list-{}-{lang}", mode.name()),
                window.view(),
            );
            window.present_place(Place::Settings);
        }
    }
}

/// A small screen: the pocket fits in it.
const SMALL_SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(640.0, 500.0));

/// The chat in the pocket: every arrangement, comfortable and compact,
/// with a question waiting, thinking, empty, its field focused and
/// holding a few lines; light and dark, English and French, a small
/// screen.
fn chat_snapshots(
    dir: &str,
    pocket: &PocketWindow,
    board: &NSView,
    send: &SendInput,
    english: &Tr,
    french: &Tr,
) {
    use wibble::module::pocket::{Arrangement, Ask, Sides};
    let arrangements = [
        (
            "center-left",
            Arrangement::ChatCenter { cards: Sides::Left },
        ),
        (
            "center-right",
            Arrangement::ChatCenter {
                cards: Sides::Right,
            },
        ),
        (
            "center-both",
            Arrangement::ChatCenter { cards: Sides::Both },
        ),
        ("top", Arrangement::ChatTop),
        ("only", Arrangement::ChatOnly),
        ("cards-left", Arrangement::CardsLeftChatRight),
        ("chat-left", Arrangement::ChatLeftCardsRight),
    ];
    let look = |compact| PocketLook {
        compact,
        ask: Ask::Chat,
        ..PocketLook::default()
    };
    let draw = |name: &str,
                arrangement: Arrangement,
                compact: bool,
                waiting: bool,
                tr: &Tr,
                fr: bool,
                mode: Mode,
                screen: NSRect| {
        pocket.restring(tr);
        pocket.set_look(look(compact));
        pocket.set_conversation(Some(&conversation(fr, waiting)));
        let mut shown = cards(fr);
        let room = pocket.grid_room_in(CREATURE, screen);
        let (spots, tiles) = chat_tiles(arrangement, shown.len(), room);
        shown.truncate(spots.len());
        pocket.render(&[], &[], send);
        pocket.render_in(&shown, &spots, &[], &[], tiles, &[], send);
        pocket.present_at(CREATURE, screen);
        pocket_png(dir, name, pocket, board, mode);
    };
    for (name, arrangement) in arrangements {
        draw(
            &format!("pocket-chat-{name}-light-en"),
            arrangement,
            false,
            false,
            english,
            false,
            Mode::Light,
            SCREEN,
        );
    }
    for (name, arrangement) in [arrangements[2], arrangements[3], arrangements[5]] {
        draw(
            &format!("pocket-chat-{name}-dark-fr"),
            arrangement,
            false,
            false,
            french,
            true,
            Mode::Dark,
            SCREEN,
        );
        draw(
            &format!("pocket-chat-{name}-compact-light-en"),
            arrangement,
            true,
            false,
            english,
            false,
            Mode::Light,
            SCREEN,
        );
    }
    draw(
        "pocket-chat-center-both-compact-dark-fr",
        arrangements[2].1,
        true,
        false,
        french,
        true,
        Mode::Dark,
        SCREEN,
    );
    draw(
        "pocket-chat-confirm-light-en",
        arrangements[0].1,
        false,
        true,
        english,
        false,
        Mode::Light,
        SCREEN,
    );
    draw(
        "pocket-chat-confirm-dark-fr",
        arrangements[6].1,
        false,
        true,
        french,
        true,
        Mode::Dark,
        SCREEN,
    );
    draw(
        "pocket-chat-only-small-light-fr",
        arrangements[4].1,
        false,
        true,
        french,
        true,
        Mode::Light,
        SMALL_SCREEN,
    );
    draw(
        "pocket-chat-center-both-small-light-en",
        arrangements[2].1,
        false,
        false,
        english,
        false,
        Mode::Light,
        SMALL_SCREEN,
    );
    // Thinking, then empty.
    pocket.restring(english);
    pocket.set_look(look(false));
    // As the core draws it: the chat alone, no card.
    let (_, alone) = chat_tiles(Arrangement::ChatOnly, 0, (4, 3));
    pocket.render_in(&[], &[], &[], &[], alone, &[], send);
    let mut thinking = conversation(false, false);
    thinking.thinking = true;
    pocket.set_conversation(Some(&thinking));
    pocket.present_at(CREATURE, SCREEN);
    pocket_png(
        dir,
        "pocket-chat-thinking-light-en",
        pocket,
        board,
        Mode::Light,
    );
    pocket.set_conversation(Some(&empty(false)));
    pocket.present_at(CREATURE, SCREEN);
    pocket_png(
        dir,
        "pocket-chat-empty-light-en",
        pocket,
        board,
        Mode::Light,
    );
    pocket.set_conversation(Some(&empty(true)));
    pocket.restring(french);
    pocket.present_at(CREATURE, SCREEN);
    pocket_png(dir, "pocket-chat-empty-dark-fr", pocket, board, Mode::Dark);
    // Its keys: Cmd+N among them with the chat's tile.
    pocket.set_conversation(Some(&conversation(true, false)));
    pocket.present_at(CREATURE, SCREEN);
    pocket.show_help(true);
    pocket_png(dir, "pocket-chat-keys-light-fr", pocket, board, Mode::Light);
    pocket_png(dir, "pocket-chat-keys-dark-fr", pocket, board, Mode::Dark);
    pocket.show_help(false);
    // The field: focused, empty and holding a few lines.
    pocket.restring(english);
    pocket.set_look(look(false));
    pocket.set_conversation(Some(&conversation(false, false)));
    let (spots, tiles) = chat_tiles(Arrangement::ChatCenter { cards: Sides::Left }, 2, (4, 3));
    pocket.render_in(&cards(false)[..2], &spots, &[], &[], tiles, &[], send);
    for mode in Mode::ALL {
        pocket.show_ask_focused(Some(true));
        pocket.type_ask("");
        pocket.present_at(CREATURE, SCREEN);
        pocket_png(
            dir,
            &format!("pocket-chat-focused-{}-en", mode.name()),
            pocket,
            board,
            mode,
        );
        pocket.type_ask("Can you remind me to call the plumber at five, and to water the basil before I leave tonight? Also, what is left on my list for today?");
        pocket.present_at(CREATURE, SCREEN);
        pocket_png(
            dir,
            &format!("pocket-chat-lines-{}-en", mode.name()),
            pocket,
            board,
            mode,
        );
    }
    pocket.type_ask("");
    pocket.show_ask_focused(None);
    // The Ask field under the cards, focused and not: empty, in English (the
    // French typed earlier gone).
    pocket.restring(english);
    pocket.set_look(field_look());
    pocket.set_conversation(Some(&conversation(false, false)));
    pocket.render(&cards(false), &[], send);
    pocket.type_ask("");
    for mode in Mode::ALL {
        for focused in [false, true] {
            pocket.show_ask_focused(Some(focused));
            pocket.present_at(CREATURE, SCREEN);
            let state = if focused { "focused" } else { "rest" };
            pocket_png(
                dir,
                &format!("pocket-ask-{state}-{}-en", mode.name()),
                pocket,
                board,
                mode,
            );
        }
    }
    pocket.type_ask(
        "Remind me to call the plumber at five, and to water the basil before I leave tonight",
    );
    pocket.present_at(CREATURE, SCREEN);
    pocket_png(dir, "pocket-ask-lines-light-en", pocket, board, Mode::Light);
    pocket.type_ask("");
    pocket.show_ask_focused(None);
}

/// A long answer, with a list in it.
fn long_answer(french: bool) -> String {
    if french {
        "Voici un plan doux pour ton déménagement à Lyon :\n- Cette semaine : trier un placard par soir, et donner ce qui ne part pas.\n- La semaine prochaine : réserver le camion et prévenir la banque.\n- Le dernier week-end : cartons de cuisine, puis une pause bien méritée.".to_string()
    } else {
        "Here's a gentle plan for your move to Lyon:\n- This week: sort one cupboard a night, and give away what won't come.\n- Next week: book the van and tell the bank.\n- The last weekend: kitchen boxes, then a well-earned break.".to_string()
    }
}

/// An answer written as one block, as models do: the chat and the big
/// window part it into short paragraphs (`module::talk::aired`).
fn wall_answer(french: bool) -> String {
    if french {
        "Pas de concession dans GTA 6 : on ne peut pas acheter une voiture neuve en mode \
         histoire. Tu en prends une dans la rue, puis tu paies pour l'enregistrer à ton nom, \
         et elle reste à toi. Le jeu te fait découvrir ça en avançant dans l'histoire, et plus \
         tard tu peux acheter des garages pour garder plus de voitures. Je ne t'en dis pas \
         plus pour ne rien te gâcher : profite bien de ta partie."
            .to_string()
    } else {
        "There is no dealership in GTA 6: you cannot buy a new car in story mode. You take \
         one from the street, then pay to register it in your name, and it stays yours. The \
         game shows you this as the story moves on, and later you can buy garages to keep \
         more cars. I won't say more so nothing is spoiled: enjoy your game."
            .to_string()
    }
}

/// The conversation with a turn added by the creature.
fn with_answer(french: bool, text: &str, streaming: bool, long: Long) -> Conversation {
    let mut c = conversation(french, false);
    c.turns.push(Turn::new(
        Speaker::User,
        if french {
            "Tu m'aides à préparer le déménagement ?"
        } else {
            "Can you help me plan the move?"
        },
    ));
    c.turns.push(Turn::new(Speaker::Creature, text));
    c.streaming = streaming;
    c.long = long;
    c
}

/// The past conversations, as the brain lists them.
fn history(french: bool) -> History {
    let t = |en: &str, fr: &str| {
        if french {
            fr.to_string()
        } else {
            en.to_string()
        }
    };
    let past = |title: String, when: String| Past { title, when };
    History {
        past: vec![
            past(
                t("What's on today?", "Qu'est-ce qui m'attend aujourd'hui ?"),
                "09:12".into(),
            ),
            past(
                t(
                    "Remind me what we said about the van",
                    "Rappelle-moi ce qu'on a dit du camion",
                ),
                t("Yesterday, 18:40", "Hier, 18:40"),
            ),
            past(
                t("A playlist for focusing", "Une playlist pour me concentrer"),
                t("3 Nov", "3 nov."),
            ),
            past(
                t(
                    "Could you help me plan a quiet weekend in the…",
                    "Tu peux m'aider à prévoir un week-end calme…",
                ),
                t("28 Oct", "28 oct."),
            ),
        ],
        reopen: ControlKey::new("reopen"),
        forget: ControlKey::new("forget_talk"),
    }
}

/// Answers where they were asked: the bubble typing, a short answer in
/// the chat, a long one offered there with its button or moving on to
/// the big window, notes of trouble, the past conversations.
#[allow(clippy::too_many_arguments)]
fn answer_snapshots(
    dir: &str,
    mtm: MainThreadMarker,
    window: &DetailWindow,
    pocket: &PocketWindow,
    board: &NSView,
    send: &SendInput,
    english: &Tr,
    french: &Tr,
) {
    use wibble::module::pocket::{Arrangement, Ask, Sides};
    use wibble::module::talk::preview;
    use wibble::ui::pocket::layout::Spot;
    let app = NSApplication::sharedApplication(mtm);
    let look = PocketLook {
        ask: Ask::Chat,
        ..PocketLook::default()
    };
    let (_, tiles) = chat_tiles(Arrangement::ChatCenter { cards: Sides::Left }, 2, (4, 3));
    for (tr, lang, fr) in [(english, "en", false), (french, "fr", true)] {
        let trouble = if fr {
            "Je n'arrive pas à joindre api.anthropic.com : ce Mac semble hors ligne. Redemande-moi dès qu'il est de retour !"
        } else {
            "I can't reach api.anthropic.com right now: this Mac seems to be offline. Ask me again once it's back!"
        };
        let short = if fr {
            "Avec plaisir ! On commence par les cartons de la cuisine ?"
        } else {
            "Happily! Shall we start with the kitchen boxes?"
        };
        for mode in Mode::ALL {
            // The chat in the pocket: a short answer, a long one offered.
            pocket.restring(tr);
            pocket.set_look(look);
            pocket.render(&[], &[], send);
            let shown = cards(fr);
            let spots = [Spot::cell(0, 0), Spot::cell(0, 1)];
            for (name, c) in [
                (
                    "pocket-chat-short",
                    with_answer(fr, short, false, Long::Move),
                ),
                (
                    "pocket-chat-long-offer",
                    with_answer(fr, &long_answer(fr), false, Long::Offer),
                ),
                (
                    "pocket-chat-wall",
                    with_answer(fr, &wall_answer(fr), false, Long::Move),
                ),
            ] {
                pocket.set_conversation(Some(&c));
                pocket.render_in(&shown[..2], &spots, &[], &[], tiles, &[], send);
                pocket.present_at(CREATURE, SCREEN);
                pocket_png(
                    dir,
                    &format!("{name}-{}-{lang}", mode.name()),
                    pocket,
                    board,
                    mode,
                );
            }
            // A note of trouble in the chat.
            let mut c = conversation(fr, false);
            c.turns.push(Turn::new(
                Speaker::User,
                if fr { "Et demain ?" } else { "And tomorrow?" },
            ));
            c.turns.push(Turn {
                trouble: true,
                ..Turn::new(Speaker::Creature, trouble)
            });
            pocket.set_conversation(Some(&c));
            pocket.render_in(&shown[..2], &spots, &[], &[], tiles, &[], send);
            pocket.present_at(CREATURE, SCREEN);
            pocket_png(
                dir,
                &format!("pocket-chat-trouble-{}-{lang}", mode.name()),
                pocket,
                board,
                mode,
            );
            // A web search under way, then an answer with its sources.
            let (searching, searched) = with_search(fr);
            pocket.set_conversation(Some(&searching));
            pocket.render_in(&shown[..2], &spots, &[], &[], tiles, &[], send);
            pocket.present_at(CREATURE, SCREEN);
            pocket_png(
                dir,
                &format!("pocket-chat-searching-{}-{lang}", mode.name()),
                pocket,
                board,
                mode,
            );
            pocket.set_conversation(Some(&searched));
            pocket.render_in(&shown[..2], &spots, &[], &[], tiles, &[], send);
            pocket.present_at(CREATURE, SCREEN);
            pocket_png(
                dir,
                &format!("pocket-chat-sources-{}-{lang}", mode.name()),
                pocket,
                board,
                mode,
            );

            // The big window: a long answer moved on to it as it comes,
            // its start in sight; a note of trouble; the past ones.
            window.restring(tr);
            window.set_appearance(mode.appearance().as_deref());
            window.present_place(Place::Talk);
            let mut moving = with_answer(fr, &long_answer(fr), true, Long::Move);
            moving.history = Some(history(fr));
            window.talk().render(&moving, tr);
            write(
                dir,
                &format!("talk-long-moved-{}-{lang}", mode.name()),
                window.view(),
            );
            let mut wall = with_answer(fr, &wall_answer(fr), false, Long::Move);
            wall.history = Some(history(fr));
            window.talk().render(&wall, tr);
            write(
                dir,
                &format!("talk-wall-{}-{lang}", mode.name()),
                window.view(),
            );
            let mut c = conversation(fr, false);
            c.history = Some(history(fr));
            c.turns.push(Turn::new(
                Speaker::User,
                if fr { "Et demain ?" } else { "And tomorrow?" },
            ));
            c.turns.push(Turn {
                trouble: true,
                ..Turn::new(Speaker::Creature, trouble)
            });
            window.talk().render(&c, tr);
            write(
                dir,
                &format!("talk-trouble-{}-{lang}", mode.name()),
                window.view(),
            );
            let (searching, searched) = with_search(fr);
            window.talk().render(&searching, tr);
            write(
                dir,
                &format!("talk-searching-{}-{lang}", mode.name()),
                window.view(),
            );
            window.talk().render(&searched, tr);
            write(
                dir,
                &format!("talk-sources-{}-{lang}", mode.name()),
                window.view(),
            );
            window.talk().show_past(true);
            write(
                dir,
                &format!("talk-past-{}-{lang}", mode.name()),
                window.view(),
            );
            window.talk().show_past(false);

            // The bubble: an answer coming, a long one offered, trouble.
            app.setAppearance(mode.appearance().as_deref());
            let size = NSSize::new(380.0, 260.0);
            let tip = NSPoint::new(190.0, 30.0);
            let read_all: Vec<Choice> = vec![(
                tr.get("core.talk.read_all").to_string(),
                Rc::new(|| {}) as Rc<dyn Fn()>,
            )];
            let coming = if fr {
                "Avec plaisir ! On commence"
            } else {
                "Happily! Shall we start"
            };
            for (name, text, buttons) in [
                ("bubble-coming", coming.to_string(), Vec::new()),
                (
                    "bubble-long-offer",
                    preview(&long_answer(fr), 150),
                    read_all.clone(),
                ),
                ("bubble-trouble", trouble.to_string(), Vec::new()),
            ] {
                let board = sky_board(mtm, size, mode);
                let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
                if buttons.is_empty() {
                    bubble.set(&text, tip, board.frame());
                } else {
                    bubble.set_asking(&text, tip, board.frame(), &buttons);
                }
                lay(&board, &bubble);
                write(dir, &format!("{name}-{}-{lang}", mode.name()), &board);
            }
        }
    }
    // The big window on a small screen, a long answer in it.
    window.restring(french);
    window.set_appearance(Mode::Light.appearance().as_deref());
    window.present_at(CREATURE, SMALL_SCREEN);
    window.present_place(Place::Talk);
    let mut moving = with_answer(true, &long_answer(true), true, Long::Move);
    moving.history = Some(history(true));
    window.talk().render(&moving, french);
    write(dir, "talk-long-moved-small-light-fr", window.view());
    window.present_at(CREATURE, SCREEN);
}

/// A question that needed the web: while it searches, and its answer
/// with the pages it drew on.
fn with_search(fr: bool) -> (Conversation, Conversation) {
    let mut searching = conversation(fr, false);
    searching.turns.push(Turn::new(
        Speaker::User,
        if fr {
            "Marée haute à Brest aujourd’hui ?"
        } else {
            "High tide in Brest today?"
        },
    ));
    searching.thinking = true;
    searching.activity = Some(if fr {
        "Il cherche\u{a0}: marées Brest aujourd’hui".to_string()
    } else {
        "Searching: tides Brest today".to_string()
    });
    let mut searched = searching.clone();
    searched.thinking = false;
    searched.activity = None;
    searched.turns.push(Turn {
        sources: vec![
            wibble::module::Source {
                title: "Marées Brest".into(),
                url: "https://maree.info/brest".into(),
            },
            wibble::module::Source {
                title: "SHOM".into(),
                url: "https://www.shom.fr/".into(),
            },
        ],
        ..Turn::new(
            Speaker::Creature,
            if fr {
                "Pleine mer à 14 h 02, coefficient 87."
            } else {
                "High tide is at 2:02 pm, coefficient 87."
            },
        )
    });
    (searching, searched)
}

/// The pocket of every day with the brain on: the Ask field under its
/// cards.
fn field_look() -> PocketLook {
    PocketLook {
        ask: wibble::module::pocket::Ask::Field,
        ..PocketLook::default()
    }
}

/// The bubble's view laid on `board` where its window would be.
fn lay(board: &NSView, bubble: &SpeechBubble) {
    let frame = bubble.frame();
    let view = bubble.view();
    view.removeFromSuperview();
    view.setFrame(frame);
    board.addSubview(view);
}

fn pocket_png(dir: &str, name: &str, pocket: &PocketWindow, board: &NSView, mode: Mode) {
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
    write(dir, name, board);
}

/// The cards' spots and the chat's tile for one of the chat's
/// arrangements of before, now a template: a column of cards on one side
/// or both, a row of cards under it, two columns beside it, alone; the
/// cards within what the screen holds.
fn chat_tiles(
    arrangement: wibble::module::pocket::Arrangement,
    count: usize,
    room: (u8, u8),
) -> (
    Vec<wibble::ui::pocket::layout::Spot>,
    wibble::ui::pocket::Board,
) {
    use wibble::module::pocket::{Arrangement, Sides};
    use wibble::ui::pocket::layout::Spot;
    // The chat's top left cell and span, the cards' columns, the grid.
    type Cells = (usize, usize, usize, usize);
    let (chat, columns, grid): (Cells, Vec<usize>, (usize, usize)) = match arrangement {
        Arrangement::ChatCenter { cards: Sides::Left } => ((1, 0, 2, 2), vec![0], (3, 2)),
        Arrangement::ChatCenter {
            cards: Sides::Right,
        } => ((0, 0, 2, 2), vec![2], (3, 2)),
        Arrangement::ChatCenter { cards: Sides::Both } => ((1, 0, 2, 2), vec![0, 3], (4, 2)),
        Arrangement::ChatTop => ((0, 0, 4, 2), vec![0, 1, 2, 3], (4, 3)),
        Arrangement::CardsLeftChatRight => ((2, 0, 2, 2), vec![0, 1], (4, 2)),
        Arrangement::ChatLeftCardsRight => ((0, 0, 2, 2), vec![2, 3], (4, 2)),
        Arrangement::ChatOnly | Arrangement::CardsOnly => ((0, 0, 2, 2), Vec::new(), (2, 2)),
    };
    let top = arrangement == Arrangement::ChatTop;
    let rows = if top { vec![2] } else { vec![0, 1] };
    let mut cells: Vec<Spot> = Vec::new();
    for &row in &rows {
        for &column in &columns {
            if column < usize::from(room.0) {
                cells.push(Spot::cell(column, row));
            }
        }
    }
    if !top {
        cells.sort_by_key(|spot| (spot.row, spot.column));
    }
    cells.truncate(count);
    let (column, row, wide, tall) = chat;
    let board = wibble::ui::pocket::Board {
        chat: Some(Spot {
            column,
            row,
            wide,
            tall,
        }),
        columns: grid.0,
        rows: grid.1,
        keep_empty: false,
    };
    (cells, board)
}
