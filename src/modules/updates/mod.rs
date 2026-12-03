//! Keeps Wibble up to date with Sparkle 2: "Check for updates…" in the
//! creature's menu, and a switch for the daily check on the Settings page,
//! on by default. The check asks the appcast on wibble.pet whether a newer
//! version is out; it is the only thing Wibble sends over the network
//! unless the AI is on. Sparkle downloads, checks the update's
//! signature and installs it in its own windows.
//!
//! Only an app built by `scripts/bundle.sh` with Sparkle embedded can do
//! it: from the checkout, the module finds no framework, starts nothing and
//! says so on its page. A safe boot loads Sparkle but never starts it.
//!
//! An app that runs from its disk image, or from the temporary copy macOS
//! makes of an app opened before it was moved, cannot be replaced by an
//! update: the page says so, with a button that offers the move to
//! Applications again (the core's, `app::relocate`).

mod sparkle;
mod strings;

#[cfg(test)]
mod tests;

use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::i18n::{Strings, Tr};
use crate::install::Seat;
use crate::module::{
    Control, ControlKey, Gesture, Host, Input, MenuItem, MenuKind, MenuPlace, Module, Page, Part,
    Section, Value,
};
use crate::ui::creature_menu::Glyph;
use sparkle::Found;

/// "Check for updates automatically".
const AUTOMATIC: ControlKey = ControlKey::new("automatic");
/// "Check for updates…" in the menu, and "Check now" on the page.
const CHECK: ControlKey = ControlKey::new("check");

/// "Move to Applications…", while the app runs from where no update can
/// install: the core hears it and asks (`app::relocate`).
pub const MOVE: ControlKey = ControlKey::new("move");

/// Wibble's own version, as `Cargo.toml` and the bundle give it.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The updates module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct UpdatesPrefs {
    /// Sparkle checks about once a day by itself.
    pub(crate) automatic: bool,
}

impl Default for UpdatesPrefs {
    fn default() -> Self {
        Self { automatic: true }
    }
}

/// How Sparkle is looked for: `(automatic, safe boot)` to what was found.
type Finder = Box<dyn FnMut(bool, bool) -> Found>;

pub struct Updates {
    prefs: UpdatesPrefs,
    find: Finder,
    found: Found,
    /// Where the app runs from.
    seat: Seat,
}

impl Updates {
    pub fn new() -> Self {
        Self::with_finder(Box::new(sparkle::find), crate::install::seat())
    }

    fn with_finder(find: Finder, seat: Seat) -> Self {
        Self {
            prefs: UpdatesPrefs::default(),
            find,
            found: Found::Missing,
            seat,
        }
    }

    /// A module as the app opened from its disk image has it, for the
    /// snapshots: no updater is looked for, nothing of this Mac is read.
    #[doc(hidden)]
    pub fn sample_on_disk_image() -> Self {
        Self::with_finder(Box::new(|_, _| Found::Missing), Seat::DiskImage)
    }

    fn save(&self, host: &mut dyn Host) {
        match host.prefs().write(&self.prefs) {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the update settings were not saved: {why}");
                let text = host.tr().with("updates.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
    }

    /// The line that says what this build can do.
    fn status(&self, tr: &Tr) -> String {
        match &self.found {
            Found::Running { .. } => tr.with("updates.say_running", &[("version", VERSION)]),
            Found::Idle { .. } => tr.get("updates.say_safe_boot").to_string(),
            Found::NoKey { .. } => tr.get("updates.say_no_key").to_string(),
            Found::Missing => tr.get("updates.say_missing").to_string(),
            Found::Broken(_) => tr.get("updates.say_broken").to_string(),
        }
    }
}

impl Default for Updates {
    fn default() -> Self {
        Self::new()
    }
}

/// One line on stderr for what a bundle found; nothing from the checkout.
fn log(found: &Found) {
    let line = match found {
        Found::Missing => return,
        Found::Idle { version } => format!("Sparkle {version} loaded, not started (safe boot)"),
        Found::NoKey { version } => {
            format!("Sparkle {version} loaded, not started (no update key in this build)")
        }
        Found::Running { version, .. } => format!("Sparkle {version} started"),
        Found::Broken(why) => format!("Sparkle could not start: {why}"),
    };
    crate::log::warning!("updates: {line}");
}

impl Module for Updates {
    fn id(&self) -> &'static str {
        "updates"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("updates.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<UpdatesPrefs>();
        self.prefs = prefs;
        self.found = (self.find)(self.prefs.automatic, crate::safe_boot::enabled());
        log(&self.found);
        if let Some(why) = why {
            let text = host.tr().with("updates.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        } else if let Found::Broken(why) = &self.found {
            let text = host.tr().with("updates.broken", &[("why", why)]);
            host.problem(Some(text));
        }
    }

    fn poll(&mut self, host: &mut dyn Host, _now: Instant) {
        if let Found::Running { updater, .. } = &mut self.found
            && updater.shown()
        {
            host.gesture(Gesture::Curious);
        }
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        match (input.key, input.value) {
            (AUTOMATIC, Value::Set(on)) => {
                if on == self.prefs.automatic {
                    return;
                }
                self.prefs.automatic = on;
                self.save(host);
                if let Found::Running { updater, .. } = &mut self.found {
                    updater.set_automatic(on);
                }
                host.changed(Part::Settings);
            }
            (CHECK, Value::Press) => {
                if let Found::Running { updater, .. } = &mut self.found {
                    updater.check();
                }
            }
            // The core's to ask: it moves the app and quits.
            (MOVE, Value::Press) if self.seat.is_temporary() => {
                host.show(crate::module::Sheet::Move);
            }
            _ => {}
        }
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut controls = vec![
            Control::Switch {
                key: AUTOMATIC,
                title: tr.get("updates.automatic").to_string(),
                on: self.prefs.automatic,
                about: Some(tr.get("updates.automatic_about").to_string()),
            },
            Control::Say(self.status(tr)),
        ];
        if matches!(self.found, Found::Running { .. }) {
            controls.push(Control::Press {
                key: CHECK,
                title: tr.get("updates.check_now").to_string(),
            });
        }
        // From a disk image or a temporary copy, no update can install.
        if self.seat.is_temporary() {
            controls.push(Control::Action {
                key: MOVE,
                title: tr.get("updates.move_title").to_string(),
                about: Some(tr.get("updates.move_about").to_string()),
                button: tr.get("updates.move").to_string(),
            });
        }
        vec![Section::new(
            Page::Updates,
            tr.get("updates.title"),
            controls,
        )]
    }

    fn menu(&self, tr: &Tr) -> Vec<MenuItem> {
        if !matches!(self.found, Found::Running { .. }) {
            return Vec::new();
        }
        vec![MenuItem {
            key: CHECK,
            title: tr.get("updates.menu").to_string(),
            glyph: Some(Glyph::Icon(crate::module::Icon::Globe)),
            kind: MenuKind::Do,
            place: MenuPlace::More,
        }]
    }
}
