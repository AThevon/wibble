//! What the pocket's snapshot examples share: every card of every module
//! in the states they show (from the modules' samples and made-up
//! readings, never this Mac's), a conversation, the modules' order, the
//! case's parts found by class, the wibble drawn by the real renderer.
//! Included by `pocket_atlas` and `pocket_edit_snapshot` with
//! `#[path = "shared/pocket_kit.rs"] mod kit;`; each uses its own part.

#![allow(dead_code)]

use std::collections::HashMap;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly, Message};
use objc2_app_kit::NSView;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::{
    Art, Block, Card, CardAction, Confirm, ControlKey, Conversation, Fact, Gauge, Long, Module,
    Panel, Speaker, Tone, Turn, Value,
};
use wibble::modules::{self, testing, testing::TestHost};
use wibble::ui::design::Icon;

/// The core's table and every module's, in `lang`, said by the kind of
/// the habitat drawn; `WIBBLE_ADDRESS=vous` has it say vous in French.
pub fn tr(lang: Lang) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    let mut tr = Tr::new(lang, &tables);
    tr.set_kind(wibble::ui::design::habitat::current().creature);
    if std::env::var("WIBBLE_ADDRESS").is_ok_and(|address| address == "vous") {
        tr.set_address(i18n::Address::Vous);
    }
    tr
}

/// A card a module shows, with the panel it opens (if any) and what it
/// shows besides its reading placed big or across the grid.
#[derive(Clone)]
pub struct Entry {
    pub module: &'static str,
    pub card: Card,
    pub panel: Option<Panel>,
    pub more: Vec<Block>,
}

/// Every card of every module, in each state the atlas shows, by name.
pub struct Kit {
    pub entries: HashMap<&'static str, Entry>,
}

impl Kit {
    pub fn get(&self, name: &str) -> Entry {
        self.entries
            .get(name)
            .unwrap_or_else(|| panic!("no card {name:?} in the kit"))
            .clone()
    }

    pub fn all(&self, names: &[&str]) -> Vec<Entry> {
        names.iter().map(|name| self.get(name)).collect()
    }
}

/// The first card of `module`, its panel and its blocks placed big.
pub fn entry_of(id: &'static str, module: &dyn Module, tr: &Tr) -> Entry {
    let card = module.cards(tr).into_iter().next().expect("a card");
    Entry {
        module: id,
        more: module.card_more(card.key, tr),
        card,
        panel: module.panel(tr),
    }
}

/// A card made up from a module's own words, for a state its sample
/// does not reach (or one that would touch the Mac, as keeping it awake).
#[allow(clippy::too_many_arguments)]
pub fn made(
    module: &'static str,
    key: &'static str,
    title: String,
    reading: String,
    detail: Option<String>,
    tone: Tone,
    urgency: u8,
    art: Art,
) -> Entry {
    Entry {
        module,
        card: Card {
            art,
            key: ControlKey::new(key),
            title,
            reading,
            detail,
            tone,
            urgency,
            actions: Vec::new(),
        },
        panel: None,
        more: Vec::new(),
    }
}

pub fn host(id: &'static str, french: bool) -> TestHost {
    let host = TestHost::new(id);
    if french { host.french() } else { host }
}

