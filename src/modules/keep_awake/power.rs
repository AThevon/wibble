//! Keeping the Mac awake: an IOKit power assertion that stops the display,
//! and so the Mac, from sleeping while nobody touches it. Behind a trait so
//! tests never hold a real one.

use std::ffi::c_void;

use objc2_core_foundation::CFString;

/// Takes and lets go of the "stay awake" assertion.
pub(crate) trait Power {
    /// Keeps the Mac and its display awake: the assertion's id, or why not.
    fn hold(&mut self) -> Result<u32, String>;
    /// Lets the Mac sleep as usual again.
    fn release(&mut self, id: u32);
    /// The Mac runs on a battery that is getting low (macOS's own early
    /// warning: about a fifth left, or less).
    fn battery_low(&self) -> bool {
        false
    }
}

/// Holds nothing: for the window snapshots, which never keep the Mac up.
pub(crate) struct Pretend;

impl Power for Pretend {
    fn hold(&mut self) -> Result<u32, String> {
        Ok(1)
    }

    fn release(&mut self, _id: u32) {}
}

/// `kIOPSLowBatteryWarningEarly`: on battery, about 22% left or less.
const WARNING_EARLY: i32 = 2;

/// `kIOPMAssertPreventUserIdleDisplaySleep`: the display stays on, and the
/// Mac with it.
const KIND: &str = "PreventUserIdleDisplaySleep";
/// What `pmset -g assertions` shows.
const REASON: &str = "Wibble keeps the Mac awake";
/// `kIOPMAssertionLevelOn`.
const LEVEL_ON: u32 = 255;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPMAssertionCreateWithName(
        kind: *const c_void,
        level: u32,
        name: *const c_void,
        id: *mut u32,
    ) -> i32;
    fn IOPMAssertionRelease(id: u32) -> i32;
    fn IOPSGetBatteryWarningLevel() -> i32;
}

/// The real assertion, from IOKit. One call to the power daemon each way.
pub(crate) struct IoKit;

impl Power for IoKit {
    fn hold(&mut self) -> Result<u32, String> {
        let kind = CFString::from_str(KIND);
        let reason = CFString::from_str(REASON);
        let kind_ptr: *const CFString = &*kind;
        let reason_ptr: *const CFString = &*reason;
        let mut id = 0u32;
        // SAFETY: both strings live through the call, and `id` is writable.
        let status = unsafe {
            IOPMAssertionCreateWithName(kind_ptr.cast(), LEVEL_ON, reason_ptr.cast(), &mut id)
        };
        if status == 0 {
            Ok(id)
        } else {
            Err(format!("IOKit error {status:#x}"))
        }
    }

    fn release(&mut self, id: u32) {
        // SAFETY: `id` came from `hold` and is released once.
        let status = unsafe { IOPMAssertionRelease(id) };
        if status != 0 {
            crate::log::warning!("the keep awake assertion was not released: {status:#x}");
        }
    }

    fn battery_low(&self) -> bool {
        // SAFETY: a plain query of the power daemon, no arguments.
        unsafe { IOPSGetBatteryWarningLevel() >= WARNING_EARLY }
    }
}
