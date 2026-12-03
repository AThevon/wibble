//! The creature menu's content, from the core and the modules, grouped
//! by what the user wants to do (docs/creature.md, "The menu"):
//!
//! 1. talking to it (`MenuPlace::Talk`), and the Brain submenu: who
//!    answers (`MenuPlace::Mind`), then the brain's settings;
//! 2. Play (its kind's toys), then the tools (`MenuPlace::Tools`: the
//!    timer, what it holds, keeping the Mac awake); a module with several
//!    rows there makes a submenu named after it;
//! 3. the wibble itself: Hide (how, then for how long; "Come back" while
//!    it hides) and its states (`MenuPlace::Itself`: staying calm);
//! 4. the pocket (`MenuPlace::Pocket`), the Wibble submenu (its kind,
//!    colour and size, `MenuPlace::Looks`) and Settings;
//! 5. "More" (`MenuPlace::More`: screenshots, history, updates, a report)
//!    and Quit.
//!
//! A gap between groups, none for an empty one. Choosing an item only
//! posts a signal; the tick does the rest. A choice or a swatch keeps the
//! menu open: the module marks `Part::Menu` changed and the signature
//! redraws the marks in place; the Wibble submenu's (kind, colour, size)
//! close it, the change showing on the wibble itself.

use std::fmt::Write as _;

use crate::creature::kind::Plaything;
use crate::i18n::Tr;
use crate::module::{HideFor, Input, MenuItem, MenuKind, MenuPlace, Value};
use crate::ui::creature_menu::{Glyph, Item};
use crate::ui::design::Icon;
use crate::ui::detail::flow::Place;

use super::signals::{Post, Signal, ToyRequest};

