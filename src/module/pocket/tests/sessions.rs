use super::*;
use crate::module::pocket::place::Grown;
use crate::module::pocket::session::{MOST, Session, Snapshot};

fn moved(pocket: &mut Pocket, column: u8) {
    let edit = PocketEdit::Place {
        profile: 0,
        slot: 0,
        at: At::new(column, 0),
        size: Size::ONE,
    };
    edit.apply(pocket);
}

/// The undo as the edit mode does it: the pocket restored to a snapshot.
fn restore(pocket: &mut Pocket, snapshot: Snapshot) {
    let edit = PocketEdit::Restore {
        profiles: snapshot.profiles,
        active: snapshot.active,
    };
    let input = edit.input();
    PocketEdit::from_input(&input)
        .expect("through its input")
        .apply(pocket);
}

#[test]
fn undo_goes_back_one_gesture_at_a_time() {
    let mut pocket = Pocket::default();
    PocketEdit::Grid(0, Grid::any(3, 2)).apply(&mut pocket);
    let entry = pocket.clone();
    let mut session = Session::begin(&pocket);
    assert_eq!((session.count(), session.changed(&pocket)), (0, false));
    let mut seen = vec![pocket.clone()];
    for column in [2, 1] {
        session.record(&pocket);
        moved(&mut pocket, column);
        seen.push(pocket.clone());
    }
    session.record(&pocket);
    PocketEdit::Activate(1).apply(&mut pocket);
    assert_eq!(session.count(), 3);
    assert!(session.changed(&pocket));
    restore(&mut pocket, session.undo().unwrap());
    assert_eq!(pocket, seen[2]);
    restore(&mut pocket, session.undo().unwrap());
    assert_eq!(pocket, seen[1]);
    restore(&mut pocket, session.undo().unwrap());
    assert_eq!(pocket, entry);
    assert_eq!(session.undo(), None);
    assert!(!session.changed(&pocket));
}

#[test]
fn putting_everything_back_can_be_undone_too() {
    let mut pocket = Pocket::default();
    let mut session = Session::begin(&pocket);
    session.record(&pocket);
    PocketEdit::Tidy(0).apply(&mut pocket);
    session.record(&pocket);
    PocketEdit::RemoveCard {
        profile: 0,
        slot: 0,
    }
    .apply(&mut pocket);
    let changed = pocket.clone();
    restore(&mut pocket, session.reset(&changed).unwrap());
    assert_eq!(pocket, Pocket::default());
    // Tidy changed nothing: one gesture, then the reset.
    assert_eq!(session.count(), 2);
    // Nothing to put back: nothing recorded.
    assert_eq!(session.reset(&pocket), None);
    assert_eq!(session.count(), 2);
    restore(&mut pocket, session.undo().unwrap());
    assert_eq!(pocket, changed);
    assert_eq!(session.entry(), &Snapshot::of(&Pocket::default()));
}

#[test]
fn the_oldest_gestures_are_forgotten_past_the_most_kept() {
    let mut pocket = Pocket::default();
    let mut session = Session::begin(&pocket);
    for n in 0..MOST + 5 {
        session.record(&pocket);
        PocketEdit::Rename(0, format!("n{n}")).apply(&mut pocket);
    }
    assert_eq!(session.count(), MOST);
}

#[test]
fn a_gesture_that_changed_nothing_is_not_one_to_undo() {
    let mut pocket = Pocket::default();
    let mut session = Session::begin(&pocket);
    // A tile taken with the keys, put down where it was.
    session.record(&pocket);
    session.settle(&pocket);
    assert_eq!(session.count(), 0);
    // Taken, then taken out: one gesture.
    session.record(&pocket);
    session.record(&pocket);
    PocketEdit::RemoveCard {
        profile: 0,
        slot: 0,
    }
    .apply(&mut pocket);
    session.settle(&pocket);
    assert_eq!(session.count(), 1);
}

#[test]
fn undone_a_gesture_brings_back_what_had_been_added_to_the_grid() {
    let mut pocket = Pocket::default();
    let mut session = Session::begin(&pocket);
    let added = Grown {
        top: 1,
        ..Grown::default()
    };
    session.record(&pocket);
    session.set_grown(added);
    PocketEdit::Rename(0, "a".into()).apply(&mut pocket);
    session.record(&pocket);
    session.set_grown(Grown::default());
    PocketEdit::Rename(0, "b".into()).apply(&mut pocket);
    session.undo();
    assert_eq!(session.grown(), added);
    session.undo();
    assert_eq!(session.grown(), Grown::default());
}

#[test]
fn a_restore_brings_back_the_profiles_and_the_one_in_use_only() {
    let mut pocket = Pocket::default();
    let snapshot = Snapshot::of(&pocket);
    PocketEdit::Shortcut(false).apply(&mut pocket);
    PocketEdit::Activate(2).apply(&mut pocket);
    PocketEdit::AddProfile("New".to_string()).apply(&mut pocket);
    restore(&mut pocket, snapshot);
    assert_eq!(pocket.profiles, Pocket::default().profiles);
    assert_eq!(pocket.active, "everyday");
    // The shortcut is not the edit mode's.
    assert!(!pocket.shortcut.on);
}
