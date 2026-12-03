//! Every module, started and polled on a test host as the app would, with
//! no window and nothing watched: safe boot is forced first, since an
//! integration test links the library without `cfg(test)` and the modules
//! would otherwise start their real watchers.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use wibble::i18n::{self, Lang};
use wibble::module::{Control, ControlKey, MenuItem, MenuKind, Module, Section};
use wibble::modules::{self, testing::TestHost};

/// How many ticks each module is polled.
const POLLS: u32 = 5;

/// Every module, started and polled on its own host in `lang`.
fn started(lang: Lang) -> Vec<(Box<dyn Module>, TestHost)> {
    wibble::safe_boot::force();
    let mut now = Instant::now();
    modules::all()
        .into_iter()
        .map(|mut module| {
            let mut host = TestHost::new(module.id());
            if lang == Lang::Fr {
                host = host.french();
            }
            module.start(&mut host);
            for _ in 0..POLLS {
                now += Duration::from_millis(33);
                module.poll(&mut host, now);
            }
            (module, host)
        })
        .collect()
}

fn key_of(control: &Control) -> Option<ControlKey> {
    match control {
        Control::Switch { key, .. }
        | Control::Pick { key, .. }
        | Control::Write { key, .. }
        | Control::Secret { key, .. }
        | Control::Kinds { key, .. }
        | Control::Options { key, .. }
        | Control::Press { key, .. }
        | Control::Action { key, .. } => Some(*key),
        Control::Say(_)
        | Control::State { .. }
        | Control::Code(_)
        | Control::Pane(_)
        | Control::Scene(_)
        | Control::Link { .. }
        | Control::Fold { .. } => None,
    }
}

/// Every text a module shows in its sections and menu items.
fn texts(sections: &[Section], menu: &[MenuItem]) -> Vec<String> {
    let mut texts = Vec::new();
    for section in sections {
        texts.push(section.title.clone());
        for control in section.all_controls() {
            match control {
                Control::Switch { title, about, .. } => {
                    texts.push(title.clone());
                    texts.extend(about.clone());
                }
                Control::Pick {
                    title,
                    options,
                    about,
                    ..
                } => {
                    texts.push(title.clone());
                    texts.extend(options.iter().cloned());
                    texts.extend(about.clone());
                }
                Control::Options {
                    title,
                    options,
                    about,
                    ..
                } => {
                    texts.push(title.clone());
                    for option in options {
                        texts.push(option.name.clone());
                        texts.extend(option.note.clone());
                        texts.extend(option.state.clone());
                    }
                    texts.extend(about.clone());
                }
                Control::Write {
                    title, hint, about, ..
                }
                | Control::Secret {
                    title, hint, about, ..
                } => {
                    texts.push(title.clone());
                    texts.push(hint.clone());
                    texts.extend(about.clone());
                }
                Control::Kinds { title, options, .. } => {
                    texts.push(title.clone());
                    for option in options {
                        texts.push(option.name.clone());
                        texts.push(option.character.clone());
                    }
                }
                Control::Press { title, .. } => texts.push(title.clone()),
                Control::Action {
                    title,
                    about,
                    button,
                    ..
                } => {
                    texts.push(title.clone());
                    texts.extend(about.clone());
                    texts.push(button.clone());
                }
                Control::Say(said) | Control::Code(said) => texts.push(said.clone()),
                Control::State { title, about } => {
                    texts.push(title.clone());
                    texts.push(about.clone());
                }
                Control::Link { title, about, .. } => {
                    texts.push(title.clone());
                    texts.extend(about.clone());
                }
                Control::Fold { title, .. } => texts.extend(title.clone()),
                Control::Pane(_) | Control::Scene(_) => {}
            }
        }
    }
    texts.extend(menu.iter().map(|item| item.title.clone()));
    texts
}

#[test]
fn every_module_starts_and_polls_without_a_problem() {
    for (module, host) in started(Lang::En) {
        let id = module.id();
        assert!(
            host.problems.iter().all(Option::is_none),
            "{id} reported {:?}",
            host.problems
        );
        assert!(!module.name(&host.tr).trim().is_empty(), "{id} has no name");
    }
}

#[test]
fn every_module_gives_a_section() {
    for (module, host) in started(Lang::En) {
        assert!(
            !module.settings(&host.tr).is_empty(),
            "{} gives no section",
            module.id()
        );
    }
}

#[test]
fn control_keys_are_unique_per_module() {
    for (module, host) in started(Lang::En) {
        let id = module.id();
        let mut seen = HashSet::new();
        for section in module.settings(&host.tr) {
            for control in section.all_controls() {
                // A service's main switch may also be its line elsewhere
                // (Music's, on its page and among the reactions): one
                // setting, the same key.
                if let Some(key) = key_of(control)
                    && section.main != Some(key)
                {
                    assert!(seen.insert(key), "{id}: {key:?} twice in its settings");
                }
            }
        }
        // In the menu, one row per key, but the choices of one key (a
        // size each) apart by what they pick; headings and gaps send nothing.
        let mut seen = HashSet::new();
        for item in module.menu(&host.tr) {
            let pick = match item.kind {
                MenuKind::Note | MenuKind::Gap => continue,
                MenuKind::Choice { pick, .. } => Some(pick),
                _ => None,
            };
            assert!(
                seen.insert((item.key, pick)),
                "{id}: {:?} twice in its menu",
                item.key
            );
        }
    }
}

#[test]
fn the_string_tables_agree_in_english_and_french() {
    let mut tables = vec![("core", &i18n::core::STRINGS)];
    let all = modules::all();
    tables.extend(all.iter().map(|module| (module.id(), module.strings())));
    let problems = i18n::check(&tables);
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn every_shown_text_resolves_in_both_languages() {
    let mut keys: Vec<&str> = i18n::core::STRINGS.en.iter().map(|(k, _)| *k).collect();
    for module in modules::all() {
        keys.extend(module.strings().en.iter().map(|(k, _)| *k));
    }
    for lang in [Lang::En, Lang::Fr] {
        for (module, host) in started(lang) {
            let id = module.id();
            let shown = texts(&module.settings(&host.tr), &module.menu(&host.tr));
            assert!(!shown.is_empty(), "{id} shows nothing in {lang:?}");
            for text in shown {
                assert!(
                    !keys.contains(&text.as_str()),
                    "{id} shows the bare key {text:?} in {lang:?}"
                );
                assert!(
                    !text.contains("{name}"),
                    "{id} leaves {{name}} unfilled in {text:?} ({lang:?})"
                );
            }
        }
    }
}

/// Every card a module shows, started as the app would, is in its
/// catalogue (the list a page offers to add to the pocket), and every
/// module with a catalogue has a main switch that adding its card can
/// turn on.
#[test]
fn every_card_shown_is_in_its_catalogue() {
    use wibble::module::pocket::CardId;
    for (module, host) in started(Lang::En) {
        let catalogue: Vec<CardId> = module
            .catalogue(&host.tr)
            .iter()
            .map(|info| CardId::new(module.id(), info.key))
            .collect();
        for card in module.cards(&host.tr) {
            let id = CardId::new(module.id(), card.key.item(0));
            assert!(catalogue.contains(&id), "{id:?} is not in its catalogue");
        }
        if !catalogue.is_empty() {
            let main = module
                .settings(&host.tr)
                .iter()
                .find_map(Section::main_switch);
            assert!(main.is_some(), "{}: no main switch", module.id());
        }
    }
}