/// A module's rows for the menu: its id, its name (a submenu of its own
/// among the tools is named after it), its rows.
pub type Offered = (&'static str, String, Vec<MenuItem>);

/// The creature menu, and its signature: one line per row with its title
/// and, for a switch or a choice, its state. An equal signature means the
/// open menu can stay as it is. `hidden`: it hides now; `whole`: it hides
/// completely, nothing left on screen (the Hide submenu's choice).
pub fn creature_items(
    tr: &Tr,
    toys: &[Plaything],
    modules: &[Offered],
    post: &Post,
    hidden: bool,
    whole: bool,
) -> (Vec<Item>, String) {
    let mut signature = String::new();
    let mut items = Vec::with_capacity(12);
    let placed = |place: MenuPlace, items: &mut Vec<Item>, signature: &mut String| {
        for (module, _, offered) in modules {
            for item in offered.iter().filter(|item| item.place == place) {
                items.push(module_item(tr, module, item, post, signature));
            }
        }
    };

    // Talking to it, and which brain answers.
    placed(MenuPlace::Talk, &mut items, &mut signature);
    let mut mind = Vec::new();
    placed(MenuPlace::Mind, &mut mind, &mut signature);
    if !mind.is_empty() {
        let title = tr.get("core.menu.brain");
        let _ = writeln!(signature, "mind {title}");
        mind.push(Item::gap());
        let settings = tr.get("core.menu.brain_settings");
        let _ = writeln!(signature, "  do {settings}");
        mind.push(posting(settings, None, post, || {
            Signal::OpenSettingsOf("brain")
        }));
        items.push(Item::submenu(title, Some(Glyph::Icon(Icon::Chip)), mind));
    }
    gap(&mut items, &mut signature);

    // Playing, and the tools.
    let play_title = tr.get("core.menu.play");
    let _ = writeln!(signature, "play {play_title}");
    let mut play = Vec::with_capacity(toys.len());
    for toy in toys {
        let title = tr.get(toy.label);
        let _ = writeln!(signature, "  do {title}");
        let request = ToyRequest {
            play: toy.play,
            look: toy.look,
        };
        play.push(posting(
            title,
            Some(Glyph::toy(toy.look)),
            post,
            move || Signal::Toy(request),
        ));
    }
    items.push(Item::submenu(play_title, Some(Glyph::Play), play));
    // The timer first, what it holds, then keeping the Mac awake; any
    // other module's tools after them, in their own order.
    let mut by_rank: Vec<&Offered> = modules.iter().collect();
    by_rank.sort_by_key(|(module, ..)| tool_rank(module));
    for (module, name, offered) in by_rank {
        let tools: Vec<&MenuItem> = offered
            .iter()
            .filter(|item| item.place == MenuPlace::Tools)
            .collect();
        if tools.len() > 1 {
            // Several rows of one module: a submenu named after it.
            let _ = writeln!(signature, "group {name}");
            let glyph = tools.iter().find_map(|item| item.glyph);
            let rows = tools
                .iter()
                .map(|item| module_item(tr, module, item, post, &mut signature))
                .collect();
            items.push(Item::submenu(name, glyph, rows));
        } else {
            for item in tools {
                items.push(module_item(tr, module, item, post, &mut signature));
            }
        }
    }
    gap(&mut items, &mut signature);

    // The wibble itself: hiding, and its states.
    if hidden {
        let title = tr.with("core.menu.come_back", &[]);
        let _ = writeln!(signature, "do {title}");
        items.push(posting(&title, Some(Glyph::Peek), post, || {
            Signal::ComeBack
        }));
    } else {
        items.push(hide_submenu(tr, post, whole, &mut signature));
    }
    placed(MenuPlace::Itself, &mut items, &mut signature);
    gap(&mut items, &mut signature);

    // The pocket, how the wibble looks, and Settings.
    placed(MenuPlace::Pocket, &mut items, &mut signature);
    let mut looks = Vec::new();
    placed(MenuPlace::Looks, &mut looks, &mut signature);
    if !looks.is_empty() {
        let title = tr.get("core.menu.looks");
        let _ = writeln!(signature, "looks {title}");
        // Its glyph: the kind chosen among the rows, else the jelly.
        let glyph = modules
            .iter()
            .flat_map(|(_, _, offered)| offered)
            .filter(|item| item.place == MenuPlace::Looks)
            .find_map(|item| match (item.kind, item.glyph) {
                (MenuKind::Choice { chosen: true, .. }, Some(Glyph::Icon(icon))) => Some(icon),
                _ => None,
            })
            .unwrap_or(Icon::Wibble);
        items.push(Item::submenu(title, Some(Glyph::Icon(glyph)), looks));
    }
    let settings = tr.get("core.menu.settings");
    let _ = writeln!(signature, "do {settings}");
    items.push(posting(
        settings,
        Some(Glyph::Icon(Icon::Settings)),
        post,
        || Signal::OpenDetail(Place::Settings),
    ));
    gap(&mut items, &mut signature);

    // The rest, then Quit.
    let mut more = Vec::new();
    placed(MenuPlace::More, &mut more, &mut signature);
    if !more.is_empty() {
        let title = tr.get("core.menu.more");
        let _ = writeln!(signature, "more {title}");
        items.push(Item::submenu(title, Some(Glyph::More), more));
    }
    let quit = tr.get("core.menu.quit");
    let _ = writeln!(signature, "do {quit}");
    items.push(posting(quit, Some(Glyph::Quit), post, || Signal::Quit));
    (items, signature)
}

/// Where a module's tools go among the tools: the timer, what it holds,
/// keeping the Mac awake, then the others.
fn tool_rank(module: &str) -> usize {
    ["timer", "shelf", "keep_awake"]
        .iter()
        .position(|m| *m == module)
        .unwrap_or(usize::MAX)
}

/// The space between two groups, in the signature too: none before the
/// first or after an empty one.
fn gap(items: &mut Vec<Item>, signature: &mut String) {
    let after_gap = items
        .last()
        .is_none_or(|last| matches!(last.kind, crate::ui::creature_menu::Kind::Gap));
    if !after_gap {
        let _ = writeln!(signature, "gap");
        items.push(Item::gap());
    }
}

/// "Hide": how (a little, peeking at its edge, or completely), the one
/// chosen marked and kept for the next time; then for how long.
fn hide_submenu(tr: &Tr, post: &Post, whole: bool, signature: &mut String) -> Item {
    let hide_title = tr.get("core.menu.hide");
    let _ = writeln!(signature, "hide {hide_title} whole={whole}");
    let mut rows = vec![Item::note(tr.get("core.menu.hide.how"))];
    let ways = [
        ("core.menu.hide.peek", false),
        ("core.menu.hide.whole", true),
    ];
    for (at, (key, completely)) in ways.into_iter().enumerate() {
        let title = tr.get(key);
        let _ = writeln!(signature, "  choose {title} {}", completely == whole);
        let input = Input {
            key: crate::modules::creature::HIDE_HOW,
            value: Value::Pick(at),
        };
        let chosen = completely == whole;
        let post = post.clone();
        rows.push(Item::choice(
            title,
            Some(Glyph::Radio(chosen)),
            chosen,
            move || {
                post.send(Signal::Module {
                    module: "creature",
                    input: input.clone(),
                });
            },
        ));
    }
    rows.push(Item::gap());
    rows.push(Item::note(tr.get("core.menu.hide.long")));
    let lengths = [
        ("core.menu.hide.quarter", HideFor::Quarter),
        ("core.menu.hide.hour", HideFor::Hour),
        ("core.menu.hide.until_called", HideFor::UntilCalled),
    ];
    for (key, length) in lengths {
        let title = tr.get(key);
        let _ = writeln!(signature, "  do {title}");
        rows.push(posting(title, None, post, move || {
            Signal::Hide(Some(length))
        }));
    }
    Item::submenu(hide_title, Some(Glyph::Peek), rows)
}

/// A row that posts what `signal` makes.
fn posting(
    title: &str,
    glyph: Option<Glyph>,
    post: &Post,
    signal: impl Fn() -> Signal + 'static,
) -> Item {
    let post = post.clone();
    Item::action(title, glyph, move || post.send(signal()))
}

/// A module's row: a switch sends the state it turns to, an action a
/// press, a choice or a swatch the place picked.
fn module_item(
    tr: &Tr,
    module: &'static str,
    item: &MenuItem,
    post: &Post,
    signature: &mut String,
) -> Item {
    let key = item.key;
    let send = move |value: Value| Signal::Module {
        module,
        input: Input { key, value },
    };
    match item.kind {
        MenuKind::Do => {
            let _ = writeln!(signature, "do {}", item.title);
            posting(&item.title, item.glyph, post, move || send(Value::Press))
        }
        MenuKind::Switch(on) => {
            let _ = writeln!(signature, "switch {} {on}", item.title);
            let post = post.clone();
            Item::switch(&item.title, item.glyph, on, move || {
                post.send(send(Value::Set(!on)));
            })
        }
        MenuKind::Choice { chosen, pick } => {
            let _ = writeln!(signature, "choose {} {chosen}", item.title);
            let post = post.clone();
            let glyph = item.glyph.or(Some(Glyph::Radio(chosen)));
            let row = Item::choice(&item.title, glyph, chosen, move || {
                post.send(send(Value::Pick(pick)));
            });
            // The wibble's looks show on it at once: the menu goes.
            if item.place == MenuPlace::Looks {
                row.closing()
            } else {
                row
            }
        }
        MenuKind::Swatches { kind, chosen } => {
            let names: Vec<String> = crate::creature::kind::of(kind)
                .map(|k| {
                    k.variants
                        .iter()
                        .map(|v| tr.get(v.name).to_string())
                        .collect()
                })
                .unwrap_or_default();
            let _ = writeln!(signature, "swatches {} {kind} {chosen}", item.title);
            let post = post.clone();
            let row = Item::swatches(&item.title, kind, names, chosen, move |theme| {
                post.send(send(Value::Pick(theme)));
            });
            if item.place == MenuPlace::Looks {
                row.closing()
            } else {
                row
            }
        }
        MenuKind::Note => {
            let _ = writeln!(signature, "note {}", item.title);
            Item::note(&item.title)
        }
        MenuKind::Gap => {
            let _ = writeln!(signature, "gap");
            Item::gap()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::signals::Inbox;
    use crate::creature::kind::{CAILLOU, JELLY, TIGGY};
    use crate::creature::scene::ToyLook;
    use crate::i18n::Lang;
    use crate::module::ControlKey;
    use crate::ui::creature_menu::Kind;

    fn tr() -> Tr {
        Tr::new(Lang::En, &[&crate::i18n::core::STRINGS, CREATURE])
    }

    const CREATURE: &crate::i18n::Strings = &crate::modules::creature::strings::STRINGS;

    fn item(id: &'static str, title: &str, kind: MenuKind, place: MenuPlace) -> MenuItem {
        MenuItem {
            key: ControlKey::new(id),
            title: String::from(title),
            glyph: None,
            kind,
            place,
        }
    }

    /// Every place taken: a talk row, a tool, a module with several tools
    /// (a submenu of its own), a state, the pocket, two rows under More.
    fn modules(focus_on: bool) -> Vec<Offered> {
        vec![
            (
                "brain",
                "Brain".to_string(),
                vec![item(
                    "talk",
                    "Talk with Wibble",
                    MenuKind::Do,
                    MenuPlace::Talk,
                )],
            ),
            (
                "creature",
                "Wibble".to_string(),
                vec![
                    item("edit", "Edit the pocket", MenuKind::Do, MenuPlace::Pocket),
                    item(
                        "shots",
                        "Visible in screenshots",
                        MenuKind::Switch(true),
                        MenuPlace::More,
                    ),
                ],
            ),
            (
                "focus",
                "Focus".to_string(),
                vec![item(
                    "focus_now",
                    "Stay calm",
                    MenuKind::Switch(focus_on),
                    MenuPlace::Itself,
                )],
            ),
            (
                "keep_awake",
                "Keep awake".to_string(),
                vec![item(
                    "on",
                    "Keep awake",
                    MenuKind::Switch(false),
                    MenuPlace::Tools,
                )],
            ),
            (
                "report",
                "Report".to_string(),
                vec![item(
                    "report",
                    "Report a problem…",
                    MenuKind::Do,
                    MenuPlace::More,
                )],
            ),
            (
                "shelf",
                "Hold this".to_string(),
                vec![
                    item(
                        "reveal",
                        "Show it in the Finder",
                        MenuKind::Do,
                        MenuPlace::Tools,
                    ),
                    item("copy", "Copy the files", MenuKind::Do, MenuPlace::Tools),
                ],
            ),
            (
                "timer",
                "Timer".to_string(),
                vec![item(
                    "start",
                    "Start a focus timer",
                    MenuKind::Do,
                    MenuPlace::Tools,
                )],
            ),
        ]
    }

    fn titles(items: &[Item]) -> Vec<&str> {
        items
            .iter()
            .map(|item| match item.kind {
                Kind::Gap => "-",
                _ => item.title.as_str(),
            })
            .collect()
    }

    fn choose(item: &Item) {
        match &item.kind {
            Kind::Action(run) | Kind::Switch { run, .. } | Kind::Choice { run, .. } => run(),
            _ => panic!("{} cannot be chosen", item.title),
        }
    }

    #[test]
    fn rows_are_grouped_by_what_the_user_wants_to_do() {
        let (_inbox, post) = Inbox::new();
        let (items, _) = creature_items(&tr(), JELLY.toys, &modules(false), &post, false, true);
        assert_eq!(
            titles(&items),
            vec![
                "Talk with Wibble",
                "-",
                "Play",
                "Start a focus timer",
                "Hold this",
                "Keep awake",
                "-",
                "Hide",
                "Stay calm",
                "-",
                "Edit the pocket",
                "Settings\u{2026}",
                "-",
                "More",
                "Quit Wibble"
            ]
        );
        let play = items[2].submenu_items().expect("the Play submenu");
        assert_eq!(
            titles(play),
            vec!["Serve a bubbleberry", "Roll a marble", "Soap hiccup"]
        );
        // A module with several tools: a submenu named after it.
        let shelf = items[4].submenu_items().expect("the shelf's submenu");
        assert_eq!(
            titles(shelf),
            vec!["Show it in the Finder", "Copy the files"]
        );
        let more = items[13].submenu_items().expect("the More submenu");
        assert_eq!(
            titles(more),
            vec!["Visible in screenshots", "Report a problem…"]
        );
        assert_eq!(items[2].glyph, Some(Glyph::Play));
        assert_eq!(items[7].glyph, Some(Glyph::Peek));
        assert_eq!(items[11].glyph, Some(Glyph::Icon(Icon::Settings)));
        assert_eq!(items[13].glyph, Some(Glyph::More));
        assert_eq!(items[14].glyph, Some(Glyph::Quit));
    }

    #[test]
    fn hide_says_how_then_for_how_long_the_way_chosen_marked() {
        let (inbox, post) = Inbox::new();
        let hide_of = |whole: bool| {
            let (items, _) = creature_items(&tr(), JELLY.toys, &[], &post, false, whole);
            let at = titles(&items).iter().position(|t| *t == "Hide").unwrap();
            items.into_iter().nth(at).unwrap()
        };
        let whole = hide_of(true);
        let rows = whole.submenu_items().unwrap();
        assert_eq!(
            titles(rows),
            vec![
                "How",
                "A little, peeking out",
                "Completely",
                "-",
                "How long",
                "15 minutes",
                "An hour",
                "Until I call it"
            ]
        );
        assert_eq!(rows[1].glyph, Some(Glyph::Radio(false)));
        assert_eq!(rows[2].glyph, Some(Glyph::Radio(true)));
        // How it hides is a choice: the menu stays open; how long, an
        // action that closes it.
        assert!(matches!(rows[2].kind, Kind::Choice { chosen: true, .. }));
        assert!(matches!(rows[7].kind, Kind::Action(_)));
        let peek = hide_of(false);
        let rows = peek.submenu_items().unwrap();
        assert_eq!(rows[1].glyph, Some(Glyph::Radio(true)));
        assert_eq!(rows[2].glyph, Some(Glyph::Radio(false)));
        // Choosing a way tells the creature module, kept for next time;
        // a length hides.
        choose(&rows[2]);
        choose(&rows[7]);
        let got: Vec<String> = inbox
            .take()
            .map(|signal| match signal {
                Signal::Module { module, input } => {
                    format!("{module} {} {:?}", input.key.id, input.value)
                }
                Signal::Hide(length) => format!("hide {length:?}"),
                _ => "other".to_string(),
            })
            .collect();
        assert_eq!(
            got,
            vec!["creature hide_how Pick(1)", "hide Some(UntilCalled)"]
        );
        // The choice is in the signature: the open menu follows it.
        let (_, a) = creature_items(&tr(), JELLY.toys, &[], &post, false, true);
        let (_, b) = creature_items(&tr(), JELLY.toys, &[], &post, false, false);
        assert_ne!(a, b);
    }

    /// The brain's and the creature's rows for the two submenus: who
    /// answers, then the wibble's looks.
    fn mind_and_looks() -> Vec<Offered> {
        let mind = |title: &str, chosen, pick| MenuItem {
            key: ControlKey::new("menu_mind"),
            title: title.to_string(),
            glyph: None,
            kind: MenuKind::Choice { chosen, pick },
            place: MenuPlace::Mind,
        };
        let looks = |key, title: &str, glyph, kind| MenuItem {
            key: ControlKey::new(key),
            title: title.to_string(),
            glyph,
            kind,
            place: MenuPlace::Looks,
        };
        vec![
            (
                "brain",
                String::from("Brain"),
                vec![
                    item("talk", "Talk with Wibble", MenuKind::Do, MenuPlace::Talk),
                    mind("Claude Code · Perso", true, 10),
                    mind("Claude Code · Work", false, 11),
                    mind("Off", false, 0),
                ],
            ),
            (
                "creature",
                String::from("Wibble"),
                vec![
                    item("edit", "Edit the pocket", MenuKind::Do, MenuPlace::Pocket),
                    looks(
                        "kind",
                        "Jelly",
                        Some(Glyph::Icon(Icon::Wibble)),
                        MenuKind::Choice {
                            chosen: false,
                            pick: 0,
                        },
                    ),
                    looks(
                        "kind",
                        "Tiggy",
                        Some(Glyph::Icon(Icon::Tiggy)),
                        MenuKind::Choice {
                            chosen: true,
                            pick: 1,
                        },
                    ),
                    looks("kind", "", None, MenuKind::Gap),
                    looks("theme", "Colour", None, MenuKind::Note),
                    looks(
                        "theme",
                        "Colour",
                        None,
                        MenuKind::Swatches {
                            kind: "jelly",
                            chosen: 0,
                        },
                    ),
                    looks("theme", "", None, MenuKind::Gap),
                    looks("size", "Size", None, MenuKind::Note),
                    looks(
                        "size",
                        "Small",
                        None,
                        MenuKind::Choice {
                            chosen: true,
                            pick: 1,
                        },
                    ),
                ],
            ),
        ]
    }

    #[test]
    fn who_answers_and_how_it_looks_have_their_submenus() {
        let (inbox, post) = Inbox::new();
        let (items, _) = creature_items(&tr(), JELLY.toys, &mind_and_looks(), &post, false, true);
        assert_eq!(
            titles(&items),
            vec![
                "Talk with Wibble",
                "Brain",
                "-",
                "Play",
                "-",
                "Hide",
                "-",
                "Edit the pocket",
                "Wibble",
                "Settings\u{2026}",
                "-",
                "Quit Wibble"
            ]
        );
        assert_eq!(items[1].glyph, Some(Glyph::Icon(Icon::Chip)));
        // The kind chosen gives the Wibble submenu its look.
        assert_eq!(items[8].glyph, Some(Glyph::Icon(Icon::Tiggy)));
        let mind = items[1].submenu_items().unwrap();
        assert_eq!(
            titles(mind),
            vec![
                "Claude Code · Perso",
                "Claude Code · Work",
                "Off",
                "-",
                "Brain settings\u{2026}"
            ]
        );
        assert_eq!(mind[0].glyph, Some(Glyph::Radio(true)));
        assert_eq!(mind[1].glyph, Some(Glyph::Radio(false)));
        let looks = items[8].submenu_items().unwrap();
        assert_eq!(
            titles(looks),
            vec![
                "Jelly", "Tiggy", "-", "Colour", "Colour", "-", "Size", "Small"
            ]
        );
        let Kind::Swatches { names, chosen, .. } = &looks[4].kind else {
            panic!("a row of swatches");
        };
        assert_eq!(names.len(), JELLY.variants.len());
        assert_eq!(names[0], tr().get(JELLY.variants[0].name));
        assert_eq!(*chosen, 0);
        // Every choice keeps the menu open and tells its module; the
        // brain's settings close it.
        for row in [&mind[1], &looks[0], &looks[7]] {
            assert!(matches!(row.kind, Kind::Choice { .. }), "{}", row.title);
        }
        choose(&mind[1]);
        choose(&looks[0]);
        if let Kind::Swatches { pick, .. } = &looks[4].kind {
            pick(2);
        }
        choose(&looks[7]);
        assert!(matches!(mind[4].kind, Kind::Action(_)));
        choose(&mind[4]);
        let got: Vec<String> = inbox
            .take()
            .map(|signal| match signal {
                Signal::Module { module, input } => {
                    format!("{module} {} {:?}", input.key.id, input.value)
                }
                Signal::OpenSettingsOf(module) => format!("settings of {module}"),
                _ => "other".to_string(),
            })
            .collect();
        assert_eq!(
            got,
            vec![
                "brain menu_mind Pick(11)",
                "creature kind Pick(0)",
                "creature theme Pick(2)",
                "creature size Pick(1)",
                "settings of brain"
            ]
        );
    }

    #[test]
    fn a_mark_moved_changes_the_signature() {
        let (_inbox, post) = Inbox::new();
        let mut moved = mind_and_looks();
        if let MenuKind::Swatches { chosen, .. } = &mut moved[1].2[5].kind {
            *chosen = 3;
        }
        let (_, before) = creature_items(&tr(), JELLY.toys, &mind_and_looks(), &post, false, true);
        let (_, after) = creature_items(&tr(), JELLY.toys, &moved, &post, false, true);
        assert_ne!(before, after, "the swatch ringed follows the theme");
        let mut moved = mind_and_looks();
        moved[0].2[1].kind = MenuKind::Choice {
            chosen: false,
            pick: 10,
        };
        let (_, after) = creature_items(&tr(), JELLY.toys, &moved, &post, false, true);
        assert_ne!(before, after, "the radio follows who answers");
    }

    #[test]
    fn hidden_it_offers_to_come_back_instead() {
        let (inbox, post) = Inbox::new();
        let (items, hidden) = creature_items(&tr(), JELLY.toys, &[], &post, true, true);
        let (_, shown) = creature_items(&tr(), JELLY.toys, &[], &post, false, true);
        assert_ne!(hidden, shown, "the menu changes when it hides");
        assert_eq!(titles(&items)[2], "Come back");
        choose(&items[2]);
        let got: Vec<String> = inbox
            .take()
            .map(|signal| match signal {
                Signal::ComeBack => "back".to_string(),
                _ => "other".to_string(),
            })
            .collect();
        assert_eq!(got, vec!["back"]);
    }

    #[test]
    fn the_signature_follows_titles_and_switches() {
        let (_inbox, post) = Inbox::new();
        let (_, off) = creature_items(&tr(), JELLY.toys, &modules(false), &post, false, true);
        let (_, again) = creature_items(&tr(), JELLY.toys, &modules(false), &post, false, true);
        let (_, on) = creature_items(&tr(), JELLY.toys, &modules(true), &post, false, true);
        assert_eq!(off, again);
        assert_ne!(off, on, "a switch flipped");
        let (_, french) = creature_items(
            &Tr::new(Lang::Fr, &[&crate::i18n::core::STRINGS, CREATURE]),
            JELLY.toys,
            &modules(false),
            &post,
            false,
            true,
        );
        assert_ne!(off, french, "titles changed");
    }

    #[test]
    fn the_play_submenu_offers_the_kinds_own_toys() {
        let (inbox, post) = Inbox::new();
        let menu = |tr: &Tr, toys| creature_items(tr, toys, &[], &post, false, true).0;
        let items = menu(&tr(), CAILLOU.toys);
        let rows = items[0].submenu_items().expect("the Play submenu");
        assert_eq!(titles(rows), vec!["Offer crystal shards", "Roll a pebble"]);
        assert_eq!(rows[0].glyph, Some(Glyph::Crystal));
        assert_eq!(rows[1].glyph, Some(Glyph::Pebble));
        let items = menu(&tr(), TIGGY.toys);
        let rows = items[0].submenu_items().expect("the Play submenu");
        assert_eq!(titles(rows), vec!["Roll a ball of yarn", "Float a feather"]);
        assert_eq!(rows[0].glyph, Some(Glyph::Yarn));
        assert_eq!(rows[1].glyph, Some(Glyph::Feather));
        choose(&rows[1]);
        let french = Tr::new(Lang::Fr, &[&crate::i18n::core::STRINGS, CREATURE]);
        let items = menu(&french, TIGGY.toys);
        assert_eq!(
            titles(items[0].submenu_items().unwrap()),
            vec!["Lancer une pelote de laine", "Faire voler une plume"]
        );
        let items = menu(&french, CAILLOU.toys);
        assert_eq!(
            titles(items[0].submenu_items().unwrap()),
            vec!["Offrir des éclats de cristal", "Lancer un galet"]
        );
        let got: Vec<_> = inbox
            .take()
            .filter_map(|signal| match signal {
                Signal::Toy(toy) => Some(toy.look),
                _ => None,
            })
            .collect();
        assert_eq!(got, vec![ToyLook::Feather]);
    }

    #[test]
    fn choosing_posts_what_the_row_stands_for() {
        let (inbox, post) = Inbox::new();
        let (items, _) = creature_items(&tr(), JELLY.toys, &modules(true), &post, false, true);
        choose(&items[0]);
        choose(&items[2].submenu_items().unwrap()[1]);
        choose(&items[3]);
        choose(&items[4].submenu_items().unwrap()[0]);
        choose(&items[8]);
        choose(&items[10]);
        choose(&items[11]);
        choose(&items[13].submenu_items().unwrap()[0]);
        choose(&items[14]);
        let got: Vec<String> = inbox
            .take()
            .map(|signal| match signal {
                Signal::Toy(toy) => format!("toy {:?} {:?}", toy.play, toy.look),
                Signal::Module { module, input } => {
                    format!("{module} {} {:?}", input.key.id, input.value)
                }
                Signal::OpenDetail(place) => format!("open {place:?}"),
                Signal::Quit => "quit".to_string(),
                _ => "other".to_string(),
            })
            .collect();
        assert_eq!(
            got,
            vec![
                "brain talk Press",
                "toy Marble Marble",
                "timer start Press",
                "shelf reveal Press",
                "focus focus_now Set(false)",
                "creature edit Press",
                "open Settings",
                "creature shots Set(false)",
                "quit"
            ]
        );
    }

    #[test]
    fn without_module_items_the_groups_stay_apart_and_more_is_gone() {
        let (_inbox, post) = Inbox::new();
        let (items, _) = creature_items(&tr(), JELLY.toys, &[], &post, false, true);
        assert_eq!(
            titles(&items),
            vec![
                "Play",
                "-",
                "Hide",
                "-",
                "Settings\u{2026}",
                "-",
                "Quit Wibble"
            ]
        );
    }
}
