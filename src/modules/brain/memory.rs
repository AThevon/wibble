//! What the brain remembers of the user, kept on this Mac only: a few
//! short things, each with what it is about, when it came and where from,
//! in `memory.json` in Wibble's support folder. Shown and editable in
//! Settings, each one forgettable, all of them at once too.
//!
//! Frugal by design: nothing calls the engine to keep it. With each
//! question goes only what fits it (`Store::relevant`: shared words, then
//! what is recent, at most [`SENT_ITEMS`] things and [`SENT_CHARS`]
//! letters). New things come from the user's own "remember that...", or
//! from one small check at a natural moment (`prompt::extract`), at most
//! [`CHECKS_A_DAY`] a day. A secret (a key, a password, a card number) is
//! never kept (`secret`). Pure, but for [`Memory`], the file.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The file's name in the support folder.
pub const FILE: &str = "memory.json";
/// The plain text file of earlier versions, read once into the new one.
pub const OLD_FILE: &str = "memory.txt";
/// Where that file is kept once read.
pub const OLD_KEPT: &str = "memory.txt.old";
/// The most things kept: past it, the one least used goes.
pub const MAX_ITEMS: usize = 60;
/// The longest thing kept, in letters.
pub const MAX_TEXT: usize = 160;
/// What goes with a question at most: things, and letters in all.
pub const SENT_ITEMS: usize = 6;
pub const SENT_CHARS: usize = 480;
/// Things proposed and waiting for the user's yes, at most.
pub const MAX_PROPOSED: usize = 5;
/// A proposal not answered is dropped after a week.
pub const PROPOSED_FOR: u64 = 7 * DAY;
/// The small checks for something to remember, at most, a day.
pub const CHECKS_A_DAY: u32 = 4;
const DAY: u64 = 24 * 60 * 60;

/// What a thing remembered is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Who the user is, what they have: "You have a cat named Miso". A
    /// kind this build does not know (a newer one wrote it) reads as this.
    #[default]
    About,
    /// What they like, how they like answers.
    Likes,
    /// Something going on, with its dates: "You are moving on 3 December".
    Ongoing,
}

impl Kind {
    /// The kind a thing written without one reads as: what the user likes
    /// when it says so, else about them.
    pub fn guess(text: &str) -> Kind {
        let lower = text.to_lowercase();
        const LIKES: &[&str] = &[
            "like",
            "love",
            "prefer",
            "enjoy",
            "hate",
            "dislike",
            "favourite",
            "favorite",
            "aime",
            "adore",
            "préfère",
            "prefere",
            "déteste",
            "deteste",
            "préféré",
        ];
        if LIKES.iter().any(|word| lower.contains(word)) {
            Kind::Likes
        } else {
            Kind::About
        }
    }

    /// The kind an engine named (`about`, `likes`, `ongoing`), leniently.
    pub fn named(name: &str) -> Kind {
        match name.trim().to_ascii_lowercase().as_str() {
            "likes" | "like" | "preference" | "preferences" => Kind::Likes,
            "ongoing" | "project" | "plan" | "event" => Kind::Ongoing,
            _ => Kind::About,
        }
    }
}

/// Where a thing remembered came from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// The user asked it to remember ("remember that...").
    Asked,
    /// Picked from a conversation, kept with the user's yes or because
    /// they chose "Automatically".
    Talk,
    /// Written by the user in Settings; a source this build does not know
    /// (a newer one wrote it) reads as this.
    #[default]
    Written,
    /// From the plain text memory of an earlier version.
    Earlier,
}

/// A value read leniently: one this build does not know (a newer build
/// wrote it) is the default instead of making the whole file unreadable.
pub fn lenient<'de, D, T>(input: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned + Default,
{
    let value = serde_json::Value::deserialize(input)?;
    Ok(T::deserialize(value).unwrap_or_default())
}

/// One thing remembered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: u32,
    pub text: String,
    #[serde(default, deserialize_with = "lenient")]
    pub kind: Kind,
    /// When it came, seconds since 1970.
    #[serde(default)]
    pub added: u64,
    #[serde(default, deserialize_with = "lenient")]
    pub source: Source,
    /// When it last went with a question, seconds since 1970.
    #[serde(default)]
    pub used: u64,
}

/// A thing found in a conversation, waiting for the user's yes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposed {
    pub text: String,
    #[serde(default, deserialize_with = "lenient")]
    pub kind: Kind,
    #[serde(default)]
    pub at: u64,
    /// A thing remembered that this one makes out of date, as written:
    /// it goes when this one is kept (see [`Store::supersede`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<String>,
}

/// The checks of one day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Checks {
    /// Days since 1970.
    pub day: u64,
    pub count: u32,
}

/// What became of a thing to keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Added {
    /// Kept, under this id.
    Kept(u32),
    /// Already remembered (this one, or close enough).
    Known(u32),
    /// It holds a secret: never kept.
    Secret,
    /// Nothing to keep.
    Empty,
}

