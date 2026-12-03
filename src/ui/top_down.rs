//! A plain view whose y axis points down, so its subviews lay out from the
//! top like the lines of a page.

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::NSView;
use objc2_foundation::NSRect;

define_class!(
    /// An `NSView` whose y grows downward.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleTopDownView"]
    pub struct TopDownView;

    impl TopDownView {
        #[unsafe(method(isFlipped))]
        fn y_grows_down(&self) -> bool {
            true
        }
    }
);

impl TopDownView {
    pub fn new(mtm: MainThreadMarker, frame: NSRect) -> Retained<Self> {
        let view = Self::alloc(mtm).set_ivars(());
        // SAFETY: `initWithFrame:` is NSView's designated initializer, sent
        // once to the object just allocated.
        unsafe { msg_send![super(view), initWithFrame: frame] }
    }
}

#[cfg(test)]
mod tests {
    use objc2::ClassType;

    use super::TopDownView;

    #[test]
    fn the_class_registers() {
        assert_eq!(
            TopDownView::class().name().to_str(),
            Ok("WibbleTopDownView")
        );
    }
}
