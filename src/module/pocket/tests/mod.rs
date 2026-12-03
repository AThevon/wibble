use super::*;
use crate::i18n::Lang;

mod edits;
mod geometry;
mod legacy;
mod migration;
mod sessions;
mod solving;

fn id(text: &str) -> CardId {
    CardId::parse(text).expect("an id")
}

fn ids(texts: &[&str]) -> Vec<CardId> {
    texts.iter().map(|text| id(text)).collect()
}

/// Each card offered with its urgency, in pocket order.
fn offers<'a>(cards: &'a [CardId], urgency: &[u8]) -> Vec<Offered<'a>> {
    cards
        .iter()
        .enumerate()
        .map(|(i, card)| Offered {
            card,
            urgency: urgency.get(i).copied().unwrap_or(0),
        })
        .collect()
}

/// "card@column,row" of each card shown.
fn places(solved: &Solved) -> Vec<String> {
    solved
        .placed
        .iter()
        .map(|p| format!("{}@{},{}", p.card.as_str(), p.column, p.row))
        .collect()
}

/// A tile at a place: "a/a" a card, "chat", "choice", "urgent" (the
/// choice for what matters now), "only" (the one showing only that).
fn tile(name: &str, column: u8, row: u8, size: Size) -> Slot {
    let card = match name {
        "chat" => CardId::chat(),
        "choice" | "urgent" | "only" => CardId::choice(usize::from(column) * 10 + usize::from(row)),
        card => id(card),
    };
    Slot {
        urgent: matches!(name, "urgent" | "only"),
        only_urgent: name == "only",
        ..Slot::at(card, At::new(column, row), size)
    }
}

/// A free profile `columns` by `rows` holding `slots`.
fn holding(columns: u8, rows: u8, slots: Vec<Slot>) -> Profile {
    Profile {
        grid: Grid::any(columns, rows),
        slots,
        ..Profile::default()
    }
}

/// The pocket as it came before its plain tiles "Wibble's choice" were
/// made cards (an older Wibble's), in today's shape: three of them and
/// the one for what matters now.
pub(super) fn of_choices() -> Pocket {
    let mut pocket = Pocket::default();
    pocket.profiles[0] = Profile {
        v: Profile::VERSION,
        ..Profile::first_then("everyday")
    };
    pocket
}

fn tr(lang: Lang) -> Tr {
    Tr::new(lang, &[&crate::i18n::core::STRINGS])
}

const ROOMY: Grid = Grid::any(9, 9);

fn drawn() -> How {
    How {
        brain: false,
        editing: false,
    }
}

#[test]
fn the_default_pocket_holds_cards_the_user_can_name_and_what_matters_now() {
    let pocket = Pocket::default();
    let names: Vec<&str> = pocket.profiles.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(names, ["everyday", "work", "evening", "minimal"]);
    assert_eq!(pocket.active, "everyday");
    let everyday = pocket.profile(None);
    assert_eq!(everyday.grid, Grid::any(2, 2));
    assert_eq!(everyday.mode, GridMode::Free);
    assert_eq!(everyday.position, Position::Above);
    assert_eq!(everyday.v, Profile::VERSION);
    assert!(everyday.ask_field);
    // The essentials, the last cell kept for what matters now.
    let tiles: Vec<(&str, Option<At>, bool)> = everyday
        .slots
        .iter()
        .map(|s| (s.card.as_str(), s.at, s.urgent))
        .collect();
    assert_eq!(
        tiles,
        [
            ("battery/battery", Some(At::new(0, 0)), false),
            ("timer/timer", Some(At::new(1, 0)), false),
            ("note/note", Some(At::new(0, 1)), false),
            ("pocket/choice", Some(At::new(1, 1)), true),
        ]
    );
    // No pocket starts with a plain tile "Wibble's choice".
    for profile in &pocket.profiles {
        assert!(
            profile
                .slots
                .iter()
                .all(|s| s.tile() != Tile::Choice || s.urgent),
            "{}",
            profile.id
        );
        assert_eq!(profile.slots.iter().filter(|s| s.urgent).count(), 1);
    }
    assert_eq!((everyday.urgency, everyday.open.as_ref()), (1, None));
    assert!(!pocket.follow_focus);
    assert!(pocket.shortcut.on);
    assert_eq!(pocket.shortcut.keys.code(), "control+option+space");
    assert!(!pocket.unpinned());
    // Settings from before profiles, at their defaults: the pocket it had
    // then, its tiles made cards once the helpers on are known.
    let migrated = Pocket::migrated(4, true);
    assert_eq!(migrated.profiles[0], Profile::first_then("everyday"));
    assert!(migrated.unpinned());
}

