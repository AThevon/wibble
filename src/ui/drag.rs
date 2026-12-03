//! Drags over the creature: what it tells the core, which operation it
//! answers a source with, what it reads of a drop, and how it knows a drag
//! is in the air before it comes over its window.
//!
//! The choices are pure ([`answer`], [`pick`], [`Flight`]); the reading of
//! a drag's pasteboard is AppKit's ([`read`]). Before a drop only the
//! pasteboard's change count and types are looked at, never what it holds.

use std::path::{Path, PathBuf};
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::ClassType;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2_app_kit::{
    NSBitmapImageFileType, NSBitmapImageRep, NSEvent, NSFilePromiseReceiver, NSPasteboard,
    NSPasteboardNameDrag, NSPasteboardTypeFileURL, NSPasteboardTypePNG, NSPasteboardTypeString,
    NSPasteboardTypeTIFF, NSPasteboardTypeURL, NSPasteboardURLReadingFileURLsOnlyKey,
};
use objc2_foundation::{
    NSArray, NSData, NSDictionary, NSError, NSMutableArray, NSNumber, NSOperationQueue, NSString,
    NSURL,
};

use crate::module::carry::{Arrived, Dropped, Given, Promise, Thing};

/// What a drag over the creature's body tells the core.
#[derive(Debug)]
pub enum DragEvent {
    /// A drag of `count` things came over its body.
    Over { count: usize },
    /// It left without a drop.
    Gone,
    /// Dropped on it.
    Dropped(Dropped),
    /// What it holds is being dragged out.
    PullBegan,
    /// That drag ended.
    PullEnded(Given),
}

/// What the source of a drag lets a destination do (moving left out: the
/// creature never answers with it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Offered {
    pub generic: bool,
    pub copy: bool,
    pub link: bool,
}

/// What the creature answers a source with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Generic,
    Copy,
    Link,
}

/// The operation answered to a source that offers `offered`: a copy
/// whenever it may (said so, no source takes it for leave to remove what
/// it gave), else the neutral one, else a link; never a move, after which
/// a source may delete its original. `None`: the drop is refused.
pub fn answer(offered: Offered) -> Option<Answer> {
    if offered.copy {
        Some(Answer::Copy)
    } else if offered.generic {
        Some(Answer::Generic)
    } else if offered.link {
        Some(Answer::Link)
    } else {
        None
    }
}

/// What a drag's pasteboard says it holds, from its types alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Holds {
    pub promises: bool,
    pub files: bool,
    pub image: bool,
    pub link: bool,
    pub text: bool,
}

/// Which one of them is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Read {
    Promises,
    Files,
    Image,
    Link,
    Text,
}

/// What is read of a drop that `holds` these: one sort only, so nothing
/// comes twice (a promised file often comes with its URL, a link with its
/// text). Promises first, then files, a picture, a link, text; links and
/// text only with `text_too`.
pub fn pick(holds: Holds, text_too: bool) -> Option<Read> {
    if holds.promises {
        Some(Read::Promises)
    } else if holds.files {
        Some(Read::Files)
    } else if holds.image {
        Some(Read::Image)
    } else if holds.link && text_too {
        Some(Read::Link)
    } else if holds.text && text_too {
        Some(Read::Text)
    } else {
        None
    }
}

/// Whether a drag is in the air, from the mouse button and the drag
/// pasteboard's change count: the count moves when a source starts a drag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flight {
    down: bool,
    at_press: isize,
    flying: bool,
}

impl Flight {
    /// One look: the left button `down` or not, and the drag pasteboard's
    /// change count (asked only while the button is down). True while a
    /// drag that began after the press was first seen is under way.
    pub fn watch(&mut self, down: bool, count: impl FnOnce() -> isize) -> bool {
        if !down {
            *self = Flight::default();
            return false;
        }
        let count = count();
        if !self.down {
            self.down = true;
            self.at_press = count;
        } else if count != self.at_press {
            self.flying = true;
        }
        self.flying
    }
}

/// Whether the left mouse button is down now, wherever the pointer is.
pub fn button_down() -> bool {
    NSEvent::pressedMouseButtons() & 1 != 0
}