pub fn kit(tr: &Tr, french: bool) -> Kit {
    use modules::{
        agenda::Agenda, agents::Agents, battery::Battery, clipboard::Clipboard,
        keep_awake::KeepAwake, note::Note, reminders::Reminders, system::System, timer::Timer,
    };
    let mut entries: HashMap<&'static str, Entry> = HashMap::new();
    let g = |key: &'static str| tr.get(key).to_string();
    let w = |key: &'static str, args: &[(&str, &str)]| tr.with(key, args);

    // The timer: waiting, running for 5 min 47 s, over.
    let mut timer_host = host("timer", french);
    let mut timer = Timer::new();
    timer.start(&mut timer_host);
    entries.insert("timer", entry_of("timer", &timer, tr));
    let now = Instant::now();
    testing::press(
        &mut timer,
        &mut timer_host,
        ControlKey::new("start"),
        Value::Press,
    );
    timer.poll(&mut timer_host, now + Duration::from_secs(347));
    entries.insert("timer_running", entry_of("timer", &timer, tr));
    timer.poll(&mut timer_host, now + Duration::from_secs(25 * 60 + 2));
    entries.insert("timer_done", entry_of("timer", &timer, tr));

    // Keep awake: off from the module; on made up from its words, so
    // the Mac is not kept awake.
    let mut awake_host = host("keep_awake", french);
    let mut awake = KeepAwake::new();
    awake.start(&mut awake_host);
    entries.insert("keep_awake", entry_of("keep_awake", &awake, tr));
    let mut on = made(
        "keep_awake",
        "keep_awake",
        g("keep_awake.title"),
        g("keep_awake.reading_on"),
        Some(g("keep_awake.until_you")),
        Tone::Active,
        0,
        Art::default(),
    );
    on.card.actions = vec![CardAction::switch(
        ControlKey::new("awake"),
        g("keep_awake.menu"),
        true,
    )];
    on.more = vec![Block::Facts(vec![
        Fact::new(g("keep_awake.more_now"), g("keep_awake.reading_on")),
        Fact::new(g("keep_awake.length"), g("keep_awake.until_you")),
        Fact::new(g("keep_awake.more_battery"), g("keep_awake.more_lets_go")),
    ])];
    entries.insert("keep_awake_on", on);

    // The note: empty, then written.
    let mut note_host = host("note", french);
    let mut note = Note::new();
    note.start(&mut note_host);
    entries.insert("note_empty", entry_of("note", &note, tr));
    let text = if french {
        "Courses\nLait d’avoine, œufs, café en grains\nRappeler Léa pour dimanche"
    } else {
        "Shopping\nOat milk, eggs, coffee beans\nCall Grandma back about Sunday"
    };
    testing::press(
        &mut note,
        &mut note_host,
        ControlKey::new("text"),
        Value::Text(text.into()),
    );
    entries.insert("note", entry_of("note", &note, tr));

    // The modules' own samples.
    entries.insert("battery", entry_of("battery", &Battery::sample(), tr));
    entries.insert("system", entry_of("system", &System::sample(), tr));
    entries.insert(
        "system_calm",
        entry_of("system", &System::sample_calm(), tr),
    );
    entries.insert("system_hot", entry_of("system", &System::sample_hot(), tr));
    // Without the disks and the network, as Settings allows.
    let mut system_host = host("system", french);
    let mut system = System::sample();
    for key in ["disk", "network"] {
        testing::press(
            &mut system,
            &mut system_host,
            ControlKey::new(key),
            Value::Set(false),
        );
    }
    entries.insert("system_bare", entry_of("system", &system, tr));
    entries.insert(
        "network_sheet",
        entry_of("network", &modules::network::Network::sample(), tr),
    );
    entries.insert(
        "disk_sheet",
        entry_of("disk", &modules::disk::Disk::sample(), tr),
    );
    entries.insert(
        "shelf",
        entry_of(
            "shelf",
            &modules::shelf::Shelf::sample(
                french,
                Some(std::path::Path::new("docs/images/readme/kind-sprig.png")),
            ),
            tr,
        ),
    );
    entries.insert("agenda", entry_of("agenda", &Agenda::sample(french), tr));
    entries.insert(
        "reminders",
        entry_of("reminders", &Reminders::sample(french), tr),
    );
    entries.insert(
        "clipboard",
        entry_of("clipboard", &Clipboard::sample(french), tr),
    );
    for (installed, claude, codex) in [(true, "claude", "codex"), (false, "claude_new", "")] {
        let mut agents_host = host("agents", french);
        let mut agents = Agents::sample(installed);
        agents.start(&mut agents_host);
        testing::press(
            &mut agents,
            &mut agents_host,
            ControlKey::new("on"),
            Value::Set(true),
        );
        let panel = agents.panel(tr);
        let cards = agents.cards(tr);
        for (name, card) in [claude, codex].into_iter().zip(cards) {
            if !name.is_empty() {
                entries.insert(
                    name,
                    Entry {
                        module: "agents",
                        more: agents.card_more(card.key, tr),
                        card,
                        panel: panel.clone(),
                    },
                );
            }
        }
    }

    // States the samples do not reach, from the modules' words.
    let battery_gauge = |level: f32, charging: bool, icon: Icon| {
        Art::gauge(Gauge::Battery { level, charging }).with_icon(icon)
    };
    entries.insert(
        "battery_low",
        made(
            "battery",
            "battery",
            g("battery.title"),
            w("battery.percent", &[("n", "12")]),
            Some(w(
                "battery.low_for",
                &[("time", &w("battery.minutes", &[("m", "35")]))],
            )),
            Tone::Notice,
            2,
            battery_gauge(0.12, false, Icon::BatteryLow),
        ),
    );
    entries.insert(
        "battery_charging",
        made(
            "battery",
            "battery",
            g("battery.title"),
            w("battery.percent", &[("n", "64")]),
            Some(w(
                "battery.charging_for",
                &[(
                    "time",
                    &w("battery.hours_minutes", &[("h", "1"), ("m", "20")]),
                )],
            )),
            Tone::Calm,
            0,
            battery_gauge(0.64, true, Icon::Battery),
        ),
    );
    let gb = |n: &str| w("disk.gb", &[("n", n)]);
    entries.insert(
        "disk",
        made(
            "disk",
            "disk",
            g("disk.title"),
            g("disk.plenty"),
            Some(w(
                "disk.free",
                &[("free", &gb("212")), ("total", &gb("494"))],
            )),
            Tone::Calm,
            0,
            Art::gauge(Gauge::Bar { fill: 0.57 }),
        ),
    );
    entries.insert(
        "disk_full",
        made(
            "disk",
            "disk",
            g("disk.title"),
            g("disk.almost_full"),
            Some(w("disk.free", &[("free", &gb("9")), ("total", &gb("494"))])),
            Tone::Notice,
            1,
            Art::gauge(Gauge::Bar { fill: 0.98 }),
        ),
    );
    let spark: Vec<f32> = (0..30)
        .map(|i| {
            let t = i as f32;
            (0.35 + 0.25 * (t / 4.0).sin() + 0.1 * (t / 1.7).cos()).clamp(0.0, 1.0)
        })
        .collect();
    let (down, up) = if french {
        ("1,2\u{a0}Mo/s", "40\u{a0}Ko/s")
    } else {
        ("1.2\u{a0}MB/s", "40\u{a0}KB/s")
    };
    entries.insert(
        "network",
        made(
            "network",
            "network",
            g("network.title"),
            g("network.online"),
            Some(w("network.rates", &[("down", down), ("up", up)])),
            Tone::Calm,
            0,
            Art::gauge(Gauge::Spark(spark)),
        ),
    );
    entries.insert(
        "network_offline",
        made(
            "network",
            "network",
            g("network.title"),
            g("network.offline"),
            Some(g("network.watching")),
            Tone::Notice,
            2,
            Art::default(),
        ),
    );
    let mut empty_clipboard = made(
        "clipboard",
        "clipboard",
        g("clipboard.card"),
        g("clipboard.nothing"),
        Some(g("clipboard.nothing_detail")),
        Tone::Calm,
        0,
        Art::default(),
    );
    empty_clipboard.panel = entries["clipboard"].panel.clone();
    // The disk and the network as their samples read them, for their
    // blocks placed big.
    let disk = modules::disk::Disk::sample();
    if let Some(entry) = entries.get_mut("disk") {
        entry.more = disk.card_more(entry.card.key, tr);
    }
    let network = modules::network::Network::sample();
    if let Some(entry) = entries.get_mut("network") {
        entry.more = network.card_more(entry.card.key, tr);
    }
    entries.insert("clipboard_empty", empty_clipboard);
    Kit { entries }
}

