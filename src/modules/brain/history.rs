//! The conversations kept on this Mac: the one going on and the past
//! ones, newest first, in `conversations.json` in Wibble's support folder
//! (nothing at all when the user chose not to keep them). A conversation
//! left a while starts afresh at the next question, the old one kept
//! with the others; the pocket's chat and the Talk place carry on the
//! latest while it is recent. Pure, but for [`Shelf`], the file.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The file's name in the support folder.
pub const FILE: &str = "conversations.json";
/// The past conversations kept at most.
pub const MAX_PAST: usize = 60;
/// The turns a conversation keeps at most.
pub const MAX_TURNS: usize = 30;
/// The longest title, in letters.
const TITLE: usize = 46;

/// Who said a turn, as kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Who {
    User,
    Creature,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Said {
    pub who: Who,
    pub text: String,
    /// A friendly note that something stood in the way.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trouble: bool,
}

/// One conversation.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Talk {
    /// Its first and its last turn, seconds since 1970.
    pub started: u64,
    pub updated: u64,
    pub turns: Vec<Said>,
}

impl Talk {
    pub fn is_empty(&self) -> bool {
        self.turns.is_empty()
    }

    /// Whether the user said anything in it.
    pub fn has_words(&self) -> bool {
        self.turns.iter().any(|said| said.who == Who::User)
    }

    /// Its first question, cut between words to [`TITLE`] letters.
    pub fn title(&self) -> String {
        let first = self
            .turns
            .iter()
            .find(|said| said.who == Who::User)
            .or(self.turns.first())
            .map(|said| said.text.split_whitespace().collect::<Vec<_>>().join(" "))
            .unwrap_or_default();
        if first.chars().count() <= TITLE {
            return first;
        }
        let mut cut = String::new();
        for word in first.split(' ') {
            if cut.chars().count() + word.chars().count() + 1 > TITLE - 1 {
                break;
            }
            if !cut.is_empty() {
                cut.push(' ');
            }
            cut.push_str(word);
        }
        if cut.is_empty() {
            cut = first.chars().take(TITLE - 1).collect();
        }
        format!("{}…", cut.trim_end_matches([',', '.', ';', ':']))
    }

    /// `said` added at `now`, keeping the newest [`MAX_TURNS`].
    pub fn push(&mut self, said: Said, now: u64) {
        if self.turns.is_empty() {
            self.started = now;
        }
        self.updated = now;
        self.turns.push(said);
        let extra = self.turns.len().saturating_sub(MAX_TURNS);
        self.turns.drain(..extra);
    }
}

/// The conversation going on and the past ones.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    pub current: Talk,
    /// Newest first.
    pub past: Vec<Talk>,
}

impl Book {
    /// The conversation going on put with the past ones (when the user
    /// said something in it), and a new one begun.
    pub fn archive(&mut self) {
        let current = std::mem::take(&mut self.current);
        if current.has_words() {
            self.past.insert(0, current);
            self.past.truncate(MAX_PAST);
        }
    }

    /// Starts afresh when the conversation going on was left more than
    /// `after` seconds before `now` (`None`: never); true when it did.
    pub fn refresh(&mut self, after: Option<u64>, now: u64) -> bool {
        let stale = after.is_some_and(|after| {
            !self.current.is_empty() && now.saturating_sub(self.current.updated) > after
        });
        if stale {
            self.archive();
        }
        stale
    }

    /// The past conversation at `index` (newest first) made the one going
    /// on; the one going on goes with the past ones.
    pub fn reopen(&mut self, index: usize) -> bool {
        if index >= self.past.len() {
            return false;
        }
        let talk = self.past.remove(index);
        self.archive();
        self.current = talk;
        true
    }

    pub fn forget(&mut self, index: usize) -> bool {
        if index >= self.past.len() {
            return false;
        }
        self.past.remove(index);
        true
    }

    /// The past conversations older than `keep` seconds (`None`: kept
    /// whatever their age) dropped; true when one was.
    pub fn prune(&mut self, keep: Option<u64>, now: u64) -> bool {
        let Some(keep) = keep else {
            return false;
        };
        let before = self.past.len();
        self.past
            .retain(|talk| now.saturating_sub(talk.updated) <= keep);
        before != self.past.len()
    }
}

/// What a turn holding a secret is written as.
pub const MASK: &str = "\u{2022}\u{2022}\u{2022}";