/// The drag pasteboard's change count: metadata, never its contents.
pub fn drag_count() -> isize {
    // SAFETY: a pasteboard name constant AppKit defines.
    NSPasteboard::pasteboardWithName(unsafe { NSPasteboardNameDrag }).changeCount()
}

/// The types the creature's window registers for: promised files, files,
/// pictures, and links and text when the module takes them.
pub fn dragged_types(text: bool) -> Retained<NSArray<NSString>> {
    let types = NSMutableArray::<NSString>::new();
    types.addObjectsFromArray(&NSFilePromiseReceiver::readableDraggedTypes());
    // SAFETY: pasteboard type constants AppKit defines.
    let mut kinds = unsafe {
        vec![
            NSPasteboardTypeFileURL,
            NSPasteboardTypeTIFF,
            NSPasteboardTypePNG,
        ]
    };
    if text {
        // SAFETY: as above.
        kinds.extend(unsafe { [NSPasteboardTypeURL, NSPasteboardTypeString] });
    }
    for kind in kinds {
        types.addObject(kind);
    }
    Retained::into_super(types)
}

/// What `board` says it holds, from its types.
pub fn holds(board: &NSPasteboard) -> Holds {
    let types: Vec<String> = board
        .types()
        .map(|types| types.iter().map(|t| t.to_string()).collect())
        .unwrap_or_default();
    let has = |kind: &NSString| types.iter().any(|t| *t == kind.to_string());
    let promised = NSFilePromiseReceiver::readableDraggedTypes();
    // SAFETY: pasteboard type constants AppKit defines.
    unsafe {
        Holds {
            promises: promised.iter().any(|kind| has(&kind)),
            files: has(NSPasteboardTypeFileURL),
            image: has(NSPasteboardTypeTIFF) || has(NSPasteboardTypePNG),
            link: has(NSPasteboardTypeURL),
            text: has(NSPasteboardTypeString),
        }
    }
}

/// How many things `board` holds, without reading them.
pub fn count(board: &NSPasteboard) -> usize {
    board.pasteboardItems().map_or(0, |items| items.len())
}

/// What a drop on the creature brought, read from `board` once: one sort
/// of thing ([`pick`]). Files are only named, never opened.
pub fn read(board: &NSPasteboard, text_too: bool) -> Vec<Thing> {
    match pick(holds(board), text_too) {
        Some(Read::Promises) => promises(board),
        Some(Read::Files) => files(board),
        Some(Read::Image) => image(board).into_iter().collect(),
        Some(Read::Link) => link(board).into_iter().collect(),
        Some(Read::Text) => text(board).into_iter().collect(),
        None => Vec::new(),
    }
}

fn promises(board: &NSPasteboard) -> Vec<Thing> {
    let classes: Retained<NSArray<AnyClass>> =
        NSArray::from_slice(&[NSFilePromiseReceiver::class()]);
    // SAFETY: the class is one a pasteboard reads; no options.
    let Some(found) = (unsafe { board.readObjectsForClasses_options(&classes, None) }) else {
        return Vec::new();
    };
    found
        .iter()
        .filter_map(|object| object.downcast::<NSFilePromiseReceiver>().ok())
        .map(|receiver| Thing::Promise(Box::new(Promised(receiver))))
        .collect()
}

fn files(board: &NSPasteboard) -> Vec<Thing> {
    let classes: Retained<NSArray<AnyClass>> = NSArray::from_slice(&[NSURL::class()]);
    let only_files = NSNumber::new_bool(true);
    // SAFETY: the key is a constant AppKit defines; its value is a boolean.
    let options = NSDictionary::from_slices(
        &[unsafe { NSPasteboardURLReadingFileURLsOnlyKey }],
        &[&*only_files as &AnyObject],
    );
    // SAFETY: NSURL is a class a pasteboard reads, with its own option.
    let Some(found) = (unsafe { board.readObjectsForClasses_options(&classes, Some(&options)) })
    else {
        return Vec::new();
    };
    found
        .iter()
        .filter_map(|object| object.downcast::<NSURL>().ok())
        .filter_map(|url| url.path())
        .map(|path| Thing::File(PathBuf::from(path.to_string())))
        .collect()
}

