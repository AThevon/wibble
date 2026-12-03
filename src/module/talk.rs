//! What a module that the user talks to (the brain) and the core share:
//! the conversation it holds, and the survey of what every module shows
//! that it reads to answer. Plain data, nothing of AppKit.
//!
//! One module at most holds a conversation (`Module::conversation`): the
//! core then shows the Ask field at the top of the pocket, the Talk place
//! in the detail view, the confirmation it waits for in the speech bubble,
//! and sends it what the user writes as `Input { key: ask, value: Text }`.

use super::ui::{Card, Glance, MenuItem, MenuKind};
use super::watch::Reading;
use super::{ControlKey, Input, Value};

/// Who said a turn of the conversation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    User,
    Creature,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub who: Speaker,
    pub text: String,
    /// The creature's friendly note that something stood in the way of an
    /// answer (offline, a key refused...), with the fix: drawn apart.
    pub trouble: bool,
    /// The pages an answer drew on (a web search), shown small under it;
    /// empty for most.
    pub sources: Vec<Source>,
}

impl Turn {
    pub fn new(who: Speaker, text: impl Into<String>) -> Turn {
        Turn {
            who,
            text: text.into(),
            trouble: false,
            sources: Vec::new(),
        }
    }

    /// Its text with its sources' addresses under it, one a line: what
    /// "Copy message" copies.
    pub fn copied(&self) -> String {
        if self.sources.is_empty() {
            return self.text.clone();
        }
        let mut text = self.text.clone();
        text.push('\n');
        for source in &self.sources {
            text.push('\n');
            text.push_str(&source.url);
        }
        text
    }
}

/// A page an answer drew on: its title (may be empty) and its address,
/// `https://` or `http://` only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub title: String,
    pub url: String,
}

impl Source {
    /// The page's host without `www.`: how it is named in a line of
    /// sources ("wikipedia.org"). Pure.
    pub fn host(&self) -> String {
        let rest = self
            .url
            .split_once("://")
            .map_or(self.url.as_str(), |(_, rest)| rest);
        let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
        let host = host.rsplit_once('@').map_or(host, |(_, host)| host);
        host.strip_prefix("www.").unwrap_or(host).to_string()
    }
}

/// Where an answer goes once it is too long for the speech bubble or the
/// pocket's chat (`is_long`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Long {
    /// On into the big window (the Talk place) as soon as it is long.
    #[default]
    Move,
    /// Its start stays where it was asked, with a button to the big window.
    Offer,
}

/// A past conversation, as the Talk place lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Past {
    /// Its first question, short.
    pub title: String,
    /// When it was, in words ("14:05", "Yesterday, 09:30", "3 Nov").
    pub when: String,
}

/// The conversations kept, and where using them goes, each as
/// `Value::Press`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct History {
    /// Newest first.
    pub past: Vec<Past>,
    /// The past one at the item number's place made the one going on.
    pub reopen: ControlKey,
    /// The past one at the item number's place forgotten.
    pub forget: ControlKey,
}

/// Something the module would do once the user says yes: a question and
/// its two answers, each sent back as `Value::Press` on its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Confirm {
    /// "Start a 25 min timer?"
    pub question: String,
    pub yes: ControlKey,
    pub yes_title: String,
    pub no: ControlKey,
    pub no_title: String,
}

