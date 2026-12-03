use std::time::Instant;

use super::{CARD, MAX_CHARS, Note, NotePrefs, ON, TEXT, on_card, tidy};
use crate::module::{Block, Card, Module, Panel, Part, SheetSize, StickyNote, Tone, Value};
use crate::modules::testing::{TestHost, outline, press};

fn started(host: &mut TestHost) -> Note {
    let mut note = Note::new();
    note.start(host);
    note
}

fn card(note: &Note, host: &TestHost) -> Card {
    note.cards(&host.tr).into_iter().next().expect("a card")
}

/// What the panel's editor holds.
fn written(note: &Note, host: &TestHost) -> String {
    match note.panel(&host.tr).expect("a panel").blocks.as_slice() {
        [Block::Note(note)] => note.value.clone(),
        other => panic!("not a sticky note alone: {other:?}"),
    }
}

#[test]
fn an_empty_note_invites_to_write_one() {
    let mut host = TestHost::new("note");
    let note = started(&mut host);
    assert_eq!(
        card(&note, &host),
        Card {
            art: Default::default(),
            key: CARD,
            title: "Sticky note".to_string(),
            reading: "Nothing noted yet".to_string(),
            detail: Some("Click to write one".to_string()),
            tone: Tone::Calm,
            urgency: 0,
            actions: Vec::new(),
        }
    );
    assert_eq!(
        note.panel(&host.tr),
        Some(Panel {
            size: SheetSize::of(296.0, 280.0),
            title: "Sticky note".to_string(),
            blocks: vec![Block::Note(StickyNote {
                key: TEXT,
                label: "Sticky note".to_string(),
                hint: "Water the basil".to_string(),
                value: String::new(),
                max: 280,
                clear: "Clear".to_string(),
            })],
            per_card: Vec::new(),
        })
    );
    // Settings keep the switch alone: the note is written in its panel.
    assert_eq!(
        outline(&note.settings(&host.tr)),
        "== Services: Sticky note (main: on)\n\
         Tile Note Tools On: none\n\
         Switch on=true on: Keep a sticky note | Up to 280 characters.\n\
         Link Page(Layout): Its card in the pocket | Edit the pocket to put it there: adding it \
         turns this on too.\n"
    );
}

#[test]
fn a_note_written_is_saved_and_shown() {
    let mut host = TestHost::new("note");
    let mut note = started(&mut host);
    let text = "  Call the plumber\n".to_string();
    press(&mut note, &mut host, TEXT, Value::Text(text));
    assert_eq!(card(&note, &host).reading, "Call the plumber");
    assert_eq!(card(&note, &host).detail, None);
    assert_eq!(written(&note, &host), "Call the plumber");
    assert_eq!(host.changed, [Part::Cards], "the cards and the panel");
    let (saved, _) = host.prefs.read::<NotePrefs>("note");
    assert_eq!(saved.text, "Call the plumber");
    // The same text again (saved twice) changes nothing.
    press(
        &mut note,
        &mut host,
        TEXT,
        Value::Text("Call the plumber ".into()),
    );
    assert_eq!(host.changed.len(), 1);
    // It comes back after a restart.
    let again = started(&mut host);
    assert_eq!(card(&again, &host).reading, "Call the plumber");
    assert_eq!(written(&again, &host), "Call the plumber");
    // Wiped, the card invites again.
    press(&mut note, &mut host, TEXT, Value::Text("   ".into()));
    assert_eq!(card(&note, &host).reading, "Nothing noted yet");
}

#[test]
fn the_card_shows_the_first_line_and_the_rest_under_it() {
    let (reading, detail) = on_card("Shopping\nOat milk, eggs\nCoffee beans").unwrap();
    assert_eq!(reading, "Shopping");
    assert_eq!(
        detail.as_deref(),
        Some("Oat milk, eggs\u{a0}· Coffee beans")
    );
    // Empty lines before it are skipped, runs of spaces read as one.
    assert_eq!(
        on_card("\n\n  Milk   and  bread \n"),
        Some(("Milk and bread".to_string(), None))
    );
    assert_eq!(on_card(" \n "), None);
}

