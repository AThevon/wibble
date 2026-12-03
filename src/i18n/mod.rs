//! Every text the user reads, in English and French. Each module brings its
//! own table ([`Strings`]) with keys `<module id>.<key>`; the core's are
//! `core.*` ([`core::STRINGS`]). [`Tr`] holds the tables merged and answers
//! in the language chosen, falling back to English, then to the key.
//!
//! `{name}` in a text is the creature's name; `{other}` placeholders are
//! filled by [`Tr::with`].
//!
//! `Tr` knows who speaks too: the kind of wibble and whether it says "tu"
//! or "vous" in French. A text the wibble says in its own voice comes
//! from that kind's table first ([`voices`]), then a French "tu" text
//! common to every kind ([`voices::TU`]), then the tables, which say
//! "vous".

pub mod core;
pub mod voices;
pub mod welcome;

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

/// The variable, after the prefix, that picks the language over the system's.
pub const LANG_VAR: &str = "LANG";

/// The name until the user names the creature.
pub const DEFAULT_NAME: &str = "Wibble";

/// The kind speaking until the core says which (`creature::kind::JELLY`).
pub const DEFAULT_KIND: &str = "jelly";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Fr,
}

impl Lang {
    /// `WIBBLE_LANG` (en, fr) if set, else the first of the user's
    /// preferred languages that Wibble speaks (see [`Lang::preferred`]).
    pub fn system() -> Lang {
        if let Some(lang) = crate::env::var(LANG_VAR).and_then(|code| Lang::from_code(&code)) {
            return lang;
        }
        let preferred = objc2_foundation::NSLocale::preferredLanguages();
        Lang::preferred(preferred.iter().map(|tag| tag.to_string()))
    }

    /// The first of `tags` ("de-DE", "fr-CA", "en"...) that is French or
    /// English, else English: the one macOS picks for the app's own
    /// texts (the permission prompts), so both agree.
    pub fn preferred(tags: impl IntoIterator<Item = String>) -> Lang {
        tags.into_iter()
            .find_map(|tag| {
                let tag = tag.trim().to_ascii_lowercase();
                let base = tag.split(['-', '_']).next().unwrap_or_default();
                match base {
                    "fr" => Some(Lang::Fr),
                    "en" => Some(Lang::En),
                    _ => None,
                }
            })
            .unwrap_or(Lang::En)
    }

    /// "en", "fr".
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
        }
    }

    /// The language of `code` ("en", "fr", any case, surrounding spaces ignored).
    pub fn from_code(code: &str) -> Option<Lang> {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" => Some(Lang::En),
            "fr" => Some(Lang::Fr),
            _ => None,
        }
    }
}

/// How the wibble speaks to the user in French: "tu" (the default) or
/// "vous". English has one "you".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Address {
    #[default]
    Tu,
    Vous,
}

impl Address {
    /// "tu", "vous".
    pub fn code(self) -> &'static str {
        match self {
            Address::Tu => "tu",
            Address::Vous => "vous",
        }
    }

    /// The address of `code` ("tu", "vous", any case, spaces ignored).
    pub fn from_code(code: &str) -> Option<Address> {
        match code.trim().to_ascii_lowercase().as_str() {
            "tu" => Some(Address::Tu),
            "vous" => Some(Address::Vous),
            _ => None,
        }
    }
}

/// A table of one module: keys "<id>.<key>", the same keys in both languages.
pub struct Strings {
    pub en: &'static [(&'static str, &'static str)],
    pub fr: &'static [(&'static str, &'static str)],
}

/// The texts of every table, in one language, said by one wibble.
pub struct Tr {
    lang: Lang,
    name: String,
    /// The kind of wibble speaking (`creature::kind::Kind::id`).
    kind: &'static str,
    address: Address,
    /// Each key's English and French text, when its table has it.
    texts: HashMap<&'static str, [Option<&'static str>; 2]>,
    /// Each kind's own lines, by kind and key.
    voiced: HashMap<(&'static str, &'static str), &'static voices::Said>,
    /// The French "tu" texts every kind shares.
    tu: HashMap<&'static str, &'static str>,
}

impl Tr {
    pub fn new(lang: Lang, tables: &[&'static Strings]) -> Tr {
        let mut texts: HashMap<&'static str, [Option<&'static str>; 2]> = HashMap::new();
        for table in tables {
            for (slot, entries) in [(0, table.en), (1, table.fr)] {
                for &(key, text) in entries {
                    texts.entry(key).or_default()[slot] = Some(text);
                }
            }
        }
        let mut voiced = HashMap::new();
        for voice in voices::ALL {
            for (key, said) in voice.lines {
                voiced.insert((voice.kind, *key), said);
            }
        }
        Tr {
            lang,
            name: DEFAULT_NAME.to_string(),
            kind: DEFAULT_KIND,
            address: Address::default(),
            texts,
            voiced,
            tu: voices::TU.iter().copied().collect(),
        }
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    /// The creature's name for `{name}` ("Wibble" until naming lands).
    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_string();
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The kind of wibble speaking: its own lines come first.
    pub fn set_kind(&mut self, kind: &'static str) {
        self.kind = kind;
    }

    pub fn kind(&self) -> &'static str {
        self.kind
    }