#[test]
fn the_pocket_is_saved_with_places_and_read_back_whole() {
    let mut pocket = of_choices();
    let edits = [
        PocketEdit::Grid(0, Grid::any(3, 3)),
        PocketEdit::Density(0, Density::Compact),
        PocketEdit::Position(0, Position::Auto),
        PocketEdit::Put {
            profile: 0,
            card: id("battery/battery"),
            at: At::new(0, 2),
            grow: place::Grow::None,
            room: ROOMY,
        },
        PocketEdit::SizeOf {
            profile: 0,
            slot: 4,
            size: Size::WIDE,
            room: ROOMY,
        },
        PocketEdit::TintOf {
            profile: 0,
            slot: 4,
            tint: Tint::Moss,
        },
        PocketEdit::Put {
            profile: 0,
            card: CardId::chat(),
            at: At::new(2, 1),
            grow: place::Grow::Right,
            room: ROOMY,
        },
        PocketEdit::GridMode(0, GridMode::Fixed),
        PocketEdit::Open(0, Some(id("battery/battery"))),
        PocketEdit::FollowFocus(true),
        PocketEdit::ShortcutKeys(Keys::from_code("ctrl+cmd+shift+k").unwrap()),
    ];
    for edit in &edits {
        assert!(edit.apply(&mut pocket), "{edit:?}");
    }
    let json = serde_json::to_value(&pocket).unwrap();
    let everyday = &json["profiles"][0];
    assert_eq!(everyday["v"], 3);
    assert_eq!(everyday["mode"], "fixed");
    assert_eq!(everyday["slots"][4]["card"], "battery/battery");
    assert_eq!(everyday["slots"][4]["at"], "0,2");
    assert_eq!(everyday["slots"][4]["size"], "2x1");
    assert_eq!(everyday["slots"][3]["urgent"], true);
    assert!(everyday["slots"][0].get("urgent").is_none(), "only when on");
    // The old fields are not saved.
    for old in ["arrangement", "fill", "limit", "dynamic"] {
        assert!(everyday.get(old).is_none(), "{old}");
    }
    assert_eq!(json["shortcut"]["keys"], "control+shift+command+k");
    let back: Pocket = serde_json::from_value(json).unwrap();
    assert_eq!(back, pocket);
}

