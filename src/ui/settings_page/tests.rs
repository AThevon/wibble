use super::*;
use crate::module::{Shelf, Tile};

fn looks() -> Section {
    Section::new(
        Page::Looks,
        "Looks",
        vec![
            Control::Pick {
                key: ControlKey::new("theme"),
                title: "Colours".into(),
                options: vec!["Matcha".into(), "Peach".into()],
                chosen: Some(1),
                about: None,
                style: PickStyle::Swatches,
            },
            Control::Pick {
                key: ControlKey::new("size"),
                title: "Size".into(),
                options: vec!["Small".into(), "Standard".into(), "Large".into()],
                chosen: Some(1),
                about: Some("How big it is on the desktop.".into()),
                style: PickStyle::Row(Drawings::Silhouettes),
            },
            Control::Write {
                key: ControlKey::new("note"),
                title: "Note".into(),
                hint: "A word for it".into(),
                value: "hello".into(),
                about: None,
                lines: 1,
                max: 0,
            },
        ],
    )
}

/// A section with a main switch and options, as a module gives it: the
/// options only while it is on.
fn calls(on: bool) -> Section {
    let mut controls = vec![Control::Switch {
        key: ControlKey::new("on"),
        title: "Quiet during calls".into(),
        on,
        about: Some("It stays still while you talk.".into()),
    }];
    if on {
        controls.extend([
            Control::Say("Heard: Zoom, Teams".into()),
            Control::Press {
                key: ControlKey::new("ignore"),
                title: "Ignore Zoom".into(),
            },
            Control::Press {
                key: ControlKey::new("ignore").item(1),
                title: "Ignore Teams".into(),
            },
        ]);
    }
    Section::new(Page::Reactions, "Calls", controls).with_main(ControlKey::new("on"))
}

fn focus() -> Section {
    Section::new(
        Page::Reactions,
        "Focus",
        vec![
            Control::Switch {
                key: ControlKey::new("follow"),
                title: "Calm during a Focus".into(),
                on: false,
                about: None,
            },
            Control::Press {
                key: ControlKey::new("follow_help"),
                title: "How".into(),
            },
        ],
    )
}

fn privacy() -> Section {
    Section::new(
        Page::Captures,
        "Sharing",
        vec![Control::Switch {
            key: ControlKey::new("shield"),
            title: "Hidden from screenshots and screen sharing".into(),
            on: true,
            about: None,
        }],
    )
}

/// A service with its tile, its card's link and a fold.
fn battery(on: bool) -> Section {
    Section::new(
        Page::Services,
        "Battery",
        vec![
            Control::Switch {
                key: ControlKey::new("on"),
                title: "Show the battery".into(),
                on,
                about: None,
            },
            Control::Link {
                title: "Its card in the pocket".into(),
                about: None,
                to: Link::Page(Page::Layout),
                dot: None,
            },
            Control::Fold {
                title: None,
                controls: vec![Control::Say("Read from macOS.".into())],
            },
        ],
    )
    .with_main(ControlKey::new("on"))
    .with_tile(Tile {
        icon: Icon::Battery,
        shelf: Shelf::Mac,
        status: Status::of(on, true),
        permission: None,
    })
}

fn memories() -> Section {
    Section::new(
        Page::Memories,
        "Its memories",
        vec![Control::Say("Tea.".into())],
    )
}

/// What each module gives: the creature (looks, sharing), calls, focus,
/// battery, the brain (its memories).
fn sample(on: bool) -> Vec<(&'static str, Vec<Section>)> {
    vec![
        ("creature", vec![looks(), privacy()]),
        ("calls", vec![calls(on)]),
        ("focus", vec![focus()]),
        ("battery", vec![battery(on)]),
        ("brain", vec![memories()]),
    ]
}

