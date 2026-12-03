//! Text put on the general pasteboard at the user's hand: the report's
//! "Copy", a turn's "Copy message" (the Talk place, the pocket's chat).
//! Nothing is ever put there unasked.

use objc2::MainThreadMarker;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSMenu, NSMenuItem, NSPasteboard, NSPasteboardTypeString};
use objc2_foundation::NSString;

use crate::ui::target::ClosureTarget;

/// Puts `text` on the pasteboard; whether it took it.
pub fn copy(text: &str) -> bool {
    autoreleasepool(|_| {
        let board = NSPasteboard::generalPasteboard();
        board.clearContents();
        // SAFETY: a constant AppKit defines for the whole process.
        let kind = unsafe { NSPasteboardTypeString };
        board.setString_forType(&NSString::from_str(text), kind)
    })
}

/// A menu item titled `title` that puts `text` on the pasteboard. The
/// item holds what it runs (its represented object), so it needs no one
/// to keep it.
pub fn copy_item(mtm: MainThreadMarker, title: &str, text: &str) -> Retained<NSMenuItem> {
    let item = NSMenuItem::new(mtm);
    item.setTitle(&NSString::from_str(title));
    let text = text.to_string();
    let target = ClosureTarget::new(mtm, move || {
        copy(&text);
    });
    target.wire(&item);
    let held: &AnyObject = &target;
    // SAFETY: the represented object is any object; the item retains it,
    // which keeps its (weak) target alive as long as the item.
    unsafe { item.setRepresentedObject(Some(held)) };
    item
}

/// A menu of one item, [`copy_item`]'s: a turn's right-click.
pub fn copy_menu(mtm: MainThreadMarker, title: &str, text: &str) -> Retained<NSMenu> {
    let menu = NSMenu::new(mtm);
    menu.setAutoenablesItems(false);
    menu.addItem(&copy_item(mtm, title, text));
    menu
}

#[cfg(test)]
mod tests {
    use objc2::MainThreadMarker;
    use objc2::sel;

    use super::*;

    #[test]
    fn the_item_keeps_what_it_runs_and_fires_it() {
        // SAFETY: an NSMenu and its items are plain objects, never shown
        // here; nothing draws.
        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        let menu = copy_menu(mtm, "Copy message", "hello");
        assert_eq!(menu.numberOfItems(), 1);
        let item = menu.itemAtIndex(0).expect("its item");
        assert_eq!(item.title().to_string(), "Copy message");
        assert_eq!(item.action(), Some(sel!(fire:)));
        // The target is held by the item, not dropped with the call.
        assert!(item.target().is_some());
        assert!(item.representedObject().is_some());
    }
}
