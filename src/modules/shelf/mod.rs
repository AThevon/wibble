//! "Hold this": files dropped on the creature are held in its arms, with
//! their number, until they are dragged back out to wherever they go. It
//! keeps a reference to each file where it is (a bookmark: nothing is
//! copied or moved), or the file itself when it only exists here (a file
//! an app promised, a picture, a link, some text). The list is kept in
//! `shelf.json` in the support folder, so it holds them after a restart.
//!
//! No thread but a short one for the small picture of the first thing it
//! holds (one at a time), no permission, no network.
//! The core takes the drags (`module::carry`); this module keeps the list.

mod mac;
mod model;
mod store;
mod strings;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::i18n::{Strings, Tr};
use crate::module::carry::{Carry, Catcher, Dropped, Given, Sheet, Thing};
use crate::module::{
    Block, Card, CardAction, CardInfo, Control, ControlKey, Drawings, Gesture, Host, Icon, Input,
    MenuItem, MenuKind, MenuPlace, Module, Page, Panel, Part, PickStyle, Remark, Section,
    SheetSize, Shelf as Heading, Stall, StallTile, Status, Tile, TileArt, Tone, Value,
};

use model::{Added, Gone, Item, Kind, Lot, State};
use store::{Saved, Store};

/// "Hold what I drop on it".
const ON: ControlKey = ControlKey::new("on");
const TEXT: ControlKey = ControlKey::new("text");
const KEEP: ControlKey = ControlKey::new("keep");
const LET_GO: ControlKey = ControlKey::new("let_go");
const KEEP_GIVEN: ControlKey = ControlKey::new("keep_given");
const FINDER: ControlKey = ControlKey::new("finder");
/// The pocket's card.
const CARD: ControlKey = ControlKey::new("held");
/// The panel's and the menu's actions.
const REVEAL: ControlKey = ControlKey::new("reveal");
const COPY: ControlKey = ControlKey::new("copy");
const DROP_ALL: ControlKey = ControlKey::new("drop_all");
const GIVE_BACK: ControlKey = ControlKey::new("give_back");
/// The stall's width, in points.
const STALL_WIDTH: f64 = 452.0;

/// A row's buttons: the item number is the thing's id.
const SHOW: ControlKey = ControlKey::new("show");
const COPY_ONE: ControlKey = ControlKey::new("copy_one");
const REMOVE: ControlKey = ControlKey::new("remove");

/// How often time's own work is looked at.
const TEND_EVERY: Duration = Duration::from_secs(1);
/// "Lets go on its own", in pick order: never, a day, a week (seconds).
const LET_GO_AFTER: [Option<u64>; 3] = [None, Some(24 * 3600), Some(7 * 24 * 3600)];

/// The shelf's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ShelfPrefs {
    pub(crate) on: bool,
    /// Links and selected text are taken too.
    pub(crate) text: bool,
    /// What it holds is kept after a restart.
    pub(crate) keep: bool,
    /// Index into [`LET_GO_AFTER`].
    pub(crate) let_go: usize,
    /// What is dragged out stays in its arms too.
    pub(crate) keep_given: bool,
    /// A drag out may move the file, as the Finder would.
    pub(crate) finder: bool,
}

impl Default for ShelfPrefs {
    fn default() -> Self {
        Self {
            on: true,
            text: true,
            keep: true,
            let_go: 0,
            keep_given: false,
            finder: false,
        }
    }
}

/// What comes back from the threads: a promised file written by its
/// source, a small picture made.
enum News {
    Arrived {
        id: u64,
        file: Result<PathBuf, String>,
    },
    Thumb {
        id: u64,
        made: bool,
    },
}

/// Shows files in the Finder.
type Reveal = dyn Fn(&[PathBuf]);
/// Puts files on the pasteboard; true when it took them.
type Copy = dyn Fn(&[PathBuf]) -> bool;

/// What the module asks of macOS, so the tests ask nothing of it.
pub(crate) struct Hands {
    pub(crate) reveal: Box<Reveal>,
    pub(crate) copy: Box<Copy>,
    pub(crate) trash: store::Trash,
    /// Seconds since 1970.
    pub(crate) clock: Box<dyn Fn() -> u64>,
}