#[test]
fn what_cannot_be_read_falls_back_alone() {
    let json = serde_json::json!({
        "profiles": [
            {"id": "everyday", "v": 2, "mode": "spiral", "grid": "9x9", "density": 3,
             "slots": [
                {"card": "battery/battery", "at": "0,0", "size": "huge"},
                {"card": "battery/battery", "at": "1,0"},
                {"card": "note/note", "at": {"column": 1, "row": 0}},
                {"card": "timer/timer", "at": "nowhere"},
                {"card": "pocket/choice", "at": "0,1", "urgent": true, "only_urgent": true},
                {"card": "pocket/choice#1", "at": "1,1", "urgent": true},
                {"card": "pocket/chat", "at": "2,0", "size": "1x1"},
                {"card": "pocket/chat", "at": "3,0"}
             ],
             "urgency": 0},
            "not a profile",
            {"id": "everyday", "v": 2, "grid": "3x2"},
            {"id": "mine", "v": 2, "name": " Mine ", "grid": "1x0", "focus": ["", " Work "]}
        ],
        "active": "gone",
        "shortcut": {"on": false, "keys": "space"}
    });
    let pocket: Pocket = serde_json::from_value(json).unwrap();
    // The bad profile and the second "everyday" are left out.
    let names: Vec<&str> = pocket.profiles.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(names, ["everyday", "mine"]);
    let everyday = &pocket.profiles[0];
    assert_eq!(everyday.mode, GridMode::Free);
    // Out of range: kept to what may be chosen.
    assert_eq!(everyday.grid, Grid::any(5, 4));
    assert_eq!(everyday.density, Density::Comfortable);
    let cards: Vec<(&str, Option<At>, Size)> = everyday
        .slots
        .iter()
        .map(|s| (s.card.as_str(), s.at, s.size))
        .collect();
    // No card twice (one chat), a cell read either way or none, a size
    // unknown one cell, the chat two by two at least.
    assert_eq!(
        cards,
        [
            ("battery/battery", Some(At::new(0, 0)), Size::ONE),
            ("note/note", Some(At::new(1, 0)), Size::ONE),
            ("timer/timer", None, Size::ONE),
            ("pocket/choice", Some(At::new(0, 1)), Size::ONE),
            ("pocket/choice#1", Some(At::new(1, 1)), Size::ONE),
            ("pocket/chat", Some(At::new(2, 0)), Size::BIG),
        ]
    );
    // One tile for what matters now: the first.
    let urgent: Vec<bool> = everyday.slots.iter().map(|s| s.urgent).collect();
    assert_eq!(urgent, [false, false, false, true, false, false]);
    assert!(everyday.slots[3].only_urgent);
    assert_eq!(everyday.urgency, 1);
    let mine = &pocket.profiles[1];
    assert_eq!(mine.grid, Grid::any(1, 1));
    assert_eq!(mine.focus, ["Work"]);
    assert_eq!(mine.name(&tr(Lang::En)), "Mine");
    // A tile without a cell takes the first free one.
    let on = How {
        brain: true,
        editing: false,
    };
    let solved = solve(everyday, ROOMY, &offers(&ids(&["timer/timer"]), &[]), on);
    assert!(places(&solved).contains(&"timer/timer@4,0".to_string()));
    // An active profile gone: the first one. Keys without a modifier: the default.
    assert_eq!(pocket.active, "everyday");
    assert!(!pocket.shortcut.on);
    assert_eq!(pocket.shortcut.keys, Keys::default());
    // Nothing at all, or not an object: the default pocket.
    let none: Pocket = serde_json::from_value(serde_json::json!({})).unwrap();
    assert_eq!(none, Pocket::default());
    let odd: Pocket = serde_json::from_value(serde_json::json!([1, 2])).unwrap();
    assert_eq!(odd, Pocket::default());
}

#[test]
fn a_tile_knows_what_it_is_from_its_id() {
    assert_eq!(CardId::chat().tile(), Tile::Chat);
    assert_eq!(CardId::choice(0).as_str(), "pocket/choice");
    assert_eq!(CardId::choice(2).as_str(), "pocket/choice#2");
    assert_eq!(CardId::choice(2).tile(), Tile::Choice);
    assert_eq!(id("agents/claude#1").tile(), Tile::Card);
    assert_eq!(id("pocket/other").tile(), Tile::Card);
    let profile = Profile::first_then("everyday");
    assert_eq!(profile.fresh_choice(), CardId::choice(4));
    assert_eq!(Profile::default().fresh_choice(), CardId::choice(0));
}

