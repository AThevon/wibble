use super::*;
use crate::module::pocket::place::{Grow, Grown};

/// "card@column,row" of each tile of the first profile, in slot order.
fn tiles_of(pocket: &Pocket) -> Vec<String> {
    pocket.profiles[0]
        .slots
        .iter()
        .map(|s| {
            let at = s.at.map_or("-".to_string(), At::code);
            format!("{}@{at}", s.card.as_str())
        })
        .collect()
}

fn alone(slots: Vec<Slot>, columns: u8, rows: u8) -> Pocket {
    let mut pocket = Pocket::default();
    pocket.profiles[0] = holding(columns, rows, slots);
    pocket
}

fn put(card: CardId, at: At, grow: Grow) -> PocketEdit {
    PocketEdit::Put {
        profile: 0,
        card,
        at,
        grow,
        room: ROOMY,
    }
}

#[test]
fn a_card_added_without_a_place_takes_a_free_cell_else_a_choice_else_a_new_row() {
    let mut pocket = super::of_choices();
    // The default pocket is full: the first choice gives its place.
    assert!(PocketEdit::AddCard(0, id("a/a"), Size::ONE).apply(&mut pocket));
    assert!(
        !PocketEdit::AddCard(0, id("a/a"), Size::ONE).apply(&mut pocket),
        "once"
    );
    assert!(PocketEdit::AddCard(0, id("b/b"), Size::WIDE).apply(&mut pocket));
    assert_eq!(
        tiles_of(&pocket),
        [
            "a/a@0,0",
            "b/b@1,0",
            "pocket/choice#2@0,1",
            "pocket/choice#3@1,1"
        ]
    );
    // The choice kept for what matters now stays: a row more.
    PocketEdit::AddCard(0, id("c/c"), Size::ONE).apply(&mut pocket);
    assert_eq!(pocket.profiles[0].grid, Grid::any(2, 2));
    PocketEdit::AddCard(0, id("d/d"), Size::ONE).apply(&mut pocket);
    assert_eq!(pocket.profiles[0].grid, Grid::any(2, 3));
    assert!(tiles_of(&pocket).contains(&"d/d@0,2".to_string()));
    // A free cell first, at its size when it fits.
    let mut holed = alone(vec![tile("a/a", 0, 0, Size::ONE)], 3, 1);
    PocketEdit::AddCard(0, id("b/b"), Size::WIDE).apply(&mut holed);
    assert_eq!(holed.profiles[0].slots[1].size, Size::WIDE);
    // Neither the chat nor a choice is added so.
    assert!(!PocketEdit::AddCard(0, CardId::chat(), Size::BIG).apply(&mut holed));
}

#[test]
fn a_tile_is_put_moved_sized_dressed_and_taken_out() {
    let mut pocket = alone(
        vec![tile("a/a", 0, 0, Size::ONE), tile("b/b", 1, 0, Size::ONE)],
        3,
        2,
    );
    assert!(put(id("c/c"), At::new(2, 1), Grow::None).apply(&mut pocket));
    assert_eq!(tiles_of(&pocket), ["a/a@0,0", "b/b@1,0", "c/c@2,1"]);
    // Moved where b is: b makes room.
    let place = PocketEdit::Place {
        profile: 0,
        slot: 0,
        at: At::new(1, 0),
        size: Size::ONE,
    };
    assert!(place.apply(&mut pocket));
    assert_eq!(tiles_of(&pocket), ["a/a@1,0", "b/b@0,0", "c/c@2,1"]);
    // Bigger: the grid's room first.
    let size = PocketEdit::SizeOf {
        profile: 0,
        slot: 1,
        size: Size::TALL,
        room: ROOMY,
    };
    assert!(size.apply(&mut pocket));
    assert_eq!(pocket.profiles[0].slots[1].size, Size::TALL);
    for edit in [
        PocketEdit::LeadOf {
            profile: 0,
            slot: 1,
            lead: Lead::Words,
        },
        PocketEdit::IconOf {
            profile: 0,
            slot: 1,
            icon: false,
        },
        PocketEdit::TintOf {
            profile: 0,
            slot: 1,
            tint: Tint::Loop,
        },
        PocketEdit::GaugeOf {
            profile: 0,
            slot: 1,
            gauge: false,
        },
        PocketEdit::Open(0, Some(id("b/b"))),
    ] {
        assert!(edit.apply(&mut pocket), "{edit:?}");
        assert!(!edit.apply(&mut pocket), "again: {edit:?}");
    }
    let b = &pocket.profiles[0].slots[1];
    assert_eq!(
        (b.lead, b.icon, b.tint, b.gauge),
        (Lead::Words, false, Tint::Loop, false)
    );
    // A size a tile cannot take: nothing.
    let chat_small = PocketEdit::SizeOf {
        profile: 0,
        slot: 0,
        size: Size::new(0, 1),
        room: ROOMY,
    };
    assert!(!chat_small.apply(&mut pocket));
    // Taking out the card to open forgets it.
    assert!(
        PocketEdit::RemoveCard {
            profile: 0,
            slot: 1
        }
        .apply(&mut pocket)
    );
    assert_eq!(pocket.profiles[0].open, None);
    // Places that are not there change nothing.
    assert!(
        !PocketEdit::RemoveCard {
            profile: 0,
            slot: 7
        }
        .apply(&mut pocket)
    );
    assert!(!PocketEdit::Grid(9, Grid::any(3, 3)).apply(&mut pocket));
    let far = PocketEdit::Place {
        profile: 0,
        slot: 0,
        at: At::new(5, 5),
        size: Size::ONE,
    };
    assert!(!far.apply(&mut pocket));
}

