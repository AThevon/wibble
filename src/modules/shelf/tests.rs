//! The shelf on temporary files only: a folder of "originals" stands for
//! the user's files, another for the support folder. Nothing of the real
//! Mac is read or written: no real pasteboard but a private one, no real
//! Trash, no Finder.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::model::{self, Added, BACK_FOR, Item, Kind, Lot, PROMISE_FOR, REMIND_AFTER, State};
use super::store::{Saved, Store};
use super::{
    COPY, DROP_ALL, FINDER, GIVE_BACK, Hands, KEEP, KEEP_GIVEN, LET_GO, ON, REMOVE, REVEAL, SHOW,
    Shelf, TEXT, mac,
};
use crate::module::carry::{Arrived, Dropped, Given, Promise, Sheet, Thing};
use crate::module::{Block, Gesture, Module, Panel, TileArt, Value};
use crate::modules::testing::{TestHost, press};

thread_local! {
    /// What the fake Trash took, in this test's thread.
    static TRASHED: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
}

/// Stands for the Trash: the file goes, and is noted.
fn fake_trash(path: &Path) -> bool {
    TRASHED.with(|trashed| trashed.borrow_mut().push(path.to_path_buf()));
    std::fs::remove_file(path).is_ok()
}

fn trashed() -> Vec<PathBuf> {
    TRASHED.with(|trashed| trashed.borrow().clone())
}

/// A test's own folders, gone when it ends: `originals/` for the user's
/// files, `support/` for the app's.
struct Desk {
    root: PathBuf,
    clock: Rc<Cell<u64>>,
    revealed: Rc<RefCell<Vec<Vec<PathBuf>>>>,
    copied: Rc<RefCell<Vec<Vec<PathBuf>>>>,
}

