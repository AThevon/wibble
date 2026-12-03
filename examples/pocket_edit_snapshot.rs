//! The pocket's edit mode, drawn offscreen in the real pocket window by
//! the core's own `app::pocket::draw`, from the modules' samples and
//! made-up readings (not this Mac's): its shiver as it begins, calm, a
//! card's settings in their bubble, the picker on a free cell and on the
//! crown's column (a sheet over the veiled pocket: open, on its way out
//! of its "+" and back in, with Reduce Motion), the grid's popover, an empty pocket, the chat with the
//! brain off (a ghost) and on (its tile), a small screen (no crown, the
//! bar saying what it holds), the nudge of a click elsewhere, Reduce
//! Motion, a card whose helper is off, the keys; a card lifted, dragged
//! over another's place (the others making room, the hollow where it
//! lands) and let go; a grip dragged to a wide and to a big span; a card
//! the keys took and moved; a pocket's name being written. In French,
//! light and dark, with the wibble under it.
//! `cargo run --example pocket_edit_snapshot -- <folder> [all | <start>]`
//! writes them in sRGB to `<folder>/` (target/pocket-edit-snapshots by
//! default): every state with `all` (or in the jelly's habitat), else the
//! calm pocket, a free cell's picker, a card's bubble, a card dragged and
//! a grip; only the states whose name begins with `<start>` ("ajout" for
//! the picker) when given.
//!
//! It runs as a safe boot: no watcher starts and nothing asks macOS for a
//! permission. `WIBBLE_KIND=caillou` (or `tiggy`, `melow`, `sprig`) draws
//! them in that kind's habitat.

#[path = "shared/pocket_kit.rs"]
mod kit;

use std::rc::Rc;
use std::time::Instant;

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSAppearanceCustomization, NSApplication, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use kit::*;
use wibble::i18n::Lang;
use wibble::module::pocket::Direction;
use wibble::module::pocket::{self, At, CardId, Grid, GridMode, Pocket, Profile, Size, Slot};
use wibble::module::{Conversation, Module, Panel, Section};
use wibble::modules::{self, testing::TestHost};
use wibble::ui::design::habitat;
use wibble::ui::design::motion;
use wibble::ui::design::palette::{Mode, Palette};
use wibble::ui::design::sky::SkyPhase;
use wibble::ui::detail;
use wibble::ui::pocket::edit::{EditData, EditHandlers, EditPose, Key, Target};
use wibble::ui::pocket::{PocketHandlers, PocketWindow};
use wibble::ui::pocket_editor::Offer;
use wibble::ui::settings_page::SendInput;

/// A 14-inch screen's visible frame.
const SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1512.0, 920.0));
/// A small screen: no room for the crown.
const SMALL_SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(760.0, 640.0));
/// A tiny screen: the grid held two by one, tiles off it.
const TINY_SCREEN: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(640.0, 500.0));
/// Where the wibble sits: its feet, the middle of its width.
const FEET: NSPoint = NSPoint::new(700.0, 40.0);
/// Kept round what is drawn, for the shadows.
const MARGIN: f64 = 22.0;

/// One image of the edit mode.
struct Shot {
    id: &'static str,
    pocket: Pocket,
    entries: Vec<Entry>,
    chat: Option<Conversation>,
    screen: NSRect,
    pose: Vec<EditPose>,
    reduced: bool,
    /// Typed in the picker's search.
    search: Option<&'static str>,
    /// The picker's sheet at a moment of its motion (open when a picker
    /// shows and nothing is said).
    sheet: Option<SheetAt>,
    /// Drawn in every habitat (else in the jelly's only, or with `all`).
    every_kind: bool,
}

impl Shot {
    fn new(id: &'static str, pocket: Pocket, entries: Vec<Entry>, pose: EditPose) -> Shot {
        Shot {
            id,
            pocket,
            entries,
            chat: None,
            screen: SCREEN,
            pose: vec![pose],
            reduced: false,
            search: None,
            sheet: None,
            every_kind: false,
        }
    }
}

/// The picker's sheet: open, or this many seconds out of its "+" or back
/// into it.
#[derive(Clone, Copy)]
enum SheetAt {
    Opening(f64),
    Closing(f64),
}

/// A pocket of one profile, its tiles at their places ("choice" for
/// Wibble's choice, "chat" for the chat), its grid free or fixed.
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
        profiles: vec![profile, Profile::first("work"), Profile::first("evening")],
        ..Pocket::default()
    }
}

