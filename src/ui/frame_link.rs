//! The display's frames: a `CADisplayLink` on one screen calls back once
//! for each frame it is about to show, at the rate asked.
//!
//! A timer at 1/60 s is not in step with the display: it fires a
//! millisecond or two early or late and drifts against the refresh, so now
//! and then a picture stays for two refreshes and the next one is skipped
//! (judder). The link fires in step with the refresh, and says when the
//! frame being prepared will show ([`Frame::target`]): what moves is
//! advanced by the time between two such moments, exactly one period for
//! each picture.
//!
//! The link is the screen's (`NSScreen.displayLinkWithTarget:selector:`,
//! macOS 14), not a view's: a view's link stops while its window is hidden
//! or covered, and the app's tick runs more than one window.

use std::cell::Cell;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, sel};
use objc2_app_kit::NSScreen;
use objc2_foundation::{NSObject, NSRunLoop, NSRunLoopCommonModes};
use objc2_quartz_core::{CADisplayLink, CAFrameRateRange};

/// A frame the display is about to show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// When it will show, seconds on `CACurrentMediaTime`'s clock.
    pub target: f64,
}

/// What the link's target holds.
pub struct LinkState {
    on_frame: Box<dyn Fn(Frame)>,
    /// Frames a second asked for.
    hz: Cell<f64>,
    /// The target time of the last frame passed on.
    last: Cell<Option<f64>>,
}

define_class!(
    /// The object a display link calls: it passes the frame on.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleFrameLinkTarget"]
    #[ivars = LinkState]
    pub struct FrameTarget;

    impl FrameTarget {
        #[unsafe(method(frame:))]
        fn frame(&self, link: &CADisplayLink) {
            // What it calls may drop the `FrameLink` (the creature went to
            // another display, the app quits): held here, this object and
            // the closure that is running outlive the call.
            let _held: Retained<Self> = self.retain();
            let state = self.ivars();
            let target = link.targetTimestamp();
            if !is_due(state.last.get(), target, state.hz.get()) {
                return;
            }
            state.last.set(Some(target));
            (state.on_frame)(Frame { target });
        }
    }
);

/// Whether the frame showing at `target` is one to pass on at `hz` frames a
/// second, the last one passed on having shown at `last`. A link asked for
/// half its display's rate gives every other frame by itself; should it
/// give them all (a display that does not take the rate asked), the ones
/// that come too soon are dropped here, which keeps every other one all
/// the same.
fn is_due(last: Option<f64>, target: f64, hz: f64) -> bool {
    match last {
        Some(last) if target >= last => target - last >= 0.75 / hz,
        // The first one, or the clock went back.
        _ => true,
    }
}

/// A display link running on one screen. It stops when dropped, which its
/// own callback may do: the target holds itself for the length of a call.
pub struct FrameLink {
    link: Retained<CADisplayLink>,
    target: Retained<FrameTarget>,
}

impl FrameLink {
    /// Calls `on_frame` on the main thread for the frames of `screen`, `hz`
    /// of them a second, also while a menu tracks or a window is dragged.
    pub fn on(
        mtm: MainThreadMarker,
        screen: &NSScreen,
        hz: f64,
        on_frame: impl Fn(Frame) + 'static,
    ) -> Self {
        let blank = FrameTarget::alloc(mtm).set_ivars(LinkState {
            on_frame: Box::new(on_frame),
            hz: Cell::new(hz),
            last: Cell::new(None),
        });
        // SAFETY: `init` is how an NSObject starts; this one was just
        // allocated and is initialised only here.
        let target: Retained<FrameTarget> = unsafe { msg_send![super(blank), init] };
        let object: &AnyObject = &target;
        // SAFETY: the target answers `frame:` with a display link, as the
        // link calls it.
        let link = unsafe { screen.displayLinkWithTarget_selector(object, sel!(frame:)) };
        link.setPreferredFrameRateRange(range(hz));
        // SAFETY: the main thread's run loop, in the common modes, a
        // constant Foundation defines.
        unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
        Self { link, target }
    }

    /// `hz` frames a second from now on.
    pub fn set_rate(&self, hz: f64) {
        let state = self.target.ivars();
        if state.hz.get() != hz {
            state.hz.set(hz);
            self.link.setPreferredFrameRateRange(range(hz));
        }
    }

    pub fn rate(&self) -> f64 {
        self.target.ivars().hz.get()
    }

    /// Stops calling back, or starts again.
    pub fn set_paused(&self, paused: bool) {
        if self.link.isPaused() != paused {
            self.link.setPaused(paused);
            // The next frame is a first one: no gap to measure across a pause.
            self.target.ivars().last.set(None);
        }
    }

    pub fn is_paused(&self) -> bool {
        self.link.isPaused()
    }
}

impl Drop for FrameLink {
    fn drop(&mut self) {
        // Out of the run loop, and it lets go of its target.
        self.link.invalidate();
    }
}

/// Exactly `hz` frames a second.
fn range(hz: f64) -> CAFrameRateRange {
    let hz = hz as f32;
    CAFrameRateRange {
        minimum: hz,
        maximum: hz,
        preferred: hz,
    }
}

#[cfg(test)]
mod tests {
    use objc2::{ClassType, sel};

    use super::{FrameTarget, is_due};

    #[test]
    fn the_target_class_registers_with_its_selector() {
        let class = FrameTarget::class();
        assert_eq!(class.name().to_str(), Ok("WibbleFrameLinkTarget"));
        assert!(class.instance_method(sel!(frame:)).is_some());
    }

    #[test]
    fn a_link_that_gives_every_frame_is_thinned_to_the_rate_asked() {
        // A 60 Hz display, 30 asked: every other frame, evenly.
        let mut last = None;
        let mut passed = Vec::new();
        for frame in 0..12 {
            let target = 100.0 + f64::from(frame) / 60.0;
            if is_due(last, target, 30.0) {
                last = Some(target);
                passed.push(frame);
            }
        }
        assert_eq!(passed, [0, 2, 4, 6, 8, 10]);
        // 60 asked on a 120 Hz display, and all of them at the display's rate.
        let count = |display: f64, hz: f64| {
            let mut last = None;
            (0..240)
                .filter(|frame| {
                    let target = f64::from(*frame) / display;
                    let due = is_due(last, target, hz);
                    if due {
                        last = Some(target);
                    }
                    due
                })
                .count()
        };
        assert_eq!(count(120.0, 60.0), 120);
        assert_eq!(count(60.0, 60.0), 240);
        assert_eq!(count(50.0, 25.0), 120);
    }

    #[test]
    fn the_first_frame_and_one_after_the_clock_went_back_pass() {
        assert!(is_due(None, 5.0, 60.0));
        assert!(is_due(Some(5.0), 1.0, 60.0));
        assert!(!is_due(Some(5.0), 5.001, 60.0));
    }
}
