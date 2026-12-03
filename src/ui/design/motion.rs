//! Reduce Motion: with it on, loops stop and springs become 120 ms fades
//! (docs/design.md). Read from the system, or forced for a
//! snapshot.

use std::cell::{Cell, RefCell};

use objc2::MainThreadMarker;
use objc2_app_kit::{NSView, NSWorkspace};
use objc2_foundation::NSString;
use objc2_quartz_core::{CAMediaTiming, CATransition, kCATransitionFade};

/// Hears each change of the setting, until it returns false.
type Listener = Box<dyn Fn(bool) -> bool>;

thread_local! {
    static FORCED: Cell<Option<bool>> = const { Cell::new(None) };
    static LISTENERS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
}

/// Whether motion is reduced: the system setting, unless [`force`]d.
pub fn reduced() -> bool {
    FORCED
        .get()
        .unwrap_or_else(|| NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion())
}

/// How long a window takes to cross-fade into another habitat, seconds
/// (docs/design.md, "Habitats": a swap of wibble).
pub const HABITAT_FADE: f64 = 0.45;

/// Cross-fades `view`'s layer from what it shows now to what it is drawn
/// as next, over `seconds` (a fade is kept with Reduce Motion).
pub fn crossfade(view: &NSView, seconds: f64) {
    let Some(layer) = view.layer() else {
        return;
    };
    let fade = CATransition::animation();
    // SAFETY: the transition type constants are immutable statics.
    fade.setType(unsafe { kCATransitionFade });
    fade.setDuration(seconds);
    layer.addAnimation_forKey(&fade, Some(&NSString::from_str("habitat")));
}

/// Forces the setting (a snapshot, a test), or gives it back to the system
/// with `None`.
pub fn force(reduced: Option<bool>) {
    if FORCED.replace(reduced) != reduced {
        notify();
    }
}

/// Runs `listener` with the new setting each time it changes, for as long
/// as it returns true (see `palette::on_change`).
pub fn on_change(_mtm: MainThreadMarker, listener: impl Fn(bool) -> bool + 'static) {
    LISTENERS.with(|listeners| listeners.borrow_mut().push(Box::new(listener)));
}

pub(super) fn notify() {
    let now = reduced();
    let running = LISTENERS.with(|listeners| std::mem::take(&mut *listeners.borrow_mut()));
    let kept: Vec<_> = running
        .into_iter()
        .filter(|listener| listener(now))
        .collect();
    LISTENERS.with(|listeners| {
        let mut listeners = listeners.borrow_mut();
        let added = std::mem::replace(&mut *listeners, kept);
        listeners.extend(added);
    });
}
