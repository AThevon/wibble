//! `WIBBLE_SAFE_BOOT=1`: a launch that keeps to itself, to debug the app
//! (its windows, the creature, the Settings page) on any Mac.
//!
//! No module starts a watcher (calls, music, apps, presence, Focus) and none
//! asks macOS for a permission; what the user clicks still runs, and the
//! creature lives as usual. Settings are still read and written: set
//! `WIBBLE_SUPPORT_DIR` too, and no file outside that folder is touched.
//!
//! Integration tests and examples link the library without `cfg(test)`:
//! they call [`force`] first instead of setting the variable.

use std::ffi::OsStr;
use std::sync::atomic::{AtomicBool, Ordering};

/// The variable that turns it on, after the prefix (see [`crate::env`]).
pub const VAR: &str = "SAFE_BOOT";

static FORCED: AtomicBool = AtomicBool::new(false);

/// Whether this launch is a safe boot.
pub fn enabled() -> bool {
    FORCED.load(Ordering::Relaxed) || is_on(crate::env::var_os(VAR).as_deref())
}

/// Turns safe boot on for the rest of this process, whatever the variable
/// says (headless tests and snapshots).
pub fn force() {
    FORCED.store(true, Ordering::Relaxed);
}

/// The files, in the support folder, that make this Mac a quiet one
/// (docs/development.md): `no-prompts`, or the older `no-eventkit`.
pub const QUIET_FILES: [&str; 2] = ["no-prompts", "no-eventkit"];

/// Whether this Mac keeps Wibble from anything that makes macOS ask the
/// user (calendars and reminders, Apple Events to Music, reading what other
/// apps copied): a safe boot, `WIBBLE_NO_PROMPTS` or `WIBBLE_NO_EVENTKIT`,
/// or one of [`QUIET_FILES`] in the support folder, read once. Every
/// rebuilt dev copy is a new app to macOS, which would ask again on each
/// launch, with nobody there to answer.
pub fn quiet() -> bool {
    static QUIET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    enabled()
        || *QUIET.get_or_init(|| {
            ["NO_PROMPTS", "NO_EVENTKIT"]
                .iter()
                .any(|var| is_on(crate::env::var_os(var).as_deref()))
                || crate::paths::support_dir()
                    .is_some_and(|dir| QUIET_FILES.iter().any(|f| dir.join(f).exists()))
        })
}

/// Whether `value` of `WIBBLE_SAFE_BOOT` turns it on: anything but unset, empty, `0`,
/// `false`, `no` or `off` (in any case).
pub fn is_on(value: Option<&OsStr>) -> bool {
    value.is_some_and(|value| {
        let value = value.to_string_lossy().trim().to_ascii_lowercase();
        !matches!(value.as_str(), "" | "0" | "false" | "no" | "off")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_value_that_means_yes_turns_it_on() {
        assert!(!is_on(None));
        assert!(!is_on(Some(OsStr::new(""))));
        assert!(!is_on(Some(OsStr::new("0"))));
        assert!(!is_on(Some(OsStr::new("false"))));
        assert!(!is_on(Some(OsStr::new("Off"))));
        assert!(!is_on(Some(OsStr::new(" no "))));
        assert!(is_on(Some(OsStr::new("1"))));
        assert!(is_on(Some(OsStr::new("yes"))));
    }
}