#[test]
fn a_size_is_a_span_saved_as_before_and_named_in_its_grid() {
    for (code, size) in [
        ("1x1", Size::ONE),
        ("2x1", Size::WIDE),
        ("1x2", Size::TALL),
        ("2x2", Size::BIG),
        ("4 x 1", Size::full(4)),
        ("9x9", Size::new(5, 4)),
    ] {
        assert_eq!(Size::from_code(code), Some(size), "{code}");
    }
    assert_eq!(Size::from_code("0x1"), None);
    assert_eq!(Size::from_code("huge"), None);
    assert_eq!(Size::WIDE.code(), "2x1");
    let fr = tr(Lang::Fr);
    let grid = Grid::any(4, 3);
    let names: Vec<String> = [
        Size::ONE,
        Size::WIDE,
        Size::TALL,
        Size::BIG,
        Size::full(4),
        Size::new(3, 2),
    ]
    .iter()
    .map(|s| s.name(grid, &fr))
    .collect();
    assert_eq!(
        names,
        [
            "Une case",
            "Large",
            "Haute",
            "Grande",
            "Pleine largeur",
            "3 × 2"
        ]
    );
    // Two columns across two: wide, not full width.
    assert_eq!(Size::WIDE.name(Grid::any(2, 2), &fr), "Large");
    assert_eq!(At::from_code(" 2 , 1 "), Some(At::new(2, 1)));
    assert_eq!(At::new(2, 1).index(3), 5);
}

#[test]
fn the_chat_shows_with_the_brain_and_the_field_without_a_chat() {
    let mut profile = Profile::first("everyday");
    assert_eq!(profile.ask(false), Ask::None);
    assert_eq!(profile.ask(true), Ask::Field);
    profile.ask_field = false;
    assert_eq!(profile.ask(true), Ask::None);
    profile.slots.push(tile("chat", 2, 0, Size::BIG));
    assert_eq!(profile.ask(true), Ask::Chat);
    assert_eq!(profile.ask(false), Ask::None);
}

#[test]
fn auto_opens_above_when_there_is_room_else_on_the_roomier_side() {
    use Position::*;
    assert_eq!(Auto.resolve(300.0, 400.0, 500.0, 0.0, 0.0), Above);
    assert_eq!(Auto.resolve(300.0, 400.0, 100.0, 900.0, 450.0), Left);
    assert_eq!(Auto.resolve(300.0, 400.0, 100.0, 450.0, 900.0), Right);
    assert_eq!(Auto.resolve(300.0, 400.0, 100.0, 50.0, 60.0), Above);
    assert_eq!(Left.resolve(300.0, 400.0, 900.0, 0.0, 0.0), Left);
}

#[test]
fn the_focus_on_picks_the_pocket_that_follows_it() {
    let mut pocket = Pocket::default();
    // Not followed: the one chosen.
    assert_eq!(pocket.in_use(Some("Work")), 0);
    PocketEdit::FollowFocus(true).apply(&mut pocket);
    assert_eq!(pocket.in_use(Some("work")), 1);
    assert_eq!(pocket.in_use(Some(" Travail ")), 1);
    assert_eq!(pocket.in_use(Some("Sommeil")), 3);
    assert_eq!(pocket.in_use(Some("Gaming")), 0);
    assert_eq!(pocket.in_use(Some("")), 0);
    assert_eq!(pocket.in_use(None), 0);
    PocketEdit::Activate(2).apply(&mut pocket);
    assert_eq!(pocket.in_use(None), 2);
    assert_eq!(pocket.in_use(Some("Gaming")), 2);
    // The names are the user's to change.
    PocketEdit::FocusNames(2, vec!["Gaming".to_string()]).apply(&mut pocket);
    PocketEdit::Activate(0).apply(&mut pocket);
    assert_eq!(pocket.in_use(Some("gaming")), 2);
}