fn image(board: &NSPasteboard) -> Option<Thing> {
    // SAFETY: pasteboard type constants AppKit defines.
    let (png, tiff) = unsafe { (NSPasteboardTypePNG, NSPasteboardTypeTIFF) };
    if let Some(data) = board.dataForType(png) {
        return Some(Thing::Image(data.to_vec()));
    }
    let data = board.dataForType(tiff)?;
    let rep = NSBitmapImageRep::imageRepWithData(&data)?;
    // SAFETY: PNG takes no properties.
    let png: Retained<NSData> = unsafe {
        rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }?;
    Some(Thing::Image(png.to_vec()))
}

fn link(board: &NSPasteboard) -> Option<Thing> {
    // SAFETY: pasteboard type constants AppKit defines.
    let (kind, plain) = unsafe { (NSPasteboardTypeURL, NSPasteboardTypeString) };
    let url = board.stringForType(kind)?.to_string();
    let title = board
        .stringForType(plain)
        .map(|text| text.to_string())
        .filter(|text| *text != url)
        .unwrap_or_default();
    Some(Thing::Link { url, title })
}

fn text(board: &NSPasteboard) -> Option<Thing> {
    // SAFETY: a pasteboard type constant AppKit defines.
    let text = board.stringForType(unsafe { NSPasteboardTypeString })?;
    Some(Thing::Text(text.to_string()))
}

/// Files a source promised, as AppKit hands them.
struct Promised(Retained<NSFilePromiseReceiver>);

impl Promise for Promised {
    fn names(&self) -> Vec<String> {
        self.0
            .fileNames()
            .iter()
            .map(|name| name.to_string())
            .collect()
    }

    fn receive(self: Box<Self>, into: &Path, arrived: Arrived) {
        let Some(folder) = into.to_str() else {
            arrived(Err("the folder's path is not text".to_string()));
            return;
        };
        let destination = NSURL::fileURLWithPath_isDirectory(&NSString::from_str(folder), true);
        let queue = NSOperationQueue::new();
        // Once per file, on `queue` (never the main thread).
        let reader = RcBlock::new(move |url: NonNull<NSURL>, error: *mut NSError| {
            // SAFETY: AppKit hands a valid URL, and an error or null.
            let (url, error) = unsafe { (url.as_ref(), error.as_ref()) };
            match (error, url.path()) {
                (None, Some(path)) => arrived(Ok(PathBuf::from(path.to_string()))),
                (Some(error), _) => arrived(Err(error.localizedDescription().to_string())),
                (None, None) => arrived(Err("no path".to_string())),
            }
        });
        // SAFETY: the folder exists (the caller made it), the options are
        // empty, the queue and the block live as long as AppKit keeps them.
        unsafe {
            self.0
                .receivePromisedFilesAtDestination_options_operationQueue_reader(
                    &destination,
                    &NSDictionary::new(),
                    &queue,
                    &reader,
                );
        }
    }
}

/// A pasteboard of its own for a test, never the general one nor a drag's.
#[cfg(test)]
fn private_board() -> Retained<NSPasteboard> {
    let board = NSPasteboard::pasteboardWithUniqueName();
    board.clearContents();
    board
}

/// Lets a test's pasteboard go.
#[cfg(test)]
fn release(board: &NSPasteboard) {
    // SAFETY: `releaseGlobally` takes nothing and returns nothing.
    let _: () = unsafe { objc2::msg_send![board, releaseGlobally] };
}

#[cfg(test)]
mod tests {
    use objc2::runtime::ProtocolObject;
    use objc2_app_kit::NSPasteboardWriting;

    use super::*;

    #[test]
    fn it_never_answers_with_a_move() {
        let all = Offered {
            generic: true,
            copy: true,
            link: true,
        };
        assert_eq!(answer(all), Some(Answer::Copy));
        let neutral = Offered {
            generic: true,
            link: true,
            ..Offered::default()
        };
        assert_eq!(answer(neutral), Some(Answer::Generic));
        // A browser offers a copy alone.
        let copy = Offered {
            copy: true,
            ..Offered::default()
        };
        assert_eq!(answer(copy), Some(Answer::Copy));
        let link = Offered {
            link: true,
            ..Offered::default()
        };
        assert_eq!(answer(link), Some(Answer::Link));
        // A source that only lets its things be moved is refused.
        assert_eq!(answer(Offered::default()), None);
    }

