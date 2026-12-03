//! Where every setting lives in the detail view: each module's sections,
//! every one of them turned on so that all their controls show, land on
//! the page the window's plan gives them (the "where each setting goes"
//! table), every page has its titles, and no choice of more than two
//! options is left stacked on a page. Safe boot is forced first: nothing
//! is watched, nothing asks macOS.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use wibble::i18n::{self, Lang, Strings, Tr};
use wibble::module::{
    Control, ControlKey, CorePane, Group, Module, Page, PickStyle, PocketPage, Section, Shelf,
    Status, Value,
};
use wibble::modules::{self, testing, testing::TestHost};

/// Every module, started and polled on its own host in `lang`, then each
/// of its main switches turned on, the brain's too.
fn all_on(lang: Lang) -> Vec<(Box<dyn Module>, TestHost)> {
    wibble::safe_boot::force();
    let mut now = Instant::now();
    let mut started: Vec<(Box<dyn Module>, TestHost)> = modules::all()
        .into_iter()
        .map(|module| {
            if module.id() == "brain" {
                made_up_brain()
            } else {
                module
            }
        })
        .map(|mut module| {
            let mut host = TestHost::new(module.id());
            if lang == Lang::Fr {
                host = host.french();
            }
            module.start(&mut host);
            now += Duration::from_millis(33);
            module.poll(&mut host, now);
            (module, host)
        })
        .collect();
    for (module, host) in &mut started {
        // Twice: a switch may bring another section with its own.
        for _ in 0..2 {
            let mains: Vec<ControlKey> = module
                .settings(&host.tr)
                .iter()
                .filter_map(Section::main_switch)
                .filter(|(_, on)| !on)
                .map(|(key, _)| key)
                .collect();
            for key in mains {
                testing::press(module.as_mut(), host, key, Value::Set(true));
            }
        }
        // The brain comes with nobody chosen: Claude Code, the engine with
        // the most settings (its model, its account), is picked here.
        if module.id() == "brain" {
            let engine = (ControlKey::new("engine"), Value::Pick(2));
            testing::press(module.as_mut(), host, engine.0, engine.1);
        }
    }
    started
}

/// The brain with made-up parts: turned on, it looks for Claude Code in
/// a made-up folder and reads a made-up plan, so no test runs the real
/// one on this Mac.
fn made_up_brain() -> Box<dyn Module> {
    use std::path::PathBuf;
    use std::sync::Arc;
    use wibble::modules::brain::{
        Brain, Canned, Engine, Found, InMemory, Isolation, Memory, Parts,
    };
    Box::new(Brain::with(Parts {
        secrets: Arc::new(InMemory::default()),
        memory: Memory::in_dir(None),
        dir: None,
        make: Box::new(|_| Box::new(Canned(Ok(String::new()))) as Box<dyn Engine>),
        find: Arc::new(|tool, _| {
            Some(Found {
                path: PathBuf::from(format!("/made/up/{}", tool.binary())),
                isolation: Isolation::SafeMode,
                auth: true,
            })
        }),
        plan: Arc::new(|_, _, _| Some(wibble::modules::brain::Plan::Unknown)),
        home: None,
        inherited: None,
        status: Arc::new(|_, _, _, _| None),
        scout: wibble::modules::brain::Scout::bare(),
    }))
}

/// Where each control with a key of every module lives: "module/key" to
/// its page; a pane the core draws as "module/pane:Part".
fn places(started: &[(Box<dyn Module>, TestHost)]) -> BTreeMap<String, Page> {
    let mut places = BTreeMap::new();
    for (module, host) in started {
        for section in module.settings(&host.tr) {
            for control in section.all_controls() {
                let name = match control {
                    Control::Switch { key, .. }
                    | Control::Pick { key, .. }
                    | Control::Write { key, .. }
                    | Control::Secret { key, .. }
                    | Control::Kinds { key, .. }
                    | Control::Options { key, .. }
                    | Control::Press { key, .. }
                    | Control::Action { key, .. } => {
                        // Repeated controls (a memory's buttons) by their id.
                        key.id.to_string()
                    }
                    Control::Pane(CorePane::Pocket(part)) => format!("pane:{part:?}"),
                    Control::Scene(_) => "scene".to_string(),
                    Control::Say(_)
                    | Control::State { .. }
                    | Control::Code(_)
                    | Control::Link { .. }
                    | Control::Fold { .. } => continue,
                };
                let at = format!("{}/{name}", module.id());
                // A service's main switch may also be its line elsewhere
                // (Music's, among the reactions): it lives there.
                let mirror =
                    matches!(control, Control::Switch { key, .. } if section.main == Some(*key));
                if mirror && places.contains_key(&at) {
                    continue;
                }
                let before = places.insert(at.clone(), section.page);
                assert!(
                    before.is_none_or(|page| page == section.page),
                    "{at} on two pages"
                );
            }
        }
    }
    places
}