#[test]
fn a_row_the_crown_added_goes_as_soon_as_it_is_empty_again() {
    let start = alone(
        vec![tile("a/a", 0, 0, Size::ONE), tile("b/b", 1, 0, Size::ONE)],
        2,
        1,
    );
    let fold = |top: u8, bottom: u8, right: u8| PocketEdit::Fold {
        profile: 0,
        grown: Grown { top, bottom, right },
    };
    // Put through the crown on top, then taken out: as it was once the
    // edit mode folds what it added.
    let mut pocket = start.clone();
    assert!(put(id("c/c"), At::new(0, 0), Grow::Top).apply(&mut pocket));
    assert_eq!(pocket.profiles[0].grid, Grid::any(2, 2));
    assert_eq!(tiles_of(&pocket), ["a/a@0,1", "b/b@1,1", "c/c@0,0"]);
    // Held, the row stays.
    assert!(!fold(1, 0, 0).apply(&mut pocket));
    let slot = pocket.profiles[0].slot_of(&id("c/c")).unwrap();
    PocketEdit::RemoveCard { profile: 0, slot }.apply(&mut pocket);
    assert_eq!(pocket.profiles[0].grid, Grid::any(2, 2), "not by itself");
    assert!(fold(1, 0, 0).apply(&mut pocket));
    assert_eq!(pocket, start);
    // A column added on the right, its card moved out of it: it goes.
    let mut pocket = alone(
        vec![tile("a/a", 0, 0, Size::ONE), tile("b/b", 1, 0, Size::ONE)],
        2,
        2,
    );
    put(id("c/c"), At::new(2, 0), Grow::Right).apply(&mut pocket);
    assert_eq!(pocket.profiles[0].grid, Grid::any(3, 2));
    PocketEdit::Place {
        profile: 0,
        slot: 2,
        at: At::new(0, 1),
        size: Size::ONE,
    }
    .apply(&mut pocket);
    assert_eq!(pocket.profiles[0].grid, Grid::any(3, 2));
    fold(0, 0, 1).apply(&mut pocket);
    assert_eq!(pocket.profiles[0].grid, Grid::any(2, 2));
    assert_eq!(tiles_of(&pocket), ["a/a@0,0", "b/b@1,0", "c/c@0,1"]);
    // A card already there put through the crown: it moves into the new
    // column; the row it left was not added: it waits for Done.
    let mut pocket = alone(
        vec![tile("a/a", 0, 0, Size::ONE), tile("b/b", 0, 1, Size::ONE)],
        1,
        2,
    );
    put(id("b/b"), At::new(1, 0), Grow::Right).apply(&mut pocket);
    fold(0, 0, 1).apply(&mut pocket);
    assert_eq!(pocket.profiles[0].grid, Grid::any(2, 2));
    assert_eq!(tiles_of(&pocket), ["a/a@0,0", "b/b@1,0"]);
    PocketEdit::Trim(0).apply(&mut pocket);
    assert_eq!(pocket.profiles[0].grid, Grid::any(2, 1));
}

