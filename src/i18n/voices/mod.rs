//! Who says it: the texts a wibble says in its own voice, one table per
//! kind, each line in English and in French twice (to someone it says
//! "tu" to, and to someone it says "vous" to), and the French texts said
//! to someone it says "tu" to whatever the kind (`TU`). `Tr::get` looks
//! here first; the tables of `i18n` stay the last word, in "vous".
//!
//! A key here is a key of a base table too (a test sees to it), with the
//! same `{placeholders}`.

mod caillou;
mod jelly;
mod melow;
mod sprig;
mod tiggy;
mod tu;

pub use tu::TU;

/// One line, the way one wibble says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Said {
    pub en: &'static str,
    /// In French, to someone it says "tu" to.
    pub tu: &'static str,
    /// In French, to someone it says "vous" to.
    pub vous: &'static str,
}

/// The lines of one kind, by key.
#[derive(Debug)]
pub struct Voice {
    /// `creature::kind::Kind::id`.
    pub kind: &'static str,
    pub lines: &'static [(&'static str, Said)],
}

/// The kinds that have a voice here, alphabetical: every kind.
pub const KINDS: [&str; 5] = ["caillou", "jelly", "melow", "sprig", "tiggy"];

/// The keys every kind says its own way, alphabetical: what the wibble
/// says of itself (its bubbles, the word it adds to a reading it muses
/// about) and what it tells of what the modules notice (the low battery,
/// the full disk, the network gone, a meeting about to start, the Mac
/// working hard or warm, the coding agents' quota), the alert of a
/// watch that fired,
/// the chat's small phrases, its empty pocket, its warning before a
/// heavy model for Claude Code (the one line of a Settings page in its
/// voice), and the welcome's hello, hello again, tips and the word after
/// its pocket showed itself.
pub const VOICED: [&str; 43] = [
    "agenda.glance_in",
    "agenda.glance_now",
    "agents.glance",
    "battery.glance_low",
    "battery.glance_low_for",
    "battery.remark_full",
    "brain.ask_remember",
    "brain.ask_remember_later",
    "brain.declined",
    "brain.done",
    "brain.empty",
    "brain.model_warn",
    "brain.not_remembered",
    "brain.remembered",
    "core.pocket.chat.empty",
    "core.pocket.empty",
    "core.talk.empty",
    "core.talk.thinking",
    "creature.muse",
    "creature.welcome",
    "creature.welcome_pocket",
    "disk.glance_full",
    "keep_awake.low_battery_said",
    "network.glance_offline",
    "network.remark_back",
    "presence.remark_late",
    "system.glance_busy",
    "system.glance_busy_app",
    "system.glance_warm",
    "system.remark_sprint",
    "timer.remark_done",
    "timer.say_done",
    "watches.say",
    "watches.say_good",
    "watches.say_time",
    "welcome.address.line",
    "welcome.again.title",
    "welcome.hello.body",
    "welcome.hello.title",
    "welcome.tips.body",
    "welcome.tips.drag_does",
    "welcome.tips.talk_does",
    "welcome.tips.title",
];

/// Every kind's voice, in `KINDS` order.
pub static ALL: [&Voice; 5] = [
    &caillou::VOICE,
    &jelly::VOICE,
    &melow::VOICE,
    &sprig::VOICE,
    &tiggy::VOICE,
];