/// Everything remembered, as kept in the file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub items: Vec<Item>,
    pub proposed: Vec<Proposed>,
    pub checks: Checks,
}

impl Store {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.proposed.is_empty()
    }

    /// Nothing worth a file: no thing, no proposal, no check counted.
    pub fn holds_nothing(&self) -> bool {
        self.is_empty() && self.checks.count == 0
    }

    pub fn item(&self, id: u32) -> Option<&Item> {
        self.items.iter().find(|item| item.id == id)
    }

    fn next_id(&self) -> u32 {
        self.items.iter().map(|item| item.id).max().unwrap_or(0) + 1
    }

    /// The thing already remembered that says about the same as `text`.
    pub fn known(&self, text: &str) -> Option<u32> {
        self.items
            .iter()
            .find(|item| similar(&item.text, text))
            .map(|item| item.id)
    }

    /// Keeps `text`, unless it is empty, a secret or already known; past
    /// [`MAX_ITEMS`] the thing least recently used or added goes.
    pub fn add(&mut self, text: &str, kind: Kind, source: Source, now: u64) -> Added {
        let Some(text) = clean(text) else {
            return Added::Empty;
        };
        if secret(&text) {
            return Added::Secret;
        }
        if let Some(id) = self.known(&text) {
            return Added::Known(id);
        }
        let id = self.next_id();
        self.items.push(Item {
            id,
            text: text.clone(),
            kind,
            added: now,
            source,
            used: 0,
        });
        // What was proposed and is now kept waits no more.
        self.proposed.retain(|p| !similar(&p.text, &text));
        // What came from an earlier version is the user's own words: it
        // never makes room, only the user forgets it.
        while self.items.len() > MAX_ITEMS {
            let oldest = self
                .items
                .iter()
                .enumerate()
                .filter(|(_, item)| item.id != id && item.source != Source::Earlier)
                .min_by_key(|(_, item)| item.used.max(item.added))
                .map(|(at, _)| at);
            match oldest {
                Some(at) => {
                    self.items.remove(at);
                }
                None => break,
            }
        }
        Added::Kept(id)
    }

    /// A line of the plain text memory of an earlier version, kept whole:
    /// no secret check, no merging, no limit on the count; a line longer
    /// than [`MAX_TEXT`] becomes several things, cut between words. Only
    /// the very same text twice is kept once.
    pub fn import_earlier(&mut self, line: &str, now: u64) {
        for part in pieces(line) {
            if self.items.iter().any(|item| item.text == part) {
                continue;
            }
            let id = self.next_id();
            self.items.push(Item {
                id,
                kind: Kind::guess(&part),
                text: part,
                added: now,
                source: Source::Earlier,
                used: 0,
            });
        }
    }

    /// `id` written anew as `text`: empty, it is forgotten; a secret is
    /// refused (false), and the thing stays as it was.
    pub fn edit(&mut self, id: u32, text: &str) -> bool {
        let Some(text) = clean(text) else {
            self.remove(id);
            return true;
        };
        if secret(&text) {
            return false;
        }
        if let Some(item) = self.items.iter_mut().find(|item| item.id == id) {
            item.text = text;
        }
        true
    }

    pub fn remove(&mut self, id: u32) -> bool {
        let before = self.items.len();
        self.items.retain(|item| item.id != id);
        before != self.items.len()
    }

    /// Everything forgotten, the proposals too (the day's checks stay
    /// counted).
    pub fn clear(&mut self) {
        self.items.clear();
        self.proposed.clear();
    }

    /// `text` proposed, to keep after the user's yes: unless it is a
    /// secret, already known or proposed, or the proposals are full.
    pub fn propose(&mut self, text: &str, kind: Kind, now: u64, replaces: Option<&str>) -> bool {
        let Some(text) = clean(text) else {
            return false;
        };
        if secret(&text)
            || self.known(&text).is_some()
            || self.proposed.iter().any(|p| similar(&p.text, &text))
            || self.proposed.len() >= MAX_PROPOSED
        {
            return false;
        }
        self.proposed.push(Proposed {
            text,
            kind,
            at: now,
            replaces: replaces.map(str::to_string),
        });
        true
    }

    /// The thing remembered that `old` names (as written, or close enough)
    /// forgotten, now that `kept` says what is true instead: "you play
    /// Phantom Blade Zero" goes when "you play GTA 6" comes. Never what
    /// the user wrote in themselves, nor `kept` itself; true when one went.
    pub fn supersede(&mut self, old: &str, kept: u32) -> bool {
        let old = old.trim();
        if old.is_empty() {
            return false;
        }
        let Some(id) = self
            .items
            .iter()
            .filter(|item| item.id != kept)
            .filter(|item| matches!(item.source, Source::Talk | Source::Asked))
            .find(|item| item.text == old || similar(&item.text, old))
            .map(|item| item.id)
        else {
            return false;
        };
        self.remove(id)
    }

    /// The proposals older than [`PROPOSED_FOR`] dropped; true when one was.
    pub fn expire(&mut self, now: u64) -> bool {
        let before = self.proposed.len();
        self.proposed
            .retain(|p| now.saturating_sub(p.at) < PROPOSED_FOR);
        before != self.proposed.len()
    }

    /// Whether another check may run on `day` (days since 1970).
    pub fn may_check(&self, day: u64) -> bool {
        self.checks.day != day || self.checks.count < CHECKS_A_DAY
    }

    /// The checks run on `day`.
    pub fn checks_on(&self, day: u64) -> u32 {
        if self.checks.day == day {
            self.checks.count
        } else {
            0
        }
    }

    /// One more check on `day`.
    pub fn checked(&mut self, day: u64) {
        if self.checks.day != day {
            self.checks = Checks { day, count: 0 };
        }
        self.checks.count += 1;
    }

    /// The ids of what to send with `question` (and the turns just before
    /// it, `context`), best first: the things that share words with them,
    /// then a little of what the user likes and what is going on lately;
    /// at most [`SENT_ITEMS`] things and [`SENT_CHARS`] letters.
    pub fn relevant(&self, question: &str, context: &str, now: u64) -> Vec<u32> {
        let asked = tokens(question);
        let around = tokens(context);
        let mut scored: Vec<(f64, u32, usize)> = self
            .items
            .iter()
            .filter_map(|item| {
                let words = tokens(&item.text);
                let shared = words.iter().filter(|w| asked.contains(w)).count() as f64;
                let near = words.iter().filter(|w| around.contains(w)).count() as f64;
                let age = now.saturating_sub(item.added);
                let mut score = 3.0 * shared + near;
                // How the user likes things goes with any question, a little.
                if item.kind == Kind::Likes {
                    score += 0.8;
                }
                // What is going on matters while it is recent.
                if item.kind == Kind::Ongoing && age < 21 * DAY {
                    score += 0.6;
                }
                if age < 2 * DAY {
                    score += 0.3;
                }
                (score >= 0.8).then_some((score, item.id, item.text.chars().count()))
            })
            .collect();
        scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(&a.1)));
        let mut chosen = Vec::new();
        let mut letters = 0;
        for (_, id, length) in scored {
            if chosen.len() >= SENT_ITEMS || letters + length > SENT_CHARS {
                continue;
            }
            letters += length;
            chosen.push(id);
        }
        chosen
    }

    /// `ids` sent with a question at `now`.
    pub fn used(&mut self, ids: &[u32], now: u64) {
        for item in self.items.iter_mut().filter(|item| ids.contains(&item.id)) {
            item.used = now;
        }
    }

    /// The things `ids` as lines for the engine, each with the day it
    /// was noted.
    pub fn lines(&self, ids: &[u32]) -> String {
        ids.iter()
            .filter_map(|id| self.item(*id))
            .map(|item| match crate::daytime::date_of(item.added) {
                Some(d) => format!(
                    "- {} (noted {:04}-{:02}-{:02})",
                    item.text, d.year, d.month, d.day
                ),
                None => format!("- {}", item.text),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// `text` as kept: one line, its spaces single, at most [`MAX_TEXT`]
/// letters, its first letter capital, without a final full stop; `None`
/// when nothing is left.
pub fn clean(text: &str) -> Option<String> {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = joined
        .trim_matches(|c: char| c == '"' || c == '“' || c == '”' || c == '«' || c == '»')
        .trim()
        .trim_end_matches('.')
        .trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut kept: String = trimmed.chars().take(MAX_TEXT).collect();
    if let Some(first) = kept.chars().next()
        && first.is_lowercase()
    {
        let upper: String = first.to_uppercase().collect();
        kept.replace_range(..first.len_utf8(), &upper);
    }
    Some(kept)
}

/// `line` cleaned as [`clean`] does, cut between words into pieces of at
/// most [`MAX_TEXT`] letters (a word longer than that is cut where it
/// must).
fn pieces(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut piece = String::new();
    for word in line.split_whitespace() {
        let word: Vec<char> = word.chars().collect();
        for chunk in word.chunks(MAX_TEXT) {
            let chunk: String = chunk.iter().collect();
            let len = piece.chars().count();
            if len > 0 && len + 1 + chunk.chars().count() > MAX_TEXT {
                out.extend(clean(&piece));
                piece.clear();
            }
            if !piece.is_empty() {
                piece.push(' ');
            }
            piece.push_str(&chunk);
        }
    }
    out.extend(clean(&piece));
    out
}

/// `text` as it reads inside a sentence ("that you have a cat"): its
/// first letter small unless the second is a capital too (an acronym).
pub fn inline(text: &str) -> String {
    let mut chars = text.chars();
    let (Some(first), second) = (chars.next(), chars.next()) else {
        return text.to_string();
    };
    if first.is_uppercase() && !second.is_some_and(char::is_uppercase) && first != 'I' {
        let lower: String = first.to_lowercase().collect();
        format!("{lower}{}", &text[first.len_utf8()..])
    } else {
        text.to_string()
    }
}

/// Whether two things say about the same: most of their words shared.
pub fn similar(a: &str, b: &str) -> bool {
    let (a, b) = (tokens(a), tokens(b));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let shared = a.iter().filter(|w| b.contains(w)).count() as f64;
    let least = a.len().min(b.len()) as f64;
    let most = a.len().max(b.len()) as f64;
    shared / least >= 0.999 && shared / most >= 0.5 || shared / most >= 0.75
}

/// Words that say nothing of what a thing is about, in English and French.
const STOP: &[&str] = &[
    "about", "after", "again", "also", "and", "any", "are", "aux", "avec", "been", "but", "can",
    "ces", "cet", "cette", "comme", "could", "dans", "des", "does", "doit", "donc", "elle", "est",
    "et", "etait", "être", "for", "from", "had", "has", "have", "her", "his", "how", "ils", "just",
    "les", "leur", "like", "mais", "make", "mes", "moi", "mon", "more", "most", "nos", "notre",
    "nous", "now", "pas", "peu", "par", "plus", "pour", "quand", "que", "qui", "quoi", "said",
    "sans", "ses", "she", "should", "son", "sont", "sur", "tes", "that", "the", "their", "them",
    "then", "there", "they", "this", "tout", "tres", "une", "very", "vos", "votre", "vous", "want",
    "was", "what", "when", "where", "which", "who", "will", "with", "would", "you", "your", "avez",
    "etes", "fait", "faire", "remember", "souviens", "retiens",
];

/// The words of `text` that say what it is about: small letters, without
/// accents, three letters or more, not a [`STOP`] word, cut to their
/// first six letters (cats and cat, travels and travel, meet).
pub fn tokens(text: &str) -> Vec<String> {
    let folded: String = text.chars().map(fold).collect();
    let mut words: Vec<String> = folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 3)
        .filter(|w| !STOP.contains(w))
        .map(|w| {
            let w = w.strip_suffix('s').filter(|s| s.len() >= 3).unwrap_or(w);
            w.chars().take(6).collect::<String>()
        })
        .collect();
    words.sort();
    words.dedup();
    words
}

/// A letter in small type without its accent.
fn fold(c: char) -> char {
    match c {
        'à' | 'â' | 'ä' | 'á' | 'À' | 'Â' | 'Ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
        'î' | 'ï' | 'í' | 'Î' | 'Ï' => 'i',
        'ô' | 'ö' | 'ó' | 'Ô' | 'Ö' => 'o',
        'ù' | 'û' | 'ü' | 'ú' | 'Ù' | 'Û' | 'Ü' => 'u',
        'ç' | 'Ç' => 'c',
        'ÿ' => 'y',
        c => c.to_lowercase().next().unwrap_or(c),
    }
}

/// Words that announce a secret, in English and French.
const SECRET_WORDS: &[&str] = &[
    "password",
    "passwd",
    "passcode",
    "passphrase",
    "mot de passe",
    "mdp",
    "pin code",
    "code pin",
    "my pin",
    "mon pin",
    "secret code",
    "code secret",
    "security code",
    "code de sécurité",
    "cvv",
    "cvc",
    "iban",
    "social security",
    "sécurité sociale",
    "api key",
    "clé d'api",
    "clé d’api",
    "private key",
    "clé privée",
    "token",
    "jeton",
    "2fa",
    "one-time code",
    "seed phrase",
];

/// The starts of keys and tokens that services hand out.
const KEY_PREFIXES: &[&str] = &[
    "sk-",
    "sk_",
    "pk_",
    "rk_",
    "ghp_",
    "gho_",
    "ghs_",
    "ghu_",
    "github_pat_",
    "glpat-",
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "akia",
    "aiza",
    "ya29.",
    "eyj",
];

/// Whether `text` holds something never to keep: a password or a code
/// named as such, a key or a token, a card number, a long run of letters
/// and digits that reads like one.
pub fn secret(text: &str) -> bool {
    let lower = text.to_lowercase();
    if lower.contains("-----begin") {
        return true;
    }
    let words: Vec<&str> = lower
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | '"' | '\''))
        .filter(|w| !w.is_empty())
        .collect();
    let named = SECRET_WORDS.iter().any(|word| {
        if word.contains(' ') {
            lower.contains(word)
        } else {
            words
                .iter()
                .any(|w| w.trim_matches(|c: char| !c.is_alphanumeric()) == *word)
        }
    });
    if named {
        return true;
    }
    for word in &words {
        let bare = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '_' && c != '-');
        if KEY_PREFIXES
            .iter()
            .any(|prefix| bare.starts_with(prefix) && bare.len() >= prefix.len() + 12)
        {
            return true;
        }
        // A long run of letters and digits mixed: a key, a token, a hash.
        let run = bare.chars().filter(|c| c.is_ascii_alphanumeric()).count();
        let digits = bare.chars().filter(char::is_ascii_digit).count();
        let letters = bare.chars().filter(char::is_ascii_alphabetic).count();
        if run >= 20 && digits >= 3 && letters >= 3 && !bare.contains('/') && !bare.contains('.') {
            return true;
        }
    }
    card_number(&lower)
}

