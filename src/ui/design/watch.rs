//! Hears the system change under the design: the app's appearance (light or
//! dark) and the Reduce Motion setting, and tells the palette's and the
//! motion's listeners.

use std::cell::RefCell;
use std::ffi::c_void;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSWorkspace, NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification,
};
use objc2_foundation::{
    NSKeyValueObservingOptions, NSNotification, NSObjectNSKeyValueObserverRegistration, NSString,
};

use super::{motion, palette};

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleDesignWatcher"]
    pub struct Watcher;

    impl Watcher {
        #[unsafe(method(observeValueForKeyPath:ofObject:change:context:))]
        fn observe(
            &self,
            _key_path: Option<&NSString>,
            _object: Option<&AnyObject>,
            _change: Option<&AnyObject>,
            _context: *mut c_void,
        ) {
            palette::notify();
        }

        #[unsafe(method(displayOptionsChanged:))]
        fn display_options_changed(&self, _notification: &NSNotification) {
            motion::notify();
            palette::contrast_changed();
        }
    }
);

thread_local! {
    static WATCHER: RefCell<Option<Retained<Watcher>>> = const { RefCell::new(None) };
}

impl Watcher {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        // SAFETY: `init` runs once, on memory just allocated for this object.
        unsafe { msg_send![super(this), init] }
    }
}

/// Starts listening, once; the watcher lives as long as the app.
pub fn start(mtm: MainThreadMarker) {
    if WATCHER.with(|watcher| watcher.borrow().is_some()) {
        return;
    }
    let watcher = Watcher::new(mtm);
    let app = NSApplication::sharedApplication(mtm);
    // SAFETY: the watcher implements the KVO callback and is never freed, so
    // it never needs removing; no context pointer is passed.
    unsafe {
        app.addObserver_forKeyPath_options_context(
            &watcher,
            &NSString::from_str("effectiveAppearance"),
            NSKeyValueObservingOptions::New,
            std::ptr::null_mut(),
        );
        NSWorkspace::sharedWorkspace()
            .notificationCenter()
            .addObserver_selector_name_object(
                &watcher,
                sel!(displayOptionsChanged:),
                Some(NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification),
                None,
            );
    }
    WATCHER.with(|kept| kept.replace(Some(watcher)));
}

#[cfg(test)]
mod tests {
    use objc2::{ClassType, sel};

    use super::Watcher;

    #[test]
    fn the_watcher_class_registers_with_its_callbacks() {
        let class = Watcher::class();
        assert_eq!(class.name().to_str(), Ok("WibbleDesignWatcher"));
        assert!(
            class
                .instance_method(sel!(observeValueForKeyPath:ofObject:change:context:))
                .is_some()
        );
        assert!(
            class
                .instance_method(sel!(displayOptionsChanged:))
                .is_some()
        );
    }
}
