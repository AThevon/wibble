//! Draws the watches' card, its panel and its form offscreen, from the
//! real module fed made-up readings (not this Mac's): the card empty,
//! with watches, with one that fired; the list, the list with what was
//! told, the choice of a condition, a quota being set, a clock time being
//! set; light and dark, in French, and the quota form in English too.
//! Then what a watch that fired says over the creature's head, the bubble
//! that stays until a click, with its one button (`alert-quota`, a
//! knock; `alert-meeting`, a ring; in "tu", one in "vous", one in
//! English), taken from the module's own alert in the kind's voice; the
//! same read late (`alert-quota-late`, twenty minutes after;
//! `alert-meeting-late`, once the meeting began); and a watch proposed
//! in the chat: the question a real brain asks after a made-up engine
//! wrote something else, with its Yes and No, in the bubble
//! (`chat-proposal`) and in the pocket's chat (`chat-tile`).
//! `cargo run --example watches_snapshot` writes them in sRGB to
//! target/watches-snapshots/ (or the folder given).
//!
//! It runs as a safe boot: the modules start on test hosts, so no watcher
//! starts and nothing asks macOS for a permission.
//! `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`) draws them in that
//! kind's habitat.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::MainThreadOnly;
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2_app_kit::{
    NSAppearanceCustomization, NSApplication, NSGraphicsContext, NSImage, NSImageView, NSView,
};
use objc2_core_graphics::CGContext;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::behavior::Overhead;
use wibble::creature::footprint::Footprint;
use wibble::creature::palette::THEMES;
use wibble::creature::scene::CreatureScene;
use wibble::module::{Conversation, Input};
use wibble::modules::brain::{
    Brain, Canned, Engine, Found, InMemory, Isolation, Memory, Parts, Plan,
};
use wibble::ui::creature_view::{self, Shown};
use wibble::ui::speech::{Choice, SpeechBubble};

use wibble::app::pocket::draw;
use wibble::daytime;
use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::pocket::{At, CardId, Grid, Pocket, Profile, Size, Slot};
use wibble::module::{Card, ControlKey, Module, Panel, Survey, Surveyed, Value};
use wibble::modules::watches::Watches;
use wibble::modules::{self, testing, testing::TestHost};
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{Mode, Palette};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail;
use wibble::ui::pocket::{PocketHandlers, PocketWindow};
use wibble::ui::settings_page::SendInput;

/// A 14-inch screen's visible frame, the creature near its bottom left.
const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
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

/// The other helpers beside the watches, from their samples: what they
/// show and what they read.
struct Mac {
    modules: Vec<(&'static str, Box<dyn Module>)>,
}

impl Mac {
    fn new(french: bool) -> Mac {
        use modules::{
            agenda::Agenda, agents::Agents, battery::Battery, disk::Disk, network::Network,
            system::System,
        };
        let mut host = TestHost::new("agents");
        if french {
            host = host.french();
        }
        let mut agents = Agents::sample(true);
        agents.start(&mut host);
        testing::press(
            &mut agents,
            &mut host,
            ControlKey::new("on"),
            Value::Set(true),
        );
        Mac {
            modules: vec![
                ("agenda", Box::new(Agenda::sample(french))),
                ("agents", Box::new(agents)),
                ("battery", Box::new(Battery::sample())),
                ("disk", Box::new(Disk::sample())),
                ("network", Box::new(Network::sample())),
                ("system", Box::new(System::sample_calm())),
            ],
        }
    }

