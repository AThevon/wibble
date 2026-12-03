use super::{
    ADDRESS, EDGE_HIDING, HIDE_FOR, IN_SCREENSHOTS, KIND, LANG, LIVELINESS, LOW_POWER, Look,
    LookPrefs, MENU_BAR, NAME, Overrides, POINTER, QUALITY, SHIELDED, SIZE, TALK, TELL, THEME,
};
use crate::behavior::{Liveliness, PointerPlay};
use crate::creature::kind::{self, Kind};
use crate::creature::palette::THEMES;
use crate::i18n::{self, Address, Lang};
use crate::module::ControlKey;
use crate::module::pocket::edit::key as pocket_key;
use crate::module::pocket::{Grid, Pocket, PocketEdit};
use crate::module::{
    Control, CorePane, Group, HideFor, MenuItem, MenuKind, MenuPlace, Module, Page, Part,
    PickStyle, PocketPage, Section, Setup, Talk, Tell, Value,
};
use crate::modules::testing::{TestHost, find, outline, press};
use crate::render::Quality;
use crate::ui::creature_menu::Glyph;

/// The fixed wall clock of the tests, seconds since 1970.
const MET: u64 = 1_800_000_000;

/// A started module with these saved settings and overrides.
fn started(prefs: LookPrefs, overrides: Overrides) -> (Look, TestHost) {
    let mut look = Look::with(overrides);
    look.clock = || MET;
    let mut host = TestHost::new("creature");
    host.prefs.write("creature", &prefs).unwrap();
    look.start(&mut host);
    (look, host)
}

fn plain() -> (Look, TestHost) {
    started(LookPrefs::default(), Overrides::default())
}

#[test]
fn start_hands_the_saved_setup_once() {
    let saved = LookPrefs {
        kind: "jelly".to_string(),
        name: "Plume".to_string(),
        theme: "Matcha".to_string(),
        variants: Default::default(),
        size: 1.3,
        quality: "effects".to_string(),
        battery_on_low_power: false,
        pointer_play: "catch".to_string(),
        shielded: false,
        lang: "fr".to_string(),
        address: "vous".to_string(),
        pocket_cards: 6,
        pocket_suggest: false,
        pocket: None,
        glances: "all".to_string(),
        tell: None,
        talk: "often".to_string(),
        met_at: Some(1_700_000_000),
        lively: "very_lively".to_string(),
        hide_for: "hour".to_string(),
        hide_how: "whole".to_string(),
        edge_hiding: false,
        menu_bar: false,
    };
    let (mut look, mut host) = started(saved, Overrides::default());
    look.poll(&mut host, std::time::Instant::now());
    assert_eq!(
        host.setups,
        [Setup {
            name: "Plume".to_string(),
            kind: "jelly",
            theme: 1,
            size: 1.3,
            quality: Quality::Effects,
            battery_on_low_power: false,
            pointer_play: PointerPlay::Catch,
            shielded: false,
            lang: Some(Lang::Fr),
            address: Address::Vous,
            pocket: Pocket::migrated(6, false),
            tell: Tell::Bubble,
            talk: Talk::Often,
            met_at: 1_700_000_000,
            lively: Liveliness::VeryLively,
            hide_for: HideFor::Hour,
            hide_whole: true,
            edge_hiding: false,
            menu_bar: false,
        }]
    );
    assert_eq!(host.remarks, [], "met before: no hello");
    assert_eq!(host.problems, [], "nothing wrong");
}

#[test]
fn an_update_from_before_the_first_day_was_kept_says_no_hello() {
    // Settings saved by an older Wibble: the creature's, without a day.
    let mut look = Look::with(Overrides::default());
    look.clock = || MET;
    let mut host = TestHost::new("creature");
    host.prefs
        .write("creature", &serde_json::json!({"name": "Blob"}))
        .unwrap();
    look.start(&mut host);
    assert_eq!(host.remarks, [], "no welcome");
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    let met = saved.met_at.unwrap();
    assert!(met + 24 * 3600 < MET, "more than a day back");
    assert_eq!(host.setups[0].met_at, met);
    assert_eq!(saved.name, "Blob", "the rest kept");
    // Only another module's settings: an install from before as well.
    let mut look = Look::with(Overrides::default());
    look.clock = || MET;
    let mut host = TestHost::new("creature");
    host.prefs
        .write("timer", &serde_json::json!({"minutes": 45}))
        .unwrap();
    look.start(&mut host);
    assert_eq!(host.remarks, []);
    assert!(host.setups[0].met_at + 24 * 3600 < MET);
}

#[test]
fn nothing_saved_is_the_default_setup() {
    let mut look = Look::with(Overrides::default());
    look.clock = || MET;
    let mut host = TestHost::new("creature");
    look.start(&mut host);
    assert_eq!(
        host.setups,
        [Setup {
            met_at: MET,
            pocket: Pocket::fresh(true, &[]),
            ..Setup::default()
        }]
    );
}

/// The cards of the everyday pocket of `setup`, row by row.
fn everyday(setup: &Setup) -> Vec<&str> {
    let profile = &setup.pocket.profiles[0];
    let mut slots: Vec<_> = profile.slots.iter().collect();
    slots.sort_by_key(|slot| slot.at.map(|at| (at.row, at.column)));
    slots.iter().map(|slot| slot.card.as_str()).collect()
}

#[test]
fn a_first_launch_starts_with_three_cards_that_need_no_permission_and_what_matters_now() {
    let mut look = Look::with(Overrides::default());
    look.clock = || MET;
    look.battery = || true;
    let mut host = TestHost::new("creature");
    look.start(&mut host);
    assert_eq!(
        everyday(&host.setups[0]),
        [
            "battery/battery",
            "timer/timer",
            "note/note",
            "pocket/choice"
        ]
    );
    assert!(host.setups[0].pocket.profiles[0].slots[3].urgent);
    // Saved at once: the next launch, no longer a first one, reads it.
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(saved.pocket, Some(Pocket::fresh(true, &[])));
    let mut again = Look::with(Overrides::default());
    again.start(&mut host);
    assert_eq!(
        everyday(&host.setups[1]),
        [
            "battery/battery",
            "timer/timer",
            "note/note",
            "pocket/choice"
        ]
    );
    // Each is a card its module offers with nothing saved (on as it
    // comes), from a module that asks for no macOS permission.
    for card in crate::module::pocket::ESSENTIALS {
        let id = card.split('/').next().unwrap();
        let mut module = crate::modules::all()
            .into_iter()
            .find(|m| m.id() == id)
            .unwrap_or_else(|| panic!("no module {id}"));
        let mut fresh = TestHost::new(module.id());
        module.start(&mut fresh);
        let sections = module.settings(&fresh.tr);
        let tile = sections.iter().find_map(|s| s.tile.clone()).unwrap();
        assert_eq!(tile.permission, None, "{id} asks for a permission");
        assert_eq!(tile.status, crate::module::Status::On, "{id} is off");
        assert_ne!(tile.shelf, crate::module::Shelf::Advanced, "{id}");
        let offered = module.catalogue(&fresh.tr);
        let key = card.split('/').nth(1).unwrap();
        assert!(offered.iter().any(|info| info.key.id == key), "{card}");
    }
    // The other profiles are as they always were.
    assert_eq!(
        host.setups[0].pocket.profiles[1..],
        Pocket::default().profiles[1..]
    );
}

