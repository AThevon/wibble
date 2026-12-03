//! What the creature holds, as a list: one lot, each thing a reference to
//! a file where it is (never copied) or a file of its own (a promised
//! file, a picture, a link, some text), and the last lot it let go, which
//! can come back once. Pure: paths and numbers, no file is touched here.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// What one thing is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Kind {
    #[default]
    File,
    Folder,
    Image,
    Link,
    Text,
}

/// Where one thing stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum State {
    /// Its file is there: it can be taken out.
    #[default]
    Here,
    /// Promised by its source, not written yet; since when (seconds).
    Arriving { since: u64 },
    /// Its file is gone (deleted, its disk ejected): kept, greyed, never
    /// taken out, until the lot is let go or it comes back.
    Lost,
}

/// One thing held.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Item {
    pub id: u64,
    /// A kind a later Wibble wrote reads as a file: the list still reads.
    #[serde(deserialize_with = "kind_or_file")]
    pub kind: Kind,
    /// Its file's name, as shown.
    pub name: String,
    /// Where its file was last known to be.
    pub path: PathBuf,
    /// A bookmark to an original (hex), which follows a rename or a move;
    /// empty for a file of its own.
    pub bookmark: String,
    /// The file lives in the shelf's folder and goes with it; else it is
    /// the user's, and is never touched.
    pub owned: bool,
    /// When it was given, seconds since 1970.
    pub added: u64,
    /// A small picture of it is kept beside it.
    pub thumb: bool,
    #[serde(skip)]
    pub state: State,
}

fn kind_or_file<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Kind, D::Error> {
    let name = String::deserialize(from)?;
    let named = serde::de::value::StrDeserializer::<serde::de::value::Error>::new(&name);
    Ok(Kind::deserialize(named).unwrap_or_default())
}

impl Default for Item {
    fn default() -> Self {
        Self {
            id: 0,
            kind: Kind::File,
            name: String::new(),
            path: PathBuf::new(),
            bookmark: String::new(),
            owned: false,
            added: 0,
            thumb: false,
            state: State::Here,
        }
    }
}

impl Item {
    /// The folder its file is in, as shown: its last component.
    pub fn folder(&self) -> Option<String> {
        let parent = self.path.parent()?;
        Some(parent.file_name()?.to_string_lossy().into_owned())
    }
}

/// How an addition went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Added {
    New(u64),
    /// The same original is held already.
    Already,
}

/// What must go from the disk after a change, for the store to do: only
/// ever things of the shelf's own folder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Gone {
    /// To the Trash: what only existed here and was let go.
    pub trash: Vec<Item>,
    /// Their folder here is removed: the small picture of an original no
    /// longer held, a promise given up by the user before it came.
    pub delete: Vec<Item>,
    /// Promises their source never kept: no longer held, but their folder
    /// is left for now (the source may still be writing in it; the next
    /// launch sweeps it).
    pub given_up: Vec<Item>,
}

/// How long the last lot let go can still come back, seconds.
pub(crate) const BACK_FOR: u64 = 24 * 3600;
/// How long a promised file is waited for, seconds: a film coming down
/// from iCloud takes minutes, and its source says so when it fails.
pub(crate) const PROMISE_FOR: u64 = 10 * 60;
/// The most things that can still come back; past it the oldest go.
pub(crate) const BACK_MOST: usize = 200;
/// After this long with its arms full, it says so once, seconds.
pub(crate) const REMIND_AFTER: u64 = 24 * 3600;

/// The lot it holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Lot {
    pub items: Vec<Item>,
    /// The next id handed out.
    pub next: u64,
    /// Since when its arms are not empty, seconds since 1970 (0: empty).
    pub since: u64,
    /// It said its arms were still full.
    pub reminded: bool,
    /// What was let go or taken out since it last could not come back,
    /// and when the last of it went: it can all come back, for a day.
    /// Kept in the file too, so a restart loses none of it.
    pub last: Vec<Item>,
    pub last_at: u64,
}

impl Lot {
    /// A new id.
    pub fn id(&mut self) -> u64 {
        self.next += 1;
        self.next
    }

