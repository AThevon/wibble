//! Draws what a new user meets and what shows while the screen is shared,
//! offscreen and from made-up data (nothing of this Mac is read): the
//! pocket of a first launch (four cards that need no permission, and the
//! one of a Mac without a battery), Settings › Services with its Advanced
//! heading, the Calls card of Reactions and calm with "Out of sight
//! meanwhile", Privacy › Screenshots and screen sharing, the clipboard's
//! card and panel (as they come, with the text shown on the card, during a
//! call) and its page of Settings, and an API key as it is pasted (dots);
//! in English and light, in French and dark.
//! `cargo run --example surface_snapshot` writes them in sRGB to
//! target/surface-snapshots/ (or the folder given).

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSAppearanceCustomization, NSApplication, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::pocket::{CardId, Pocket};
use wibble::module::{Card, ControlKey, Input, Module, Page, Value};
use wibble::modules::brain::{Brain, Canned, Engine, InMemory, Memory, Parts};
use wibble::modules::testing::{self, TestHost};
use wibble::modules::{self};
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{Mode, Palette, Token};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail::flow::Place;
use wibble::ui::detail::{self, DetailHandlers, DetailWindow};
use wibble::ui::pocket::{PocketHandlers, PocketWindow};
use wibble::ui::settings_page::{self, Given, SendInput};

const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
const CREATURE: NSPoint = NSPoint::new(330.0, 110.0);
/// The part of the screen a pocket is drawn on.
const DESK: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(900.0, 640.0));

fn tr(lang: Lang) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS, &i18n::welcome::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    Tr::new(lang, &tables)
}

fn host(id: &'static str, french: bool) -> TestHost {
    let host = TestHost::new(id);
    if french { host.french() } else { host }
}

fn write(dir: &str, name: &str, view: &NSView) {
    let png = detail::png(view).expect("draw the view");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write the snapshot");
    println!("{path}");
}