/// Whether `text` holds a card number: 13 to 19 digits, maybe in groups
/// split by spaces or dashes, that pass the Luhn check.
fn card_number(text: &str) -> bool {
    let mut digits: Vec<u32> = Vec::new();
    let mut gap = false;
    let check = |digits: &[u32]| {
        (13..=19).contains(&digits.len()) && {
            let sum: u32 = digits
                .iter()
                .rev()
                .enumerate()
                .map(|(i, d)| {
                    if i % 2 == 1 {
                        let twice = d * 2;
                        if twice > 9 { twice - 9 } else { twice }
                    } else {
                        *d
                    }
                })
                .sum();
            sum.is_multiple_of(10)
        }
    };
    for c in text.chars() {
        if let Some(d) = c.to_digit(10) {
            digits.push(d);
            gap = false;
        } else if (c == ' ' || c == '-') && !digits.is_empty() && !gap {
            gap = true;
        } else {
            if check(&digits) {
                return true;
            }
            digits.clear();
            gap = false;
        }
    }
    check(&digits)
}

/// Whether the user's words ask to remember something ("remember that",
/// "n'oubliez pas que"), not a question about what was ("do you remember").
pub fn asks_to_remember(text: &str) -> bool {
    let lower = text.to_lowercase().replace('’', "'");
    let lower = lower.trim();
    if lower.starts_with("do you remember")
        || lower.starts_with("you remember")
        || lower.starts_with("tu te souviens")
        || lower.starts_with("vous vous souvenez")
        || lower.starts_with("te souviens-tu")
        || lower.starts_with("vous souvenez-vous")
    {
        return false;
    }
    const ASKS: &[&str] = &[
        "remember that",
        "remember this",
        "remember:",
        "please remember",
        "don't forget that",
        "do not forget that",
        "keep in mind",
        "note that i",
        "for future reference",
        "souviens-toi",
        "souvenez-vous",
        "retiens que",
        "retenez que",
        "retiens bien",
        "retenez bien",
        "mémorise",
        "mémorisez",
        "n'oublie pas que",
        "n'oubliez pas que",
        "garde en tête",
        "gardez en tête",
        "note que",
        "notez que",
    ];
    lower.starts_with("remember ") || ASKS.iter().any(|ask| lower.contains(ask))
}