    /// "tu" or "vous", in French.
    pub fn set_address(&mut self, address: Address) {
        self.address = address;
    }

    pub fn address(&self) -> Address {
        self.address
    }

    /// The text, falling back to English, then to the key itself (said
    /// once on stderr). Never panics: it runs inside the tick and AppKit
    /// callbacks. For texts without placeholders; [`Tr::with`] for the others.
    ///
    /// The kind's own line comes first, then (in French, said "tu") the
    /// line every kind shares, then the tables.
    pub fn get(&self, key: &'static str) -> &'static str {
        self.get_as(self.address, key)
    }

    fn get_as(&self, address: Address, key: &'static str) -> &'static str {
        if let Some(said) = self.voiced.get(&(self.kind, key)) {
            return match (self.lang, address) {
                (Lang::En, _) => said.en,
                (Lang::Fr, Address::Tu) => said.tu,
                (Lang::Fr, Address::Vous) => said.vous,
            };
        }
        if self.lang == Lang::Fr
            && address == Address::Tu
            && let Some(text) = self.tu.get(key)
        {
            return text;
        }
        let found = self.texts.get(key).and_then(|[en, fr]| match self.lang {
            Lang::En => *en,
            Lang::Fr => fr.or(*en),
        });
        found.unwrap_or_else(|| {
            missing(key);
            key
        })
    }

    /// The text with `{name}` and each `{arg}` filled.
    pub fn with(&self, key: &'static str, args: &[(&str, &str)]) -> String {
        self.with_as(self.address, key, args)
    }

    /// The text as it would be said with `address` (the welcome shows a
    /// line both ways before the user picks one).
    pub fn with_as(&self, address: Address, key: &'static str, args: &[(&str, &str)]) -> String {
        let filled = fill(self.get_as(address, key), &self.name, args);
        match self.lang {
            Lang::Fr => elide(&filled, &self.name),
            Lang::En => filled,
        }
    }
}

/// Says once per key that a text is missing.
fn missing(key: &'static str) {
    static SAID: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let said = SAID.get_or_init(|| Mutex::new(HashSet::new()));
    if let Ok(mut said) = said.lock()
        && said.insert(key)
    {
        crate::log::warning!("no text for {key}");
    }
}

/// `text` with `{name}` and each `{arg}` replaced; unknown placeholders stay.
fn fill(text: &str, name: &str, args: &[(&str, &str)]) -> String {
    let mut filled = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        filled.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            filled.push_str(&rest[open..]);
            return filled;
        };
        let wanted = &after[..close];
        let value = if wanted == "name" {
            Some(name)
        } else {
            args.iter()
                .find(|(arg, _)| *arg == wanted)
                .map(|(_, value)| *value)
        };
        match value {
            Some(value) => filled.push_str(value),
            None => filled.push_str(&rest[open..open + close + 2]),
        }
        rest = &after[close + 1..];
    }
    filled.push_str(rest);
    filled
}

/// French: "de" and "que" before the creature's name elided when it starts
/// with a vowel ("la poche d’Oscar", "qu’Iris"), as French writes them.
fn elide(text: &str, name: &str) -> String {
    let vowel = name
        .chars()
        .next()
        .is_some_and(|c| "aeiouyàâäéèêëîïôöùûüAEIOUYÀÂÄÉÈÊËÎÏÔÖÙÛÜ".contains(c));
    if !vowel || name.is_empty() {
        return text.to_string();
    }
    let mut out = text.to_string();
    for (word, short) in [
        ("de", "d\u{2019}"),
        ("De", "D\u{2019}"),
        ("que", "qu\u{2019}"),
        ("Que", "Qu\u{2019}"),
    ] {
        let long = format!("{word} {name}");
        let mut at = 0;
        while let Some(found) = out[at..].find(&long) {
            let start = at + found;
            // A word of its own: at the start, or after a space or a quote.
            let alone = out[..start]
                .chars()
                .last()
                .is_none_or(|c| c.is_whitespace() || "«\u{a0}(\"".contains(c));
            if alone {
                out.replace_range(start..start + word.len() + 1, short);
                at = start + short.len() + name.len();
            } else {
                at = start + long.len();
            }
        }
    }
    out
}

/// The `{placeholders}` of `text`, sorted, each once.
pub(crate) fn placeholders(text: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            break;
        };
        names.push(&after[..close]);
        rest = &after[close + 1..];
    }
    names.sort_unstable();
    names.dedup();
    names
}

