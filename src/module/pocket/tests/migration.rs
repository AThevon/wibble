//! A pocket saved before tiles had places looks as it did: the solver of
//! then (`legacy`, verbatim) and the solver of now place the same cards
//! at the same cells, everything offered, with and without something
//! urgent. The known differences are tested as such, by name.

use super::legacy;
use super::*;
use crate::module::pocket::migrate::{Arrangement, Sides, arrangement_of};
use serde_json::json;

/// Every module's card in pocket order, then more: enough to fill any
/// grid of then.
const CARDS: [&str; 16] = [
    "timer/timer",
    "agenda/agenda",
    "reminders/reminders",
    "agents/claude",
    "agents/codex",
    "keep_awake/keep_awake",
    "battery/battery",
    "system/system",
    "note/note",
    "network/network",
    "disk/disk",
    "clipboard/clipboard",
    "x/a",
    "x/b",
    "x/c",
    "x/d",
];

/// The urgencies tried, card by card: nothing urgent; the last card
/// urgent (it would not show); a card that shows anyway urgent, two tied
/// after it; one urgent below the profile's least.
fn urgencies() -> Vec<Vec<u8>> {
    let mut last = vec![0; 16];
    last[15] = 3;
    let mut tied = vec![0; 16];
    tied[0] = 2;
    tied[14] = 3;
    tied[15] = 3;
    vec![vec![0; 16], last, tied]
}

/// A card shown: its id, its cell and its span as drawn.
type Seen = Vec<(String, u8, u8, (u8, u8))>;

/// What the solver of then showed of `old`, the brain on or off.
fn then(old: &legacy::Profile, urgency: &[u8], brain: bool) -> Seen {
    let cards = ids(&CARDS);
    let offered: Vec<legacy::Offered> = cards
        .iter()
        .zip(urgency)
        .map(|(card, urgency)| legacy::Offered {
            card,
            urgency: *urgency,
        })
        .collect();
    let grid = old.cards_grid(brain, legacy::Grid::any(9, 9));
    let solved = legacy::solve(old, grid, &offered);
    let mut seen: Seen = solved
        .placed
        .iter()
        .zip(solved.spots())
        .map(|(p, (column, row, size))| (p.card.0.clone(), column, row, size.span()))
        .collect();
    seen.sort_by_key(|(_, column, row, _)| (*row, *column));
    seen
}

/// What the solver of now shows of `profile`, the brain on or off: with
/// the chat, the cards where the chat leaves them (the window places the
/// chat beside them as its arrangement says).
fn now(profile: &Profile, urgency: &[u8], brain: bool) -> Seen {
    let cards = ids(&CARDS);
    let offered = offers(&cards, urgency);
    let how = How {
        brain,
        editing: false,
    };
    let solved = solve(profile, ROOMY, &offered, how);
    let mut beside = solved.clone();
    if let Some((at, size)) = solved.chat {
        let mut slots: Vec<Slot> = solved
            .placed
            .iter()
            .map(|p| Slot::at(p.card.clone(), p.at(), p.size))
            .collect();
        slots.push(Slot::at(CardId::chat(), at, size));
        let (cards, grid) = place::collapse_chat(&slots, solved.grid, GridMode::Fixed);
        beside.grid = grid;
        beside.chat = None;
        for (p, slot) in beside.placed.iter_mut().zip(&cards) {
            let at = slot.at.unwrap_or_default();
            (p.column, p.row) = (at.column, at.row);
        }
        beside.placed.sort_by_key(|p| (p.row, p.column));
    }
    let both = arrangement_of(profile, brain) == Arrangement::ChatCenter { cards: Sides::Both };
    let spots: Vec<(u8, u8, Size)> = if both {
        beside
            .placed
            .iter()
            .map(|p| (p.column, p.row, p.size))
            .collect()
    } else {
        beside.spots()
    };
    let mut seen: Seen = beside
        .placed
        .iter()
        .zip(spots)
        .map(|(p, (column, row, size))| (p.card.0.clone(), column, row, size.span()))
        .collect();
    seen.sort_by_key(|(_, column, row, _)| (*row, *column));
    seen
}