impl Desk {
    fn new(name: &str) -> Desk {
        let root = std::env::temp_dir().join(format!("wibble-shelf-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("originals")).unwrap();
        std::fs::create_dir_all(root.join("support")).unwrap();
        // As macOS names it (`/private/var`), so paths compare.
        let root = root.canonicalize().unwrap();
        Desk {
            root,
            clock: Rc::new(Cell::new(1_000_000)),
            revealed: Rc::default(),
            copied: Rc::default(),
        }
    }

    fn support(&self) -> PathBuf {
        self.root.join("support")
    }

    /// A file of the user's, with `text` in it.
    fn original(&self, name: &str, text: &str) -> PathBuf {
        let path = self.root.join("originals").join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        path
    }

    fn hands(&self) -> Hands {
        let (clock, revealed, copied) = (
            Rc::clone(&self.clock),
            Rc::clone(&self.revealed),
            Rc::clone(&self.copied),
        );
        Hands {
            reveal: Box::new(move |paths| revealed.borrow_mut().push(paths.to_vec())),
            copy: Box::new(move |paths| {
                copied.borrow_mut().push(paths.to_vec());
                true
            }),
            trash: fake_trash,
            clock: Box::new(move || clock.get()),
        }
    }

    /// A shelf started on this desk, as after a launch.
    fn shelf(&self, host: &mut TestHost) -> Shelf {
        let mut shelf = Shelf::with(Some(self.support()), self.hands());
        shelf.start(host);
        shelf
    }

    fn later(&self, seconds: u64) {
        self.clock.set(self.clock.get() + seconds);
    }

    /// Every file under `originals/`, with what it holds: what must never
    /// change behind the user's back.
    fn originals(&self) -> Vec<(PathBuf, Vec<u8>)> {
        fn walk(dir: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
            let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .collect();
            entries.sort();
            for path in entries {
                if path.is_dir() {
                    walk(&path, out);
                } else {
                    let bytes = std::fs::read(&path).unwrap();
                    out.push((path, bytes));
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.root.join("originals"), &mut out);
        out
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn files(paths: &[&PathBuf]) -> Dropped {
    Dropped {
        things: paths
            .iter()
            .map(|path| Thing::File((*path).clone()))
            .collect(),
    }
}

/// One poll, five seconds after the last one of this test.
fn poll(shelf: &mut Shelf, host: &mut TestHost) {
    thread_local! {
        static POLLS: Cell<u64> = const { Cell::new(0) };
    }
    let polls = POLLS.with(|polls| polls.replace(polls.get() + 1)) + 1;
    shelf.poll(host, Instant::now() + Duration::from_secs(5 * polls));
}

/// What the module last said the creature holds.
fn held(host: &TestHost) -> Option<crate::module::Carry> {
    host.carries.last().cloned().flatten()
}

/// How a drag of what it holds now ended.
fn given(host: &TestHost, taken: bool, keep: bool) -> Given {
    Given {
        files: held(host).map(|carry| carry.files).unwrap_or_default(),
        taken,
        keep,
    }
}

fn item(id: u64, path: &str) -> Item {
    Item {
        id,
        name: Path::new(path)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned(),
        path: PathBuf::from(path),
        ..Item::default()
    }
}

fn own(id: u64, path: &str) -> Item {
    Item {
        owned: true,
        ..item(id, path)
    }
}

// The model.

#[test]
fn the_same_file_twice_is_held_once_two_of_the_same_name_both_stay() {
    let mut lot = Lot::default();
    assert_eq!(lot.add(item(1, "/a/report.pdf"), 10), Added::New(1));
    assert_eq!(lot.add(item(2, "/a/report.pdf"), 11), Added::Already);
    assert_eq!(lot.add(item(3, "/b/report.pdf"), 12), Added::New(3));
    assert_eq!(lot.count(), 2);
    assert_eq!(lot.since, 10, "its arms are full since the first");
}

#[test]
fn what_is_gone_is_not_counted_nor_taken_out_what_comes_is_counted() {
    let mut lot = Lot::default();
    lot.add(item(1, "/a/one"), 0);
    lot.add(
        Item {
            state: State::Lost,
            ..item(2, "/a/two")
        },
        0,
    );
    lot.add(
        Item {
            state: State::Arriving { since: 0 },
            ..own(3, "/shelf/3/three")
        },
        0,
    );
    assert_eq!(lot.count(), 2);
    let out: Vec<u64> = lot.outgoing().iter().map(|item| item.id).collect();
    assert_eq!(out, [1]);
}

/// The paths of what `lot` would give to a drag.
fn out(lot: &Lot) -> Vec<PathBuf> {
    lot.outgoing().iter().map(|i| i.path.clone()).collect()
}

#[test]
fn taken_out_it_holds_no_more_and_the_lot_can_come_back_once() {
    let mut lot = Lot::default();
    lot.add(item(1, "/a/one"), 0);
    lot.add(own(2, "/shelf/2/note.txt"), 0);
    let gone = lot.take_out(&out(&lot), 100);
    assert_eq!(gone, model::Gone::default(), "nothing leaves the disk yet");
    assert_eq!(lot.count(), 0);
    assert_eq!(lot.since, 0);
    assert!(lot.can_give_back(200));
    assert_eq!(lot.give_back(200), 2);
    assert_eq!(lot.count(), 2);
    assert!(!lot.can_give_back(200), "one level only");
    assert_eq!(lot.give_back(200), 0);
}

#[test]
fn a_drag_takes_out_only_what_it_carried() {
    // A promise arrives, and a missing file comes back, while the drag
    // of the two others is under way: they were never given.
    let mut lot = Lot::default();
    lot.add(item(1, "/a/one"), 0);
    lot.add(item(2, "/a/two"), 0);
    lot.add(
        Item {
            state: State::Arriving { since: 0 },
            ..own(3, "/shelf/3/attachment.pdf")
        },
        0,
    );
    let dragged = out(&lot);
    assert_eq!(dragged.len(), 2);
    lot.get_mut(3).unwrap().state = State::Here;
    lot.take_out(&dragged, 10);
    assert_eq!(lot.items.iter().map(|i| i.id).collect::<Vec<_>>(), [3]);
    assert_eq!(lot.last.iter().map(|i| i.id).collect::<Vec<_>>(), [1, 2]);
}

#[test]
fn what_it_let_go_goes_to_the_trash_only_once_it_cannot_come_back() {
    let mut lot = Lot::default();
    lot.add(item(1, "/a/one"), 0);
    lot.add(own(2, "/shelf/2/note.txt"), 0);
    assert_eq!(lot.let_go(100), model::Gone::default());
    // A day later the lot can no longer come back: its own file goes to
    // the Trash; the original is only forgotten (its small picture goes).
    let (gone, changed) = lot.tend(100 + BACK_FOR, None);
    assert!(!changed, "what it holds did not change");
    assert_eq!(gone.trash.iter().map(|i| i.id).collect::<Vec<_>>(), [2]);
    assert_eq!(gone.delete.iter().map(|i| i.id).collect::<Vec<_>>(), [1]);
    assert!(!lot.can_give_back(100 + BACK_FOR));
}

#[test]
fn what_a_destination_took_goes_to_the_trash_too_never_deleted() {
    // Preview, a Terminal, an alias: a destination may only have noted
    // where the file was. It is never removed for good behind it.
    let mut lot = Lot::default();
    lot.add(own(1, "/shelf/1/a.txt"), 0);
    lot.take_out(&out(&lot), 10);
    let (gone, _) = lot.tend(10 + BACK_FOR, None);
    assert_eq!(gone.trash.iter().map(|i| i.id).collect::<Vec<_>>(), [1]);
    assert!(gone.delete.is_empty());
}

#[test]
fn things_let_go_one_by_one_all_come_back() {
    let mut lot = Lot::default();
    for id in 1..=5 {
        lot.add(item(id, &format!("/a/{id}")), 0);
    }
    // Four let go to give the fifth alone: none of them is lost.
    for id in 1..=4 {
        assert_eq!(lot.remove(id, 5 + id), model::Gone::default());
    }
    assert_eq!(lot.count(), 1);
    assert_eq!(lot.give_back(20), 4);
    assert_eq!(lot.count(), 5);
    // A thing that is not there changes nothing.
    assert_eq!(lot.remove(99, 21), model::Gone::default());
    // What went too long ago to come back does not join what goes now.
    lot.remove(1, 30);
    let gone = lot.remove(2, 30 + BACK_FOR);
    assert_eq!(gone.delete.iter().map(|i| i.id).collect::<Vec<_>>(), [1]);
    assert_eq!(lot.last.iter().map(|i| i.id).collect::<Vec<_>>(), [2]);
}

#[test]
fn past_two_hundred_the_oldest_can_no_longer_come_back() {
    let mut lot = Lot::default();
    for id in 0..model::BACK_MOST as u64 + 3 {
        lot.add(own(id, &format!("/shelf/{id}/f")), 0);
    }
    let gone = lot.let_go(10);
    assert_eq!(lot.last.len(), model::BACK_MOST);
    assert_eq!(
        gone.trash.iter().map(|i| i.id).collect::<Vec<_>>(),
        [0, 1, 2]
    );
}

#[test]
fn a_promise_is_waited_for_ten_minutes_and_its_folder_left_alone() {
    let mut lot = Lot::default();
    lot.add(
        Item {
            state: State::Arriving { since: 100 },
            ..own(1, "/shelf/1/film.mov")
        },
        100,
    );
    // A film from iCloud takes minutes.
    let (gone, changed) = lot.tend(100 + PROMISE_FOR - 1, None);
    assert!(PROMISE_FOR >= 600 && !changed && gone == model::Gone::default());
    let (gone, changed) = lot.tend(100 + PROMISE_FOR, None);
    assert!(changed);
    // Given up, but nothing is removed under a source still writing.
    assert_eq!(gone.given_up.iter().map(|i| i.id).collect::<Vec<_>>(), [1]);
    assert!(gone.delete.is_empty() && gone.trash.is_empty());
    assert_eq!(lot.count(), 0);
}

#[test]
fn a_file_in_a_trash_is_known_by_its_path() {
    assert!(model::in_trash(Path::new("/Users/me/.Trash/report.pdf")));
    assert!(model::in_trash(Path::new(
        "/Volumes/Disk/.Trashes/501/a/b.txt"
    )));
    assert!(!model::in_trash(Path::new("/Users/me/Trash/report.pdf")));
    assert!(!model::in_trash(Path::new("/Users/me/Desktop/.Trash.txt")));
}

#[test]
fn it_lets_go_on_its_own_only_when_asked_to() {
    let old = Item {
        added: 0,
        ..item(1, "/a/old")
    };
    let new = Item {
        added: 90_000,
        ..item(2, "/a/new")
    };
    let mut lot = Lot::default();
    lot.add(old, 0);
    lot.add(new, 90_000);
    // Never, by default: a year changes nothing.
    let (_, changed) = lot.tend(365 * 86_400, None);
    assert!(!changed);
    assert_eq!(lot.count(), 2);
    // After a day: only what is older goes, and it can come back.
    let (_, changed) = lot.tend(100_000, Some(86_400));
    assert!(changed);
    assert_eq!(lot.items.iter().map(|i| i.id).collect::<Vec<_>>(), [2]);
    assert!(lot.can_give_back(100_001));
}

#[test]
fn it_says_its_arms_are_still_full_once_after_a_day() {
    let mut lot = Lot::default();
    assert!(!lot.remind(REMIND_AFTER * 2), "nothing held");
    lot.add(item(1, "/a/one"), 1000);
    assert!(!lot.remind(1000 + REMIND_AFTER - 1));
    assert!(lot.remind(1000 + REMIND_AFTER));
    assert!(!lot.remind(1000 + 3 * REMIND_AFTER), "once");
    // Emptied then full again: a new day counts.
    lot.let_go(2000 + REMIND_AFTER);
    lot.add(item(2, "/a/two"), 500_000);
    assert!(lot.remind(500_000 + REMIND_AFTER));
}

#[test]
fn text_and_links_get_a_file_name_a_disk_takes() {
    assert_eq!(
        model::text_name("  Call the bank\nbefore noon "),
        "Call the bank before noon"
    );
    assert_eq!(model::text_name("a/b:c"), "a b c");
    assert_eq!(model::text_name("   "), "Text");
    assert_eq!(
        model::text_name("one two three four five six seven eight"),
        "one two three four five six"
    );
    assert!(model::text_name(&"long ".repeat(30)).chars().count() <= 40);
    assert_eq!(
        model::link_name("https://example.org/a/b?c", ""),
        "example.org"
    );
    assert_eq!(
        model::link_name("https://example.org", "An example"),
        "An example"
    );
    assert_eq!(model::link_name("", ""), "Link");
    let webloc = model::webloc("https://example.org/?a=1&b=<2>");
    assert!(webloc.contains("<string>https://example.org/?a=1&amp;b=&lt;2&gt;</string>"));
}

#[test]
fn a_bookmark_is_kept_as_hex_and_read_back() {
    let bytes = [0u8, 1, 15, 16, 255];
    assert_eq!(model::hex(&bytes), "00010f10ff");
    assert_eq!(model::unhex("00010f10ff").as_deref(), Some(&bytes[..]));
    assert_eq!(model::unhex("0"), None);
    assert_eq!(model::unhex("zz"), None);
    assert_eq!(model::unhex(""), Some(Vec::new()));
}

#[test]
fn a_picture_is_known_by_its_extension() {
    assert!(model::is_picture(Path::new("/a/Photo.JPG")));
    assert!(model::is_picture(Path::new("shot.png")));
    assert!(!model::is_picture(Path::new("/a/report.pdf")));
    assert!(!model::is_picture(Path::new("/a/png")));
}

// The store.

#[test]
fn the_list_is_saved_and_read_back_everything_there_again() {
    let desk = Desk::new("store-roundtrip");
    let store = Store::new(desk.support(), fake_trash);
    assert_eq!(store.load(), Saved::None, "no file yet");
    let mut lot = Lot::default();
    let id = lot.id();
    lot.add(
        Item {
            bookmark: "0a0b".into(),
            kind: Kind::Folder,
            added: 42,
            thumb: true,
            state: State::Lost,
            ..item(id, "/a/Projects")
        },
        42,
    );
    lot.last = vec![item(9, "/a/gone")];
    store.save(&lot).unwrap();
    let Saved::Lot(read) = store.load() else {
        panic!("it reads");
    };
    assert_eq!(read.items.len(), 1);
    let back = &read.items[0];
    assert_eq!((back.id, back.kind, back.added), (id, Kind::Folder, 42));
    assert_eq!(back.bookmark, "0a0b");
    assert!(back.thumb);
    // Where it stands is looked at again after a launch, not saved; what
    // could come back is, so a restart loses none of it.
    assert_eq!(back.state, State::Here);
    assert_eq!(read.last.iter().map(|i| i.id).collect::<Vec<_>>(), [9]);
    assert_eq!((read.next, read.since), (lot.next, 42));
    store.forget();
    assert_eq!(store.load(), Saved::None);
}

#[test]
fn a_list_that_does_not_read_is_put_aside_never_written_over() {
    let desk = Desk::new("store-unreadable");
    let store = Store::new(desk.support(), fake_trash);
    let file = desk.support().join("shelf.json");
    // Cut short by a power cut.
    std::fs::write(&file, "{\"items\": [{\"id\": 1, \"na").unwrap();
    assert_eq!(store.load(), Saved::Unreadable);
    assert!(!file.exists());
    let aside = desk.support().join("shelf.unreadable.json");
    assert!(
        std::fs::read_to_string(aside)
            .unwrap()
            .starts_with("{\"items\"")
    );
    // A kind a later Wibble wrote is held as a file: the list still reads.
    std::fs::write(
        &file,
        r#"{"items": [{"id": 1, "kind": "hologram", "name": "x", "path": "/a/x"}], "next": 1}"#,
    )
    .unwrap();
    let Saved::Lot(read) = store.load() else {
        panic!("it reads");
    };
    assert_eq!(read.items[0].kind, Kind::File);
}

#[test]
fn the_sweep_removes_only_numbered_folders_no_list_names() {
    let desk = Desk::new("store-sweep");
    let store = Store::new(desk.support(), fake_trash);
    store.write(1, "kept.txt", b"kept").unwrap();
    store.write(2, "orphan.txt", b"orphan").unwrap();
    store.write(3, "can-come-back.txt", b"back").unwrap();
    std::fs::create_dir_all(store.dir().join("notes")).unwrap();
    std::fs::write(store.dir().join("readme"), "x").unwrap();
    let mut lot = Lot::default();
    lot.items.push(own(1, "x"));
    lot.last.push(own(3, "y"));
    std::fs::write(store.thumb(2), b"png").unwrap();
    store.sweep(&lot);
    assert!(store.item_dir(1).exists());
    assert!(!store.item_dir(2).exists());
    // What was in the orphan went to the Trash, but for its small picture.
    assert_eq!(trashed(), vec![store.item_dir(2).join("orphan.txt")]);
    assert!(store.item_dir(3).exists());
    assert!(store.dir().join("notes").exists(), "not a numbered folder");
    assert!(store.dir().join("readme").exists(), "not a folder");
}

#[test]
fn clearing_never_touches_a_file_outside_its_own_folder() {
    let desk = Desk::new("store-clear");
    let store = Store::new(desk.support(), fake_trash);
    let original = desk.original("report.pdf", "the user's");
    let mine = store.write(4, "note.txt", b"mine").unwrap();
    store.make_dir(5).unwrap();
    std::fs::write(store.thumb(5), b"png").unwrap();
    let gone = model::Gone {
        trash: vec![
            Item {
                path: mine.clone(),
                ..own(4, "x")
            },
            // A list gone wrong, saying an original is the shelf's own.
            Item {
                id: 6,
                owned: true,
                path: original.clone(),
                ..Item::default()
            },
        ],
        delete: vec![Item {
            id: 5,
            path: original.clone(),
            ..Item::default()
        }],
        given_up: Vec::new(),
    };
    store.clear(&gone);
    assert_eq!(
        trashed(),
        vec![mine.clone()],
        "only its own file is trashed"
    );
    assert!(!mine.exists() && !store.item_dir(4).exists());
    assert!(!store.item_dir(5).exists(), "the small picture went");
    assert_eq!(std::fs::read_to_string(&original).unwrap(), "the user's");
}

// macOS: bookmarks, a private pasteboard, a small picture.

#[test]
fn a_bookmark_follows_a_rename_and_a_move_and_says_when_the_file_is_gone() {
    let desk = Desk::new("bookmark");
    let first = desk.original("a file.txt", "hello");
    let mark = mac::bookmark(&first).expect("a bookmark");
    let (found, _) = mac::resolve(&mark).expect("resolves where it is");
    assert_eq!(found.canonicalize().unwrap(), first.canonicalize().unwrap());
    let moved = desk.root.join("originals/sub/renamed.txt");
    std::fs::create_dir_all(moved.parent().unwrap()).unwrap();
    std::fs::rename(&first, &moved).unwrap();
    let (found, _) = mac::resolve(&mark).expect("resolves after a rename and a move");
    assert_eq!(found.canonicalize().unwrap(), moved.canonicalize().unwrap());
    std::fs::remove_file(&moved).unwrap();
    assert_eq!(mac::resolve(&mark), None, "gone, and no dialog");
    assert_eq!(mac::resolve(b"not a bookmark"), None);
}

#[test]
fn files_copied_to_a_pasteboard_are_files_another_app_can_paste() {
    let desk = Desk::new("copy");
    let (a, b) = (desk.original("a.txt", "a"), desk.original("b.png", "b"));
    // A pasteboard of the test's own, never the general one.
    let board = objc2_app_kit::NSPasteboard::pasteboardWithUniqueName();
    assert!(mac::copy_files(&board, &[a.clone(), b.clone()]));
    assert_eq!(board.pasteboardItems().map_or(0, |items| items.len()), 2);
    let types: Vec<String> = board
        .types()
        .map(|types| types.iter().map(|t| t.to_string()).collect())
        .unwrap_or_default();
    assert!(types.iter().any(|t| t == "public.file-url"), "{types:?}");
    assert!(!mac::copy_files(&board, &[]), "nothing to copy");
    // SAFETY: `releaseGlobally` takes nothing and returns nothing.
    let _: () = unsafe { objc2::msg_send![&*board, releaseGlobally] };
}

/// A PNG `wide` by `high`, plain orange.
fn png(wide: u32, high: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, wide, high);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer
            .write_image_data(&[0xE8, 0x7A, 0x3C, 0xFF].repeat((wide * high) as usize))
            .unwrap();
    }
    bytes
}

fn png_size(path: &Path) -> (u32, u32) {
    let decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap()));
    let reader = decoder.read_info().unwrap();
    (reader.info().width, reader.info().height)
}

#[test]
fn a_small_picture_is_made_of_a_picture_and_of_nothing_else() {
    let desk = Desk::new("thumb");
    let picture = desk.original("wide.png", "");
    std::fs::write(&picture, png(600, 300)).unwrap();
    let into = desk.support().join("thumb.png");
    assert!(mac::thumbnail(&picture, &into));
    let (wide, high) = png_size(&into);
    assert!(wide <= 256 && high <= 256, "{wide} x {high}");
    assert_eq!(wide, 2 * high, "its shape is kept");
    let text = desk.original("notes.txt", "not a picture");
    assert!(!mac::thumbnail(&text, &desk.support().join("none.png")));
}

// The module.

#[test]
fn files_dropped_on_it_are_held_by_reference_with_their_number() {
    let desk = Desk::new("drop");
    let (a, b) = (desk.original("a.txt", "A"), desk.original("b.pdf", "B"));
    let before = desk.originals();
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    assert_eq!(held(&host), None, "nothing held at first");
    assert_eq!(shelf.catcher().map(|c| c.text), Some(true));
    shelf.caught(files(&[&a, &b]), &mut host);
    let carry = held(&host).expect("it holds them");
    assert_eq!(carry.count, 2);
    assert_eq!(carry.files, vec![a.clone(), b.clone()]);
    assert_eq!(carry.first, Sheet::File);
    assert!(!carry.movable, "a copy by default");
    assert_eq!(carry.words, "Holding 2 files.");
    assert_eq!(
        host.gestures,
        vec![],
        "the catch is the creature's own act, played by the core"
    );
    // Nothing was copied: only the list is written, under its own folder.
    assert!(desk.support().join("shelf.json").exists());
    assert!(!desk.support().join("shelf").exists());
    assert_eq!(desk.originals(), before);
    // Its card says how many.
    let cards = shelf.cards(&host.tr);
    assert_eq!(cards.len(), 1);
    assert_eq!(
        (cards[0].title.as_str(), cards[0].reading.as_str()),
        ("In its arms", "2 files")
    );
}

#[test]
fn dropping_what_it_holds_again_adds_nothing() {
    let desk = Desk::new("again");
    let a = desk.original("a.txt", "A");
    let other = desk.original("elsewhere/a.txt", "another A");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&a]), &mut host);
    shelf.caught(files(&[&a]), &mut host);
    assert_eq!(held(&host).unwrap().count, 1);
    assert_eq!(host.gestures, vec![Gesture::Curious]);
    // The same name from another folder is another file.
    shelf.caught(files(&[&other]), &mut host);
    assert_eq!(held(&host).unwrap().count, 2);
}