fn words() -> TileWords {
    TileWords {
        no_permission: "No permission".into(),
        on: "On".into(),
        off: "Off".into(),
        waiting: "Waiting".into(),
        shelves: vec![
            (Shelf::Apps, "Your apps".into()),
            (Shelf::Mac, "This Mac".into()),
            (Shelf::Tools, "Little tools".into()),
            (Shelf::Advanced, "Advanced".into()),
        ],
        turn_on: "Turn on".into(),
        bands: vec![
            (Band::Quiet, "It keeps quiet".into()),
            (Band::Reacts, "It reacts".into()),
        ],
    }
}

/// The groups as the core arranges them, `problem` on calls.
fn entries(given: &[(&'static str, Vec<Section>)], problem: Option<&str>) -> Vec<EntryGroup> {
    let tr = Tr::new(crate::i18n::Lang::En, &[&crate::i18n::core::STRINGS]);
    let given: Vec<Given<'_>> = given
        .iter()
        .map(|(module, sections)| Given {
            module,
            problem: problem.filter(|_| *module == "calls"),
            sections,
        })
        .collect();
    entries_of(&arrange(&given, &tr), &words())
}

fn page(page: Page) -> EntryId {
    EntryId::page(page)
}

fn tile(module: &'static str) -> EntryId {
    EntryId {
        page: Page::Services,
        module: Some(module),
    }
}

fn entry(groups: &[EntryGroup], wanted: EntryId) -> &Entry {
    find(groups, wanted).expect("the entry is there")
}

#[test]
fn every_control_kind_makes_its_row() {
    let section = looks();
    let rows = rows_of("creature", &section.controls);
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[0].body,
        Body::Swatches {
            key: ControlKey::new("theme"),
            chosen: Some(1)
        }
    );
    assert!(matches!(
        rows[1].body,
        Body::Choice {
            chosen: Some(1),
            drawings: Drawings::Silhouettes,
            ..
        }
    ));
    assert_eq!(rows[1].about, "How big it is on the desktop.");
    assert!(matches!(&rows[2].body, Body::Write { value, .. } if value == "hello"));
    // A button whose key starts with the switch's goes under the switch.
    let section = focus();
    let rows = rows_of("focus", &section.controls);
    assert_eq!(rows.len(), 1);
    assert!(matches!(rows[0].body, Body::Switch { on: false, .. }));
    assert_eq!(rows[0].presses.len(), 1);
    assert!(!rows[0].lone_button());
    // A link, then a fold's line and the rows it holds.
    let section = battery(true);
    let rows = rows_of("battery", &section.controls);
    assert_eq!(rows.len(), 4);
    assert_eq!(
        rows[1].body,
        Body::Link {
            to: Link::Page(Page::Layout),
            dot: None,
        }
    );
    assert_eq!(rows[2].body, Body::Fold { index: 0 });
    assert_eq!(rows[2].folded, None);
    assert_eq!(rows[3].about, "Read from macOS.");
    assert_eq!(rows[3].folded, Some(0));
}

#[test]
fn a_press_after_a_say_joins_it_at_its_end() {
    let controls = [
        Control::Say("The Mac may sleep.".into()),
        Control::Press {
            key: ControlKey::new("awake"),
            title: "Keep awake".into(),
        },
    ];
    let rows = rows_of("keep_awake", &controls);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].about, "The Mac may sleep.");
    assert_eq!(
        rows[0].presses,
        vec![(ControlKey::new("awake"), "Keep awake".to_string())]
    );
    assert!(rows[0].lone_button());
}

#[test]
fn a_state_is_a_titled_note_its_presses_under_it_and_quiet() {
    let controls = [
        Control::State {
            title: "Ollama is not open".into(),
            about: "Wibble cannot reach it. Open it, and Wibble looks again.".into(),
        },
        Control::Press {
            key: ControlKey::new("ollama_open"),
            title: "Open Ollama".into(),
        },
        Control::Press {
            key: ControlKey::new("ollama_open_check"),
            title: "Check again".into(),
        },
        Control::State {
            title: "Downloading llama3.2".into(),
            about: "41%".into(),
        },
        Control::Press {
            key: ControlKey::new("ollama_stop"),
            title: "Cancel".into(),
        },
    ];
    let rows = rows_of("brain", &controls);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].title, "Ollama is not open");
    assert!(rows[0].about.starts_with("Wibble cannot reach it"));
    assert_eq!(rows[0].body, Body::Note);
    assert_eq!(rows[0].presses.len(), 2);
    // Its one button is not the filled one of a `Say`: the title states.
    assert_eq!(rows[1].presses.len(), 1);
    assert!(!rows[1].lone_button());
    // What it explains changes in place: the same views.
    let mut later = rows[1].clone();
    later.about = "42%".into();
    assert_eq!(later.shape(), rows[1].shape());
}