#[test]
fn a_long_line_is_cut_between_words() {
    let text = "Buy oat milk, eggs and a small bag of coffee beans on the way home tonight\n\
                and call Grandma back about Sunday lunch, and the plumber about the sink too";
    let (reading, detail) = on_card(text).unwrap();
    assert_eq!(reading, "Buy oat milk, eggs and a small…");
    assert!(reading.chars().count() <= 32);
    let detail = detail.unwrap();
    assert_eq!(detail, "and call Grandma back about Sunday lunch, and the…");
    assert!(detail.chars().count() <= 52);
    let (_, lines) = on_card("Shopping\n\n  milk \n eggs").unwrap();
    assert_eq!(lines.as_deref(), Some("milk\u{a0}· eggs"), "empty lines go");
    // A line that holds stays whole.
    let (reading, _) = on_card("Pick up the parcel at the post").unwrap();
    assert_eq!(reading, "Pick up the parcel at the post");
}

#[test]
fn a_word_too_long_is_cut_inside() {
    let word = "a".repeat(40);
    let (reading, detail) = on_card(&word).unwrap();
    assert_eq!(reading.chars().count(), 32);
    assert!(reading.ends_with('…'));
    assert_eq!(detail, None);
    // Characters, not bytes.
    let accents = "é".repeat(40);
    let (reading, _) = on_card(&accents).unwrap();
    assert_eq!(reading.chars().count(), 32);
}

#[test]
fn a_note_is_kept_short() {
    let long = "word ".repeat(100);
    assert_eq!(
        tidy(&long).chars().count(),
        MAX_CHARS - 1,
        "no space at the end"
    );
    assert_eq!(tidy("  hi  "), "hi");
    assert_eq!(tidy(&"é".repeat(400)).chars().count(), MAX_CHARS);
    // Its lines are kept.
    assert_eq!(tidy("Shopping\n- milk\n"), "Shopping\n- milk");
}

#[test]
fn off_takes_the_card_and_the_panel_but_keeps_the_note() {
    let mut host = TestHost::new("note");
    let mut note = started(&mut host);
    press(
        &mut note,
        &mut host,
        TEXT,
        Value::Text("Tea at four".into()),
    );
    press(&mut note, &mut host, ON, Value::Set(false));
    assert!(note.cards(&host.tr).is_empty());
    assert_eq!(note.panel(&host.tr), None);
    assert_eq!(outline(&note.settings(&host.tr)).lines().count(), 4);
    press(&mut note, &mut host, ON, Value::Set(false));
    assert_eq!(host.changed.len(), 3, "a repeat changes nothing");
    press(&mut note, &mut host, ON, Value::Set(true));
    assert_eq!(card(&note, &host).reading, "Tea at four");
    note.poll(&mut host, Instant::now());
    assert_eq!(host.changed.len(), 5, "polling says nothing");
}

#[test]
fn it_speaks_french() {
    let mut host = TestHost::new("note").french();
    let note = started(&mut host);
    let shown = card(&note, &host);
    assert_eq!(shown.title, "Pense-bête");
    assert_eq!(shown.reading, "Rien de noté");
    assert_eq!(shown.detail.as_deref(), Some("Cliquez pour noter"));
    let panel = note.panel(&host.tr).unwrap();
    assert_eq!(panel.title, "Pense-bête");
    assert!(matches!(
        &panel.blocks[0],
        Block::Note(note) if note.label == "Pense-bête"
            && note.hint == "Arroser le basilic"
            && note.clear == "Effacer"
    ));
}

#[test]
fn a_card_placed_big_shows_the_lines_after_the_first() {
    let mut host = TestHost::new("note");
    let mut note = Note::new();
    note.start(&mut host);
    press(
        &mut note,
        &mut host,
        TEXT,
        Value::Text("Shopping\nEggs\n\nCoffee".into()),
    );
    assert_eq!(
        note.card_more(CARD, &host.tr),
        [Block::Say("Eggs\nCoffee".into())]
    );
}