/// A conversation as it may stand after a few questions, a question
/// waiting or the answer on its way.
pub fn conversation(french: bool, waiting: bool, thinking: bool) -> Conversation {
    let t = |en: &str, fr: &str| if french { fr } else { en }.to_string();
    let turns = vec![
        Turn::new(
            Speaker::User,
            t("How's my Mac doing?", "Comment va mon Mac\u{a0}?"),
        ),
        Turn::new(
            Speaker::Creature,
            t(
                "All good! The battery is at 82% and the processor is taking it easy.",
                "Tout va bien\u{a0}! La batterie est à 82\u{a0}% et le processeur se repose.",
            ),
        ),
        Turn::new(
            Speaker::User,
            t(
                "I need to focus on this report for a bit.",
                "Je dois me concentrer sur ce rapport un moment.",
            ),
        ),
    ];
    Conversation {
        ask: ControlKey::new("ask"),
        hint: t("Ask Wibble something", "Demandez quelque chose à Wibble"),
        turns,
        thinking,
        streaming: false,
        activity: None,
        long: Long::Move,
        fresh: Some(ControlKey::new("fresh_talk")),
        history: None,
        confirm: waiting.then(|| Confirm {
            question: t(
                "Start a 25 min focus timer?",
                "Je lance un minuteur de 25\u{a0}min\u{a0}?",
            ),
            yes: ControlKey::new("yes"),
            yes_title: t("Yes", "Oui"),
            no: ControlKey::new("no"),
            no_title: t("No", "Non"),
        }),
        voice: None,
        shortcut: true,
        shortcut_switch: None,
    }
}

/// The modules' order in the registry, as the core hands their cards.
pub fn registry() -> Vec<&'static str> {
    modules::all().iter().map(|m| m.id()).collect()
}