/// `book` with each turn that holds a secret masked whole.
fn masked(book: &Book) -> Book {
    let mut book = book.clone();
    for talk in std::iter::once(&mut book.current).chain(book.past.iter_mut()) {
        for said in &mut talk.turns {
            if super::memory::secret(&said.text) {
                said.text = MASK.to_string();
            }
        }
    }
    book
}

/// When a conversation was, for its row: the time today, "Yesterday,
/// 14:05", "3 Nov", "3 Nov 2025", with the words of `words`.
pub fn when(at: u64, now: u64, words: &When) -> String {
    use crate::daytime::{date_of, of};
    let (Some(day), Some(today), Some(time)) = (date_of(at), date_of(now), of(at)) else {
        return String::new();
    };
    let clock = format!("{:02}:{:02}", time.hour, time.minute);
    if day == today {
        return clock;
    }
    let yesterday = date_of(now.saturating_sub(24 * 60 * 60));
    if Some(day) == yesterday {
        return words.yesterday.replace("{time}", &clock);
    }
    let month = words
        .months
        .get(day.month.saturating_sub(1) as usize)
        .cloned()
        .unwrap_or_default();
    let text = if day.year == today.year {
        words.day.clone()
    } else {
        words.year.clone()
    };
    text.replace("{day}", &day.day.to_string())
        .replace("{month}", &month)
        .replace("{year}", &day.year.to_string())
}

/// The day a thing came, for its line: "today", "yesterday", "3 Nov",
/// "3 Nov 2025".
pub fn day(at: u64, now: u64, words: &When) -> String {
    use crate::daytime::date_of;
    let (Some(day), Some(today)) = (date_of(at), date_of(now)) else {
        return String::new();
    };
    if day == today {
        return words.today.clone();
    }
    if Some(day) == date_of(now.saturating_sub(24 * 60 * 60)) {
        return words.yesterday_day.clone();
    }
    // Past yesterday, `when` says the day alone.
    when(at, now, words)
}

/// The words a date is said with.
#[derive(Clone, Debug, Default)]
pub struct When {
    /// "today", "yesterday", for a day alone.
    pub today: String,
    pub yesterday_day: String,
    /// "Yesterday, {time}".
    pub yesterday: String,
    /// "{day} {month}".
    pub day: String,
    /// "{day} {month} {year}".
    pub year: String,
    /// The twelve months, short.
    pub months: Vec<String>,
}

/// The conversations' file, in `dir` (the support folder) or nowhere.
#[derive(Clone, Debug)]
pub struct Shelf {
    dir: Option<PathBuf>,
}

impl Shelf {
    pub fn in_dir(dir: Option<&Path>) -> Shelf {
        Shelf {
            dir: dir.map(Path::to_path_buf),
        }
    }

    /// The file, when there is a folder.
    pub fn path(&self) -> Option<std::path::PathBuf> {
        self.dir.as_ref().map(|dir| dir.join(FILE))
    }

