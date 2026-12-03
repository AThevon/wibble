//! The general pasteboard, read on the clipboard's thread and written on
//! the main thread. macOS (15.4 and later) may ask the user when an app
//! reads what another app copied, so the contents are read only when the
//! change count moved and the item looks like text that may be kept: the
//! change count, the item's types and the app in front are read without
//! the user being asked.
//!
//! The app in front is noted at every look, not only when something was
//! copied: a copy found now was made since the last look, maybe in the app
//! that was in front then (a copy in Passwords, then Cmd+Tab within the
//! second). Both must not be password managers.

use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::Duration;

use objc2::rc::autoreleasepool;
use objc2::{msg_send, sel};
use objc2_app_kit::{NSPasteboard, NSPasteboardAccessBehavior, NSPasteboardTypeString};
use objc2_foundation::NSString;

use super::{Seen, admit, tidy};
use crate::modules::sensing::Sampler;

/// How often the change count is asked: a cheap question, no contents.
const EVERY: Duration = Duration::from_secs(1);
/// Right after the user turned it on, the first look comes soon.
const SOON: Duration = Duration::from_millis(300);

/// What the thread marks Wibble's own copies with, as other clipboard apps do.
const SOURCE: &str = "org.nspasteboard.source";

/// Watches the pasteboard on a thread of its own. With `read_now`, what is
/// on it already is read at once (the user just turned the module on);
/// otherwise only what is copied from now on. A change whose count is
/// `own` (a copy Wibble made) is not read.
pub(super) fn watch(read_now: bool, own: Arc<AtomicIsize>) -> Sampler<Seen> {
    let mut last = if read_now { None } else { Some(change_count()) };
    let mut front = crate::modules::apps::frontmost();
    let first = if read_now { SOON } else { EVERY };
    Sampler::every("clipboard", first, EVERY, move || {
        look(&mut last, &mut front, &own)
    })
}

fn change_count() -> isize {
    autoreleasepool(|_| NSPasteboard::generalPasteboard().changeCount())
}

/// One look: `None` when nothing changed or the change was Wibble's own.
/// `front` is the app in front at the last look, and becomes the one now.
fn look(last: &mut Option<isize>, front: &mut Option<String>, own: &AtomicIsize) -> Option<Seen> {
    autoreleasepool(|_| {
        let board = NSPasteboard::generalPasteboard();
        let count = board.changeCount();
        let before = std::mem::replace(front, crate::modules::apps::frontmost());
        if *last == Some(count) {
            return None;
        }
        *last = Some(count);
        // A quiet Mac never reads what another app copied: macOS would ask.
        if crate::safe_boot::quiet() {
            return None;
        }
        if count == own.load(Ordering::SeqCst) {
            return None;
        }
        let types: Vec<String> = board
            .types()
            .map(|types| types.iter().map(|t| t.to_string()).collect())
            .unwrap_or_default();
        let types: Vec<&str> = types.iter().map(String::as_str).collect();
        let fronts: Vec<&str> = [before.as_deref(), front.as_deref()]
            .into_iter()
            .flatten()
            .collect();
        if !admit(&types, &fronts) {
            return Some(Seen::Skipped);
        }
        if denied(&board) {
            return Some(Seen::Refused);
        }
        // SAFETY: a constant AppKit defines for the whole process.
        let text = board.stringForType(unsafe { NSPasteboardTypeString });
        match text {
            Some(text) => Some(tidy(&text.to_string()).map_or(Seen::Skipped, Seen::Text)),
            // Text was there, and macOS gave none: the user said no.
            None => Some(Seen::Refused),
        }
    })
}

/// Whether the user set "Paste from Other Apps" to deny Wibble (macOS 15.4
/// and later; earlier, never).
fn denied(board: &NSPasteboard) -> bool {
    // SAFETY: asks whether the method exists before calling it.
    let known: bool = unsafe { msg_send![board, respondsToSelector: sel!(accessBehavior)] };
    known && board.accessBehavior() == NSPasteboardAccessBehavior::AlwaysDeny
}

/// Puts `text` on the pasteboard, marked as Wibble's: its new change count.
pub(super) fn put(text: &str) -> Option<isize> {
    autoreleasepool(|_| {
        let board = NSPasteboard::generalPasteboard();
        board.clearContents();
        // SAFETY: a constant AppKit defines for the whole process.
        let kind = unsafe { NSPasteboardTypeString };
        if !board.setString_forType(&NSString::from_str(text), kind) {
            return None;
        }
        let source = NSString::from_str(crate::paths::BUNDLE_ID);
        board.setString_forType(&source, &NSString::from_str(SOURCE));
        Some(board.changeCount())
    })
}