#[test]
fn a_mac_without_a_battery_gets_keep_awake_in_its_place() {
    let mut look = Look::with(Overrides::default());
    look.clock = || MET;
    look.battery = || false;
    let mut host = TestHost::new("creature");
    look.start(&mut host);
    assert_eq!(
        everyday(&host.setups[0]),
        [
            "keep_awake/keep_awake",
            "timer/timer",
            "note/note",
            "pocket/choice"
        ]
    );
    // A card whose module is shipped off by default is left out: never a
    // plain tile "Wibble's choice" the user could not tell from a card.
    let fresh = Pocket::fresh(true, &["timer"]);
    let cards: Vec<&str> = fresh.profiles[0]
        .slots
        .iter()
        .map(|slot| slot.card.as_str())
        .collect();
    assert_eq!(cards.len(), 3);
    assert!(!cards.contains(&"timer/timer"), "{cards:?}");
    assert!(
        fresh.profiles[0]
            .slots
            .iter()
            .filter(|slot| slot.tile() == crate::module::pocket::Tile::Choice)
            .all(|slot| slot.urgent)
    );
}

#[test]
fn an_install_that_ran_before_keeps_its_pocket_saved_or_not() {
    // Settings saved, no pocket among them: the pocket it always had,
    // four tiles of Wibble's choice, and nothing is written for it.
    let old = LookPrefs {
        name: "Blob".to_string(),
        ..LookPrefs::default()
    };
    let (_, host) = started(old, Overrides::default());
    // Its tiles made cards by the core once the helpers on are known.
    assert_eq!(host.setups[0].pocket, Pocket::migrated(4, true));
    assert!(host.setups[0].pocket.unpinned());
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(saved.pocket, None);
    // Only another module's settings saved: an install from before too.
    let mut look = Look::with(Overrides::default());
    look.clock = || MET;
    let mut host = TestHost::new("creature");
    host.prefs
        .write("timer", &serde_json::json!({"minutes": 45}))
        .unwrap();
    look.start(&mut host);
    assert_eq!(host.setups[0].pocket, Pocket::migrated(4, true));
    // A pocket of its own: kept as saved.
    let mut mine = Pocket::default();
    mine.profiles[0].slots.truncate(2);
    let kept = LookPrefs {
        pocket: Some(mine.clone()),
        ..LookPrefs::default()
    };
    let (_, host) = started(kept, Overrides::default());
    assert_eq!(host.setups[0].pocket, mine.tidied());
}

#[test]
fn the_first_start_keeps_the_day_and_says_hello_once() {
    let mut look = Look::with(Overrides::default());
    look.clock = || MET;
    let mut host = TestHost::new("creature");
    look.start(&mut host);
    assert_eq!(host.remarks.len(), 1);
    assert!(host.remarks[0].welcome);
    assert_eq!(
        host.remarks[0].text,
        "Hi, I\u{2019}m Wibble! Click me and I\u{2019}ll show you my pocket."
    );
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(saved.met_at, Some(MET));
    // The next start remembers it: no second hello, the same day.
    let mut again = Look::with(Overrides::default());
    again.clock = || MET + 3600;
    let mut next = TestHost::new("creature");
    next.prefs = host.prefs;
    again.start(&mut next);
    assert_eq!(next.remarks, []);
    assert_eq!(next.setups[0].met_at, MET);
    // In French, in the jelly's voice, with "tu" as it comes.
    let mut french = TestHost::new("creature").french();
    Look::with(Overrides::default()).start(&mut french);
    assert_eq!(
        french.remarks[0].text,
        "Coucou, moi c\u{2019}est Wibble\u{a0}! Clique sur moi, je te montre ma poche."
    );
}

#[test]
fn how_it_tells_and_how_often_is_saved_and_handed_over() {
    let (mut look, mut host) = plain();
    let setup = host.setups[0].clone();
    assert_eq!((setup.tell, setup.talk), (Tell::Bubble, Talk::Rarely));
    // Bubble, Pebble, Never, in that order.
    press(&mut look, &mut host, TELL, Value::Pick(1));
    press(&mut look, &mut host, TALK, Value::Pick(0));
    let last = host.setups.last().unwrap();
    assert_eq!((last.tell, last.talk), (Tell::Pill, Talk::UrgentOnly));
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(
        (saved.tell.as_deref(), saved.talk.as_str()),
        (Some("pill"), "never")
    );
    assert_eq!(saved.glances, "quiet", "left as it was");
    press(&mut look, &mut host, TELL, Value::Pick(2));
    press(&mut look, &mut host, TALK, Value::Pick(2));
    let last = host.setups.last().unwrap();
    assert_eq!((last.tell, last.talk), (Tell::Never, Talk::Often));
    press(&mut look, &mut host, TELL, Value::Pick(0));
    assert_eq!(host.setups.last().unwrap().tell, Tell::Bubble);
    let before = host.setups.len();
    press(&mut look, &mut host, TALK, Value::Pick(3));
    press(&mut look, &mut host, TELL, Value::Pick(3));
    assert_eq!(host.setups.len(), before, "out of the list");
}

#[test]
fn what_was_saved_before_becomes_the_nearest_way_of_telling() {
    // "Shows what it notices" and "Talks on its own", as an older Wibble
    // saved them, and what they become.
    let cases = [
        // Nothing over its head: still nothing, whatever it said.
        ("off", "never", Tell::Never, Talk::UrgentOnly),
        ("off", "rarely", Tell::Never, Talk::Rarely),
        ("off", "often", Tell::Never, Talk::Often),
        // Pebbles from one that never spoke: pebbles.
        ("quiet", "never", Tell::Pill, Talk::UrgentOnly),
        ("all", "never", Tell::Pill, Talk::UrgentOnly),
        // Any other: the bubble, at the pace it spoke at.
        ("quiet", "rarely", Tell::Bubble, Talk::Rarely),
        ("quiet", "often", Tell::Bubble, Talk::Often),
        ("all", "rarely", Tell::Bubble, Talk::Rarely),
        ("all", "often", Tell::Bubble, Talk::Often),
        // Unreadable: as a new install.
        ("", "", Tell::Bubble, Talk::Rarely),
    ];
    for (glances, talk, tell, pace) in cases {
        let saved = LookPrefs {
            glances: glances.to_string(),
            talk: talk.to_string(),
            ..LookPrefs::default()
        };
        let (_, host) = started(saved, Overrides::default());
        let setup = &host.setups[0];
        assert_eq!((setup.tell, setup.talk), (tell, pace), "{glances} {talk}");
    }
    // A file from before, as it was written: no `tell` in it.
    let mut host = TestHost::new("creature");
    let old = serde_json::json!({ "glances": "off", "talk": "often", "name": "Plume" });
    host.prefs.write("creature", &old).unwrap();
    let mut look = Look::with(Overrides::default());
    look.start(&mut host);
    assert_eq!(host.setups[0].tell, Tell::Never);
    // Once chosen, the choice wins over what was saved before.
    press(&mut look, &mut host, TELL, Value::Pick(0));
    assert_eq!(host.setups.last().unwrap().tell, Tell::Bubble);
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(
        (saved.glances.as_str(), saved.tell.as_deref()),
        ("off", Some("bubble"))
    );
}