#[test]
fn a_move_that_empties_an_edge_leaves_every_card_where_it_was_put() {
    // a b c / . d .: a dragged into the hole under c.
    let mut pocket = alone(
        vec![
            tile("a/a", 0, 0, Size::ONE),
            tile("b/b", 1, 0, Size::ONE),
            tile("c/c", 2, 0, Size::ONE),
            tile("d/d", 1, 1, Size::ONE),
        ],
        3,
        2,
    );
    PocketEdit::Place {
        profile: 0,
        slot: 0,
        at: At::new(2, 1),
        size: Size::ONE,
    }
    .apply(&mut pocket);
    assert_eq!(pocket.profiles[0].grid, Grid::any(3, 2));
    assert_eq!(
        tiles_of(&pocket),
        ["a/a@2,1", "b/b@1,0", "c/c@2,0", "d/d@1,1"]
    );
    // d taken out: its row stays, its "+" with it.
    PocketEdit::RemoveCard {
        profile: 0,
        slot: 3,
    }
    .apply(&mut pocket);
    assert_eq!(pocket.profiles[0].grid, Grid::any(3, 2));
}

#[test]
fn a_template_on_an_empty_pocket_gives_a_pocket_to_start_from() {
    let mut pocket = alone(Vec::new(), 2, 1);
    assert!(PocketEdit::Template(0, "2x2").apply(&mut pocket));
    let profile = &pocket.profiles[0];
    assert_eq!(profile.grid, Grid::any(2, 2));
    assert_eq!(profile.slots.len(), 4);
    assert!(profile.slots.iter().all(|s| s.tile() == Tile::Choice));
    let mut pocket = alone(Vec::new(), 2, 1);
    assert!(PocketEdit::Template(0, "chat_right").apply(&mut pocket));
    let profile = &pocket.profiles[0];
    assert_eq!(profile.grid, Grid::any(4, 2));
    assert_eq!(
        profile.chat().map(|i| profile.slots[i].size),
        Some(Size::BIG)
    );
    assert_eq!(profile.slots.len(), 5);
}

#[test]
fn a_profile_on_a_smaller_screen_is_fitted_to_the_places_drawn() {
    // A B . C on a screen holding three columns, two rows.
    let mut pocket = alone(
        vec![
            tile("a/a", 0, 0, Size::ONE),
            tile("b/b", 1, 0, Size::ONE),
            tile("c/c", 3, 0, Size::ONE),
        ],
        4,
        1,
    );
    let room = Grid::any(3, 2);
    let drawn = solve(
        &pocket.profiles[0],
        room,
        &offers(&ids(&["a/a", "b/b", "c/c"]), &[]),
        How::default(),
    );
    assert_eq!(drawn.grid, room);
    let fit = PocketEdit::Fit { profile: 0, room };
    let through = PocketEdit::from_input(&fit.input()).unwrap();
    assert!(through.apply(&mut pocket));
    let profile = &pocket.profiles[0];
    assert_eq!(profile.grid, room);
    for placed in &drawn.placed {
        let slot = &profile.slots[placed.source.slot()];
        assert_eq!((slot.at, slot.size), (Some(placed.at()), placed.size));
    }
    // A "+" pressed on the second row now puts there.
    put(id("x/x"), At::new(1, 1), Grow::None).apply(&mut pocket);
    assert!(
        tiles_of(&pocket).contains(&"x/x@1,1".to_string()),
        "{:?}",
        tiles_of(&pocket)
    );
    // Fitted already: nothing more.
    assert!(!PocketEdit::Fit { profile: 0, room }.apply(&mut pocket));
    // Too small for every tile: those left over keep their turn, without
    // a place.
    let mut pocket = alone(
        vec![
            tile("a/a", 0, 0, Size::ONE),
            tile("b/b", 1, 0, Size::ONE),
            tile("c/c", 0, 1, Size::ONE),
        ],
        2,
        2,
    );
    PocketEdit::Fit {
        profile: 0,
        room: Grid::any(2, 1),
    }
    .apply(&mut pocket);
    assert_eq!(tiles_of(&pocket), ["a/a@0,0", "b/b@1,0", "c/c@-"]);
}

