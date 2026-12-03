//! Another kind of wibble chosen in Settings while the window stays open:
//! the chooser's selected line and the portrait on its stage follow at
//! once, also while the page's text box (the name) has the keyboard. That
//! box kept it once (a click on a kind's line takes the keyboard from no
//! one), the core held every render back for it, and the page went on
//! showing the kind before.
//!
//! How the box came to have it without a click in it: the window open on
//! Talk, whose field has the keyboard, then Looks clicked in the nav.
//! AppKit hands the keyboard of a view that hides to the next one that
//! takes it, during a click the name's box. A page that goes now lets the
//! keyboard go first.
//!
//! Real views, on the main thread, without the test harness: the window is
//! put on screen for that handing over only, see-through and taking no
//! key, and the whole is skipped where there is no screen. Safe boot is
//! forced first.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSEvent, NSEventMask, NSEventModifierFlags, NSEventType, NSScreen, NSWindow,
};
use objc2_foundation::{NSDefaultRunLoopMode, NSPoint, NSRect, NSSize};

use wibble::creature::kind;
use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::{Input, Module, Page, Section};
use wibble::modules::{self, testing::TestHost};
use wibble::ui::detail::flow::Place;
use wibble::ui::detail::{DetailHandlers, DetailWindow};
use wibble::ui::settings_page::{self, EntryId, Given};

const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
const CREATURE: NSPoint = NSPoint::new(330.0, 110.0);

