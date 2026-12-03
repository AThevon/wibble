//! Draws the Pocket's three pages of Settings offscreen, from the
//! modules on test hosts and made-up readings (not this Mac's): Layout
//! with the brain off and on, Pockets and one being renamed, Shortcut
//! with the brain on and off; in light and dark, in English and French,
//! and every page on a small screen. Then the pages live: options pressed
//! as VoiceOver would, each change sent to the `creature` module, and the
//! pocket drawn from the setup it gives back by the core's own
//! `app::pocket::draw` (`live-*`).
//! `cargo run --example pocket_editor_snapshot` writes them in sRGB to
//! target/pocket-editor-snapshots/ (or the folder given; `live` after it
//! for the live ones only).
//!
//! It runs as a safe boot: no watcher starts and nothing asks macOS for a
//! permission.
//! `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`) draws them in that kind's habitat.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, Message, msg_send};
use objc2_app_kit::{NSAppearanceCustomization, NSApplication, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::pocket::{
    self, CardId, Density, Grid, Lead, Pocket, PocketEdit, Position, Size, Tint,
};
use wibble::module::{Card, CorePane, Module, PocketPage, Section, Value};
use wibble::modules::{self, testing, testing::TestHost};
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{self, Mode, Palette, Token};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail::{self, DetailHandlers, DetailWindow};
use wibble::ui::pocket::{PocketHandlers, PocketWindow};
use wibble::ui::pocket_editor::{EditorData, EditorHandlers, Offer, Words};
use wibble::ui::settings_page::{self, Given, SendInput, SettingsGroup};

const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
const SMALL_SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(640.0, 500.0));
const CREATURE: NSPoint = NSPoint::new(330.0, 110.0);

/// The modules turned on, the others left off (the agenda and the note
/// off, so their cards show what an off module's card looks like).
const TURNED_ON: [&str; 6] = [
    "agents",
    "battery",
    "keep_awake",
    "reminders",
    "system",
    "timer",
];

fn tr(lang: Lang) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    Tr::new(lang, &tables)
}

struct Started {
    modules: Vec<Box<dyn Module>>,
    hosts: Vec<TestHost>,
}

impl Started {
    fn new() -> Started {
        let mut modules = modules::all();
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
        let tr = tr(Lang::En);
        for (module, host) in modules.iter_mut().zip(&mut hosts) {
            if !TURNED_ON.contains(&module.id()) {
                continue;
            }
            let main = module
                .settings(&tr)
                .iter()
                .find_map(Section::main_switch)
                .map(|(key, _)| key);
            if let Some(key) = main {
                testing::press(module.as_mut(), host, key, Value::Set(true));
            }
        }
        Started { modules, hosts }
    }

    fn sections(&self, tr: &Tr) -> Vec<Vec<Section>> {
        self.modules.iter().map(|m| m.settings(tr)).collect()
    }
}

/// The page's groups, as the app arranges them.
fn arrange<'a>(started: &Started, sections: &'a [Vec<Section>], tr: &Tr) -> Vec<SettingsGroup<'a>> {
    let given: Vec<Given<'a>> = sections
        .iter()
        .enumerate()
        .map(|(i, sections)| Given {
            module: started.modules[i].id(),
            problem: None,
            sections,
        })
        .collect();
    settings_page::arrange(&given, tr)
}

/// A made-up reading for each card, in the user's language.
fn reading(card: &str, french: bool) -> &'static str {
    match (card, french) {
        ("timer/timer", false) => "25:00",
        ("timer/timer", true) => "25:00",
        ("battery/battery", _) => "82 %",
        ("system/cpu", _) => "12 %",
        ("reminders/reminders", false) => "3 due today",
        ("reminders/reminders", true) => "3 pour aujourd’hui",
        ("keep_awake/keep_awake", false) => "Off",
        ("keep_awake/keep_awake", true) => "Éteint",
        ("agents/claude", false) => "Idle",
        ("agents/claude", true) => "Au repos",
        ("agents/codex", false) => "Done",
        ("agents/codex", true) => "Fini",
        _ => "",
    }
}