/// `pocket` with its profile in use's Ask field `at` and kept or not.
fn asked(mut pocket: Pocket, at: pocket::AskAt, kept: bool) -> Pocket {
    let profile = pocket.in_use(None);
    pocket.profiles[profile].ask_at = at;
    pocket.profiles[profile].ask_field = kept;
    pocket
}

fn shots(kit: &Kit, french: bool) -> Vec<Shot> {
    let cards = kit.all(&[
        "timer_running",
        "agenda",
        "reminders",
        "claude",
        "battery",
        "keep_awake",
        "system",
        "note",
    ]);
    let work = || {
        placed(
            Grid::any(3, 2),
            GridMode::Free,
            &[
                ("timer/timer", (0, 0), Size::ONE),
                ("agenda/next", (1, 0), Size::WIDE),
                ("agents/claude", (0, 1), Size::ONE),
                ("choice", (1, 1), Size::ONE),
            ],
        )
    };
    let agenda_key = kit.get("agenda").card.key.id;
    let claude_key = kit.get("claude").card.key.id;
    let fix = |pocket: Pocket| {
        // The kit's own keys for the agenda and Claude Code.
        let mut pocket = pocket;
        for profile in &mut pocket.profiles {
            for slot in &mut profile.slots {
                match slot.card.as_str() {
                    "agenda/next" => {
                        slot.card =
                            CardId::new("agenda", wibble::module::ControlKey::new(agenda_key))
                    }
                    "agents/claude" => {
                        slot.card =
                            CardId::new("agents", wibble::module::ControlKey::new(claude_key))
                    }
                    _ => {}
                }
            }
        }
        pocket
    };
    let with_chat = || {
        fix(placed(
            Grid::any(4, 2),
            GridMode::Free,
            &[
                ("timer/timer", (0, 0), Size::ONE),
                ("battery/battery", (1, 0), Size::ONE),
                ("agenda/next", (0, 1), Size::WIDE),
                ("chat", (2, 0), Size::BIG),
            ],
        ))
    };
    let talk = conversation(french, false, false);
    let mut out = vec![
        Shot::new(
            "entree-t0",
            fix(work()),
            cards.clone(),
            EditPose::Shiver(0.0),
        ),
        Shot::new(
            "entree-t01",
            fix(work()),
            cards.clone(),
            EditPose::Shiver(0.08),
        ),
        Shot::new(
            "entree-t02",
            fix(work()),
            cards.clone(),
            EditPose::Shiver(0.16),
        ),
        Shot::new(
            "entree-t04",
            fix(work()),
            cards.clone(),
            EditPose::Shiver(0.4),
        ),
        Shot {
            every_kind: true,
            ..Shot::new("calme", fix(work()), cards.clone(), EditPose::Calm)
        },
        Shot {
            every_kind: true,
            ..Shot::new(
                "selection-bulle",
                fix(work()),
                cards.clone(),
                EditPose::Bubble(0),
            )
        },
        Shot::new(
            "bulle-choix",
            fix(work()),
            cards.clone(),
            EditPose::Bubble(3),
        ),
        Shot {
            every_kind: true,
            ..Shot::new(
                "ajout-case",
                fix(work()),
                cards.clone(),
                EditPose::Picker(Target::Cell(At::new(2, 1))),
            )
        },
        Shot {
            search: Some("bat"),
            ..Shot::new(
                "ajout-recherche",
                fix(work()),
                cards.clone(),
                EditPose::Picker(Target::Cell(At::new(2, 1))),
            )
        },
        // Out of its "+" and back in: the veil coming over the pocket,
        // the sheet fading in as it leaves the "+" and out as it lands.
        Shot {
            sheet: Some(SheetAt::Opening(0.04)),
            ..Shot::new(
                "ajout-ouverture-004",
                fix(work()),
                cards.clone(),
                EditPose::Picker(Target::Cell(At::new(2, 1))),
            )
        },
        Shot {
            sheet: Some(SheetAt::Opening(0.1)),
            ..Shot::new(
                "ajout-ouverture-010",
                fix(work()),
                cards.clone(),
                EditPose::Picker(Target::Cell(At::new(2, 1))),
            )
        },
        Shot {
            sheet: Some(SheetAt::Opening(0.2)),
            ..Shot::new(
                "ajout-ouverture-020",
                fix(work()),
                cards.clone(),
                EditPose::Picker(Target::Cell(At::new(2, 1))),
            )
        },
        Shot {
            sheet: Some(SheetAt::Closing(0.08)),
            ..Shot::new(
                "ajout-fermeture-008",
                fix(work()),
                cards.clone(),
                EditPose::Picker(Target::Cell(At::new(2, 1))),
            )
        },
        Shot {
            sheet: Some(SheetAt::Closing(0.18)),
            ..Shot::new(
                "ajout-fermeture-018",
                fix(work()),
                cards.clone(),
                EditPose::Picker(Target::Cell(At::new(2, 1))),
            )
        },
        // Reduce Motion: the veil, then the sheet fading in in place.
        Shot {
            reduced: true,
            sheet: Some(SheetAt::Opening(0.03)),
            ..Shot::new(
                "ajout-reduce-motion-voile",
                fix(work()),
                cards.clone(),
                EditPose::Picker(Target::Cell(At::new(2, 1))),
            )
        },
        Shot {
            reduced: true,
            sheet: Some(SheetAt::Opening(0.09)),
            ..Shot::new(
                "ajout-reduce-motion-feuille",
                fix(work()),
                cards.clone(),
                EditPose::Picker(Target::Cell(At::new(2, 1))),
            )
        },
        Shot {
            screen: SMALL_SCREEN,
            ..Shot::new(
                "ajout-petit-ecran",
                fix(work()),
                cards.clone(),
                EditPose::Picker(Target::Cell(At::new(2, 1))),
            )
        },
        Shot::new(
            "ajout-couronne",
            fix(work()),
            cards.clone(),
            EditPose::Picker(Target::Right(0)),
        ),
        Shot::new(
            "ajout-couronne-haut",
            fix(work()),
            cards.clone(),
            EditPose::Picker(Target::Top(1)),
        ),
        Shot::new("grille", fix(work()), cards.clone(), EditPose::Grid),
        Shot::new(
            "vide",
            placed(Grid::any(2, 2), GridMode::Free, &[]),
            cards.clone(),
            EditPose::Calm,
        ),
        Shot::new("cerveau-eteint", with_chat(), cards.clone(), EditPose::Calm),
        Shot {
            chat: Some(talk.clone()),
            ..Shot::new("chat-tuile", with_chat(), cards.clone(), EditPose::Calm)
        },
        // The Ask field among the tiles: under the cards (its default),
        // over them, its bubble, without the brain, taken out (the picker
        // offers it back).
        Shot {
            chat: Some(talk.clone()),
            ..Shot::new("champ-bas", fix(work()), cards.clone(), EditPose::Calm)
        },
        Shot {
            chat: Some(talk.clone()),
            ..Shot::new(
                "champ-haut",
                asked(fix(work()), pocket::AskAt::Top, true),
                cards.clone(),
                EditPose::Calm,
            )
        },
        Shot {
            chat: Some(talk.clone()),
            ..Shot::new(
                "champ-bulle",
                fix(work()),
                cards.clone(),
                EditPose::Bubble(wibble::ui::pocket::edit::FIELD),
            )
        },
        // The conversation's sizes: from the line, from the chat's tile.
        Shot {
            chat: Some(talk.clone()),
            ..Shot::new(
                "taille-depuis-ligne",
                fix(work()),
                cards.clone(),
                EditPose::BubblePage(
                    wibble::ui::pocket::edit::FIELD,
                    wibble::ui::pocket::edit::bubble::Page::Size,
                ),
            )
        },
        Shot {
            chat: Some(talk.clone()),
            ..Shot::new(
                "taille-depuis-tuile",
                with_chat(),
                cards.clone(),
                EditPose::BubblePage(3, wibble::ui::pocket::edit::bubble::Page::Size),
            )
        },
        Shot::new(
            "taille-carte",
            fix(work()),
            cards.clone(),
            EditPose::BubblePage(0, wibble::ui::pocket::edit::bubble::Page::Size),
        ),
        Shot::new(
            "champ-sans-cerveau",
            fix(work()),
            cards.clone(),
            EditPose::Bubble(wibble::ui::pocket::edit::FIELD),
        ),
        Shot {
            chat: Some(talk.clone()),
            ..Shot::new(
                "champ-retire",
                asked(fix(work()), pocket::AskAt::Bottom, false),
                cards.clone(),
                EditPose::Picker(Target::Cell(At::new(2, 1))),
            )
        },
        Shot {
            screen: SMALL_SCREEN,
            ..Shot::new("petit-ecran", fix(work()), cards.clone(), EditPose::Calm)
        },
        Shot::new("rebond", fix(work()), cards.clone(), EditPose::Nudge(0.12)),
        Shot {
            reduced: true,
            ..Shot::new("reduce-motion", fix(work()), cards.clone(), EditPose::Calm)
        },
        Shot {
            reduced: true,
            ..Shot::new(
                "reduce-motion-rebond",
                fix(work()),
                cards.clone(),
                EditPose::Nudge(0.1),
            )
        },
        Shot::new(
            "fantome",
            placed(
                Grid::any(3, 2),
                GridMode::Fixed,
                &[
                    ("timer/timer", (0, 0), Size::ONE),
                    ("music/music", (1, 0), Size::ONE),
                    ("battery/battery", (2, 0), Size::TALL),
                    ("note/note", (0, 1), Size::ONE),
                ],
            ),
            cards.clone(),
            EditPose::Calm,
        ),
        Shot::new("touches", fix(work()), cards.clone(), EditPose::Help),
        Shot::new(
            "glisse-levee",
            fix(work()),
            cards.clone(),
            EditPose::Lift(0),
        ),
        Shot {
            every_kind: true,
            ..Shot::new(
                "glisse-milieu",
                fix(work()),
                cards.clone(),
                EditPose::DragTo {
                    slot: 0,
                    at: At::new(1, 1),
                },
            )
        },
        Shot {
            pose: vec![
                EditPose::DragTo {
                    slot: 0,
                    at: At::new(1, 1),
                },
                EditPose::Drop,
            ],
            ..Shot::new("glisse-posee", fix(work()), cards.clone(), EditPose::Calm)
        },
        Shot {
            every_kind: true,
            ..Shot::new(
                "taille-poignee",
                fix(work()),
                cards.clone(),
                EditPose::Grip {
                    slot: 2,
                    size: Size::WIDE,
                },
            )
        },
        Shot::new(
            "taille-grande",
            fix(work()),
            cards.clone(),
            EditPose::Grip {
                slot: 0,
                size: Size::BIG,
            },
        ),
        Shot::new(
            "clavier-prise",
            fix(work()),
            cards.clone(),
            EditPose::Keys(1, &[Key::Space, Key::Arrow(Direction::Down)]),
        ),
        Shot::new("clavier-aide", fix(work()), cards.clone(), EditPose::Help),
        Shot::new("renommer", fix(work()), cards.clone(), EditPose::Rename(0)),
        Shot::new(
            "poche-defaut",
            Pocket::default(),
            cards.clone(),
            EditPose::Calm,
        ),
    ];
    // A screen holding less than the grid: what it has no room for said
    // in the bar.
    out.push(Shot {
        screen: TINY_SCREEN,
        every_kind: true,
        ..Shot::new("tiny-calme", fix(work()), cards.clone(), EditPose::Calm)
    });
    out.push(Shot {
        screen: SMALL_SCREEN,
        ..Shot::new(
            "petit-bulle",
            fix(work()),
            cards.clone(),
            EditPose::Bubble(1),
        )
    });
    // One row of two: a bubble and the picker beside what they are about.
    let mini = |tiles: &[(&str, (u8, u8), Size)]| placed(Grid::any(2, 1), GridMode::Free, tiles);
    out.push(Shot {
        every_kind: true,
        ..Shot::new(
            "mini-bulle",
            mini(&[
                ("timer/timer", (0, 0), Size::ONE),
                ("battery/battery", (1, 0), Size::ONE),
            ]),
            cards.clone(),
            EditPose::Bubble(0),
        )
    });
    out.push(Shot::new(
        "ajout-mini",
        mini(&[("timer/timer", (0, 0), Size::ONE)]),
        cards.clone(),
        EditPose::Picker(Target::Cell(At::new(1, 0))),
    ));
    // An empty pocket started from its "2 x 2": Wibble's choice in each
    // cell.
    let mut started = placed(Grid::any(2, 2), GridMode::Free, &[]);
    pocket::PocketEdit::Template(0, "2x2").apply(&mut started);
    out.push(Shot::new(
        "vide-modele",
        started,
        cards.clone(),
        EditPose::Calm,
    ));
    // The keys on the crown's "+" over the first row.
    out.push(Shot::new(
        "clavier-couronne",
        fix(work()),
        cards.clone(),
        EditPose::Keys(0, &[Key::Arrow(Direction::Up)]),
    ));
    // The grid's popover over a pocket with the chat, the brain on.
    out.push(Shot {
        chat: Some(talk),
        ..Shot::new("grille-discussion", with_chat(), cards, EditPose::Grid)
    });
    out
}