#[test]
fn the_pace_alone_never_changes_how_it_tells() {
    // A new install, or one from before: `tell` not saved yet.
    let (mut look, mut host) = plain();
    assert_eq!(host.setups[0].tell, Tell::Bubble);
    // "Urgent only" picked without touching "How it tells you".
    press(&mut look, &mut host, TALK, Value::Pick(0));
    let last = host.setups.last().unwrap();
    assert_eq!((last.tell, last.talk), (Tell::Bubble, Talk::UrgentOnly));
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(
        (saved.tell.as_deref(), saved.talk.as_str()),
        (Some("bubble"), "never")
    );
    // The pace is still there to change back.
    assert!(find(&look.settings(&host.tr), TALK).is_some());
    press(&mut look, &mut host, TALK, Value::Pick(1));
    let last = host.setups.last().unwrap();
    assert_eq!((last.tell, last.talk), (Tell::Bubble, Talk::Rarely));
}

#[test]
fn pebbles_from_one_that_never_spoke_get_the_quiet_pace_as_a_bubble() {
    let saved = LookPrefs {
        glances: "quiet".to_string(),
        talk: "never".to_string(),
        ..LookPrefs::default()
    };
    let (mut look, mut host) = started(saved, Overrides::default());
    assert_eq!(host.setups[0].tell, Tell::Pill);
    press(&mut look, &mut host, TELL, Value::Pick(0));
    let last = host.setups.last().unwrap();
    assert_eq!((last.tell, last.talk), (Tell::Bubble, Talk::Rarely));
    // "Urgent only" chosen after that is a choice: it stays.
    press(&mut look, &mut host, TALK, Value::Pick(0));
    press(&mut look, &mut host, TELL, Value::Pick(1));
    press(&mut look, &mut host, TELL, Value::Pick(0));
    let last = host.setups.last().unwrap();
    assert_eq!((last.tell, last.talk), (Tell::Bubble, Talk::UrgentOnly));
    // One that spoke keeps its pace when the way is first chosen.
    let saved = LookPrefs {
        talk: "often".to_string(),
        ..LookPrefs::default()
    };
    let (mut look, mut host) = started(saved, Overrides::default());
    press(&mut look, &mut host, TELL, Value::Pick(1));
    press(&mut look, &mut host, TELL, Value::Pick(0));
    assert_eq!(host.setups.last().unwrap().talk, Talk::Often);
}

#[test]
fn how_often_only_shows_for_a_bubble() {
    let (mut look, mut host) = plain();
    let shown = |look: &Look, host: &TestHost| {
        let sections = look.settings(&host.tr);
        (
            find(&sections, TELL).is_some(),
            find(&sections, TALK).is_some(),
        )
    };
    assert_eq!(shown(&look, &host), (true, true));
    press(&mut look, &mut host, TELL, Value::Pick(1));
    assert_eq!(shown(&look, &host), (true, false), "a pebble has no pace");
    press(&mut look, &mut host, TELL, Value::Pick(2));
    assert_eq!(shown(&look, &host), (true, false));
    press(&mut look, &mut host, TELL, Value::Pick(0));
    assert_eq!(shown(&look, &host), (true, true));
}

#[test]
fn the_page_shows_every_choice_in_its_group() {
    let (look, host) = plain();
    assert_eq!(
        outline(&look.settings(&host.tr)).replace(env!("CARGO_PKG_VERSION"), "x.y.z"),
        "== Looks: Looks\n\
         Kinds chosen=0 kind: Your wibble [Jelly (jelly, Curious and playful), Caillou \
         (caillou, Shy and clumsy), Melow (melow, Super chill), Sprig (sprig, Curious and \
         sunny), Tiggy (tiggy, Cocky and mischievous)]\n\
         Write value=\"\" name: Name | Left empty, it’s Wibble.\n\
         Pick chosen=0 theme: Theme [Periwinkle, Matcha, Apricot, Midnight]\n\
         Pick chosen=2 size: Size [Tiny, Small, Standard, Large, Huge] (row)\n\
         == Character: Character\n\
         Pick chosen=1 lively: How lively [Calm, Lively, Very lively] (row) | Every few minutes.\n\
         Pick chosen=1 pointer_play: Plays with the pointer [Off, Chase, Catch] (row) | It runs after it.\n\
         Pick chosen=0 tell: How it tells you [Bubble, Pebble, Never] (row) | In a bubble, in its words. Each thing once.\n\
         Pick chosen=1 talk: How often [Urgent only, Quiet, Often] (row) | A bubble an hour at \
         most. What cannot wait is said at once. Nothing during a call.\n\
         == Hiding: Hiding\n\
         Pick chosen=1 hide_how: Hides [A little, peeking out, Completely] (row) | Nothing of it \
         stays on screen. Its icon in the menu bar calls it back, even when turned off.\n\
         Pick chosen=0 hide_for: Hides for [15 minutes, An hour, Until I call it] (row)\n\
         Switch on=true edge_hiding: Hides at the edge it is dropped at | Drop Wibble past an edge: \
         it hides there, peeking out.\n\
         == Layout: Layout\n\
         Pane: Pocket(Layout)\n\
         == Pockets: Pockets\n\
         Pane: Pocket(Pockets)\n\
         == Shortcut: Shortcut\n\
         Pane: Pocket(Shortcut)\n\
         == Captures: Hide from screenshots\n\
         Scene: SharedScreen { kind: \"jelly\", hidden: false }\n\
         Switch on=false shielded: Hidden from screenshots and screen sharing | On, macOS keeps its windows out of screenshots and screen sharing. During a call it leaves anyway.\n\
         == Language: Language\n\
         Pick chosen=0 lang: Wibble speaks [System, English, Français] (row) | “System” follows macOS’s language.\n\
         == Startup: Menu bar\n\
         Switch on=true menu_bar: Show Wibble in the menu bar | An icon at the top of the screen to find Wibble. Without it: right click Wibble.\n\
         == Energy: Energy\n\
         Pick chosen=1 quality: Quality [Saver, Balanced, Effects] (row) | Balanced: Wibble in \
         full, idle effects at a calm rate.\n\
         Switch on=true low_power: Battery in Low Power Mode | Spends as little as it can \
         while the Mac saves power.\n\
         == About: About\n\
         Say: Version x.y.z.\n\
         Action welcome_again: Welcome | Nothing changes unless you change it there. [Run the welcome \
         again]\n"
    );
    let sections = look.settings(&host.tr);
    assert!(matches!(
        find(&sections, THEME),
        Some(Control::Pick {
            style: PickStyle::Swatches,
            ..
        })
    ));
    let pages: Vec<Page> = sections.iter().map(|s| s.page).collect();
    assert_eq!(
        pages,
        [
            Page::Looks,
            Page::Character,
            Page::Hiding,
            Page::Layout,
            Page::Pockets,
            Page::Shortcut,
            Page::Captures,
            Page::Language,
            Page::Startup,
            Page::Energy,
            Page::About,
        ]
    );
    assert!(matches!(
        find(&sections, NAME),
        Some(Control::Write { hint, .. }) if hint == "Wibble"
    ));
}