#[test]
fn a_grid_set_by_hand_keeps_its_empty_edges_until_done() {
    let mut pocket = alone(vec![tile("a/a", 0, 0, Size::ONE)], 1, 1);
    assert!(PocketEdit::Grid(0, Grid::any(3, 2)).apply(&mut pocket));
    // A gesture that empties nothing leaves them.
    put(id("b/b"), At::new(1, 0), Grow::None).apply(&mut pocket);
    assert_eq!(pocket.profiles[0].grid, Grid::any(3, 2));
    // Done: given back.
    assert!(PocketEdit::Trim(0).apply(&mut pocket));
    assert_eq!(pocket.profiles[0].grid, Grid::any(2, 1));
    // Fixed: kept even then.
    let mut fixed = alone(vec![tile("a/a", 0, 0, Size::ONE)], 3, 2);
    PocketEdit::GridMode(0, GridMode::Fixed).apply(&mut fixed);
    assert!(!PocketEdit::Trim(0).apply(&mut fixed));
    put(id("b/b"), At::new(2, 1), Grow::None).apply(&mut fixed);
    PocketEdit::RemoveCard {
        profile: 0,
        slot: 1,
    }
    .apply(&mut fixed);
    assert_eq!(fixed.profiles[0].grid, Grid::any(3, 2));
}

#[test]
fn a_smaller_grid_keeps_moves_and_drops_what_no_longer_fits() {
    let mut pocket = Pocket::default();
    PocketEdit::Activate(1).apply(&mut pocket);
    PocketEdit::Open(1, Some(id("agents/claude"))).apply(&mut pocket);
    assert!(PocketEdit::Grid(1, Grid::any(2, 2)).apply(&mut pocket));
    let work = &pocket.profiles[1];
    assert_eq!(work.slots.len(), 4);
    assert!(work.slot_of(&id("agents/claude")).is_some());
    // Tidy then a template: the chat on the right.
    assert!(PocketEdit::Template(1, "chat_right").apply(&mut pocket));
    let work = &pocket.profiles[1];
    assert_eq!(work.grid, Grid::any(4, 2));
    assert_eq!(work.slots[work.chat().unwrap()].at, Some(At::new(2, 0)));
}

#[test]
fn tidy_closes_the_holes() {
    let mut pocket = alone(
        vec![tile("a/a", 2, 1, Size::ONE), tile("b/b", 0, 1, Size::ONE)],
        3,
        2,
    );
    assert!(PocketEdit::Tidy(0).apply(&mut pocket));
    assert_eq!(tiles_of(&pocket), ["a/a@1,0", "b/b@0,0"]);
    assert_eq!(pocket.profiles[0].grid, Grid::any(2, 1));
}

#[test]
fn one_choice_at_most_keeps_its_place_for_what_matters_now() {
    let mut pocket = super::of_choices();
    let choose = |slot, urgent, only_urgent| PocketEdit::ChoiceOf {
        profile: 0,
        slot,
        urgent,
        only_urgent,
    };
    assert!(choose(0, true, true).apply(&mut pocket));
    let flags: Vec<(bool, bool)> = pocket.profiles[0]
        .slots
        .iter()
        .map(|s| (s.urgent, s.only_urgent))
        .collect();
    assert_eq!(
        flags,
        [(true, true), (false, false), (false, false), (false, false)]
    );
    // Only what presses needs the place.
    assert!(choose(0, false, true).apply(&mut pocket));
    assert_eq!(
        (
            pocket.profiles[0].slots[0].urgent,
            pocket.profiles[0].slots[0].only_urgent
        ),
        (false, false)
    );
    // Not a choice: nothing.
    let mut work = Pocket::default();
    PocketEdit::Activate(1).apply(&mut work);
    assert!(
        !PocketEdit::ChoiceOf {
            profile: 1,
            slot: 0,
            urgent: true,
            only_urgent: false
        }
        .apply(&mut work)
    );
    assert!(PocketEdit::Urgency(0, 3).apply(&mut pocket));
    assert_eq!(pocket.profiles[0].urgency, 3);
}