type Sent = Rc<RefCell<Vec<(&'static str, Input)>>>;

/// The Looks page drawn again from the module, as the core's render does.
fn render(window: &DetailWindow, look: &dyn Module, tr: &Tr, sent: &Sent) {
    let sections: Vec<Section> = look
        .settings(tr)
        .into_iter()
        .filter(|s| s.page == Page::Looks)
        .collect();
    let given = [Given {
        module: "creature",
        problem: None,
        sections: &sections,
    }];
    let groups = settings_page::arrange(&given, tr);
    let sent = sent.clone();
    window.settings().render(
        &groups,
        Rc::new(move |module, input| sent.borrow_mut().push((module, input))),
    );
}

/// One tick of the core after a click: what the page sent goes to the
/// module, the texts are said again when the kind they speak as changed
/// (`app::setup::apply`), and the page is drawn again unless a text box is
/// being edited (`Core::redraw`). True when it was drawn.
fn tick(
    window: &DetailWindow,
    look: &mut dyn Module,
    host: &mut TestHost,
    tr: &mut Tr,
    sent: &Sent,
) -> bool {
    let inputs: Vec<(&'static str, Input)> = sent.borrow_mut().drain(..).collect();
    for (_, input) in inputs {
        look.input(input, host);
    }
    let wanted = host.setups.last().expect("a setup").kind;
    if tr.kind() != wanted {
        tr.set_kind(wanted);
        window.restring(tr);
        window.settings().restring(tr);
    }
    if window.settings().is_editing() {
        return false;
    }
    render(window, look, tr, sent);
    true
}

/// Whether `cargo test`'s arguments ask for this test: there is no
/// harness to read a filter, `--list` or `--ignored`.
fn asked(args: &[String]) -> bool {
    if args.iter().any(|arg| arg == "--list" || arg == "--ignored") {
        return false;
    }
    let mut filters = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if ["--skip", "--test-threads", "--format", "--color", "-Z"].contains(&arg.as_str()) {
            args.next();
        } else if !arg.starts_with('-') {
            filters.push(arg);
        }
    }
    filters.is_empty()
        || filters
            .iter()
            .any(|filter| "kind_swap".contains(filter.as_str()))
}

/// A click is under way for AppKit: a mouse down is the event being
/// handled, as while the nav's line is clicked (the controls then take no
/// keyboard, `design::views::button::clicking`).
fn click_under_way(app: &NSApplication, window: &NSWindow) {
    let down = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        NSEventType::LeftMouseDown,
        NSPoint::new(1.0, 1.0),
        NSEventModifierFlags::empty(),
        0.0,
        window.windowNumber(),
        None,
        0,
        1,
        1.0,
    )
    .expect("a mouse down");
    app.postEvent_atStart(&down, true);
    // SAFETY: a constant AppKit exports.
    let mode = unsafe { NSDefaultRunLoopMode };
    let taken = app.nextEventMatchingMask_untilDate_inMode_dequeue(
        NSEventMask::LeftMouseDown,
        None,
        mode,
        true,
    );
    assert!(taken.is_some(), "the mouse down is the event being handled");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !asked(&args) {
        return;
    }
    wibble::safe_boot::force();
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    if NSScreen::screens(mtm).is_empty() {
        println!("kind_swap: skipped, no screen");
        return;
    }
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
    let offered = kind::offered();
    assert!(offered.len() >= 3, "three kinds with their asset");

    let mut look: Box<dyn Module> = Box::new(modules::creature::Look::new());
    let mut host = TestHost::new(look.id());
    look.start(&mut host);
    look.poll(&mut host, Instant::now());
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    let mut tr = Tr::new(Lang::En, &tables);
    tr.set_kind(offered[0].id);

    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let window = DetailWindow::new(
        mtm,
        &tr,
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
    let sent: Sent = Rc::new(RefCell::new(Vec::new()));
    window.restring(&tr);
    window.settings().restring(&tr);
    render(&window, look.as_ref(), &tr, &sent);
    let page = window.settings();

    // Talk's field has the keyboard, then Looks is clicked in the nav: the
    // name's box is not handed the keyboard, and a kind chosen shows.
    let panel = window.panel();
    panel.setAlphaValue(0.0);
    panel.setIgnoresMouseEvents(true);
    window.present_place(Place::Talk);
    panel.orderFront(None);
    window.talk().focus();
    assert!(
        window.talk().is_editing(),
        "Talk's field takes the keyboard"
    );
    click_under_way(&app, panel);
    window.present_place(Place::Page(Page::Looks));
    let handed = page.is_editing();
    panel.orderOut(None);
    assert!(
        !handed,
        "the name's box is not handed the keyboard of the page that went"
    );
    assert_eq!(page.kind_shown(), Some((offered[0].id, Some(0))));
    page.pick_kind(1);
    assert!(tick(&window, look.as_mut(), &mut host, &mut tr, &sent));
    assert_eq!(page.kind_shown(), Some((offered[1].id, Some(1))));
    page.pick_kind(0);
    assert!(tick(&window, look.as_mut(), &mut host, &mut tr, &sent));

    window.settings().select(EntryId::page(Page::Looks));
    assert_eq!(page.kind_shown(), Some((offered[0].id, Some(0))));

    // The name's box has the keyboard, and keeps it through a click on a
    // kind's line: the page follows all the same.
    for at in [1, offered.len() - 1, 0] {
        page.focus_text();
        assert!(page.is_editing(), "the name's box takes the keyboard");
        page.pick_kind(at);
        assert!(
            tick(&window, look.as_mut(), &mut host, &mut tr, &sent),
            "the page is drawn again after a kind is chosen (kind {at})"
        );
        assert_eq!(
            page.kind_shown(),
            Some((offered[at].id, Some(at))),
            "the portrait and the selected line are the kind chosen"
        );
        assert_eq!(host.setups.last().map(|s| s.kind), Some(offered[at].id));
    }

    // Without the keyboard anywhere, and in the views kept (nothing said
    // again): the same.
    page.pick_kind(2);
    let inputs: Vec<(&'static str, Input)> = sent.borrow_mut().drain(..).collect();
    for (_, input) in inputs {
        look.input(input, &mut host);
    }
    render(&window, look.as_ref(), &tr, &sent);
    assert_eq!(page.kind_shown(), Some((offered[2].id, Some(2))));

    println!("kind_swap: ok");
}
