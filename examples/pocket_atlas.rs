//! The pocket's atlas, drawn offscreen by the core's own `app::pocket::draw`
//! from the modules' samples and made-up readings (not this Mac's): every
//! way the pocket can be laid out (empty, one card, two columns and the odd
//! last card across, the first four pockets, grids up to four by three,
//! compact, wide and tall cards, words first and colours, no filling, a
//! limit, the place for what matters now (and waiting while every place
//! is a card chosen), a small screen, beside the
//! wibble, the Ask field, each chat arrangement, a question waiting, a
//! panel open with the pocket, the keys), the real jelly under it; then a
//! sheet of every card each module draws, in each of its states and looks,
//! alone at its real size, the chat, the Ask field, the footer and every
//! panel open in place. In French and light, a few in dark too.
//! `cargo run --example pocket_atlas -- <folder>` writes them in sRGB to
//! `<folder>/layouts/` and `<folder>/cards/` (target/pocket-atlas by
//! default), with `index.json` listing each image and its size.
//!
//! It runs as a safe boot: no watcher starts and nothing asks macOS for a
//! permission. `WIBBLE_KIND=caillou` (or `tiggy`) draws them in that
//! kind's habitat and words, `WIBBLE_LANG=en` in English,
//! `WIBBLE_ADDRESS=vous` saying vous. Ids after the folder
//! (`-- <folder> vide,une-carte`) draw only those.

#[path = "shared/pocket_kit.rs"]
mod kit;

use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSAppearanceCustomization, NSApplication, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use kit::*;
use wibble::i18n::Lang;
use wibble::module::pocket::{
    Arrangement, At, CardId, Density, Grid, GridMode, Lead, Pocket, Position, Profile, Sides, Size,
    Slot, Tint,
};
use wibble::module::{Conversation, Panel};
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{Mode, Palette};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::design::views::State;
use wibble::ui::detail;
use wibble::ui::pocket::{PocketHandlers, PocketWindow};
use wibble::ui::settings_page::SendInput;

/// A 14-inch screen's visible frame.
const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
/// A big screen: five columns by four rows hold over the head.
const BIG_SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1728.0, 1117.0));
/// A small screen: the grid is cut to what it holds.
const SMALL_SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(640.0, 500.0));
/// Where the wibble sits: its feet, the middle of its width.
const FEET: NSPoint = NSPoint::new(700.0, 40.0);
/// Kept round what is drawn, for the shadows.
const MARGIN: f64 = 22.0;

/// What part of the pocket an image keeps.
#[derive(Clone, Copy, PartialEq)]
enum Crop {
    /// The whole pocket, and the wibble under it.
    Whole,
    /// The `n`th pebble of the case, row-major (a card, the chat, the Ask
    /// field), alone.
    Pebble(usize),
    /// The footer's pebbles ("Hide", "See all").
    Footer,
}

/// One image: a pocket and what it shows.
struct Shot {
    id: String,
    title: String,
    pocket: Pocket,
    entries: Vec<Entry>,
    chat: Option<Conversation>,
    screen: NSRect,
    feet: NSPoint,
    /// The panel of the card the profile opens with, open.
    open: bool,
    /// The keys over the pocket.
    help: bool,
    /// The first card as the keyboard holds it.
    focus: bool,
    /// The switch cards this many seconds into their turn.
    turn: Option<f64>,
    dark: bool,
    crop: Crop,
    /// For the card sheet: its module, its state and its size.
    module: &'static str,
    state: String,
    size: &'static str,
}

impl Shot {
    fn new(id: &str, title: &str, pocket: Pocket, entries: Vec<Entry>) -> Shot {
        Shot {
            id: id.to_string(),
            title: title.to_string(),
            pocket,
            entries,
            chat: None,
            screen: SCREEN,
            feet: FEET,
            open: false,
            help: false,
            focus: false,
            turn: None,
            dark: false,
            crop: Crop::Whole,
            module: "",
            state: String::new(),
            size: "",
        }
    }

    fn dark(mut self) -> Shot {
        self.dark = true;
        self
    }

    fn chat(mut self, conversation: Conversation) -> Shot {
        self.chat = Some(conversation);
        self
    }

    fn on(mut self, screen: NSRect, feet: NSPoint) -> Shot {
        self.screen = screen;
        self.feet = feet;
        self
    }

    fn card(mut self, module: &'static str, state: &str, size: &'static str, crop: Crop) -> Shot {
        self.module = module;
        self.state = state.to_string();
        self.size = size;
        self.crop = crop;
        self
    }
}

/// A profile as it was saved before its tiles had places: the cards
/// chosen in order, the free cells filled, a limit, the place for what
/// matters now, the chat's arrangement. The atlas writes its pockets so
/// and reads them as the core reads such a pocket now (`Profile::from_saved`).
struct Old {
    arrangement: Arrangement,
    grid: Grid,
    density: Density,
    position: Position,
    slots: Vec<Slot>,
    fill: bool,
    limit: Option<u8>,
    dynamic: Dynamic,
    open: Option<CardId>,
}

/// The place for what matters now, as it was saved.
struct Dynamic {
    on: bool,
    cell: Option<u8>,
}