/// Problems with a set of tables, each given with its prefix (the module
/// id, or "core"): a key missing in one language, a key twice, placeholders
/// that differ between EN and FR, a key without its table's prefix. Used by
/// a test over `core::STRINGS` and every module's table.
pub fn check(tables: &[(&str, &'static Strings)]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut owner: HashMap<&str, &str> = HashMap::new();
    for &(prefix, table) in tables {
        let start = format!("{prefix}.");
        for (lang, entries, other) in [("en", table.en, table.fr), ("fr", table.fr, table.en)] {
            let mut keys_seen = HashSet::new();
            for &(key, text) in entries {
                if !keys_seen.insert(key) {
                    problems.push(format!("{prefix}: {key} twice in {lang}"));
                }
                if lang == "en" && !key.starts_with(&start) {
                    problems.push(format!("{prefix}: {key} does not start with {start}"));
                }
                match other.iter().find(|(other_key, _)| *other_key == key) {
                    None => {
                        let missing_in = if lang == "en" { "fr" } else { "en" };
                        problems.push(format!("{prefix}: {key} missing in {missing_in}"));
                    }
                    Some(&(_, other_text)) => {
                        if lang == "en" && placeholders(text) != placeholders(other_text) {
                            problems.push(format!(
                                "{prefix}: {key} has other placeholders in en and fr"
                            ));
                        }
                    }
                }
            }
        }
        for &(key, _) in table.en {
            if let Some(first) = owner.insert(key, prefix)
                && first != prefix
            {
                problems.push(format!("{prefix}: {key} also in the {first} table"));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    static SAMPLE: Strings = Strings {
        en: &[
            ("calls.title", "Calls"),
            ("calls.since", "In a call since {time}"),
            ("calls.only_en", "English only"),
            ("calls.who", "{name} keeps quiet"),
        ],
        fr: &[
            ("calls.title", "Appels"),
            ("calls.since", "En appel depuis {time}"),
            ("calls.who", "{name} se tait"),
        ],
    };

    #[test]
    fn the_first_preferred_language_it_speaks_wins() {
        let pick = |tags: &[&str]| Lang::preferred(tags.iter().map(|t| t.to_string()));
        assert_eq!(pick(&["fr-FR", "en"]), Lang::Fr);
        assert_eq!(pick(&["fr-CA"]), Lang::Fr);
        assert_eq!(pick(&["en-FR", "fr"]), Lang::En);
        assert_eq!(pick(&["de-DE", "fr-FR", "en"]), Lang::Fr);
        assert_eq!(pick(&["ja", "en-GB", "fr"]), Lang::En);
        assert_eq!(pick(&["fur", "de"]), Lang::En);
        assert_eq!(pick(&[]), Lang::En);
    }

    #[test]
    fn a_text_comes_in_its_language_then_in_english_then_as_its_key() {
        let fr = Tr::new(Lang::Fr, &[&SAMPLE]);
        assert_eq!(fr.get("calls.title"), "Appels");
        assert_eq!(fr.get("calls.only_en"), "English only");
        assert_eq!(fr.get("calls.nowhere"), "calls.nowhere");
        let en = Tr::new(Lang::En, &[&SAMPLE]);
        assert_eq!(en.get("calls.title"), "Calls");
        assert_eq!(en.lang(), Lang::En);
    }

    #[test]
    fn placeholders_are_filled_and_the_name_follows_naming() {
        let mut tr = Tr::new(Lang::Fr, &[&SAMPLE]);
        assert_eq!(
            tr.with("calls.since", &[("time", "14:05")]),
            "En appel depuis 14:05"
        );
        assert_eq!(tr.with("calls.who", &[]), "Wibble se tait");
        tr.set_name("Plume");
        assert_eq!(tr.name(), "Plume");
        assert_eq!(tr.with("calls.who", &[]), "Plume se tait");
        assert_eq!(fill("{a} and {b", "x", &[("a", "1")]), "1 and {b");
        assert_eq!(fill("{unknown}!", "x", &[]), "{unknown}!");
        assert_eq!(
            elide("La poche de Oscar", "Oscar"),
            "La poche d\u{2019}Oscar"
        );
        assert_eq!(
            elide("De Iris et que Iris", "Iris"),
            "D\u{2019}Iris et qu\u{2019}Iris"
        );
        assert_eq!(elide("La poche de Mochi", "Mochi"), "La poche de Mochi");
        assert_eq!(elide("Monde Oscar", "Oscar"), "Monde Oscar");
    }

    #[test]
    fn languages_read_from_their_codes() {
        assert_eq!(Lang::from_code(" FR "), Some(Lang::Fr));
        assert_eq!(Lang::from_code("en"), Some(Lang::En));
        assert_eq!(Lang::from_code("de"), None);
        assert_eq!(Lang::Fr.code(), "fr");
        assert_eq!(Lang::from_code(Lang::En.code()), Some(Lang::En));
    }

    #[test]
    fn the_check_finds_every_kind_of_problem() {
        static BAD: Strings = Strings {
            en: &[
                ("music.on", "Dance {bpm}"),
                ("music.on", "Again"),
                ("calls.title", "Wrong table"),
            ],
            fr: &[("music.on", "Danse"), ("music.only_fr", "Seul")],
        };
        let problems = check(&[("calls", &SAMPLE), ("music", &BAD)]);
        let has = |part: &str| problems.iter().any(|p| p.contains(part));
        assert!(has("calls: calls.only_en missing in fr"), "{problems:?}");
        assert!(has("music: music.on twice in en"), "{problems:?}");
        assert!(
            has("music: music.on has other placeholders"),
            "{problems:?}"
        );
        assert!(
            has("music: calls.title does not start with music."),
            "{problems:?}"
        );
        assert!(has("music: music.only_fr missing in en"), "{problems:?}");
        assert!(
            has("music: calls.title also in the calls table"),
            "{problems:?}"
        );
    }

    static SAID: Strings = Strings {
        en: &[
            ("creature.welcome", "Base hello, {name}."),
            (
                "welcome.again.body",
                "Nothing changes unless you change it here.",
            ),
            ("calls.title", "Calls"),
        ],
        fr: &[
            ("creature.welcome", "Bonjour de base, {name}."),
            (
                "welcome.again.body",
                "Rien ne change, sauf ce que vous changez ici.",
            ),
            ("calls.title", "Appels"),
        ],
    };

    #[test]
    fn the_kind_speaks_first_then_the_tu_texts_then_the_tables_then_the_key() {
        let mut fr = Tr::new(Lang::Fr, &[&SAID]);
        assert_eq!(fr.kind(), "jelly");
        assert_eq!(fr.address(), Address::Tu);
        let jelly = voices::ALL[1]
            .lines
            .iter()
            .find(|(key, _)| *key == "creature.welcome")
            .map(|(_, said)| *said)
            .expect("the jelly says hello");
        assert_eq!(fr.get("creature.welcome"), jelly.tu);
        fr.set_address(Address::Vous);
        assert_eq!(fr.get("creature.welcome"), jelly.vous);
        // No kind's line: the shared tu text, else the table's vous.
        assert_eq!(
            fr.get("welcome.again.body"),
            "Rien ne change, sauf ce que vous changez ici."
        );
        fr.set_address(Address::Tu);
        assert!(fr.get("welcome.again.body").contains("tu changes"));
        assert_eq!(fr.get("calls.title"), "Appels");
        assert_eq!(fr.get("calls.nowhere"), "calls.nowhere");
        fr.set_kind("caillou");
        assert_ne!(fr.get("creature.welcome"), jelly.tu);
        assert_eq!(fr.kind(), "caillou");
        // A kind without a voice says the tables' words.
        fr.set_kind("dragon");
        assert_eq!(fr.get("creature.welcome"), "Bonjour de base, {name}.");
        let mut en = Tr::new(Lang::En, &[&SAID]);
        assert_eq!(en.get("creature.welcome"), jelly.en);
        en.set_address(Address::Vous);
        assert_eq!(en.get("creature.welcome"), jelly.en, "one you in English");
        assert_eq!(
            en.get("welcome.again.body"),
            "Nothing changes unless you change it here."
        );
    }

    #[test]
    fn a_text_is_said_either_way_on_demand() {
        let mut fr = Tr::new(Lang::Fr, &[&SAID]);
        fr.set_name("Oscar");
        let tu = fr.with_as(Address::Tu, "creature.welcome", &[]);
        let vous = fr.with_as(Address::Vous, "creature.welcome", &[]);
        assert!(tu.contains("Oscar") && vous.contains("Oscar"));
        assert!(voices::says_tu(&tu) && !voices::says_vous(&tu), "{tu}");
        assert!(
            voices::says_vous(&vous) && !voices::says_tu(&vous),
            "{vous}"
        );
        assert_eq!(fr.with("creature.welcome", &[]), tu);
        assert_eq!(Address::from_code(" Vous "), Some(Address::Vous));
        assert_eq!(Address::from_code(Address::Tu.code()), Some(Address::Tu));
        assert_eq!(Address::from_code("toi"), None);
    }

    #[test]
    fn the_core_table_is_whole() {
        assert_eq!(check(&[("core", &core::STRINGS)]), Vec::<String>::new());
        let tr = Tr::new(Lang::Fr, &[&core::STRINGS]);
        assert_eq!(tr.with("core.pocket.label", &[]), "La poche de Wibble");
    }
}