/// The conversation a module holds with the user, asked again after
/// `changed(Part::Conversation)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Conversation {
    /// Where what the user writes goes, as `Value::Text`.
    pub ask: ControlKey,
    /// The Ask field's placeholder.
    pub hint: String,
    /// What was said, oldest first.
    pub turns: Vec<Turn>,
    /// An answer is on its way: the creature shows it is thinking.
    pub thinking: bool,
    /// The last turn is an answer still coming, word after word.
    pub streaming: bool,
    /// What it does meanwhile, in a few words ("Searching: tides in
    /// Brest"): shown where the dots show, under an answer coming too.
    pub activity: Option<String>,
    /// Where an answer too long for the bubble or the pocket's chat goes.
    pub long: Long,
    /// A new conversation begun, as `Value::Press`: an answer coming is
    /// stopped, the one going on goes with the past ones when the module
    /// keeps them, and is dropped when it does not.
    pub fresh: Option<ControlKey>,
    /// The conversations kept, when the module keeps them.
    pub history: Option<History>,
    /// What waits for the user's yes or no.
    pub confirm: Option<Confirm>,
    /// Where the core sends a remark it is about to say, as `Value::Text`,
    /// for the module to say it again in its own words (`Host::remark`,
    /// within a few seconds, else the remark is said as it was).
    pub voice: Option<ControlKey>,
    /// The keyboard shortcut that opens the Ask field is on.
    pub shortcut: bool,
    /// Where that setting goes, as `Value::Set`: the core draws its
    /// switch on Pocket › Shortcut, beside the shortcut's keys.
    pub shortcut_switch: Option<ControlKey>,
}

impl Conversation {
    /// Where a press for a new conversation goes, while there is one to
    /// start afresh from: something said, an answer on its way or a
    /// question waiting. `None` before the first question, and from a
    /// module that does not start afresh.
    pub fn afresh(&self) -> Option<ControlKey> {
        let begun = !self.turns.is_empty() || self.thinking || self.confirm.is_some();
        self.fresh.filter(|_| begun)
    }
}

/// What one module shows now, as the core gathered it for a survey.
#[derive(Clone, Debug, PartialEq)]
pub struct Surveyed {
    pub id: &'static str,
    pub name: String,
    pub cards: Vec<Card>,
    pub glance: Option<Glance>,
    pub menu: Vec<MenuItem>,
    /// What it reads now, as values (`Module::readings`).
    pub readings: Vec<Reading>,
}

/// Every module's cards, glance, menu items and readings (`Host::survey`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Survey {
    pub modules: Vec<Surveyed>,
}

/// One thing a module offers to do (a card's action or a menu item), with
/// an id that stays the same from one survey to the next:
/// `<module>.<control>`, and `#<item>` for an item of a repeated control.
///
/// What it does is fixed when the survey is taken: a switch sends the
/// side it is not on (`Value::Set(!state)`), and a card's action names
/// what its card shows (`target`), so a yes given later can be checked
/// against a fresh survey (`Offer::same_as`) before it runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub id: String,
    pub module: &'static str,
    /// The module's name, in the user's language ("Keep awake").
    pub module_name: String,
    /// What it does, in the user's language ("Start focus", "Keep awake").
    pub title: String,
    /// For a switch, the side it is on now; using it turns it over.
    pub state: Option<bool>,
    /// For a card's action, what the card shows it acts on ("Call the
    /// bank, due at 15:00").
    pub target: Option<String>,
    /// What using it sends the module.
    pub input: Input,
}

impl Offer {
    /// Whether `fresh` is still this very offer: the same control, sending
    /// the same value, on the same target, the switch on the same side.
    pub fn same_as(&self, fresh: &Offer) -> bool {
        self.id == fresh.id
            && self.module == fresh.module
            && self.input == fresh.input
            && self.title == fresh.title
            && self.state == fresh.state
            && self.target == fresh.target
    }
}

/// The id an offer of `module`'s control `key` goes by.
pub fn offer_id(module: &str, key: ControlKey) -> String {
    if key.item == 0 {
        format!("{module}.{}", key.id)
    } else {
        format!("{module}.{}#{}", key.id, key.item)
    }
}

/// An answer this long or longer goes to the Talk place, not the bubble.
pub const LONG_ANSWER: usize = 220;

/// Whether `text` is an answer for the Talk place rather than the speech
/// bubble: long, more than three lines, or holding a list, code or a table.
pub fn is_long(text: &str) -> bool {
    text.chars().count() >= LONG_ANSWER
        || text.lines().filter(|l| !l.trim().is_empty()).count() > 3
        || is_rich(text)
}

