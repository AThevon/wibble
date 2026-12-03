//! A plain macOS alert with a few buttons: for the rare question that is
//! about the app itself rather than the creature (moving it to
//! Applications), asked before any Wibble window exists. Everything else
//! is said in Wibble's own windows.

use objc2::MainThreadMarker;
use objc2_app_kit::{NSAlert, NSApplication};
use objc2_foundation::NSString;

/// `NSAlertFirstButtonReturn`: the first button's answer; the next ones
/// count up from it.
const FIRST_BUTTON: isize = 1000;

/// Shows `title` and `body` with `buttons` (the first is the default one,
/// the last answers Esc when it is the second) and waits for the answer:
/// the place of the button pressed, `usize::MAX` for an answer that is
/// no button (the alert stopped from elsewhere), never taken for the
/// first one. The app comes forward first: an accessory app's alert
/// would open behind the others.
pub fn ask(mtm: MainThreadMarker, title: &str, body: &str, buttons: &[&str]) -> usize {
    let alert = NSAlert::new(mtm);
    alert.setMessageText(&NSString::from_str(title));
    alert.setInformativeText(&NSString::from_str(body));
    for button in buttons {
        alert.addButtonWithTitle(&NSString::from_str(button));
    }
    NSApplication::sharedApplication(mtm).activate();
    let answer = alert.runModal();
    usize::try_from(answer - FIRST_BUTTON).unwrap_or(usize::MAX)
}