#[test]
fn more_presses_after_a_say_go_under_it_and_a_second_say_takes_its_own() {
    let controls = [
        Control::Say("Heard: Zoom, Teams".into()),
        Control::Press {
            key: ControlKey::new("ignore"),
            title: "Ignore Zoom".into(),
        },
        Control::Press {
            key: ControlKey::new("ignore").item(1),
            title: "Ignore Teams".into(),
        },
        Control::Say("Ignored: Slack".into()),
        Control::Press {
            key: ControlKey::new("count_all"),
            title: "Count all again".into(),
        },
    ];
    let rows = rows_of("calls", &controls);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].presses.len(), 2);
    assert!(!rows[0].lone_button(), "two buttons stay quiet");
    assert_eq!(rows[1].about, "Ignored: Slack");
    assert!(rows[1].lone_button());
}

#[test]
fn a_press_with_nothing_to_join_makes_a_row_of_its_own() {
    // First of its section, or after a note that already has its button
    // and shares no key with it.
    let controls = [
        Control::Press {
            key: ControlKey::new("forget"),
            title: "Forget".into(),
        },
        Control::Say("Done.".into()),
        Control::Press {
            key: ControlKey::new("undo"),
            title: "Undo".into(),
        },
        Control::Press {
            key: ControlKey::new("again"),
            title: "Again".into(),
        },
    ];
    let rows = rows_of("creature", &controls);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].about, "");
    assert!(rows[0].lone_button());
    assert!(rows[1].lone_button());
    assert_eq!(rows[2].presses[0].1, "Again");
}

#[test]
fn the_nav_lists_each_group_and_its_pages_and_services_is_one_page() {
    let given = sample(true);
    let groups = entries(&given, None);
    type Listed = (Group, String, Vec<(Page, String)>);
    let nav: Vec<Listed> = nav_of(&groups)
        .into_iter()
        .map(|item| (item.group, item.title, item.pages))
        .collect();
    assert_eq!(
        nav,
        vec![
            (
                Group::Wibble,
                "Wibble".to_string(),
                vec![
                    (Page::Looks, "Looks".to_string()),
                    (Page::Reactions, "Reactions and calm".to_string()),
                ]
            ),
            // One page of tiles: each service's page is reached from it.
            (
                Group::Services,
                "Services".to_string(),
                vec![(Page::Services, "Services".to_string())]
            ),
            // The memories are reached from Memory, not the nav: AI has no
            // page to list.
            (
                Group::Privacy,
                "Privacy".to_string(),
                vec![(Page::Captures, "Screenshots and screen sharing".to_string())]
            ),
        ]
    );
    let memories = entry(&groups, page(Page::Memories));
    assert!(!memories.listed);
    assert_eq!(listed_for(memories.id), page(Page::Memory));
    assert!(!entry(&groups, tile("battery")).listed);
    assert_eq!(listed_for(tile("battery")), page(Page::Services));
}