/// Whether `text` holds what reads better wide: a list of two items or
/// more, code, a table.
pub fn is_rich(text: &str) -> bool {
    if text.contains("```") {
        return true;
    }
    let listed = text
        .lines()
        .map(str::trim_start)
        .filter(|line| {
            line.starts_with("- ")
                || line.starts_with("* ")
                || line.starts_with("• ")
                || line.split_once(". ").is_some_and(|(n, _)| {
                    !n.is_empty() && n.len() <= 2 && n.chars().all(|c| c.is_ascii_digit())
                })
        })
        .count();
    let table = text
        .lines()
        .filter(|line| line.trim_start().starts_with('|') && line.matches('|').count() >= 3)
        .count();
    listed >= 2 || table >= 2
}

/// A paragraph longer than this, of three sentences or more, is parted
/// by [`aired`]; each part holds about [`AIRED_PART`] letters at most.
const AIRED_LONGER: usize = 320;
const AIRED_PART: usize = 260;
/// A last sentence this short joins the part before it.
const AIRED_TAIL: usize = 50;

/// `text` as it reads best in a bubble or a chat: a paragraph written as
/// one block (three sentences or more, past [`AIRED_LONGER`] letters) is
/// parted at its sentences into short paragraphs, two or three sentences
/// each, a blank line between them. What is laid out on purpose stays as
/// written: lists, code, tables, quotes, headings, a block of several
/// lines; a sentence is never cut, nor an abbreviation ("M. Dupont",
/// "p. ex."), nor what is inside brackets or quotes. Parting it again
/// changes nothing.
pub fn aired(text: &str) -> String {
    if text.chars().count() <= AIRED_LONGER {
        return text.to_string();
    }
    let mut out: Vec<String> = Vec::new();
    let mut fenced = false;
    for block in text.split("\n\n") {
        let fences = block.matches("```").count();
        let plain = !fenced
            && fences == 0
            && !block.trim().contains('\n')
            && !block
                .trim_start()
                .starts_with(['-', '*', '•', '+', '|', '#', '>'])
            && !is_numbered(block.trim_start());
        if fences % 2 == 1 {
            fenced = !fenced;
        }
        if !plain || block.trim().chars().count() <= AIRED_LONGER {
            out.push(block.to_string());
            continue;
        }
        let sentences = sentences(block.trim());
        if sentences.len() < 3 {
            out.push(block.to_string());
            continue;
        }
        let mut parts: Vec<Vec<&str>> = Vec::new();
        let mut letters = 0;
        for sentence in sentences {
            let length = sentence.chars().count();
            match parts.last_mut() {
                Some(part) if part.len() < 3 && letters + 1 + length <= AIRED_PART => {
                    part.push(sentence);
                    letters += 1 + length;
                }
                _ => {
                    parts.push(vec![sentence]);
                    letters = length;
                }
            }
        }
        if parts.len() >= 2
            && parts
                .last()
                .is_some_and(|last| last.len() == 1 && last[0].chars().count() < AIRED_TAIL)
        {
            let tail = parts.pop().unwrap_or_default();
            if let Some(before) = parts.last_mut() {
                before.extend(tail);
            }
        }
        out.extend(parts.iter().map(|part| part.join(" ")));
    }
    out.join("\n\n")
}

/// Whether `line` starts as a numbered item ("1. ", "2) ").
fn is_numbered(line: &str) -> bool {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    (1..=2).contains(&digits)
        && (line[digits..].starts_with(". ") || line[digits..].starts_with(") "))
}

