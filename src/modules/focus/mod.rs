//! Follows macOS Focus: while a Focus is on (Do Not Disturb, Work…), or
//! while the user turned Focus mode on by hand, this module holds the
//! `Calm` stance, and lets go when neither is on.
//!
//! macOS gives apps no public way to read the Focus (the Intents API needs an
//! entitlement a locally signed app cannot have), so Wibble looks in two
//! places, every 10 seconds on its own thread: a `focus` file in its
//! Application Support folder that a Shortcuts automation writes `on` or
//! `off` to, and, when Wibble has Full Disk Access, the Focus database macOS
//! keeps; a Focus is on when either says so. Without either, nothing happens
//! and the Settings page says how to set one up. Without Full Disk Access,
//! the database is tried again only every 10 minutes.

pub(crate) mod state;
mod strings;

#[cfg(test)]
mod tests;

use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::access::{self, Access, Permission};
use super::sensing::{self, Sampler, Watcher};
use crate::i18n::{Strings, Tr};
use crate::module::{
    Band, Bubble, Control, ControlKey, Host, Input, Link, MenuItem, MenuKind, MenuPlace, Module,
    Page, Part, Section, Stance, Value,
};
use crate::ui::creature_menu::Glyph;
use state::{Reading, Seen, Watch};

const EVERY: Duration = Duration::from_secs(10);
const FIRST: Duration = Duration::from_secs(5);
/// The file a Shortcuts automation writes `on` or `off` to.
pub(crate) const SIGNAL_FILE: &str = "focus";
/// Where macOS records a Focus turned on by hand (readable with Full Disk
/// Access only), from the home folder.
pub(crate) const ASSERTIONS: &str = "Library/DoNotDisturb/DB/Assertions.json";
/// Refused (no Full Disk Access), the database is tried again this late.
const DENIED_RETRY: Duration = Duration::from_secs(10 * 60);

/// "Quiet during a Focus".
const FOLLOW: ControlKey = ControlKey::new("follow_system");
/// "Focus mode", in the creature's menu.
const FOCUS_NOW: ControlKey = ControlKey::new("focus_now");

/// The focus module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct FocusPrefs {
    /// Calm while macOS says a Focus is on.
    pub(crate) follow_system: bool,
    /// Focus mode turned on by hand, from the creature's menu or Settings,
    /// whatever macOS says.
    pub(crate) manual: bool,
}

impl Default for FocusPrefs {
    fn default() -> Self {
        Self {
            follow_system: true,
            manual: false,
        }
    }
}

pub struct Focus {
    prefs: FocusPrefs,
    watcher: Watcher<Reading>,
    watch: Watch,
    /// Where the last reading came from, for the Settings page.
    seen: Option<Seen>,
    /// Whether it holds the `Calm` stance.
    holds_calm: bool,
}

