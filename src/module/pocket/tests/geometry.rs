use super::*;
use crate::module::pocket::place::*;

/// "card@column,row:CxR" of each tile, in slot order.
fn layout(slots: &[Slot]) -> Vec<String> {
    slots
        .iter()
        .map(|s| {
            let at = s.at.map_or("-".to_string(), At::code);
            format!("{}@{at}:{}", s.card.as_str(), s.size.code())
        })
        .collect()
}

#[test]
fn the_free_cells_and_the_holes_are_those_no_tile_covers() {
    let profile = holding(
        3,
        2,
        vec![tile("a/a", 0, 0, Size::WIDE), tile("b/b", 2, 0, Size::TALL)],
    );
    assert_eq!(
        free_cells(&profile.slots, profile.grid),
        [At::new(0, 1), At::new(1, 1)]
    );
    assert!(holes(&profile));
    assert!(free_at(
        &profile.slots,
        At::new(0, 1),
        Size::WIDE,
        profile.grid,
        None
    ));
    assert!(!free_at(
        &profile.slots,
        At::new(1, 1),
        Size::WIDE,
        profile.grid,
        None
    ));
    // Its own cells are free to it.
    assert!(free_at(
        &profile.slots,
        At::new(0, 0),
        Size::WIDE,
        profile.grid,
        Some(0)
    ));
    assert!(!free_at(
        &profile.slots,
        At::new(1, 0),
        Size::WIDE,
        profile.grid,
        Some(0)
    ));
    assert!(!holes(&Profile::first("everyday")));
}

#[test]
fn the_nearest_free_place_counts_rows_a_shade_farther_and_breaks_ties_in_reading_order() {
    let slots = vec![tile("a/a", 1, 1, Size::ONE)];
    let grid = Grid::any(3, 3);
    // Left and right of it alike: the first in reading order.
    assert_eq!(
        nearest_free(&slots, At::new(1, 1), Size::ONE, grid),
        Some(At::new(0, 1))
    );
    // Across before down.
    let slots = vec![tile("a/a", 1, 1, Size::ONE), tile("b/b", 0, 1, Size::ONE)];
    assert_eq!(
        nearest_free(&slots, At::new(1, 1), Size::ONE, grid),
        Some(At::new(2, 1))
    );
    assert_eq!(
        nearest_free(&slots, At::new(0, 0), Size::new(4, 1), grid),
        None
    );
}

#[test]
fn each_tile_has_its_sizes_and_the_chat_two_by_two_at_least() {
    let grid = Grid::any(4, 3);
    assert_eq!(
        allowed(Tile::Card, grid),
        [Size::ONE, Size::WIDE, Size::TALL, Size::BIG, Size::full(4)]
    );
    assert_eq!(allowed(Tile::Choice, grid), [Size::ONE, Size::WIDE]);
    assert_eq!(
        allowed(Tile::Chat, Grid::any(3, 2)),
        [Size::BIG, Size::new(3, 2)]
    );
    assert!(allowed(Tile::Chat, Grid::any(1, 4)).is_empty());
    // In two columns, full width is wide.
    assert_eq!(
        allowed(Tile::Card, Grid::any(2, 1)),
        [Size::ONE, Size::WIDE]
    );
    assert_eq!(least(Tile::Chat), Size::BIG);
    assert_eq!(least(Tile::Card), Size::ONE);
    // A grip dragged snaps to the nearest size allowed.
    assert_eq!(snap(Tile::Card, grid, Size::new(3, 1)), Size::WIDE);
    assert_eq!(snap(Tile::Card, grid, Size::new(4, 2)), Size::full(4));
    assert_eq!(snap(Tile::Choice, grid, Size::BIG), Size::WIDE);
    assert_eq!(snap(Tile::Chat, grid, Size::ONE), Size::BIG);
}