#[test]
fn each_pick_is_saved_and_handed_over() {
    let (mut look, mut host) = plain();
    press(&mut look, &mut host, THEME, Value::Pick(3));
    press(&mut look, &mut host, SIZE, Value::Pick(3));
    press(&mut look, &mut host, QUALITY, Value::Pick(0));
    press(&mut look, &mut host, LOW_POWER, Value::Set(false));
    press(&mut look, &mut host, POINTER, Value::Pick(0));
    press(&mut look, &mut host, LANG, Value::Pick(2));
    press(&mut look, &mut host, SHIELDED, Value::Set(true));
    press(
        &mut look,
        &mut host,
        ControlKey::new(pocket_key::GRID),
        Value::Pick(0),
    );
    press(
        &mut look,
        &mut host,
        ControlKey::new(pocket_key::URGENCY),
        Value::Pick(2),
    );
    press(
        &mut look,
        &mut host,
        NAME,
        Value::Text(" Plume ".to_string()),
    );
    assert_eq!(host.setups.len(), 11, "the start, then one per change");
    let mut pocket = Pocket::migrated(4, true);
    PocketEdit::Grid(0, Grid::any(2, 1)).apply(&mut pocket);
    PocketEdit::Urgency(0, 2).apply(&mut pocket);
    assert_eq!(
        host.setups.last(),
        Some(&Setup {
            name: "Plume".to_string(),
            kind: "jelly",
            theme: 3,
            size: 1.3,
            quality: Quality::Battery,
            battery_on_low_power: false,
            pointer_play: PointerPlay::Off,
            shielded: true,
            lang: Some(Lang::Fr),
            address: Address::Tu,
            pocket: pocket.clone(),
            tell: Tell::Bubble,
            talk: Talk::Rarely,
            // Settings saved before, without a day: met more than a day ago.
            met_at: MET - 2 * 24 * 3600,
            lively: Liveliness::Lively,
            hide_for: HideFor::Quarter,
            hide_whole: true,
            edge_hiding: true,
            menu_bar: true,
        })
    );
    // Each change redraws the page; the shield's, the theme's and the
    // size's the menu too (its Wibble submenu marks them).
    let pages = host.changed.iter().filter(|p| **p == Part::Settings);
    assert_eq!(pages.count(), 10);
    assert_eq!(host.changed.iter().filter(|p| **p == Part::Menu).count(), 3);
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(pocket.profiles[0].grid, Grid::any(2, 1));
    assert_eq!(pocket.profiles[0].urgency, 2);
    assert_eq!(
        saved,
        LookPrefs {
            kind: "jelly".to_string(),
            name: "Plume".to_string(),
            theme: "midnight".to_string(),
            variants: Default::default(),
            size: 1.3,
            quality: "battery".to_string(),
            battery_on_low_power: false,
            pointer_play: "off".to_string(),
            shielded: true,
            lang: "fr".to_string(),
            address: "tu".to_string(),
            pocket_cards: 4,
            pocket_suggest: true,
            pocket: Some(pocket),
            glances: "quiet".to_string(),
            tell: None,
            talk: "rarely".to_string(),
            met_at: Some(MET - 2 * 24 * 3600),
            lively: "lively".to_string(),
            hide_for: "quarter".to_string(),
            hide_how: "whole".to_string(),
            edge_hiding: true,
            menu_bar: true,
        }
    );
    press(&mut look, &mut host, LANG, Value::Pick(0));
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(saved.lang, "system");
    assert_eq!(host.setups.last().unwrap().lang, None);
}

#[test]
fn a_pick_out_of_the_list_changes_nothing() {
    let (mut look, mut host) = plain();
    press(&mut look, &mut host, THEME, Value::Pick(THEMES.len()));
    press(&mut look, &mut host, SIZE, Value::Pick(9));
    press(&mut look, &mut host, SIZE, Value::Set(true));
    press(
        &mut look,
        &mut host,
        ControlKey::new(pocket_key::GRID),
        Value::Pick(40),
    );
    press(
        &mut look,
        &mut host,
        ControlKey::new(pocket_key::URGENCY),
        Value::Set(true),
    );
    assert_eq!(host.setups.len(), 1, "only the start");
    assert!(host.changed.is_empty());
}

#[test]
fn the_environment_wins_and_odd_sizes_stay_in_range() {
    let env = Overrides {
        size: Some(2.0),
        quality: Some(Quality::Effects),
        lang: Some(Lang::En),
    };
    let saved = LookPrefs {
        lang: "fr".to_string(),
        ..LookPrefs::default()
    };
    let (look, host) = started(saved, env);
    let setup = &host.setups[0];
    assert_eq!(
        (setup.size, setup.quality, setup.lang),
        (2.0, Quality::Effects, Some(Lang::En))
    );
    let text = outline(&look.settings(&host.tr));
    assert!(
        text.contains(
            "Pick chosen=none size: Size [Tiny, Small, Standard, Large, Huge] (row) | WIBBLE_SIZE is set"
        ),
        "{text}"
    );
    assert!(text.contains("| WIBBLE_QUALITY is set"), "{text}");
    assert!(
        text.contains(
            "Pick chosen=2 lang: Wibble speaks [System, English, Français] (row) | WIBBLE_LANG is set"
        ),
        "{text}"
    );
    let wild = LookPrefs {
        size: 40.0,
        ..LookPrefs::default()
    };
    let (_, host) = started(wild, Overrides::default());
    assert_eq!(host.setups[0].size, 3.0);
    let lost = LookPrefs {
        size: f64::NAN,
        ..LookPrefs::default()
    };
    assert_eq!(Look::with(Overrides::default()).size(), 1.0);
    let mut look = Look::with(Overrides::default());
    look.prefs = lost;
    assert_eq!(look.size(), 1.0);
}

#[test]
fn saved_names_read_in_any_case_and_unknown_ones_are_the_defaults() {
    let saved = LookPrefs {
        theme: " APRICOT ".to_string(),
        quality: "shiny".to_string(),
        pointer_play: "Catch".to_string(),
        lang: "de".to_string(),
        ..LookPrefs::default()
    };
    let (_, host) = started(saved, Overrides::default());
    let setup = &host.setups[0];
    assert_eq!(setup.theme, 2);
    assert_eq!(setup.quality, Quality::Balanced);
    assert_eq!(setup.pointer_play, PointerPlay::Catch);
    assert_eq!(setup.lang, None);
    let unknown = LookPrefs {
        theme: "plaid".to_string(),
        ..LookPrefs::default()
    };
    let (_, host) = started(unknown, Overrides::default());
    assert_eq!(host.setups[0].theme, 0);
}

#[test]
fn every_theme_has_its_name() {
    assert_eq!(kind::JELLY.variants.len(), THEMES.len());
    for (variant, (name, _)) in kind::JELLY.variants.iter().zip(THEMES) {
        assert_eq!(
            variant.name,
            format!("creature.theme.{}", name.to_ascii_lowercase())
        );
    }
    let (_, host) = plain();
    let (_, french) = plain();
    let french = french.french();
    for kind in kind::KINDS {
        for key in [kind.name, kind.character]
            .into_iter()
            .chain(kind.variants.iter().map(|v| v.name))
        {
            assert_ne!(host.tr.get(key), key, "{key} has no English");
            assert_ne!(french.tr.get(key), key, "{key} has no French");
        }
    }
}

/// Every kind's asset there, as when the caillou's, the melow's, the
/// sprig's and the tiggy's are built.
fn both_kinds(prefs: LookPrefs) -> (Look, TestHost) {
    let mut look = Look::with(Overrides::default());
    look.available = |_: &Kind| true;
    look.clock = || MET;
    let mut host = TestHost::new("creature");
    host.prefs.write("creature", &prefs).unwrap();
    look.start(&mut host);
    (look, host)
}