/// A profile saved then, read then and read now.
fn both(saved: serde_json::Value) -> (legacy::Profile, Profile) {
    let old = legacy::Profile::from_json(&saved);
    let new = Profile::from_saved(saved.clone()).expect("read now");
    // Its plain tiles "Wibble's choice" made cards later, once the
    // helpers on are known.
    assert_eq!(new.v, Profile::UNPINNED);
    (old, new)
}

/// The same cards at the same cells, for every urgency, the brain off
/// (and on, `brain`).
fn same(saved: serde_json::Value, brain: bool) {
    let (old, new) = both(saved.clone());
    for urgency in urgencies() {
        assert_eq!(
            now(&new, &urgency, brain),
            then(&old, &urgency, brain),
            "{saved} {urgency:?} brain {brain}"
        );
    }
}

/// The first four profiles as they were saved then.
fn first_then(id: &str) -> serde_json::Value {
    match id {
        "work" => json!({"id": "work", "grid": "3x2",
            "slots": [{"card": "agenda/agenda"}, {"card": "reminders/reminders"},
                      {"card": "timer/timer"}, {"card": "agents/claude"}],
            "focus": ["Work", "Travail"]}),
        "evening" => json!({"id": "evening",
            "slots": [{"card": "note/note"}, {"card": "battery/battery"},
                      {"card": "keep_awake/keep_awake"}],
            "focus": ["Personal", "Personnel"]}),
        "minimal" => json!({"id": "minimal", "grid": "2x1", "density": "compact",
            "focus": ["Sleep", "Sommeil"]}),
        _ => json!({"id": id}),
    }
}

#[test]
fn the_first_four_pockets_read_from_then_are_the_first_four_of_now() {
    for (id, _) in PROFILES {
        let (_, new) = both(first_then(id));
        assert_eq!(new, Profile::first_then(id), "{id}");
        same(first_then(id), false);
        same(first_then(id), true);
    }
}

#[test]
fn a_pocket_from_before_profiles_keeps_its_cards_and_its_place_for_what_matters_now() {
    for cards in 0..=8_usize {
        for suggest in [true, false] {
            let n = cards.clamp(2, 6);
            let saved = json!({
                "grid": format!("2x{}", n.div_ceil(2)),
                "limit": if n % 2 == 1 { json!(n) } else { json!(null) },
                "dynamic": {"on": suggest},
            });
            let new = Pocket::migrated(cards, suggest).profiles[0].clone();
            assert_eq!(new, Profile::from_saved(saved.clone()).unwrap());
            same(saved, false);
            // The other pockets are as they come now.
            assert_eq!(
                Pocket::migrated(cards, suggest).profiles[1],
                Profile::first("work")
            );
        }
    }
    // Three: a hole where the fourth was; the third across both columns.
    let three = Pocket::migrated(3, false).profiles[0].clone();
    assert_eq!(three.grid, Grid::any(2, 2));
    assert_eq!(three.slots.len(), 3);
}

#[test]
fn a_pocket_that_did_not_fill_keeps_its_cards_and_the_cell_after_them() {
    // The atlas's "sans-remplir": two cards in a 3 x 3 grid, the place
    // for what matters now right after them.
    let saved = json!({"grid": "3x3", "fill": false,
        "slots": [{"card": "note/note"}, {"card": "timer/timer"}]});
    same(saved.clone(), false);
    let (_, new) = both(saved);
    let urgent: Vec<(Option<At>, bool)> = new
        .slots
        .iter()
        .filter(|s| s.urgent)
        .map(|s| (s.at, s.only_urgent))
        .collect();
    assert_eq!(urgent, [(Some(At::new(2, 0)), true)]);
    // The place off: only the cards.
    same(
        json!({"grid": "3x3", "fill": false, "dynamic": {"on": false},
            "slots": [{"card": "note/note"}, {"card": "timer/timer"}]}),
        false,
    );
    // Nothing chosen, nothing filled: the first cell.
    same(json!({"grid": "3x3", "fill": false}), false);
}