#[test]
fn a_tile_put_on_others_sends_them_to_the_nearest_free_place_the_biggest_first() {
    // a a b
    // c . .
    let slots = vec![
        tile("a/a", 0, 0, Size::WIDE),
        tile("b/b", 2, 0, Size::ONE),
        tile("c/c", 0, 1, Size::ONE),
    ];
    let grid = Grid::any(3, 2);
    // c onto a: a goes to the free row below, as near as it can.
    let moved = push_place(&slots, 2, At::new(0, 0), Size::ONE, grid).unwrap();
    assert_eq!(
        layout(&moved),
        ["a/a@0,1:2x1", "b/b@2,0:1x1", "c/c@0,0:1x1"]
    );
    // A big card where there is no room left for a whole: shrunk to one
    // cell.
    let full = vec![
        tile("a/a", 0, 0, Size::BIG),
        tile("b/b", 2, 0, Size::ONE),
        tile("c/c", 2, 1, Size::ONE),
    ];
    let moved = push_place(&full, 1, At::new(1, 0), Size::TALL, grid).unwrap();
    assert_eq!(
        layout(&moved),
        ["a/a@0,0:1x1", "b/b@1,0:1x2", "c/c@2,1:1x1"]
    );
    // No place for one of them: nothing.
    let packed = vec![tile("a/a", 0, 0, Size::ONE), tile("b/b", 1, 0, Size::ONE)];
    assert_eq!(
        push_place(&packed, 0, At::new(0, 0), Size::WIDE, Grid::any(2, 1)),
        None
    );
    // Past the grid: nothing.
    assert_eq!(push_place(&slots, 0, At::new(2, 0), Size::WIDE, grid), None);
    assert_eq!(push_place(&slots, 9, At::new(0, 0), Size::ONE, grid), None);
}

#[test]
fn put_adds_a_card_where_asked_and_moves_one_already_there() {
    let profile = holding(3, 2, vec![tile("a/a", 0, 0, Size::ONE)]);
    let put_at =
        |card: &str, at: At| put(&profile, &id(card), at, Grow::None, ROOMY).expect("a place");
    let added = put_at("b/b", At::new(2, 1));
    assert_eq!(layout(&added.slots), ["a/a@0,0:1x1", "b/b@2,1:1x1"]);
    assert!(!added.moved);
    // Already in the pocket: moved, not shown twice.
    let moved = put_at("a/a", At::new(1, 1));
    assert_eq!(layout(&moved.slots), ["a/a@1,1:1x1"]);
    assert!(moved.moved);
    // On a card with nothing free around: it lands there, the card makes
    // room; the grid grows only when that gives it a place.
    let next = put_at("b/b", At::new(0, 0));
    assert_eq!(layout(&next.slots), ["a/a@1,0:1x1", "b/b@0,0:1x1"]);
    assert_eq!(next.grid, Grid::any(3, 2));
    // Wibble's choice: a new tile each time.
    let choice = put(
        &profile,
        &CardId::choice(0),
        At::new(1, 0),
        Grow::None,
        ROOMY,
    )
    .unwrap();
    let again = Profile {
        slots: choice.slots.clone(),
        ..profile.clone()
    };
    let twice = put(&again, &CardId::choice(0), At::new(2, 0), Grow::None, ROOMY).unwrap();
    assert_eq!(
        layout(&twice.slots),
        [
            "a/a@0,0:1x1",
            "pocket/choice@1,0:1x1",
            "pocket/choice#1@2,0:1x1"
        ]
    );
}

#[test]
fn the_chat_needs_two_by_two() {
    let small = holding(3, 1, vec![tile("a/a", 0, 0, Size::ONE)]);
    let fixed = Profile {
        mode: GridMode::Fixed,
        ..small.clone()
    };
    // A fixed grid of one row: no place.
    assert_eq!(
        put(&fixed, &CardId::chat(), At::new(1, 0), Grow::None, ROOMY),
        None
    );
    // A free one grows a row for it.
    let grown = put(&small, &CardId::chat(), At::new(1, 0), Grow::None, ROOMY).unwrap();
    assert_eq!(grown.grid, Grid::any(3, 2));
    assert_eq!(layout(&grown.slots), ["a/a@0,0:1x1", "pocket/chat@1,0:2x2"]);
    // Not past the room.
    assert_eq!(
        put(
            &small,
            &CardId::chat(),
            At::new(1, 0),
            Grow::None,
            Grid::any(3, 1)
        ),
        None
    );
}