#[test]
fn a_folder_is_one_thing_and_is_never_walked() {
    let desk = Desk::new("folder");
    desk.original("Projects/one.txt", "1");
    desk.original("Projects/two.txt", "2");
    let folder = desk.root.join("originals/Projects");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&folder]), &mut host);
    let carry = held(&host).unwrap();
    assert_eq!((carry.count, carry.first), (1, Sheet::Folder));
    assert_eq!(carry.files, vec![folder]);
}

#[test]
fn it_still_holds_them_after_a_restart() {
    let desk = Desk::new("restart");
    let (a, b) = (desk.original("a.txt", "A"), desk.original("b.txt", "B"));
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&a, &b]), &mut host);
    shelf.quit(&mut host);
    drop(shelf);
    let mut again = TestHost::new("shelf");
    again.prefs = host.prefs;
    let shelf = desk.shelf(&mut again);
    let carry = held(&again).expect("still held");
    assert_eq!(carry.count, 2);
    assert_eq!(
        carry
            .files
            .iter()
            .map(|path| path.canonicalize().unwrap())
            .collect::<Vec<_>>(),
        vec![a.canonicalize().unwrap(), b.canonicalize().unwrap()]
    );
    assert_eq!(shelf.cards(&again.tr)[0].reading, "2 files");
}

