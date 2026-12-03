//! Where the app keeps its files: `~/Library/Application Support/Wibble`,
//! or the folder `WIBBLE_SUPPORT_DIR` names.

use std::path::{Path, PathBuf};

/// The app's name, as its folder carries it.
pub const NAME: &str = "Wibble";

/// The app's bundle identifier (`packaging/Info.plist` carries the same).
pub const BUNDLE_ID: &str = "pet.wibble.app";

/// The variable, after the prefix, that moves the support folder.
pub const SUPPORT_DIR_VAR: &str = "SUPPORT_DIR";

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// `WIBBLE_SUPPORT_DIR` when set and not empty, else
/// `~/Library/Application Support/Wibble`.
pub fn support_dir() -> Option<PathBuf> {
    match crate::env::var_os(SUPPORT_DIR_VAR) {
        Some(dir) if !dir.is_empty() => Some(PathBuf::from(dir)),
        _ => home().map(|home| support_in(&home)),
    }
}

/// Whether `WIBBLE_SUPPORT_DIR` moved the support folder: a run of its own
/// (a test, a second copy), whose files are not the usual ones.
pub fn support_moved() -> bool {
    crate::env::var_os(SUPPORT_DIR_VAR).is_some_and(|dir| !dir.is_empty())
}

fn support_in(home: &Path) -> PathBuf {
    home.join("Library/Application Support").join(NAME)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folders_carry_the_name() {
        let home = Path::new("/Users/me");
        assert_eq!(
            support_in(home),
            Path::new("/Users/me/Library/Application Support/Wibble")
        );
    }
}