#[test]
fn the_services_page_is_its_tiles_under_their_shelves() {
    let given = sample(false);
    let groups = entries(&given, None);
    let home = entry(&groups, page(Page::Services));
    assert!(home.listed && home.back.is_none());
    assert!(home.pane.sections.is_empty());
    assert_eq!(home.pane.about, "");
    let shelves: Vec<(Shelf, &str, Vec<&str>)> = home
        .shelves
        .iter()
        .map(|s| {
            let modules = s.tiles.iter().map(|t| t.module).collect();
            (s.shelf, s.title.as_str(), modules)
        })
        .collect();
    assert_eq!(shelves, vec![(Shelf::Mac, "This Mac", vec!["battery"])]);
    let battery = &home.shelves[0].tiles[0];
    assert_eq!(battery.content.title, "Battery");
    assert_eq!(battery.content.permission, "No permission");
    assert_eq!(battery.content.status, Status::Off);
    assert_eq!(battery.content.state, "Off");
    // Off, its main switch turns it on from the tile.
    assert_eq!(battery.turn_on, Some(ControlKey::new("on")));
    let on = entries(&sample(true), None);
    let home = entry(&on, page(Page::Services));
    assert_eq!(home.shelves[0].tiles[0].turn_on, None);
    assert_eq!(home.shelves[0].tiles[0].content.status, Status::On);
}

#[test]
fn a_page_reached_in_place_goes_back_where_it_came_from() {
    let groups = entries(&sample(true), None);
    let back = |id| entry(&groups, id).back.clone();
    assert_eq!(
        back(tile("battery")),
        Some(Back {
            to: page(Page::Services),
            title: "Services".to_string()
        })
    );
    // The memories' parent is not on the sample's pages: no way back.
    assert_eq!(back(page(Page::Memories)), None);
    assert_eq!(back(page(Page::Looks)), None);
}

#[test]
fn a_page_of_several_sections_heads_each_one() {
    let given = sample(true);
    let groups = entries(&given, None);
    let reactions = &entry(&groups, page(Page::Reactions)).pane;
    assert_eq!(reactions.title, "Reactions and calm");
    assert_eq!(reactions.about, "");
    let headings: Vec<_> = reactions
        .sections
        .iter()
        .map(|s| (s.module, s.heading.clone()))
        .collect();
    assert_eq!(
        headings,
        [
            ("calls", Some("Calls".to_string())),
            ("focus", Some("Focus".to_string()))
        ]
    );
    // One section: the page's title is its heading.
    let looks = &entry(&groups, page(Page::Looks)).pane;
    assert_eq!(looks.sections.len(), 1);
    assert_eq!(looks.sections[0].heading, None);
}

#[test]
fn a_tile_opens_its_own_pane_with_its_permission_and_state() {
    let given = sample(false);
    let groups = entries(&given, None);
    let battery = entry(&groups, tile("battery"));
    assert_eq!(battery.pane.title, "Battery");
    assert_eq!(battery.pane.about, "No permission");
    assert_eq!(
        battery.pane.service,
        Some((Icon::Battery, Status::Off, "Off".to_string()))
    );
    // Off, only its link to its card stays.
    let options: Vec<&str> = battery.pane.sections[0]
        .options
        .iter()
        .map(|row| row.title.as_str())
        .collect();
    assert_eq!(options, ["Its card in the pocket"]);
}

#[test]
fn a_main_switch_has_its_card_and_the_options_show_while_it_is_on() {
    let given = sample(true);
    let groups = entries(&given, None);
    let reactions = &entry(&groups, page(Page::Reactions)).pane;
    let calls = &reactions.sections[0];
    let main = calls.main.as_ref().expect("a main switch");
    assert_eq!(main.title, "Quiet during calls");
    assert!(matches!(main.body, Body::Switch { on: true, .. }));
    assert_eq!(calls.options.len(), 1);
    assert_eq!(calls.options[0].about, "Heard: Zoom, Teams");
    // Off: the main card alone.
    let off = sample(false);
    let groups = entries(&off, None);
    let calls = &entry(&groups, page(Page::Reactions)).pane.sections[0];
    assert!(calls.main.is_some());
    assert!(calls.options.is_empty());
    // Without a main switch, every control on one card.
    let focus = &entry(&groups, page(Page::Reactions)).pane.sections[1];
    assert!(focus.main.is_none());
    assert_eq!(focus.options.len(), 1);
}

#[test]
fn a_main_that_names_no_switch_is_no_main() {
    let mut given = sample(true);
    given[0].1[0].main = Some(ControlKey::new("size"));
    given[2].1[0].main = Some(ControlKey::new("missing"));
    let groups = entries(&given, None);
    let looks = entry(&groups, page(Page::Looks));
    assert!(looks.pane.sections[0].main.is_none());
    assert!(!looks.pane.sections[0].options.is_empty());
    let focus = &entry(&groups, page(Page::Reactions)).pane.sections[1];
    assert!(focus.main.is_none());
}