/// A pocket of one profile, `everyday` as it came, changed by `change`
/// as it was then, read now.
fn pocket(change: impl FnOnce(&mut Old)) -> Pocket {
    let mut old = Old {
        arrangement: Arrangement::CardsOnly,
        grid: Grid::any(2, 2),
        density: Density::Comfortable,
        position: Position::Above,
        slots: Vec::new(),
        fill: true,
        limit: None,
        dynamic: Dynamic {
            on: true,
            cell: None,
        },
        open: None,
    };
    change(&mut old);
    let saved = serde_json::json!({
        "id": "everyday",
        "arrangement": old.arrangement.code(),
        "grid": old.grid,
        "density": old.density,
        "position": old.position,
        "slots": old.slots,
        "fill": old.fill,
        "limit": old.limit,
        "dynamic": {"on": old.dynamic.on, "cell": old.dynamic.cell, "urgency": 1},
        "open": old.open,
    });
    let profile = Profile::from_saved(saved).expect("a profile of then");
    Pocket {
        active: profile.id.clone(),
        profiles: vec![profile],
        ..Pocket::default()
    }
}

/// The pocket with one of the first four profiles in use, as it comes.
fn first(id: &str) -> Pocket {
    Pocket {
        active: id.to_string(),
        ..Pocket::default()
    }
}

fn slot(card: &str, change: impl FnOnce(&mut Slot)) -> Slot {
    let mut slot = Slot::new(CardId::parse(card).expect("a card id"));
    change(&mut slot);
    slot
}

/// A pocket of one profile as the edit mode leaves it: its tiles at
/// their places (a card's id, "chat", or "choice" for Wibble's choice;
/// its top left cell and its span), its grid free or fixed.
fn placed(grid: Grid, mode: GridMode, tiles: &[(&str, (u8, u8), Size)]) -> Pocket {
    let mut choices = 0;
    let slots = tiles
        .iter()
        .map(|&(card, (column, row), size)| {
            let id = match card {
                "chat" => CardId::chat(),
                "choice" => {
                    choices += 1;
                    CardId::choice(choices - 1)
                }
                card => CardId::parse(card).expect("a card id"),
            };
            Slot::at(id, At::new(column, row), size)
        })
        .collect();
    let profile = Profile {
        id: "everyday".into(),
        mode,
        grid,
        slots,
        ..Profile::default()
    };
    Pocket {
        active: profile.id.clone(),
        profiles: vec![profile],
        ..Pocket::default()
    }
}

/// What was written, for the index.
struct Written {
    file: String,
    width: usize,
    height: usize,
    cards: usize,
}

struct Atlas {
    window: PocketWindow,
    board: Retained<NSView>,
    creature: Option<(Retained<NSView>, NSSize)>,
    send: SendInput,
    order: Vec<&'static str>,
    dir: String,
}

