//! A target/action object that runs a closure (menu items, buttons).

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::NSMenuItem;

/// The closure a target runs.
pub struct Run(Box<dyn Fn()>);

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleClosureTarget"]
    #[ivars = Run]
    pub struct ClosureTarget;

    impl ClosureTarget {
        #[unsafe(method(fire:))]
        fn fire(&self, _sender: Option<&AnyObject>) {
            (self.ivars().0)();
        }
    }
);

impl ClosureTarget {
    pub fn new(mtm: MainThreadMarker, job: impl Fn() + 'static) -> Retained<Self> {
        let fresh = Self::alloc(mtm).set_ivars(Run(Box::new(job)));
        // SAFETY: NSObject's designated initializer on a fresh allocation.
        unsafe { msg_send![super(fresh), init] }
    }

    /// Sets `item`'s target and action to this object. The item holds its
    /// target weakly: keep the target as long as the item.
    pub fn wire(&self, item: &NSMenuItem) {
        // SAFETY: `fire:` takes one object argument, as an action must, and
        // the caller keeps `self` alive while the item can fire.
        unsafe {
            item.setTarget(Some(self));
            item.setAction(Some(sel!(fire:)));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{ClassType, MainThreadMarker, msg_send};

    use super::ClosureTarget;

    #[test]
    fn the_class_registers() {
        let class = ClosureTarget::class();
        assert_eq!(class.name().to_str(), Ok("WibbleClosureTarget"));
        assert!(class.instance_method(objc2::sel!(fire:)).is_some());
    }

    #[test]
    fn firing_runs_the_closure_each_time() {
        // SAFETY: the target is a plain NSObject subclass that only calls a
        // Rust closure; nothing in this test touches AppKit, so building it
        // on the test thread is sound even though the class asks for the
        // main thread to keep its UI uses there.
        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        let count = Rc::new(Cell::new(0));
        let seen = Rc::clone(&count);
        let target: Retained<ClosureTarget> =
            ClosureTarget::new(mtm, move || seen.set(seen.get() + 1));
        let nobody: Option<&AnyObject> = None;
        // SAFETY: `fire:` takes one optional object and returns nothing.
        unsafe {
            let _: () = msg_send![&*target, fire: nobody];
            let _: () = msg_send![&*target, fire: nobody];
        }
        assert_eq!(count.get(), 2);
    }
}