#[test]
fn asked_not_to_keep_them_it_lets_everything_go_when_wibble_quits() {
    let desk = Desk::new("no-keep");
    let a = desk.original("a.txt", "A");
    let before = desk.originals();
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    press(&mut shelf, &mut host, KEEP, Value::Set(false));
    shelf.caught(files(&[&a]), &mut host);
    shelf.caught(
        Dropped {
            things: vec![Thing::Text("a few words to keep".into())],
        },
        &mut host,
    );
    assert_eq!(held(&host).unwrap().count, 2);
    assert!(!desk.support().join("shelf.json").exists(), "never saved");
    shelf.quit(&mut host);
    // What only existed here went to the Trash; the original is untouched.
    let gone = trashed();
    assert_eq!(gone.len(), 1);
    assert!(gone[0].ends_with("a few words to keep.txt"));
    assert_eq!(desk.originals(), before);
    let mut again = TestHost::new("shelf");
    again.prefs = host.prefs;
    desk.shelf(&mut again);
    assert_eq!(held(&again), None);
}

#[test]
fn a_renamed_or_moved_original_is_followed_a_deleted_one_is_said_missing() {
    let desk = Desk::new("follow");
    let (a, b) = (desk.original("a.txt", "A"), desk.original("b.txt", "B"));
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&a, &b]), &mut host);
    let moved = desk.root.join("originals/deep/renamed.txt");
    std::fs::create_dir_all(moved.parent().unwrap()).unwrap();
    std::fs::rename(&a, &moved).unwrap();
    std::fs::remove_file(&b).unwrap();
    // The list opens: where things are is looked at again.
    host.gestures.clear();
    host.panel_open = true;
    poll(&mut shelf, &mut host);
    let carry = held(&host).unwrap();
    assert_eq!(carry.count, 1, "the missing one is not counted");
    assert_eq!(carry.files.len(), 1, "nor dragged out");
    assert_eq!(
        carry.files[0].canonicalize().unwrap(),
        moved.canonicalize().unwrap()
    );
    assert_eq!(host.gestures, vec![Gesture::Curious], "it notices, once");
    let panel = shelf.panel(&host.tr).expect("its panel");
    let Block::Stall(stall) = &panel.blocks[0] else {
        panic!("{:?}", panel.blocks[0]);
    };
    assert_eq!(stall.tiles[0].name, "renamed.txt");
    assert_eq!(stall.tiles[0].detail, "In deep");
    assert_eq!(stall.tiles[1].detail, "Missing");
    assert!(stall.tiles[1].lost);
    assert!(!stall.tiles[1].show.enabled, "nothing to show");
    assert_eq!(stall.tiles[1].actions.len(), 1, "only let go of");
    assert_eq!(
        shelf.cards(&host.tr)[0].detail.as_deref(),
        Some("Missing: 1")
    );
    // Looked at again, nothing new: no second look.
    host.panel_open = false;
    poll(&mut shelf, &mut host);
    host.panel_open = true;
    poll(&mut shelf, &mut host);
    assert_eq!(host.gestures, vec![Gesture::Curious]);
}