/// The modules' pocket order, as the core ranks them.
const RANK: &[&str] = &[
    "timer",
    "agenda",
    "reminders",
    "agents",
    "keep_awake",
    "battery",
    "system",
    "note",
    "network",
    "disk",
    "clipboard",
];

fn rank(module: &str) -> usize {
    RANK.iter().position(|m| *m == module).unwrap_or(RANK.len())
}

/// What the core hands the editor, from the modules and `pocket`.
fn editor_data(started: &Started, pocket: &Pocket, chat: bool, tr: &Tr) -> EditorData {
    let french = tr.lang() == Lang::Fr;
    let mut modules: Vec<(&'static str, String, Vec<pocket::CardInfo>, bool)> = started
        .modules
        .iter()
        .map(|m| {
            let on = m
                .settings(tr)
                .iter()
                .find_map(Section::main_switch)
                .is_none_or(|(_, on)| on);
            (m.id(), m.name(tr), m.catalogue(tr), on)
        })
        .filter(|(_, _, catalogue, _)| !catalogue.is_empty())
        .collect();
    modules.sort_by_key(|(id, ..)| rank(id));
    let available = pocket::available(&modules, pocket.profile(None));
    // Offered now: the cards of the modules on, with made-up readings.
    let offers = modules
        .iter()
        .filter(|(_, _, _, on)| *on)
        .flat_map(|(id, _, catalogue, _)| {
            catalogue.iter().map(move |info| {
                let card = CardId::new(id, info.key);
                Offer {
                    title: info.title.clone(),
                    reading: reading(card.as_str(), french).to_string(),
                    urgency: 0,
                    card,
                }
            })
        })
        .collect();
    EditorData {
        names: pocket.profiles.iter().map(|p| p.name(tr)).collect(),
        pocket: pocket.clone(),
        chat,
        shortcut_asks: true,
        shortcut_taken: false,
        offers,
        available,
        words: Rc::new(Words::new(tr)),
    }
}

/// Draws the page in `tr`'s language on `page` of the Pocket group, the
/// editor showing `pocket`.
fn render(
    window: &DetailWindow,
    started: &Started,
    pocket: &Pocket,
    chat: bool,
    tr: &Tr,
    page: PocketPage,
) {
    render_with(window, started, pocket, chat, tr, page, Rc::new(|_| {}));
}

/// [`render`], the page's changes handed to `edit`.
fn render_with(
    window: &DetailWindow,
    started: &Started,
    pocket: &Pocket,
    chat: bool,
    tr: &Tr,
    page: PocketPage,
    edit: Rc<dyn Fn(PocketEdit)>,
) {
    let sections = started.sections(tr);
    let groups = arrange(started, &sections, tr);
    window.restring(tr);
    window.settings().restring(tr);
    window.settings().render(&groups, Rc::new(|_, _| {}));
    window.settings().select_pane(CorePane::Pocket(page));
    let data = editor_data(started, pocket, chat, tr);
    window.settings().pocket_editor().render(
        data,
        EditorHandlers {
            edit,
            begin: Rc::new(|| {}),
            ask: None,
        },
    );
    window.settings().scroll_pane_to(0.0);
}

fn write(dir: &str, name: &str, window: &DetailWindow) {
    let png = detail::png(window.view()).expect("draw the window");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write the snapshot");
    println!("{path}");
}

/// A pocket of three columns: the timer wide, Claude Code tall, the
/// reminders with words first and the theme's colour, the battery with
/// its icon; the note (off) chosen too.
fn work_pocket() -> Pocket {
    let mut pocket = Pocket::default();
    let edits = [
        PocketEdit::Activate(1),
        PocketEdit::SizeOf {
            profile: 1,
            slot: 2,
            size: Size::WIDE,
            room: Grid::MOST,
        },
        PocketEdit::SizeOf {
            profile: 1,
            slot: 3,
            size: Size::TALL,
            room: Grid::MOST,
        },
        PocketEdit::LeadOf {
            profile: 1,
            slot: 1,
            lead: Lead::Words,
        },
        PocketEdit::TintOf {
            profile: 1,
            slot: 1,
            tint: Tint::Accent,
        },
        PocketEdit::AddCard(1, CardId("battery/battery".into()), Size::ONE),
        PocketEdit::IconOf {
            profile: 1,
            slot: 4,
            icon: true,
        },
        PocketEdit::TintOf {
            profile: 1,
            slot: 4,
            tint: Tint::Moss,
        },
        PocketEdit::Grid(1, Grid::any(3, 3)),
        PocketEdit::Open(1, Some(CardId("timer/timer".into()))),
    ];
    for edit in edits {
        edit.apply(&mut pocket);
    }
    pocket
}

fn main() {
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/pocket-editor-snapshots".into());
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
    let mut started = Started::new();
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
    window.present_at(CREATURE, SCREEN);
    palette::set_theme(wibble::ui::design::habitat::current().themes[0].name);
    window.pin_sky(Some(SkyPhase::Day));
    if std::env::args().nth(2).as_deref() == Some("live") {
        live_snapshots(mtm, &dir, &window, &mut started, &english, &french);
        return;
    }
    let editor = || window.settings().pocket_editor();
    let work = work_pocket();
    let check = || {
        // The editor's page is the one shown.
        assert!(
            window
                .settings()
                .core_pane()
                .is_some_and(CorePane::is_pocket)
        );
    };

    for mode in Mode::ALL {
        window.set_appearance(mode.appearance().as_deref());
        let m = mode.name();
        for (lang, tr) in [("en", &english), ("fr", &french)] {
            let words = Words::new(tr);
            let shot = |name: &str| write(&dir, &format!("{lang}-{m}-{name}"), &window);
            // Layout: the brain off, then on, with the density's sheet.
            render(&window, &started, &work, false, tr, PocketPage::Layout);
            check();
            shot("layout");
            render(&window, &started, &work, true, tr, PocketPage::Layout);
            shot("layout-ai");
            press(&window, &words.density);
            shot("layout-sheet");
            window.settings().escape();
            // Pockets, and one renamed.
            render(&window, &started, &work, false, tr, PocketPage::Pockets);
            shot("pockets");
            editor().rename();
            shot("pockets-rename");
            // Shortcut, the brain on and off.
            render(&window, &started, &work, true, tr, PocketPage::Shortcut);
            shot("shortcut");
            render(&window, &started, &work, false, tr, PocketPage::Shortcut);
            shot("shortcut-no-ai");
        }
    }

    // A small screen: the rows at the width it leaves them, the brain on.
    window.set_appearance(Mode::Light.appearance().as_deref());
    window.present_at(NSPoint::new(320.0, 60.0), SMALL_SCREEN);
    for (lang, tr) in [("en", &english), ("fr", &french)] {
        for (page, name) in [
            (PocketPage::Layout, "layout"),
            (PocketPage::Pockets, "pockets"),
            (PocketPage::Shortcut, "shortcut"),
        ] {
            render(&window, &started, &work, true, tr, page);
            write(&dir, &format!("small-{lang}-{name}"), &window);
        }
    }

    window.present_at(CREATURE, SCREEN);
    live_snapshots(mtm, &dir, &window, &mut started, &english, &french);
}

/// Every view under `root`, shown, whose VoiceOver label is `label` (or
/// starts with it and a comma, as an option's adds its state), in order.
fn labelled(root: &NSView, label: &str, found: &mut Vec<Retained<NSView>>) {
    if root.isHiddenOrHasHiddenAncestor() {
        return;
    }
    // SAFETY: every NSView answers `accessibilityLabel` with a string or nil.
    let own: Option<Retained<NSString>> = unsafe { msg_send![root, accessibilityLabel] };
    if let Some(own) = own.map(|own| own.to_string())
        && (own == label || own.starts_with(&format!("{label}, ")))
    {
        found.push(root.retain());
    }
    for view in root.subviews().iter() {
        labelled(&view, label, found);
    }
}

/// Presses the control labelled `label` on the page, as VoiceOver does:
/// the first of the views so labelled that takes a press (a row's title
/// carries its control's words too, and takes none).
fn press(window: &DetailWindow, label: &str) {
    let mut found = Vec::new();
    labelled(window.view(), label, &mut found);
    assert!(
        !found.is_empty(),
        "no control labelled {label:?} on the pocket's page"
    );
    let pressed = found.iter().any(|view| {
        // SAFETY: every NSView answers `accessibilityPerformPress` with a BOOL.
        let taken: bool = unsafe { msg_send![&**view, accessibilityPerformPress] };
        taken
    });
    assert!(pressed, "{label:?} did not take the press");
}

/// What the page did on the pocket, as the app does it: each change it
/// sent goes to the `creature` module as its input; the pocket is the one
/// in the setup the module hands its host back.
fn deliver(started: &mut Started, sent: &RefCell<Vec<PocketEdit>>, pocket: &mut Pocket) {
    let edits: Vec<PocketEdit> = sent.borrow_mut().drain(..).collect();
    assert!(!edits.is_empty(), "the page sent no change");
    let at = started
        .modules
        .iter()
        .position(|m| m.id() == "creature")
        .expect("the creature module");
    let (module, host) = (&mut started.modules[at], &mut started.hosts[at]);
    for edit in edits {
        module.input(edit.input(), host);
    }
    let setup = host.setups.last().expect("the creature's setup");
    *pocket = setup.pocket.clone();
}

/// Every module's cards now, in registry order, as the core asks them;
/// the readings this Mac would give replaced with the page's made-up ones.
fn offered(started: &Started, tr: &Tr) -> Vec<(&'static str, Vec<Card>)> {
    let french = tr.lang() == Lang::Fr;
    started
        .modules
        .iter()
        .map(|m| {
            let cards = m
                .cards(tr)
                .into_iter()
                .map(|mut card| {
                    let made_up = reading(CardId::new(m.id(), card.key).as_str(), french);
                    if !made_up.is_empty() {
                        card.reading = made_up.to_string();
                        card.detail = None;
                    }
                    card
                })
                .collect();
            (m.id(), cards)
        })
        .collect()
}

/// The pocket's window drawn by the core's `app::pocket::draw` from
/// `pocket`, beside a moss pebble where the creature's body is, on a
/// screen of `screen`.
#[allow(clippy::too_many_arguments)]
fn write_live(
    dir: &str,
    name: &str,
    window: &PocketWindow,
    board: &NSView,
    body_view: &NSView,
    offered: &[(&'static str, Vec<Card>)],
    pocket: &Pocket,
    mode: Mode,
    screen: NSRect,
) {
    let head = NSPoint::new(screen.size.width * 0.45, 150.0);
    let body = NSRect::new(
        NSPoint::new(head.x - 55.0, head.y - 120.0),
        NSSize::new(110.0, 120.0),
    );
    window.set_body(Some(body));
    let send: SendInput = Rc::new(|_, _| {});
    let picked = wibble::app::pocket::draw(
        window,
        offered,
        pocket,
        false,
        None,
        |window| window.grid_room_in(head, screen),
        |_| Vec::new(),
        |_, _| Vec::new(),
        &send,
    );
    window.present_at(head, screen);
    if let Some(index) = picked.open {
        window.open_card(index);
    }
    let palette = Palette::new(habitat::current(), 0, mode);
    board.setAppearance(mode.appearance().as_deref());
    window.set_appearance(mode.appearance().as_deref());
    if let Some(layer) = board.layer() {
        layer.setBackgroundColor(Some(&palette.sky(SkyPhase::Day)[1].cg()));
    }
    board.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), screen.size));
    window.view().setFrameOrigin(window.panel().frame().origin);
    body_view.setFrame(body);
    if let Some(layer) = body_view.layer() {
        layer.setBackgroundColor(Some(&palette.cg(Token::Moss)));
        layer.setCornerRadius(40.0);
    }
    let png = detail::png(board).expect("draw the pocket");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write the pocket");
    println!("{path}");
}