#[test]
fn profiles_are_named_added_removed_and_reset() {
    let mut pocket = Pocket::default();
    let en = tr(Lang::En);
    let fr = tr(Lang::Fr);
    let names = |pocket: &Pocket, tr: &Tr| -> Vec<String> {
        pocket.profiles.iter().map(|p| p.name(tr)).collect()
    };
    assert_eq!(
        names(&pocket, &en),
        ["Everyday", "Work", "Evening", "Minimal"]
    );
    assert_eq!(
        names(&pocket, &fr),
        ["Au quotidien", "Travail", "Soirée", "Minimal"]
    );
    assert!(PocketEdit::Rename(1, " Office ".to_string()).apply(&mut pocket));
    assert_eq!(pocket.profiles[1].name(&fr), "Office");
    // A copy of the one in use, its own id, no Focus of its own.
    PocketEdit::Grid(0, Grid::any(4, 2)).apply(&mut pocket);
    assert!(PocketEdit::AddProfile("Weekend".to_string()).apply(&mut pocket));
    let added = pocket.profiles.last().unwrap();
    assert_eq!(
        (added.id.as_str(), added.name.as_str()),
        ("profile-2", "Weekend")
    );
    assert_eq!(added.grid, Grid::any(4, 2));
    assert_eq!(added.slots, pocket.profiles[0].slots);
    assert!(added.focus.is_empty());
    PocketEdit::Activate(4).apply(&mut pocket);
    assert_eq!(pocket.active, "profile-2");
    // Removing the one in use falls back to the first.
    assert!(PocketEdit::RemoveProfile(4).apply(&mut pocket));
    assert_eq!(pocket.active, "everyday");
    assert_eq!(pocket.fresh_id(), "profile-2");
    // Reset: as it came, its name kept.
    PocketEdit::Grid(1, Grid::any(2, 1)).apply(&mut pocket);
    assert!(PocketEdit::ResetProfile(1).apply(&mut pocket));
    assert_eq!(
        pocket.profiles[1],
        Profile {
            name: "Office".to_string(),
            ..Profile::first("work")
        }
    );
    // Never the last one.
    for _ in 0..4 {
        PocketEdit::RemoveProfile(0).apply(&mut pocket);
    }
    assert_eq!(pocket.profiles.len(), 1);
    assert!(!PocketEdit::RemoveProfile(0).apply(&mut pocket));
}

#[test]
fn every_card_any_module_offers_is_listed_with_its_module_state() {
    let cards = [
        CardInfo {
            key: ControlKey::new("battery"),
            title: "Battery".to_string(),
            about: "Its charge".to_string(),
            size: Size::ONE,
        },
        CardInfo {
            key: ControlKey::new("claude"),
            title: "Claude Code".to_string(),
            about: "Limits".to_string(),
            size: Size::WIDE,
        },
    ];
    let modules = vec![
        ("battery", "Battery".to_string(), cards[..1].to_vec(), true),
        (
            "agents",
            "Coding agents".to_string(),
            cards[1..].to_vec(),
            false,
        ),
        ("creature", "Wibble".to_string(), Vec::new(), true),
    ];
    let profile = holding(2, 2, vec![tile("agents/claude", 0, 0, Size::ONE)]);
    let listed = available(&modules, &profile);
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].card, id("battery/battery"));
    assert!(listed[0].on && !listed[0].chosen);
    assert_eq!(listed[1].card, id("agents/claude"));
    assert_eq!(
        (listed[1].module, listed[1].from.as_str()),
        ("agents", "Coding agents")
    );
    assert!(!listed[1].on && listed[1].chosen);
    assert_eq!(listed[1].size, Size::WIDE);
}

#[test]
fn the_cards_just_added_are_found_for_their_modules_to_turn_on() {
    let before = of_choices();
    let mut after = before.clone();
    PocketEdit::AddCard(0, id("agenda/agenda"), Size::WIDE).apply(&mut after);
    // Already in Work: still new to Everyday.
    PocketEdit::Put {
        profile: 0,
        card: id("timer/timer"),
        at: At::new(0, 0),
        grow: place::Grow::Top,
        room: ROOMY,
    }
    .apply(&mut after);
    // The chat and Wibble's choice are no module's.
    PocketEdit::Put {
        profile: 0,
        card: CardId::chat(),
        at: At::new(2, 0),
        grow: place::Grow::Right,
        room: ROOMY,
    }
    .apply(&mut after);
    PocketEdit::AddProfile("Mine".to_string()).apply(&mut after);
    let added = after.added_since(&before);
    assert_eq!(added, ids(&["agenda/agenda", "timer/timer"]));
    assert_eq!(added[0].module(), "agenda");
    // Switching pockets adds nothing.
    let mut switched = before.clone();
    PocketEdit::Activate(1).apply(&mut switched);
    assert!(switched.added_since(&before).is_empty());
}