#[test]
fn taken_out_it_lets_go_and_the_originals_stay_where_they_are() {
    let desk = Desk::new("give");
    let (a, b) = (desk.original("a.txt", "A"), desk.original("b.txt", "B"));
    let before = desk.originals();
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&a, &b]), &mut host);
    shelf.gave(given(&host, true, false), &mut host);
    assert_eq!(held(&host), None);
    assert!(shelf.cards(&host.tr).is_empty(), "no card with empty arms");
    assert_eq!(desk.originals(), before);
    // "Take back what it let go" is offered, and brings them back.
    let menu: Vec<String> = shelf.menu(&host.tr).into_iter().map(|i| i.title).collect();
    assert_eq!(menu, ["Take back what it let go"]);
    press(&mut shelf, &mut host, GIVE_BACK, Value::Press);
    assert_eq!(held(&host).unwrap().count, 2);
}

#[test]
fn a_cancelled_drag_changes_nothing_but_the_core_is_told_again() {
    let desk = Desk::new("cancel");
    let a = desk.original("a.txt", "A");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&a]), &mut host);
    let told = host.carries.len();
    shelf.gave(given(&host, false, false), &mut host);
    assert_eq!(held(&host).unwrap().count, 1);
    assert_eq!(host.carries.len(), told + 1, "the window waits for it");
}

#[test]
fn with_option_held_or_the_setting_it_keeps_what_it_gave() {
    let desk = Desk::new("keep-given");
    let a = desk.original("a.txt", "A");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&a]), &mut host);
    shelf.gave(given(&host, true, true), &mut host);
    assert_eq!(held(&host).unwrap().count, 1, "Option keeps it once");
    press(&mut shelf, &mut host, KEEP_GIVEN, Value::Set(true));
    shelf.gave(given(&host, true, false), &mut host);
    assert_eq!(held(&host).unwrap().count, 1, "the setting keeps it always");
}

#[test]
fn it_only_ever_copies_unless_asked_to_move_as_the_finder() {
    let desk = Desk::new("finder");
    let a = desk.original("a.txt", "A");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&a]), &mut host);
    assert!(!held(&host).unwrap().movable);
    press(&mut shelf, &mut host, FINDER, Value::Set(true));
    assert!(held(&host).unwrap().movable);
}

#[test]
fn text_a_link_and_a_picture_become_files_of_its_own() {
    let desk = Desk::new("own");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(
        Dropped {
            things: vec![
                Thing::Text("Water the basil\ntomorrow".into()),
                Thing::Link {
                    url: "https://example.org/page".into(),
                    title: String::new(),
                },
                Thing::Image(png(8, 8)),
            ],
        },
        &mut host,
    );
    let carry = held(&host).unwrap();
    assert_eq!((carry.count, carry.first), (3, Sheet::Text));
    let names: Vec<String> = carry
        .files
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names,
        [
            "Water the basil tomorrow.txt",
            "example.org.webloc",
            "Image.png"
        ]
    );
    for path in &carry.files {
        assert!(path.starts_with(desk.support().join("shelf")), "{path:?}");
        assert!(path.exists());
    }
    assert_eq!(
        std::fs::read_to_string(&carry.files[0]).unwrap(),
        "Water the basil\ntomorrow"
    );
    assert!(
        std::fs::read_to_string(&carry.files[1])
            .unwrap()
            .contains("<string>https://example.org/page</string>")
    );
    // The same text twice is two notes: only an original is held once.
    shelf.caught(
        Dropped {
            things: vec![Thing::Text("Water the basil\ntomorrow".into())],
        },
        &mut host,
    );
    assert_eq!(held(&host).unwrap().count, 4);
}

#[test]
fn turned_off_for_text_the_window_is_told_not_to_take_any() {
    let desk = Desk::new("no-text");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    press(&mut shelf, &mut host, TEXT, Value::Set(false));
    assert_eq!(shelf.catcher().map(|c| c.text), Some(false));
}