    /// Adds `item` (its id from [`Lot::id`]) at `now`, unless it is an
    /// original already held (the same path): two files of the same name
    /// from two folders both stay, the same file twice does not.
    pub fn add(&mut self, item: Item, now: u64) -> Added {
        let same = |held: &Item| !held.owned && !item.owned && held.path == item.path;
        if self.items.iter().any(same) {
            return Added::Already;
        }
        if self.items.is_empty() {
            self.since = now;
            self.reminded = false;
        }
        let id = item.id;
        self.items.push(item);
        Added::New(id)
    }

    /// How many things it holds, for the number drawn: those gone are not
    /// counted, those on their way are.
    pub fn count(&self) -> usize {
        self.items
            .iter()
            .filter(|item| item.state != State::Lost)
            .count()
    }

    /// What a drag takes out, in order: what is there now.
    pub fn outgoing(&self) -> Vec<&Item> {
        self.items
            .iter()
            .filter(|item| item.state == State::Here)
            .collect()
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Item> {
        self.items.iter_mut().find(|item| item.id == id)
    }

    /// `lot` joins what can come back (letting go of four things one by
    /// one loses none of them), unless that was too old to: then it
    /// replaces it. Past [`BACK_MOST`] the oldest go for good.
    fn remember(&mut self, lot: Vec<Item>, now: u64, gone: &mut Gone) {
        if lot.is_empty() {
            return;
        }
        if !self.can_give_back(now) {
            self.forget_last(gone);
        }
        self.last.extend(lot);
        self.last_at = now;
        if self.last.len() > BACK_MOST {
            let over = self.last.len() - BACK_MOST;
            forget(self.last.drain(..over), gone);
        }
    }

    /// What could come back no longer can.
    fn forget_last(&mut self, gone: &mut Gone) {
        forget(std::mem::take(&mut self.last), gone);
    }

    fn emptied(&mut self) {
        if self.items.is_empty() {
            self.since = 0;
            self.reminded = false;
        }
    }

    /// A drag took out the files at `paths`: they are no longer held, and
    /// can come back. What was not in the drag stays: what is on its way
    /// or gone, and what came or came back while it was dragged.
    pub fn take_out(&mut self, paths: &[PathBuf], now: u64) -> Gone {
        let mut gone = Gone::default();
        let (out, kept): (Vec<Item>, Vec<Item>) = std::mem::take(&mut self.items)
            .into_iter()
            .partition(|item| item.state == State::Here && paths.contains(&item.path));
        self.items = kept;
        self.remember(out, now, &mut gone);
        self.emptied();
        gone
    }

    /// Everything is let go, what is gone too; what is on its way is
    /// given up. It can come back once.
    pub fn let_go(&mut self, now: u64) -> Gone {
        let mut gone = Gone::default();
        let (back, rest): (Vec<Item>, Vec<Item>) = std::mem::take(&mut self.items)
            .into_iter()
            .partition(|item| item.state == State::Here);
        gone.delete.extend(rest);
        self.remember(back, now, &mut gone);
        self.emptied();
        gone
    }

    /// One thing is let go; it can come back, with what went before it.
    pub fn remove(&mut self, id: u64, now: u64) -> Gone {
        let mut gone = Gone::default();
        let Some(at) = self.items.iter().position(|item| item.id == id) else {
            return gone;
        };
        let item = self.items.remove(at);
        if item.state == State::Here {
            self.remember(vec![item], now, &mut gone);
        } else {
            gone.delete.push(item);
        }
        self.emptied();
        gone
    }

    /// The last lot let go comes back, when it still can; how many did.
    pub fn give_back(&mut self, now: u64) -> usize {
        if !self.can_give_back(now) {
            return 0;
        }
        let mut back = 0;
        for item in std::mem::take(&mut self.last) {
            if self.add(item, now) != Added::Already {
                back += 1;
            }
        }
        back
    }

    pub fn can_give_back(&self, now: u64) -> bool {
        !self.last.is_empty() && now.saturating_sub(self.last_at) < BACK_FOR
    }

    /// What time does on its own at `now`: what was let go can no longer
    /// come back after a day, a promise that never came is given up
    /// ([`Gone::given_up`]: its folder is left alone), and what
    /// was given more than `let_go_after` seconds ago is let go (never by
    /// default). True when what it holds changed.
    pub fn tend(&mut self, now: u64, let_go_after: Option<u64>) -> (Gone, bool) {
        let mut gone = Gone::default();
        if !self.last.is_empty() && !self.can_give_back(now) {
            self.forget_last(&mut gone);
        }
        let before = self.items.len();
        let late = |item: &Item| match item.state {
            State::Arriving { since } => now.saturating_sub(since) >= PROMISE_FOR,
            _ => false,
        };
        let (given_up, kept): (Vec<Item>, Vec<Item>) =
            std::mem::take(&mut self.items).into_iter().partition(late);
        gone.given_up.extend(given_up);
        self.items = kept;
        if let Some(after) = let_go_after {
            let old = |item: &Item| now.saturating_sub(item.added) >= after;
            let (old, kept): (Vec<Item>, Vec<Item>) =
                std::mem::take(&mut self.items).into_iter().partition(old);
            self.items = kept;
            let (back, rest): (Vec<Item>, Vec<Item>) =
                old.into_iter().partition(|item| item.state == State::Here);
            gone.delete.extend(rest);
            self.remember(back, now, &mut gone);
        }
        let changed = self.items.len() != before;
        self.emptied();
        (gone, changed)
    }

    /// Whether it is time to say its arms are still full: once, after a
    /// day of holding.
    pub fn remind(&mut self, now: u64) -> bool {
        let due = !self.reminded
            && self.since > 0
            && self.count() > 0
            && now.saturating_sub(self.since) >= REMIND_AFTER;
        if due {
            self.reminded = true;
        }
        due
    }
}

/// What can no longer come back goes from the disk: a file that only
/// existed here to the Trash, always (a destination that was given it may
/// only have noted where it was: Preview, a Terminal, an alias), and of an
/// original only its small picture here.
fn forget(items: impl IntoIterator<Item = Item>, gone: &mut Gone) {
    for item in items {
        if item.owned {
            gone.trash.push(item);
        } else {
            gone.delete.push(item);
        }
    }
}

/// Whether `path` is in a Trash (the user's, or a disk's): a file the
/// user threw away is no longer held, though its bookmark follows it there.
pub(crate) fn in_trash(path: &Path) -> bool {
    path.components().any(|part| {
        let part = part.as_os_str();
        part == ".Trash" || part == ".Trashes"
    })
}

/// A name for some text kept as a file: its first words, at most 40
/// letters, nothing a file name cannot hold; "Text" when nothing is left.
pub(crate) fn text_name(text: &str) -> String {
    let words: String = text
        .split_whitespace()
        .take(6)
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .map(|c| match c {
            '/' | ':' | '\\' | '\0' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .take(40)
        .collect();
    let words = words.trim().trim_matches('.').trim();
    if words.is_empty() {
        "Text".to_string()
    } else {
        words.to_string()
    }
}

/// A name for a link kept as a file: its title, else its host.
pub(crate) fn link_name(url: &str, title: &str) -> String {
    let named = text_name(title);
    if !title.trim().is_empty() && named != "Text" {
        return named;
    }
    let host = url
        .split("://")
        .nth(1)
        .unwrap_or(url)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("");
    let host = text_name(host);
    if host == "Text" {
        "Link".to_string()
    } else {
        host
    }
}

/// A `.webloc` for `url`: what the Finder makes of a link dragged to it.
pub(crate) fn webloc(url: &str) -> String {
    let escaped = url
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n\t<key>URL</key>\n\t<string>{escaped}</string>\n</dict>\n</plist>\n"
    )
}

/// Whether `path`'s extension is a picture's, one a small picture is made
/// of when it is given.
pub(crate) fn is_picture(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            [
                "png", "jpg", "jpeg", "gif", "heic", "heif", "tif", "tiff", "bmp", "webp",
            ]
            .contains(&ext.to_ascii_lowercase().as_str())
        })
}

/// Bytes as hex, and back: how a bookmark is kept in the file.
pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}

pub(crate) fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}