/// What an engine found to remember, from its answer: a JSON array of
/// `{"kind": .., "text": ..}` (or of plain strings), wherever it is in
/// the text; nothing when there is none.
/// A thing the check found: its kind, its words, and the line already
/// remembered it makes out of date, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub kind: Kind,
    pub text: String,
    pub replaces: Option<String>,
}

pub fn found(answer: &str) -> Vec<Found> {
    let Some(start) = answer.find('[') else {
        return Vec::new();
    };
    let Some(end) = answer.rfind(']') else {
        return Vec::new();
    };
    if end <= start {
        return Vec::new();
    }
    let Ok(serde_json::Value::Array(values)) =
        serde_json::from_str::<serde_json::Value>(&answer[start..=end])
    else {
        return Vec::new();
    };
    values
        .iter()
        .filter_map(|value| match value {
            serde_json::Value::String(text) => Some(Found {
                kind: Kind::About,
                text: text.clone(),
                replaces: None,
            }),
            serde_json::Value::Object(_) => value["text"].as_str().map(|text| Found {
                kind: Kind::named(value["kind"].as_str().unwrap_or("")),
                text: text.to_string(),
                replaces: value["replaces"]
                    .as_str()
                    .map(str::trim)
                    .filter(|old| !old.is_empty())
                    .map(str::to_string),
            }),
            _ => None,
        })
        .filter(|found| !found.text.trim().is_empty())
        .take(3)
        .collect()
}