#[test]
fn everything_let_go_trashes_what_was_only_here_once_it_cannot_come_back() {
    let desk = Desk::new("drop-all");
    let a = desk.original("a.txt", "A");
    let before = desk.originals();
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&a]), &mut host);
    shelf.caught(
        Dropped {
            things: vec![Thing::Text("a note".into())],
        },
        &mut host,
    );
    let note = held(&host).unwrap().files[1].clone();
    press(&mut shelf, &mut host, DROP_ALL, Value::Press);
    assert_eq!(held(&host), None);
    assert!(note.exists(), "it can still come back");
    assert!(trashed().is_empty());
    // A day later it no longer can: to the Trash, never deleted.
    desk.later(BACK_FOR);
    poll(&mut shelf, &mut host);
    assert_eq!(trashed(), vec![note.clone()]);
    assert!(!note.parent().unwrap().exists());
    assert_eq!(desk.originals(), before);
}

#[test]
fn one_thing_is_shown_or_let_go_from_its_row() {
    let desk = Desk::new("rows");
    let (a, b) = (desk.original("a.txt", "A"), desk.original("b.txt", "B"));
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&a, &b]), &mut host);
    let panel = shelf.panel(&host.tr).unwrap();
    let Block::Stall(stall) = &panel.blocks[0] else {
        panic!("{:?}", panel.blocks[0]);
    };
    let tiles = &stall.tiles;
    assert_eq!(tiles.len(), 2);
    assert_eq!(tiles[0].name, "a.txt");
    assert_eq!(tiles[0].detail, "In originals");
    assert_eq!(tiles[0].art, TileArt::Document("TXT".to_string()));
    assert_eq!(tiles[0].show.title, "Show");
    let titles: Vec<&str> = tiles[0].actions.iter().map(|b| b.title.as_str()).collect();
    assert_eq!(titles, ["Copy", "Let go"]);
    let (show, remove) = (tiles[1].show.key, tiles[0].actions[1].key);
    assert_eq!((show.id, remove.id), (SHOW.id, REMOVE.id));
    press(&mut shelf, &mut host, show, Value::Press);
    assert_eq!(*desk.revealed.borrow(), vec![vec![b.clone()]]);
    // One file alone, for Cmd+V where it goes: the others stay held.
    let copy = tiles[0].actions[0].key;
    press(&mut shelf, &mut host, copy, Value::Press);
    assert_eq!(*desk.copied.borrow(), vec![vec![a.clone()]]);
    assert_eq!(held(&host).unwrap().count, 2);
    desk.copied.borrow_mut().clear();
    press(&mut shelf, &mut host, remove, Value::Press);
    assert_eq!(held(&host).unwrap().files, vec![b.clone()]);
    // The whole lot, from the panel's buttons or the menu.
    press(&mut shelf, &mut host, REVEAL, Value::Press);
    press(&mut shelf, &mut host, COPY, Value::Press);
    assert_eq!(desk.revealed.borrow().last().unwrap(), &vec![b.clone()]);
    assert_eq!(*desk.copied.borrow(), vec![vec![b]]);
    let Block::Stall(stall) = &shelf.panel(&host.tr).unwrap().blocks[0] else {
        panic!("no stall");
    };
    let titles: Vec<&str> = stall.actions.iter().map(|b| b.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Show in the Finder", "Copy the files", "Let everything go"]
    );
}

/// A source that writes what it promised as soon as asked, or never.
struct Promised {
    name: &'static str,
    writes: bool,
}

impl Promise for Promised {
    fn names(&self) -> Vec<String> {
        vec![self.name.to_string()]
    }

    fn receive(self: Box<Self>, into: &Path, arrived: Arrived) {
        if self.writes {
            let path = into.join(self.name);
            std::fs::write(&path, "promised").unwrap();
            arrived(Ok(path));
        }
    }
}

#[test]
fn a_promised_file_is_counted_at_once_and_goes_out_once_it_came() {
    let desk = Desk::new("promise");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    let promise = Promised {
        name: "Invoice.pdf",
        writes: true,
    };
    shelf.caught(
        Dropped {
            things: vec![Thing::Promise(Box::new(promise))],
        },
        &mut host,
    );
    let carry = held(&host).unwrap();
    assert_eq!(carry.count, 1, "counted while on its way");
    assert!(carry.files.is_empty(), "not dragged out before it came");
    assert_eq!(
        shelf.cards(&host.tr)[0].detail.as_deref(),
        Some("On the way: 1")
    );
    poll(&mut shelf, &mut host);
    let carry = held(&host).unwrap();
    assert_eq!(carry.files.len(), 1);
    assert!(carry.files[0].ends_with("Invoice.pdf"));
    assert!(carry.files[0].starts_with(desk.support().join("shelf")));
    assert_eq!(shelf.cards(&host.tr)[0].detail, None);
}

/// A source that keeps what it was asked, to answer later.
struct Slow {
    asked: Rc<RefCell<Option<(PathBuf, Arrived)>>>,
}

impl Promise for Slow {
    fn names(&self) -> Vec<String> {
        vec!["Film.mov".to_string()]
    }

    fn receive(self: Box<Self>, into: &Path, arrived: Arrived) {
        *self.asked.borrow_mut() = Some((into.to_path_buf(), arrived));
    }
}

#[test]
fn a_promise_given_up_is_said_its_folder_left_and_a_late_file_is_taken_all_the_same() {
    let desk = Desk::new("promise-late");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    let asked = Rc::new(RefCell::new(None));
    let promise = Slow {
        asked: Rc::clone(&asked),
    };
    shelf.caught(
        Dropped {
            things: vec![Thing::Promise(Box::new(promise))],
        },
        &mut host,
    );
    assert_eq!(held(&host).unwrap().count, 1);
    let folder = desk.support().join("shelf/1");
    assert!(folder.exists());
    // Half a minute is nothing for a film from iCloud.
    desk.later(60);
    poll(&mut shelf, &mut host);
    assert_eq!(held(&host).unwrap().count, 1);
    desk.later(PROMISE_FOR);
    poll(&mut shelf, &mut host);
    assert_eq!(held(&host), None);
    assert_eq!(host.remarks.len(), 1, "it says a file never came");
    assert!(
        folder.exists(),
        "nothing removed under a source that writes"
    );
    // The source ends at last: the file is held, where it was written.
    let (into, arrived) = asked.borrow_mut().take().unwrap();
    let file = into.join("Film.mov");
    std::fs::write(&file, "a long film").unwrap();
    arrived(Ok(file.clone()));
    poll(&mut shelf, &mut host);
    assert_eq!(held(&host).unwrap().files, vec![file.clone()]);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "a long film");
}

#[test]
fn a_promise_its_source_fails_is_let_go_and_said() {
    let desk = Desk::new("promise-failed");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    let asked = Rc::new(RefCell::new(None));
    let promise = Slow {
        asked: Rc::clone(&asked),
    };
    shelf.caught(
        Dropped {
            things: vec![Thing::Promise(Box::new(promise))],
        },
        &mut host,
    );
    let (_, arrived) = asked.borrow_mut().take().unwrap();
    arrived(Err("the download failed".into()));
    poll(&mut shelf, &mut host);
    assert_eq!(held(&host), None);
    assert_eq!(host.remarks.len(), 1);
    assert!(!desk.support().join("shelf/1").exists());
}

