//! Draws what the creature tells of what it notices and what it says of its
//! own, one thing over its head at a time: the glances' pebbles (one of
//! each kind, on a strip of day sky), then the placeholder creature the
//! three ways "How it tells you" offers (`tell-bubble-*`: a bubble alone,
//! a low battery, a disk almost full and a meeting about to start in its
//! words, then a reading it muses about; `tell-pill-*`: the pebble alone;
//! `tell-never`: nothing), a
//! remark in the speech bubble, a long remark that wraps, an answer on its
//! way (`answer-typing*`: its dots, alone and with a web search beside
//! them) and the answer that grows out of them (`answer-whole`), answers
//! with paragraphs and a list (`answer-paragraphs`, `answer-list`), and the
//! tiny creature with the widest figure; light and dark, English and
//! French.
//! The texts are the modules' own, filled with sample figures (not
//! readings of this Mac).
//! `cargo run --example expression_snapshot` writes them in sRGB to
//! target/expression-snapshots/ (or the folder given).
//! `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`) draws them in that kind's habitat,
//! what it says in that kind's words; `WIBBLE_ADDRESS=vous` has it say vous in French.

use std::rc::Rc;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAppearanceCustomization, NSApplication, NSGraphicsContext, NSImage, NSImageView, NSView,
};
use objc2_core_foundation::CGPoint;
use objc2_core_graphics::CGContext;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::behavior::Overhead;
use wibble::creature::footprint::Footprint;
use wibble::creature::palette::THEMES;
use wibble::creature::scene::CreatureScene;
use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::modules;
use wibble::ui::creature_view::{self, Shown};
use wibble::ui::design::Icon;
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{Mode, Palette};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::design::thought::{self, Badge};
use wibble::ui::detail;
use wibble::ui::speech::SpeechBubble;

/// The core's table and every module's, in `lang`, said by the kind of
/// the habitat drawn; `WIBBLE_ADDRESS=vous` has it say vous in French.
fn tr(lang: Lang) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    let mut tr = Tr::new(lang, &tables);
    tr.set_kind(wibble::ui::design::habitat::current().creature);
    if std::env::var("WIBBLE_ADDRESS").is_ok_and(|address| address == "vous") {
        tr.set_address(i18n::Address::Vous);
    }
    tr
}