/// The window's plan: where each setting goes. The pocket's pages are
/// the core's (the pocket's editor, its parts).
const MOVES: &[(&str, Page)] = &[
    ("agenda/on", Page::Services),
    ("agenda/remind", Page::Services),
    ("agents/critical", Page::Services),
    ("agents/on", Page::Services),
    ("agents/step_in", Page::Services),
    ("apps/on", Page::Reactions),
    ("battery/on", Page::Services),
    ("battery/react", Page::Services),
    ("brain/claude_account", Page::Mind),
    ("brain/claude_model", Page::Mind),
    ("brain/engine", Page::Mind),
    ("brain/flair", Page::Mind),
    ("brain/long", Page::Mind),
    ("brain/mem_add", Page::Memories),
    ("brain/on", Page::Mind),
    ("brain/remarks", Page::Character),
    ("brain/remember", Page::Memory),
    ("calls/on", Page::Reactions),
    ("clipboard/keep", Page::Services),
    ("clipboard/on", Page::Services),
    ("creature/edge_hiding", Page::Hiding),
    ("creature/hide_for", Page::Hiding),
    ("creature/kind", Page::Looks),
    ("creature/lang", Page::Language),
    ("creature/lively", Page::Character),
    ("creature/low_power", Page::Energy),
    ("creature/menu_bar", Page::Startup),
    ("creature/name", Page::Looks),
    ("creature/pane:Layout", Page::Layout),
    ("creature/pane:Pockets", Page::Pockets),
    ("creature/pane:Shortcut", Page::Shortcut),
    ("creature/pointer_play", Page::Character),
    ("creature/quality", Page::Energy),
    ("creature/shielded", Page::Captures),
    ("creature/size", Page::Looks),
    ("creature/talk", Page::Character),
    ("creature/tell", Page::Character),
    ("creature/theme", Page::Looks),
    ("creature/welcome_again", Page::About),
    ("disk/on", Page::Services),
    ("disk/warn", Page::Services),
    ("focus/follow_system", Page::Reactions),
    ("keep_awake/length", Page::Services),
    ("keep_awake/low_battery", Page::Services),
    ("keep_awake/on", Page::Services),
    ("music/ask_tempo", Page::Services),
    ("music/on", Page::Reactions),
    ("network/on", Page::Services),
    ("network/react", Page::Services),
    ("note/on", Page::Services),
    ("presence/away", Page::Reactions),
    ("presence/late", Page::Reactions),
    ("reminders/nudge", Page::Services),
    ("reminders/on", Page::Services),
    ("shelf/finder", Page::Services),
    ("shelf/keep", Page::Services),
    ("shelf/keep_given", Page::Services),
    ("shelf/let_go", Page::Services),
    ("shelf/on", Page::Services),
    ("shelf/text", Page::Services),
    ("system/disk", Page::Services),
    ("system/network", Page::Services),
    ("system/on", Page::Services),
    ("system/top_apps", Page::Services),
    ("timer/calm", Page::Reactions),
    ("timer/length", Page::Services),
    ("timer/on", Page::Services),
    ("updates/automatic", Page::Updates),
    ("watches/on", Page::Services),
];