/// What is wrong with the lines (every kind's and `TU`): an em dash, an
/// emoji, French without its non-breaking spaces, a "tu" line that says
/// "vous" or the other way round, placeholders that differ between the
/// three forms, a key twice, a kind without exactly the keys of
/// [`VOICED`], a line two kinds say word for word, a `TU` text every
/// kind already says its own way, or past what its voice allows (the
/// caillou and the melow one pause, the jelly one exclamation mark, the
/// tiggy two). Empty when all is well.
pub fn check() -> Vec<String> {
    let mut problems = Vec::new();
    for voice in ALL {
        let keys: Vec<&str> = voice.lines.iter().map(|(key, _)| *key).collect();
        if keys != VOICED {
            problems.push(format!("{}: not the keys of VOICED, in order", voice.kind));
        }
        let (pauses, exclamations) = allowed(voice.kind);
        let mut seen = std::collections::HashSet::new();
        for (key, said) in voice.lines {
            let at = format!("{}: {key}", voice.kind);
            if !seen.insert(*key) {
                problems.push(format!("{at} twice"));
            }
            for (form, text) in [("en", said.en), ("tu", said.tu), ("vous", said.vous)] {
                if text.trim().is_empty() {
                    problems.push(format!("{at} has no {form}"));
                }
                problems
                    .extend(written(text, form != "en").map(|why| format!("{at} {form}: {why}")));
                if text.matches('…').count() > pauses {
                    problems.push(format!("{at} {form}: more than {pauses} pause"));
                }
                if text.matches('!').count() > exclamations {
                    problems.push(format!("{at} {form}: more than {exclamations} '!'"));
                }
            }
            if says_vous(said.tu) {
                problems.push(format!("{at}: its tu says vous"));
            }
            if says_tu(said.vous) {
                problems.push(format!("{at}: its vous says tu"));
            }
            let marks = super::placeholders(said.en);
            if super::placeholders(said.tu) != marks || super::placeholders(said.vous) != marks {
                problems.push(format!("{at}: other placeholders in en, tu and vous"));
            }
        }
    }
    for (at, voice) in ALL.iter().enumerate() {
        for other in &ALL[at + 1..] {
            for ((key, said), (_, theirs)) in voice.lines.iter().zip(other.lines) {
                for (form, mine, its) in [
                    ("en", said.en, theirs.en),
                    ("tu", said.tu, theirs.tu),
                    ("vous", said.vous, theirs.vous),
                ] {
                    if mine == its {
                        problems.push(format!(
                            "{} and {}: {key} {form} is the same line",
                            voice.kind, other.kind
                        ));
                    }
                }
            }
        }
    }
    for (key, text) in TU {
        if VOICED.contains(key) {
            problems.push(format!("tu: {key} is never said, every kind has its own"));
        }
        problems.extend(written(text, true).map(|why| format!("tu: {key}: {why}")));
        if says_vous(text) {
            problems.push(format!("tu: {key} says vous"));
        }
    }
    problems
}

/// How many pauses (…) and exclamation marks one text of `kind` may have.
fn allowed(kind: &str) -> (usize, usize) {
    match kind {
        "caillou" | "melow" => (1, 2),
        "jelly" => (2, 1),
        _ => (2, 2),
    }
}

/// What is wrong with how `text` is written: no em dash, no emoji, and in
/// French a non-breaking space before `: ; ! ?` and inside « » (a time
/// such as 14:30 and an address such as https:// aside). For any text a
/// wibble says, here or elsewhere (the brain's reference lines).
pub fn problems(text: &str, french: bool) -> impl Iterator<Item = String> {
    written(text, french)
}

fn written(text: &str, french: bool) -> impl Iterator<Item = String> {
    let mut problems = Vec::new();
    if text.contains('\u{2014}') {
        problems.push("an em dash".to_string());
    }
    if text.chars().any(is_emoji) {
        problems.push("an emoji".to_string());
    }
    if french {
        let chars: Vec<char> = text.chars().collect();
        let tight = |c: char| c == '\u{a0}' || c == '\u{202f}';
        for (i, &c) in chars.iter().enumerate() {
            let before = i.checked_sub(1).map(|j| chars[j]);
            let after = chars.get(i + 1).copied();
            let bad = match c {
                ':' => {
                    let time = before.is_some_and(|b| b.is_ascii_digit())
                        && after.is_some_and(|a| a.is_ascii_digit());
                    let address = after == Some('/');
                    !time && !address && !before.is_some_and(tight)
                }
                ';' | '!' | '?' => {
                    // "?!" and "!!" share one space.
                    !before.is_some_and(|b| tight(b) || b == '!' || b == '?')
                }
                '«' => !after.is_some_and(tight),
                '»' => !before.is_some_and(tight),
                _ => false,
            };
            if bad {
                problems.push(format!("no non-breaking space by '{c}'"));
            }
        }
    }
    problems.into_iter()
}

/// An emoji, or the selector that makes a sign one.
fn is_emoji(c: char) -> bool {
    matches!(c as u32,
        0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2B00..=0x2BFF | 0xFE0F | 0x200D)
}