impl Atlas {
    /// Draws `shot` in `mode` to `<dir>/<folder>/<name>.png`.
    fn draw(&self, shot: &Shot, mode: Mode, folder: &str, name: &str) -> Written {
        let window = &self.window;
        let board = &self.board;
        let offered = offered(&shot.entries, &self.order);
        let chat = shot.chat.is_some();
        window.set_conversation(shot.chat.as_ref());
        // Nothing kept from before, so nothing is still moving.
        window.render(&[], &[], &self.send);
        // The wibble's body, and its head where the pocket comes out.
        let size = self
            .creature
            .as_ref()
            .map_or(NSSize::new(110.0, 120.0), |(_, size)| *size);
        let body = NSRect::new(
            NSPoint::new(shot.feet.x - size.width / 2.0, shot.feet.y),
            size,
        );
        let head = NSPoint::new(shot.feet.x, shot.feet.y + size.height + 2.0);
        window.set_body(Some(body));
        let screen = shot.screen;
        let entries = &shot.entries;
        let picked = wibble::app::pocket::draw(
            window,
            &offered,
            &shot.pocket,
            chat,
            None,
            |w| w.grid_room_in(head, screen),
            |shown| {
                let mut panels: Vec<(&'static str, Panel)> = Vec::new();
                for (module, _) in shown {
                    let has = panels.iter().any(|(m, _)| m == module);
                    let panel = entries
                        .iter()
                        .find(|e| e.module == *module && e.panel.is_some())
                        .and_then(|e| e.panel.clone());
                    if let (false, Some(panel)) = (has, panel) {
                        panels.push((module, panel));
                    }
                }
                panels
            },
            |module, key| {
                entries
                    .iter()
                    .find(|e| e.module == module && e.card.key == key)
                    .map(|e| e.more.clone())
                    .unwrap_or_default()
            },
            &self.send,
        );
        window.present_at(head, screen);
        if shot.open
            && let Some(index) = picked.open
        {
            window.open_card(index);
            window.present_at(head, screen);
        }
        window.show_help(shot.help);
        if shot.focus {
            window.show_card_state(0, State::Focus);
        }
        window.pose_switches(shot.turn);
        // The board: the day's sky, the screen's size, the pocket where it
        // opened and the wibble under it.
        let palette = Palette::new(habitat::current(), 0, mode);
        board.setAppearance(mode.appearance().as_deref());
        window.set_appearance(mode.appearance().as_deref());
        if let Some(layer) = board.layer() {
            layer.setBackgroundColor(Some(&palette.sky(SkyPhase::Day)[1].cg()));
        }
        board.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), screen.size));
        let origin = window.panel().frame().origin;
        window.view().setFrameOrigin(origin);
        let whole = shot.crop == Crop::Whole;
        if let Some((view, _)) = &self.creature {
            view.setHidden(!whole);
            view.setFrame(body);
        }
        let case = find_case(window.view()).expect("the pocket's case");
        let (pebbles, footer) = parts(&case, board);
        // What the image keeps; the rest of the case hidden while it is
        // drawn, so nothing else shows in its margin.
        let kept: Vec<&Part> = match shot.crop {
            Crop::Whole => pebbles.iter().chain(&footer).collect(),
            Crop::Pebble(n) => vec![
                pebbles
                    .get(n)
                    .unwrap_or_else(|| panic!("{}: no pebble {n}", shot.id)),
            ],
            Crop::Footer => footer.iter().collect(),
        };
        let mut area = kept
            .iter()
            .fold(None, |area, (_, frame)| Some(union(area, *frame)))
            .expect("something drawn");
        if whole && self.creature.is_some() {
            area = union(Some(area), body);
        }
        // An opened card's sheet lies outside the case, over the pocket:
        // the whole window it opens in.
        if whole && shot.open {
            area = union(Some(area), window.view().frame());
        }
        let hidden: Vec<Retained<NSView>> = if whole {
            Vec::new()
        } else {
            case.subviews()
                .iter()
                .filter(|child| !child.isHidden())
                .filter(|child| kept.iter().all(|(view, _)| **view != **child))
                .collect()
        };
        for view in &hidden {
            view.setHidden(true);
        }
        let area = NSRect::new(
            NSPoint::new(
                (area.origin.x - MARGIN).floor(),
                (area.origin.y - MARGIN).floor(),
            ),
            NSSize::new(
                (area.size.width + 2.0 * MARGIN).ceil(),
                (area.size.height + 2.0 * MARGIN).ceil(),
            ),
        );
        board.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), area.size));
        window.view().setFrameOrigin(NSPoint::new(
            origin.x - area.origin.x,
            origin.y - area.origin.y,
        ));
        if let Some((view, _)) = &self.creature {
            view.setFrameOrigin(NSPoint::new(
                body.origin.x - area.origin.x,
                body.origin.y - area.origin.y,
            ));
        }
        let png = detail::png(board).expect("draw the pocket");
        for view in &hidden {
            view.setHidden(false);
        }
        let (width, height) = png_size(&png);
        let file = format!("{folder}/{name}.png");
        let path = format!("{}/{file}", self.dir);
        std::fs::write(&path, png).expect("write the image");
        println!("{path}");
        window.show_help(false);
        window.show_card_state(0, State::Default);
        window.pose_switches(None);
        window.escape();
        Written {
            file,
            width,
            height,
            cards: picked.shown.len(),
        }
    }
}