#[test]
fn a_limit_keeps_its_cells_empty() {
    same(json!({"grid": "2x2", "limit": 3}), false);
    same(
        json!({"grid": "3x2", "limit": 3, "slots": [{"card": "battery/battery"}]}),
        false,
    );
    same(
        json!({"grid": "4x3", "limit": 5, "fill": false,
            "slots": [{"card": "battery/battery"}, {"card": "note/note"}]}),
        false,
    );
}

#[test]
fn wide_and_tall_cards_keep_the_cells_they_took() {
    let slots = json!([
        {"card": "x/a", "size": "2x1"}, {"card": "x/b"}, {"card": "x/c", "size": "1x2"},
        {"card": "note/note"}, {"card": "disk/disk", "size": "2x1"},
        {"card": "battery/battery"}, {"card": "network/network", "size": "2x1"}
    ]);
    for fill in [true, false] {
        same(json!({"grid": "3x3", "fill": fill, "slots": slots}), false);
        same(json!({"grid": "2x3", "fill": fill, "slots": slots}), false);
        same(json!({"grid": "4x1", "fill": fill, "slots": slots}), false);
    }
    // What found no room then is left out now: the last wide card.
    let (_, new) = both(json!({"grid": "3x3", "fill": false, "slots": slots}));
    assert!(new.slot_of(&id("network/network")).is_none());
}

#[test]
fn the_place_for_what_matters_now_put_by_hand_stays_where_it_was_put() {
    // Top right of a 3 x 2 grid, filled.
    same(json!({"grid": "3x2", "dynamic": {"cell": 2}}), false);
    // The last cell of 3 x 3, not filled, after two cards.
    same(
        json!({"grid": "3x3", "fill": false, "dynamic": {"cell": 8},
            "slots": [{"card": "note/note"}, {"card": "timer/timer"}]}),
        false,
    );
    // A cell past the grid: the last.
    same(json!({"grid": "2x2", "dynamic": {"cell": 40}}), false);
    // Not urgent enough: the order stands.
    same(json!({"grid": "2x2", "dynamic": {"urgency": 4}}), false);
}

#[test]
fn a_place_for_what_matters_now_put_before_the_cards_chosen_keeps_them_around_it_even_while_nothing_presses()
 {
    let saved = json!({"grid": "2x2", "dynamic": {"cell": 0},
        "slots": [{"card": "x/a"}, {"card": "x/b"}, {"card": "x/c"}]});
    let (old, new) = both(saved);
    // Something urgent: as it was.
    let urgent = &urgencies()[1];
    assert_eq!(now(&new, urgent, false), then(&old, urgent, false));
    // Nothing urgent: then, the cards chosen came first and the place took
    // the last cell; now they stay around it, Wibble's choice in it.
    let calm = &urgencies()[0];
    let seen: Vec<String> = now(&new, calm, false)
        .into_iter()
        .map(|(card, column, row, _)| format!("{card}@{column},{row}"))
        .collect();
    assert_eq!(seen, ["timer/timer@0,0", "x/a@1,0", "x/b@0,1", "x/c@1,1"]);
    assert_ne!(now(&new, calm, false), then(&old, calm, false));
}