/// The words of `text`, lower case, an apostrophe kept at the end of an
/// elided one ("t’", "j’").
fn words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    for c in text.chars() {
        if c.is_alphabetic() {
            word.extend(c.to_lowercase());
        } else {
            if (c == '\'' || c == '\u{2019}') && !word.is_empty() {
                word.push('\'');
            }
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

/// Whether `text` says "vous" to someone (vous, votre, vos, or a verb
/// such as "cliquez"; "allez" aside, said to anyone).
pub fn says_vous(text: &str) -> bool {
    words(text).iter().any(|w| {
        matches!(w.as_str(), "vous" | "votre" | "vos" | "vôtre")
            || (w.len() > 3
                && w.ends_with("ez")
                && !matches!(w.as_str(), "allez" | "assez" | "chez"))
    })
}

/// Whether `text` says "tu" to someone (tu, toi, ton, ta, tes, te, t’).
pub fn says_tu(text: &str) -> bool {
    words(text).iter().any(|w| {
        matches!(
            w.as_str(),
            "tu" | "toi" | "ton" | "ta" | "tes" | "te" | "t'" | "tien" | "tienne"
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_is_well_written() {
        assert_eq!(check(), Vec::<String>::new());
    }

    /// The Tips page is read in one go, as one answer: its voice's limits
    /// hold over the whole page, not only line by line.
    #[test]
    fn the_tips_page_keeps_its_voice_whole() {
        for voice in ALL {
            let (pauses, exclamations) = allowed(voice.kind);
            let page = |form: fn(&Said) -> &'static str| -> String {
                voice
                    .lines
                    .iter()
                    .filter(|(key, _)| key.starts_with("welcome.tips."))
                    .map(|(_, said)| form(said))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            for (form, text) in [
                ("en", page(|s| s.en)),
                ("tu", page(|s| s.tu)),
                ("vous", page(|s| s.vous)),
            ] {
                let at = format!("{} {form}: {text}", voice.kind);
                assert!(text.matches('…').count() <= pauses, "{at}");
                assert!(text.matches('!').count() <= exclamations, "{at}");
            }
        }
    }

    /// The two low battery glances are one line, the time left added:
    /// a wibble does not change its words with what macOS knows.
    #[test]
    fn the_low_battery_is_said_one_way_with_or_without_the_time_left() {
        for voice in ALL {
            let line = |key: &str| {
                voice
                    .lines
                    .iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, said)| *said)
                    .unwrap_or_else(|| panic!("{}: no {key}", voice.kind))
            };
            let (short, long) = (line("battery.glance_low"), line("battery.glance_low_for"));
            for (form, short, long, time) in [
                ("en", short.en, long.en, ", about {time} left"),
                ("tu", short.tu, long.tu, ", encore {time} environ"),
                ("vous", short.vous, long.vous, ", encore {time} environ"),
            ] {
                assert_eq!(long.replacen(time, "", 1), short, "{} {form}", voice.kind);
            }
        }
    }

    /// Alphabetical, and no key twice: a kind's table is read against it.
    #[test]
    fn the_voiced_keys_are_in_order() {
        let mut sorted = VOICED;
        sorted.sort_unstable();
        assert_eq!(sorted, VOICED);
        let once: std::collections::HashSet<&str> = VOICED.iter().copied().collect();
        assert_eq!(once.len(), VOICED.len());
    }

    #[test]
    fn every_kind_has_its_voice_in_order() {
        let kinds: Vec<&str> = ALL.iter().map(|voice| voice.kind).collect();
        assert_eq!(kinds, KINDS);
        let mut sorted = KINDS;
        sorted.sort_unstable();
        assert_eq!(sorted, KINDS, "alphabetical");
    }

    #[test]
    fn tu_and_vous_are_heard() {
        assert!(says_tu("Clique sur moi, ma poche t\u{2019}attend."));
        assert!(says_tu("Et toi\u{a0}?"));
        assert!(!says_tu("Cliquez sur moi, ma poche vous attend."));
        assert!(!says_tu("C\u{2019}est tout, attends."));
        assert!(says_vous("Votre Mac pique un sprint."));
        assert!(!says_vous("Ton Mac pique un sprint."));
        assert!(says_vous("Choisissez un départ."));
        assert!(!says_vous("Lunettes sur le nez, assez loin de chez moi."));
    }

    #[test]
    fn the_check_finds_what_is_badly_written() {
        let problems = |text: &str, french: bool| written(text, french).collect::<Vec<_>>();
        assert!(problems("C\u{2019}est fait !", true).len() == 1);
        assert!(problems("C\u{2019}est fait\u{a0}!", true).is_empty());
        assert!(problems("À 14:30, voir https://x.org\u{a0}?!", true).is_empty());
        assert_eq!(
            problems("Il dit «\u{a0}oui\u{a0}»", true),
            Vec::<String>::new()
        );
        assert_eq!(problems("Il dit « oui»", true).len(), 2);
        assert_eq!(problems("Done! \u{2014} yes", false).len(), 1);
        assert_eq!(problems("Bravo \u{1F389}", false).len(), 1);
        assert!(problems("Done!", false).is_empty());
    }
}