#[test]
fn every_edit_goes_through_its_input_and_back() {
    let edits = vec![
        PocketEdit::Activate(2),
        PocketEdit::Rename(1, "Office".to_string()),
        PocketEdit::AddProfile("Weekend".to_string()),
        PocketEdit::RemoveProfile(3),
        PocketEdit::ResetProfile(1),
        PocketEdit::Grid(2, Grid::any(5, 4)),
        PocketEdit::Grid(2, Grid::any(1, 1)),
        PocketEdit::GridMode(0, GridMode::Fixed),
        PocketEdit::Template(1, "chat_top"),
        PocketEdit::Template(1, "2x3"),
        PocketEdit::Density(0, Density::Compact),
        PocketEdit::Position(0, Position::Right),
        PocketEdit::AskField(0, false),
        PocketEdit::BarForChat(1),
        PocketEdit::ChatAt {
            profile: 1,
            size: Size::new(3, 2),
            room: Grid::any(4, 3),
        },
        PocketEdit::AskAt(0, AskAt::Top),
        PocketEdit::AskAt(1, AskAt::Bottom),
        PocketEdit::AddCard(1, id("agents/claude#1"), Size::WIDE),
        PocketEdit::Put {
            profile: 1,
            card: id("agenda/agenda"),
            at: At::new(2, 0),
            grow: Grow::Top,
            room: Grid::any(4, 3),
        },
        PocketEdit::Put {
            profile: 0,
            card: CardId::chat(),
            at: At::new(0, 0),
            grow: Grow::None,
            room: Grid::MOST,
        },
        PocketEdit::Put {
            profile: 0,
            card: CardId::choice(3),
            at: At::new(4, 3),
            grow: Grow::Right,
            room: Grid::any(5, 4),
        },
        PocketEdit::RemoveCard {
            profile: 2,
            slot: 3,
        },
        PocketEdit::Place {
            profile: 1,
            slot: 4,
            at: At::new(1, 2),
            size: Size::BIG,
        },
        PocketEdit::SizeOf {
            profile: 3,
            slot: 1,
            size: Size::full(4),
            room: Grid::any(4, 2),
        },
        PocketEdit::LeadOf {
            profile: 0,
            slot: 2,
            lead: Lead::Words,
        },
        PocketEdit::IconOf {
            profile: 0,
            slot: 0,
            icon: true,
        },
        PocketEdit::TintOf {
            profile: 1,
            slot: 1,
            tint: Tint::Soil,
        },
        PocketEdit::GaugeOf {
            profile: 1,
            slot: 2,
            gauge: false,
        },
        PocketEdit::ChoiceOf {
            profile: 0,
            slot: 3,
            urgent: true,
            only_urgent: true,
        },
        PocketEdit::ChoiceOf {
            profile: 0,
            slot: 2,
            urgent: false,
            only_urgent: false,
        },
        PocketEdit::Urgency(0, 3),
        PocketEdit::Tidy(1),
        PocketEdit::Trim(0),
        PocketEdit::Restore {
            profiles: Pocket::default().profiles,
            active: "work".to_string(),
        },
        PocketEdit::Open(0, Some(id("timer/timer"))),
        PocketEdit::Open(0, None),
        PocketEdit::FocusNames(1, vec!["Deep work".to_string(), "Écriture".to_string()]),
        PocketEdit::FollowFocus(true),
        PocketEdit::Shortcut(false),
        PocketEdit::ShortcutKeys(Keys::from_code("ctrl+opt+shift+7").unwrap()),
    ];
    for edit in edits {
        let input = edit.input();
        assert!(input.key.id.starts_with("pocket_"), "{input:?}");
        assert_eq!(
            PocketEdit::from_input(&input),
            Some(edit.clone()),
            "{input:?}"
        );
    }
    // Not ours, or not a value it takes.
    let input = |id: &'static str, value| crate::module::Input {
        key: ControlKey::new(id),
        value,
    };
    use crate::module::Value;
    assert_eq!(
        PocketEdit::from_input(&input("theme", Value::Pick(1))),
        None
    );
    assert_eq!(
        PocketEdit::from_input(&input(edit::key::GRID, Value::Pick(99))),
        None
    );
    assert_eq!(
        PocketEdit::from_input(&input(edit::key::TEMPLATE, Value::Text("spiral".into()))),
        None
    );
    assert_eq!(
        PocketEdit::from_input(&input(edit::key::RESTORE, Value::Text("{}".into()))),
        None
    );
    assert_eq!(
        PocketEdit::from_input(&input(
            edit::key::SHORTCUT_KEYS,
            Value::Text("shift+k".into())
        )),
        None,
        "no Shift alone"
    );
    // The edit mode's entry is the core's, not an edit.
    assert_eq!(
        PocketEdit::from_input(&input(edit::key::EDIT_MODE, Value::Press)),
        None
    );
    // An old room left out: the most a grid may be.
    let put = input(edit::key::PUT, Value::Text("a/a 1,0".into()));
    assert_eq!(
        PocketEdit::from_input(&put),
        Some(PocketEdit::Put {
            profile: 0,
            card: id("a/a"),
            at: At::new(1, 0),
            grow: Grow::None,
            room: Grid::MOST,
        })
    );
}

