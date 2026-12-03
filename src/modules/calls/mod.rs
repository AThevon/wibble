//! Sends the creature out of sight during calls: while any app uses a
//! microphone or a camera (a video call, a screen share with sound, a
//! voice memo), this module holds the `Out` stance (it leaves at the
//! nearest edge), or `Quiet` when it is told to stay (still and silent),
//! and lets go once both have been off for a little while.
//! Wibble only asks Core Audio and Core Media I/O whether a device runs, and
//! which app records; it never opens one, so no permission is asked. The
//! Settings page tells when the call started and which app holds the
//! microphone, and lets the user ignore an app that keeps it open all day.

pub(crate) mod devices;
mod strings;
mod watch;

#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::sensing::{self, Sampler, Watcher};
use crate::daytime;
use crate::i18n::{Strings, Tr};
use crate::module::{
    Band, Bubble, Control, ControlKey, Host, Input, Module, Part, Section, Stance, Value,
};
use watch::{Devices, User, Watch};

/// How often the devices are asked. Each reading is a few calls to the
/// audio and video daemons, well under a millisecond.
const EVERY: Duration = Duration::from_secs(4);
const FIRST: Duration = Duration::from_secs(10);

/// The switch.
const ON: ControlKey = ControlKey::new("on");
/// "Out of sight meanwhile".
const LEAVE: ControlKey = ControlKey::new("leave");
/// "Not a call: ignore <app>", item `i` for the `i`-th app offered.
const IGNORE: &str = "ignore";
/// "Count every app again".
const COUNT_ALL: ControlKey = ControlKey::new("count_all");

/// The calls module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct CallsPrefs {
    pub(crate) on: bool,
    /// During a call it leaves at the nearest edge and comes back after;
    /// off, it stays in sight, still and silent.
    pub(crate) leave: bool,
    /// Apps whose microphone does not make a call (bundle ids, or process
    /// names), such as a noise filter that keeps it open all day.
    pub(crate) ignored: Vec<String>,
}

impl Default for CallsPrefs {
    fn default() -> Self {
        Self {
            on: true,
            leave: true,
            ignored: Vec::new(),
        }
    }
}

/// What the Settings page tells about the call under way.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Status {
    since: Option<u64>,
    users: Vec<User>,
    camera: bool,
}

pub struct Calls {
    prefs: CallsPrefs,
    watcher: Watcher<Devices>,
    watch: Watch,
    status: Status,
    /// Names of the apps seen recording, by id, to show the ignored ones.
    names: BTreeMap<String, String>,
    /// The apps behind the "ignore" buttons `settings` last returned, in
    /// order: `ignore` item `i` names the app the user saw, whatever a
    /// reading changed since.
    offered: RefCell<Vec<String>>,
}

impl Calls {
    /// The module; nothing is watched before `poll` finds its switch on.
    pub fn new() -> Self {
        Self::with_watcher(Watcher::new(|| {
            sensing::may_watch().then(|| Sampler::every("calls", FIRST, EVERY, read_devices))
        }))
    }

    fn with_watcher(watcher: Watcher<Devices>) -> Self {
        Self {
            prefs: CallsPrefs::default(),
            watcher,
            watch: Watch::default(),
            status: Status::default(),
            names: BTreeMap::new(),
            offered: RefCell::new(Vec::new()),
        }
    }

    fn read(&mut self, devices: &Devices, at: u64, host: &mut dyn Host) {
        let mic = devices.microphone.as_ref();
        for user in mic.map(|m| m.users.as_slice()).unwrap_or_default() {
            if !user.name.is_empty() {
                self.names.insert(user.id.clone(), user.name.clone());
            }
        }
        let in_use = devices.in_use(&self.prefs.ignored);
        match self.watch.read(in_use, at) {
            Some(true) => host.stance(Some(self.stance())),
            Some(false) => host.stance(None),
            None => {}
        }
        let since = self.watch.since();
        let status = Status {
            since,
            users: match (since, mic) {
                (Some(_), Some(mic)) => mic.users.clone(),
                _ => Vec::new(),
            },
            camera: since.is_some() && devices.camera == Some(true),
        };
        // A reading the Mac could not make keeps what was shown, unless the
        // call is over.
        if (in_use.is_some() || since.is_none()) && status != self.status {
            self.status = status;
            host.changed(Part::Settings);
        }
    }

    /// What it holds during a call: out of sight, or quiet in sight.
    fn stance(&self) -> Stance {
        if self.prefs.leave {
            Stance::Out
        } else {
            Stance::Quiet
        }
    }

    /// The name people know the app `id` by.
    fn name_of<'a>(&'a self, id: &'a str) -> &'a str {
        self.names.get(id).map_or(id, String::as_str)
    }