impl Hands {
    fn real() -> Hands {
        Hands {
            reveal: Box::new(mac::reveal),
            copy: Box::new(|paths| mac::copy_files(&mac::general_board(), paths)),
            trash: mac::trash,
            clock: Box::new(|| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |since| since.as_secs())
            }),
        }
    }
}

pub struct Shelf {
    prefs: ShelfPrefs,
    lot: Lot,
    /// Where the list and its own files are kept; `None` keeps nothing on
    /// disk (a test, a safe boot in the usual support folder).
    store: Option<Store>,
    /// A folder chosen instead of the support folder.
    root: Option<PathBuf>,
    hands: Hands,
    news: (Sender<News>, Receiver<News>),
    tended: Option<Instant>,
    panel_was_open: bool,
    /// The core was told what it holds at least once.
    told: bool,
    /// The thing whose small picture was last asked of a thread: asked
    /// once, and one thread at a time.
    pictured: Vec<u64>,
    picturing: bool,
    /// Promises given up, by id: a file that comes after all is taken.
    given_up: Vec<u64>,
}

impl Shelf {
    pub fn new() -> Self {
        Self::with(None, Hands::real())
    }

    /// A shelf keeping its files under `root` (the support folder when
    /// `None`), asking `hands` for what macOS does.
    pub(crate) fn with(root: Option<PathBuf>, hands: Hands) -> Self {
        Self {
            prefs: ShelfPrefs::default(),
            lot: Lot::default(),
            store: None,
            root,
            hands,
            news: channel(),
            tended: None,
            panel_was_open: false,
            told: false,
            pictured: Vec::new(),
            picturing: false,
            given_up: Vec::new(),
        }
    }

    fn now(&self) -> u64 {
        (self.hands.clock)()
    }

    /// A shelf holding made-up things, for the window snapshots: six of
    /// every kind, the first a picture whose small one is `picture` (put
    /// in a folder of its own under the temporary folder), the last on its
    /// way. It watches nothing and touches no file of the user's.
    #[doc(hidden)]
    pub fn sample(french: bool, picture: Option<&std::path::Path>) -> Self {
        let mut shelf = Self::with(None, Hands::real());
        shelf.prefs.on = true;
        let (downloads, desk) = if french {
            ("Téléchargements", "Bureau")
        } else {
            ("Downloads", "Desktop")
        };
        let things: [(Kind, &str, String, bool); 6] = [
            (
                Kind::Image,
                "plage-ete.jpg",
                "/tmp/plage-ete.jpg".into(),
                true,
            ),
            (
                Kind::File,
                "devis-cuisine.pdf",
                format!("/Users/me/{downloads}/devis-cuisine.pdf"),
                false,
            ),
            (
                Kind::Folder,
                "Photos Lisbonne",
                format!("/Users/me/{desk}/Photos Lisbonne"),
                false,
            ),
            (
                Kind::Link,
                "airbnb.fr/rooms/48213",
                "/tmp/link.webloc".into(),
                true,
            ),
            (
                Kind::Text,
                if french {
                    "Adresse de Paul"
                } else {
                    "Paul's address"
                },
                "/tmp/text.txt".into(),
                true,
            ),
            (
                Kind::Image,
                "capture-14-11.png",
                "/tmp/capture.png".into(),
                true,
            ),
        ];
        for (i, (kind, name, path, owned)) in things.into_iter().enumerate() {
            shelf.lot.items.push(Item {
                id: i as u64 + 1,
                kind,
                name: name.to_string(),
                path: PathBuf::from(path),
                owned,
                state: if i == 5 {
                    State::Arriving { since: 0 }
                } else {
                    State::Here
                },
                ..Item::default()
            });
        }
        shelf.lot.next = 7;
        if let Some(picture) = picture {
            let root =
                std::env::temp_dir().join(format!("wibble-shelf-sample-{}", std::process::id()));
            let store = Store::new(root, |_| false);
            if store.make_dir(1).is_ok() && std::fs::copy(picture, store.thumb(1)).is_ok() {
                shelf.lot.items[0].thumb = true;
            }
            shelf.store = Some(store);
        }
        shelf
    }