/// `path` itself when free, else the same with `-2`, `-3`... before its
/// extension: a name nothing is written over.
pub fn untaken(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let (stem, ext) = match name.split_once('.') {
        Some((stem, ext)) => (stem.to_string(), format!(".{ext}")),
        None => (name.clone(), String::new()),
    };
    (2..)
        .map(|n| path.with_file_name(format!("{stem}-{n}{ext}")))
        .find(|candidate| !candidate.exists())
        .unwrap_or_else(|| path.to_path_buf())
}

/// `path` (`name.json`) moved to `name.unreadable-<seconds>.json` beside
/// it, under a name never taken; nothing there, nothing to do.
pub fn set_aside(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    let stem = path
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let secs = crate::daytime::now_secs();
    let target = untaken(&path.with_file_name(format!("{stem}.unreadable-{secs}.json")));
    std::fs::rename(path, target).map_err(|e| e.to_string())
}

/// The memory file, in `dir` (the support folder) or nowhere.
#[derive(Clone, Debug)]
pub struct Memory {
    dir: Option<PathBuf>,
}

impl Memory {
    pub fn in_dir(dir: Option<&Path>) -> Memory {
        Memory {
            dir: dir.map(Path::to_path_buf),
        }
    }

    /// The folder it is in, if any.
    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    pub fn path(&self) -> Option<PathBuf> {
        self.dir.as_ref().map(|dir| dir.join(FILE))
    }

