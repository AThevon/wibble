//! Frames of the windows' small rewards (`ui::design::flourish`), drawn
//! offscreen, each posed at its time as the app's keyframes play it: a
//! switch's knob on its way (a strip), and under `pocket/` the timer's
//! figure rolling on its card and in its panel, the pocket going back
//! into the creature, a card taking its panel back, the sticky note
//! going back into its card. A choice's sheet
//! growing out of its row is drawn by `window_snapshot`; the speech
//! bubble's is not drawn (it draws itself, and an offscreen drawing
//! leaves its layer's transform out).
//! `cargo run --example delight_reel -- <folder>` writes one PNG per
//! strip, light and dark (target/delight-reel by default), each frame a
//! column, its time under it. `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`)
//! draws them in that kind's habitat.
//!
//! It runs as a safe boot: nothing starts, nothing asks macOS for a
//! permission.

use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSAppearanceCustomization, NSApplication, NSTextField, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::{Card, ControlKey, Module, Panel, Value};
use wibble::modules::{self, note::Note, testing, testing::TestHost, timer::Timer};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::pocket::{PocketHandlers, PocketWindow};
use wibble::ui::settings_page::SendInput;

use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{Mode, Palette, Token};
use wibble::ui::design::typography::Role;
use wibble::ui::design::views::Toggle;
use wibble::ui::detail;
use wibble::ui::top_down::TopDownView;

/// The times each strip is posed at, seconds (`None`: at rest).
const TIMES: [Option<f64>; 9] = [
    Some(0.0),
    Some(0.03),
    Some(0.06),
    Some(0.1),
    Some(0.15),
    Some(0.2),
    Some(0.28),
    Some(0.4),
    None,
];

/// One strip: frames side by side on the page's paper, each `cell` big,
/// its time under it.
struct Strip {
    mtm: MainThreadMarker,
    root: Retained<TopDownView>,
    palette: Palette,
    cell: NSSize,
}

const CAPTION: f64 = 18.0;
const GAP: f64 = 8.0;

impl Strip {
    fn new(mtm: MainThreadMarker, mode: Mode, cell: NSSize) -> Strip {
        let palette = Palette::new(habitat::current(), 0, mode);
        let width = TIMES.len() as f64 * (cell.width + GAP) + GAP;
        let height = cell.height + CAPTION + 2.0 * GAP;
        let root = TopDownView::new(
            mtm,
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, height)),
        );
        root.setWantsLayer(true);
        root.setAppearance(mode.appearance().as_deref());
        if let Some(layer) = root.layer() {
            layer.setBackgroundColor(Some(&palette.cg(Token::Paper)));
        }
        Strip {
            mtm,
            root,
            palette,
            cell,
        }
    }

    /// The `i`th frame's cell, top-down in the strip.
    fn cell(&self, i: usize) -> NSRect {
        NSRect::new(
            NSPoint::new(GAP + i as f64 * (self.cell.width + GAP), GAP),
            self.cell,
        )
    }

    fn caption(&self, i: usize, t: Option<f64>) {
        let text = t.map_or("rest".to_string(), |t| format!("{:.0} ms", t * 1000.0));
        let style = Role::Small.style();
        let string = style.attributed(&text, &self.palette.ns(Token::Ink2));
        let label = NSTextField::labelWithAttributedString(&string, self.mtm);
        label.sizeToFit();
        let cell = self.cell(i);
        label.setFrameOrigin(NSPoint::new(
            cell.origin.x,
            cell.origin.y + cell.size.height + 2.0,
        ));
        self.root.addSubview(&label);
    }

    fn write(&self, dir: &str, name: &str) {
        let png = detail::png(&self.root).expect("draw the strip");
        let path = format!("{dir}/{name}.png");
        std::fs::write(&path, png).expect("write the strip");
        println!("{path}");
    }
}

/// The switch turning on and off: the knob stretching on its way and
/// landing round.
fn switch_strip(mtm: MainThreadMarker, dir: &str, mode: Mode) {
    for on in [true, false] {
        let strip = Strip::new(mtm, mode, NSSize::new(56.0, 34.0));
        for (i, t) in TIMES.iter().enumerate() {
            let toggle = Toggle::new(mtm, "Switch", on);
            let cell = strip.cell(i);
            let size = toggle.frame().size;
            toggle.setFrameOrigin(NSPoint::new(
                cell.origin.x + (cell.size.width - size.width) / 2.0,
                cell.origin.y + (cell.size.height - size.height) / 2.0,
            ));
            strip.root.addSubview(&toggle);
            toggle.show_slide_at(*t);
            strip.caption(i, *t);
        }
        let turn = if on { "on" } else { "off" };
        strip.write(dir, &format!("switch-{turn}-{}", mode.name()));
    }
}

/// A 14-inch screen's visible frame, and the creature's head on it.
const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
const HEAD: NSPoint = NSPoint::new(330.0, 110.0);

fn tr(lang: Lang) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    Tr::new(lang, &tables)
}

/// The pocket drawn whole, on the sky, as `<dir>/<name>.png`.
fn write_pocket(dir: &str, name: &str, pocket: &PocketWindow, board: &NSView, mode: Mode) {
    let palette = Palette::new(habitat::current(), 0, mode);
    board.setAppearance(mode.appearance().as_deref());
    pocket.set_appearance(mode.appearance().as_deref());
    if let Some(layer) = board.layer() {
        layer.setBackgroundColor(Some(&palette.sky(SkyPhase::Day)[1].cg()));
    }
    let view = pocket.view();
    board.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), view.frame().size));
    view.setFrameOrigin(NSPoint::new(0.0, 0.0));
    let png = detail::png(board).expect("draw the pocket");
    std::fs::write(format!("{dir}/{name}.png"), png).expect("write the pocket");
}