/// The pages live: from the pocket as it comes, each step pressed on the
/// page, delivered to the `creature` module, then the page drawn again
/// from the module's pocket as the core does, and the pocket drawn from
/// it; in English and light, in French and dark, and the last step on a
/// small screen.
fn live_snapshots(
    mtm: MainThreadMarker,
    dir: &str,
    window: &DetailWindow,
    started: &mut Started,
    english: &Tr,
    french: &Tr,
) {
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let pocket_window = PocketWindow::new(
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
    let board = NSView::initWithFrame(NSView::alloc(mtm), SCREEN);
    board.setWantsLayer(true);
    board.addSubview(pocket_window.view());
    let body_view = NSView::initWithFrame(NSView::alloc(mtm), NSRect::ZERO);
    body_view.setWantsLayer(true);
    board.addSubview(&body_view);
    let sent: Rc<RefCell<Vec<PocketEdit>>> = Rc::new(RefCell::new(Vec::new()));
    let edit: Rc<dyn Fn(PocketEdit)> = {
        let sent = Rc::clone(&sent);
        Rc::new(move |edit| sent.borrow_mut().push(edit))
    };
    for (lang, tr, mode) in [("en", english, Mode::Light), ("fr", french, Mode::Dark)] {
        window.set_appearance(mode.appearance().as_deref());
        pocket_window.restring(tr);
        let m = mode.name();
        let words = Words::new(tr);
        // The module's pocket as it comes again (the last round changed it).
        let mut pocket = Pocket::default();
        sent.borrow_mut().push(PocketEdit::ResetProfile(0));
        deliver(started, &sent, &mut pocket);
        let cards = offered(started, tr);
        let mut step = 0;
        let mut shoot = |name: &str, pocket: &Pocket, started: &Started, page: PocketPage| {
            // The page drawn again from the module's pocket, as the core
            // does after each change.
            render_with(window, started, pocket, false, tr, page, Rc::clone(&edit));
            let tag = format!("live-{lang}-{m}-{step}-{name}");
            write(dir, &format!("{tag}-page"), window);
            write_live(
                dir,
                &format!("{tag}-pocket"),
                &pocket_window,
                &board,
                &body_view,
                &cards,
                pocket,
                mode,
                SCREEN,
            );
            step += 1;
        };
        shoot("start", &pocket, started, PocketPage::Layout);

        // Compact, then opened on its right side.
        press(window, &words.density);
        press(window, &Density::Compact.name(tr));
        deliver(started, &sent, &mut pocket);
        assert_eq!(pocket.profile(None).density, Density::Compact);
        shoot("compact", &pocket, started, PocketPage::Layout);
        press(window, &words.position);
        press(window, &Position::Right.name(tr));
        deliver(started, &sent, &mut pocket);
        assert_eq!(pocket.profile(None).position, Position::Right);
        shoot("right", &pocket, started, PocketPage::Layout);

        if lang == "en" {
            // The same pocket on a small screen: its grid cut to the room.
            write_live(
                dir,
                &format!("live-{lang}-{m}-small-pocket"),
                &pocket_window,
                &board,
                &body_view,
                &cards,
                &pocket,
                mode,
                SMALL_SCREEN,
            );
            // What the screen holds, counted as the core counts it, with
            // the cards' real heights: the pocket drawn fits it.
            let head = NSPoint::new(SMALL_SCREEN.size.width * 0.45, 150.0);
            let room = wibble::app::pocket::screen_room(
                &pocket_window,
                &cards,
                &pocket,
                false,
                None,
                head,
                Some(SMALL_SCREEN),
            );
            let drawn = wibble::app::pocket::pick(&cards, &pocket, false, None, room).grid;
            assert!(drawn.rows <= room.rows && drawn.columns <= room.columns);
        }
    }
    window.set_appearance(Mode::Light.appearance().as_deref());
}