#[test]
fn flipping_the_main_switch_keeps_the_main_shape_and_changes_the_options() {
    let (on, off) = (sample(true), sample(false));
    let groups_on = entries(&on, None);
    let groups_off = entries(&off, None);
    let (a, b) = (
        &entry(&groups_on, page(Page::Reactions)).pane.sections[0],
        &entry(&groups_off, page(Page::Reactions)).pane.sections[0],
    );
    assert_eq!(
        a.main.as_ref().map(Row::shape),
        b.main.as_ref().map(Row::shape)
    );
    assert_ne!(a.options.len(), b.options.len());
    // The nav keeps its pages: only a state changed.
    assert_eq!(nav_of(&groups_on), nav_of(&groups_off));
}

#[test]
fn a_new_value_keeps_the_shape_and_a_new_text_does_not() {
    let shapes = |section: &Section| -> Vec<String> {
        rows_of("x", &section.controls)
            .iter()
            .map(Row::shape)
            .collect()
    };
    let before = shapes(&looks());
    let mut changed = looks();
    if let Control::Pick { chosen, about, .. } = &mut changed.controls[1] {
        *chosen = Some(2);
        *about = Some("Now bigger.".into());
    }
    if let Control::Write { value, .. } = &mut changed.controls[2] {
        *value = "bye".into();
    }
    assert_eq!(shapes(&changed), before);
    // Another language: other titles, other views.
    if let Control::Pick { title, .. } = &mut changed.controls[1] {
        *title = "Taille".into();
    }
    assert_ne!(shapes(&changed), before);
    // A note's text changing alone keeps it.
    let say = |text: &str| {
        shapes(&Section {
            controls: vec![Control::Say(text.into())],
            ..looks()
        })
    };
    assert_eq!(say("Heard: Zoom"), say("Heard: Zoom, Teams"));
}

#[test]
fn a_problem_shows_on_each_pane_of_its_module_only() {
    let given = sample(true);
    let groups = entries(&given, Some("Settings could not be read."));
    let reactions = &entry(&groups, page(Page::Reactions)).pane;
    assert_eq!(reactions.problems, ["Settings could not be read."]);
    assert!(entry(&groups, page(Page::Looks)).pane.problems.is_empty());
    // Its rows are the same with or without it.
    let plain = entries(&given, None);
    assert_eq!(
        entry(&plain, page(Page::Reactions)).pane.sections,
        reactions.sections
    );
}

#[test]
fn a_cards_note_buttons_go_at_their_end_only_when_all_fit() {
    assert!(buttons_at_end(&[], 400.0), "no note with buttons");
    assert!(buttons_at_end(&[120.0, 150.0], 400.0));
    // One note's buttons too wide: every note puts its buttons under.
    assert!(!buttons_at_end(&[120.0, 260.0], 400.0));
}

#[test]
fn the_selection_holds_while_its_entry_is_there_else_the_first() {
    let given = sample(true);
    let groups = entries(&given, None);
    assert_eq!(pick(&groups, None), Some(page(Page::Looks)));
    assert_eq!(
        pick(&groups, Some(page(Page::Reactions))),
        Some(page(Page::Reactions))
    );
    assert_eq!(pick(&groups, Some(tile("battery"))), Some(tile("battery")));
    // A service's page gone: the Services page it was reached from.
    assert_eq!(
        pick(&groups, Some(tile("music"))),
        Some(page(Page::Services))
    );
    assert_eq!(
        pick(&groups, Some(page(Page::About))),
        Some(page(Page::Looks))
    );
    // A page reached by a link holds; gone, back to its parent if there.
    assert_eq!(
        pick(&groups, Some(page(Page::Memories))),
        Some(page(Page::Memories))
    );
    assert_eq!(pick(&[], Some(page(Page::Looks))), None);
    // A group picks its first entry listed.
    assert_eq!(first_of(&groups, Group::Wibble), Some(page(Page::Looks)));
    assert_eq!(
        first_of(&groups, Group::Services),
        Some(page(Page::Services))
    );
    assert_eq!(first_of(&groups, Group::Brain), None);
    assert_eq!(first_of(&groups, Group::General), None);
}