#[test]
fn a_card_id_names_its_module_and_its_key() {
    assert_eq!(
        CardId::new("agents", ControlKey::new("claude")).as_str(),
        "agents/claude"
    );
    let second = CardId::new("agents", ControlKey::new("claude").item(1));
    assert_eq!(second.as_str(), "agents/claude#1");
    assert_eq!(second.module(), "agents");
    assert_eq!(CardId::parse(" note/note "), Some(id("note/note")));
    assert_eq!(CardId::parse("note"), None);
    assert_eq!(CardId::parse("/note"), None);
    assert_eq!(CardId::parse("note/"), None);
}

#[test]
fn the_shortcut_keys_read_and_show_as_macos_does() {
    let keys = Keys::from_code("Ctrl + Option + Space").unwrap();
    assert_eq!(keys, Keys::default());
    assert_eq!(keys.label("Space"), "⌃⌥Space");
    let keys = Keys::from_code("opt-cmd-shift-k").unwrap();
    assert_eq!(keys.code(), "option+shift+command+k");
    assert_eq!(keys.label("Espace"), "⌥⇧⌘K");
    assert_eq!(Keys::from_code(&keys.code()), Some(keys));
    assert_eq!(Keys::from_code("⌃⌥").map(|k| k.key), None);
    assert_eq!(
        Keys::from_code("control+option+2").map(|k| k.key),
        Some(Key::Digit('2'))
    );
    for bad in ["space", "shift+a", "ctrl+f1", "ctrl+a+b", "ctrl", ""] {
        assert_eq!(Keys::from_code(bad), None, "{bad}");
    }
    // One modifier alone takes what every app uses: copy, quit, a letter
    // typed with Option, the caret moved with Control.
    for alone in [
        "cmd+c",
        "cmd+q",
        "cmd+shift+z",
        "option+e",
        "ctrl+a",
        "option+2",
    ] {
        assert_eq!(Keys::from_code(alone), None, "{alone}");
    }
    // Nor what macOS keeps: the emoji picker, the lock, Finder's search.
    for system in ["ctrl+cmd+space", "ctrl+cmd+q", "opt+cmd+space", "opt+cmd+h"] {
        assert_eq!(Keys::from_code(system), None, "{system}");
    }
    assert!(Keys::from_code("ctrl+opt+cmd+q").is_some());
    assert!(Keys::from_code("ctrl+cmd+k").is_some());
}

#[test]
fn every_name_has_its_words_in_both_languages() {
    let grid = Grid::any(4, 3);
    let mut keys: Vec<&str> = Density::ALL
        .iter()
        .map(|v| v.name_key())
        .chain(Position::ALL.iter().map(|v| v.name_key()))
        .chain(GridMode::ALL.iter().map(|v| v.name_key()))
        .chain(Lead::ALL.iter().map(|v| v.name_key()))
        .chain(Tint::ALL.iter().map(|v| v.name_key()))
        .chain(PROFILES.iter().map(|(_, key)| *key))
        .chain(template::TEMPLATES.iter().filter_map(|t| t.name_key()))
        .collect();
    keys.extend(
        [Size::ONE, Size::WIDE, Size::TALL, Size::BIG, Size::full(4)]
            .iter()
            .filter_map(|s| s.name_key(grid)),
    );
    assert_eq!(keys.len(), 2 + 4 + 2 + 2 + 5 + 4 + 4 + 5);
    for lang in [Lang::En, Lang::Fr] {
        let tr = tr(lang);
        for key in &keys {
            assert_ne!(tr.get(key), *key, "{key} in {lang:?}");
            assert!(!tr.get(key).contains('\u{2014}'), "no em dash: {key}");
        }
    }
    assert_eq!(GridMode::Fixed.name(&tr(Lang::Fr)), "Fixe");
    assert_eq!(Grid::any(3, 2).label(), "3 × 2");
    assert_eq!(Grid::from_code(" 3×2 "), Some(Grid::any(3, 2)));
    assert_eq!(Grid::from_code("0x9"), Some(Grid::any(1, 4)));
    assert!(
        Grid::CHOICES
            .iter()
            .all(|g| Grid::chosen(g.columns, g.rows) == *g)
    );
}