impl Focus {
    /// The module; nothing is read before `poll` finds its switch on.
    pub fn new() -> Self {
        let watcher = Watcher::new(|| {
            let signal = sensing::support_dir()?.join(SIGNAL_FILE);
            let assertions =
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(ASSERTIONS));
            sensing::may_watch().then(|| {
                let mut database = assertions.map(Database::new);
                Sampler::every("focus", FIRST, EVERY, move || {
                    let signal = std::fs::read_to_string(&signal).ok();
                    let database = database.as_mut().and_then(Database::read);
                    Some(state::reading(signal.as_deref(), database.as_deref()))
                })
            })
        });
        Self::with_watcher(watcher)
    }

    fn with_watcher(watcher: Watcher<Reading>) -> Self {
        Self {
            prefs: FocusPrefs::default(),
            watcher,
            watch: Watch::default(),
            seen: None,
            holds_calm: false,
        }
    }

    /// Holds `Calm` while Focus mode is on by hand, or macOS's Focus is
    /// followed and on; lets go otherwise.
    fn hold(&mut self, host: &mut dyn Host) {
        let calm = self.prefs.manual || (self.prefs.follow_system && self.watch.is_on());
        if calm != self.holds_calm {
            self.holds_calm = calm;
            host.stance(calm.then_some(Stance::Calm));
        }
    }

    /// What Wibble sees of the Focus, once it read something.
    fn seen_note(&self, tr: &Tr) -> Option<String> {
        let key = match self.seen? {
            Seen::Signal => "focus.seen_signal",
            Seen::Database => "focus.seen_database",
            Seen::Both => "focus.seen_both",
            Seen::Nothing => "focus.seen_nothing",
        };
        Some(tr.get(key).to_string())
    }

    /// Focus mode by hand, on or off.
    fn focus_now(&mut self, on: bool, host: &mut dyn Host) {
        self.prefs.manual = on;
        host.changed(Part::Menu);
    }

    /// Focus mode now, in words, then the button that changes it.
    fn save(&self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        match saved {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the focus settings were not saved: {why}");
                let text = host.tr().with("focus.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
        host.changed(Part::Settings);
    }
}

impl Default for Focus {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for Focus {
    fn id(&self) -> &'static str {
        "focus"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("focus.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<FocusPrefs>();
        self.prefs = prefs;
        if let Some(why) = why {
            let text = host.tr().with("focus.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
        self.hold(host);
    }

    fn poll(&mut self, host: &mut dyn Host, _now: Instant) {
        for reading in self.watcher.readings(self.prefs.follow_system) {
            if self.seen != Some(reading.value.seen) {
                self.seen = Some(reading.value.seen);
                host.changed(Part::Settings);
            }
            if self.watch.read(reading.value.on).is_some() && !self.prefs.manual {
                // The Settings page says whether macOS's Focus keeps it calm.
                host.changed(Part::Settings);
            }
        }
        self.hold(host);
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        match (input.key, input.value) {
            (FOLLOW, Value::Set(on)) => {
                self.prefs.follow_system = on;
                if !on {
                    self.watch.stop();
                    self.seen = None;
                }
            }
            (FOCUS_NOW, Value::Set(on)) => self.focus_now(on, host),
            (access::OPEN, Value::Press) => {
                access::open(Permission::FullDisk);
                return;
            }
            _ => return,
        }
        self.hold(host);
        self.save(host);
    }

    /// Whether a Focus keeps it calm now: by hand, or macOS's while it is
    /// followed.
    fn readings(&self) -> Vec<crate::module::watch::Reading> {
        let calm = self.prefs.manual || (self.prefs.follow_system && self.watch.is_on());
        vec![crate::module::watch::Reading::Focus(calm)]
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let notes = if self.prefs.follow_system {
            self.seen_note(tr).into_iter().collect()
        } else {
            Vec::new()
        };
        let mut section = sensing::switch_section(
            tr.get("focus.title").to_string(),
            FOLLOW,
            tr.get("focus.follow").to_string(),
            self.prefs.follow_system,
            Some(tr.with("focus.follow_about", &[])),
            notes,
        )
        .with_bubble(FOLLOW, Bubble::Hush)
        .in_band(Band::Quiet);
        // Focus mode by hand works whatever macOS says: following its
        // Focus is no main switch, and the button always shows.
        section.main = None;
        // Without Full Disk Access the database stays closed: its page of
        // System Settings, by what Wibble sees.
        if self.prefs.follow_system && self.seen == Some(Seen::Nothing) {
            section.controls.push(Control::Press {
                key: access::OPEN,
                title: tr.get("core.access.open").to_string(),
            });
        }
        // Its Focus by hand is in the creature's menu, with the actions.
        let state = match self.seen.filter(|_| self.prefs.follow_system) {
            Some(Seen::Database | Seen::Both) => Some(Access::Granted),
            Some(Seen::Signal | Seen::Nothing) => Some(Access::Denied),
            None => None,
        };
        // It has no tile: the link goes to its line of reactions.
        let permission = access::section(
            tr,
            Permission::FullDisk,
            state,
            tr.get("focus.title"),
            Link::Page(Page::Reactions),
        );
        vec![section, permission]
    }

    fn menu(&self, tr: &Tr) -> Vec<MenuItem> {
        vec![MenuItem {
            key: FOCUS_NOW,
            title: tr.get("focus.menu").to_string(),
            glyph: Some(Glyph::Focus),
            kind: MenuKind::Switch(self.prefs.manual),
            place: MenuPlace::Itself,
        }]
    }
}

/// macOS's Focus database, read until it is refused: then left alone for a
/// while (without Full Disk Access, every read is refused).
struct Database {
    path: PathBuf,
    retry_at: Option<Instant>,
}

impl Database {
    fn new(path: PathBuf) -> Self {
        Self {
            path,
            retry_at: None,
        }
    }

    fn read(&mut self) -> Option<String> {
        if self.retry_at.is_some_and(|at| Instant::now() < at) {
            return None;
        }
        self.retry_at = None;
        match std::fs::read_to_string(&self.path) {
            Ok(text) => Some(text),
            Err(error) => {
                if error.kind() == ErrorKind::PermissionDenied {
                    self.retry_at = Some(Instant::now() + DENIED_RETRY);
                }
                None
            }
        }
    }
}