#[test]
fn a_promise_still_on_its_way_at_a_restart_is_not_held_as_a_ghost() {
    let desk = Desk::new("promise-restart");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    let asked = Rc::new(RefCell::new(None));
    let promise = Slow {
        asked: Rc::clone(&asked),
    };
    shelf.caught(
        Dropped {
            things: vec![Thing::Promise(Box::new(promise))],
        },
        &mut host,
    );
    shelf.quit(&mut host);
    let mut again = TestHost::new("shelf");
    let shelf = desk.shelf(&mut again);
    assert_eq!(held(&again), None);
    assert!(shelf.panel(&again.tr).is_none(), "no nameless line");
    assert!(!desk.support().join("shelf/1").exists(), "swept");
}

#[test]
fn what_it_let_go_survives_a_restart_and_goes_to_the_trash_never_deleted() {
    let desk = Desk::new("let-go-restart");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(
        Dropped {
            things: vec![Thing::Text("words that only exist here".into())],
        },
        &mut host,
    );
    let note = held(&host).unwrap().files[0].clone();
    press(&mut shelf, &mut host, DROP_ALL, Value::Press);
    shelf.quit(&mut host);
    // Wibble restarts (an update, a crash) within the day.
    let mut again = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut again);
    assert!(note.exists(), "not swept away at launch");
    let menu: Vec<String> = shelf.menu(&again.tr).into_iter().map(|i| i.title).collect();
    assert!(menu.iter().any(|title| title == "Take back what it let go"));
    press(&mut shelf, &mut again, GIVE_BACK, Value::Press);
    assert_eq!(held(&again).unwrap().files, vec![note.clone()]);
    // Let go again, restarted again, and a day passes: the Trash.
    press(&mut shelf, &mut again, DROP_ALL, Value::Press);
    shelf.quit(&mut again);
    let mut later = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut later);
    desk.later(BACK_FOR);
    poll(&mut shelf, &mut later);
    assert_eq!(trashed(), vec![note.clone()]);
}

#[test]
fn given_to_an_app_that_only_notes_its_path_its_own_file_is_never_deleted() {
    // A picture from a web page dropped on Preview, a text on a Terminal:
    // the destination opens it where it is, in Wibble's folder.
    let desk = Desk::new("given-in-place");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(
        Dropped {
            things: vec![Thing::Text("opened in place".into())],
        },
        &mut host,
    );
    let note = held(&host).unwrap().files[0].clone();
    shelf.gave(given(&host, true, false), &mut host);
    assert_eq!(held(&host), None);
    // The next thing given pushes nothing out, a restart sweeps nothing.
    let a = desk.original("a.txt", "A");
    shelf.caught(files(&[&a]), &mut host);
    shelf.gave(given(&host, true, false), &mut host);
    shelf.quit(&mut host);
    let mut again = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut again);
    assert_eq!(std::fs::read_to_string(&note).unwrap(), "opened in place");
    assert!(trashed().is_empty());
    // A day on it goes to the Trash, where it can still be found.
    desk.later(BACK_FOR);
    poll(&mut shelf, &mut again);
    assert_eq!(trashed(), vec![note]);
}

#[test]
fn a_list_that_does_not_read_costs_no_file_at_launch() {
    let desk = Desk::new("unreadable-launch");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(
        Dropped {
            things: vec![Thing::Text("still here".into())],
        },
        &mut host,
    );
    let note = held(&host).unwrap().files[0].clone();
    shelf.quit(&mut host);
    std::fs::write(desk.support().join("shelf.json"), "{ cut sho").unwrap();
    let mut again = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut again);
    poll(&mut shelf, &mut again);
    assert_eq!(held(&again), None);
    assert!(
        note.exists(),
        "its folders are all there is left of the list"
    );
    assert!(trashed().is_empty());
    assert!(desk.support().join("shelf.unreadable.json").exists());
}

#[test]
fn an_original_put_in_the_trash_is_missing_and_back_when_it_is_put_back() {
    let desk = Desk::new("trashed");
    let (a, b) = (desk.original("a.txt", "A"), desk.original("b.txt", "B"));
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&a, &b]), &mut host);
    // As the Finder does: the file moves to a Trash, and its bookmark
    // follows it there.
    let bin = desk.root.join("originals/.Trash");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::rename(&b, bin.join("b.txt")).unwrap();
    shelf.carry_tapped(&mut host);
    let carry = held(&host).unwrap();
    assert_eq!((carry.count, carry.files.len()), (1, 1));
    assert!(carry.files[0].ends_with("a.txt"), "never out of the Trash");
    // Put back: held again.
    std::fs::rename(bin.join("b.txt"), &b).unwrap();
    shelf.carry_tapped(&mut host);
    assert_eq!(held(&host).unwrap().count, 2);
}

#[test]
fn a_link_whose_file_is_gone_is_missing() {
    let desk = Desk::new("dead-link");
    let target = desk.original("target.txt", "T");
    let link = desk.root.join("originals/link.txt");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&link]), &mut host);
    assert_eq!(held(&host).unwrap().count, 1);
    std::fs::remove_file(&target).unwrap();
    shelf.carry_tapped(&mut host);
    assert_eq!(held(&host), None, "a dead link is not dragged out");
}

#[test]
fn every_picture_gets_its_small_picture_one_thread_at_a_time() {
    let desk = Desk::new("many-pictures");
    let pictures: Vec<PathBuf> = (0..6)
        .map(|i| {
            let path = desk.original(&format!("shot-{i:02}.png"), "");
            std::fs::write(&path, png(64, 48)).unwrap();
            path
        })
        .collect();
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&pictures.iter().collect::<Vec<_>>()), &mut host);
    // One thread at a time: the first asked, none other until it is back.
    assert!(shelf.picturing);
    assert_eq!(shelf.pictured, [1]);
    let pictured = |shelf: &Shelf| {
        let Some(Panel { blocks, .. }) = shelf.panel(&TestHost::new("shelf").tr) else {
            return 0;
        };
        let [Block::Stall(stall)] = blocks.as_slice() else {
            return 0;
        };
        stall
            .tiles
            .iter()
            .filter(|tile| matches!(tile.art, TileArt::Picture(_)))
            .count()
    };
    let started = Instant::now();
    while pictured(&shelf) < pictures.len() {
        assert!(started.elapsed() < Duration::from_secs(20));
        assert!(shelf.pictured.len() <= pictures.len(), "each asked once");
        std::thread::sleep(Duration::from_millis(20));
        poll(&mut shelf, &mut host);
    }
    // The creature's arms show the first one's.
    assert!(held(&host).unwrap().thumb.unwrap().ends_with("1/thumb.png"));
    // The first one let go, the next one shows in its arms.
    press(&mut shelf, &mut host, REMOVE.item(1), Value::Press);
    poll(&mut shelf, &mut host);
    assert!(held(&host).unwrap().thumb.unwrap().ends_with("2/thumb.png"));
}