#[test]
fn a_module_picks_its_own_page_else_its_first_page() {
    let given = sample(true);
    let groups = entries(&given, None);
    assert_eq!(first_of_module(&groups, "battery"), Some(tile("battery")));
    // The creature's first page, not its Privacy one.
    assert_eq!(
        first_of_module(&groups, "creature"),
        Some(page(Page::Looks))
    );
    assert_eq!(
        first_of_module(&groups, "focus"),
        Some(page(Page::Reactions))
    );
    // A module without a section on the page: none.
    assert_eq!(first_of_module(&groups, "note"), None);
}

#[test]
fn a_link_goes_to_its_page_or_its_service() {
    assert_eq!(
        EntryId::of_link(Link::Page(Page::Layout)),
        page(Page::Layout)
    );
    assert_eq!(EntryId::of_link(Link::Service("battery")), tile("battery"));
}

#[test]
fn a_choice_stacks_its_options_with_their_drawings() {
    let options: Vec<String> = ["Tiny", "Small", "Huge"].map(String::from).to_vec();
    let opts = choice_opts(&options, Drawings::Silhouettes);
    let glyphs: Vec<_> = opts.iter().map(|o| o.glyph).collect();
    assert_eq!(
        glyphs,
        [
            Some(Glyph::Silhouette { step: 0, of: 3 }),
            Some(Glyph::Silhouette { step: 1, of: 3 }),
            Some(Glyph::Silhouette { step: 2, of: 3 }),
        ]
    );
    assert!(
        choice_opts(&options, Drawings::None)
            .iter()
            .all(|o| o.glyph.is_none())
    );
    assert_eq!(chosen_text(&options, Some(1)), "Small");
    assert_eq!(chosen_text(&options, None), "");
}

#[test]
fn a_sheet_opens_under_its_row_else_above_it_never_off_the_page() {
    // Room under the row.
    assert_eq!(sheet::sheet_top(600.0, 200.0, 100.0, 140.0), 144.0);
    // None under it: above it.
    assert_eq!(sheet::sheet_top(600.0, 200.0, 400.0, 440.0), 196.0);
    // Neither: as low as it fits, on the page.
    let y = sheet::sheet_top(300.0, 250.0, 100.0, 140.0);
    assert!(y >= 0.0 && y + 250.0 <= 300.0, "{y}");
}

#[test]
fn a_secret_is_a_box_of_one_line_that_shows_nothing_and_is_its_own_shape() {
    let secret = Control::Secret {
        key: ControlKey::new("key"),
        title: "API key".into(),
        hint: "Paste your key".into(),
        about: Some("Kept in the Keychain.".into()),
    };
    let plain = Control::Write {
        key: ControlKey::new("key"),
        title: "API key".into(),
        hint: "Paste your key".into(),
        value: String::new(),
        about: Some("Kept in the Keychain.".into()),
        lines: 1,
        max: 0,
    };
    let row = rows_of("brain", &[secret]).remove(0);
    assert_eq!(row.about, "Kept in the Keychain.");
    assert!(matches!(
        &row.body,
        Body::Write { value, lines: 1, secret: true, .. } if value.is_empty()
    ));
    // Never the view of a plain box kept for it across a render.
    assert_ne!(row.shape(), rows_of("brain", &[plain])[0].shape());
}