/// The sentences of one paragraph, each trimmed: parted after a full
/// stop, a question or an exclamation mark or an ellipsis (and the quote
/// or bracket closing there) followed by a space and a capital or an
/// opening quote; never inside brackets or quotes, never after an
/// abbreviation or an initial.
fn sentences(text: &str) -> Vec<&str> {
    const SHORT: [&str; 18] = [
        "m", "mm", "mme", "mmes", "mlle", "dr", "pr", "st", "ste", "ex", "cf", "vs", "env", "p",
        "e.g", "i.e", "n", "no",
    ];
    let mut parts = Vec::new();
    let mut start = 0;
    let mut depth: i32 = 0;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut at = 0;
    while at < chars.len() {
        let (_, c) = chars[at];
        match c {
            '(' | '[' | '«' | '“' => depth += 1,
            ')' | ']' | '»' | '”' => depth = (depth - 1).max(0),
            _ => {}
        }
        if depth == 0 && matches!(c, '.' | '!' | '?' | '…') {
            // The marks and closings that end it: "?!", "...", "»".
            let mut end = at + 1;
            while end < chars.len() && matches!(chars[end].1, '.' | '!' | '?' | '…' | '"' | '’')
            {
                end += 1;
            }
            let mut next = end;
            while next < chars.len() && chars[next].1.is_whitespace() {
                next += 1;
            }
            let spaced = next > end;
            let opens = chars
                .get(next)
                .is_some_and(|(_, n)| n.is_uppercase() || matches!(n, '«' | '"' | '“'));
            let word: String = chars[..at]
                .iter()
                .rev()
                .take_while(|(_, w)| !w.is_whitespace() && *w != '(')
                .map(|(_, w)| *w)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            let abbreviation = c == '.'
                && (SHORT.contains(&word.to_lowercase().as_str())
                    || (word.chars().count() == 1 && word.chars().all(char::is_uppercase)));
            if spaced && opens && !abbreviation {
                let cut = chars.get(end).map_or(text.len(), |(i, _)| *i);
                let sentence = text[start..cut].trim();
                if !sentence.is_empty() {
                    parts.push(sentence);
                }
                start = chars[next].0;
                at = next;
                continue;
            }
        }
        at += 1;
    }
    let last = text[start..].trim();
    if !last.is_empty() {
        parts.push(last);
    }
    parts
}

/// The start of a long answer for a small place: its first line (a list's
/// lead-in, a first paragraph), whole words up to about `most` letters,
/// then "…".
pub fn preview(text: &str, most: usize) -> String {
    let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    let first = lines.next().unwrap_or("");
    if lines.next().is_some() && first.chars().count() <= most {
        return format!(
            "{}…",
            first.trim_end_matches([',', ';', ':', '.', ' ', '\u{a0}'])
        );
    }
    let flat = first.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= most {
        return flat;
    }
    let mut kept = String::new();
    for word in flat.split(' ') {
        if kept.chars().count() + word.chars().count() + 1 > most {
            break;
        }
        if !kept.is_empty() {
            kept.push(' ');
        }
        kept.push_str(word);
    }
    if kept.is_empty() {
        kept = flat.chars().take(most).collect();
    }
    format!(
        "{}…",
        kept.trim_end_matches([',', ';', ':', '.', ' ', '\u{a0}'])
    )
}

/// What using a control of this kind sends: a press, or a switch turned
/// to its other side.
fn value_of(kind: MenuKind) -> Value {
    match kind {
        MenuKind::Switch(on) => Value::Set(!on),
        MenuKind::Choice { pick, .. } => Value::Pick(pick),
        _ => Value::Press,
    }
}