#[test]
fn every_chat_arrangement_puts_the_cards_where_they_were_beside_the_chat() {
    for arrangement in Arrangement::ALL.iter().filter(|a| a.has_chat()) {
        for grid in ["2x1", "2x2", "3x2", "4x3"] {
            let saved = json!({"grid": grid, "arrangement": arrangement.code(),
                "slots": [{"card": "battery/battery", "size": "2x1"}, {"card": "note/note"}]});
            same(saved.clone(), true);
            let (_, new) = both(saved.clone());
            // The chat a tile two columns wide at least, two rows tall,
            // where its arrangement put it.
            let chat = &new.slots[new.chat().expect("the chat's tile")];
            assert!(chat.size.columns >= 2 && chat.size.rows >= 2, "{saved}");
            assert_eq!(arrangement_of(&new, true), *arrangement, "{saved}");
            assert_eq!(arrangement_of(&new, false), Arrangement::CardsOnly);
            assert_eq!(new.ask(true), Ask::Chat);
        }
        // Without filling too.
        same(
            json!({"grid": "3x3", "arrangement": arrangement.code(), "fill": false,
                "slots": [{"card": "battery/battery"}]}),
            true,
        );
    }
    // The cards alone stay so.
    let (_, new) = both(json!({"arrangement": "cards_only"}));
    assert_eq!(new.chat(), None);
}

#[test]
fn with_the_brain_off_a_pocket_with_the_chat_shows_what_it_showed_then() {
    for arrangement in Arrangement::ALL.iter().filter(|a| a.has_chat()) {
        let saved = json!({"grid": "2x2", "arrangement": arrangement.code(),
            "slots": [{"card": "note/note"}]});
        let (old, new) = both(saved);
        for urgency in urgencies() {
            // As many tiles as then, no hole where the chat was.
            let shown = now(&new, &urgency, false);
            assert_eq!(
                shown.len(),
                then(&old, &urgency, false).len(),
                "{arrangement:?}"
            );
            assert!(shown.iter().any(|(card, ..)| card == "note/note"));
        }
        let drawn_off = solve(&new, ROOMY, &offers(&ids(&CARDS), &[]), drawn());
        assert_eq!(drawn_off.chat, None);
        assert!(
            drawn_off.empty.is_empty(),
            "{arrangement:?} {:?}",
            drawn_off.empty
        );
    }
    // Then, the brain off showed the whole grid chosen, filled: as many
    // tiles show now, every card chosen among them.
    let calm = &urgencies()[0];
    for arrangement in Arrangement::ALL.iter().filter(|a| a.has_chat()) {
        for (grid, cards) in [("4x3", 0), ("3x3", 5), ("2x2", 2), ("3x2", 3)] {
            let slots: Vec<serde_json::Value> = CARDS[8..8 + cards]
                .iter()
                .map(|card| json!({"card": card}))
                .collect();
            for fill in [true, false] {
                let saved = json!({"grid": grid, "arrangement": arrangement.code(),
                    "slots": slots, "fill": fill});
                let (old, new) = both(saved.clone());
                let was = then(&old, calm, false);
                let is = now(&new, calm, false);
                assert_eq!(is.len(), was.len(), "{saved}");
                for card in &CARDS[8..8 + cards] {
                    assert!(is.iter().any(|(c, ..)| c == card), "{card} in {saved}");
                }
                // With the brain: as it was.
                assert_eq!(now(&new, calm, true), then(&old, calm, true), "{saved}");
            }
        }
    }
    // Two cards beside the chat alone: they show without the brain.
    let (_, new) = both(json!({"grid": "2x2", "arrangement": "chat_only",
        "slots": [{"card": "note/note", "tint": "moss"}, {"card": "battery/battery"}]}));
    let shown = solve(&new, ROOMY, &offers(&ids(&CARDS), &[]), drawn());
    assert_eq!(shown.grid, Grid::any(2, 2));
    assert_eq!(&shown.placed[0].card.0, "note/note");
    assert_eq!(&shown.placed[1].card.0, "battery/battery");
    let note = &new.slots[new.slot_of(&CardId("note/note".into())).unwrap()];
    assert_eq!(note.tint, Tint::Moss);
}

