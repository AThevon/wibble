//! macOS's login item for the app itself: `SMAppService.mainApp`
//! (ServiceManagement, macOS 13 and later), reached through the
//! Objective-C runtime. Registering it adds Wibble to System Settings ›
//! General › Login Items; no helper, no file written by Wibble.
//!
//! Only the app in an Applications folder is ever registered
//! ([`allowed`]): a build from the checkout, a test, an example, a safe
//! boot or a run with its own support folder never reaches macOS here.

use std::path::Path;
use std::sync::OnceLock;

use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::{NSBundle, NSError, NSString};

use crate::install::Seat;

/// What macOS says of the login item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Status {
    /// Not registered: Wibble does not open at login.
    Off,
    /// Registered and allowed: it opens at login.
    On,
    /// Registered, but the user must allow it in System Settings first.
    NeedsApproval,
    /// macOS does not find the app as one it can open at login. It may
    /// answer so for an app it was never asked to open, too: the switch
    /// reads off, and asking is what tells.
    NotFound,
}

impl Status {
    /// `SMAppServiceStatus`, by its raw value; an unknown one reads as
    /// not found.
    pub(crate) fn from_raw(raw: isize) -> Status {
        match raw {
            0 => Status::Off,
            1 => Status::On,
            2 => Status::NeedsApproval,
            _ => Status::NotFound,
        }
    }

    /// Whether the user asked for it (allowed yet or not).
    pub(crate) fn asked(self) -> bool {
        matches!(self, Status::On | Status::NeedsApproval)
    }
}

/// The login item, as the module uses it.
pub(crate) trait Service {
    fn status(&self) -> Status;
    /// Asks macOS to open the app at login.
    fn register(&mut self) -> Result<(), String>;
    /// Asks macOS not to any more.
    fn unregister(&mut self) -> Result<(), String>;
    /// Opens System Settings on Login Items.
    fn open_settings(&self);
}

/// A login item that only answers what it was made with: for the
/// snapshots, where nothing of this Mac is read or changed.
pub(crate) struct Fixed(pub(crate) Status);

impl Service for Fixed {
    fn status(&self) -> Status {
        self.0
    }

    fn register(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn unregister(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn open_settings(&self) {}
}

/// Whether this launch may touch the login item at all: the app in an
/// Applications folder, on a launch that is not a safe boot nor a run
/// with its own support folder.
pub(crate) fn allowed(seat: Seat, safe_boot: bool, support_moved: bool) -> bool {
    seat == Seat::Installed && !safe_boot && !support_moved
}

/// The real one.
#[derive(Default)]
pub(crate) struct System;

const FRAMEWORK: &str = "/System/Library/Frameworks/ServiceManagement.framework";
const CLASS: &std::ffi::CStr = c"SMAppService";

/// `SMAppService`, its framework loaded once.
fn class() -> Option<&'static AnyClass> {
    static LOADED: OnceLock<bool> = OnceLock::new();
    let loaded = *LOADED.get_or_init(|| {
        if !Path::new(FRAMEWORK).is_dir() {
            return false;
        }
        NSBundle::bundleWithPath(&NSString::from_str(FRAMEWORK))
            // SAFETY: a system framework; loading it only registers its
            // classes.
            .is_some_and(|bundle| unsafe { bundle.loadAndReturnError() }.is_ok())
    });
    if !loaded {
        return None;
    }
    AnyClass::get(CLASS)
}

/// `SMAppService.mainApp`, when this launch may reach it.
fn main_app() -> Option<Retained<AnyObject>> {
    if !allowed(
        crate::install::seat(),
        crate::safe_boot::enabled(),
        crate::paths::support_moved(),
    ) {
        return None;
    }
    let class = class()?;
    // SAFETY: `+[SMAppService mainAppService]`, never nil.
    Some(unsafe { msg_send![class, mainAppService] })
}

fn describe(error: &NSError) -> String {
    error.localizedDescription().to_string()
}

impl Service for System {
    fn status(&self) -> Status {
        let Some(service) = main_app() else {
            return Status::NotFound;
        };
        // SAFETY: `-[SMAppService status]`, an `NSInteger` enum.
        let raw: isize = unsafe { msg_send![&*service, status] };
        Status::from_raw(raw)
    }

    fn register(&mut self) -> Result<(), String> {
        let service = main_app().ok_or("not the app in Applications")?;
        // SAFETY: `-[SMAppService registerAndReturnError:]`.
        let done: Result<(), Retained<NSError>> =
            unsafe { msg_send![&*service, registerAndReturnError: _] };
        done.map_err(|error| describe(&error))
    }

    fn unregister(&mut self) -> Result<(), String> {
        let service = main_app().ok_or("not the app in Applications")?;
        // SAFETY: `-[SMAppService unregisterAndReturnError:]`.
        let done: Result<(), Retained<NSError>> =
            unsafe { msg_send![&*service, unregisterAndReturnError: _] };
        done.map_err(|error| describe(&error))
    }

    fn open_settings(&self) {
        if main_app().is_none() {
            return;
        }
        if let Some(class) = class() {
            // SAFETY: `+[SMAppService openSystemSettingsLoginItems]`.
            let () = unsafe { msg_send![class, openSystemSettingsLoginItems] };
        }
    }
}