    #[test]
    fn a_drop_is_read_as_one_sort_of_thing() {
        let all = Holds {
            promises: true,
            files: true,
            image: true,
            link: true,
            text: true,
        };
        assert_eq!(pick(all, true), Some(Read::Promises));
        let file = Holds {
            promises: false,
            ..all
        };
        assert_eq!(pick(file, true), Some(Read::Files));
        let picture = Holds {
            files: false,
            ..file
        };
        assert_eq!(pick(picture, true), Some(Read::Image));
        let link = Holds {
            link: true,
            text: true,
            ..Holds::default()
        };
        assert_eq!(pick(link, true), Some(Read::Link));
        let text = Holds {
            text: true,
            ..Holds::default()
        };
        assert_eq!(pick(text, true), Some(Read::Text));
        // Text and links are left alone when the module does not take them.
        assert_eq!(pick(link, false), None);
        assert_eq!(pick(text, false), None);
        assert_eq!(pick(file, false), Some(Read::Files));
        assert_eq!(pick(Holds::default(), true), None);
    }

    #[test]
    fn a_drag_is_in_the_air_once_the_count_moves_under_a_held_button() {
        let mut flight = Flight::default();
        assert!(!flight.watch(false, || panic!("not asked with the button up")));
        // Pressed: nothing dragged yet.
        assert!(!flight.watch(true, || 7));
        assert!(!flight.watch(true, || 7));
        // The source wrote its drag.
        assert!(flight.watch(true, || 8));
        assert!(flight.watch(true, || 8));
        // Released: over, and the next press starts from the count then.
        assert!(!flight.watch(false, || 8));
        assert!(!flight.watch(true, || 8));
    }

    #[test]
    fn files_on_a_pasteboard_are_read_back_by_path() {
        let dir = std::env::temp_dir().join(format!("wibble-drag-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b) = (dir.join("a file.txt"), dir.join("b.png"));
        std::fs::write(&a, "a").unwrap();
        std::fs::write(&b, "b").unwrap();
        let board = private_board();
        let writers = NSMutableArray::<ProtocolObject<dyn NSPasteboardWriting>>::new();
        for path in [&a, &b] {
            let url = NSURL::fileURLWithPath(&NSString::from_str(path.to_str().unwrap()));
            writers.addObject(ProtocolObject::from_ref(&*url));
        }
        assert!(board.writeObjects(&writers));
        assert_eq!(count(&board), 2);
        let seen = holds(&board);
        assert!(seen.files && !seen.promises);
        let read: Vec<PathBuf> = read(&board, true)
            .into_iter()
            .map(|thing| match thing {
                Thing::File(path) => path.canonicalize().unwrap(),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            read,
            vec![a.canonicalize().unwrap(), b.canonicalize().unwrap()]
        );
        release(&board);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn text_on_a_pasteboard_is_read_only_when_it_is_taken() {
        let board = private_board();
        // SAFETY: a pasteboard type constant AppKit defines.
        let kind = unsafe { NSPasteboardTypeString };
        assert!(board.setString_forType(&NSString::from_str("a few words"), kind));
        assert!(holds(&board).text);
        assert!(read(&board, false).is_empty());
        let things = read(&board, true);
        assert!(matches!(things.as_slice(), [Thing::Text(text)] if text == "a few words"));
        release(&board);
    }

    #[test]
    fn the_window_registers_for_text_only_when_it_is_taken() {
        // SAFETY: a pasteboard type constant AppKit defines.
        let plain = unsafe { NSPasteboardTypeString }.to_string();
        let names =
            |text| -> Vec<String> { dragged_types(text).iter().map(|t| t.to_string()).collect() };
        assert!(names(true).contains(&plain));
        assert!(!names(false).contains(&plain));
        // SAFETY: as above.
        let file = unsafe { NSPasteboardTypeFileURL }.to_string();
        assert!(names(false).contains(&file));
    }
}