#[test]
fn every_known_setting_lives_where_the_plan_puts_it() {
    let started = all_on(Lang::En);
    let places = places(&started);
    let mut wrong = Vec::new();
    for (at, page) in MOVES {
        match places.get(*at) {
            Some(found) if found == page => {}
            Some(found) => wrong.push(format!("{at}: on {found:?}, not {page:?}")),
            None => wrong.push(format!("{at}: not shown")),
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}\nall: {places:#?}");
    // The brain's conversations and the cleanups of the plan.
    let brain = |key: &str| places.get(&format!("brain/{key}")).copied();
    assert_eq!(brain("keep"), Some(Page::Conversations));
    assert_eq!(brain("fresh"), Some(Page::Conversations));
    // "Talk with Wibble" left Answers: the nav's Talk is the way.
    assert_eq!(brain("talk"), None);
    // Whether the shortcut opens the Ask field: drawn by Pocket ›
    // Shortcut beside the keys, sent to the brain, not one of its sections.
    assert_eq!(brain("shortcut"), None);
    // "Stay calm now" is in the creature's menu, not on a page.
    assert!(!places.keys().any(|at| at.starts_with("focus/now_")));
    // Tu or vous: in French only, under the language.
    assert_eq!(places.get("creature/address"), None);
    let french = self::places(&all_on(Lang::Fr));
    assert_eq!(french.get("creature/address"), Some(&Page::Language));
}

#[test]
fn every_section_has_a_page_of_its_group_and_tiles_only_on_tiles() {
    for lang in [Lang::En, Lang::Fr] {
        for (module, host) in all_on(lang) {
            let id = module.id();
            for section in module.settings(&host.tr) {
                let group = section.group();
                assert!(
                    group.pages().contains(&section.page),
                    "{id}: {:?} not a page of {group:?}",
                    section.page
                );
                assert_ne!(group, Group::Talk, "{id}: no settings in Talk");
                assert!(!section.title.trim().is_empty(), "{id}: a section untitled");
                assert_eq!(
                    section.page.tiles(),
                    section.tile.is_some(),
                    "{id}: {} has a tile only on a page of tiles",
                    section.title
                );
                if let Some(tile) = &section.tile {
                    let on = section.main_switch().is_none_or(|(_, on)| on);
                    assert_eq!(tile.status == Status::Off, !on, "{id}: its dot");
                }
            }
        }
    }
}

#[test]
fn every_service_has_one_tile_under_its_shelf() {
    let started = all_on(Lang::En);
    let mut shelves: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (module, host) in &started {
        let tiles: Vec<Section> = module
            .settings(&host.tr)
            .into_iter()
            .filter(|s| s.tile.is_some())
            .collect();
        assert!(tiles.len() <= 1, "{}: one tile at most", module.id());
        if let Some(tile) = tiles.first().and_then(|s| s.tile.clone()) {
            shelves
                .entry(format!("{:?}", tile.shelf))
                .or_default()
                .push(module.id());
        }
    }
    let shelf = |shelf: Shelf| {
        shelves
            .get(&format!("{shelf:?}"))
            .cloned()
            .unwrap_or_default()
    };
    assert_eq!(
        shelf(Shelf::Apps),
        ["agenda", "agents", "music", "reminders"]
    );
    assert_eq!(shelf(Shelf::Mac), ["battery", "system"]);
    assert_eq!(
        shelf(Shelf::Tools),
        ["keep_awake", "note", "shelf", "timer", "watches"]
    );
    // Last on the page, off as they come: nothing less than before.
    assert_eq!(shelf(Shelf::Advanced), ["clipboard", "disk", "network"]);
    assert_eq!(Shelf::ALL.last(), Some(&Shelf::Advanced));
    for mut module in modules::all() {
        if !shelf(Shelf::Advanced).contains(&module.id()) {
            continue;
        }
        let mut fresh = TestHost::new(module.id());
        module.start(&mut fresh);
        let id = module.id();
        assert!(module.cards(&fresh.tr).is_empty(), "{id}: off as it comes");
        assert!(
            !module.catalogue(&fresh.tr).is_empty(),
            "{id}: still offered"
        );
    }
}

/// Every choice of more than two options is one row with its sheet (or
/// the theme's swatches), never options stacked on the page.
fn no_stacked_choice_of_more_than_two(sections: &[Section], id: &str) {
    for section in sections {
        for control in section.all_controls() {
            if let Control::Pick {
                title,
                options,
                style,
                ..
            } = control
                && options.len() > 2
            {
                assert!(
                    matches!(style, PickStyle::Row(_) | PickStyle::Swatches),
                    "{id}: {title} has {} options stacked on the page",
                    options.len()
                );
            }
        }
    }
}

#[test]
fn no_choice_of_more_than_two_options_is_stacked_on_a_page() {
    for lang in [Lang::En, Lang::Fr] {
        for (mut module, mut host) in all_on(lang) {
            let id = module.id();
            no_stacked_choice_of_more_than_two(&module.settings(&host.tr), id);
            if id == "brain" {
                // Each engine, each of its presets.
                for engine in 0..3 {
                    let pick = |key, at| (ControlKey::new(key), Value::Pick(at));
                    let (key, value) = pick("engine", engine);
                    testing::press(module.as_mut(), &mut host, key, value);
                    for preset in ["api_preset", "local_preset"] {
                        for at in 0..3 {
                            let (key, value) = pick(preset, at);
                            testing::press(module.as_mut(), &mut host, key, value);
                            no_stacked_choice_of_more_than_two(&module.settings(&host.tr), id);
                        }
                    }
                }
            }
        }
    }
}

/// The core's table and every module's, in `lang`.
fn tr(lang: Lang) -> Tr {
    let mut tables: Vec<&'static Strings> = vec![&i18n::core::STRINGS];
    tables.extend(modules::all().iter().map(|m| m.strings()));
    Tr::new(lang, &tables)
}

#[test]
fn every_group_page_and_shelf_has_its_titles_in_both_languages() {
    let keys: Vec<&str> = i18n::core::STRINGS.en.iter().map(|(k, _)| *k).collect();
    for lang in [Lang::En, Lang::Fr] {
        let tr = tr(lang);
        let says = |key: &'static str| {
            assert!(keys.contains(&key), "{key} is not in the core's table");
            let text = tr.with(key, &[]);
            assert!(
                !text.trim().is_empty() && !text.starts_with("core.") && !text.contains('{'),
                "{key} in {lang:?}: {text:?}"
            );
            text
        };
        for group in Group::ALL {
            says(group.title_key());
            for page in group.pages() {
                assert_eq!(page.group(), group, "{page:?}");
            }
        }
        for page in Page::ALL {
            let title = says(page.title_key());
            // Sentence case: a capital first, the rest as written.
            assert!(
                title.chars().next().is_some_and(char::is_uppercase),
                "{title}"
            );
            if let Some(key) = page.about_key() {
                let about = says(key);
                assert!(about.ends_with('.'), "{page:?}: {about}");
            }
        }
        for shelf in Shelf::ALL {
            says(shelf.title_key());
        }
        for status in [Status::On, Status::Off, Status::Waiting] {
            says(status.words_key());
        }
    }
    // Every page is in exactly one group, in nav order.
    let listed: Vec<Page> = Group::ALL
        .iter()
        .flat_map(|g| g.pages().iter().copied())
        .collect();
    assert_eq!(listed, Page::ALL);
    let names = |lang| {
        let tr = tr(lang);
        Group::ALL
            .iter()
            .map(|g| tr.with(g.title_key(), &[]))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(Lang::Fr),
        [
            "Discuter",
            "Wibble",
            "Poche",
            "Services",
            "IA",
            "Confidentialité",
            "Général"
        ]
    );
    assert_eq!(
        names(Lang::En),
        [
            "Talk", "Wibble", "Pocket", "Services", "AI", "Privacy", "General"
        ]
    );
    let pages = |group: Group, lang| {
        let tr = tr(lang);
        group
            .pages()
            .iter()
            .filter(|p| p.parent().is_none())
            .map(|p| tr.with(p.title_key(), &[]))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        pages(Group::Wibble, Lang::Fr),
        ["Apparence", "Caractère", "Réactions et calme", "Se cacher"]
    );
    assert_eq!(
        pages(Group::Pocket, Lang::Fr),
        ["Disposition", "Poches", "Raccourci"]
    );
    assert_eq!(
        pages(Group::Brain, Lang::Fr),
        ["Cerveau", "Mémoire", "Conversations"]
    );
    assert_eq!(
        pages(Group::Privacy, Lang::Fr),
        [
            "Captures et partage d’écran",
            "Ce qui part, et où",
            "Autorisations"
        ]
    );
    assert_eq!(
        pages(Group::General, Lang::Fr),
        ["Langue", "Démarrage", "Énergie", "Mises à jour", "À propos"]
    );
    // The pocket's pages show the parts of its editor.
    let parts: Vec<PocketPage> = Group::Pocket
        .pages()
        .iter()
        .filter_map(|p| p.pocket())
        .collect();
    assert_eq!(parts.len(), 3);
}

#[test]
fn quality_says_saver_balanced_effects() {
    let started = all_on(Lang::Fr);
    let (creature, host) = &started[0];
    let sections = creature.settings(&host.tr);
    let quality = sections
        .iter()
        .flat_map(|s| s.all_controls())
        .find_map(|c| match c {
            Control::Pick { key, options, .. } if key.id == "quality" => Some(options.clone()),
            _ => None,
        });
    assert_eq!(
        quality.as_deref(),
        Some(
            ["Économe", "Équilibrée", "Effets"]
                .map(String::from)
                .as_slice()
        )
    );
}

#[test]
fn every_link_goes_to_a_page_that_is_there() {
    use wibble::module::Link;
    let started = all_on(Lang::En);
    let sections: Vec<(&str, Section)> = started
        .iter()
        .flat_map(|(module, host)| {
            module
                .settings(&host.tr)
                .into_iter()
                .map(move |s| (module.id(), s))
        })
        .collect();
    for (id, section) in &sections {
        for control in section.all_controls() {
            let Control::Link { to, title, .. } = control else {
                continue;
            };
            let there = match to {
                Link::Page(page) => sections.iter().any(|(_, s)| s.page == *page),
                Link::Service(module) => sections
                    .iter()
                    .any(|(m, s)| m == module && s.tile.is_some()),
            };
            assert!(there, "{id}: {title} goes to {to:?}, not there");
        }
    }
}