/// Every module as a first launch starts it: nothing saved, nothing read.
fn as_they_come(french: bool) -> Vec<Box<dyn Module>> {
    modules::all()
        .into_iter()
        .map(|mut module| {
            module.start(&mut host(module.id(), french));
            module
        })
        .collect()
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

/// The cards the helpers of a first launch offer: the battery and the Mac
/// from their samples (their readings are made up), the others as they
/// start; `clipboard` too when given.
fn offered(
    tr: &Tr,
    french: bool,
    battery: bool,
    clipboard: Option<&modules::clipboard::Clipboard>,
) -> Vec<(&'static str, Vec<Card>)> {
    let mut cards: Vec<(&'static str, Vec<Card>)> = Vec::new();
    if battery {
        cards.push(("battery", modules::battery::Battery::sample().cards(tr)));
    }
    if let Some(clipboard) = clipboard {
        cards.push(("clipboard", clipboard.cards(tr)));
    }
    for id in ["keep_awake", "note", "timer"] {
        let mut module = modules::all()
            .into_iter()
            .find(|m| m.id() == id)
            .expect("a module of the registry");
        module.start(&mut host(id, french));
        cards.push((id, module.cards(tr)));
    }
    cards.push(("system", modules::system::System::sample_calm().cards(tr)));
    cards.sort_by_key(|(id, _)| *id);
    cards
}

/// What the pocket's drawing needs.
struct Desk<'a> {
    /// The folder the drawings go to.
    dir: &'a str,
    window: &'a PocketWindow,
    board: &'a NSView,
    body: &'a NSView,
}

impl Desk<'_> {
    /// `pocket` drawn by the core's own `app::pocket::draw` from `cards`,
    /// the panel of the clipboard's card open when one is given; the
    /// cards it showed, row by row.
    fn draw(
        &self,
        name: &str,
        tr: &Tr,
        cards: &[(&'static str, Vec<Card>)],
        pocket: &Pocket,
        clipboard: Option<&modules::clipboard::Clipboard>,
        mode: Mode,
    ) -> Vec<String> {
        let head = NSPoint::new(DESK.size.width * 0.5, 150.0);
        let body = NSRect::new(
            NSPoint::new(head.x - 55.0, head.y - 120.0),
            NSSize::new(110.0, 120.0),
        );
        self.window.restring(tr);
        self.window.set_body(Some(body));
        let send: SendInput = Rc::new(|_, _| {});
        let picked = wibble::app::pocket::draw(
            self.window,
            cards,
            pocket,
            false,
            None,
            |window| window.grid_room_in(head, DESK),
            |_| {
                clipboard
                    .and_then(|clipboard| clipboard.panel(tr))
                    .map(|panel| ("clipboard", panel))
                    .into_iter()
                    .collect()
            },
            |_, _| Vec::new(),
            &send,
        );
        self.window.present_at(head, DESK);
        let open = picked
            .shown
            .iter()
            .position(|(module, _)| *module == "clipboard");
        if let (Some(index), Some(_)) = (open, clipboard) {
            self.window.open_card(index);
        }
        let palette = Palette::new(habitat::current(), 0, mode);
        self.board.setAppearance(mode.appearance().as_deref());
        self.window.set_appearance(mode.appearance().as_deref());
        if let Some(layer) = self.board.layer() {
            layer.setBackgroundColor(Some(&palette.sky(SkyPhase::Day)[1].cg()));
        }
        self.board.setFrame(DESK);
        self.window
            .view()
            .setFrameOrigin(self.window.panel().frame().origin);
        self.body.setFrame(body);
        if let Some(layer) = self.body.layer() {
            layer.setBackgroundColor(Some(&palette.cg(Token::Moss)));
            layer.setCornerRadius(40.0);
        }
        write(self.dir, name, self.board);
        picked
            .shown
            .iter()
            .map(|(module, card)| format!("{module}: {} | {}", card.title, card.reading))
            .collect()
    }
}

/// A brain turned on with an API key as its engine and no key saved yet,
/// on a test host: no engine is asked, the Keychain is not touched.
fn brain(french: bool, memory_dir: &std::path::Path) -> Brain {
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
    let mut host = host("brain", french);
    // Its page on view: this (made-up) Mac is looked at.
    host.page_shown = Some(Page::Mind);
    brain.start(&mut host);
    for (key, value) in [("on", Value::Set(true)), ("engine", Value::Pick(1))] {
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
        .unwrap_or_else(|| "target/surface-snapshots".into());
    std::fs::create_dir_all(&dir).expect("make the output folder");
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
    motion::force(Some(false));
    let english = tr(Lang::En);
    let french = tr(Lang::Fr);
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let looks = [
        ("en-light", &english, Mode::Light, false),
        ("fr-dark", &french, Mode::Dark, true),
    ];

    // The pocket: a first launch's, then the clipboard's panel.
    let pocket_window = PocketWindow::new(
        mtm,
        &english,
        PocketHandlers {
            escape: nothing.clone(),
            resigned: nothing.clone(),
            see_all: nothing.clone(),
            settings: Rc::new(|_| {}),
            ask: Rc::new(|_| {}),
            press: Rc::new(|_| {}),
            talk: Rc::new(|| {}),
        },
    );
    let board = NSView::initWithFrame(NSView::alloc(mtm), DESK);
    board.setWantsLayer(true);
    board.addSubview(pocket_window.view());
    let body = NSView::initWithFrame(NSView::alloc(mtm), NSRect::ZERO);
    body.setWantsLayer(true);
    board.addSubview(&body);
    let desk = Desk {
        dir: &dir,
        window: &pocket_window,
        board: &board,
        body: &body,
    };
    for (look, tr, mode, is_french) in looks {
        let fresh = Pocket::fresh(true, &[]);
        let cards = offered(tr, is_french, true, None);
        let shown = desk.draw(
            &format!("pocket-fresh-{look}"),
            tr,
            &cards,
            &fresh,
            None,
            mode,
        );
        println!("the first pocket ({look}):");
        for card in shown {
            println!("  {card}");
        }
        // A Mac without a battery: no battery card is offered.
        let fresh = Pocket::fresh(false, &[]);
        let cards = offered(tr, is_french, false, None);
        let shown = desk.draw(
            &format!("pocket-fresh-no-battery-{look}"),
            tr,
            &cards,
            &fresh,
            None,
            mode,
        );
        println!("the first pocket of a Mac without a battery ({look}):");
        for card in shown {
            println!("  {card}");
        }

        // The clipboard's card in the first place, its panel open.
        let mut pocket = Pocket::fresh(true, &[]);
        pocket.profiles[0].slots[0].card = CardId("clipboard/clipboard".into());
        let mut clipboard = modules::clipboard::Clipboard::sample(is_french);
        let mut clip_host = host("clipboard", is_french);
        clip_host.panel_open = true;
        // As it comes (the card as dots, the panel in clear), with "Show
        // copied text on the card", then during a call.
        let states: [(&str, Option<bool>); 3] = [
            ("as-it-comes", None),
            ("shown-on-card", Some(false)),
            ("in-call", Some(true)),
        ];
        for (state, change) in states {
            match change {
                Some(false) => testing::press(
                    &mut clipboard,
                    &mut clip_host,
                    ControlKey::new("show_card"),
                    Value::Set(true),
                ),
                // A call begins while they show.
                Some(true) => {
                    clip_host.in_call = true;
                    clipboard.poll(&mut clip_host, Instant::now());
                }
                None => {}
            }
            let cards = offered(tr, is_french, true, Some(&clipboard));
            // Its card in the pocket, then its panel open.
            desk.draw(
                &format!("clipboard-card-{state}-{look}"),
                tr,
                &cards,
                &pocket,
                None,
                mode,
            );
            desk.draw(
                &format!("clipboard-{state}-{look}"),
                tr,
                &cards,
                &pocket,
                Some(&clipboard),
                mode,
            );
            let panel = clipboard.panel(tr).expect("its panel");
            println!("the clipboard's panel, {state} ({look}):");
            print!("{}", testing::panel_outline(&panel));
        }
    }

    // Settings.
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
    let memory_dir: PathBuf = PathBuf::from(&dir).join("memory");
    let _ = std::fs::create_dir_all(&memory_dir);
    for (look, tr, mode, is_french) in looks {
        window.set_appearance(mode.appearance().as_deref());
        let all = as_they_come(is_french);
        let every: Vec<&dyn Module> = all.iter().map(|m| m.as_ref()).collect();
        // Services: the tiles under their headings, Advanced last.
        show(&window, tr, &every, Page::Services);
        write(&dir, &format!("services-{look}"), window.view());
        window.settings().scroll_pane_to(10_000.0);
        write(&dir, &format!("services-advanced-{look}"), window.view());
        // Reactions and calm: the Calls card.
        show(&window, tr, &every, Page::Reactions);
        write(&dir, &format!("reactions-calls-{look}"), window.view());
        // Privacy › Screenshots and screen sharing.
        show(&window, tr, &every, Page::Captures);
        write(&dir, &format!("privacy-captures-{look}"), window.view());
        // The clipboard's page: "Show copied text on the card", off.
        let mut clipboard = modules::clipboard::Clipboard::sample(is_french);
        clipboard.start(&mut host("clipboard", is_french));
        let mut on_host = host("clipboard", is_french);
        testing::press(
            &mut clipboard,
            &mut on_host,
            ControlKey::new("on"),
            Value::Set(true),
        );
        show(&window, tr, &[&clipboard], Page::Services);
        window.settings().select_module("clipboard");
        write(&dir, &format!("clipboard-settings-{look}"), window.view());
        // AI › Brain with an API key being pasted: dots.
        let brain = brain(is_french, &memory_dir);
        show(&window, tr, &[&brain], Page::Mind);
        // Past the engines, stacked on the page: down to the key.
        window.settings().scroll_pane_to(330.0);
        let shown = window.settings().type_secret("sk-made-up-0123456789abcdef");
        println!("the key field shows ({look}): {shown:?}");
        write(&dir, &format!("brain-key-{look}"), window.view());
    }
    let _ = std::fs::remove_dir_all(&memory_dir);
}
