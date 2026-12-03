//! A window delegate that runs closures: told when the window stops being key.

use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::{NSObject, ProtocolObject};
use objc2::{DefinedClass, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSWindow, NSWindowDelegate};
use objc2_foundation::{NSNotification, NSObjectProtocol};

/// The closures a watch runs.
pub struct Watched {
    on_resign: Rc<dyn Fn()>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleWindowWatch"]
    #[ivars = Watched]
    pub struct WindowWatch;

    unsafe impl NSObjectProtocol for WindowWatch {}

    unsafe impl NSWindowDelegate for WindowWatch {
        #[unsafe(method(windowDidResignKey:))]
        fn lost_keys(&self, _note: &NSNotification) {
            let run = Rc::clone(&self.ivars().on_resign);
            run();
        }
    }
);

impl WindowWatch {
    /// Watches `window`; the caller keeps what it returns (a window holds
    /// its delegate weakly).
    pub fn watch(window: &NSWindow, on_resign: Rc<dyn Fn()>) -> Retained<Self> {
        let fresh = Self::alloc(window.mtm()).set_ivars(Watched { on_resign });
        // SAFETY: NSObject's designated initializer on a fresh allocation.
        let watch: Retained<Self> = unsafe { msg_send![super(fresh), init] };
        window.setDelegate(Some(ProtocolObject::from_ref(&*watch)));
        watch
    }
}

#[cfg(test)]
mod tests {
    use objc2::{ClassType, sel};

    use super::WindowWatch;

    #[test]
    fn the_class_registers_as_a_window_delegate() {
        let class = WindowWatch::class();
        assert_eq!(class.name().to_str(), Ok("WibbleWindowWatch"));
        assert!(class.instance_method(sel!(windowDidResignKey:)).is_some());
        let delegate = objc2::runtime::AnyProtocol::get(c"NSWindowDelegate");
        assert!(delegate.is_some_and(|p| class.conforms_to(p)));
    }
}
