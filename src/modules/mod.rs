//! The modules: each reads its own settings, watches one thing on the Mac
//! and expresses it through the creature (`crate::module` is the contract).

pub mod access;
pub mod agenda;
pub mod agents;
pub mod apps;
pub mod battery;
pub mod brain;
pub mod calls;
pub(crate) mod claude_accounts;
pub mod clipboard;
pub mod creature;
pub mod disk;
pub mod focus;
pub mod games;
pub mod keep_awake;
pub mod licences;
pub mod login;
pub mod music;
pub mod network;
pub mod note;
pub mod presence;
pub mod reminders;
pub mod report;
pub mod sensing;
pub mod shelf;
pub mod smoke;
pub mod system;
/// Compiled always (small): `tests/modules_headless.rs` and the examples use it.
pub mod testing;
pub mod timer;
pub mod updates;
pub mod watches;

use crate::module::Module;

/// Every module, `creature` first (its setup applies before the others start),
/// then one line each, alphabetical.
pub fn all() -> Vec<Box<dyn Module>> {
    vec![
        Box::new(creature::Look::new()),
        Box::new(agenda::Agenda::new()),
        Box::new(agents::Agents::new()),
        Box::new(apps::Apps::new()),
        Box::new(battery::Battery::new()),
        Box::new(brain::Brain::new()),
        Box::new(calls::Calls::new()),
        Box::new(clipboard::Clipboard::new()),
        Box::new(disk::Disk::new()),
        Box::new(focus::Focus::new()),
        Box::new(games::Games::new()),
        Box::new(keep_awake::KeepAwake::new()),
        Box::new(licences::Licences::new()),
        Box::new(login::Login::new()),
        Box::new(music::Music::new()),
        Box::new(network::Network::new()),
        Box::new(note::Note::new()),
        Box::new(presence::Presence::new()),
        Box::new(reminders::Reminders::new()),
        Box::new(report::Report::new()),
        Box::new(shelf::Shelf::new()),
        Box::new(system::System::new()),
        Box::new(timer::Timer::new()),
        Box::new(updates::Updates::new()),
        Box::new(watches::Watches::new()),
    ]
}

/// The modules shipped off by default, whatever their own `Default`
/// says: one id per line, alphabetical. A module found broken in a beta
/// goes here until it is fixed, and one line is all it takes: with
/// nothing saved for it, its main switch reads off (`Prefs::shipping_off`),
/// the welcome no longer turns it on, and the first pocket leaves its
/// card out. Nothing is removed: its tile, its page and its switch stay,
/// and whoever turned it on or changed one of its settings keeps it as
/// saved. Only a module whose settings have an `on` switch can be listed
/// ([`SWITCHED`]).
pub const OFF_BY_DEFAULT: &[&str] = &[];