impl Survey {
    /// Every action the modules offer, menu items then card actions, each
    /// once (a card's action that is also a menu item is the same offer),
    /// without `skip`'s own.
    pub fn offers(&self, skip: &str) -> Vec<Offer> {
        let mut offers: Vec<Offer> = Vec::new();
        for module in self.modules.iter().filter(|m| m.id != skip) {
            // What one does, or turns on or off: never a choice of the
            // menu's own (a brain, a colour, a size) nor a heading.
            let menu = module
                .menu
                .iter()
                .filter(|item| matches!(item.kind, MenuKind::Do | MenuKind::Switch(_)))
                .map(|item| (item.key, item.title.clone(), item.kind, None));
            let cards = module.cards.iter().flat_map(|card| {
                // A button acts on what its card shows; a switch is the
                // whole card, its side says it all. A dimmed one does
                // nothing now.
                card.actions
                    .iter()
                    .take(Card::MAX_ACTIONS)
                    .filter(|action| action.enabled)
                    .map(|action| {
                        let target = match action.kind {
                            MenuKind::Switch(_) => None,
                            _ => Some(card.reading.clone()),
                        };
                        (action.key, action.title.clone(), action.kind, target)
                    })
            });
            for (key, title, kind, target) in menu.chain(cards) {
                let id = offer_id(module.id, key);
                if offers.iter().any(|offer| offer.id == id) {
                    continue;
                }
                offers.push(Offer {
                    id,
                    module: module.id,
                    module_name: module.name.clone(),
                    title,
                    state: match kind {
                        MenuKind::Switch(on) => Some(on),
                        _ => None,
                    },
                    target,
                    input: Input {
                        key,
                        value: value_of(kind),
                    },
                });
            }
        }
        offers
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_wall_of_text_is_parted_into_short_paragraphs() {
        let wall = "Pas de concession dans GTA 6 : on ne peut pas acheter une voiture neuve \
                    en mode histoire. Tu en prends une dans la rue, puis tu paies pour \
                    l'enregistrer à ton nom, et elle reste à toi. Le jeu te fait découvrir ça \
                    en avançant dans l'histoire, et plus tard tu peux acheter des garages pour \
                    garder plus de voitures. Je ne t'en dis pas plus pour ne rien te gâcher : \
                    profite bien de ta partie.";
        let parted = aired(wall);
        let paragraphs: Vec<&str> = parted.split("\n\n").collect();
        assert!(paragraphs.len() >= 2, "{parted}");
        assert!(
            paragraphs.iter().all(|p| p.chars().count() <= 320),
            "{parted}"
        );
        // Every word kept, in order.
        assert_eq!(
            parted.split_whitespace().collect::<Vec<_>>(),
            wall.split_whitespace().collect::<Vec<_>>()
        );
        // Parting it again changes nothing.
        assert_eq!(aired(&parted), parted);
    }

    #[test]
    fn what_is_laid_out_on_purpose_stays_as_written() {
        let short = "Il fait beau. Prends un pull. Bonne journée.";
        assert_eq!(aired(short), short);
        let long_sentence = "a ".repeat(200);
        assert_eq!(aired(&long_sentence), long_sentence);
        let list = format!("{}\n\n- un\n- deux", "Une phrase. ".repeat(40));
        assert!(aired(&list).ends_with("\n\n- un\n- deux"));
        let code = format!("```\n{}\n```", "x = 1. Y = 2. ".repeat(40));
        assert_eq!(aired(&code), code);
        let lines = format!(
            "{}\n{}",
            "Une phrase. ".repeat(20),
            "Une autre. ".repeat(20)
        );
        assert_eq!(aired(&lines), lines);
    }

    #[test]
    fn a_sentence_ends_where_it_truly_ends() {
        assert_eq!(
            sentences(
                "Voyez M. Dupont demain. Il viendra (vers 10 h. Ou 11 h.) avec J. Martin. Ok ?"
            ),
            [
                "Voyez M. Dupont demain.",
                "Il viendra (vers 10 h. Ou 11 h.) avec J. Martin.",
                "Ok ?"
            ]
        );
        assert_eq!(
            sentences("Il a dit « Non. Jamais. » Puis il est parti... Vraiment ?! Oui."),
            [
                "Il a dit « Non. Jamais. » Puis il est parti...",
                "Vraiment ?!",
                "Oui."
            ]
        );
        assert_eq!(
            sentences("Version 3.5 sortie. p. ex. ceci."),
            ["Version 3.5 sortie. p. ex. ceci."]
        );
    }

    use super::*;
    use crate::module::ui::{CardAction, MenuPlace, Tone};

    fn talk() -> Conversation {
        Conversation {
            ask: ControlKey::new("ask"),
            hint: String::new(),
            turns: Vec::new(),
            thinking: false,
            streaming: false,
            activity: None,
            long: Long::Move,
            fresh: Some(ControlKey::new("fresh")),
            history: None,
            confirm: None,
            voice: None,
            shortcut: false,
            shortcut_switch: None,
        }
    }

    #[test]
    fn a_new_conversation_starts_from_one_begun_kept_or_not() {
        let fresh = Some(ControlKey::new("fresh"));
        // Before the first question: nothing to start afresh from.
        assert_eq!(talk().afresh(), None);
        // Something said, though no conversation is kept (no history).
        let said = Conversation {
            turns: vec![Turn::new(Speaker::User, "Hi")],
            ..talk()
        };
        assert_eq!(said.afresh(), fresh);
        // Kept, the same.
        let kept = Conversation {
            history: Some(History {
                past: Vec::new(),
                reopen: ControlKey::new("reopen"),
                forget: ControlKey::new("forget"),
            }),
            ..said.clone()
        };
        assert_eq!(kept.afresh(), fresh);
        // An answer on its way, a question waiting: begun too.
        let thinking = Conversation {
            thinking: true,
            ..talk()
        };
        assert_eq!(thinking.afresh(), fresh);
        let waiting = Conversation {
            confirm: Some(Confirm {
                question: "Start a timer?".into(),
                yes: ControlKey::new("yes"),
                yes_title: "Yes".into(),
                no: ControlKey::new("no"),
                no_title: "No".into(),
            }),
            ..talk()
        };
        assert_eq!(waiting.afresh(), fresh);
        // A module that does not start afresh: never.
        let fixed = Conversation {
            fresh: None,
            ..said
        };
        assert_eq!(fixed.afresh(), None);
    }

    #[test]
    fn a_source_is_named_by_its_host_and_copied_whole() {
        let source = |url: &str| Source {
            title: String::new(),
            url: url.to_string(),
        };
        assert_eq!(source("https://www.lemonde.fr/a?b").host(), "lemonde.fr");
        assert_eq!(
            source("https://en.wikipedia.org").host(),
            "en.wikipedia.org"
        );
        assert_eq!(
            source("http://user@example.com:8080/x").host(),
            "example.com:8080"
        );
        let mut turn = Turn::new(Speaker::Creature, "High tide at 14:02.");
        assert_eq!(turn.copied(), "High tide at 14:02.");
        turn.sources = vec![source("https://a.org/x"), source("https://b.org/")];
        assert_eq!(
            turn.copied(),
            "High tide at 14:02.\n\nhttps://a.org/x\nhttps://b.org/"
        );
    }

    fn card(key: &'static str, action: Option<CardAction>) -> Card {
        Card {
            art: Default::default(),
            key: ControlKey::new(key),
            title: "Timer".into(),
            reading: "25:00".into(),
            detail: None,
            tone: Tone::Calm,
            urgency: 0,
            actions: action.into_iter().collect(),
        }
    }

    #[test]
    fn lists_code_and_tables_read_better_wide() {
        assert!(is_rich("Two things:\n- the bread\n- the milk"));
        assert!(is_rich("1. Wake up\n2. Stretch"));
        assert!(is_rich("Try this:\n```\nls -la\n```"));
        assert!(is_rich("| Day | Rain |\n|---|---|\n| Mon | 2 mm |"));
        assert!(!is_rich("- just one dash, and a sentence"));
        assert!(!is_rich("It is 3. Or 4."));
        assert!(is_long("Two things:\n- the bread\n- the milk"));
    }

    #[test]
    fn a_preview_keeps_whole_words() {
        assert_eq!(preview("Short   and sweet", 40), "Short and sweet");
        let shown = preview(
            "The quick brown fox jumps over the lazy dog, twice a day",
            24,
        );
        assert_eq!(shown, "The quick brown fox…");
        assert!(preview(&"x".repeat(50), 10).chars().count() <= 11);
        assert_eq!(
            preview("Here's a plan:\n- this\n- that", 100),
            "Here's a plan…",
            "a list's lead-in"
        );
    }

    #[test]
    fn offers_are_named_by_module_and_control_once_each() {
        let start = ControlKey::new("start");
        let survey = Survey {
            modules: vec![
                Surveyed {
                    id: "timer",
                    name: "Timer".into(),
                    cards: vec![card("timer", Some(CardAction::press(start, "Start")))],
                    glance: None,
                    menu: vec![MenuItem {
                        key: start,
                        title: "Start focus".into(),
                        glyph: None,
                        kind: MenuKind::Do,
                        place: MenuPlace::Tools,
                    }],
                    readings: Vec::new(),
                },
                Surveyed {
                    id: "keep_awake",
                    name: "Keep awake".into(),
                    cards: vec![card(
                        "awake",
                        Some(CardAction::switch(
                            ControlKey::new("on").item(2),
                            "Keep awake",
                            false,
                        )),
                    )],
                    glance: None,
                    menu: Vec::new(),
                    readings: Vec::new(),
                },
                Surveyed {
                    id: "brain",
                    name: "Brain".into(),
                    cards: Vec::new(),
                    glance: None,
                    menu: vec![MenuItem {
                        key: ControlKey::new("forget"),
                        title: "Forget".into(),
                        glyph: None,
                        kind: MenuKind::Do,
                        place: MenuPlace::Tools,
                    }],
                    readings: Vec::new(),
                },
            ],
        };
        let offers = survey.offers("brain");
        let ids: Vec<&str> = offers.iter().map(|o| o.id.as_str()).collect();
        assert_eq!(ids, ["timer.start", "keep_awake.on#2"]);
        assert_eq!(offers[0].title, "Start focus", "the menu's words first");
        assert_eq!(offers[0].input.value, Value::Press);
        assert_eq!(offers[1].input.value, Value::Set(true), "a switch turns");
        assert_eq!(offers[1].state, Some(false), "from the side it is on");
        assert_eq!(offers[0].target, None, "a menu item names no target");
        assert_eq!(offers[0].module_name, "Timer");
    }

    #[test]
    fn a_card_action_names_its_target_and_a_changed_offer_is_not_the_same() {
        let done = ControlKey::new("done").item(7);
        let reminders = |reading: &str, key: ControlKey| Survey {
            modules: vec![Surveyed {
                id: "reminders",
                name: "Reminders".into(),
                cards: vec![Card {
                    reading: reading.into(),
                    ..card("first", Some(CardAction::press(key, "Done")))
                }],
                glance: None,
                menu: Vec::new(),
                readings: Vec::new(),
            }],
        };
        let offer = reminders("Call the bank", done).offers("brain").remove(0);
        assert_eq!(offer.id, "reminders.done#7");
        assert_eq!(offer.target.as_deref(), Some("Call the bank"));
        let again = reminders("Call the bank", done).offers("brain").remove(0);
        assert!(offer.same_as(&again));
        let other_text = reminders("Water the basil", done).offers("brain").remove(0);
        assert!(!offer.same_as(&other_text));
        let other_item = reminders("Call the bank", ControlKey::new("done").item(8))
            .offers("brain")
            .remove(0);
        assert!(!offer.same_as(&other_item));
        // A switch turned over since is not the same either.
        let mut switched = offer.clone();
        switched.state = Some(true);
        assert!(!offer.same_as(&switched));
    }
}