#[test]
fn the_kind_is_offered_only_when_there_is_a_choice() {
    let (look, host) = plain();
    let only_jelly = |_: &Kind| false;
    let mut alone = Look::with(Overrides::default());
    alone.available = only_jelly;
    assert!(find(&alone.settings(&host.tr), KIND).is_none());
    assert!(find(&look.settings(&host.tr), KIND).is_none() || kind::CAILLOU.available());
    let (both, host) = both_kinds(LookPrefs::default());
    let text = outline(&both.settings(&host.tr));
    assert!(
        text.starts_with(
            "== Looks: Looks\n\
             Kinds chosen=0 kind: Your wibble [Jelly (jelly, Curious and playful), \
             Caillou (caillou, Shy and clumsy), Melow (melow, Super chill), Sprig (sprig, \
             Curious and sunny), Tiggy (tiggy, Cocky and mischievous)]\n\
             Write value=\"\" name: Name"
        ),
        "{text}"
    );
    let french = outline(&both.settings(&host.french().tr));
    assert!(
        french.contains(
            "Kinds chosen=0 kind: Votre wibble [Jelly (jelly, Curieux et joueur), \
             Caillou (caillou, Timide et maladroit), Melow (melow, Très cool), Sprig (sprig, \
             Curieux et solaire), Tiggy (tiggy, Fier et espiègle)]"
        ),
        "{french}"
    );
}

#[test]
fn a_kind_chosen_brings_its_own_colours_and_keeps_the_name() {
    let (mut look, mut host) = both_kinds(LookPrefs {
        name: "Plume".to_string(),
        theme: "apricot".to_string(),
        ..LookPrefs::default()
    });
    assert_eq!((host.setups[0].kind, host.setups[0].theme), ("jelly", 2));
    press(&mut look, &mut host, KIND, Value::Pick(1));
    let last = host.setups.last().unwrap();
    assert_eq!(
        (last.kind, last.theme, last.name.as_str()),
        ("caillou", 0, "Plume")
    );
    let text = outline(&look.settings(&host.tr));
    assert!(
        text.contains("Pick chosen=0 theme: Theme [Amethyst, Citrine, Aquamarine, Rose quartz]"),
        "{text}"
    );
    let (_, fr) = plain();
    let french = outline(&look.settings(&fr.french().tr));
    assert!(
        french.contains("theme: Thème [Améthyste, Citrine, Aigue-marine, Quartz rose]"),
        "{french}"
    );
    // The caillou's colour is its own: the jelly's stays apricot.
    press(&mut look, &mut host, THEME, Value::Pick(3));
    assert_eq!(host.setups.last().unwrap().theme, 3);
    press(&mut look, &mut host, KIND, Value::Pick(0));
    assert_eq!(
        (
            host.setups.last().unwrap().kind,
            host.setups.last().unwrap().theme
        ),
        ("jelly", 2)
    );
    press(&mut look, &mut host, KIND, Value::Pick(1));
    assert_eq!(host.setups.last().unwrap().theme, 3);
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(saved.kind, "caillou");
    assert_eq!(saved.theme, "apricot");
    assert_eq!(
        saved.variants.get("caillou").map(String::as_str),
        Some("rose_quartz")
    );
    // The same kind again, or one not offered, changes nothing.
    let count = host.setups.len();
    press(&mut look, &mut host, KIND, Value::Pick(1));
    press(&mut look, &mut host, KIND, Value::Pick(7));
    assert_eq!(host.setups.len(), count);
}

#[test]
fn the_tiggy_chosen_wears_its_coats_in_both_languages() {
    let (mut look, mut host) = both_kinds(LookPrefs::default());
    press(&mut look, &mut host, KIND, Value::Pick(4));
    let last = host.setups.last().unwrap();
    assert_eq!((last.kind, last.theme), ("tiggy", 0));
    let text = outline(&look.settings(&host.tr));
    assert!(
        text.contains("Pick chosen=0 theme: Theme [Amber, Snow, Golden, Midnight]"),
        "{text}"
    );
    let (_, fr) = plain();
    let french = outline(&look.settings(&fr.french().tr));
    assert!(
        french.contains("theme: Thème [Ambre, Neige, Doré, Minuit]"),
        "{french}"
    );
    press(&mut look, &mut host, THEME, Value::Pick(2));
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(saved.kind, "tiggy");
    assert_eq!(
        saved.variants.get("tiggy").map(String::as_str),
        Some("golden")
    );
}

#[test]
fn the_melow_chosen_wears_its_melons_in_both_languages() {
    let (mut look, mut host) = both_kinds(LookPrefs::default());
    press(&mut look, &mut host, KIND, Value::Pick(2));
    let last = host.setups.last().unwrap();
    assert_eq!((last.kind, last.theme), ("melow", 0));
    let text = outline(&look.settings(&host.tr));
    assert!(
        text.contains("Pick chosen=0 theme: Theme [Honeydew, Watermelon, Cantaloupe, Canary]"),
        "{text}"
    );
    let (_, fr) = plain();
    let french = outline(&look.settings(&fr.french().tr));
    assert!(
        french.contains("theme: Thème [Melon miel, Pastèque, Cantaloup, Melon jaune]"),
        "{french}"
    );
    press(&mut look, &mut host, THEME, Value::Pick(3));
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(saved.kind, "melow");
    assert_eq!(
        saved.variants.get("melow").map(String::as_str),
        Some("canary")
    );
}

#[test]
fn the_sprig_chosen_wears_its_pots_in_both_languages() {
    let (mut look, mut host) = both_kinds(LookPrefs::default());
    press(&mut look, &mut host, KIND, Value::Pick(3));
    let last = host.setups.last().unwrap();
    assert_eq!((last.kind, last.theme), ("sprig", 0));
    let text = outline(&look.settings(&host.tr));
    assert!(
        text.contains("Pick chosen=0 theme: Theme [Terracotta, Glazed, Moss, Dusk]"),
        "{text}"
    );
    let (_, fr) = plain();
    let french = outline(&look.settings(&fr.french().tr));
    assert!(
        french.contains("theme: Thème [Terre cuite, Céramique, Mousse, Crépuscule]"),
        "{french}"
    );
    press(&mut look, &mut host, THEME, Value::Pick(1));
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(saved.kind, "sprig");
    assert_eq!(
        saved.variants.get("sprig").map(String::as_str),
        Some("glazed")
    );
}

