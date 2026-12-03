//! Opens a link or a file outside Wibble, in the app the system picks for
//! it.

use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};

/// Opens `url` with `NSWorkspace`; whether it could.
pub fn url(url: &str) -> bool {
    let Some(target) = NSURL::URLWithString(&NSString::from_str(url)) else {
        return false;
    };
    NSWorkspace::sharedWorkspace().openURL(&target)
}

/// Opens the file at `path` with `NSWorkspace`; whether it could.
pub fn file(path: &std::path::Path) -> bool {
    let target = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    NSWorkspace::sharedWorkspace().openURL(&target)
}