    pub fn read(&self) -> Result<Book, String> {
        let Some(dir) = &self.dir else {
            return Ok(Book::default());
        };
        match std::fs::read_to_string(dir.join(FILE)) {
            Ok(text) => serde_json::from_str(&text).map_err(|e| e.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Book::default()),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Keeps `book`; without a word said in it, the file goes. A turn that
    /// holds a secret (a password, a key, a card number) is written as
    /// [`MASK`]: what the user said stays in this run, never on disk.
    pub fn write(&self, book: &Book) -> Result<(), String> {
        let book = &masked(book);
        let Some(dir) = &self.dir else {
            return Ok(());
        };
        if book.past.is_empty() && book.current.is_empty() {
            return self.remove();
        }
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let path = dir.join(FILE);
        let text = serde_json::to_string(book).map_err(|e| e.to_string())?;
        let fresh = path.with_extension("json.new");
        std::fs::write(&fresh, text).map_err(|e| e.to_string())?;
        std::fs::rename(&fresh, &path).map_err(|e| e.to_string())
    }

    pub fn remove(&self) -> Result<(), String> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };
        match std::fs::remove_file(dir.join(FILE)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(who: Who, text: &str) -> Said {
        Said {
            who,
            text: text.into(),
            trouble: false,
        }
    }

    #[test]
    fn a_conversation_is_titled_by_its_first_question() {
        let mut talk = Talk::default();
        talk.push(said(Who::Creature, "Hello!"), 10);
        talk.push(said(Who::User, "What's   on today?"), 20);
        assert_eq!(talk.title(), "What's on today?");
        assert_eq!((talk.started, talk.updated), (10, 20));
        let mut long = Talk::default();
        long.push(
            said(
                Who::User,
                "Could you help me plan a quiet weekend in the mountains with my sister, please?",
            ),
            1,
        );
        let title = long.title();
        assert!(
            title.ends_with('…') && title.chars().count() <= TITLE,
            "{title}"
        );
        assert!(
            title.starts_with("Could you help me plan a quiet"),
            "{title}"
        );
    }

    #[test]
    fn a_conversation_left_a_while_starts_afresh_and_the_old_one_is_kept() {
        let mut book = Book::default();
        book.current.push(said(Who::User, "Hi"), 100);
        assert!(!book.refresh(Some(1800), 100 + 1800), "still recent");
        assert!(book.refresh(Some(1800), 100 + 1801));
        assert!(book.current.is_empty());
        assert_eq!(book.past.len(), 1);
        assert!(!book.refresh(None, u64::MAX), "never by itself");
        // A conversation without a word of the user's is not kept.
        book.current.push(said(Who::Creature, "Nothing went"), 5000);
        book.archive();
        assert_eq!(book.past.len(), 1);
        // Reopened, it is the one going on again; the other goes back.
        book.current.push(said(Who::User, "Second"), 6000);
        assert!(book.reopen(0));
        assert_eq!(book.current.title(), "Hi");
        assert_eq!(book.past[0].title(), "Second");
        assert!(!book.reopen(9));
        assert!(book.forget(0));
        assert!(book.past.is_empty());
    }

    #[test]
    fn past_conversations_go_with_their_age_and_their_count() {
        let mut book = Book::default();
        for i in 0..(MAX_PAST as u64 + 5) {
            book.current
                .push(said(Who::User, &format!("question {i}")), i * 100);
            book.archive();
        }
        assert_eq!(book.past.len(), MAX_PAST);
        assert_eq!(book.past[0].title(), format!("question {}", MAX_PAST + 4));
        let newest = book.past[0].updated;
        assert!(book.prune(Some(1000), newest));
        assert!(book.past.iter().all(|t| newest - t.updated <= 1000));
        assert!(!book.prune(None, u64::MAX));
    }

    #[test]
    fn a_date_reads_as_the_time_yesterday_or_the_day() {
        let words = When {
            today: "today".into(),
            yesterday_day: "yesterday".into(),
            yesterday: "Yesterday, {time}".into(),
            day: "{day} {month}".into(),
            year: "{day} {month} {year}".into(),
            months: "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec"
                .split(' ')
                .map(str::to_string)
                .collect(),
        };
        let at = |d, h, m| crate::daytime::timestamp(2026, 11, d, h, m).unwrap();
        assert_eq!(when(at(11, 14, 5), at(11, 18, 0), &words), "14:05");
        assert_eq!(
            when(at(10, 9, 30), at(11, 18, 0), &words),
            "Yesterday, 09:30"
        );
        assert_eq!(when(at(3, 9, 30), at(11, 18, 0), &words), "3 Nov");
        let last_year = crate::daytime::timestamp(2025, 2, 28, 12, 0).unwrap();
        assert_eq!(when(last_year, at(11, 18, 0), &words), "28 Feb 2025");
        assert_eq!(day(at(11, 9, 0), at(11, 18, 0), &words), "today");
        assert_eq!(day(at(10, 9, 0), at(11, 18, 0), &words), "yesterday");
        assert_eq!(day(at(3, 9, 0), at(11, 18, 0), &words), "3 Nov");
    }

    #[test]
    fn the_file_holds_the_book_and_goes_when_it_is_empty() {
        let dir = std::env::temp_dir().join(format!("wibble-talks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let shelf = Shelf::in_dir(Some(&dir));
        assert_eq!(shelf.read().unwrap(), Book::default());
        let mut book = Book::default();
        book.current.push(said(Who::User, "Hi"), 1);
        shelf.write(&book).unwrap();
        assert_eq!(shelf.read().unwrap(), book);
        shelf.write(&Book::default()).unwrap();
        assert!(!dir.join(FILE).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