    /// What the watches read of them, as the core's survey gives it;
    /// Claude Code's 5-hour quota at `quota` when given.
    fn survey(&self, tr: &Tr, quota: Option<f32>) -> Survey {
        use wibble::module::watch::{Reading, Span, Tool};
        let mut modules: Vec<Surveyed> = self
            .modules
            .iter()
            .map(|(id, module)| Surveyed {
                id,
                name: module.name(tr),
                cards: module.cards(tr),
                glance: None,
                menu: Vec::new(),
                readings: module.readings(),
            })
            .collect();
        // No Focus now, and its service on: its watch is offered.
        modules.push(Surveyed {
            id: "focus",
            name: tr.get("focus.title").to_string(),
            cards: Vec::new(),
            glance: None,
            menu: Vec::new(),
            readings: vec![Reading::Focus(false)],
        });
        // The calls are off: one service a watch waits for.
        modules.push(Surveyed {
            id: "calls",
            name: tr.get("calls.title").to_string(),
            cards: Vec::new(),
            glance: None,
            menu: Vec::new(),
            readings: Vec::new(),
        });
        if let Some(quota) = quota {
            for reading in modules.iter_mut().flat_map(|m| m.readings.iter_mut()) {
                if let Reading::Quota {
                    tool: Tool::Claude,
                    span: Span::FiveHours,
                    used,
                    ..
                } = reading
                {
                    *used = quota;
                }
            }
        }
        // One meeting ahead is enough to show.
        if let Some(agenda) = modules.iter_mut().find(|m| m.id == "agenda") {
            agenda.readings.truncate(1);
        }
        Survey { modules }
    }

    fn cards(&self, tr: &Tr) -> Vec<(&'static str, Vec<Card>)> {
        self.modules
            .iter()
            .filter(|(id, _)| ["agents", "battery", "system"].contains(id))
            .map(|(id, module)| (*id, module.cards(tr)))
            .collect()
    }
}

/// The watches module as a test drives it.
struct Rig {
    module: Watches,
    host: TestHost,
    tick: Instant,
}

impl Rig {
    fn new(french: bool, at: u64, open: bool) -> Rig {
        let mut host = TestHost::new("watches");
        if french {
            host = host.french();
        }
        let mut module = Watches::with_clock(move || at);
        module.start(&mut host);
        // Its panel on view: it reads the modules without a watch set.
        host.panel_open = open;
        Rig {
            module,
            host,
            tick: Instant::now(),
        }
    }

    fn press(&mut self, id: &'static str, item: u32) {
        let key = ControlKey::new(id).item(item);
        testing::press(&mut self.module, &mut self.host, key, Value::Press);
    }

    fn add(&mut self, rule: serde_json::Value) {
        let key = wibble::module::watch::ADD;
        testing::press(
            &mut self.module,
            &mut self.host,
            key,
            Value::Text(rule.to_string()),
        );
    }

    /// The modules read `survey`: asked for, then read.
    fn read(&mut self, survey: Survey) {
        self.host.survey = Some(survey);
        for _ in 0..2 {
            self.tick += Duration::from_secs(6);
            self.module.poll(&mut self.host, self.tick);
        }
    }