#[test]
fn the_crown_grows_a_row_on_top_or_a_column_on_the_right_within_the_room() {
    let profile = holding(
        2,
        1,
        vec![tile("a/a", 0, 0, Size::ONE), tile("b/b", 1, 0, Size::ONE)],
    );
    let top = grow(&profile, Grow::Top, ROOMY).unwrap();
    assert_eq!(top.grid, Grid::any(2, 2));
    assert_eq!(layout(&top.slots), ["a/a@0,1:1x1", "b/b@1,1:1x1"]);
    let right = grow(&profile, Grow::Right, ROOMY).unwrap();
    assert_eq!(right.grid, Grid::any(3, 1));
    assert_eq!(layout(&right.slots), ["a/a@0,0:1x1", "b/b@1,0:1x1"]);
    // The screen holds no more: none.
    assert_eq!(grow(&profile, Grow::Top, Grid::any(2, 1)), None);
    assert_eq!(grow(&profile, Grow::Right, Grid::any(2, 9)), None);
    // Never past five columns, four rows.
    let most = holding(5, 4, Vec::new());
    assert_eq!(grow(&most, Grow::Right, ROOMY), None);
    assert_eq!(grow(&most, Grow::Top, ROOMY), None);
    // Put through the crown: in the new row.
    let put = put(&profile, &id("c/c"), At::new(1, 0), Grow::Top, ROOMY).unwrap();
    assert_eq!(put.grid, Grid::any(2, 2));
    assert_eq!(
        layout(&put.slots),
        ["a/a@0,1:1x1", "b/b@1,1:1x1", "c/c@1,0:1x1"]
    );
}

#[test]
fn a_tile_made_bigger_pushes_the_others_or_grows_a_free_grid() {
    let profile = holding(
        2,
        2,
        vec![
            tile("a/a", 0, 0, Size::ONE),
            tile("b/b", 1, 0, Size::ONE),
            tile("c/c", 0, 1, Size::ONE),
        ],
    );
    let (slots, grid) = resize(&profile, 0, Size::WIDE, ROOMY).unwrap();
    assert_eq!(grid, Grid::any(2, 2));
    assert_eq!(
        layout(&slots),
        ["a/a@0,0:2x1", "b/b@1,1:1x1", "c/c@0,1:1x1"]
    );
    // No room for the others: the free grid grows a row for them.
    let (slots, grid) = resize(&profile, 0, Size::BIG, ROOMY).unwrap();
    assert_eq!(grid, Grid::any(2, 3));
    assert_eq!(
        layout(&slots),
        ["a/a@0,0:2x2", "b/b@1,2:1x1", "c/c@0,2:1x1"]
    );
    // A row is all it grows: no room for three others.
    let full = Profile {
        slots: vec![
            tile("a/a", 0, 0, Size::ONE),
            tile("b/b", 1, 0, Size::ONE),
            tile("c/c", 0, 1, Size::ONE),
            tile("d/d", 1, 1, Size::ONE),
        ],
        ..profile.clone()
    };
    assert_eq!(resize(&full, 0, Size::BIG, ROOMY), None);
    // Past the edge: the grid grows by what it passes.
    let (_, grid) = resize(&full, 1, Size::WIDE, ROOMY).unwrap();
    assert_eq!(grid, Grid::any(3, 2));
    let (slots, grid) = resize(&full, 1, Size::new(3, 1), ROOMY).unwrap();
    assert_eq!(grid, Grid::any(4, 2));
    assert_eq!(slots[1].at, Some(At::new(1, 0)));
    // Fixed, or no room on the screen: none.
    let fixed = Profile {
        mode: GridMode::Fixed,
        ..full.clone()
    };
    assert_eq!(resize(&fixed, 0, Size::new(3, 1), ROOMY), None);
    assert_eq!(resize(&profile, 0, Size::BIG, Grid::any(2, 2)), None);
}