#[test]
fn a_kind_whose_asset_is_missing_falls_back_to_the_jelly_and_stays_saved() {
    let saved = LookPrefs {
        kind: "caillou".to_string(),
        variants: [("caillou".to_string(), "citrine".to_string())].into(),
        ..LookPrefs::default()
    };
    let mut look = Look::with(Overrides::default());
    look.available = |kind: &Kind| kind.id == "jelly";
    look.clock = || MET;
    let mut host = TestHost::new("creature");
    host.prefs.write("creature", &saved).unwrap();
    look.start(&mut host);
    assert_eq!((host.setups[0].kind, host.setups[0].theme), ("jelly", 0));
    // A change of something else keeps the caillou saved for later.
    press(&mut look, &mut host, SIZE, Value::Pick(0));
    let (kept, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(kept.kind, "caillou");
    // Its asset back, it is the caillou again, in its citrine.
    let (_, host) = both_kinds(kept);
    assert_eq!((host.setups[0].kind, host.setups[0].theme), ("caillou", 1));
}

#[test]
fn the_page_reads_in_french() {
    let (look, host) = plain();
    let host = host.french();
    let text = outline(&look.settings(&host.tr));
    assert!(
        text.contains("theme: Thème [Pervenche, Matcha, Abricot, Minuit]"),
        "{text}"
    );
    assert!(
        text.contains("size: Taille [Minuscule, Petit, Standard, Grand, Énorme]"),
        "{text}"
    );
    assert!(
        text.contains(
            "lang: Wibble parle [Système, English, Français] (row) | «\u{a0}Système\u{a0}»"
        ),
        "{text}"
    );
    assert!(
        text.contains("== Captures: Cacher des captures\nScene: SharedScreen { kind: \"jelly\", hidden: false }\nSwitch on=false shielded: Caché des captures d’écran et du partage d’écran"),
        "{text}"
    );
    assert!(
        !text.contains("creature."),
        "a key without its text: {text}"
    );
}

#[test]
fn a_new_wibble_shows_in_screenshots_and_a_choice_saved_stays() {
    // A new install: nothing saved, Wibble shows in screenshots.
    let (look, host) = plain();
    assert!(!host.setups[0].shielded);
    // Kept out of them by a user before: still kept out.
    let kept = LookPrefs {
        shielded: true,
        ..LookPrefs::default()
    };
    let mut host = TestHost::new("creature");
    host.prefs.write("creature", &kept).unwrap();
    let mut saved = Look::with(Overrides::default());
    saved.start(&mut host);
    assert!(host.setups[0].shielded);
    // As written by an older Wibble, by name.
    let mut host = TestHost::new("creature");
    host.prefs
        .write(
            "creature",
            &serde_json::json!({"shielded": true, "met_at": 1}),
        )
        .unwrap();
    let mut older = Look::with(Overrides::default());
    older.start(&mut host);
    assert!(host.setups[0].shielded);
    let _ = look;
}

#[test]
fn the_menu_shows_and_turns_the_privacy_switch_the_other_way_round() {
    let (mut look, mut host) = plain();
    let item = |look: &Look, host: &TestHost| {
        look.menu(&host.tr)
            .into_iter()
            .find(|item| item.key == IN_SCREENSHOTS)
            .unwrap()
    };
    assert_eq!(
        item(&look, &host),
        MenuItem {
            key: IN_SCREENSHOTS,
            title: "Visible in screenshots".to_string(),
            glyph: Some(Glyph::Eye),
            kind: MenuKind::Switch(true),
            place: MenuPlace::More,
        }
    );
    // Unchecked from the menu: kept out of them, the switch on.
    host.changed.clear();
    press(&mut look, &mut host, IN_SCREENSHOTS, Value::Set(false));
    assert!(host.setups.last().unwrap().shielded);
    assert_eq!(item(&look, &host).kind, MenuKind::Switch(false));
    assert!(outline(&look.settings(&host.tr)).contains("Switch on=true shielded"));
    assert!(host.changed.contains(&Part::Menu));
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert!(saved.shielded);
    // The same again changes nothing: the value is the state, not a flip.
    press(&mut look, &mut host, IN_SCREENSHOTS, Value::Set(false));
    assert!(host.setups.last().unwrap().shielded);
    // The switch turned off: the menu checked again.
    host.changed.clear();
    press(&mut look, &mut host, SHIELDED, Value::Set(false));
    assert_eq!(item(&look, &host).kind, MenuKind::Switch(true));
    assert!(host.changed.contains(&Part::Menu));
    assert!(!host.setups.last().unwrap().shielded);
    // In French.
    let fr = i18n::Tr::new(
        Lang::Fr,
        &[&crate::i18n::core::STRINGS, &super::strings::STRINGS],
    );
    assert_eq!(item(&look, &host).kind, MenuKind::Switch(true));
    let menu = look.menu(&fr);
    let shown = menu.iter().find(|item| item.key == IN_SCREENSHOTS).unwrap();
    assert_eq!(shown.title, "Visible dans les captures");
}

#[test]
fn the_menu_opens_the_pocket_edit_mode_on_the_core_key() {
    let (look, host) = plain();
    let menu = look.menu(&host.tr);
    let edit = &menu[0];
    assert_eq!(edit.key, super::EDIT_POCKET);
    assert_eq!(
        edit.key.id,
        crate::module::pocket::edit::key::EDIT_MODE,
        "the core takes it before the module"
    );
    assert_eq!(edit.title, "Edit the pocket");
    assert_eq!(edit.kind, MenuKind::Do);
    assert_eq!(edit.place, MenuPlace::Pocket);
    let fr = i18n::Tr::new(
        Lang::Fr,
        &[&crate::i18n::core::STRINGS, &super::strings::STRINGS],
    );
    assert_eq!(look.menu(&fr)[0].title, "Modifier la poche");
}

#[test]
fn unreadable_settings_fall_back_and_say_so() {
    let mut host = TestHost::new("creature");
    host.prefs
        .write("creature", &serde_json::json!({ "size": "big" }))
        .unwrap();
    let mut look = Look::with(Overrides::default());
    look.start(&mut host);
    // Unread, it stays out of screenshots and screen sharing.
    assert_eq!(
        host.setups,
        [Setup {
            shielded: true,
            // An install that ran before: the pocket it had then.
            pocket: Pocket::migrated(4, true),
            ..Setup::default()
        }]
    );
    let problem = host.problems.last().cloned().flatten().unwrap();
    assert!(
        problem.starts_with("The settings of Wibble could not be read"),
        "{problem}"
    );
    // The next change saves over it: the problem goes.
    press(&mut look, &mut host, SIZE, Value::Pick(1));
    assert_eq!(host.problems.last(), Some(&None));
}

#[test]
fn the_texts_are_whole_in_both_languages() {
    assert_eq!(
        i18n::check(&[("creature", &super::strings::STRINGS)]),
        Vec::<String>::new()
    );
    let look = Look::new();
    assert_eq!(look.id(), "creature");
    assert_eq!(look.name(&TestHost::new("creature").tr), "Wibble");
}

#[test]
fn a_pocket_from_before_profiles_is_read_from_its_count() {
    // As many tiles as the count (an odd one leaving a cell empty).
    for (saved, grid, tiles) in [
        (0, Grid::any(2, 1), 2),
        (2, Grid::any(2, 1), 2),
        (5, Grid::any(2, 3), 5),
        (6, Grid::any(2, 3), 6),
        (40, Grid::any(2, 3), 6),
    ] {
        let prefs = LookPrefs {
            pocket_cards: saved,
            ..LookPrefs::default()
        };
        let (_, host) = started(prefs, Overrides::default());
        let everyday = &host.setups[0].pocket.profiles[0];
        assert_eq!(
            (everyday.grid, everyday.slots.len()),
            (grid, tiles),
            "{saved} saved"
        );
    }
    // Settings saved before the pocket have its defaults.
    let mut host = TestHost::new("creature");
    host.prefs
        .write("creature", &serde_json::json!({ "theme": "matcha" }))
        .unwrap();
    let mut look = Look::with(Overrides::default());
    look.start(&mut host);
    let setup = &host.setups[0];
    assert_eq!(
        (setup.theme, &setup.pocket),
        (1, &Pocket::migrated(4, true))
    );
}

#[test]
fn the_pocket_reads_its_settings_saved_under_the_old_names() {
    let mut host = TestHost::new("creature");
    host.prefs
        .write(
            "creature",
            &serde_json::json!({ "nest_cards": 6, "nest_suggest": false }),
        )
        .unwrap();
    let mut look = Look::with(Overrides::default());
    look.start(&mut host);
    assert_eq!(host.setups[0].pocket, Pocket::migrated(6, false));
}

#[test]
fn a_change_to_the_pocket_is_saved_whole_and_the_old_count_kept() {
    let prefs = LookPrefs {
        pocket_cards: 3,
        pocket_suggest: false,
        ..LookPrefs::default()
    };
    let (mut look, mut host) = started(prefs, Overrides::default());
    let edit = PocketEdit::Rename(1, "Office".to_string());
    look.input(edit.input(), &mut host);
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    let pocket = saved.pocket.clone().expect("saved");
    // Made from the count first, then changed.
    assert_eq!(pocket.profiles[0].slots.len(), 3);
    assert_eq!(pocket.profiles[1].name, "Office");
    // For an older Wibble sharing the folder.
    assert_eq!((saved.pocket_cards, saved.pocket_suggest), (3, false));
    assert_eq!(host.setups.last().unwrap().pocket, pocket);
    // The pocket saved wins over the count from then on.
    let (_, again) = started(saved, Overrides::default());
    assert_eq!(again.setups[0].pocket, pocket);
    // The same edit again changes nothing.
    let count = host.setups.len();
    look.input(edit.input(), &mut host);
    assert_eq!(host.setups.len(), count);
}

#[test]
fn the_pocket_is_a_pane_and_takes_the_editors_changes() {
    let (mut look, mut host) = plain();
    let sections = look.settings(&host.tr);
    let pocket: Vec<&Section> = sections
        .iter()
        .filter(|s| s.group() == Group::Pocket)
        .collect();
    let parts = [
        PocketPage::Layout,
        PocketPage::Pockets,
        PocketPage::Shortcut,
    ];
    assert_eq!(pocket.len(), parts.len());
    for (section, part) in pocket.iter().zip(parts) {
        assert_eq!(section.controls, [Control::Pane(CorePane::Pocket(part))]);
        assert_eq!(section.page.pocket(), Some(part));
        assert_eq!(section.main, None);
    }
    look.input(PocketEdit::Activate(1).input(), &mut host);
    assert_eq!(host.setups.last().unwrap().pocket.active, "work");
    // A change to the pocket in use, by its place.
    look.input(PocketEdit::Grid(1, Grid::any(4, 1)).input(), &mut host);
    let pocket = &host.setups.last().unwrap().pocket;
    assert_eq!(pocket.profiles[1].grid, Grid::any(4, 1));
    assert_eq!(pocket.profiles[0].grid, Grid::any(2, 2));
    look.input(PocketEdit::Shortcut(false).input(), &mut host);
    assert!(!host.setups.last().unwrap().pocket.shortcut.on);
    assert_eq!(host.changed.last(), Some(&Part::Settings));
}

#[test]
fn the_pocket_settings_read_in_french() {
    let (look, host) = plain();
    let host = host.french();
    let text = outline(&look.settings(&host.tr));
    assert!(
        text.contains("== Layout: Disposition\nPane: Pocket(Layout)\n"),
        "{text}"
    );
}

#[test]
fn the_name_is_saved_tidied_and_handed_over() {
    let (mut look, mut host) = plain();
    assert_eq!(LookPrefs::default().name, "", "no name saved: Wibble");
    assert_eq!(host.setups[0].name, "Wibble");
    press(
        &mut look,
        &mut host,
        NAME,
        Value::Text("  Sir   Wobbles the Magnificent Third ".to_string()),
    );
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(saved.name, "Sir Wobbles the Magnific");
    assert_eq!(saved.name.chars().count(), Setup::NAME_MAX);
    assert_eq!(host.setups.last().unwrap().name, saved.name);
    assert!(matches!(
        find(&look.settings(&host.tr), NAME),
        Some(Control::Write { value, .. }) if *value == saved.name
    ));
    // The same name again changes nothing, but the page shows it tidied
    // again rather than as typed.
    let setups = host.setups.len();
    host.changed.clear();
    press(
        &mut look,
        &mut host,
        NAME,
        Value::Text("Sir Wobbles the Magnific   ".to_string()),
    );
    assert_eq!(host.setups.len(), setups);
    assert_eq!(host.changed, [Part::Settings]);
    // Emptied, it is Wibble again.
    press(&mut look, &mut host, NAME, Value::Text(" \n ".to_string()));
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(saved.name, "");
    assert_eq!(host.setups.last().unwrap().name, "Wibble");
    // Settings saved before the name have none.
    let mut host = TestHost::new("creature");
    host.prefs
        .write("creature", &serde_json::json!({ "theme": "matcha" }))
        .unwrap();
    let mut look = Look::with(Overrides::default());
    look.start(&mut host);
    assert_eq!(host.setups[0].name, "Wibble");
    assert_eq!(host.problems, [], "nothing wrong");
}

#[test]
fn the_sections_read_in_french() {
    let (look, host) = plain();
    let host = host.french();
    let titles: Vec<String> = look
        .settings(&host.tr)
        .into_iter()
        .map(|section| section.title)
        .collect();
    assert_eq!(
        titles,
        [
            "Apparence",
            "Caractère",
            "Se cacher",
            "Disposition",
            "Poches",
            "Raccourci",
            "Cacher des captures",
            "Langue",
            "Barre des menus",
            "Énergie",
            "À propos"
        ]
    );
    let text = outline(&look.settings(&host.tr));
    assert!(
        text.contains("Write value=\"\" name: Nom | Laissé vide"),
        "{text}"
    );
}

#[test]
fn liveliness_and_hiding_are_saved_by_name_and_handed_over() {
    let (mut look, mut host) = plain();
    let setup = host.setups.last().unwrap().clone();
    assert_eq!(setup.lively, Liveliness::Lively, "lively by default");
    assert_eq!(setup.hide_for, HideFor::Quarter);
    assert!(setup.edge_hiding);
    press(&mut look, &mut host, LIVELINESS, Value::Pick(0));
    press(&mut look, &mut host, HIDE_FOR, Value::Pick(2));
    press(&mut look, &mut host, EDGE_HIDING, Value::Set(false));
    let setup = host.setups.last().unwrap();
    assert_eq!(setup.lively, Liveliness::Calm);
    assert_eq!(setup.hide_for, HideFor::UntilCalled);
    assert!(!setup.edge_hiding);
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(
        (saved.lively.as_str(), saved.hide_for.as_str()),
        ("calm", "until_called")
    );
    // Out of range: nothing changes.
    let before = host.setups.len();
    press(&mut look, &mut host, LIVELINESS, Value::Pick(9));
    assert_eq!(host.setups.len(), before);
    // An unknown name reads as the default.
    let odd = LookPrefs {
        lively: "hyper".to_string(),
        hide_for: "forever".to_string(),
        ..LookPrefs::default()
    };
    let (_, host) = started(odd, Overrides::default());
    let setup = host.setups.last().unwrap();
    assert_eq!(
        (setup.lively, setup.hide_for),
        (Liveliness::Lively, HideFor::Quarter)
    );
}

#[test]
fn the_hiding_settings_have_their_own_section() {
    let look = Look::with(Overrides::default());
    let tr = crate::i18n::Tr::new(crate::i18n::Lang::Fr, &[look.strings()]);
    let sections = look.settings(&tr);
    let hiding = sections
        .iter()
        .find(|s| s.title == "Se cacher")
        .expect("a section");
    assert_eq!(hiding.controls.len(), 3);
    assert!(matches!(
        &hiding.controls[0],
        Control::Pick { title, options, chosen: Some(1), .. }
            if title == "Se cache" && options == &["Un peu, il dépasse", "Complètement"]
    ));
    let character = &sections[1];
    assert_eq!(character.page, Page::Character);
    assert!(matches!(
        &character.controls[0],
        Control::Pick { title, options, .. } if title == "Entrain" && options.len() == 3
    ));
}

#[test]
fn it_says_tu_as_it_comes_and_vous_once_asked_in_french_only() {
    let (mut look, host) = plain();
    assert_eq!(host.setups[0].address, Address::Tu);
    // Offered in French, under the language, on the same page.
    let english = outline(&look.settings(&host.tr));
    assert!(!english.contains("address"), "{english}");
    let mut host = host.french();
    let french = outline(&look.settings(&host.tr));
    assert!(
        french.contains("Pick chosen=0 address: Tu ou vous [Wibble tutoie, Wibble vouvoie]\n"),
        "{french}"
    );
    let at = |text: &str, part: &str| text.find(part).unwrap_or(usize::MAX);
    assert!(at(&french, "lang: Wibble parle") < at(&french, "address: Tu ou vous"));
    press(&mut look, &mut host, ADDRESS, Value::Pick(1));
    assert_eq!(host.setups.last().map(|s| s.address), Some(Address::Vous));
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(saved.address, "vous");
    press(&mut look, &mut host, ADDRESS, Value::Pick(0));
    assert_eq!(host.setups.last().map(|s| s.address), Some(Address::Tu));
    // Out of range: nothing changes.
    let before = host.setups.len();
    look.input(
        crate::module::Input {
            key: ADDRESS,
            value: Value::Pick(2),
        },
        &mut host,
    );
    assert_eq!(host.setups.len(), before);
}

#[test]
fn settings_saved_before_tu_or_vous_read_as_tu() {
    let mut host = TestHost::new("creature");
    host.prefs
        .write(
            "creature",
            &serde_json::json!({ "name": "Plume", "lang": "fr" }),
        )
        .unwrap();
    let mut look = Look::with(Overrides::default());
    look.start(&mut host);
    assert_eq!(host.setups[0].address, Address::Tu);
    let odd = LookPrefs {
        address: "toi".to_string(),
        ..LookPrefs::default()
    };
    let (_, host) = started(odd, Overrides::default());
    assert_eq!(host.setups[0].address, Address::Tu);
}

#[test]
fn the_menu_bar_icon_is_on_until_turned_off_and_is_saved() {
    let (mut look, mut host) = started(LookPrefs::default(), Overrides::default());
    assert!(host.setups.last().unwrap().menu_bar, "on as it comes");
    press(&mut look, &mut host, MENU_BAR, Value::Set(false));
    assert!(!host.setups.last().unwrap().menu_bar);
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert!(!saved.menu_bar);
    // Settings from before the icon: it is there.
    let old: LookPrefs = serde_json::from_str(r#"{"name":"Plume"}"#).unwrap();
    assert!(old.menu_bar);
}

#[test]
fn it_hides_completely_unless_told_a_little_and_the_menu_follows() {
    let (mut look, mut host) = plain();
    // Completely, as it comes; an unknown value too.
    assert!(host.setups[0].hide_whole);
    let odd = LookPrefs {
        hide_how: "sideways".to_string(),
        ..LookPrefs::default()
    };
    let (_, odd) = started(odd, Overrides::default());
    assert!(odd.setups.last().unwrap().hide_whole);
    // A little, from the menu's choice or Settings: saved, the menu marks it.
    host.changed.clear();
    press(&mut look, &mut host, super::HIDE_HOW, Value::Pick(0));
    assert!(!host.setups.last().unwrap().hide_whole);
    assert!(host.changed.contains(&Part::Menu));
    let (saved, _) = host.prefs.read::<LookPrefs>("creature");
    assert_eq!(saved.hide_how, "peek");
    // A little, the length's line says how to call it back.
    assert!(
        outline(&look.settings(&host.tr))
            .contains("hide_for: Hides for [15 minutes, An hour, Until I call it] (row) | Click")
    );
    press(&mut look, &mut host, super::HIDE_HOW, Value::Pick(1));
    assert!(host.setups.last().unwrap().hide_whole);
    // Out of range: nothing changes.
    let before = host.setups.len();
    press(&mut look, &mut host, super::HIDE_HOW, Value::Pick(2));
    assert_eq!(host.setups.len(), before);
}

#[test]
fn the_wibble_submenu_holds_its_kinds_colours_and_sizes_and_follows_them() {
    let (mut look, mut host) = both_kinds(LookPrefs::default());
    let looks = |look: &Look, host: &TestHost| -> Vec<MenuItem> {
        look.menu(&host.tr)
            .into_iter()
            .filter(|item| item.place == MenuPlace::Looks)
            .collect()
    };
    let rows = looks(&look, &host);
    let kinds = look.offered().len();
    assert!(kinds >= 2);
    // The kinds, a gap, the colours under their note, a gap, the sizes
    // under theirs.
    assert!(rows[..kinds].iter().all(|row| row.key == KIND));
    assert_eq!(rows[kinds].kind, MenuKind::Gap);
    assert_eq!(rows[kinds + 1].kind, MenuKind::Note);
    assert_eq!(rows[kinds + 1].title, "Colour");
    assert_eq!(
        rows[kinds + 2].kind,
        MenuKind::Swatches {
            kind: "jelly",
            chosen: 0
        }
    );
    assert_eq!(rows[kinds + 4].title, "Size");
    let sizes = &rows[kinds + 5..];
    assert_eq!(sizes.len(), super::SIZES.len());
    let chosen = |rows: &[MenuItem], key: ControlKey| {
        rows.iter()
            .filter(|row| row.key == key && matches!(row.kind, MenuKind::Choice { .. }))
            .position(|row| matches!(row.kind, MenuKind::Choice { chosen: true, .. }))
    };
    assert_eq!(chosen(&rows, KIND), Some(0), "the jelly");
    assert_eq!(chosen(&rows, SIZE), Some(2), "the standard size");
    assert_eq!(rows[0].title, "Jelly");
    // Picked from the menu as from the page: saved, and the menu asked
    // again with its marks moved.
    host.changed.clear();
    press(&mut look, &mut host, SIZE, Value::Pick(4));
    assert!(host.changed.contains(&Part::Menu));
    let rows = looks(&look, &host);
    assert_eq!(chosen(&rows, SIZE), Some(4));
    press(&mut look, &mut host, THEME, Value::Pick(2));
    let rows = looks(&look, &host);
    assert_eq!(
        rows[kinds + 2].kind,
        MenuKind::Swatches {
            kind: "jelly",
            chosen: 2
        }
    );
    // Another kind: its own colours.
    host.changed.clear();
    press(&mut look, &mut host, KIND, Value::Pick(1));
    assert!(host.changed.contains(&Part::Menu));
    let other = look.offered()[1];
    let rows = looks(&look, &host);
    assert_eq!(chosen(&rows, KIND), Some(1));
    assert!(rows.iter().any(|row| matches!(
        row.kind,
        MenuKind::Swatches { kind, .. } if kind == other.id
    )));
}

#[test]
fn with_one_kind_the_wibble_submenu_starts_with_the_colours() {
    let (look, host) = plain();
    let mut alone = look;
    alone.available = |_: &Kind| false;
    let rows: Vec<MenuItem> = alone
        .menu(&host.tr)
        .into_iter()
        .filter(|item| item.place == MenuPlace::Looks)
        .collect();
    assert_eq!(rows[0].kind, MenuKind::Note);
    assert!(rows.iter().all(|row| row.key != KIND));
}
