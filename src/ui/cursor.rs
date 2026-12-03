//! The system pointer: where it is, and holding it still while the jelly
//! has caught it.
//!
//! AppKit gives the pointer with y growing up from the primary display's
//! bottom; Quartz, which moves it, counts y down from that display's top.

use std::cell::Cell;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSEvent, NSScreen};
use objc2_core_graphics::{CGAssociateMouseAndMouseCursorPosition, CGWarpMouseCursorPosition};
use objc2_foundation::NSPoint;

thread_local! {
    /// The pointer the live check makes the windows see instead of the real one.
    static STAND_IN: Cell<Option<NSPoint>> = const { Cell::new(None) };
}

/// The pointer on screen (y up), or the one `pretend` set.
pub fn location() -> NSPoint {
    STAND_IN
        .with(Cell::get)
        .unwrap_or_else(NSEvent::mouseLocation)
}

/// For the live check: the pointer the windows see, `None` for the real one.
pub fn pretend(at: Option<NSPoint>) {
    STAND_IN.with(|stand_in| stand_in.set(at));
}

fn pretending() -> bool {
    STAND_IN.with(Cell::get).is_some()
}

/// `at` (AppKit, y up) in Quartz's display space (y down from the top of
/// the primary display, `primary_height` tall).
fn quartz_point(at: NSPoint, primary_height: f64) -> NSPoint {
    NSPoint::new(at.x, primary_height - at.y)
}

/// The height of the display Quartz measures from: the first of
/// `NSScreen::screens`, never `mainScreen` (the key window's).
fn primary_height(mtm: MainThreadMarker) -> f64 {
    NSScreen::screens(mtm)
        .iter()
        .next()
        .map_or(0.0, |screen| screen.frame().size.height)
}

/// Holding the system pointer still while the jelly has caught it.
#[derive(Default)]
pub struct Hold {
    at: Option<NSPoint>,
}

impl Hold {
    /// Moves the pointer to `at` and detaches it from the mouse.
    ///
    /// While the live check pretends, only the pretended pointer moves.
    pub fn keep_at(&mut self, mtm: MainThreadMarker, at: NSPoint) {
        if pretending() {
            pretend(Some(at));
            self.at = Some(at);
            return;
        }
        let warp_to = quartz_point(at, primary_height(mtm));
        let _ = CGWarpMouseCursorPosition(warp_to);
        if self.at.is_none() {
            let _ = CGAssociateMouseAndMouseCursorPosition(false);
        }
        self.at = Some(at);
    }

    /// Gives it back (also on quit and on drop).
    pub fn free(&mut self) {
        if self.at.take().is_some() && !pretending() {
            let _ = CGAssociateMouseAndMouseCursorPosition(true);
        }
    }

    pub fn is_holding(&self) -> bool {
        self.at.is_some()
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        self.free();
    }
}

#[cfg(test)]
mod tests {
    use objc2_foundation::NSPoint;

    use super::{Hold, location, pretend, quartz_point};

    #[test]
    fn quartz_counts_down_from_the_primary_top() {
        assert_eq!(
            quartz_point(NSPoint::new(40.0, 0.0), 982.0),
            NSPoint::new(40.0, 982.0)
        );
        assert_eq!(
            quartz_point(NSPoint::new(40.0, 982.0), 982.0),
            NSPoint::new(40.0, 0.0)
        );
        // A display above the primary one has negative Quartz y.
        assert_eq!(
            quartz_point(NSPoint::new(-100.0, 1200.0), 982.0),
            NSPoint::new(-100.0, -218.0)
        );
    }

    #[test]
    fn a_pretended_pointer_is_what_location_gives() {
        pretend(Some(NSPoint::new(12.0, 34.0)));
        assert_eq!(location(), NSPoint::new(12.0, 34.0));
        pretend(None);
    }

    #[test]
    fn a_hold_while_pretending_moves_only_the_pretended_pointer() {
        pretend(Some(NSPoint::new(0.0, 0.0)));
        let mut hold = Hold::default();
        assert!(!hold.is_holding());
        // No real display is touched: the marker is never used on this path.
        // SAFETY: `keep_at` returns before any AppKit call while pretending.
        let mtm = unsafe { objc2::MainThreadMarker::new_unchecked() };
        hold.keep_at(mtm, NSPoint::new(300.0, 40.0));
        assert!(hold.is_holding());
        assert_eq!(location(), NSPoint::new(300.0, 40.0));
        hold.free();
        assert!(!hold.is_holding());
        pretend(None);
    }
}