#[test]
fn a_smaller_grid_keeps_moves_shrinks_and_loses() {
    let slots = vec![
        tile("a/a", 0, 0, Size::ONE),
        tile("b/b", 2, 0, Size::ONE),
        tile("c/c", 0, 1, Size::full(3)),
        tile("chat", 3, 0, Size::BIG),
    ];
    let (kept, lost) = fit_into(&slots, Grid::any(2, 2));
    // a kept, b to the nearest free, c down to one cell, the chat lost.
    assert_eq!(layout(&kept), ["a/a@0,0:1x1", "b/b@1,0:1x1", "c/c@0,1:1x1"]);
    assert_eq!(layout(&lost), ["pocket/chat@3,0:2x2"]);
    // A tile without a place takes the first free one; one with a place
    // keeps it first.
    let slots = vec![Slot::new(id("n/n")), tile("a/a", 0, 0, Size::ONE)];
    let (kept, lost) = fit_into(&slots, Grid::any(2, 1));
    assert_eq!(layout(&kept), ["n/n@1,0:1x1", "a/a@0,0:1x1"]);
    assert!(lost.is_empty());
}

#[test]
fn tidy_closes_the_holes_in_reading_order_and_gives_back_the_empty_edges() {
    let mut profile = holding(
        3,
        3,
        vec![
            tile("c/c", 2, 2, Size::ONE),
            tile("a/a", 1, 0, Size::ONE),
            tile("b/b", 0, 1, Size::WIDE),
        ],
    );
    compact(&mut profile);
    assert_eq!(profile.grid, Grid::any(3, 2));
    assert_eq!(
        layout(&profile.slots),
        ["c/c@0,1:1x1", "a/a@0,0:1x1", "b/b@1,0:2x1"]
    );
    // Fixed: closed, the grid kept.
    let mut fixed = holding(3, 3, vec![tile("a/a", 2, 2, Size::ONE)]);
    fixed.mode = GridMode::Fixed;
    compact(&mut fixed);
    assert_eq!(fixed.grid, Grid::any(3, 3));
    assert_eq!(layout(&fixed.slots), ["a/a@0,0:1x1"]);
}

#[test]
fn done_gives_back_every_empty_edge_never_below_one_cell() {
    let mut profile = holding(4, 4, vec![tile("a/a", 1, 1, Size::WIDE)]);
    trim_all(&mut profile);
    assert_eq!(profile.grid, Grid::any(2, 1));
    assert_eq!(layout(&profile.slots), ["a/a@0,0:2x1"]);
    // A hole inside stays.
    let mut holed = holding(
        3,
        1,
        vec![tile("a/a", 0, 0, Size::ONE), tile("b/b", 2, 0, Size::ONE)],
    );
    trim_all(&mut holed);
    assert_eq!(holed.grid, Grid::any(3, 1));
    // An empty pocket keeps its grid; a fixed one keeps all.
    let mut empty = holding(3, 2, Vec::new());
    trim_all(&mut empty);
    assert_eq!(empty.grid, Grid::any(3, 2));
    let mut fixed = holding(4, 4, vec![tile("a/a", 1, 1, Size::ONE)]);
    fixed.mode = GridMode::Fixed;
    trim_all(&mut fixed);
    assert_eq!(fixed.grid, Grid::any(4, 4));
}

#[test]
fn only_what_a_gesture_added_folds_back_at_once_when_it_is_empty() {
    // A row added on top for a card, the card taken out: the row goes.
    let start = holding(
        2,
        1,
        vec![tile("a/a", 0, 0, Size::ONE), tile("b/b", 1, 0, Size::ONE)],
    );
    let put = put(
        &start,
        &CardId("c/c".into()),
        At::new(1, 0),
        Grow::Top,
        ROOMY,
    )
    .unwrap();
    assert_eq!((put.grid, put.top), (Grid::any(2, 2), 1));
    let grown = Grown::default().with(start.grid, put.grid, put.top);
    assert_eq!(
        grown,
        Grown {
            top: 1,
            bottom: 0,
            right: 0
        }
    );
    let mut with = Profile {
        grid: put.grid,
        slots: put.slots,
        ..start.clone()
    };
    // Still held: nothing goes.
    assert_eq!(fold(&mut with.clone(), grown), grown);
    with.slots.retain(|s| s.card.as_str() != "c/c");
    assert_eq!(fold(&mut with, grown), Grown::default());
    assert_eq!(with, start);
    // A column emptied by a move, none added: it stays until Done.
    let mut moved = holding(
        3,
        2,
        vec![
            tile("b/b", 1, 0, Size::ONE),
            tile("c/c", 2, 0, Size::ONE),
            tile("d/d", 1, 1, Size::ONE),
            tile("a/a", 2, 1, Size::ONE),
        ],
    );
    let kept = moved.clone();
    assert_eq!(fold(&mut moved, Grown::default()), Grown::default());
    assert_eq!(moved, kept);
    // A column added on the right then emptied: it goes, the others stay.
    let mut wide = holding(
        3,
        2,
        vec![tile("a/a", 1, 0, Size::ONE), tile("b/b", 1, 1, Size::ONE)],
    );
    let added = Grown {
        right: 1,
        ..Grown::default()
    };
    assert_eq!(fold(&mut wide, added), Grown::default());
    assert_eq!(wide.grid, Grid::any(2, 2));
    assert_eq!(layout(&wide.slots), ["a/a@1,0:1x1", "b/b@1,1:1x1"]);
    // Read back from its input.
    assert_eq!(Grown::from_code(&added.code()), Some(added));
}