#[test]
fn an_older_pockets_plain_choices_are_made_the_cards_they_would_show_once() {
    let pocket = Pocket::migrated(4, true);
    assert!(pocket.unpinned());
    let on = ids(&["timer/timer", "battery/battery", "note/note", "system/cpu"]);
    let pinned = pocket.clone().pinned(&on);
    assert!(!pinned.unpinned());
    let everyday = pinned.profile(None);
    let tiles: Vec<(&str, bool)> = everyday
        .slots
        .iter()
        .map(|s| (s.card.as_str(), s.urgent))
        .collect();
    assert_eq!(
        tiles,
        [
            ("timer/timer", false),
            ("battery/battery", false),
            ("note/note", false),
            ("pocket/choice#3", true),
        ]
    );
    // Places and sizes kept.
    assert_eq!(
        everyday.slots.iter().map(|s| s.at).collect::<Vec<_>>(),
        pocket.profiles[0]
            .slots
            .iter()
            .map(|s| s.at)
            .collect::<Vec<_>>()
    );
    // A card the profile holds already is not taken twice; with none left
    // the tile goes.
    let mut work = Profile::first_then("work");
    work.v = Profile::UNPINNED;
    let work = work.pinned(&ids(&["timer/timer", "agenda/agenda"]));
    assert!(
        work.slots
            .iter()
            .all(|s| s.tile() != Tile::Choice || s.urgent)
    );
    assert_eq!(work.slots.len(), 5);
    // Done once: a tile "Let Wibble pick" added later stays one.
    let mut later = pinned.clone();
    assert!(
        PocketEdit::RemoveCard {
            profile: 0,
            slot: 0
        }
        .apply(&mut later)
    );
    let card = later.profiles[0].fresh_choice();
    let put = PocketEdit::Put {
        profile: 0,
        card,
        at: At::new(0, 0),
        grow: place::Grow::None,
        room: Grid::any(2, 2),
    };
    assert!(put.apply(&mut later));
    let again = later.clone().pinned(&on);
    assert_eq!(again, later);
    // Through its input and back.
    let edit = PocketEdit::Pin(on.clone());
    assert_eq!(PocketEdit::from_input(&edit.input()), Some(edit.clone()));
    let mut applied = pocket.clone();
    assert!(edit.apply(&mut applied));
    assert_eq!(applied, pinned);
}

#[test]
fn a_profile_holding_tiles_lays_them_row_by_row_wider_as_they_come() {
    let four =
        Profile::default().holding(&["timer/timer", "note/note", "battery/battery", "urgent"]);
    assert_eq!(four.grid, Grid::any(2, 2));
    assert!(four.slots[3].urgent && four.slots[3].tile() == Tile::Choice);
    let five = Profile::default().holding(&[
        "timer/timer",
        "note/note",
        "battery/battery",
        "disk/disk",
        "urgent",
    ]);
    assert_eq!(five.grid, Grid::any(3, 2));
    assert_eq!(five.slots[4].at, Some(At::new(1, 1)));
    let none = Profile::default().holding(&[]);
    assert!(none.slots.is_empty());
    // As many as a pocket holds: wider as they come, never past its most.
    let ids: Vec<String> = (0..20).map(|i| format!("m{i}/c")).collect();
    for count in 1..=20 {
        let tiles: Vec<&str> = ids[..count].iter().map(String::as_str).collect();
        let profile = Profile::default().holding(&tiles);
        assert!(profile.grid.columns <= Grid::MOST.columns, "{count}");
        assert!(profile.grid.rows <= Grid::MOST.rows, "{count}");
        assert!(profile.grid.cells() >= count, "{count}");
        assert!(profile.grid.rows <= profile.grid.columns.max(2), "{count}");
        assert!(profile.slots.iter().all(|slot| slot.at.is_some()));
    }
    assert_eq!(
        [4, 5, 9, 10, 16, 17, 20].map(columns_for),
        [2, 3, 3, 4, 4, 5, 5]
    );
}