    /// The folder its files go in: the one chosen, else the support
    /// folder, but never the usual one from a test or a safe boot.
    fn root(&self) -> Option<PathBuf> {
        if let Some(root) = &self.root {
            return Some(root.clone());
        }
        let keeps_to_itself = cfg!(test) || crate::safe_boot::enabled();
        if keeps_to_itself && !crate::paths::support_moved() {
            return None;
        }
        crate::paths::support_dir()
    }

    fn save_prefs(&self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        match saved {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the shelf's settings were not saved: {why}");
                let text = host.tr().with("shelf.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
    }

    fn save_lot(&self) {
        let Some(store) = &self.store else {
            return;
        };
        let kept = if self.prefs.keep {
            store.save(&self.lot)
        } else {
            store.forget();
            Ok(())
        };
        if let Err(why) = kept {
            crate::log::warning!("what it holds was not saved: {why}");
        }
    }

    fn clear(&self, gone: &Gone) {
        if let Some(store) = &self.store {
            store.clear(gone);
        }
    }

    /// "3 files", for the card and the remark.
    fn files(&self, count: usize, tr: &Tr) -> String {
        if count == 1 {
            tr.get("shelf.one").to_string()
        } else {
            tr.with("shelf.many", &[("n", &count.to_string())])
        }
    }

    /// What the creature holds, for the core to draw and let go.
    fn carry(&self, tr: &Tr) -> Option<Carry> {
        let count = self.lot.count();
        if !self.prefs.on || count == 0 {
            return None;
        }
        let first = self
            .lot
            .items
            .iter()
            .find(|item| item.state != State::Lost)?;
        let thumb = match (&self.store, first.thumb) {
            (Some(store), true) => Some(store.thumb(first.id)),
            _ => None,
        };
        let words = if count == 1 {
            tr.get("shelf.holding_one").to_string()
        } else {
            tr.with("shelf.holding_many", &[("n", &count.to_string())])
        };
        Some(Carry {
            files: self
                .lot
                .outgoing()
                .into_iter()
                .map(|item| item.path.clone())
                .collect(),
            count,
            first: match first.kind {
                Kind::File => Sheet::File,
                Kind::Folder => Sheet::Folder,
                Kind::Image => Sheet::Image,
                Kind::Link => Sheet::Link,
                Kind::Text => Sheet::Text,
            },
            thumb,
            movable: self.prefs.finder,
            words,
        })
    }

    /// Tells the core what it holds now, and that its card and menu changed.
    fn tell(&mut self, host: &mut dyn Host) {
        self.picture_first();
        let carry = self.carry(host.tr());
        host.carry(carry);
        host.changed(Part::Cards);
        host.changed(Part::Menu);
        self.told = true;
    }

    /// Looks where each thing is now: an original that moved or was
    /// renamed is followed by its bookmark (made again when stale), one
    /// that is gone, or that the user put in the Trash, is marked so; no
    /// dialog, no disk mounted. True when something newly went missing.
    fn look_again(&mut self) -> bool {
        let mut lost = false;
        for item in &mut self.lot.items {
            if matches!(item.state, State::Arriving { .. }) {
                continue;
            }
            if !item.owned
                && let Some(bytes) = model::unhex(&item.bookmark).filter(|b| !b.is_empty())
                && let Some((path, stale)) = mac::resolve(&bytes)
            {
                if path != item.path {
                    item.name = name_of(&path);
                    item.path = path;
                }
                if stale && let Some(fresh) = mac::bookmark(&item.path) {
                    item.bookmark = model::hex(&fresh);
                }
            }
            // Where it was last known to be, when no bookmark says: the
            // file must be there (a link whose file is gone is not), and
            // not thrown away.
            let there = item.path.exists() && (item.owned || !model::in_trash(&item.path));
            let state = if there { State::Here } else { State::Lost };
            lost |= state == State::Lost && item.state != State::Lost;
            item.state = state;
        }
        lost
    }

    /// What the stall shows of `item`: its small picture when one is kept,
    /// else a drawing of its kind (a page with its extension).
    fn art_of(&self, item: &Item) -> TileArt {
        if let (Some(store), true) = (&self.store, item.thumb) {
            return TileArt::Picture(store.thumb(item.id));
        }
        match item.kind {
            Kind::Folder => TileArt::Folder,
            Kind::Link => TileArt::Link,
            Kind::Text => TileArt::Text,
            Kind::Image | Kind::File => TileArt::Document(
                item.path
                    .extension()
                    .map(|ext| ext.to_string_lossy().to_uppercase())
                    .unwrap_or_default(),
            ),
        }
    }

    /// A small picture of each picture it holds, for the stall and the
    /// creature's arms: the first one first. Made on a thread of its own,
    /// one at a time, each asked once (the file is opened: one the user
    /// gave).
    fn picture_first(&mut self) {
        let Some(store) = &self.store else {
            return;
        };
        if self.picturing {
            return;
        }
        let next = self.lot.items.iter().find(|item| {
            item.kind == Kind::Image
                && item.state == State::Here
                && !item.thumb
                && !self.pictured.contains(&item.id)
        });
        let Some(next) = next else {
            return;
        };
        let (id, path) = (next.id, next.path.clone());
        self.pictured.push(id);
        let light = std::fs::metadata(&path).is_ok_and(|meta| meta.len() <= mac::THUMB_MAX_BYTES);
        if !light || store.make_dir(id).is_err() {
            return;
        }
        let (into, news) = (store.thumb(id), self.news.0.clone());
        let made = std::thread::Builder::new()
            .name("wibble-shelf-picture".into())
            .spawn(move || {
                let made = mac::thumbnail(&path, &into);
                let _ = news.send(News::Thumb { id, made });
            });
        match made {
            Ok(_) => self.picturing = true,
            Err(why) => crate::log::warning!("no thread for a small picture: {why}"),
        }
    }

    /// Takes one dropped thing; `None` when it could not be kept.
    fn take(&mut self, thing: Thing, now: u64) -> Option<Added> {
        match thing {
            Thing::File(path) => {
                let kind = if path.is_dir() {
                    Kind::Folder
                } else if model::is_picture(&path) {
                    Kind::Image
                } else {
                    Kind::File
                };
                let item = Item {
                    id: self.lot.id(),
                    kind,
                    name: name_of(&path),
                    bookmark: mac::bookmark(&path).map_or_else(String::new, |b| model::hex(&b)),
                    path,
                    added: now,
                    ..Item::default()
                };
                Some(self.lot.add(item, now))
            }
            Thing::Promise(promise) => {
                let id = self.lot.id();
                let dir = self.store.as_ref()?.make_dir(id).ok()?;
                let name = promise.names().into_iter().next().unwrap_or_default();
                let item = Item {
                    id,
                    kind: if model::is_picture(Path::new(&name)) {
                        Kind::Image
                    } else {
                        Kind::File
                    },
                    path: dir.join(&name),
                    name,
                    owned: true,
                    added: now,
                    state: State::Arriving { since: now },
                    ..Item::default()
                };
                let added = self.lot.add(item, now);
                let news = self.news.0.clone();
                promise.receive(
                    &dir,
                    Box::new(move |file| {
                        let _ = news.send(News::Arrived { id, file });
                    }),
                );
                Some(added)
            }
            Thing::Link { url, title } => {
                let name = format!("{}.webloc", model::link_name(&url, &title));
                self.own(Kind::Link, &name, model::webloc(&url).as_bytes(), now)
            }
            Thing::Text(text) => {
                let name = format!("{}.txt", model::text_name(&text));
                self.own(Kind::Text, &name, text.as_bytes(), now)
            }
            Thing::Image(png) => self.own(Kind::Image, "Image.png", &png, now),
        }
    }

    /// Keeps `bytes` as a file of its own named `name`.
    fn own(&mut self, kind: Kind, name: &str, bytes: &[u8], now: u64) -> Option<Added> {
        let id = self.lot.id();
        let path = self.store.as_ref()?.write(id, name, bytes).ok()?;
        let item = Item {
            id,
            kind,
            name: name.to_string(),
            path,
            owned: true,
            added: now,
            ..Item::default()
        };
        Some(self.lot.add(item, now))
    }

    /// What the threads brought since the last look: whether what it
    /// holds changed, and how many promised files never came.
    fn hear_news(&mut self, now: u64) -> (bool, usize) {
        let (mut changed, mut failed) = (false, 0);
        while let Ok(news) = self.news.1.try_recv() {
            changed = true;
            match news {
                News::Thumb { id, made } => {
                    self.picturing = false;
                    if made && let Some(item) = self.lot.get_mut(id) {
                        item.thumb = true;
                    }
                }
                News::Arrived { id, file: Ok(file) } => self.arrived(id, file, now),
                News::Arrived { id, file: Err(why) } => {
                    crate::log::warning!("a promised file did not come: {why}");
                    let waiting = self
                        .lot
                        .get_mut(id)
                        .is_some_and(|item| matches!(item.state, State::Arriving { .. }));
                    if waiting {
                        let gone = self.lot.remove(id, now);
                        self.clear(&gone);
                        failed += 1;
                    }
                }
            }
        }
        (changed, failed)
    }

    /// A promised file was written at `file` for the thing `id`. A source
    /// that wrote more files than it named gets a thing for each; a file
    /// that comes after its promise was given up is taken all the same.
    fn arrived(&mut self, id: u64, file: PathBuf, now: u64) {
        let picture = model::is_picture(&file);
        let waiting = self
            .lot
            .get_mut(id)
            .filter(|item| matches!(item.state, State::Arriving { .. }));
        if let Some(item) = waiting {
            item.name = name_of(&file);
            item.path = file;
            item.state = State::Here;
            if picture {
                item.kind = Kind::Image;
            }
            return;
        }
        let kind = if picture { Kind::Image } else { Kind::File };
        let own = |id: u64, path: PathBuf| Item {
            id,
            kind,
            name: name_of(&path),
            path,
            owned: true,
            added: now,
            ..Item::default()
        };
        if let Some(at) = self.given_up.iter().position(|given_up| *given_up == id) {
            // Given up, and here it is: held again, where it was written.
            self.given_up.remove(at);
            self.lot.add(own(id, file), now);
            return;
        }
        let Some(store) = &self.store else {
            return;
        };
        if self.lot.get_mut(id).is_none() {
            // Let go while it was coming: it is not wanted any more.
            let dir = store.item_dir(id);
            if file.parent() == Some(dir.as_path()) {
                let _ = std::fs::remove_dir_all(dir);
            }
            return;
        }
        // One more file of the same promise: it moves to a folder of its own.
        let more = self.lot.id();
        let Ok(dir) = store.make_dir(more) else {
            return;
        };
        let path = dir.join(name_of(&file));
        if std::fs::rename(&file, &path).is_err() {
            let _ = std::fs::remove_dir(dir);
            return;
        }
        self.lot.add(own(more, path), now);
    }

    fn outgoing(&self) -> Vec<PathBuf> {
        self.lot
            .outgoing()
            .into_iter()
            .map(|item| item.path.clone())
            .collect()
    }
}

impl Default for Shelf {
    fn default() -> Self {
        Self::new()
    }
}

/// A path's last component, as shown.
fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

impl Module for Shelf {
    fn id(&self) -> &'static str {
        "shelf"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("shelf.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<ShelfPrefs>();
        self.prefs = prefs;
        self.prefs.let_go = self.prefs.let_go.min(LET_GO_AFTER.len() - 1);
        if let Some(why) = why {
            let text = host.tr().with("shelf.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
        self.store = self.root().map(|root| Store::new(root, self.hands.trash));
        let mut readable = true;
        match &self.store {
            Some(store) if self.prefs.keep => match store.load() {
                Saved::Lot(lot) => self.lot = lot,
                Saved::None => {}
                Saved::Unreadable => readable = false,
            },
            Some(store) => store.forget(),
            None => {}
        }
        // A promise that was still on its way when Wibble stopped never
        // came: it is not held (its folder is swept below).
        self.lot
            .items
            .retain(|item| !item.owned || (!item.name.is_empty() && item.path.is_file()));
        // After a restart nothing of an original is opened: it is only
        // looked for where its bookmark says.
        self.look_again();
        if let Some(store) = &self.store
            && readable
        {
            // What no list names any more: a promise cut short, a crash.
            // Never when the list did not read: its folders are all
            // there is left of it.
            store.sweep(&self.lot);
        }
        self.tell(host);
    }

    fn poll(&mut self, host: &mut dyn Host, now: Instant) {
        let clock = self.now();
        let (mut changed, mut never_came) = self.hear_news(clock);
        let due = self
            .tended
            .is_none_or(|last| now.saturating_duration_since(last) >= TEND_EVERY);
        if due {
            self.tended = Some(now);
            let (gone, went) = self.lot.tend(clock, LET_GO_AFTER[self.prefs.let_go]);
            self.clear(&gone);
            never_came += gone.given_up.len();
            self.given_up
                .extend(gone.given_up.iter().map(|item| item.id));
            changed |= went;
            if self.prefs.on && self.lot.remind(clock) {
                let count = self.files(self.lot.count(), host.tr());
                let text = host.tr().with("shelf.remark_still", &[("count", &count)]);
                host.remark(Remark::new(text));
                self.save_lot();
            }
        }
        if never_came > 0 && self.prefs.on {
            // Said, not only counted down: a file it showed never came.
            let text = host.tr().get("shelf.remark_never_came").to_string();
            host.remark(Remark::new(text));
        }
        // The list opens: where things are is looked at again.
        let open = host.panel_open();
        if open && !self.panel_was_open {
            if self.look_again() {
                host.gesture(Gesture::Curious);
            }
            changed = true;
        }
        self.panel_was_open = open;
        if changed || !self.told {
            self.save_lot();
            self.tell(host);
        }
    }

    fn catcher(&self) -> Option<Catcher> {
        self.prefs.on.then_some(Catcher {
            text: self.prefs.text,
        })
    }

    fn caught(&mut self, dropped: Dropped, host: &mut dyn Host) {
        if !self.prefs.on {
            return;
        }
        let now = self.now();
        let mut new = 0;
        let mut already = 0;
        for thing in dropped.things {
            match self.take(thing, now) {
                Some(Added::New(_)) => new += 1,
                Some(Added::Already) => already += 1,
                None => {}
            }
        }
        // What is new, the creature catches (the core plays it once told
        // what it now holds).
        if new == 0 && already > 0 {
            // It has them already: a look, nothing added.
            host.gesture(Gesture::Curious);
        }
        self.save_lot();
        self.tell(host);
    }

    fn gave(&mut self, given: Given, host: &mut dyn Host) {
        let now = self.now();
        if given.taken && !given.keep && !self.prefs.keep_given {
            let gone = self.lot.take_out(&given.files, now);
            self.clear(&gone);
        }
        // A destination may have moved a file: it is looked for again.
        self.look_again();
        self.save_lot();
        self.tell(host);
    }

    fn carry_tapped(&mut self, host: &mut dyn Host) {
        if self.look_again() {
            host.gesture(Gesture::Curious);
        }
        self.tell(host);
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        let now = self.now();
        match (input.key.id, input.value) {
            ("on", Value::Set(on)) if on != self.prefs.on => self.prefs.on = on,
            ("text", Value::Set(on)) if on != self.prefs.text => self.prefs.text = on,
            ("keep", Value::Set(on)) if on != self.prefs.keep => self.prefs.keep = on,
            ("keep_given", Value::Set(on)) if on != self.prefs.keep_given => {
                self.prefs.keep_given = on;
            }
            ("finder", Value::Set(on)) if on != self.prefs.finder => self.prefs.finder = on,
            ("let_go", Value::Pick(i)) if i < LET_GO_AFTER.len() && i != self.prefs.let_go => {
                self.prefs.let_go = i;
            }
            ("reveal", Value::Press) => {
                self.look_again();
                (self.hands.reveal)(&self.outgoing());
                self.tell(host);
                return;
            }
            ("copy", Value::Press) => {
                self.look_again();
                (self.hands.copy)(&self.outgoing());
                self.tell(host);
                return;
            }
            ("show", Value::Press) => {
                let id = u64::from(input.key.item);
                let path = self
                    .lot
                    .items
                    .iter()
                    .find(|item| item.id == id && item.state == State::Here)
                    .map(|item| item.path.clone());
                if let Some(path) = path {
                    (self.hands.reveal)(&[path]);
                }
                return;
            }
            ("copy_one", Value::Press) => {
                self.look_again();
                let id = u64::from(input.key.item);
                let here = |item: &&Item| item.id == id && item.state == State::Here;
                if let Some(item) = self.lot.items.iter().find(here) {
                    (self.hands.copy)(std::slice::from_ref(&item.path));
                }
                self.tell(host);
                return;
            }
            ("remove", Value::Press) => {
                let gone = self.lot.remove(u64::from(input.key.item), now);
                self.clear(&gone);
                self.save_lot();
                self.tell(host);
                return;
            }
            ("drop_all", Value::Press) => {
                let gone = self.lot.let_go(now);
                self.clear(&gone);
                self.save_lot();
                self.tell(host);
                return;
            }
            ("give_back", Value::Press) => {
                if self.lot.give_back(now) > 0 {
                    self.look_again();
                    host.gesture(Gesture::Delighted);
                }
                self.save_lot();
                self.tell(host);
                return;
            }
            _ => return,
        }
        self.save_prefs(host);
        self.save_lot();
        host.changed(Part::Settings);
        self.tell(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let switch =
            |key: ControlKey, title: &'static str, about: &'static str, on: bool| Control::Switch {
                key,
                title: tr.get(title).to_string(),
                on,
                about: Some(tr.with(about, &[])),
            };
        let p = &self.prefs;
        let mut controls = vec![switch(ON, "shelf.on", "shelf.on_about", p.on)];
        if p.on {
            controls.push(switch(TEXT, "shelf.text", "shelf.text_about", p.text));
            controls.push(switch(KEEP, "shelf.keep", "shelf.keep_about", p.keep));
            controls.push(Control::Pick {
                key: LET_GO,
                title: tr.get("shelf.let_go").to_string(),
                options: vec![
                    tr.get("shelf.let_go_never").to_string(),
                    tr.get("shelf.let_go_day").to_string(),
                    tr.get("shelf.let_go_week").to_string(),
                ],
                chosen: Some(p.let_go),
                about: Some(tr.get("shelf.let_go_about").to_string()),
                style: PickStyle::Row(Drawings::None),
            });
            controls.push(switch(
                KEEP_GIVEN,
                "shelf.keep_given",
                "shelf.keep_given_about",
                p.keep_given,
            ));
            controls.push(switch(
                FINDER,
                "shelf.finder",
                "shelf.finder_about",
                p.finder,
            ));
        }
        controls.push(Control::card_link(tr));
        let tile = Tile {
            icon: Icon::Attach,
            shelf: Heading::Tools,
            status: Status::of(p.on, true),
            permission: None,
        };
        vec![
            Section::new(Page::Services, tr.get("shelf.title"), controls)
                .with_main(ON)
                .with_tile(tile),
            Section::new(
                Page::Outgoing,
                tr.get("shelf.privacy_title"),
                vec![Control::Say(tr.with("shelf.privacy", &[]))],
            ),
        ]
    }

    fn menu(&self, tr: &Tr) -> Vec<MenuItem> {
        let item = |key: ControlKey, title: &'static str| MenuItem {
            key,
            title: tr.get(title).to_string(),
            glyph: None,
            kind: MenuKind::Do,
            place: MenuPlace::Tools,
        };
        let mut items = Vec::new();
        // What it holds stays within reach while the module is off.
        if !self.lot.outgoing().is_empty() {
            items.push(item(REVEAL, "shelf.menu_reveal"));
            items.push(item(COPY, "shelf.menu_copy"));
        }
        if !self.lot.items.is_empty() {
            items.push(item(DROP_ALL, "shelf.menu_drop_all"));
        }
        if self.lot.can_give_back(self.now()) {
            items.push(item(GIVE_BACK, "shelf.menu_give_back"));
        }
        items
    }

    fn catalogue(&self, tr: &Tr) -> Vec<CardInfo> {
        vec![CardInfo {
            key: CARD,
            title: tr.get("shelf.card").to_string(),
            about: tr.get("shelf.card_about").to_string(),
            size: crate::module::pocket::Size::ONE,
        }]
    }

    /// The card says how many it holds, never what: the names stay out of
    /// what the conversation's module reads of the others.
    fn cards(&self, tr: &Tr) -> Vec<Card> {
        if !self.prefs.on || self.lot.items.is_empty() {
            return Vec::new();
        }
        let n = |state: fn(&State) -> bool| {
            self.lot
                .items
                .iter()
                .filter(|item| state(&item.state))
                .count()
        };
        let coming = n(|state| matches!(state, State::Arriving { .. }));
        let lost = n(|state| *state == State::Lost);
        let detail = if coming > 0 {
            Some(tr.with("shelf.coming", &[("n", &coming.to_string())]))
        } else if lost > 0 {
            Some(tr.with("shelf.missing", &[("n", &lost.to_string())]))
        } else {
            None
        };
        vec![Card {
            art: Default::default(),
            key: CARD,
            title: tr.get("shelf.card").to_string(),
            reading: self.files(self.lot.count(), tr),
            detail,
            tone: Tone::Calm,
            urgency: 0,
            actions: Vec::new(),
        }]
    }

    fn panel(&self, tr: &Tr) -> Option<Panel> {
        if !self.prefs.on || self.lot.items.is_empty() {
            return None;
        }
        let tiles = self
            .lot
            .items
            .iter()
            .map(|item| {
                let number = u32::try_from(item.id).unwrap_or(u32::MAX);
                let here = item.state == State::Here;
                let detail = match item.state {
                    State::Arriving { .. } => tr.get("shelf.arriving").to_string(),
                    State::Lost => tr.get("shelf.lost").to_string(),
                    State::Here if item.owned => match item.kind {
                        Kind::Link => tr.get("shelf.kind_link").to_string(),
                        Kind::Text => tr.get("shelf.kind_text").to_string(),
                        Kind::Image => tr.get("shelf.kind_image").to_string(),
                        Kind::File | Kind::Folder => tr.get("shelf.kind_other").to_string(),
                    },
                    State::Here => item.folder().map_or_else(String::new, |folder| {
                        tr.with("shelf.in_folder", &[("folder", &folder)])
                    }),
                };
                let mut actions = Vec::new();
                if here {
                    actions.push(
                        CardAction::press(COPY_ONE.item(number), tr.get("shelf.copy_one"))
                            .icon(Icon::Clipboard),
                    );
                }
                actions.push(
                    CardAction::press(REMOVE.item(number), tr.get("shelf.remove"))
                        .icon(Icon::Close),
                );
                StallTile {
                    show: CardAction::press(SHOW.item(number), tr.get("shelf.show")).enabled(here),
                    name: item.name.clone(),
                    detail,
                    art: self.art_of(item),
                    waiting: matches!(item.state, State::Arriving { .. }),
                    lost: item.state == State::Lost,
                    actions,
                }
            })
            .collect();
        let can_go = !self.lot.outgoing().is_empty();
        Some(Panel {
            size: SheetSize::wide(STALL_WIDTH),
            title: tr.get("shelf.title").to_string(),
            blocks: vec![Block::Stall(Stall {
                tiles,
                actions: vec![
                    CardAction::press(REVEAL, tr.get("shelf.reveal")).enabled(can_go),
                    CardAction::press(COPY, tr.get("shelf.copy")).enabled(can_go),
                    CardAction::press(DROP_ALL, tr.get("shelf.drop_all")),
                ],
            })],
            per_card: Vec::new(),
        })
    }

    fn quit(&mut self, _host: &mut dyn Host) {
        if !self.prefs.keep {
            // Nothing is kept: what only existed here goes to the Trash.
            let now = self.now();
            let mut gone = self.lot.let_go(now);
            let (more, _) = self.lot.tend(now + model::BACK_FOR, None);
            gone.trash.extend(more.trash);
            gone.delete.extend(more.delete);
            self.clear(&gone);
        }
        self.save_lot();
    }
}
