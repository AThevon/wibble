//! When a call starts and ends, from readings of the devices: a pure state
//! machine, tested without a Mac.

use crate::modules::sensing::Debounce;

/// A device must run this long before it counts as a call (dictation, a
/// quick voice message, an app probing the microphone do not).
const STARTS_AFTER: u64 = 5;
/// Both must be off this long before the call counts as over (a camera
/// switched off and on again, a device change mid-call).
const ENDS_AFTER: u64 = 15;
/// Readings the Mac could not make, in a row, that end a call: the creature
/// must not stay quiet on a call it can no longer see.
const UNKNOWN_ENDS_AFTER: u32 = 5;

/// macOS's own listeners, which open the microphone now and then with no
/// call at all (the "Hey Siri" and dictation listener): never a call. Matched
/// on a user's id (bundle id, or process name without one).
const SYSTEM_LISTENERS: [&str; 3] = [
    "corespeechd",
    "com.apple.corespeechd",
    "com.apple.CoreSpeech",
];

/// An app recording from a microphone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct User {
    /// Its bundle id, or its process name without one: what "ignore" keeps.
    pub(crate) id: String,
    /// Its name for people; empty when nothing names it.
    pub(crate) name: String,
}

/// Whether a microphone records, and which apps do (empty when the Mac
/// cannot say, before macOS 14.2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Mic {
    pub(crate) in_use: bool,
    pub(crate) users: Vec<User>,
}

/// One reading: whether each kind of device is in use; `None` when the Mac
/// could not tell.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Devices {
    pub(crate) microphone: Option<Mic>,
    pub(crate) camera: Option<bool>,
}

impl Devices {
    /// In use, not counting the apps `ignored` nor macOS's own listeners,
    /// or `None` when neither could be read.
    pub(crate) fn in_use(&self, ignored: &[String]) -> Option<bool> {
        let mic = self.microphone.as_ref().map(|mic| {
            mic.in_use
                && (mic.users.is_empty()
                    || mic.users.iter().any(|user| {
                        !ignored.contains(&user.id) && !SYSTEM_LISTENERS.contains(&user.id.as_str())
                    }))
        });
        match (mic, self.camera) {
            (None, None) => None,
            (mic, camera) => Some(mic == Some(true) || camera == Some(true)),
        }
    }
}

/// Whether the Mac is in a call, as readings come.
#[derive(Debug)]
pub(super) struct Watch {
    call: Debounce<bool>,
    /// When the call under way started, for the Settings page.
    since: Option<u64>,
    /// Readings the Mac could not make, in a row.
    unknown: u32,
}

impl Default for Watch {
    fn default() -> Self {
        Self {
            call: Debounce::new(false),
            since: None,
            unknown: 0,
        }
    }
}

impl Watch {
    /// A reading at `at`, `in_use` from `Devices::in_use`: `Some(true)` when
    /// a call starts, `Some(false)` when it ends, `None` when nothing changes.
    pub(super) fn read(&mut self, in_use: Option<bool>, at: u64) -> Option<bool> {
        let Some(in_use) = in_use else {
            self.unknown += 1;
            let lost = self.unknown >= UNKNOWN_ENDS_AFTER && self.since.is_some();
            return lost.then(|| self.stop()).flatten();
        };
        self.unknown = 0;
        let hold = if in_use { STARTS_AFTER } else { ENDS_AFTER };
        let settled = self.call.settle(in_use, at, hold)?;
        self.since = settled.then(|| at.saturating_sub(STARTS_AFTER));
        Some(settled)
    }

    /// Whether a call is under way.
    pub(super) fn in_call(&self) -> bool {
        *self.call.shown()
    }

    /// When the call under way started, if one is.
    pub(super) fn since(&self) -> Option<u64> {
        self.since
    }

    /// Watching stops: `Some(false)` when that ends a call under way.
    pub(super) fn stop(&mut self) -> Option<bool> {
        let was_in_call = self.in_call();
        self.call.reset(false);
        self.since = None;
        self.unknown = 0;
        was_in_call.then_some(false)
    }
}