#[test]
fn a_text_box_keeps_its_lines() {
    let write = |lines: u8| Control::Write {
        key: ControlKey::new("text"),
        title: "The note".into(),
        hint: "Water the basil".into(),
        value: String::new(),
        about: None,
        lines,
        max: 0,
    };
    let body = |lines: u8| rows_of("note", &[write(lines)]).remove(0).body;
    assert!(matches!(body(4), Body::Write { lines: 4, .. }));
    // None is still one line.
    assert!(matches!(body(0), Body::Write { lines: 1, .. }));
    // Another height is another box.
    let shape = |lines: u8| rows_of("note", &[write(lines)])[0].shape();
    assert_ne!(shape(1), shape(4));
    assert_eq!(shape(4), shape(4));
    // Its limit goes with it, and makes another box.
    let most = Control::Write {
        key: ControlKey::new("text"),
        title: "The note".into(),
        hint: "Water the basil".into(),
        value: String::new(),
        about: None,
        lines: 10,
        max: 1500,
    };
    let row = rows_of("note", &[most]).remove(0);
    assert!(matches!(row.body, Body::Write { max: 1500, .. }));
    assert_ne!(row.shape(), shape(10));
}

#[test]
fn a_box_of_several_lines_goes_under_its_title_as_wide_as_the_row() {
    // A name at the row's end, 200 wide, while the row keeps it whole.
    assert!(!text_under(1, 500.0));
    assert_eq!(text_width(1, 500.0), LINE_BOX);
    // Under the title on a narrow row, never wider than it.
    assert!(text_under(1, 400.0));
    assert_eq!(text_width(1, 150.0), 150.0);
    // A note: always under, as wide as the row.
    assert!(text_under(4, 900.0));
    assert_eq!(text_width(4, 500.0), 500.0);
}

#[test]
fn the_selection_survives_a_language_change() {
    let english = sample(true);
    let mut french = sample(true);
    french[3].1[0].title = "Batterie".into();
    let before = entries(&english, None);
    let after = entries(&french, None);
    let chosen = pick(&before, Some(tile("battery")));
    assert_eq!(pick(&after, chosen), chosen);
    assert_eq!(entry(&after, tile("battery")).title, "Batterie");
    // Another title: the tiles are made again.
    let shape = |groups: &[EntryGroup]| tiles_shape(&entry(groups, page(Page::Services)).shelves);
    assert_eq!(shape(&before), shape(&after));
    assert_ne!(
        entry(&before, page(Page::Services)).shelves[0].tiles[0].content,
        entry(&after, page(Page::Services)).shelves[0].tiles[0].content
    );
}

#[test]
fn the_tiles_go_two_abreast_on_the_page_fewer_on_a_narrow_one() {
    assert_eq!(tile_columns(800.0), 3);
    assert_eq!(tile_columns(575.0), 2);
    assert_eq!(tile_columns(400.0), 1);
    assert_eq!(tile_columns(0.0), 1);
}

#[test]
fn its_classes_register() {
    use objc2::ClassType;
    let _ = swatches::ThemeSwatches::class();
    let _ = swatches::Swatch::class();
    let _ = text_box::TextBox::class();
    let _ = text_box::BoxText::class();
    let _ = sheet::SheetBackdrop::class();
    let _ = sheet::SheetBody::class();
    let _ = tile::ServiceTile::class();
}

#[test]
fn a_band_gathers_its_sections_on_one_card_under_its_heading() {
    let calls = calls(true).in_band(Band::Quiet);
    let focus = focus().in_band(Band::Quiet);
    let away = Section::new(
        Page::Reactions,
        "Away",
        vec![Control::Switch {
            key: ControlKey::new("away"),
            title: "Doze when I step away".into(),
            on: false,
            about: None,
        }],
    )
    .with_main(ControlKey::new("away"))
    .in_band(Band::Reacts);
    let given = vec![
        ("calls", vec![calls]),
        ("focus", vec![focus]),
        ("presence", vec![away]),
    ];
    let groups = entries(&given, None);
    let reactions = &entry(&groups, page(Page::Reactions)).pane;
    let bands: Vec<_> = reactions
        .sections
        .iter()
        .map(|s| (s.heading.clone(), s.main.is_some(), s.options.len()))
        .collect();
    // Quiet: calls' switch, its note and buttons, focus' switch; Reacts:
    // the away switch, off, its row still there.
    assert_eq!(
        bands,
        [
            (Some("It keeps quiet".to_string()), false, 3),
            (Some("It reacts".to_string()), false, 1),
        ]
    );
    let modules: Vec<_> = reactions.sections[0]
        .options
        .iter()
        .map(|row| row.module)
        .collect();
    assert_eq!(modules, ["calls", "calls", "focus"]);
}