/// The entries as the core hands them: each module's cards, in registry
/// order.
pub fn offered(entries: &[Entry], order: &[&'static str]) -> Vec<(&'static str, Vec<Card>)> {
    order
        .iter()
        .map(|id| {
            let cards = entries
                .iter()
                .filter(|e| e.module == *id)
                .map(|e| e.card.clone())
                .collect();
            (*id, cards)
        })
        .collect()
}

/// What the stage draws, found by class: the case (the view holding the
/// footer's pebbles) and its pebbles shown.
pub fn class_of(view: &NSView) -> String {
    view.class().name().to_string_lossy().into_owned()
}

pub fn find_case(view: &NSView) -> Option<Retained<NSView>> {
    let children = view.subviews();
    if children
        .iter()
        .any(|child| class_of(&child) == "WibblePebbleButton")
    {
        return Some(view.retain());
    }
    children.iter().find_map(|child| find_case(&child))
}

/// A view's frame in `board`.
pub fn frame_in(view: &NSView, board: &NSView) -> NSRect {
    view.convertRect_toView(view.bounds(), Some(board))
}

pub fn union(a: Option<NSRect>, b: NSRect) -> NSRect {
    let Some(a) = a else { return b };
    let x0 = a.origin.x.min(b.origin.x);
    let y0 = a.origin.y.min(b.origin.y);
    let x1 = (a.origin.x + a.size.width).max(b.origin.x + b.size.width);
    let y1 = (a.origin.y + a.size.height).max(b.origin.y + b.size.height);
    NSRect::new(NSPoint::new(x0, y0), NSSize::new(x1 - x0, y1 - y0))
}

/// The parts of the case shown, in `board`: its pebbles row-major (top
/// first), and its footer's.
pub type Part = (Retained<NSView>, NSRect);

pub fn parts(case: &NSView, board: &NSView) -> (Vec<Part>, Vec<Part>) {
    let mut pebbles = Vec::new();
    let mut footer = Vec::new();
    for child in case.subviews().iter() {
        if child.isHiddenOrHasHiddenAncestor() || child.alphaValue() < 0.05 {
            continue;
        }
        let frame = frame_in(&child, board);
        if frame.size.width < 2.0 || frame.size.height < 2.0 {
            continue;
        }
        if let Some(layer) = child.layer()
            && layer.opacity() < 0.05
        {
            continue;
        }
        match class_of(&child).as_str() {
            "WibblePebble" => pebbles.push((child.clone(), frame)),
            "WibblePebbleButton" => footer.push((child.clone(), frame)),
            _ => {}
        }
    }
    // Row-major: the top first (y-up), then from the left.
    pebbles.sort_by(|(_, a), (_, b)| {
        let top = |r: &NSRect| -(r.origin.y + r.size.height).round();
        (top(a), a.origin.x.round())
            .partial_cmp(&(top(b), b.origin.x.round()))
            .unwrap()
    });
    (pebbles, footer)
}

/// The jelly at rest, drawn by the real renderer, as a layer's contents.
pub fn creature_view(mtm: MainThreadMarker) -> Option<(Retained<NSView>, NSSize)> {
    let kind = std::env::var("WIBBLE_KIND").unwrap_or_else(|_| "jelly".to_string());
    let kind = wibble::creature::kind::of(&kind)?;
    let still = match wibble::ui::portraits::draw(kind) {
        Ok(Some(still)) => still,
        Ok(None) => return None,
        Err(why) => {
            eprintln!("the wibble could not be drawn: {why}");
            return None;
        }
    };
    wibble::ui::portraits::set(kind.id, &still);
    let image = wibble::ui::portraits::get(kind.id)?;
    // Drawn two pixels a point.
    let size = NSSize::new(still.width as f64 / 2.0, still.height as f64 / 2.0);
    let view = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), size),
    );
    view.setWantsLayer(true);
    let layer = view.layer()?;
    let image: &objc2_core_graphics::CGImage = &image;
    // SAFETY: a CGImage is a valid layer contents.
    unsafe {
        layer.setContents(Some(
            &*(image as *const objc2_core_graphics::CGImage).cast::<AnyObject>(),
        ));
        layer.setContentsGravity(objc2_quartz_core::kCAGravityResizeAspect);
    }
    Some((view, size))
}

/// A PNG's width and height in pixels, from its header.
pub fn png_size(png: &[u8]) -> (usize, usize) {
    let be = |at: usize| u32::from_be_bytes([png[at], png[at + 1], png[at + 2], png[at + 3]]);
    (be(16) as usize, be(20) as usize)
}