/// The modules [`OFF_BY_DEFAULT`] may list: those whose settings start
/// with an `on` switch (not `presence`, which has two switches of its
/// own and no `on`).
pub const SWITCHED: &[&str] = &[
    "agenda",
    "agents",
    "apps",
    "battery",
    "brain",
    "calls",
    "clipboard",
    "disk",
    "games",
    "keep_awake",
    "music",
    "network",
    "note",
    "reminders",
    "shelf",
    "system",
    "timer",
    "watches",
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::path::Path;

    use crate::i18n::{self, Strings};

    /// The core table and every module's, with their prefixes.
    fn tables() -> Vec<(&'static str, &'static Strings)> {
        let mut tables = vec![
            ("core", &i18n::core::STRINGS),
            ("welcome", &i18n::welcome::STRINGS),
        ];
        tables.extend(super::all().iter().map(|m| (m.id(), m.strings())));
        tables
    }

    /// A section's main switch is one of its own switches, and the
    /// sections that a switch turns on wholly name it (not focus: its
    /// Focus mode by hand works whether macOS's Focus is followed or not).
    #[test]
    fn every_main_switch_is_a_switch_of_its_section() {
        use crate::module::Control;
        let tr = crate::modules::testing::TestHost::new("creature").tr;
        let mut named = Vec::new();
        for module in super::all() {
            for section in module.settings(&tr) {
                let Some(main) = section.main else {
                    continue;
                };
                let found = section
                    .controls
                    .iter()
                    .any(|control| matches!(control, Control::Switch { key, .. } if *key == main));
                assert!(found, "{}: {:?} is not a switch here", module.id(), main);
                named.push(module.id());
            }
        }
        assert_eq!(
            named,
            [
                "agenda",
                "agents",
                "apps",
                "battery",
                "brain",
                "calls",
                "clipboard",
                "disk",
                "games",
                "keep_awake",
                "music",
                "music",
                "network",
                "note",
                "presence",
                "reminders",
                "shelf",
                "system",
                "timer",
                "watches"
            ]
        );
    }

    /// Any module with a main switch can be shipped off by default with
    /// one line: started with nothing saved, its main switch reads off and
    /// it offers no card; with its defaults it is as its own `Default`
    /// says; and what was saved for it wins over the list.
    #[test]
    fn a_module_listed_off_by_default_starts_off_until_the_user_says_otherwise() {
        use crate::module::Control;
        use crate::prefs::Prefs;
        // Leaked once: the list is `'static` in the app.
        let listed: &'static [&'static str] = super::SWITCHED;
        let main_switch = |id: &'static str, prefs: Prefs| {
            let mut host = crate::modules::testing::TestHost::new(id);
            host.prefs = prefs;
            let mut module = super::all().into_iter().find(|m| m.id() == id).unwrap();
            module.start(&mut host);
            let sections = module.settings(&host.tr);
            let main = sections.iter().find_map(|s| s.main).unwrap_or_else(|| {
                panic!("{id} has no main switch");
            });
            let on =
                sections
                    .iter()
                    .flat_map(|s| s.all_controls())
                    .find_map(|control| match control {
                        Control::Switch { key, on, .. } if *key == main => Some(*on),
                        _ => None,
                    });
            (on.unwrap(), module.cards(&host.tr).len())
        };
        let mut on_as_it_comes = Vec::new();
        for id in listed {
            let (on, _) = main_switch(id, Prefs::in_memory());
            if on {
                on_as_it_comes.push(*id);
            }
            let (on, cards) = main_switch(id, Prefs::in_memory().shipping_off(listed));
            assert!(!on, "{id}: listed, it starts off");
            assert_eq!(cards, 0, "{id}: off, it offers no card");
            // Turned on by the user (anything saved): the list no longer decides.
            let mut saved = Prefs::in_memory().shipping_off(listed);
            saved.write(id, &serde_json::json!({ "on": true })).unwrap();
            assert!(main_switch(id, saved).0, "{id}: what was saved wins");
        }
        // The list changes something: these are on unless listed.
        assert_eq!(
            on_as_it_comes,
            [
                "apps",
                "battery",
                "calls",
                "games",
                "keep_awake",
                "music",
                "note",
                "shelf",
                "system",
                "timer",
                "watches"
            ]
        );
        // Every module with a main switch but presence (two switches, no
        // `on`) is one that can be listed, and what ships today lists
        // only such modules.
        let tr = crate::modules::testing::TestHost::new("creature").tr;
        let mut switched: Vec<&str> = super::all()
            .iter()
            .filter(|m| m.settings(&tr).iter().any(|s| s.main.is_some()))
            .map(|m| m.id())
            .collect();
        switched.dedup();
        switched.retain(|id| *id != "presence");
        assert_eq!(switched, super::SWITCHED);
        for id in super::OFF_BY_DEFAULT {
            assert!(
                super::SWITCHED.contains(id),
                "{id} has no switch to turn off"
            );
        }
        let mut sorted = super::OFF_BY_DEFAULT.to_vec();
        sorted.sort_unstable();
        assert_eq!(sorted, super::OFF_BY_DEFAULT, "alphabetical");
    }

    /// Every card a module can offer is in its catalogue, on or off, with
    /// a title and a line about it in both languages; the first pockets
    /// name only cards that exist.
    #[test]
    fn every_card_is_in_the_catalogue_of_its_module() {
        use crate::module::pocket::{Pocket, Profile, Tile, available};
        let mut host = crate::modules::testing::TestHost::new("creature");
        let modules: Vec<_> = super::all()
            .iter()
            .map(|m| (m.id(), m.name(&host.tr), m.catalogue(&host.tr), false))
            .collect();
        let listed = available(&modules, &Profile::default());
        let cards: Vec<&str> = listed.iter().map(|a| a.card.as_str()).collect();
        assert_eq!(
            cards,
            [
                "agenda/agenda",
                "agents/claude",
                "agents/codex",
                "battery/battery",
                "clipboard/clipboard",
                "disk/disk",
                "keep_awake/keep_awake",
                "network/network",
                "note/note",
                "reminders/reminders",
                "shelf/held",
                "system/cpu",
                "timer/timer",
                "watches/watches"
            ]
        );
        for lang in [crate::i18n::Lang::En, crate::i18n::Lang::Fr] {
            if lang == crate::i18n::Lang::Fr {
                host = host.french();
            }
            for module in super::all() {
                for info in module.catalogue(&host.tr) {
                    assert!(!info.title.contains('.'), "{}: {}", module.id(), info.title);
                    assert!(info.about.ends_with('.'), "{}: {}", module.id(), info.about);
                }
            }
        }
        for profile in &Pocket::default().profiles {
            for slot in profile.slots.iter().filter(|s| s.tile() == Tile::Card) {
                assert!(cards.contains(&slot.card.as_str()), "{:?}", slot.card);
            }
        }
    }

    #[test]
    fn every_table_has_both_languages_and_its_own_prefix() {
        assert_eq!(i18n::check(&tables()), Vec::<String>::new());
    }

    /// Every kind has a voice, and every line a wibble says its own way
    /// is a text of a base table with the same placeholders, so the tables
    /// stay whole and the check above stays true.
    #[test]
    fn every_voice_says_texts_the_tables_have() {
        let mut kinds: Vec<&str> = crate::creature::kind::KINDS.iter().map(|k| k.id).collect();
        kinds.sort_unstable();
        assert_eq!(kinds, i18n::voices::KINDS);
        let tables = tables();
        let base = |key: &str| {
            tables
                .iter()
                .find_map(|(_, table)| table.en.iter().find(|(k, _)| *k == key))
                .map(|(_, text)| *text)
        };
        let mut wrong = Vec::new();
        for voice in i18n::voices::ALL {
            for (key, said) in voice.lines {
                match base(key) {
                    None => wrong.push(format!("{}: {key} is in no table", voice.kind)),
                    Some(text) if i18n::placeholders(text) != i18n::placeholders(said.en) => {
                        wrong.push(format!("{}: {key} has other placeholders", voice.kind));
                    }
                    Some(_) => {}
                }
            }
        }
        for (key, text) in i18n::voices::TU {
            match base(key) {
                None => wrong.push(format!("tu: {key} is in no table")),
                Some(base) if i18n::placeholders(base) != i18n::placeholders(text) => {
                    wrong.push(format!("tu: {key} has other placeholders"));
                }
                Some(_) => {}
            }
        }
        assert_eq!(wrong, Vec::<String>::new());
    }

    /// Every table, merged, in `lang`, said by `kind` to someone it says
    /// `address` to.
    fn said_by(kind: &'static str, lang: i18n::Lang, address: i18n::Address) -> i18n::Tr {
        let tables: Vec<&'static Strings> = tables().iter().map(|(_, table)| *table).collect();
        let mut tr = i18n::Tr::new(lang, &tables);
        tr.set_kind(kind);
        tr.set_address(address);
        tr
    }

    /// Every table, merged, in French, said by `kind` to someone it says
    /// `address` to.
    fn french(kind: &'static str, address: i18n::Address) -> i18n::Tr {
        said_by(kind, i18n::Lang::Fr, address)
    }

    /// The keys of what the wibble says to the user, outside Settings:
    /// its bubbles and glances, what its pocket says (its empty pocket
    /// too), the chat, its troubles, the whole welcome (the step that
    /// asks tu or vous aside: it names both), and every key a kind words
    /// its own way.
    fn said_keys() -> Vec<&'static str> {
        let said = |key: &str| {
            [
                "brain.err_",
                "brain.trouble_",
                "core.pocket.",
                "core.talk.",
                "welcome.",
            ]
            .iter()
            .any(|start| key.starts_with(start))
                || ["brain.ask_remember", "brain.changed", "brain.hint"].contains(&key)
                || key.ends_with(".glance")
                || [".glance_", ".remark_", ".say_", "_said"]
                    .iter()
                    .any(|part| key.contains(part))
        };
        let mut keys: Vec<&'static str> = tables()
            .iter()
            .flat_map(|(_, table)| table.en.iter().map(|(key, _)| *key))
            .filter(|key| said(key) && !key.starts_with("welcome.address."))
            .collect();
        assert!(
            keys.len() > 100,
            "only {} keys: the filter is off",
            keys.len()
        );
        for key in i18n::voices::VOICED {
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        keys
    }

    /// Said "tu", nothing the wibble says still says "vous", whatever
    /// the kind: its own lines, its bubbles and glances, what its pocket
    /// says (its empty pocket too), the chat, its troubles, the whole
    /// welcome.
    #[test]
    fn said_tu_nothing_the_wibble_says_says_vous() {
        let keys = said_keys();
        let mut wrong = Vec::new();
        for kind in i18n::voices::KINDS {
            let tr = french(kind, i18n::Address::Tu);
            for key in &keys {
                let text = tr.get(key);
                if i18n::voices::says_vous(text) {
                    wrong.push(format!("{kind}: {key}: {text}"));
                }
            }
        }
        assert_eq!(wrong, Vec::<String>::new());
    }

    /// And said "vous", nothing it says says "tu": a kind's own line
    /// never slips into the other register.
    #[test]
    fn said_vous_nothing_the_wibble_says_says_tu() {
        let keys = said_keys();
        let mut wrong = Vec::new();
        for kind in i18n::voices::KINDS {
            let tr = french(kind, i18n::Address::Vous);
            for key in &keys {
                let text = tr.get(key);
                if i18n::voices::says_tu(text) {
                    wrong.push(format!("{kind}: {key}: {text}"));
                }
            }
        }
        assert_eq!(wrong, Vec::<String>::new());
    }

    /// Every kind says every voiced key its own way, in English, in tu
    /// and in vous: `Tr` hands out that kind's line, never the tables'
    /// nor another kind's, and no two kinds share one.
    #[test]
    fn every_kind_says_every_voiced_key_its_own_way() {
        use i18n::{Address, Lang};
        let forms = [
            (Lang::En, Address::Tu),
            (Lang::En, Address::Vous),
            (Lang::Fr, Address::Tu),
            (Lang::Fr, Address::Vous),
        ];
        let mut wrong = Vec::new();
        for (lang, address) in forms {
            for key in i18n::voices::VOICED {
                let mut heard: Vec<(&str, &str)> = Vec::new();
                for voice in i18n::voices::ALL {
                    let text = said_by(voice.kind, lang, address).get(key);
                    let own = voice
                        .lines
                        .iter()
                        .find(|(k, _)| *k == key)
                        .map(|(_, said)| match (lang, address) {
                            (Lang::En, _) => said.en,
                            (Lang::Fr, Address::Tu) => said.tu,
                            (Lang::Fr, Address::Vous) => said.vous,
                        });
                    if own != Some(text) {
                        wrong.push(format!("{}: {key} is not its own line", voice.kind));
                    }
                    if let Some((other, _)) = heard.iter().find(|(_, said)| *said == text) {
                        wrong.push(format!("{} and {other}: {key}: {text}", voice.kind));
                    }
                    heard.push((voice.kind, text));
                }
            }
        }
        assert_eq!(wrong, Vec::<String>::new());
    }

    /// Settings are the app's voice, not the wibble's: the same words
    /// whether it says tu or vous, whatever the kind (the one line a
    /// wibble says there, its warning before a heavy model, is held apart
    /// by the brain's own test).
    #[test]
    fn settings_say_the_same_in_tu_and_in_vous() {
        use i18n::{Address, Lang};
        for lang in [Lang::En, Lang::Fr] {
            let jelly = said_by("jelly", lang, Address::Tu);
            for kind in i18n::voices::KINDS {
                let tu = said_by(kind, lang, Address::Tu);
                let vous = said_by(kind, lang, Address::Vous);
                for module in super::all() {
                    assert_eq!(
                        module.settings(&tu),
                        module.settings(&vous),
                        "{kind}, {lang:?}: {}",
                        module.id()
                    );
                    assert_eq!(
                        module.settings(&tu),
                        module.settings(&jelly),
                        "{kind} and the jelly, {lang:?}: {}",
                        module.id()
                    );
                }
            }
        }
    }

    /// Every key-shaped literal outside the tests that names a table's
    /// prefix, and every one passed straight to `get` or `with`, is a key:
    /// `Tr::get` never panics and shows a missing key as is. Keys picked
    /// from a constant array or held in a variable are literals somewhere
    /// too, so this finds them as well.
    #[test]
    fn every_key_the_code_names_exists() {
        let tables = tables();
        let keys: HashSet<&str> = tables
            .iter()
            .flat_map(|(_, table)| table.en.iter().map(|(key, _)| *key))
            .collect();
        let prefixes: Vec<String> = tables.iter().map(|(p, _)| format!("{p}.")).collect();
        let mut named = Vec::new();
        collect(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut named,
        );
        let mut unknown = Vec::new();
        let mut checked = 0;
        for (file, literal, direct) in &named {
            let tabled = prefixes.iter().any(|p| literal.starts_with(p.as_str()));
            if !(tabled || *direct) {
                continue;
            }
            checked += 1;
            if !keys.contains(literal.as_str()) {
                unknown.push(format!("{file}: {literal}"));
            }
        }
        assert!(checked > 100, "only {checked} keys found: the scan is off");
        assert_eq!(unknown, Vec::<String>::new());
    }

    /// The key-shaped literals (`word.word...`, lowercase) of the files
    /// under `dir` that are not tests or string tables, each with whether
    /// it is passed straight to `get(` or `with(`.
    fn collect(dir: &Path, out: &mut Vec<(String, String, bool)>) {
        for entry in std::fs::read_dir(dir).expect("src/ is readable") {
            let path = entry.expect("src/ is readable").path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if path.is_dir() {
                collect(&path, out);
                continue;
            }
            let skipped = name == "strings.rs"
                || name == "tests.rs"
                || name.ends_with("_tests.rs")
                || path.ends_with("i18n/core.rs");
            if skipped || !name.ends_with(".rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("sources are UTF-8");
            let code = text.split("#[cfg(test)]\nmod tests {").next().unwrap_or("");
            let file = path.display().to_string();
            let mut rest = code;
            while let Some(open) = rest.find('"') {
                let before = rest[..open].trim_end();
                let after = &rest[open + 1..];
                let Some(close) = after.find('"') else { break };
                let literal = &after[..close];
                if is_key_shaped(literal) {
                    let direct = before.ends_with(".get(") || before.ends_with(".with(");
                    out.push((file.clone(), literal.to_string(), direct));
                }
                rest = &after[close + 1..];
            }
        }
    }

    fn is_key_shaped(literal: &str) -> bool {
        let mut parts = literal.split('.');
        let first = parts.next().unwrap_or("");
        let word = |w: &str| {
            !w.is_empty()
                && w.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        };
        word(first) && literal.contains('.') && parts.all(word)
    }
}