/// Every way the pocket is laid out.
fn layouts(kit: &Kit, french: bool) -> Vec<Shot> {
    // A Mac as the welcome's "Sidekick" leaves it: timer, keep awake,
    // battery, your Mac, note; with the calendar and the reminders allowed.
    let sidekick = || {
        kit.all(&[
            "timer",
            "keep_awake",
            "battery",
            "system",
            "note",
            "agenda",
            "reminders",
        ])
    };
    // "Everything": every helper on, the coding agents and the clipboard too.
    let everything = || {
        kit.all(&[
            "timer",
            "agenda",
            "reminders",
            "claude",
            "codex",
            "keep_awake",
            "battery",
            "system",
            "note",
            "network",
            "disk",
            "clipboard",
        ])
    };
    let talk = || conversation(french, false, false);
    let chat_in = |arrangement: Arrangement, grid: Grid| {
        pocket(|p| {
            p.arrangement = arrangement;
            p.grid = grid;
        })
    };
    let small_feet = NSPoint::new(320.0, 30.0);
    // Four cards in two columns, the chat's tile two by two on their right.
    let chat_beside = [
        ("timer/timer", (0, 0), Size::ONE),
        ("battery/battery", (1, 0), Size::ONE),
        ("note/note", (0, 1), Size::ONE),
        ("system/cpu", (1, 1), Size::ONE),
        ("chat", (2, 0), Size::BIG),
    ];
    let mut shots = vec![
        Shot::new("vide", "Poche vide", Pocket::default(), Vec::new()),
        Shot::new(
            "une-carte",
            "Une seule carte",
            Pocket::default(),
            kit.all(&["timer"]),
        ),
        Shot::new(
            "trois-cartes",
            "Trois cartes",
            Pocket::default(),
            kit.all(&["timer", "keep_awake", "note"]),
        ),
        Shot::new(
            "defaut",
            "La poche par défaut",
            Pocket::default(),
            kit.all(&["timer", "keep_awake", "battery", "system", "note"]),
        )
        .dark(),
        Shot::new(
            "premier-lancement",
            "La poche du premier lancement",
            Pocket::default(),
            kit.all(&["battery", "system", "timer", "note"]),
        )
        .dark(),
        Shot::new("minimal", "Poche Minimal", first("minimal"), sidekick()),
        Shot::new(
            "deux-par-trois",
            "Deux colonnes, trois rangées",
            pocket(|p| p.grid = Grid::any(2, 3)),
            sidekick(),
        ),
        Shot::new(
            "cinq-cartes",
            "Cinq cartes au plus",
            pocket(|p| {
                p.grid = Grid::any(2, 3);
                p.limit = Some(5);
            }),
            sidekick(),
        ),
        Shot::new("travail", "Poche Travail", first("work"), everything()),
        Shot::new(
            "trois-par-trois",
            "Trois colonnes, trois rangées",
            pocket(|p| p.grid = Grid::any(3, 3)),
            everything(),
        ),
        Shot::new(
            "quatre-par-trois",
            "La plus grande grille",
            pocket(|p| p.grid = Grid::any(4, 3)),
            everything(),
        )
        .dark(),
        Shot::new(
            "compacte",
            "Densité compacte",
            pocket(|p| {
                p.grid = Grid::any(4, 3);
                p.density = Density::Compact;
            }),
            everything(),
        ),
        Shot::new(
            "large-et-haute",
            "Une carte large, une haute",
            pocket(|p| {
                p.grid = Grid::any(3, 3);
                p.slots = vec![
                    slot("timer/timer", |s| s.size = Size::WIDE),
                    slot("agents/claude", |s| s.size = Size::TALL),
                    slot("agenda/agenda", |s| s.size = Size::WIDE),
                ];
            }),
            everything(),
        ),
        Shot::new(
            "allure",
            "Mots d’abord et couleurs",
            pocket(|p| {
                p.grid = Grid::any(3, 2);
                // Six cards chosen for six places: none kept for what
                // matters now, or it would take the last one.
                p.dynamic.on = false;
                p.slots = vec![
                    slot("agents/claude", |s| s.lead = Lead::Words),
                    slot("battery/battery", |s| s.tint = Tint::Moss),
                    slot("system/cpu", |s| {
                        s.lead = Lead::Words;
                        s.tint = Tint::Loop;
                    }),
                    slot("timer/timer", |s| s.tint = Tint::Soil),
                    slot("disk/disk", |s| {
                        s.tint = Tint::Accent;
                        s.icon = false;
                    }),
                    slot("network/network", |s| s.gauge = false),
                ];
            }),
            everything(),
        ),
        Shot::new(
            "sans-remplir",
            "Seulement les cartes choisies",
            pocket(|p| {
                p.grid = Grid::any(3, 3);
                p.fill = false;
                p.slots = vec![slot("note/note", |_| {}), slot("timer/timer", |_| {})];
            }),
            everything(),
        ),
        Shot::new(
            "ce-qui-compte",
            "La place pour ce qui compte",
            Pocket::default(),
            kit.all(&[
                "timer",
                "agenda",
                "reminders",
                "keep_awake",
                "battery",
                "system",
                "note",
                "disk_full",
            ]),
        ),
        Shot::new(
            "ce-qui-compte-place-1",
            "Ce qui compte, à la place 1",
            pocket(|p| p.dynamic.cell = Some(0)),
            kit.all(&[
                "timer",
                "agenda",
                "reminders",
                "keep_awake",
                "battery",
                "system",
                "note",
                "disk_full",
            ]),
        ),
        Shot::new(
            "ce-qui-compte-attend",
            "Ce qui compte attend une place",
            pocket(|p| {
                p.slots = vec![
                    slot("timer/timer", |_| {}),
                    slot("agenda/agenda", |_| {}),
                    slot("reminders/reminders", |_| {}),
                    slot("note/note", |_| {}),
                ];
            }),
            kit.all(&[
                "timer",
                "agenda",
                "reminders",
                "keep_awake",
                "battery",
                "system",
                "note",
                "disk_full",
            ]),
        ),
        Shot::new(
            "petit-ecran",
            "Sur un petit écran",
            pocket(|p| p.grid = Grid::any(4, 3)),
            everything(),
        )
        .on(SMALL_SCREEN, small_feet),
        Shot::new(
            "a-droite",
            "À droite de Wibble",
            pocket(|p| p.position = Position::Right),
            sidekick(),
        )
        .on(SCREEN, NSPoint::new(260.0, 40.0)),
        Shot::new(
            "champ-demander",
            "Le champ Demander",
            Pocket::default(),
            sidekick(),
        )
        .chat(talk())
        .dark(),
        Shot::new(
            "discussion-en-haut",
            "Discussion en haut",
            chat_in(Arrangement::ChatTop, Grid::any(3, 2)),
            sidekick(),
        )
        .chat(talk()),
        Shot::new(
            "discussion-au-milieu",
            "Discussion au milieu",
            chat_in(
                Arrangement::ChatCenter { cards: Sides::Both },
                Grid::any(2, 2),
            ),
            sidekick(),
        )
        .chat(talk())
        .dark(),
        Shot::new(
            "discussion-a-droite-colonne",
            "Une colonne, la discussion à droite",
            chat_in(
                Arrangement::ChatCenter { cards: Sides::Left },
                Grid::any(2, 2),
            ),
            sidekick(),
        )
        .chat(talk()),
        Shot::new(
            "discussion-a-gauche-colonne",
            "La discussion, une colonne à droite",
            chat_in(
                Arrangement::ChatCenter {
                    cards: Sides::Right,
                },
                Grid::any(2, 2),
            ),
            sidekick(),
        )
        .chat(talk()),
        Shot::new(
            "grille-puis-discussion",
            "Une grille, la discussion à droite",
            chat_in(Arrangement::CardsLeftChatRight, Grid::any(3, 2)),
            sidekick(),
        )
        .chat(talk()),
        Shot::new(
            "discussion-puis-grille",
            "La discussion, une grille à droite",
            chat_in(Arrangement::ChatLeftCardsRight, Grid::any(2, 2)),
            sidekick(),
        )
        .chat(talk()),
        Shot::new(
            "discussion-seule",
            "Discussion seule",
            chat_in(Arrangement::ChatOnly, Grid::any(2, 2)),
            sidekick(),
        )
        .chat(talk()),
        Shot::new(
            "discussion-question",
            "Une question en attente",
            chat_in(Arrangement::ChatTop, Grid::any(2, 2)),
            sidekick(),
        )
        .chat(conversation(french, true, false))
        .dark(),
        Shot::new(
            "discussion-compacte",
            "Discussion compacte",
            pocket(|p| {
                p.arrangement = Arrangement::ChatCenter { cards: Sides::Both };
                p.grid = Grid::any(2, 3);
                p.density = Density::Compact;
            }),
            sidekick(),
        )
        .chat(conversation(french, false, true)),
        Shot::new(
            "trou-libre",
            "Des trous, grille libre",
            placed(
                Grid::any(3, 2),
                GridMode::Free,
                &[
                    ("timer/timer", (0, 0), Size::ONE),
                    ("note/note", (2, 0), Size::ONE),
                    ("battery/battery", (1, 1), Size::ONE),
                ],
            ),
            sidekick(),
        )
        .dark(),
        Shot::new(
            "trou-fixe",
            "Des trous, grille fixe",
            placed(
                Grid::any(3, 3),
                GridMode::Fixed,
                &[
                    ("timer/timer", (0, 0), Size::ONE),
                    ("battery/battery", (2, 2), Size::ONE),
                ],
            ),
            sidekick(),
        )
        .dark(),
        Shot::new(
            "discussion-tuile",
            "La discussion, une tuile à droite des cartes",
            placed(Grid::any(4, 2), GridMode::Free, &chat_beside),
            sidekick(),
        )
        .chat(talk())
        .dark(),
        Shot::new(
            "discussion-haut",
            "La discussion en haut, trois par deux",
            placed(
                Grid::any(3, 3),
                GridMode::Free,
                &[
                    ("chat", (0, 0), Size::new(3, 2)),
                    ("timer/timer", (0, 2), Size::ONE),
                    ("battery/battery", (1, 2), Size::ONE),
                    ("note/note", (2, 2), Size::ONE),
                ],
            ),
            sidekick(),
        )
        .chat(talk()),
        Shot::new(
            "discussion-seule-tuile",
            "La discussion seule, une tuile",
            placed(
                Grid::any(2, 2),
                GridMode::Free,
                &[("chat", (0, 0), Size::BIG)],
            ),
            sidekick(),
        )
        .chat(talk()),
        Shot::new(
            "cerveau-eteint",
            "Cerveau éteint : les cartes reprennent sa place",
            placed(Grid::any(4, 2), GridMode::Free, &chat_beside),
            sidekick(),
        ),
        Shot::new(
            "grille-5x4",
            "Cinq colonnes, quatre rangées",
            {
                let mut pocket = placed(Grid::any(5, 4), GridMode::Free, &[]);
                wibble::module::pocket::place::fill_with_choices(&mut pocket.profiles[0]);
                pocket
            },
            everything(),
        )
        .on(BIG_SCREEN, NSPoint::new(860.0, 40.0)),
        Shot::new(
            "petit-ecran-positions",
            "Sur un petit écran, des cartes placées",
            placed(
                Grid::any(4, 3),
                GridMode::Free,
                &[
                    ("battery/battery", (0, 0), Size::ONE),
                    ("timer/timer", (3, 0), Size::ONE),
                    ("agenda/agenda", (1, 1), Size::WIDE),
                    ("system/cpu", (2, 2), Size::ONE),
                    ("note/note", (3, 2), Size::ONE),
                ],
            ),
            everything(),
        )
        .on(SMALL_SCREEN, small_feet),
        Shot::new(
            "grande-carte",
            "Une carte grande, deux par deux",
            placed(
                Grid::any(3, 2),
                GridMode::Free,
                &[
                    ("agents/claude", (0, 0), Size::BIG),
                    ("timer/timer", (2, 0), Size::ONE),
                    ("battery/battery", (2, 1), Size::ONE),
                ],
            ),
            everything(),
        )
        .dark(),
        Shot::new(
            "pleine-largeur",
            "Une carte sur toute la largeur",
            placed(
                Grid::any(4, 2),
                GridMode::Free,
                &[
                    ("system/cpu", (0, 0), Size::full(4)),
                    ("timer/timer", (0, 1), Size::ONE),
                    ("battery/battery", (1, 1), Size::ONE),
                    ("note/note", (2, 1), Size::ONE),
                    ("disk/disk", (3, 1), Size::ONE),
                ],
            ),
            everything(),
        )
        .dark(),
        Shot::new(
            "panneau-ouvert",
            "Un panneau ouvert",
            pocket(|p| p.open = CardId::parse("timer/timer")),
            {
                let mut entries = kit.all(&["keep_awake", "battery", "system", "note"]);
                entries.insert(0, kit.get("timer_running"));
                entries
            },
        )
        .dark(),
        Shot::new("touches", "Les touches", Pocket::default(), sidekick()),
    ];
    for shot in &mut shots {
        if shot.id == "panneau-ouvert" {
            shot.open = true;
        }
        if shot.id == "touches" {
            shot.help = true;
        }
    }
    shots
}

