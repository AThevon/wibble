//! The app's environment variables: `WIBBLE_<NAME>`.
//!
//! The ones it reads:
//! - `WIBBLE_SAFE_BOOT`: no watcher, no permission prompt ([`crate::safe_boot`]);
//! - `WIBBLE_NO_PROMPTS` (or the older `WIBBLE_NO_EVENTKIT`): nothing that makes macOS
//!   ask the user, a quiet dev Mac ([`crate::safe_boot::quiet`]);
//! - `WIBBLE_SUPPORT_DIR`: the folder for its files instead of
//!   `~/Library/Application Support/Wibble` ([`crate::paths::support_dir`]);
//! - `WIBBLE_LANG`: `en` or `fr`, over the system language;
//! - `WIBBLE_SIZE`, `WIBBLE_QUALITY`: the creature's size factor and render
//!   quality, over the saved settings;
//! - `WIBBLE_THERMAL`: `serious` or `critical`, a Mac that runs hot
//!   ([`crate::ui::power`]);
//! - `WIBBLE_CREATURE`: another creature GLB;
//! - `WIBBLE_AWAY_MINUTES`: how long without input before it counts the user away;
//! - `WIBBLE_FFMPEG`, `WIBBLE_PROBE`, `WIBBLE_PROBE_DARK`: the examples' dev tools.

use std::ffi::OsString;

/// The prefix of every variable.
pub const PREFIX: &str = "WIBBLE_";

/// `WIBBLE_<name>`, as the docs and messages give it.
pub fn name(name: &str) -> String {
    format!("{PREFIX}{name}")
}

/// `WIBBLE_<name>`, when set and valid Unicode.
pub fn var(name: &str) -> Option<String> {
    var_os(name).and_then(|value| value.into_string().ok())
}

/// `WIBBLE_<name>`, when set.
pub fn var_os(name: &str) -> Option<OsString> {
    std::env::var_os(self::name(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_carry_the_prefix() {
        assert_eq!(name("SAFE_BOOT"), "WIBBLE_SAFE_BOOT");
    }
}