/// One glance of each kind, as its module words it: the badge and its words.
fn glances(tr: &Tr) -> Vec<(Badge, String)> {
    let pct = |key: &'static str, n: u32| tr.with(key, &[("n", &n.to_string())]);
    let battery = pct("battery.percent", 18);
    let fifty = tr.with("battery.minutes", &[("m", "50")]);
    let cpu = pct("system.percent", 92);
    let four = tr.with("agenda.minutes", &[("m", "4")]);
    let free = tr.with("disk.gb", &[("n", "4")]);
    let hour = tr.with("keep_awake.hours", &[("h", "1")]);
    let fifteen = tr.with("timer.minutes", &[("m", "15")]);
    let badge = |icon, figure: &str, urgent| Badge {
        icon,
        figure: figure.to_string(),
        urgent,
    };
    vec![
        (
            badge(Icon::Battery, &battery, false),
            tr.with(
                "battery.glance_low_for",
                &[("level", &battery), ("time", &fifty)],
            ),
        ),
        (
            badge(Icon::Timer, "11:12", false),
            tr.with(
                "timer.glance_running",
                &[("time", &tr.with("timer.minutes", &[("m", "12")]))],
            ),
        ),
        (
            badge(Icon::Calendar, &four, true),
            tr.with(
                "agenda.glance_in",
                &[("title", "Design review"), ("time", &four)],
            ),
        ),
        (
            badge(Icon::Chip, &cpu, false),
            tr.with("system.glance_busy_app", &[("cpu", &cpu), ("app", "Xcode")]),
        ),
        (
            badge(Icon::Wifi, tr.get("network.glance_figure"), false),
            tr.get("network.glance_offline").to_string(),
        ),
        (
            badge(Icon::Disk, &free, false),
            tr.with("disk.glance_full", &[("free", &free)]),
        ),
        (
            badge(Icon::Cup, &hour, false),
            tr.with("keep_awake.glance_left", &[("time", &hour)]),
        ),
        (
            badge(Icon::Bolt, &pct("battery.percent", 64), false),
            tr.with(
                "battery.glance_charging",
                &[("level", &pct("battery.percent", 64))],
            ),
        ),
        (
            badge(Icon::Check, &fifteen, false),
            tr.get("timer.say_done").to_string(),
        ),
        (
            badge(Icon::Todo, "16:00", true),
            "Call the bakery, due 16:00".to_string(),
        ),
    ]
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

fn write(dir: &str, name: &str, view: &NSView) {
    let png = detail::png(view).expect("draw the board");
    let path = format!("{dir}/{name}.png");
    std::fs::write(&path, png).expect("write the snapshot");
    println!("{path}");
}

/// Every glance's pebble in a row, as drawn over the creature's head.
fn badges(mtm: MainThreadMarker, dir: &str, tr: &Tr, mode: Mode, name: &str) {
    let palette = Palette::new(habitat::current(), 0, mode);
    let all = glances(tr);
    let (columns, cell) = (5, NSSize::new(140.0, 56.0));
    let rows = all.len().div_ceil(columns);
    let size = NSSize::new(
        cell.width * columns as f64 + 20.0,
        cell.height * rows as f64 + 20.0,
    );
    let board = sky_board(mtm, size, mode);
    for (index, (badge, _)) in all.into_iter().enumerate() {
        let handler = RcBlock::new(move |_rect: NSRect| -> Bool {
            if let Some(context) = NSGraphicsContext::currentContext() {
                let tip = CGPoint::new(cell.width / 2.0, 8.0);
                thought::draw_badge(&context.CGContext(), &badge, tip, &palette);
            }
            Bool::YES
        });
        let image = NSImage::imageWithSize_flipped_drawingHandler(cell, false, &handler);
        let view = NSImageView::imageViewWithImage(&image, mtm);
        let (row, column) = (index / columns, index % columns);
        let top = size.height - 10.0 - cell.height * (row as f64 + 1.0);
        view.setFrame(NSRect::new(
            NSPoint::new(10.0 + column as f64 * cell.width, top),
            cell,
        ));
        board.addSubview(&view);
    }
    write(dir, name, &board);
}

/// The placeholder creature at `size`, its corner at `corner` on `board`,
/// with `badge` over its head; returns its head on the board.
fn creature(
    mtm: MainThreadMarker,
    board: &NSView,
    size: f64,
    corner: NSPoint,
    badge: Option<Badge>,
) -> NSPoint {
    let footprint = Footprint::jelly(size);
    let canvas = footprint.canvas();
    let shown = Shown {
        scene: CreatureScene {
            size: size as f32,
            ..CreatureScene::default()
        },
        frame: None,
        overhead: Overhead::Nothing,
        badge: badge.map(Rc::new),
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

/// `bubble` saying `text` with its tail at `tip`, laid on `board`.
fn speech(board: &NSView, bubble: &SpeechBubble, text: &str, tip: NSPoint) {
    bubble.set(text, tip, board.frame());
    let frame = bubble.frame();
    let view = bubble.view();
    view.removeFromSuperview();
    view.setFrame(frame);
    board.addSubview(view);
}

/// The creature the three ways it tells (a bubble alone, a pebble
/// alone, nothing); then with a remark.
fn scenes(mtm: MainThreadMarker, dir: &str, tr: &Tr, mode: Mode, lang: &str) {
    let app = NSApplication::sharedApplication(mtm);
    app.setAppearance(mode.appearance().as_deref());
    let all = glances(tr);
    let size = NSSize::new(420.0, 400.0);
    let corner = NSPoint::new(120.0, 20.0);
    let told = [(0, "battery"), (5, "disk"), (2, "meeting")];

    // "Bubble": what it noticed in its own words, nothing under it.
    for (index, kind) in told {
        let board = sky_board(mtm, size, mode);
        let (_, words) = all[index].clone();
        let head = creature(mtm, &board, 1.0, corner, None);
        let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
        speech(&board, &bubble, &words, NSPoint::new(head.x, head.y + 2.0));
        write(
            dir,
            &format!("tell-bubble-{kind}-{}-{lang}", mode.name()),
            &board,
        );
    }

    // "Bubble", after a long silence: a reading, and a word of its own.
    let board = sky_board(mtm, size, mode);
    let reading = tr.with("creature.muse", &[("reading", &all[7].1)]);
    let head = creature(mtm, &board, 1.0, corner, None);
    let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
    speech(
        &board,
        &bubble,
        &reading,
        NSPoint::new(head.x, head.y + 2.0),
    );
    write(
        dir,
        &format!("tell-bubble-reading-{}-{lang}", mode.name()),
        &board,
    );

    // "Pebble": the figure alone, no words over it.
    for (index, kind) in told {
        let board = sky_board(mtm, size, mode);
        let (badge, _) = all[index].clone();
        creature(mtm, &board, 1.0, corner, Some(badge));
        write(
            dir,
            &format!("tell-pill-{kind}-{}-{lang}", mode.name()),
            &board,
        );
    }

    // "Never": nothing over its head.
    let board = sky_board(mtm, size, mode);
    creature(mtm, &board, 1.0, corner, None);
    write(dir, &format!("tell-never-{}-{lang}", mode.name()), &board);

    for (key, name) in [
        ("creature.welcome", "welcome"),
        ("timer.remark_done", "timer-done"),
        ("system.remark_sprint", "sprint"),
    ] {
        let board = sky_board(mtm, size, mode);
        let head = creature(mtm, &board, 1.0, corner, None);
        let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
        let text = tr.with(key, &[]);
        speech(&board, &bubble, &text, NSPoint::new(head.x, head.y + 2.0));
        write(
            dir,
            &format!("remark-{name}-{}-{lang}", mode.name()),
            &board,
        );
    }

    // An answer on its way: the dots alone, then with what is being
    // done beside them; then the answer, whole.
    let thinking = format!("{}: {}", tr.name(), tr.get("core.talk.thinking"));
    let search = tr.with("brain.searching", &[("words", "tides in Brest")]);
    for (note, name) in [
        (None, "answer-typing"),
        (Some(search), "answer-typing-search"),
    ] {
        let board = sky_board(mtm, size, mode);
        let head = creature(mtm, &board, 1.0, corner, None);
        let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
        let tip = NSPoint::new(head.x, head.y + 2.0);
        bubble.set_typing(note.as_deref(), &thinking, tip, board.frame());
        let frame = bubble.frame();
        let view = bubble.view();
        view.removeFromSuperview();
        view.setFrame(frame);
        board.addSubview(view);
        write(dir, &format!("{name}-{}-{lang}", mode.name()), &board);
    }
    let board = sky_board(mtm, size, mode);
    let head = creature(mtm, &board, 1.0, corner, None);
    let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
    let tip = NSPoint::new(head.x, head.y + 2.0);
    bubble.set_typing(None, &thinking, tip, board.frame());
    let answer = tr.with("timer.remark_done", &[]);
    speech(&board, &bubble, &answer, tip);
    write(dir, &format!("answer-whole-{}-{lang}", mode.name()), &board);

    // Answers as a model writes them: paragraphs, then a list.
    let (paragraphs, list) = if lang == "fr" {
        (
            "Il est 18 h 09 et ton agenda est vide jusqu'à demain 9 h.\n\nTon Mac est tranquille, à 29 % de processeur et branché à 100 %. Une partie de **Phantom Blade** avant de dormir ?",
            "Trois idées pour ce soir :\n\n- Ranger le dossier Téléchargements\n- Finir le chapitre commencé hier\n- Un vrai repos, écran éteint",
        )
    } else {
        (
            "It's 18:09 and your calendar is clear until 9 tomorrow.\n\nYour Mac is calm, at 29% CPU and plugged in at 100%. A round of **Phantom Blade** before bed?",
            "Three ideas for tonight:\n\n1. Tidy up the Downloads folder\n2. Finish the chapter you started yesterday\n3. A real rest, screen off",
        )
    };
    for (text, name) in [(paragraphs, "answer-paragraphs"), (list, "answer-list")] {
        let board = sky_board(mtm, size, mode);
        let head = creature(mtm, &board, 1.0, corner, None);
        let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
        speech(&board, &bubble, text, NSPoint::new(head.x, head.y + 2.0));
        write(dir, &format!("{name}-{}-{lang}", mode.name()), &board);
    }

    // The tiny creature near the screen's left edge: the widest figure
    // as a pebble, and its words as a bubble.
    let (badge, words) = all[4].clone();
    let board = sky_board(mtm, NSSize::new(260.0, 300.0), mode);
    creature(mtm, &board, 0.6, NSPoint::new(4.0, 20.0), Some(badge));
    write(
        dir,
        &format!("tell-pill-tiny-offline-{}-{lang}", mode.name()),
        &board,
    );
    let board = sky_board(mtm, NSSize::new(260.0, 300.0), mode);
    let head = creature(mtm, &board, 0.6, NSPoint::new(4.0, 20.0), None);
    let bubble = SpeechBubble::new(mtm, Rc::new(|| {}));
    speech(&board, &bubble, &words, NSPoint::new(head.x, head.y + 2.0));
    write(
        dir,
        &format!("tell-bubble-tiny-offline-{}-{lang}", mode.name()),
        &board,
    );
}

fn main() {
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/expression-snapshots".into());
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
    let english = tr(Lang::En);
    let french = tr(Lang::Fr);
    for mode in Mode::ALL {
        for (tr, lang) in [(&english, "en"), (&french, "fr")] {
            badges(
                mtm,
                &dir,
                tr,
                mode,
                &format!("badges-{}-{lang}", mode.name()),
            );
            scenes(mtm, &dir, tr, mode, lang);
        }
    }
}