#[test]
fn the_chat_put_on_the_crown_s_top_row_grows_the_grid_by_its_rows() {
    let full = holding(
        2,
        2,
        vec![
            tile("a/a", 0, 0, Size::ONE),
            tile("b/b", 1, 0, Size::ONE),
            tile("c/c", 0, 1, Size::ONE),
            tile("d/d", 1, 1, Size::ONE),
        ],
    );
    let put = put(&full, &CardId::chat(), At::new(0, 0), Grow::Top, ROOMY).unwrap();
    assert_eq!((put.grid, put.top), (Grid::any(2, 4), 2));
    let chat = put.slots.iter().find(|s| s.tile() == Tile::Chat).unwrap();
    assert_eq!((chat.at, chat.size), (Some(At::new(0, 0)), Size::BIG));
    // No room for two rows more: no place.
    assert_eq!(
        super::super::place::put(
            &full,
            &CardId::chat(),
            At::new(0, 0),
            Grow::Top,
            Grid::any(2, 3)
        ),
        None
    );
}

#[test]
fn a_choice_without_a_place_comes_back_rather_than_one_more() {
    let mut profile = holding(2, 1, vec![tile("a/a", 0, 0, Size::ONE)]);
    profile.slots.push(Slot::new(CardId::choice(3)));
    let put = put(
        &profile,
        &CardId::choice(0),
        At::new(1, 0),
        Grow::None,
        ROOMY,
    )
    .unwrap();
    assert_eq!(
        layout(&put.slots),
        ["a/a@0,0:1x1", "pocket/choice#3@1,0:1x1"]
    );
}