#[test]
fn a_pocket_saved_then_loads_saves_as_now_and_loads_back_the_same() {
    // As a user of the build before this one has it in settings.json.
    let fixture = r#"{
        "profiles": [
            {"id": "everyday", "name": "", "arrangement": "cards_only", "grid": "2x2",
             "density": "comfortable", "position": "above", "slots": [], "fill": true,
             "limit": null, "ask_field": true,
             "dynamic": {"on": true, "cell": null, "urgency": 1},
             "open": null, "focus": []},
            {"id": "work", "name": "Bureau", "arrangement": "chat_center_both", "grid": "3x2",
             "density": "compact", "position": "auto",
             "slots": [
                {"card": "agenda/agenda", "size": "2x1", "lead": "words", "icon": false,
                 "tint": "moss", "gauge": true},
                {"card": "timer/timer", "size": "1x1", "lead": "figure", "icon": true,
                 "tint": "plain", "gauge": false}
             ],
             "fill": false, "limit": 3, "ask_field": false,
             "dynamic": {"on": true, "cell": 1, "urgency": 2},
             "open": "timer/timer", "focus": ["Work"]}
        ],
        "active": "work",
        "follow_focus": false,
        "shortcut": {"on": true, "keys": "control+option+space"}
    }"#;
    let pocket: Pocket = serde_json::from_str(fixture).unwrap();
    assert_eq!(pocket.profiles[0], Profile::first_then("everyday"));
    let work = &pocket.profiles[1];
    assert_eq!(
        (work.name.as_str(), work.density, work.position),
        ("Bureau", Density::Compact, Position::Auto)
    );
    assert_eq!(work.urgency, 2);
    assert!(!work.ask_field);
    assert_eq!(work.open, Some(id("timer/timer")));
    // The agenda keeps how it showed, one cell across the chat's columns
    // apart, as it was drawn.
    let agenda = &work.slots[work.slot_of(&id("agenda/agenda")).unwrap()];
    assert_eq!(
        (agenda.size, agenda.lead, agenda.icon, agenda.tint),
        (Size::ONE, Lead::Words, false, Tint::Moss)
    );
    let saved = serde_json::to_value(&pocket).unwrap();
    for profile in saved["profiles"].as_array().unwrap() {
        assert_eq!(profile["v"], 2);
        for old in ["arrangement", "fill", "limit", "dynamic"] {
            assert!(profile.get(old).is_none(), "{old}");
        }
    }
    let back: Pocket = serde_json::from_value(saved.clone()).unwrap();
    assert_eq!(back, pocket);
    assert_eq!(serde_json::to_value(&back).unwrap(), saved);
}

#[test]
fn what_cannot_be_read_from_then_falls_back_alone() {
    let json = json!({
        "profiles": [
            {"id": "everyday", "arrangement": "spiral", "grid": "9x9", "density": 3,
             "slots": [{"card": "battery/battery", "size": "huge"}, {"card": "battery/battery"}],
             "dynamic": {"urgency": 0}},
            "not a profile",
            {"id": "mine", "name": " Mine ", "grid": "1x0", "focus": ["", " Work "]}
        ],
        "active": "gone"
    });
    let pocket: Pocket = serde_json::from_value(json).unwrap();
    let names: Vec<&str> = pocket.profiles.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(names, ["everyday", "mine"]);
    let everyday = &pocket.profiles[0];
    // An unknown arrangement: the cards alone; a grid out of range then
    // kept to what could be chosen then (4 x 3).
    assert_eq!(everyday.chat(), None);
    assert_eq!(everyday.grid, Grid::any(4, 3));
    assert_eq!(everyday.urgency, 1);
    let battery: Vec<&Slot> = everyday
        .slots
        .iter()
        .filter(|s| s.card == id("battery/battery"))
        .collect();
    assert_eq!(battery.len(), 1);
    assert_eq!(battery[0].size, Size::ONE);
    assert_eq!(battery[0].at, Some(At::new(0, 0)));
    // Eleven cells filled, the last kept for what matters now.
    assert_eq!(everyday.slots.len(), 12);
    let mine = &pocket.profiles[1];
    assert_eq!(mine.grid, Grid::any(2, 1));
    assert_eq!(mine.focus, ["Work"]);
}