#[test]
fn a_section_named_as_its_page_has_no_heading_of_its_own() {
    let mut first = calls(false);
    first.title = "Reactions and calm".into();
    let given = vec![("calls", vec![first]), ("focus", vec![focus()])];
    let groups = entries(&given, None);
    let reactions = &entry(&groups, page(Page::Reactions)).pane;
    let headings: Vec<_> = reactions
        .sections
        .iter()
        .map(|s| s.heading.clone())
        .collect();
    assert_eq!(headings, [None, Some("Focus".to_string())]);
}

#[test]
fn an_action_row_keeps_its_button_at_its_end_while_it_fits() {
    let rows = rows_of(
        "clipboard",
        &[Control::Action {
            key: ControlKey::new("open_privacy"),
            title: "Paste from other apps".into(),
            about: Some("macOS asks each time.".into()),
            button: "Open System Settings".into(),
        }],
    );
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].title, "Paste from other apps");
    assert_eq!(rows[0].about, "macOS asks each time.");
    assert!(matches!(rows[0].body, Body::Action { .. }));
    assert!(!button_under(170.0, 600.0));
    assert!(button_under(170.0, 300.0));
}

#[test]
fn options_that_say_where_they_stand_keep_their_views_while_their_words_change() {
    use crate::module::Choice;
    let options = |state: &str, chosen: Option<usize>| {
        rows_of(
            "brain",
            &[Control::Options {
                key: ControlKey::new("engine"),
                title: "Who answers".into(),
                options: vec![
                    Choice {
                        name: "A local model".into(),
                        note: Some("Runs on this Mac.".into()),
                        state: Some(state.into()),
                    },
                    Choice {
                        name: "An API key".into(),
                        note: Some("A key of your own.".into()),
                        state: None,
                    },
                ],
                chosen,
                about: Some("Nothing is chosen for you.".into()),
            }],
        )
    };
    let looking = options("looking", None);
    assert_eq!(looking.len(), 1);
    assert_eq!(looking[0].title, "Who answers");
    assert_eq!(looking[0].about, "Nothing is chosen for you.");
    // None chosen stays none: nothing is picked in the user's place.
    assert!(matches!(
        &looking[0].body,
        Body::Stated { chosen: None, options, .. } if options.len() == 2
    ));
    // A state found, an option chosen: the same views, updated in place.
    let ready = options("ready", Some(0));
    assert_eq!(looking[0].shape(), ready[0].shape());
    assert_ne!(looking[0].body, ready[0].body);
}

#[test]
fn a_choice_says_its_title_and_its_value() {
    assert_eq!(choice_spoken("Size", "Standard"), "Size, Standard");
    assert_eq!(choice_spoken("Size", ""), "Size");
}

#[test]
fn the_keyboard_goes_round_a_sheets_options_past_those_it_cannot_choose() {
    use super::sheet::step_to;
    let all = |_: usize| true;
    assert_eq!(step_to(3, None, 1, all), Some(0));
    assert_eq!(step_to(3, None, -1, all), Some(2));
    assert_eq!(step_to(3, Some(2), 1, all), Some(0));
    assert_eq!(step_to(3, Some(0), -1, all), Some(2));
    assert_eq!(step_to(3, Some(0), 1, |i| i != 1), Some(2));
    assert_eq!(step_to(3, Some(0), 1, |_| false), None);
    assert_eq!(step_to(0, None, 1, all), None);
}

#[test]
fn every_control_ends_a_text_boxs_edit_but_the_box_saving() {
    use super::ends_edit;
    assert!(ends_edit(&Value::Pick(1)));
    assert!(ends_edit(&Value::Set(true)));
    assert!(ends_edit(&Value::Press));
    assert!(!ends_edit(&Value::Text("Oscar".to_string())));
}
