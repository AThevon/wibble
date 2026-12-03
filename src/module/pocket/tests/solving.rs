use super::*;

fn editing() -> How {
    How {
        brain: false,
        editing: true,
    }
}

#[test]
fn a_card_stays_where_it_was_put_and_a_hole_stays_empty() {
    let profile = holding(
        3,
        2,
        vec![tile("a/a", 2, 0, Size::ONE), tile("b/b", 0, 1, Size::WIDE)],
    );
    let cards = ids(&["a/a", "b/b", "c/c"]);
    let solved = solve(&profile, ROOMY, &offers(&cards, &[]), drawn());
    assert_eq!(places(&solved), ["a/a@2,0", "b/b@0,1"]);
    assert_eq!(solved.placed[1].size, Size::WIDE);
    assert_eq!(solved.empty, [At::new(0, 0), At::new(1, 0), At::new(2, 1)]);
    assert!(solved.ghosts.is_empty());
}

#[test]
fn a_card_not_offered_is_a_ghost_at_its_place_its_cells_empty_until_drawn() {
    let profile = holding(
        2,
        1,
        vec![tile("a/a", 0, 0, Size::ONE), tile("b/b", 1, 0, Size::ONE)],
    );
    let cards = ids(&["b/b"]);
    let solved = solve(&profile, ROOMY, &offers(&cards, &[]), drawn());
    assert_eq!(places(&solved), ["b/b@1,0"]);
    assert_eq!(solved.empty, [At::new(0, 0)]);
    assert_eq!(solved.left_out, [(0, id("a/a"), LeftOut::NotOffered)]);
    // Outside the edit mode too: the pocket draws a stand-in there.
    assert_eq!(solved.ghosts.len(), 1);
    assert_eq!(solved.ghosts[0].at(), At::new(0, 0));
    let edited = solve(&profile, ROOMY, &offers(&cards, &[]), editing());
    assert_eq!(edited.ghosts.len(), 1);
    assert_eq!(edited.ghosts[0].card, id("a/a"));
    assert!(edited.empty.is_empty());
}

#[test]
fn wibbles_choice_takes_the_next_cards_in_reading_order_and_never_one_twice() {
    // choice   a/a
    // choice   choice
    let profile = holding(
        2,
        2,
        vec![
            tile("choice", 1, 1, Size::ONE),
            tile("a/a", 1, 0, Size::ONE),
            tile("choice", 0, 1, Size::ONE),
            tile("choice", 0, 0, Size::ONE),
        ],
    );
    let cards = ids(&["a/a", "b/b", "c/c", "d/d"]);
    let solved = solve(&profile, ROOMY, &offers(&cards, &[]), drawn());
    assert_eq!(
        places(&solved),
        ["b/b@0,0", "a/a@1,0", "c/c@0,1", "d/d@1,1"]
    );
    assert!(matches!(solved.placed[0].source, Source::Choice(3)));
    // Fewer cards than choices: the last ones empty, ghosts while editing.
    let few = ids(&["a/a", "b/b"]);
    let solved = solve(&profile, ROOMY, &offers(&few, &[]), drawn());
    assert_eq!(places(&solved), ["b/b@0,0", "a/a@1,0"]);
    assert_eq!(solved.empty.len(), 2);
    let edited = solve(&profile, ROOMY, &offers(&few, &[]), editing());
    assert_eq!(edited.ghosts.len(), 2);
    assert!(edited.ghosts.iter().all(|g| g.card.tile() == Tile::Choice));
}

#[test]
fn the_tile_for_what_matters_now_takes_the_most_urgent_card_left_out() {
    let cards = ids(&["a/a", "b/b", "c/c", "d/d", "e/e", "f/f"]);
    let urgency = [0, 2, 0, 0, 3, 3];
    let profile = Profile::first_then("everyday");
    let solved = solve(&profile, ROOMY, &offers(&cards, &urgency), drawn());
    // `b` shows anyway; `e` and `f` tie, the first wins the last cell.
    assert_eq!(
        places(&solved),
        ["a/a@0,0", "b/b@1,0", "c/c@0,1", "e/e@1,1"]
    );
    // Not urgent enough: the order stands.
    let picky = Profile {
        urgency: 4,
        ..profile.clone()
    };
    let solved = solve(&picky, ROOMY, &offers(&cards, &urgency), drawn());
    assert_eq!(
        places(&solved),
        ["a/a@0,0", "b/b@1,0", "c/c@0,1", "d/d@1,1"]
    );
    // Kept first: the others around it in order.
    let first = holding(
        2,
        2,
        vec![
            tile("urgent", 0, 0, Size::ONE),
            tile("choice", 1, 0, Size::ONE),
            tile("choice", 0, 1, Size::ONE),
            tile("choice", 1, 1, Size::ONE),
        ],
    );
    let solved = solve(&first, ROOMY, &offers(&cards, &urgency), drawn());
    assert_eq!(
        places(&solved),
        ["e/e@0,0", "a/a@1,0", "b/b@0,1", "c/c@1,1"]
    );
}

