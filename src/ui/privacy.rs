//! Keeping Wibble's windows out of screen sharing, recordings and
//! screenshots, or letting them show there.
//!
//! One choice for every window: [`set_hidden`] keeps it (the `creature`
//! module's setting, applied by the core), and every window reads it as
//! it is made (`floating::dress` calls [`follow`]), so a window made
//! after the choice changed follows it too. The windows already shown
//! are told by the core (`set_shielded`).

use std::cell::Cell;

use objc2_app_kit::{NSWindow, NSWindowSharingType};

thread_local! {
    /// Hidden until the setup tells (Wibble shows in them by default), so
    /// a window made before it never shows where the user kept it out.
    static HIDDEN: Cell<bool> = const { Cell::new(true) };
}

/// The choice every window follows from now on.
pub fn set_hidden(hidden: bool) {
    HIDDEN.set(hidden);
}

/// Whether Wibble's windows stay out of screenshots and sharing.
pub fn hidden() -> bool {
    HIDDEN.get()
}

/// The sharing type a window takes for `hidden`.
pub fn sharing_for(hidden: bool) -> NSWindowSharingType {
    if hidden {
        NSWindowSharingType::None
    } else {
        NSWindowSharingType::ReadOnly
    }
}

/// `window` as the choice says now.
pub fn follow(window: &NSWindow) {
    shield(window, hidden());
}

/// Hides `window` from screen sharing and screenshots (`NSWindowSharingType::None`), or shows it.
pub fn shield(window: &NSWindow, hidden: bool) {
    window.setSharingType(sharing_for(hidden));
}

#[cfg(test)]
mod tests {
    use objc2_app_kit::NSWindowSharingType;

    use super::*;

    #[test]
    fn hidden_by_default_and_a_window_made_after_turning_it_off_shows() {
        assert!(hidden());
        assert_eq!(sharing_for(hidden()), NSWindowSharingType::None);
        set_hidden(false);
        // What `follow` gives a window made from now on.
        assert_eq!(sharing_for(hidden()), NSWindowSharingType::ReadOnly);
        set_hidden(true);
        assert_eq!(sharing_for(hidden()), NSWindowSharingType::None);
    }

    /// Every window Wibble makes goes through `floating::dress`, which
    /// follows the choice; none is hidden or shown for good where it is
    /// made.
    #[test]
    fn every_window_follows_the_one_choice() {
        let ui = concat!(env!("CARGO_MANIFEST_DIR"), "/src/ui");
        let mut files = Vec::new();
        let mut dirs = vec![std::path::PathBuf::from(ui)];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).expect("read src/ui").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    files.push(path);
                }
            }
        }
        let floating = std::fs::read_to_string(format!("{ui}/floating.rs")).expect("floating");
        assert!(floating.contains("privacy::follow(window)"));
        // A key panel is dressed by whoever makes one.
        let made = [
            "initWithContentRect",
            "NSPanel::alloc",
            "NSWindow::alloc",
            "KeyPanel::new(",
        ];
        for file in files {
            let name = file.display().to_string();
            if ["floating.rs", "privacy.rs", "key_panel.rs"]
                .iter()
                .any(|own| name.ends_with(own))
            {
                continue;
            }
            let text = std::fs::read_to_string(&file).expect("read a source file");
            assert!(
                !text.contains("privacy::shield(&panel, true)"),
                "{name} hides its window for good"
            );
            if made.iter().any(|m| text.contains(m)) {
                assert!(
                    text.contains("floating::dress"),
                    "{name} makes a window without floating::dress"
                );
            }
        }
    }
}