/// The modules started on test hosts, for their names, catalogues and
/// settings (nothing asks the Mac).
struct Modules {
    modules: Vec<Box<dyn Module>>,
    _hosts: Vec<TestHost>,
}

impl Modules {
    fn new(french: bool) -> Modules {
        let mut modules = modules::all();
        let mut hosts: Vec<TestHost> = modules
            .iter()
            .map(|m| {
                let host = TestHost::new(m.id());
                if french { host.french() } else { host }
            })
            .collect();
        let now = Instant::now();
        for (module, host) in modules.iter_mut().zip(&mut hosts) {
            module.start(host);
            module.poll(host, now);
        }
        Modules {
            modules,
            _hosts: hosts,
        }
    }
}

/// What the edit mode draws from, as the core gathers it.
fn edit_data(
    modules: &Modules,
    tr: &wibble::i18n::Tr,
    shot: &Shot,
    offered: &[(&'static str, Vec<wibble::module::Card>)],
    picked: &wibble::app::pocket::Picked,
    on: &[&'static str],
) -> EditData {
    let sections: Vec<Vec<Section>> = modules.modules.iter().map(|m| m.settings(tr)).collect();
    let catalogues: Vec<_> = modules
        .modules
        .iter()
        .map(|m| (m.id(), m.name(tr), m.catalogue(tr), on.contains(&m.id())))
        .filter(|(_, _, catalogue, _)| !catalogue.is_empty())
        .collect();
    let pocket = shot.pocket.clone();
    let profile = pocket.in_use(None);
    let available = pocket::available(&catalogues, &pocket.profiles[profile]);
    let offers = offered
        .iter()
        .flat_map(|(module, cards)| {
            cards.iter().map(move |card| Offer {
                card: CardId::new(module, card.key),
                title: card.title.clone(),
                reading: card.reading.clone(),
                urgency: card.urgency,
            })
        })
        .collect();
    let tile = |sections: &[Section]| sections.iter().find_map(|s| s.tile.clone());
    let mut data = EditData {
        names: pocket.profiles.iter().map(|p| p.name(tr)).collect(),
        pocket,
        profile,
        solved: picked.solved.clone(),
        room: picked.room,
        brain: shot.chat.is_some(),
        offers,
        available,
        shelves: modules
            .modules
            .iter()
            .zip(&sections)
            .filter_map(|(m, s)| Some((m.id(), tile(s)?.shelf)))
            .collect(),
        icons: modules
            .modules
            .iter()
            .map(|m| (m.id(), wibble::app::pocket::icon_of(m.id())))
            .collect(),
        permissions: modules
            .modules
            .iter()
            .zip(&sections)
            .filter_map(|(m, s)| Some((m.id(), tile(s)?.permission?)))
            .collect(),
        switches: modules
            .modules
            .iter()
            .zip(&sections)
            .filter_map(|(m, s)| Some((m.id(), s.iter().find_map(Section::main_switch)?.0)))
            .collect(),
        fitted: None,
    };
    data.refit();
    data
}

struct Studio {
    window: PocketWindow,
    board: Retained<NSView>,
    creature: Option<(Retained<NSView>, NSSize)>,
    send: SendInput,
    order: Vec<&'static str>,
    dir: String,
    modules: Modules,
    tr: wibble::i18n::Tr,
}

impl Studio {
    fn draw(&self, shot: &Shot, mode: Mode, name: &str) {
        let window = &self.window;
        let board = &self.board;
        motion::force(Some(shot.reduced));
        let offered = offered(&shot.entries, &self.order);
        let on: Vec<&'static str> = shot.entries.iter().map(|e| e.module).collect();
        let chat = shot.chat.is_some();
        window.set_conversation(shot.chat.as_ref());
        window.render(&[], &[], &self.send);
        let size = self
            .creature
            .as_ref()
            .map_or(NSSize::new(110.0, 120.0), |(_, size)| *size);
        let body = NSRect::new(NSPoint::new(FEET.x - size.width / 2.0, FEET.y), size);
        let head = NSPoint::new(FEET.x, FEET.y + size.height + 2.0);
        window.set_body(Some(body));
        let nothing: Rc<dyn Fn()> = Rc::new(|| {});
        let handlers = EditHandlers {
            edit: Rc::new(|_| {}),
            done: nothing,
            settings_of: Rc::new(|_| {}),
            input: Rc::new(|_, _| {}),
        };
        let start = EditData {
            pocket: shot.pocket.clone(),
            room: Grid::MOST,
            ..EditData::default()
        };
        window.begin_edit(start, handlers);
        let screen = shot.screen;
        let entries = &shot.entries;
        let draw = |window: &PocketWindow| {
            wibble::app::pocket::draw(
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
            )
        };
        let picked = draw(window);
        window.update_edit(edit_data(
            &self.modules,
            &self.tr,
            shot,
            &offered,
            &picked,
            &on,
        ));
        window.present_at(head, screen);
        for pose in &shot.pose {
            window.pose_edit(*pose);
        }
        if let Some(text) = shot.search {
            window.type_edit_search(text);
        }
        window.present_at(head, screen);
        // The board: the day's sky, the screen, the pocket and the wibble.
        let palette = Palette::new(habitat::current(), 0, mode);
        board.setAppearance(mode.appearance().as_deref());
        window.set_appearance(mode.appearance().as_deref());
        if let Some(layer) = board.layer() {
            layer.setBackgroundColor(Some(&palette.sky(SkyPhase::Day)[1].cg()));
        }
        board.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), screen.size));
        let origin = window.panel().frame().origin;
        window.view().setFrameOrigin(origin);
        if let Some((view, _)) = &self.creature {
            view.setFrame(body);
        }
        let case = find_case(window.view()).expect("the pocket's case");
        let mut area = frame_in(&case, board);
        if self.creature.is_some() {
            area = union(Some(area), body);
        }
        // The picker's sheet floats over the pocket, out of its case: the
        // whole window it opens in.
        let picker = shot
            .pose
            .iter()
            .any(|pose| matches!(pose, EditPose::Picker(_)));
        if picker {
            area = union(Some(area), window.view().frame());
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
        // Drawn once first: AppKit sets the new views' layers as they
        // stand the first time it draws them, which would undo a pose.
        let _ = detail::png(board);
        // Its motion posed last: a layout puts the tiles back at rest.
        for pose in &shot.pose {
            window.pose_edit(*pose);
        }
        if picker {
            match shot.sheet {
                Some(SheetAt::Opening(t)) => window.pose_panel(Some(t)),
                Some(SheetAt::Closing(t)) => window.pose_panel_closing(t),
                None => window.pose_panel(None),
            }
        }
        let png = detail::png(board).expect("draw the pocket");
        let path = format!("{}/{name}.png", self.dir);
        std::fs::write(&path, png).expect("write the image");
        println!("{path}");
        window.pose_edit(EditPose::Calm);
        window.end_edit();
        motion::force(Some(false));
    }
}

fn main() {
    wibble::safe_boot::force();
    let mut args = std::env::args().skip(1);
    let dir = args
        .next()
        .unwrap_or_else(|| "target/pocket-edit-snapshots".into());
    let only = args.next();
    let all = only.as_deref() == Some("all");
    let start = only.filter(|a| a != "all");
    std::fs::create_dir_all(&dir).expect("make the output folder");
    let mtm = MainThreadMarker::new().expect("run on the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    if let Err(error) = wibble::ui::design::start(mtm) {
        eprintln!("{error}");
    }
    let kind = std::env::var("WIBBLE_KIND").unwrap_or_else(|_| "jelly".into());
    habitat::set_current(&kind);
    let jelly = kind == "jelly";
    motion::force(Some(false));
    let french = true;
    let tr = tr(Lang::Fr);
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
    window.set_hide(nothing);
    window.restring(&tr);
    let board = NSView::initWithFrame(NSView::alloc(mtm), SCREEN);
    board.setWantsLayer(true);
    let creature = creature_view(mtm);
    if let Some((view, _)) = &creature {
        board.addSubview(view);
    }
    board.addSubview(window.view());
    let studio = Studio {
        window,
        board,
        creature,
        send: Rc::new(|_, _| {}),
        order: registry(),
        dir,
        modules: Modules::new(french),
        tr: kit::tr(Lang::Fr),
    };
    let kit = kit(&tr, french);
    for shot in shots(&kit, french) {
        if !(all || jelly || shot.every_kind) {
            continue;
        }
        if start
            .as_deref()
            .is_some_and(|start| !shot.id.starts_with(start))
        {
            continue;
        }
        for mode in Mode::ALL {
            let name = match mode {
                Mode::Light => format!("{kind}-{}", shot.id),
                Mode::Dark => format!("{kind}-{}-dark", shot.id),
            };
            studio.draw(&shot, mode, &name);
        }
    }
}