    /// What it holds; nothing when it does not exist yet. The plain text
    /// memory of an earlier version becomes its things once, whole, and its
    /// file is kept beside as `memory.txt.old` once they are written.
    pub fn read(&self, now: u64) -> Result<Store, String> {
        let Some(dir) = &self.dir else {
            return Ok(Store::default());
        };
        match std::fs::read_to_string(dir.join(FILE)) {
            Ok(text) => return serde_json::from_str(&text).map_err(|e| e.to_string()),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.to_string()),
            Err(_) => {}
        }
        let old = dir.join(OLD_FILE);
        let text = match std::fs::read_to_string(&old) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Store::default()),
            Err(e) => return Err(e.to_string()),
        };
        let mut store = Store::default();
        for line in text.lines() {
            store.import_earlier(line, now);
        }
        self.write(&store)?;
        let _ = std::fs::rename(&old, untaken(&dir.join(OLD_KEPT)));
        Ok(store)
    }

    /// The file of this build moved aside, under a name never taken
    /// (`memory.unreadable-<seconds>.json`): it could not be read, and
    /// what comes next must not write over it.
    pub fn set_aside(&self) -> Result<(), String> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };
        set_aside(&dir.join(FILE))
    }

    /// The copy of the earlier plain text memory gone too: the user chose
    /// to forget everything.
    pub fn forget_earlier(&self) {
        if let Some(dir) = &self.dir {
            let _ = std::fs::remove_file(dir.join(OLD_FILE));
            let _ = std::fs::remove_file(dir.join(OLD_KEPT));
        }
    }

    /// Keeps `store`; one holding nothing removes the file.
    pub fn write(&self, store: &Store) -> Result<(), String> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };
        let path = dir.join(FILE);
        if store.holds_nothing() {
            let _ = std::fs::remove_file(dir.join(OLD_FILE));
            return match std::fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
                _ => Ok(()),
            };
        }
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let text = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
        let fresh = path.with_extension("json.new");
        std::fs::write(&fresh, format!("{text}\n")).map_err(|e| e.to_string())?;
        std::fs::rename(&fresh, &path).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_800_000_000;

    #[test]
    fn a_thing_kept_is_one_clean_line_and_kept_once() {
        let mut store = Store::default();
        assert_eq!(
            store.add(
                "  you have a   cat named Miso. ",
                Kind::About,
                Source::Asked,
                NOW
            ),
            Added::Kept(1)
        );
        assert_eq!(store.items[0].text, "You have a cat named Miso");
        assert_eq!(
            store.add("you have a cat named miso!", Kind::About, Source::Talk, NOW),
            Added::Known(1),
            "close enough is known"
        );
        assert_eq!(
            store.add("   ", Kind::About, Source::Talk, NOW),
            Added::Empty
        );
        assert_eq!(
            store.add("You love hiking", Kind::Likes, Source::Talk, NOW),
            Added::Kept(2)
        );
        assert_eq!(inline("You love hiking"), "you love hiking");
        assert_eq!(inline("NASA is where you work"), "NASA is where you work");
        assert!(store.edit(2, "You love long hikes"));
        assert_eq!(store.item(2).unwrap().text, "You love long hikes");
        assert!(store.edit(2, ""));
        assert!(store.item(2).is_none(), "written empty, it is forgotten");
    }

    #[test]
    fn secrets_are_never_kept() {
        for text in [
            "My password is hunter2",
            "Mon mot de passe est soleil42",
            "my card is 4111 1111 1111 1111",
            "carte 5555-5555-5555-4444",
            "the key sk-ant-api03-abcdefghijklmnop",
            "token ghp_abcdefghijklmnopqrstuvwx",
            "use 9f86d081884c7d659a2feaa0c55ad015a3bf4f1b",
            "-----BEGIN OPENSSH PRIVATE KEY-----",
            "Mon IBAN FR76 3000 6000 0112 3456 7890 189",
            "The wifi code secret is banana",
        ] {
            assert!(secret(text), "{text}");
            let mut store = Store::default();
            assert_eq!(
                store.add(text, Kind::About, Source::Asked, NOW),
                Added::Secret
            );
            assert!(!store.propose(text, Kind::About, NOW, None));
        }
        for text in [
            "You have a cat named Miso",
            "Vous déménagez le 3 décembre",
            "Your phone number ends in 42",
            "You were born in 1987 and live at 12 rue des Lilas",
            "You read https://example.com/articles/2024/very-long-name-here",
            "Your meeting is at 15:00 on 2026-11-12",
        ] {
            assert!(!secret(text), "{text}");
        }
    }

    #[test]
    fn what_goes_with_a_question_fits_it_and_is_capped() {
        let mut store = Store::default();
        let old = NOW - 30 * DAY;
        store.add("You have a cat named Miso", Kind::About, Source::Asked, old);
        store.add("You like short answers", Kind::Likes, Source::Written, old);
        store.add(
            "You are moving to Lyon in December",
            Kind::Ongoing,
            Source::Talk,
            NOW - DAY,
        );
        store.add("Your sister is called Léa", Kind::About, Source::Talk, old);
        let ids = store.relevant("What should I feed my cat tonight?", "", NOW);
        assert_eq!(ids[0], 1, "the cat first: {ids:?}");
        assert!(ids.contains(&2), "how the user likes answers goes too");
        assert!(ids.contains(&3), "what is going on lately goes too");
        assert!(!ids.contains(&4), "the sister has nothing to do with it");
        let ids = store.relevant("Comment va Léa ?", "", NOW);
        assert_eq!(ids[0], 4, "accents folded: {ids:?}");
        // Capped, however many fit.
        for i in 0..30 {
            store.add(
                &format!("You like cat breed kind{i:02}x"),
                Kind::Likes,
                Source::Talk,
                NOW,
            );
        }
        let ids = store.relevant("cat", "", NOW);
        assert!(ids.len() <= SENT_ITEMS);
        let letters: usize = ids
            .iter()
            .map(|id| store.item(*id).unwrap().text.chars().count())
            .sum();
        assert!(letters <= SENT_CHARS);
    }

    #[test]
    fn past_its_size_the_least_used_goes() {
        let mut store = Store::default();
        for i in 0..MAX_ITEMS {
            let text = format!("Thing {i:03}");
            store.add(&text, Kind::About, Source::Talk, NOW + i as u64);
        }
        store.used(&[1], NOW + 1000);
        store.add("A brand new thing", Kind::About, Source::Talk, NOW + 2000);
        assert_eq!(store.items.len(), MAX_ITEMS);
        assert!(store.item(1).is_some(), "used lately, kept");
        assert!(store.item(2).is_none(), "the oldest unused went");
    }

    #[test]
    fn proposals_wait_a_week_and_checks_are_counted_by_day() {
        let mut store = Store::default();
        assert!(store.propose("you love jazz", Kind::Likes, NOW, None));
        assert!(
            !store.propose("You love jazz music", Kind::Likes, NOW, None),
            "once"
        );
        assert_eq!(store.proposed[0].text, "You love jazz");
        store.add("You love jazz", Kind::Likes, Source::Talk, NOW);
        assert!(store.proposed.is_empty(), "kept, it waits no more");
        assert!(store.propose("You run on Sundays", Kind::Ongoing, NOW, None));
        assert!(!store.expire(NOW + DAY));
        assert!(store.expire(NOW + PROPOSED_FOR));
        assert!(store.proposed.is_empty());
        let day = NOW / DAY;
        for _ in 0..CHECKS_A_DAY {
            assert!(store.may_check(day));
            store.checked(day);
        }
        assert!(!store.may_check(day));
        assert!(store.may_check(day + 1), "a new day");
        assert_eq!(store.checks_on(day), CHECKS_A_DAY);
    }

    #[test]
    fn a_request_to_remember_is_told_from_a_question() {
        assert!(asks_to_remember("Remember that I'm allergic to nuts"));
        assert!(asks_to_remember(
            "please remember my mum's birthday is May 3"
        ));
        assert!(asks_to_remember("Souvenez-vous que je pars lundi"));
        assert!(asks_to_remember("n’oublie pas que j'ai piscine le mardi"));
        assert!(!asks_to_remember("Do you remember my cat's name?"));
        assert!(!asks_to_remember("Tu te souviens de mon chat ?"));
        assert!(!asks_to_remember("Remind me to call the bank"));
        assert!(!asks_to_remember("Rappelle-moi d'appeler la banque"));
    }

    #[test]
    fn a_thing_out_of_date_goes_when_what_replaces_it_is_kept() {
        let mut store = Store::default();
        let Added::Kept(old) = store.add(
            "Tu joues à Phantom Blade Zero",
            Kind::Ongoing,
            Source::Talk,
            NOW,
        ) else {
            panic!("kept");
        };
        let Added::Kept(written) =
            store.add("Tu joues du piano", Kind::Ongoing, Source::Written, NOW)
        else {
            panic!("kept");
        };
        let Added::Kept(new) = store.add("Tu joues à GTA 6", Kind::Ongoing, Source::Talk, NOW)
        else {
            panic!("kept");
        };
        // What the user wrote in themselves stays, whatever the check says.
        assert!(!store.supersede("Tu joues du piano", new));
        assert!(store.item(written).is_some());
        // Nor the new thing itself, nor a line that is not there.
        assert!(!store.supersede("Tu joues à GTA 6", new));
        assert!(!store.supersede("Tu fais du vélo", new));
        assert!(!store.supersede("  ", new));
        assert!(store.supersede("Tu joues à Phantom Blade Zero", new));
        assert!(store.item(old).is_none() && store.item(new).is_some());
    }

    #[test]
    fn what_an_engine_found_is_read_leniently() {
        let found = found(
            "Here you go:\n```json\n[{\"kind\": \"likes\", \"text\": \"You love jazz\"}, \"You live in Lyon\", {\"kind\": \"ongoing\", \"text\": \"You play GTA 6\", \"replaces\": \" You play Phantom Blade Zero \"}]\n```",
        );
        let plain = |kind, text: &str| Found {
            kind,
            text: text.to_string(),
            replaces: None,
        };
        assert_eq!(
            found,
            [
                plain(Kind::Likes, "You love jazz"),
                plain(Kind::About, "You live in Lyon"),
                Found {
                    kind: Kind::Ongoing,
                    text: "You play GTA 6".to_string(),
                    replaces: Some("You play Phantom Blade Zero".to_string()),
                },
            ]
        );
        assert!(super::found("Nothing to keep.").is_empty());
        assert!(super::found("[]").is_empty());
        assert!(super::found("[oops").is_empty());
    }

    #[test]
    fn the_file_is_written_whole_and_the_old_text_read_once() {
        let dir = std::env::temp_dir().join(format!("wibble-memory-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(OLD_FILE), "Has a cat named Miso\n\nLikes tea\n").unwrap();
        let memory = Memory::in_dir(Some(&dir));
        let store = memory.read(NOW).unwrap();
        assert_eq!(store.items.len(), 2);
        assert_eq!(store.items[0].source, Source::Earlier);
        assert!(!dir.join(OLD_FILE).exists(), "read once");
        assert!(dir.join(OLD_KEPT).exists(), "and kept beside");
        assert!(dir.join(FILE).exists());
        assert_eq!(memory.read(NOW).unwrap(), store);
        memory.write(&Store::default()).unwrap();
        assert!(!dir.join(FILE).exists(), "empty, no file");
        assert_eq!(Memory::in_dir(None).read(NOW).unwrap(), Store::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_earlier_memory_comes_whole() {
        let dir = std::env::temp_dir().join(format!("wibble-memory-old-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut text = String::new();
        for i in 0..80 {
            text.push_str(&format!("Likes the number {i}\n"));
        }
        text.push_str("Uses 2FA everywhere\n");
        text.push_str("Mon IBAN commence par FR76\n");
        let long: Vec<String> = (0..50).map(|i| format!("word{i}")).collect();
        text.push_str(&long.join(" "));
        text.push('\n');
        std::fs::write(dir.join(OLD_FILE), &text).unwrap();
        let store = Memory::in_dir(Some(&dir)).read(NOW).unwrap();
        // 80 short lines, the two the secret check would refuse, and the
        // long one (340 letters) in three pieces: nothing lost.
        assert_eq!(store.items.len(), 85);
        assert!(
            store
                .items
                .iter()
                .all(|item| item.text.chars().count() <= MAX_TEXT)
        );
        let words: usize = store.items[82..]
            .iter()
            .map(|item| item.text.split_whitespace().count())
            .sum();
        assert_eq!(words, 50);
        // Something new later never pushes out what came from before.
        let mut store = store;
        store.add(
            "You have a cat named Miso",
            Kind::About,
            Source::Asked,
            NOW + 1,
        );
        assert_eq!(store.items.len(), 86);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_newer_kind_or_source_still_reads() {
        let store: Store = serde_json::from_str(
            r#"{"items":[{"id":1,"text":"Has a cat","kind":"pets","source":"import"}]}"#,
        )
        .unwrap();
        assert_eq!(store.items[0].kind, Kind::About);
        assert_eq!(store.items[0].source, Source::Written);
    }

    #[test]
    fn the_day_s_checks_keep_the_file() {
        let dir = std::env::temp_dir().join(format!("wibble-memory-checks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let memory = Memory::in_dir(Some(&dir));
        let mut store = Store::default();
        store.checked(20_000);
        memory.write(&store).unwrap();
        assert_eq!(memory.read(NOW).unwrap().checks_on(20_000), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_set_aside_is_never_written_over() {
        let dir = std::env::temp_dir().join(format!("wibble-memory-aside-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let memory = Memory::in_dir(Some(&dir));
        for _ in 0..2 {
            std::fs::write(dir.join(FILE), "{oops").unwrap();
            memory.set_aside().unwrap();
        }
        assert!(!dir.join(FILE).exists());
        let kept = std::fs::read_dir(&dir).unwrap().count();
        assert_eq!(kept, 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