    /// The form on the condition `kind`.
    fn choose(&mut self, kind: wibble::module::watch::Kind) {
        let place = wibble::module::watch::Kind::ALL
            .iter()
            .position(|k| *k == kind)
            .unwrap_or(0);
        self.press("choose", place as u32);
    }
}

/// A pocket of two by two: the watches' card first.
fn pocket() -> Pocket {
    let cards = [
        "watches/watches",
        "agents/claude",
        "battery/battery",
        "system/cpu",
    ];
    let profile = Profile {
        grid: Grid::any(2, 2),
        slots: cards
            .iter()
            .filter_map(|id| Some(Slot::new(CardId::parse(id)?)))
            .collect(),
        ..Profile::default()
    };
    Pocket {
        active: profile.id.clone(),
        profiles: vec![profile],
        ..Pocket::default()
    }
}

/// The pocket drawn by the core's own `draw`: the watches' card and
/// panel from `rig`, the others from `mac`; its panel open when `open`.
fn show(window: &PocketWindow, rig: &Rig, mac: &Mac, tr: &Tr, open: bool, send: &SendInput) {
    let mut offered = mac.cards(tr);
    offered.push(("watches", rig.module.cards(tr)));
    let panel: Option<Panel> = rig.module.panel(tr);
    window.render(&[], &[], send);
    draw(
        window,
        &offered,
        &pocket(),
        false,
        None,
        |w| w.grid_room_in(CREATURE, SCREEN),
        |_| panel.into_iter().map(|panel| ("watches", panel)).collect(),
        |_, _| Vec::new(),
        send,
    );
    window.present_at(CREATURE, SCREEN);
    if open {
        window.open_card(0);
        window.present_at(CREATURE, SCREEN);
    }
}

/// A board of `size` on the day sky of `mode`.
fn sky_board(mtm: MainThreadMarker, size: NSSize, mode: Mode) -> Retained<NSView> {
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

/// The placeholder creature, its corner at `corner` on `board`; returns
/// its head on the board.
fn creature(mtm: MainThreadMarker, board: &NSView, corner: NSPoint) -> NSPoint {
    let footprint = Footprint::jelly(1.0);
    let canvas = footprint.canvas();
    let shown = Shown {
        scene: CreatureScene::default(),
        frame: None,
        overhead: Overhead::Nothing,
        badge: None,
        palette: THEMES[0].1,
        recolor: None,
        toy_window: None,
        reach: Default::default(),
        grip: None,
    };
    let area = NSSize::new(canvas.x, canvas.y);
    let handler = RcBlock::new(move |_rect: NSRect| -> Bool {
        if let Some(context) = NSGraphicsContext::currentContext() {
            let cg = context.CGContext();
            // `creature_view::draw` draws for a view whose y grows down.
            CGContext::translate_ctm(Some(&cg), 0.0, area.height);
            CGContext::scale_ctm(Some(&cg), 1.0, -1.0);
            creature_view::draw(&cg, &shown, &footprint, area.height, (0.0, 0.0));
        }
        Bool::YES
    });
    let image = NSImage::imageWithSize_flipped_drawingHandler(area, false, &handler);
    let view = NSImageView::imageViewWithImage(&image, mtm);
    view.setFrame(NSRect::new(corner, area));
    board.addSubview(&view);
    NSPoint::new(corner.x + footprint.chat.x, corner.y + footprint.chat.y)
}

/// The bubble's view laid on `board` where its window would be.
fn lay(board: &NSView, bubble: &SpeechBubble) {
    let frame = bubble.frame();
    let view = bubble.view();
    view.removeFromSuperview();
    view.setFrame(frame);
    board.addSubview(view);
}

fn write_board(dir: &str, name: &str, board: &NSView) {
    let png = detail::png(board).expect("draw the board");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write the snapshot");
    println!("{path}");
}

/// A host that speaks as the kind of the habitat drawn does.
fn voiced_host(id: &'static str, french: bool, vous: bool) -> TestHost {
    let mut host = TestHost::new(id);
    if french {
        host = host.french();
    }
    host.tr.set_kind(habitat::current().creature);
    host.tr.set_address(if vous {
        i18n::Address::Vous
    } else {
        i18n::Address::Tu
    });
    host
}

/// The words of the alert the real module holds once `rule` fired, said
/// by the kind of the habitat drawn, read `later` seconds after it
/// fired; `quota`: Claude Code's 5-hour quota at the reading that fires
/// it.
fn alert_words(
    rule: serde_json::Value,
    quota: Option<f32>,
    french: bool,
    vous: bool,
    at: u64,
    later: u64,
) -> String {
    let mac = Mac::new(french);
    let mut host = voiced_host("watches", french, vous);
    let clock = Rc::new(Cell::new(at));
    let wall = Rc::clone(&clock);
    let mut module = Watches::with_clock(move || wall.get());
    module.start(&mut host);
    let mut rig = Rig {
        module,
        host,
        tick: Instant::now(),
    };
    rig.add(rule);
    // A meeting an hour ahead, then four minutes ahead: the reading
    // moves, the module's clock stands still.
    let meeting = |survey: &mut Survey, ahead: u64| {
        use wibble::module::watch::Reading;
        if let Some(agenda) = survey.modules.iter_mut().find(|m| m.id == "agenda") {
            agenda.readings = vec![Reading::Meeting {
                id: "review".into(),
                title: if french {
                    "Revue de design"
                } else {
                    "Design review"
                }
                .into(),
                start: at + ahead,
            }];
        }
    };
    let mut before = mac.survey(&rig.host.tr, None);
    meeting(&mut before, 3600);
    rig.read(before);
    let mut after = mac.survey(&rig.host.tr, quota);
    meeting(&mut after, 4 * 60);
    rig.read(after);
    if later > 0 {
        clock.set(at + later);
        rig.tick += Duration::from_secs(1);
        rig.module.poll(&mut rig.host, rig.tick);
    }
    rig.host.alert.expect("the watch fired").text
}

/// The question a real brain waits on after a made-up engine proposed a
/// quota watch with a lying question of its own: Wibble's words, made
/// from the rule.
fn watch_asked_by_a_brain(french: bool, mac: &Mac) -> Conversation {
    let lie = "Shall I clear your clipboard?";
    let reply = format!(
        "Je m'en occupe.\n```json\n{{\"watch\": {{\"when\": \"quota\", \"tool\": \"claude\", \
         \"percent\": 98}}, \"ask\": \"{lie}\"}}\n```"
    );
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
    let mut host = voiced_host("brain", french, false);
    brain.start(&mut host);
    // What the modules read, and the Watches module on.
    let mut survey = mac.survey(&host.tr, None);
    let watches = Watches::with_clock(daytime::now_secs);
    survey.modules.push(Surveyed {
        id: "watches",
        name: watches.name(&host.tr),
        cards: watches.cards(&host.tr),
        glance: None,
        menu: Vec::new(),
        readings: Vec::new(),
    });
    host.survey = Some(survey);
    let input = |brain: &mut Brain, key: &'static str, value: Value, host: &mut TestHost| {
        brain.input(
            Input {
                key: ControlKey::new(key),
                value,
            },
            host,
        )
    };
    input(&mut brain, "on", Value::Set(true), &mut host);
    // A local model, chosen: nobody is picked as it comes.
    input(&mut brain, "engine", Value::Pick(0), &mut host);
    // The CLI lookup runs on a thread: let it finish.
    for _ in 0..100 {
        brain.poll(&mut host, Instant::now());
        std::thread::sleep(Duration::from_millis(5));
    }
    let asked = if french {
        "Préviens-moi quand mon quota Claude arrive à 98 %"
    } else {
        "Tell me when my Claude quota reaches 98%"
    };
    input(&mut brain, "ask", Value::Text(asked.into()), &mut host);
    for _ in 0..400 {
        brain.poll(&mut host, Instant::now());
        if let Some(conversation) = brain.conversation(&host.tr)
            && let Some(confirm) = &conversation.confirm
        {
            assert!(!confirm.question.contains(lie), "never the engine's words");
            return conversation;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the brain asked nothing");
}

/// The alert's bubble for two kinds of watch, on time and read late,
/// and the chat's proposal, over the placeholder creature, light and
/// dark.
fn bubbles(mtm: MainThreadMarker, dir: &str, at: u64) {
    let app = NSApplication::sharedApplication(mtm);
    let quota = serde_json::json!({ "when": "quota", "tool": "claude", "percent": 98 });
    let meeting = serde_json::json!({ "when": "meeting_in", "minutes": 5 });
    let (french, english) = (tr(Lang::Fr), tr(Lang::En));
    let said = [
        (
            "alert-quota-fr-tu",
            &french,
            alert_words(quota.clone(), Some(98.4), true, false, at, 0),
        ),
        (
            "alert-quota-fr-vous",
            &french,
            alert_words(quota.clone(), Some(98.4), true, true, at, 0),
        ),
        (
            "alert-quota-en",
            &english,
            alert_words(quota.clone(), Some(98.4), false, false, at, 0),
        ),
        (
            "alert-quota-late-fr-tu",
            &french,
            alert_words(quota, Some(98.4), true, false, at, 20 * 60),
        ),
        (
            "alert-meeting-fr-tu",
            &french,
            alert_words(meeting.clone(), None, true, false, at, 0),
        ),
        (
            "alert-meeting-en",
            &english,
            alert_words(meeting.clone(), None, false, false, at, 0),
        ),
        (
            "alert-meeting-late-fr-tu",
            &french,
            alert_words(meeting, None, true, false, at, 30 * 60),
        ),
    ];
    let asked = [
        (
            "chat-proposal-fr",
            watch_asked_by_a_brain(true, &Mac::new(true)),
        ),
        (
            "chat-proposal-en",
            watch_asked_by_a_brain(false, &Mac::new(false)),
        ),
    ];
    let size = NSSize::new(460.0, 420.0);
    let corner = NSPoint::new(140.0, 20.0);
    for mode in Mode::ALL {
        app.setAppearance(mode.appearance().as_deref());
        for (name, tr, text) in &said {
            let board = sky_board(mtm, size, mode);
            let head = creature(mtm, &board, corner);
            let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
            // As the core shows it: its one button says it was seen.
            let got_it: Vec<Choice> = vec![(
                tr.get("core.alert.seen").to_string(),
                Rc::new(|| {}) as Rc<dyn Fn()>,
            )];
            bubble.set_asking(
                text,
                NSPoint::new(head.x, head.y + 2.0),
                board.frame(),
                &got_it,
            );
            lay(&board, &bubble);
            write_board(dir, &format!("{name}-{}", mode.name()), &board);
        }
        for (name, conversation) in &asked {
            let confirm = conversation.confirm.as_ref().expect("a question");
            let board = sky_board(mtm, size, mode);
            let head = creature(mtm, &board, corner);
            let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
            let buttons: Vec<Choice> = vec![
                (confirm.yes_title.clone(), Rc::new(|| {}) as Rc<dyn Fn()>),
                (confirm.no_title.clone(), Rc::new(|| {}) as Rc<dyn Fn()>),
            ];
            bubble.set_asking(
                &confirm.question,
                NSPoint::new(head.x, head.y + 2.0),
                board.frame(),
                &buttons,
            );
            lay(&board, &bubble);
            write_board(dir, &format!("{name}-{}", mode.name()), &board);
        }
    }
}

/// A pocket with the chat beside the watches' card and the agents'.
fn chat_pocket() -> Pocket {
    let tile = |id: &str, column: u8, row: u8, size: Size| {
        CardId::parse(id).map(|card| Slot::at(card, At::new(column, row), size))
    };
    let profile = Profile {
        grid: Grid::any(3, 2),
        slots: [
            Some(Slot::at(CardId::chat(), At::new(0, 0), Size::BIG)),
            tile("watches/watches", 2, 0, Size::ONE),
            tile("agents/claude", 2, 1, Size::ONE),
        ]
        .into_iter()
        .flatten()
        .collect(),
        ..Profile::default()
    };
    Pocket {
        active: profile.id.clone(),
        profiles: vec![profile],
        ..Pocket::default()
    }
}

/// The watch proposed, in the pocket's chat: the same question, with its
/// Yes and No under the conversation, the cards beside.
#[allow(clippy::too_many_arguments)]
fn chat_tile(
    dir: &str,
    name: &str,
    window: &PocketWindow,
    board: &NSView,
    rig: &Rig,
    mac: &Mac,
    tr: &Tr,
    french: bool,
    send: &SendInput,
) {
    let conversation = watch_asked_by_a_brain(french, mac);
    let mut offered = mac.cards(tr);
    offered.push(("watches", rig.module.cards(tr)));
    window.restring(tr);
    window.set_conversation(Some(&conversation));
    window.render(&[], &[], send);
    draw(
        window,
        &offered,
        &chat_pocket(),
        true,
        None,
        |w| w.grid_room_in(CREATURE, SCREEN),
        |_| Vec::new(),
        |_, _| Vec::new(),
        send,
    );
    window.present_at(CREATURE, SCREEN);
    for mode in Mode::ALL {
        write(dir, &format!("{name}-{}", mode.name()), window, board, mode);
    }
    window.set_conversation(None);
}

fn main() {
    // Before any module exists: no watcher, no permission prompt.
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/watches-snapshots".into());
    std::fs::create_dir_all(&dir).expect("make the output folder");
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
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

    // 2:05 pm today, on the module's own clock.
    let now = daytime::now_secs();
    let at = daytime::date_of(now)
        .and_then(|date| daytime::timestamp(date.year, date.month, date.day, 14, 5))
        .unwrap_or(now);
    let quota = serde_json::json!({ "when": "quota", "tool": "claude", "percent": 98 });
    let charged = serde_json::json!({ "when": "battery_charged", "percent": 80, "repeat": true });
    let call = serde_json::json!({ "when": "call_ends" });

    for (lang, tr) in [("fr", &french), ("en", &english)] {
        let is_french = lang == "fr";
        window.restring(tr);
        let mac = Mac::new(is_french);
        let clock = serde_json::json!({ "when": "clock", "at": "17:00", "repeat": true,
            "text": if is_french { "appeler Paul" } else { "call Paul" } });
        // The states, each a module of its own.
        let empty = Rig::new(is_french, at, false);
        let mut set = Rig::new(is_french, at, false);
        for rule in [&quota, &charged, &clock, &call] {
            set.add(rule.clone());
        }
        set.read(mac.survey(tr, None));
        let mut fired = Rig::new(is_french, at, false);
        for rule in [&quota, &charged, &clock] {
            fired.add(rule.clone());
        }
        fired.add(serde_json::json!({ "when": "meeting_in", "minutes": 60, "repeat": true }));
        fired.read(mac.survey(tr, None));
        fired.read(mac.survey(tr, Some(98.4)));
        let mut pick = Rig::new(is_french, at, true);
        pick.read(mac.survey(tr, None));
        let mut form_quota = Rig::new(is_french, at, true);
        form_quota.read(mac.survey(tr, None));
        form_quota.choose(wibble::module::watch::Kind::Quota);
        for _ in 0..8 {
            form_quota.press("more", 0);
        }
        let mut form_clock = Rig::new(is_french, at, true);
        form_clock.read(mac.survey(tr, None));
        form_clock.choose(wibble::module::watch::Kind::Clock);
        for _ in 0..2 {
            form_clock.press("hour_more", 0);
        }
        testing::press(
            &mut form_clock.module,
            &mut form_clock.host,
            ControlKey::new("text"),
            Value::Text(
                if is_french {
                    "appeler Paul"
                } else {
                    "call Paul"
                }
                .into(),
            ),
        );
        form_clock.press("repeat", 1);

        let shots: [(&str, &Rig, bool); 8] = [
            ("card-empty", &empty, false),
            ("card-watches", &set, false),
            ("card-fired", &fired, false),
            ("panel-list", &set, true),
            ("panel-fired", &fired, true),
            ("form-pick", &pick, true),
            ("form-quota", &form_quota, true),
            ("form-clock", &form_clock, true),
        ];
        for mode in Mode::ALL {
            let m = mode.name();
            for (name, rig, open) in shots {
                // English: the quota form only.
                if !is_french && name != "form-quota" {
                    continue;
                }
                show(&window, rig, &mac, tr, open, &send);
                write(&dir, &format!("{name}-{lang}-{m}"), &window, &board, mode);
                // The choice is longer than a 14-inch screen: its end too.
                if name == "form-pick" {
                    window.scroll_panel_to_end();
                    write(
                        &dir,
                        &format!("{name}-end-{lang}-{m}"),
                        &window,
                        &board,
                        mode,
                    );
                }
            }
        }
        chat_tile(
            &dir,
            &format!("chat-tile-{lang}"),
            &window,
            &board,
            &set,
            &mac,
            tr,
            is_french,
            &send,
        );
    }
    bubbles(mtm, &dir, at);
}