#[test]
fn the_ask_field_sits_under_the_cards_unless_set_over_them_and_the_edit_mode_undoes_it() {
    // Saved before it had a place, or with an unknown one: under them.
    let old: Profile =
        serde_json::from_value(serde_json::json!({"v": 3, "ask_field": true})).expect("a profile");
    assert_eq!(old.ask_at, AskAt::Bottom);
    let odd: Profile =
        serde_json::from_value(serde_json::json!({"v": 3, "ask_at": "sideways"})).unwrap();
    assert_eq!(odd.ask_at, AskAt::Bottom);
    let mut pocket = Pocket::default();
    let before = pocket.clone();
    assert!(PocketEdit::AskAt(0, AskAt::Top).apply(&mut pocket));
    assert_eq!(pocket.profiles[0].ask_at, AskAt::Top);
    let saved = serde_json::to_value(&pocket.profiles[0]).unwrap();
    assert_eq!(saved["ask_at"], "top");
    // Taken out and back, then all of it put back as it was.
    assert!(PocketEdit::AskField(0, false).apply(&mut pocket));
    assert!(!pocket.profiles[0].ask_field);
    let restore = PocketEdit::Restore {
        profiles: before.profiles.clone(),
        active: before.active.clone(),
    };
    assert!(restore.apply(&mut pocket));
    assert_eq!(pocket.profiles[0].ask_at, AskAt::Bottom);
    assert!(pocket.profiles[0].ask_field);
}

#[test]
fn the_conversation_goes_from_its_tile_to_the_line_and_back_in_one_gesture() {
    let mut pocket = Pocket::default();
    // The line taken out, a chat's tile placed 3 × 2.
    assert!(PocketEdit::AskField(0, false).apply(&mut pocket));
    let tile = |size| PocketEdit::ChatAt {
        profile: 0,
        size,
        room: Grid::MOST,
    };
    // A full pocket of four cards: the tile on rows grown on top.
    assert!(tile(Size::new(3, 2)).apply(&mut pocket));
    let held = &pocket.profiles[0];
    let at = held.chat().map(|i| held.slots[i].size);
    assert_eq!(at, Some(Size::new(3, 2)));
    assert_eq!(held.slots.len(), 5, "no card lost");
    let tiled = pocket.clone();
    assert!(tiled.profiles[0].chat().is_some());
    // To the line: the tile out and the field on, one edit (one undo).
    let line = PocketEdit::BarForChat(0);
    assert_eq!(PocketEdit::from_input(&line.input()), Some(line.clone()));
    assert!(line.apply(&mut pocket));
    assert!(pocket.profiles[0].chat().is_none());
    assert!(pocket.profiles[0].ask_field);
    // Undone: as it was.
    let undo = PocketEdit::Restore {
        profiles: tiled.profiles.clone(),
        active: tiled.active.clone(),
    };
    assert!(undo.apply(&mut pocket));
    assert_eq!(pocket, tiled);
    // And back to a tile from the line: the chat's tile, the line hidden
    // under it (the conversation shows in the tile).
    assert!(line.apply(&mut pocket));
    assert!(tile(Size::new(2, 2)).apply(&mut pocket));
    assert!(pocket.profiles[0].chat().is_some());
    let through = tile(Size::new(4, 2));
    assert_eq!(PocketEdit::from_input(&through.input()), Some(through));
}