#[test]
fn the_tile_that_shows_only_what_presses_is_empty_while_nothing_does() {
    let profile = holding(
        2,
        1,
        vec![tile("a/a", 0, 0, Size::ONE), tile("only", 1, 0, Size::ONE)],
    );
    let cards = ids(&["a/a", "b/b", "c/c"]);
    let calm = solve(&profile, ROOMY, &offers(&cards, &[]), drawn());
    assert_eq!(places(&calm), ["a/a@0,0"]);
    assert_eq!(calm.empty, [At::new(1, 0)]);
    let urgent = solve(&profile, ROOMY, &offers(&cards, &[0, 0, 5]), drawn());
    assert_eq!(places(&urgent), ["a/a@0,0", "c/c@1,0"]);
    // A card chosen urgent is shown where it is, not twice.
    let shown = solve(&profile, ROOMY, &offers(&cards, &[5, 0, 0]), drawn());
    assert_eq!(places(&shown), ["a/a@0,0"]);
}

#[test]
fn every_card_shows_once() {
    let profile = holding(
        3,
        3,
        vec![
            tile("b/b", 1, 1, Size::ONE),
            tile("urgent", 2, 2, Size::ONE),
            tile("choice", 0, 0, Size::WIDE),
            tile("choice", 2, 0, Size::ONE),
            tile("choice", 0, 1, Size::ONE),
        ],
    );
    let cards = ids(&["a/a", "b/b", "c/c", "d/d", "e/e"]);
    for urgency in [[0, 0, 0, 0, 9], [0, 9, 0, 0, 0], [9, 0, 0, 9, 0]] {
        for room in [ROOMY, Grid::any(2, 2), Grid::any(1, 1)] {
            let solved = solve(&profile, room, &offers(&cards, &urgency), drawn());
            let mut seen: Vec<&CardId> = solved.placed.iter().map(|p| &p.card).collect();
            let count = seen.len();
            seen.sort();
            seen.dedup();
            assert_eq!(seen.len(), count, "{urgency:?} {room:?}");
            assert!(count <= solved.grid.cells());
        }
    }
}

#[test]
fn a_smaller_screen_fits_the_tiles_without_saving_them() {
    // a b c d on one row, on a screen of two columns: two rows of two, in
    // reading order.
    let profile = holding(
        4,
        1,
        vec![
            tile("a/a", 0, 0, Size::ONE),
            tile("b/b", 1, 0, Size::ONE),
            tile("c/c", 2, 0, Size::ONE),
            tile("d/d", 3, 0, Size::ONE),
        ],
    );
    let cards = ids(&["a/a", "b/b", "c/c", "d/d"]);
    let solved = solve(&profile, Grid::any(2, 3), &offers(&cards, &[]), drawn());
    assert_eq!(solved.grid, Grid::any(2, 2));
    assert_eq!(
        places(&solved),
        ["a/a@0,0", "b/b@1,0", "c/c@0,1", "d/d@1,1"]
    );
    // One row only: the first two, the others told.
    let low = solve(&profile, Grid::any(2, 1), &offers(&cards, &[]), drawn());
    assert_eq!(places(&low), ["a/a@0,0", "b/b@1,0"]);
    assert_eq!(
        low.left_out,
        [
            (2, id("c/c"), LeftOut::NoRoom),
            (3, id("d/d"), LeftOut::NoRoom)
        ]
    );
    // A full-width card down to what fits.
    let wide = holding(4, 1, vec![tile("a/a", 0, 0, Size::full(4))]);
    let narrow = solve(&wide, Grid::any(2, 2), &offers(&cards, &[]), drawn());
    assert_eq!(narrow.placed[0].size, Size::ONE);
    // Nothing saved: the profile is as it was.
    assert_eq!(wide.slots[0].size, Size::full(4));
    assert!(
        solve(&wide, Grid::EMPTY, &offers(&cards, &[]), drawn())
            .placed
            .is_empty()
    );
}