/// The pocket's frames, one PNG each under `<dir>/pocket/`: the timer's
/// figure rolling up on its card and in its panel, the timer's panel
/// closing back into its card and the card landing, the cards going
/// back into the creature.
fn pocket_frames(mtm: MainThreadMarker, dir: &str, mode: Mode) {
    let dir = format!("{dir}/pocket");
    std::fs::create_dir_all(&dir).expect("make the output folder");
    let english = tr(Lang::En);
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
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
    let mut timer_host = TestHost::new("timer");
    let mut timer = Timer::new();
    timer.start(&mut timer_host);
    let mut note_host = TestHost::new("note");
    let mut note = Note::new();
    note.start(&mut note_host);
    testing::press(
        &mut note,
        &mut note_host,
        ControlKey::new("text"),
        Value::Text("Shopping\nOat milk, eggs, coffee beans".into()),
    );
    let mut cards: Vec<(&'static str, Card)> = Vec::new();
    for (module, list) in [
        ("timer", timer.cards(&timer_host.tr)),
        ("note", note.cards(&note_host.tr)),
    ] {
        cards.extend(list.into_iter().map(|card| (module, card)));
    }
    let panels: Vec<(&'static str, Panel)> = [
        ("timer", timer.panel(&timer_host.tr)),
        ("note", note.panel(&note_host.tr)),
    ]
    .into_iter()
    .filter_map(|(module, panel)| Some((module, panel?)))
    .collect();
    let fresh = || {
        pocket.render(&[], &[], &send);
        pocket.render(&cards, &panels, &send);
        pocket.present_at(HEAD, SCREEN);
    };
    let m = mode.name();
    fresh();
    write_pocket(&dir, &format!("first-{m}"), &pocket, &board, mode);
    // The figure it rolls from: the timer's a step shorter, kept as the
    // one going on the first pose, then the cards as they are.
    let mut shorter = Timer::new();
    let mut shorter_host = TestHost::new("timer");
    shorter.start(&mut shorter_host);
    testing::press(
        &mut shorter,
        &mut shorter_host,
        ControlKey::new("less"),
        Value::Press,
    );
    let mut before = cards.clone();
    if let Some(card) = shorter.cards(&shorter_host.tr).into_iter().next() {
        before[0].1 = card;
    }
    pocket.render(&before, &panels, &send);
    pocket.pose_roll(0, true, Some(0.0));
    pocket.render(&cards, &panels, &send);
    for (i, t) in TIMES.iter().enumerate() {
        pocket.pose_roll(0, true, *t);
        write_pocket(&dir, &format!("roll-{i}-{m}"), &pocket, &board, mode);
    }
    pocket.pose_roll(0, true, None);
    for (i, t) in TIMES.iter().enumerate() {
        pocket.show_closing_at(t.map(|t| t * 0.75));
        write_pocket(&dir, &format!("closing-{i}-{m}"), &pocket, &board, mode);
    }
    pocket.show_closing_at(None);
    pocket.open_card(0);
    pocket.present_at(HEAD, SCREEN);
    // Its panel's figure rolls down from a step longer.
    let mut longer = Timer::new();
    let mut longer_host = TestHost::new("timer");
    longer.start(&mut longer_host);
    testing::press(
        &mut longer,
        &mut longer_host,
        ControlKey::new("more"),
        Value::Press,
    );
    let mut was = panels.clone();
    if let Some(panel) = longer.panel(&longer_host.tr) {
        was[0].1 = panel;
    }
    pocket.render(&cards, &was, &send);
    pocket.pose_panel_roll(false, Some(0.0));
    pocket.render(&cards, &panels, &send);
    for (i, t) in TIMES.iter().enumerate() {
        pocket.pose_panel_roll(false, *t);
        write_pocket(&dir, &format!("panel-roll-{i}-{m}"), &pocket, &board, mode);
    }
    pocket.pose_panel_roll(false, None);
    for (i, t) in [0.0, 0.08, 0.16, 0.22, 0.26, 0.29, 0.32, 0.36, 0.42, 0.6]
        .into_iter()
        .enumerate()
    {
        fresh();
        pocket.open_card(0);
        pocket.present_at(HEAD, SCREEN);
        pocket.pose_panel_closing(t);
        write_pocket(&dir, &format!("land-{i}-{m}"), &pocket, &board, mode);
    }
    // The sticky note going back into its card: the card's paper and
    // corners come back on the way, the note's go.
    for (i, t) in [0.0, 0.08, 0.16, 0.22, 0.26, 0.29, 0.32, 0.36, 0.42, 0.6]
        .into_iter()
        .enumerate()
    {
        fresh();
        pocket.open_card(1);
        pocket.present_at(HEAD, SCREEN);
        pocket.pose_panel_closing(t);
        write_pocket(&dir, &format!("note-land-{i}-{m}"), &pocket, &board, mode);
    }
}

fn main() {
    // Before any module exists: no watcher, no permission prompt.
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/delight-reel".into());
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
    for mode in Mode::ALL {
        switch_strip(mtm, &dir, mode);
        pocket_frames(mtm, &dir, mode);
    }
}