/// Every card, alone, in each of its states and looks; the chat, the Ask
/// field, the footer; every panel open in place.
fn cards(kit: &Kit, french: bool) -> Vec<Shot> {
    let mut shots = Vec::new();
    // Each card alone in the default pocket: one column wide.
    let alone: &[(&str, &str, &'static str, &str)] = &[
        ("minuteur", "timer", "timer", "Prêt"),
        ("minuteur-en-cours", "timer_running", "timer", "En cours"),
        ("minuteur-fini", "timer_done", "timer", "Terminé"),
        ("eveil", "keep_awake", "keep_awake", "Éteint"),
        ("eveil-allume", "keep_awake_on", "keep_awake", "Allumé"),
        ("note-vide", "note_empty", "note", "Vide"),
        ("note", "note", "note", "Écrite"),
        ("batterie", "battery", "battery", "Sur batterie"),
        (
            "batterie-en-charge",
            "battery_charging",
            "battery",
            "En charge",
        ),
        ("batterie-faible", "battery_low", "battery", "Faible"),
        ("mac", "system", "system", "Occupé"),
        ("mac-calme", "system_calm", "system", "Calme"),
        ("mac-chaud", "system_hot", "system", "Chaud"),
        ("agenda", "agenda", "agenda", "Prochain rendez-vous"),
        ("rappels", "reminders", "reminders", "À faire"),
        ("presse-papiers", "clipboard", "clipboard", "Des copies"),
        (
            "presse-papiers-vide",
            "clipboard_empty",
            "clipboard",
            "Vide",
        ),
        ("claude-code", "claude", "agents", "Ses limites"),
        (
            "claude-code-sans-limites",
            "claude_new",
            "agents",
            "Limites pas encore lues",
        ),
        ("codex", "codex", "agents", "Ses limites"),
        ("disque", "disk", "disk", "De la place"),
        ("disque-plein", "disk_full", "disk", "Presque plein"),
        ("reseau", "network", "network", "En ligne"),
        ("reseau-coupe", "network_offline", "network", "Hors ligne"),
    ];
    let dark = ["minuteur-en-cours", "eveil-allume", "batterie", "mac"];
    for &(id, entry, module, state) in alone {
        let e = kit.get(entry);
        let title = e.card.title.clone();
        let mut shot = Shot::new(id, &title, Pocket::default(), vec![e]).card(
            module,
            state,
            "one",
            Crop::Pebble(0),
        );
        shot.dark = dark.contains(&id);
        shots.push(shot);
    }
    // The keyboard on a card, and the keep awake card turning on.
    let mut held = Shot::new(
        "minuteur-clavier",
        &kit.get("timer").card.title,
        Pocket::default(),
        kit.all(&["timer"]),
    )
    .card("timer", "Choisie au clavier", "one", Crop::Pebble(0));
    held.focus = true;
    shots.push(held);
    for (id, t, state) in [
        (
            "eveil-bascule-debut",
            0.05,
            "En train de s’allumer, au début",
        ),
        ("eveil-bascule", 0.12, "En train de s’allumer"),
    ] {
        let mut turning = Shot::new(
            id,
            &kit.get("keep_awake_on").card.title,
            Pocket::default(),
            kit.all(&["keep_awake_on"]),
        )
        .card("keep_awake", state, "one", Crop::Pebble(0));
        turning.turn = Some(t);
        shots.push(turning);
    }
    // Its looks, from its slot, among others so its row is as tall as
    // theirs.
    let others = || kit.all(&["keep_awake", "battery", "system"]);
    let look = |id: &str,
                state: &str,
                card: &str,
                entry: &str,
                module: &'static str,
                change: &dyn Fn(&mut Slot),
                compact: bool| {
        let mut entries = vec![kit.get(entry)];
        entries.extend(others());
        let title = entries[0].card.title.clone();
        Shot::new(
            id,
            &title,
            pocket(|p| {
                let mut s = slot(card, |_| {});
                change(&mut s);
                p.slots = vec![s];
                if compact {
                    p.density = Density::Compact;
                }
            }),
            entries,
        )
        .card(module, state, "one", Crop::Pebble(0))
    };
    shots.push(look(
        "minuteur-mots",
        "Les mots d’abord",
        "timer/timer",
        "timer_running",
        "timer",
        &|s| s.lead = Lead::Words,
        false,
    ));
    for (tint, name, state) in [
        (Tint::Accent, "theme", "Couleur Thème"),
        (Tint::Loop, "boucle", "Couleur Boucle"),
        (Tint::Moss, "mousse", "Couleur Mousse"),
        (Tint::Soil, "terre", "Couleur Terre"),
    ] {
        shots.push(look(
            &format!("batterie-{name}"),
            state,
            "battery/battery",
            "battery",
            "battery",
            &move |s| s.tint = tint,
            false,
        ));
    }
    shots.push(look(
        "disque-sans-icone-ni-jauge",
        "Sans icône ni jauge",
        "disk/disk",
        "disk",
        "disk",
        &|s| {
            s.icon = false;
            s.gauge = false;
        },
        false,
    ));
    shots.push(look(
        "minuteur-compact",
        "Compact",
        "timer/timer",
        "timer",
        "timer",
        &|_| {},
        true,
    ));
    // Wide: across two columns.
    let wide = |id: &str, card: &str, entry: &str, module: &'static str| {
        let e = kit.get(entry);
        let title = e.card.title.clone();
        let mut entries = vec![e];
        entries.extend(others());
        Shot::new(
            id,
            &title,
            pocket(|p| p.slots = vec![slot(card, |s| s.size = Size::WIDE)]),
            entries,
        )
        .card(module, "Large", "wide", Crop::Pebble(0))
    };
    shots.push(wide(
        "minuteur-large",
        "timer/timer",
        "timer_running",
        "timer",
    ));
    shots.push(wide("agenda-large", "agenda/agenda", "agenda", "agenda"));
    // Tall: two rows, beside two cards of one.
    let tall = |id: &str, card: &str, entry: &str, module: &'static str| {
        let e = kit.get(entry);
        let title = e.card.title.clone();
        let mut entries = vec![e];
        entries.extend(kit.all(&["keep_awake", "battery"]));
        Shot::new(
            id,
            &title,
            pocket(|p| {
                p.fill = true;
                p.slots = vec![slot(card, |s| s.size = Size::TALL)];
            }),
            entries,
        )
        .card(module, "Haute", "tall", Crop::Pebble(0))
    };
    shots.push(tall(
        "claude-code-haute",
        "agents/claude",
        "claude",
        "agents",
    ));
    shots.push(tall("mac-haute", "system/cpu", "system", "system"));
    // Big, two by two beside two cards of one; across the whole width
    // over a row of four: each card with its module's blocks.
    let big: &[(&str, &str, &str, &'static str)] = &[
        ("minuteur", "timer/timer", "timer_done", "timer"),
        ("agenda", "agenda/agenda", "agenda", "agenda"),
        ("rappels", "reminders/reminders", "reminders", "reminders"),
        ("claude-code", "agents/claude", "claude", "agents"),
        ("codex", "agents/codex", "codex", "agents"),
        (
            "eveil",
            "keep_awake/keep_awake",
            "keep_awake_on",
            "keep_awake",
        ),
        ("batterie", "battery/battery", "battery", "battery"),
        ("mac", "system/cpu", "system", "system"),
        ("note", "note/note", "note", "note"),
        ("reseau", "network/network", "network", "network"),
        ("disque", "disk/disk", "disk", "disk"),
        (
            "presse-papiers",
            "clipboard/clipboard",
            "clipboard",
            "clipboard",
        ),
    ];
    for &(id, card, entry, module) in big {
        let e = kit.get(entry);
        let title = e.card.title.clone();
        let mut entries = vec![e.clone()];
        entries.extend(kit.all(&["keep_awake", "battery", "system"]));
        shots.push(
            Shot::new(
                &format!("{id}-grande"),
                &title,
                placed(
                    Grid::any(3, 2),
                    GridMode::Free,
                    &[
                        (card, (0, 0), Size::BIG),
                        ("choice", (2, 0), Size::ONE),
                        ("choice", (2, 1), Size::ONE),
                    ],
                ),
                entries,
            )
            .card(module, "Grande", "big", Crop::Pebble(0))
            .dark(),
        );
        let mut entries = vec![e];
        entries.extend(kit.all(&["timer", "keep_awake", "battery", "system", "note"]));
        shots.push(
            Shot::new(
                &format!("{id}-pleine"),
                &title,
                placed(
                    Grid::any(4, 2),
                    GridMode::Free,
                    &[
                        (card, (0, 0), Size::full(4)),
                        ("choice", (0, 1), Size::ONE),
                        ("choice", (1, 1), Size::ONE),
                        ("choice", (2, 1), Size::ONE),
                        ("choice", (3, 1), Size::ONE),
                    ],
                ),
                entries,
            )
            .card(module, "Pleine largeur", "full", Crop::Pebble(0))
            .dark(),
        );
    }
    // The chat, the Ask field, the footer.
    shots.push(
        Shot::new(
            "discussion",
            "Discussion",
            pocket(|p| p.arrangement = Arrangement::ChatOnly),
            Vec::new(),
        )
        .chat(conversation(french, false, false))
        .card(
            "brain",
            "La discussion dans la poche",
            "chat",
            Crop::Pebble(0),
        )
        .dark(),
    );
    shots.push(
        Shot::new(
            "discussion-reflechit",
            "Discussion",
            pocket(|p| p.arrangement = Arrangement::ChatOnly),
            Vec::new(),
        )
        .chat(conversation(french, false, true))
        .card("brain", "Wibble réfléchit", "chat", Crop::Pebble(0)),
    );
    shots.push(
        Shot::new(
            "discussion-question",
            "Discussion",
            pocket(|p| p.arrangement = Arrangement::ChatOnly),
            Vec::new(),
        )
        .chat(conversation(french, true, false))
        .card("brain", "Une question en attente", "chat", Crop::Pebble(0)),
    );
    shots.push(
        Shot::new(
            "champ-demander",
            "Champ Demander",
            Pocket::default(),
            kit.all(&["timer", "keep_awake"]),
        )
        .chat(conversation(french, false, false))
        .card(
            "brain",
            "Le champ au-dessus des cartes",
            "field",
            Crop::Pebble(0),
        ),
    );
    shots.push(
        Shot::new(
            "pied",
            "Se cacher, Tout voir",
            Pocket::default(),
            kit.all(&["timer", "keep_awake"]),
        )
        .card("", "Le pied de la poche", "footer", Crop::Footer)
        .dark(),
    );
    // Every panel, open in place from its card.
    let panels: [(&str, &str, &'static str, &str); 13] = [
        ("panneau-minuteur", "timer", "timer", "Prêt"),
        (
            "panneau-minuteur-en-cours",
            "timer_running",
            "timer",
            "En cours",
        ),
        ("panneau-note", "note", "note", "Écrite"),
        ("panneau-batterie", "battery", "battery", "Sur batterie"),
        ("panneau-mac", "system", "system", "Le moniteur"),
        (
            "panneau-mac-seul",
            "system_bare",
            "system",
            "Sans les disques ni le réseau",
        ),
        (
            "panneau-reseau",
            "network_sheet",
            "network",
            "Les deux flux",
        ),
        ("panneau-disque", "disk_sheet", "disk", "La barre"),
        ("panneau-agenda", "agenda", "agenda", "La journée"),
        ("panneau-rappels", "reminders", "reminders", "La liste"),
        ("panneau-etal", "shelf", "shelf", "L’étal"),
        (
            "panneau-presse-papiers",
            "clipboard",
            "clipboard",
            "L’historique",
        ),
        ("panneau-claude-code", "claude", "agents", "Ses limites"),
    ];
    for (id, entry, module, state) in panels {
        let e = kit.get(entry);
        let card = CardId::new(module, e.card.key);
        let title = e.card.title.clone();
        let mut entries = vec![e];
        entries.extend(kit.all(&["keep_awake", "battery", "system", "note"]));
        entries.dedup_by(|a, b| a.module == b.module);
        // Chosen first, so it shows whatever the others offer.
        let chosen = pocket(|p| {
            p.slots = vec![Slot::new(card.clone())];
            p.open = Some(card);
        });
        let mut shot =
            Shot::new(id, &title, chosen, entries).card(module, state, "panel", Crop::Whole);
        shot.open = true;
        shot.dark = [
            "panneau-mac",
            "panneau-mac-seul",
            "panneau-reseau",
            "panneau-agenda",
            "panneau-rappels",
            "panneau-etal",
        ]
        .contains(&id);
        shots.push(shot);
    }
    shots
}

fn main() {
    wibble::safe_boot::force();
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/pocket-atlas".into());
    for folder in ["layouts", "cards"] {
        std::fs::create_dir_all(format!("{dir}/{folder}")).expect("make the output folder");
    }
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
    if let Ok(kind) = std::env::var("WIBBLE_KIND") {
        habitat::set_current(&kind);
    }
    motion::force(Some(false));
    let english = std::env::var("WIBBLE_LANG").is_ok_and(|lang| lang == "en");
    let french = !english;
    let tr = tr(if french { Lang::Fr } else { Lang::En });
    let nothing: Rc<dyn Fn()> = Rc::new(|| {});
    let window = PocketWindow::new(
        mtm,
        &tr,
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
    // As the core gives it: "Hide" beside "See all".
    window.set_hide(nothing);
    window.restring(&tr);
    let board = NSView::initWithFrame(NSView::alloc(mtm), SCREEN);
    board.setWantsLayer(true);
    let creature = creature_view(mtm);
    if let Some((view, _)) = &creature {
        board.addSubview(view);
    }
    board.addSubview(window.view());
    let atlas = Atlas {
        window,
        board,
        creature,
        send: Rc::new(|_, _| {}),
        order: registry(),
        dir: dir.clone(),
    };
    let kit = kit(&tr, french);
    // Only the ids asked for, when some are.
    let only: Option<Vec<String>> = std::env::args()
        .nth(2)
        .map(|ids| ids.split(',').map(|id| id.trim().to_string()).collect());
    let mut index = serde_json::Map::new();
    for (folder, shots) in [
        ("layouts", layouts(&kit, french)),
        ("cards", cards(&kit, french)),
    ] {
        let mut list = Vec::new();
        let wanted = |shot: &&Shot| only.as_ref().is_none_or(|ids| ids.contains(&shot.id));
        for shot in shots.iter().filter(wanted) {
            let light = atlas.draw(shot, Mode::Light, folder, &shot.id);
            let dark = shot
                .dark
                .then(|| atlas.draw(shot, Mode::Dark, folder, &format!("{}-dark", shot.id)));
            let mut item = serde_json::json!({
                "id": shot.id,
                "file": light.file,
                "title": shot.title,
                "cards": light.cards,
                "width": light.width,
                "height": light.height,
            });
            if let Some(dark) = dark {
                item["dark_file"] = dark.file.into();
            }
            if !shot.size.is_empty() {
                item["module"] = shot.module.into();
                item["state"] = shot.state.clone().into();
                item["size"] = shot.size.into();
            }
            list.push(item);
        }
        index.insert(folder.to_string(), list.into());
    }
    let path = format!("{dir}/index.json");
    let text = serde_json::to_string_pretty(&index).expect("the index");
    std::fs::write(&path, text).expect("write the index");
    println!("{path}");
}
