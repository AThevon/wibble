//! Notices when the user steps away and comes back, from how long the
//! keyboard, mouse and trackpad have been still: once the user has been
//! away a few minutes this module holds the `Away` stance (the creature
//! yawns and dozes off), and lets go when they are back (it wakes). Late at
//! night it yawns now and then while the user keeps working, and may say
//! so at the first yawn of the night. The away
//! switch is the module's main switch: off, nothing is read at all. No permission
//! is needed: macOS tells any app how long input has been idle, not what
//! was typed.

mod strings;
mod watch;

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};
use serde::{Deserialize, Serialize};

use super::sensing::{self, Sampler, Watcher};
use crate::i18n::{Strings, Tr};
use crate::module::{
    Band, Bubble, Control, ControlKey, Gesture, Host, Input, Module, Page, Part, Remark, Section,
    Stance, Value,
};
use watch::Watch;

/// How often the idle time is read. Cheap: one call into the window server.
const EVERY: Duration = Duration::from_secs(3);
const DEFAULT_AWAY_MINUTES: u64 = 5;
/// The first late yawn of a night is said out loud; the next night's comes
/// at least this long after.
const NIGHT: u64 = 12 * 3600;

/// "Doze off when I step away, wake when I'm back".
const AWAY: ControlKey = ControlKey::new("away");
/// "Yawn late at night", while `AWAY` is on.
const LATE: ControlKey = ControlKey::new("late");

/// The presence module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct PresencePrefs {
    /// Doze off when the user is away, wake when they are back.
    pub(crate) away: bool,
    /// Yawn now and then late at night.
    pub(crate) late: bool,
}

impl Default for PresencePrefs {
    fn default() -> Self {
        Self {
            away: true,
            late: true,
        }
    }
}

pub struct Presence {
    prefs: PresencePrefs,
    watcher: Watcher<f64>,
    watch: Watch,
    /// Whether it holds the `Away` stance.
    holds_away: bool,
    /// When the first late yawn of the last night was said.
    said_late: Option<u64>,
}

impl Presence {
    /// The module, with `WIBBLE_AWAY_MINUTES` (default 5; 0 never counts the
    /// user away). Nothing is read before `poll` finds a switch on.
    pub fn new() -> Self {
        let away = sensing::minutes_from_env("AWAY_MINUTES", DEFAULT_AWAY_MINUTES);
        let watcher = Watcher::new(|| {
            sensing::may_watch().then(|| Sampler::every("presence", EVERY, EVERY, idle_seconds))
        });
        Self::with(watcher, away * 60)
    }

    fn with(watcher: Watcher<f64>, away_after: u64) -> Self {
        Self {
            prefs: PresencePrefs::default(),
            watcher,
            watch: Watch::new(away_after),
            holds_away: false,
            said_late: None,
        }
    }

    /// Holds or lets go of `Away` to match the user and the switch.
    fn hold(&mut self, host: &mut dyn Host) {
        let away = self.prefs.away && self.watch.is_away();
        if away != self.holds_away {
            self.holds_away = away;
            host.stance(away.then_some(Stance::Away));
        }
    }

    fn save(&self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        match saved {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the presence settings were not saved: {why}");
                let text = host.tr().with("presence.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
        host.changed(Part::Settings);
    }
}

impl Default for Presence {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for Presence {
    fn id(&self) -> &'static str {
        "presence"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("presence.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<PresencePrefs>();
        self.prefs = prefs;
        if let Some(why) = why {
            let text = host.tr().with("presence.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
    }

    fn poll(&mut self, host: &mut dyn Host, _now: Instant) {
        // "Doze off when I step away" turns the whole module on: with it
        // off, nothing is read, late at night included.
        for reading in self.watcher.readings(self.prefs.away) {
            let gestures = self.watch.read(reading.value, reading.at, &self.prefs);
            let yawned = gestures.contains(&Gesture::Sleepy);
            gestures.into_iter().for_each(|g| host.gesture(g));
            let new_night = self
                .said_late
                .is_none_or(|said| reading.at.saturating_sub(said) >= NIGHT);
            if yawned && new_night {
                self.said_late = Some(reading.at);
                let text = host.tr().get("presence.remark_late").to_string();
                host.remark(Remark::new(text));
            }
        }
        self.hold(host);
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        match (input.key, input.value) {
            (AWAY, Value::Set(on)) => self.prefs.away = on,
            (LATE, Value::Set(on)) => self.prefs.late = on,
            _ => return,
        }
        self.hold(host);
        self.save(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let switch = |key: ControlKey, label: &str, on: bool, about: &str| Control::Switch {
            key,
            title: label.to_string(),
            on,
            about: Some(about.to_string()),
        };
        vec![
            Section::new(
                Page::Reactions,
                tr.get("presence.title"),
                vec![
                    switch(
                        AWAY,
                        tr.get("presence.away"),
                        self.prefs.away,
                        tr.get("presence.away_about"),
                    ),
                    switch(
                        LATE,
                        tr.get("presence.late"),
                        self.prefs.late,
                        tr.get("presence.late_about"),
                    ),
                ],
            )
            .with_main(AWAY)
            .with_bubble(AWAY, Bubble::Doze)
            .with_bubble(LATE, Bubble::Yawn)
            .in_band(Band::Reacts),
        ]
    }
}

/// Seconds since the last keyboard, mouse or trackpad input, on any app.
pub(crate) fn idle_seconds() -> Option<f64> {
    // `kCGAnyInputEventType`: every kind of input.
    let any_input = CGEventType(u32::MAX);
    let idle = CGEventSource::seconds_since_last_event_type(
        CGEventSourceStateID::HIDSystemState,
        any_input,
    );
    (idle.is_finite() && idle >= 0.0).then_some(idle)
}