    /// "In a call since 14:05: the microphone is used by Zoom.", or `None`
    /// outside a call.
    fn call_note(&self, tr: &Tr) -> Option<String> {
        let at = daytime::of(self.status.since?)?;
        let mut users: Vec<&str> = Vec::new();
        for user in &self.status.users {
            let name = shown_name(user, tr);
            if !users.contains(&name) {
                users.push(name);
            }
        }
        let apps = users.join(", ");
        let what = match (users.is_empty(), self.status.camera) {
            (false, true) => tr.with("calls.mic_by_and_camera", &[("apps", &apps)]),
            (false, false) => tr.with("calls.mic_by", &[("apps", &apps)]),
            (true, true) => tr.get("calls.camera").to_string(),
            (true, false) => tr.get("calls.mic").to_string(),
        };
        let time = format!("{:02}:{:02}", at.hour, at.minute);
        Some(tr.with("calls.since", &[("time", &time), ("what", &what)]))
    }

    fn save(&self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        match saved {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the calls settings were not saved: {why}");
                let text = host.tr().with("calls.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
        host.changed(Part::Settings);
    }
}

impl Default for Calls {
    fn default() -> Self {
        Self::new()
    }
}

/// One reading of both kinds of device, on the watcher's thread.
fn read_devices() -> Option<Devices> {
    Some(Devices {
        microphone: devices::microphone(),
        camera: devices::camera_in_use(),
    })
}

/// A recording app's name, or "an app" when nothing names it.
fn shown_name<'a>(user: &'a User, tr: &Tr) -> &'a str {
    if user.name.is_empty() {
        tr.get("calls.an_app")
    } else {
        &user.name
    }
}

impl Module for Calls {
    fn id(&self) -> &'static str {
        "calls"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("calls.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<CallsPrefs>();
        self.prefs = prefs;
        if let Some(why) = why {
            let text = host.tr().with("calls.unreadable", &[("why", &why)]);
            host.problem(Some(text));
        }
    }

    fn poll(&mut self, host: &mut dyn Host, _now: Instant) {
        for reading in self.watcher.readings(self.prefs.on) {
            self.read(&reading.value, reading.at, host);
        }
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        match (input.key, input.value) {
            (ON, Value::Set(on)) => {
                self.prefs.on = on;
                if !on {
                    if self.watch.stop().is_some() {
                        host.stance(None);
                    }
                    self.status = Status::default();
                }
            }
            (LEAVE, Value::Set(leave)) => {
                self.prefs.leave = leave;
                // A call under way follows at once.
                if self.watch.since().is_some() {
                    host.stance(Some(self.stance()));
                }
            }
            (key, Value::Press) if key.id == IGNORE => {
                let offered = self.offered.borrow().get(key.item as usize).cloned();
                let Some(id) = offered else {
                    return;
                };
                if !self.prefs.ignored.contains(&id) {
                    self.prefs.ignored.push(id);
                }
            }
            (COUNT_ALL, Value::Press) => self.prefs.ignored.clear(),
            _ => return,
        }
        self.save(host);
    }

    fn readings(&self) -> Vec<crate::module::watch::Reading> {
        if !self.prefs.on {
            return Vec::new();
        }
        vec![crate::module::watch::Reading::Call(
            self.status.since.is_some(),
        )]
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut section = sensing::switch_section(
            tr.get("calls.title").to_string(),
            ON,
            tr.get("calls.on").to_string(),
            self.prefs.on,
            Some(tr.get("calls.on_about").to_string()),
            Vec::new(),
        )
        .with_bubble(ON, Bubble::Hush)
        .in_band(Band::Quiet);
        let mut offered: Vec<String> = Vec::new();
        if self.prefs.on {
            section.controls.push(Control::Switch {
                key: LEAVE,
                title: tr.get("calls.leave").to_string(),
                on: self.prefs.leave,
                about: Some(tr.get("calls.leave_about").to_string()),
            });
            if let Some(note) = self.call_note(tr) {
                section.controls.push(Control::Say(note));
                for user in &self.status.users {
                    if self.prefs.ignored.contains(&user.id) || offered.contains(&user.id) {
                        continue;
                    }
                    let key = ControlKey::new(IGNORE).item(offered.len() as u32);
                    let app = shown_name(user, tr);
                    section.controls.push(Control::Press {
                        key,
                        title: tr.with("calls.ignore", &[("app", app)]),
                    });
                    offered.push(user.id.clone());
                }
            }
            if !self.prefs.ignored.is_empty() {
                let names: Vec<&str> = self
                    .prefs
                    .ignored
                    .iter()
                    .map(|id| self.name_of(id))
                    .collect();
                let apps = names.join(", ");
                section
                    .controls
                    .push(Control::Say(tr.with("calls.ignored", &[("apps", &apps)])));
                section.controls.push(Control::Press {
                    key: COUNT_ALL,
                    title: tr.get("calls.count_all").to_string(),
                });
            }
        }
        *self.offered.borrow_mut() = offered;
        vec![section]
    }
}
