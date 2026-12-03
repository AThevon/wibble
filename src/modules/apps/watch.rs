//! When switching apps is worth a look from the creature: a pure state
//! machine fed with the frontmost app's bundle id, tested without a Mac.
//! Kept subtle on purpose: a curious glance now and then, never at every
//! Cmd-Tab.

use std::collections::HashMap;

/// An app not used for this long is new again.
const FRESH_AFTER: u64 = 30 * 60;
/// Between two curious glances from switching apps.
const CURIOUS_EVERY: u64 = 3 * 60;

/// Not apps the user switches to: Wibble itself, the screen saver, the login
/// window, parts of the system that take the focus for a moment.
pub(super) const IGNORED: [&str; 10] = [
    crate::paths::BUNDLE_ID,
    "com.apple.loginwindow",
    "com.apple.ScreenSaver.Engine",
    "com.apple.dock",
    "com.apple.Spotlight",
    "com.apple.systemuiserver",
    "com.apple.controlcenter",
    "com.apple.notificationcenterui",
    "com.apple.SecurityAgent",
    "com.apple.WindowManager",
];

/// Apps where the creature stays calm: calls, presenting, watching. It
/// does not look up when the user switches to them.
const CALM: [&str; 12] = [
    "us.zoom.xos",
    "com.microsoft.teams2",
    "com.microsoft.teams",
    "com.apple.FaceTime",
    "com.cisco.webexmeetingsapp",
    "com.apple.Keynote",
    "com.microsoft.Powerpoint",
    "com.apple.QuickTimePlayerX",
    "com.apple.TV",
    "com.colliderli.iina",
    "org.videolan.vlc",
    "com.apple.PhotoBooth",
];

#[derive(Debug, Default)]
pub(super) struct Watch {
    front: Option<String>,
    /// When each app was last in front.
    seen: HashMap<String, u64>,
    curious_at: Option<u64>,
}

impl Watch {
    /// `app` is in front at `at`: whether it is worth a curious glance, for
    /// an app the user had not used for a while, at most every few minutes.
    pub(super) fn read(&mut self, app: &str, at: u64) -> bool {
        if IGNORED.contains(&app) {
            return false;
        }
        if let Some(front) = &self.front {
            self.seen.insert(front.clone(), at);
        }
        let first = self.front.is_none();
        if self.front.as_deref() == Some(app) {
            return false;
        }
        self.front = Some(app.to_string());
        let fresh = self
            .seen
            .get(app)
            .is_none_or(|&last| at.saturating_sub(last) >= FRESH_AFTER);
        self.seen.insert(app.to_string(), at);
        self.seen
            .retain(|_, last| at.saturating_sub(*last) < FRESH_AFTER);
        let rested = self
            .curious_at
            .is_none_or(|last| at.saturating_sub(last) >= CURIOUS_EVERY);
        if first || !fresh || !rested || CALM.contains(&app) {
            return false;
        }
        self.curious_at = Some(at);
        true
    }
}