#[test]
fn without_the_brain_the_chat_is_gone_and_while_editing_it_stays() {
    let profile = holding(
        3,
        2,
        vec![
            tile("a/a", 0, 0, Size::ONE),
            tile("b/b", 0, 1, Size::ONE),
            tile("chat", 1, 0, Size::BIG),
        ],
    );
    let cards = ids(&["a/a", "b/b"]);
    let on = How {
        brain: true,
        editing: false,
    };
    let with = solve(&profile, ROOMY, &offers(&cards, &[]), on);
    assert_eq!(with.chat, Some((At::new(1, 0), Size::BIG)));
    assert_eq!(with.grid, Grid::any(3, 2));
    assert!(with.empty.is_empty());
    let off = solve(&profile, ROOMY, &offers(&cards, &[]), drawn());
    assert_eq!(off.chat, None);
    assert_eq!(off.grid, Grid::any(1, 2));
    assert_eq!(places(&off), ["a/a@0,0", "b/b@0,1"]);
    let edited = solve(&profile, ROOMY, &offers(&cards, &[]), editing());
    assert_eq!(edited.chat, Some((At::new(1, 0), Size::BIG)));
    assert_eq!(edited.grid, Grid::any(3, 2));
}

#[test]
fn a_lone_last_card_of_two_columns_goes_across_both_outside_the_edit_mode() {
    // Four choices, three cards to show: the fourth cell is empty.
    let profile = holding(
        2,
        2,
        vec![
            tile("choice", 0, 0, Size::ONE),
            tile("choice", 1, 0, Size::ONE),
            tile("choice", 0, 1, Size::ONE),
            tile("choice", 1, 1, Size::ONE),
        ],
    );
    let cards = ids(&["a/a", "b/b", "c/c"]);
    let solved = solve(&profile, ROOMY, &offers(&cards, &[]), drawn());
    assert_eq!(solved.spots()[2], (0, 1, Size::WIDE));
    let edited = solve(&profile, ROOMY, &offers(&cards, &[]), editing());
    assert_eq!(edited.spots()[2], (0, 1, Size::ONE));
    // A lone card stays in one.
    let one = solve(&profile, ROOMY, &offers(&cards[..1], &[]), drawn());
    assert_eq!(one.spots(), [(0, 0, Size::ONE)]);
    // A hole left on purpose beside it stays a hole.
    let mut holed = profile.clone();
    holed.slots.pop();
    let solved = solve(&holed, ROOMY, &offers(&cards, &[]), drawn());
    assert_eq!(solved.spots()[2], (0, 1, Size::ONE));
    assert_eq!(solved.holes, [At::new(1, 1)]);
}

#[test]
fn the_arrows_move_to_the_nearest_tile_or_cell_on_their_side() {
    let profile = holding(
        3,
        2,
        vec![
            tile("a/a", 0, 0, Size::WIDE),
            tile("b/b", 2, 0, Size::TALL),
            tile("c/c", 0, 1, Size::ONE),
            tile("d/d", 1, 1, Size::ONE),
        ],
    );
    let cards = ids(&["a/a", "b/b", "c/c", "d/d"]);
    // a a b
    // c d b
    let placed = solve(&profile, ROOMY, &offers(&cards, &[]), drawn()).placed;
    let at = |card: &str| placed.iter().position(|p| p.card == id(card)).unwrap();
    use Direction::*;
    assert_eq!(step(&placed, at("a/a"), Right), Some(at("b/b")));
    assert_eq!(step(&placed, at("a/a"), Down), Some(at("c/c")));
    assert_eq!(step(&placed, at("d/d"), Up), Some(at("a/a")));
    assert_eq!(step(&placed, at("d/d"), Right), Some(at("b/b")));
    assert_eq!(step(&placed, at("b/b"), Left), Some(at("a/a")));
    assert_eq!(step(&placed, at("c/c"), Left), None);
    assert_eq!(step(&placed, at("b/b"), Down), None);
    assert_eq!(step(&placed, 9, Down), None);
    // The edit mode's "+" cells are spans too.
    let spans = [(0, 0, 1, 1), (1, 0, 1, 1), (0, 1, 2, 1)];
    assert_eq!(step_spans(&spans, 0, Right), Some(1));
    assert_eq!(step_spans(&spans, 1, Down), Some(2));
    assert_eq!(step_spans(&spans, 2, Up), Some(0));
}

#[test]
fn solving_a_full_grid_is_cheap() {
    let mut profile = holding(5, 4, Vec::new());
    place::fill_with_choices(&mut profile);
    profile.slots[19].urgent = true;
    let cards: Vec<CardId> = (0..30).map(|n| id(&format!("m/c{n}"))).collect();
    let urgency: Vec<u8> = (0..30).map(|n| u8::from(n % 7 == 0)).collect();
    let offered = offers(&cards, &urgency);
    let start = std::time::Instant::now();
    for _ in 0..100 {
        let solved = solve(&profile, Grid::any(3, 2), &offered, drawn());
        assert_eq!(solved.placed.len(), 6);
    }
    // A hundred solves well under a hundred milliseconds, even unoptimized.
    assert!(start.elapsed().as_millis() < 500, "{:?}", start.elapsed());
}
