//! Glances at what the user does: when they switch to an app they had not
//! used for half an hour, the creature looks around, curious (`Curious`),
//! at most every few minutes. It stays calm for calls, slides and videos,
//! and Wibble itself never counts.
//!
//! The frontmost app is read from `NSWorkspace` every 2 seconds, in `poll`:
//! a property AppKit keeps current on the main thread, so the read is
//! instant. Only its bundle id is used, never a window title, and whether
//! it says it is a game (the games module's `front::read`): a game is the
//! games module's to handle, never worth a glance.

mod strings;
mod watch;

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use objc2_app_kit::NSWorkspace;
use serde::{Deserialize, Serialize};

use super::sensing;
use crate::i18n::{Strings, Tr};
use crate::module::{Band, Bubble, ControlKey, Gesture, Host, Input, Module, Part, Section, Value};
use watch::Watch;

const EVERY: Duration = Duration::from_secs(2);

/// The switch.
const ON: ControlKey = ControlKey::new("on");

/// The apps module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct AppsPrefs {
    pub(crate) on: bool,
}

impl Default for AppsPrefs {
    fn default() -> Self {
        Self { on: true }
    }
}

/// Reads the frontmost app's bundle id.
type Front = Box<dyn FnMut() -> Option<String>>;

pub struct Apps {
    prefs: AppsPrefs,
    front: Front,
    every: Duration,
    /// When the app in front is read next; `None` before the first poll.
    next_at: Option<Instant>,
    watch: Watch,
}

impl Apps {
    /// The module; it reads nothing before `poll` finds its switch on.
    pub fn new() -> Self {
        let front: Front = Box::new(|| {
            if sensing::may_watch() {
                front_but_games()
            } else {
                None
            }
        });
        Self::with(front, EVERY)
    }

    fn with(front: Front, every: Duration) -> Self {
        Self {
            prefs: AppsPrefs::default(),
            front,
            every,
            next_at: None,
            watch: Watch::default(),
        }
    }

    fn save(&self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        match saved {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the apps settings were not saved: {why}");
                let text = host.tr().with("apps.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
        host.changed(Part::Settings);
    }
}

impl Default for Apps {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for Apps {
    fn id(&self) -> &'static str {
        "apps"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("apps.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<AppsPrefs>();
        self.prefs = prefs;
        if let Some(why) = why {
            let text = host.tr().with("apps.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
    }

    fn poll(&mut self, host: &mut dyn Host, now: Instant) {
        if !self.prefs.on {
            return;
        }
        // The first read waits one interval, as every later one.
        let due = *self.next_at.get_or_insert(now + self.every);
        if now < due {
            return;
        }
        self.next_at = Some(now + self.every);
        if let Some(app) = (self.front)()
            && self.watch.read(&app, sensing::now_secs())
        {
            host.gesture(Gesture::Curious);
        }
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        let (ON, Value::Set(on)) = (input.key, input.value) else {
            return;
        };
        self.prefs.on = on;
        // Back on, it starts afresh: what it saw before is old news.
        self.watch = Watch::default();
        self.next_at = None;
        self.save(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        vec![
            sensing::switch_section(
                tr.get("apps.title").to_string(),
                ON,
                tr.get("apps.on").to_string(),
                self.prefs.on,
                Some(tr.get("apps.on_about").to_string()),
                Vec::new(),
            )
            .with_bubble(ON, Bubble::Look)
            .in_band(Band::Reacts),
        ]
    }
}

/// Whether `app` (a bundle id) is not an app the user switches to: Wibble
/// itself, the screen saver, the login window, parts of the system that
/// take the focus for a moment.
pub(crate) fn passing(app: &str) -> bool {
    watch::IGNORED.contains(&app)
}

/// The frontmost app's bundle id, unless it is a game or has none: a game
/// coming in front is no news to look up at.
fn front_but_games() -> Option<String> {
    let front = super::games::front::read()?;
    (front.bundled && front.declared.is_none()).then_some(front.id)
}

/// The frontmost app's bundle id, if it has one.
pub(crate) fn frontmost() -> Option<String> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    Some(app.bundleIdentifier()?.to_string())
}