#[test]
fn without_the_brain_the_chat_gives_its_columns_back_to_the_cards() {
    // a [chat] b
    // c [chat] d
    let slots = vec![
        tile("a/a", 0, 0, Size::ONE),
        tile("chat", 1, 0, Size::BIG),
        tile("b/b", 3, 0, Size::ONE),
        tile("c/c", 0, 1, Size::ONE),
        tile("d/d", 3, 1, Size::ONE),
    ];
    let (cards, grid) = collapse_chat(&slots, Grid::any(4, 2), GridMode::Free);
    assert_eq!(grid, Grid::any(2, 2));
    assert_eq!(
        layout(&cards),
        ["a/a@0,0:1x1", "b/b@1,0:1x1", "c/c@0,1:1x1", "d/d@1,1:1x1"]
    );
    // On top: its rows go, the row under it stays, and of the columns
    // only those a card holds.
    let top = vec![
        tile("chat", 0, 0, Size::new(3, 2)),
        tile("a/a", 0, 2, Size::ONE),
        tile("b/b", 2, 2, Size::ONE),
    ];
    let (cards, grid) = collapse_chat(&top, Grid::any(3, 3), GridMode::Fixed);
    assert_eq!(grid, Grid::any(2, 1));
    assert_eq!(layout(&cards), ["a/a@0,0:1x1", "b/b@1,0:1x1"]);
    // A column outside the chat stays, empty or not.
    let beside = vec![tile("chat", 0, 0, Size::BIG), tile("a/a", 0, 2, Size::ONE)];
    let (_, grid) = collapse_chat(&beside, Grid::any(3, 3), GridMode::Fixed);
    assert_eq!(grid, Grid::any(2, 1));
    // No chat: as it was.
    let (same, grid) = collapse_chat(&slots[..1], Grid::any(4, 2), GridMode::Free);
    assert_eq!((same.len(), grid), (1, Grid::any(4, 2)));
    // Put by hand in a corner, the cards around it in an L: its rows and
    // columns stay, the cards close up over its place.
    let corner = vec![
        tile("chat", 0, 0, Size::BIG),
        tile("a/a", 2, 0, Size::ONE),
        tile("b/b", 2, 1, Size::ONE),
        tile("c/c", 0, 2, Size::ONE),
        tile("d/d", 1, 2, Size::ONE),
        tile("e/e", 2, 2, Size::ONE),
    ];
    let (cards, grid) = collapse_chat(&corner, Grid::any(3, 3), GridMode::Free);
    assert_eq!(grid, Grid::any(3, 2));
    assert_eq!(
        layout(&cards),
        [
            "a/a@0,0:1x1",
            "b/b@1,0:1x1",
            "c/c@2,0:1x1",
            "d/d@0,1:1x1",
            "e/e@1,1:1x1"
        ]
    );
    let fixed = corner.clone();
    let (cards, grid) = collapse_chat(&fixed, Grid::any(3, 3), GridMode::Fixed);
    assert_eq!(grid, Grid::any(3, 3));
    assert!(
        cards.iter().all(|s| s.at.is_some_and(|at| at.row < 2)),
        "{:?}",
        layout(&cards)
    );
}

#[test]
fn the_free_cells_take_wibbles_choice_as_the_pocket_used_to_fill_them() {
    let mut profile = holding(2, 2, vec![tile("a/a", 1, 0, Size::ONE)]);
    fill_with_choices(&mut profile);
    assert_eq!(
        layout(&profile.slots),
        [
            "a/a@1,0:1x1",
            "pocket/choice@0,0:1x1",
            "pocket/choice#1@0,1:1x1",
            "pocket/choice#2@1,1:1x1"
        ]
    );
}

#[test]
fn a_template_keeps_what_fits_in_reading_order_and_says_what_it_takes_out() {
    use crate::module::pocket::template::{TEMPLATES, Template, plan};
    assert_eq!(TEMPLATES.len(), 11);
    assert!(TEMPLATES[..7].iter().map(|t| t.grid).eq(Grid::CHOICES));
    let work = Profile::first("work");
    // The chat on the right: the six tiles of three by two in the two
    // columns left of it, four of them kept.
    let right = Template::of("chat_right").unwrap();
    let (kept, lost) = plan(&work, &right);
    assert_eq!(
        layout(&kept),
        [
            "pocket/chat@2,0:2x2",
            "agenda/agenda@0,0:1x1",
            "reminders/reminders@1,0:1x1",
            "timer/timer@0,1:1x1",
            "agents/claude@1,1:1x1"
        ]
    );
    assert_eq!(lost.len(), 2);
    // Alone: everything but the chat out; back to cards: the chat a tile
    // like the others, kept where it fits.
    let (kept, lost) = plan(&work, &Template::of("chat_alone").unwrap());
    assert_eq!((kept.len(), lost.len()), (1, 6));
    let chatty = Profile {
        grid: right.grid,
        slots: plan(&work, &right).0,
        ..work.clone()
    };
    let (kept, lost) = plan(&chatty, &Template::of("2x2").unwrap());
    assert_eq!(kept.len(), 4);
    assert!(lost.iter().any(|s| s.tile() == Tile::Chat));
    let (kept, _) = plan(&chatty, &Template::of("4x3").unwrap());
    assert!(kept.iter().any(|s| s.tile() == Tile::Chat));
    assert_eq!(Template::of("nope"), None);
    assert_eq!(
        Template::of("chat_top").unwrap().name(&tr(Lang::Fr)),
        "Discussion en haut"
    );
    assert_eq!(Template::of("3x2").unwrap().name(&tr(Lang::Fr)), "3 × 2");
}