#[test]
fn a_dropped_picture_gets_its_small_picture_from_a_thread() {
    let desk = Desk::new("picture");
    let picture = desk.original("shot.png", "");
    std::fs::write(&picture, png(300, 200)).unwrap();
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&picture]), &mut host);
    assert_eq!(held(&host).unwrap().first, Sheet::Image);
    let started = Instant::now();
    let thumb = loop {
        poll(&mut shelf, &mut host);
        if let Some(thumb) = held(&host).unwrap().thumb {
            break thumb;
        }
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "no small picture"
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(thumb.starts_with(desk.support().join("shelf")));
    assert!(thumb.exists());
    // The picture itself was read, never written.
    assert_eq!(std::fs::read(&picture).unwrap(), png(300, 200));
}

#[test]
fn turned_off_it_takes_no_drop_and_shows_nothing_but_keeps_the_menu() {
    let desk = Desk::new("off");
    let a = desk.original("a.txt", "A");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&a]), &mut host);
    press(&mut shelf, &mut host, ON, Value::Set(false));
    assert_eq!(shelf.catcher(), None, "the window registers for no drag");
    assert_eq!(held(&host), None);
    assert!(shelf.cards(&host.tr).is_empty());
    // What it held stays within reach.
    let menu: Vec<String> = shelf.menu(&host.tr).into_iter().map(|i| i.title).collect();
    assert_eq!(
        menu,
        [
            "Show what it holds in the Finder",
            "Copy the files it holds",
            "Let go of everything it holds"
        ]
    );
    let told = host.carries.len();
    shelf.caught(files(&[&a]), &mut host);
    assert_eq!(host.carries.len(), told, "a drop while off is nothing");
    press(&mut shelf, &mut host, ON, Value::Set(true));
    assert_eq!(held(&host).unwrap().count, 1);
}

#[test]
fn it_lets_go_on_its_own_after_a_day_only_when_set_to() {
    let desk = Desk::new("let-go");
    let a = desk.original("a.txt", "A");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&a]), &mut host);
    desk.later(40 * 86_400);
    poll(&mut shelf, &mut host);
    assert_eq!(held(&host).unwrap().count, 1, "never, by default");
    press(&mut shelf, &mut host, LET_GO, Value::Pick(1));
    poll(&mut shelf, &mut host);
    assert_eq!(held(&host), None);
    assert!(a.exists(), "the original stays");
}

#[test]
fn after_a_day_with_its_arms_full_it_says_so_once() {
    let desk = Desk::new("remind");
    let (a, b) = (desk.original("a.txt", "A"), desk.original("b.txt", "B"));
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&a, &b]), &mut host);
    poll(&mut shelf, &mut host);
    assert!(host.remarks.is_empty());
    desk.later(REMIND_AFTER);
    poll(&mut shelf, &mut host);
    let said: Vec<&str> = host.remarks.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(said, ["Still holding 2 files here, by the way."]);
    desk.later(REMIND_AFTER);
    poll(&mut shelf, &mut host);
    assert_eq!(host.remarks.len(), 1);
}

#[test]
fn what_the_conversation_reads_of_it_never_names_a_file() {
    let desk = Desk::new("privacy");
    let secret = desk.original("Tax return 2025 SECRET.pdf", "x");
    let mut host = TestHost::new("shelf");
    let mut shelf = desk.shelf(&mut host);
    shelf.caught(files(&[&secret]), &mut host);
    shelf.caught(
        Dropped {
            things: vec![Thing::Text("SECRET words".into())],
        },
        &mut host,
    );
    // What a survey gathers of a module: its name, cards, glance and menu.
    let mut read = vec![shelf.name(&host.tr)];
    for card in shelf.cards(&host.tr) {
        read.push(card.title);
        read.push(card.reading);
        read.extend(card.detail);
        read.extend(card.actions.into_iter().map(|action| action.title));
    }
    if let Some(glance) = shelf.glance(&host.tr) {
        read.push(glance.figure);
        read.push(glance.words);
    }
    read.extend(shelf.menu(&host.tr).into_iter().map(|item| item.title));
    read.extend(shelf.catalogue(&host.tr).into_iter().map(|info| info.about));
    read.push(held(&host).unwrap().words);
    let all = read.join("\n");
    assert!(all.contains("2 files"), "{all}");
    for word in ["SECRET", "Tax", "pdf", "originals", "txt"] {
        assert!(!all.contains(word), "{word} in: {all}");
    }
    // Its panel does name them, and the survey leaves panels out.
    let panel = format!("{:?}", shelf.panel(&host.tr));
    assert!(panel.contains("Tax return 2025 SECRET.pdf"));
}

#[test]
fn without_a_folder_of_its_own_it_holds_in_memory_and_writes_nothing() {
    let desk = Desk::new("memory");
    let a = desk.original("a.txt", "A");
    let mut host = TestHost::new("shelf");
    // As in a test host or a safe boot: no support folder is used.
    let mut shelf = Shelf::with(None, desk.hands());
    shelf.start(&mut host);
    shelf.caught(files(&[&a]), &mut host);
    assert_eq!(held(&host).unwrap().count, 1);
    shelf.caught(
        Dropped {
            things: vec![Thing::Text("nowhere to keep this".into())],
        },
        &mut host,
    );
    assert_eq!(
        held(&host).unwrap().count,
        1,
        "a file of its own needs a folder"
    );
    shelf.quit(&mut host);
    assert!(std::fs::read_dir(desk.support()).unwrap().next().is_none());
}

#[test]
fn its_settings_are_six_and_say_the_same_in_french() {
    let desk = Desk::new("settings");
    let mut host = TestHost::new("shelf");
    let shelf = desk.shelf(&mut host);
    let outline = crate::modules::testing::outline(&shelf.settings(&host.tr));
    for title in [
        "Hold what I drop on it",
        "Take text and links too",
        "Keep them after a restart",
        "Lets go on its own",
        "Keep them after giving them",
        "Move files as the Finder does",
    ] {
        assert!(outline.contains(title), "{title} in:\n{outline}");
    }
    let mut french = TestHost::new("shelf").french();
    let shelf = desk.shelf(&mut french);
    assert_eq!(shelf.name(&french.tr), "Tiens-moi ça");
    let outline = crate::modules::testing::outline(&shelf.settings(&french.tr));
    assert!(outline.contains("Lâche tout seul"), "{outline}");
}
