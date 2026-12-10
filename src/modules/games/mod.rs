//! Sends the creature out of sight while a game is in front: an app that
//! files itself under a game category, a game from a Steam library, or an
//! app the user counts as one; and, unless the user said no, while a film
//! plays in full screen. This module holds, as the user chose, the
//! `Gone` stance (it leaves at the nearest edge and nothing of it stays on
//! screen, the default), `Out` (it waits at the edge, peeking) or `Quiet`
//! (it stays in sight, still and silent), and lets go a few seconds after
//! another app came in front (a film: once it has stopped for a while).
//! Never on full screen alone: many people work in full screen.
//!
//! The frontmost app is read from `NSWorkspace` every 2 seconds, in `poll`,
//! as the apps module does: its bundle id, its name, and the category its
//! `Info.plist` gives. For films, the frames of its windows and the power
//! assertions that keep the display awake (`screen`). No permission is
//! asked.

mod film;
pub(crate) mod front;
mod screen;
mod strings;
mod watch;

#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::sensing;
use crate::daytime;
use crate::i18n::{Strings, Tr};
use crate::module::{
    Band, Bubble, Control, ControlKey, Drawings, Host, Input, Module, Part, PickStyle, Section,
    Stance, Value,
};
use film::{Films, Sight};
use front::{Front, Why};
use watch::Watch;

const EVERY: Duration = Duration::from_secs(2);

/// The switch.
const ON: ControlKey = ControlKey::new("on");
/// "Out of sight meanwhile".
const MEANWHILE: ControlKey = ControlKey::new("meanwhile");
/// "Also during a full-screen film".
const FILMS: ControlKey = ControlKey::new("films");
/// "Not a game: ignore <app>" (or "Not a game after all", for one the
/// user counted).
const IGNORE: ControlKey = ControlKey::new("ignore");
/// "Count <app> as a game".
const MARK: ControlKey = ControlKey::new("mark");
/// "Forget these choices".
const FORGET: ControlKey = ControlKey::new("forget");

/// The games module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct GamesPrefs {
    pub(crate) on: bool,
    /// What it does while you play.
    pub(crate) meanwhile: Meanwhile,
    /// A film playing in full screen counts too.
    pub(crate) films: bool,
    /// Apps that say they are games and are not, for the user (bundle
    /// ids, or executable names).
    pub(crate) ignored: Vec<String>,
    /// Apps the user counts as games, that do not say so.
    pub(crate) marked: Vec<String>,
}

impl Default for GamesPrefs {
    fn default() -> Self {
        Self {
            on: true,
            meanwhile: Meanwhile::default(),
            films: true,
            ignored: Vec::new(),
            marked: Vec::new(),
        }
    }
}

/// What the creature does while a game is in front.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Meanwhile {
    /// Out of sight, nothing of it left on screen (`Stance::Gone`).
    #[default]
    Vanish,
    /// Out of sight, waiting at the edge, peeking (`Stance::Out`).
    Edge,
    /// In sight, still and silent (`Stance::Quiet`).
    Stay,
}

impl Meanwhile {
    /// In the order the page offers them.
    pub(crate) const ALL: [Meanwhile; 3] = [Meanwhile::Vanish, Meanwhile::Edge, Meanwhile::Stay];

    /// The stance held for it during a game.
    pub(crate) fn stance(self) -> Stance {
        match self {
            Meanwhile::Vanish => Stance::Gone,
            Meanwhile::Edge => Stance::Out,
            Meanwhile::Stay => Stance::Quiet,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Meanwhile::Vanish => "games.meanwhile_vanish",
            Meanwhile::Edge => "games.meanwhile_edge",
            Meanwhile::Stay => "games.meanwhile_stay",
        }
    }
}

/// Reads the app in front.
type Reader = Box<dyn FnMut() -> Option<Front>>;
/// Reads what the screen shows of the app in front.
type Seer = Box<dyn FnMut(&Front) -> Sight>;
/// The Mac's clock, seconds since the epoch.
type Clock = Box<dyn Fn() -> u64>;

pub struct Games {
    prefs: GamesPrefs,
    front: Reader,
    screen: Seer,
    clock: Clock,
    every: Duration,
    /// When the app in front is read next; `None` before the first poll.
    next_at: Option<Instant>,
    watch: Watch,
    films: Films,
    /// The app that played the last film, for the Settings page.
    film_app: Option<String>,
    /// The last app in front that counts (neither Wibble nor a part of the
    /// system): the one the Settings page offers to count or to ignore,
    /// since Wibble itself is in front while it is read.
    last: Option<Front>,
    /// Names of the apps seen in front, by id, to show the lists.
    names: BTreeMap<String, String>,
    /// The app behind the button `settings` last returned: a press acts
    /// on the app the user saw, whatever a reading changed since.
    offered: RefCell<Option<String>>,
}

impl Games {
    /// The module; it reads nothing before `poll` finds its switch on.
    pub fn new() -> Self {
        let front: Reader = Box::new(|| {
            if sensing::may_watch() {
                front::read()
            } else {
                None
            }
        });
        let screen: Seer = Box::new(|front| {
            if sensing::may_watch() {
                screen::read(front)
            } else {
                Sight::default()
            }
        });
        Self::with(front, Box::new(sensing::now_secs), EVERY).seeing(screen)
    }

    /// Sees no full screen until [`Games::seeing`] says how.
    fn with(front: Reader, clock: Clock, every: Duration) -> Self {
        Self {
            prefs: GamesPrefs::default(),
            front,
            screen: Box::new(|_| Sight::default()),
            clock,
            every,
            next_at: None,
            watch: Watch::default(),
            films: Films::default(),
            film_app: None,
            last: None,
            names: BTreeMap::new(),
            offered: RefCell::new(None),
        }
    }

    /// Reads what the screen shows of the app in front with `screen`.
    fn seeing(mut self, screen: Seer) -> Self {
        self.screen = screen;
        self
    }

    /// Why `front` counts as a game, or `None`: what the user said first,
    /// then what the app says of itself.
    fn why(&self, front: &Front) -> Option<Why> {
        if self.prefs.ignored.contains(&front.id) {
            None
        } else if self.prefs.marked.contains(&front.id) {
            Some(Why::Marked)
        } else {
            front.declared
        }
    }

    fn read(&mut self, front: Front, host: &mut dyn Host) {
        // Wibble itself (its Settings, its pocket) and the parts of the
        // system that take the focus for a moment change nothing: the
        // game is still where the user left it.
        if super::apps::passing(&front.id) {
            return;
        }
        if !front.name.is_empty() {
            self.names.insert(front.id.clone(), front.name.clone());
        }
        let game = self.why(&front).is_some();
        // A game needs no film; the screen is read only in full screen
        // for a film, and not at all when films do not count.
        let film = !game && self.prefs.films && {
            let sight = (self.screen)(&front);
            self.films.film(&front.id, sight)
        };
        if film {
            let name = self.shown_name(&front, host.tr()).to_string();
            if self.film_app.as_deref() != Some(name.as_str()) {
                self.film_app = Some(name);
                host.changed(Part::Settings);
            }
        }
        if self.last.as_ref() != Some(&front) {
            self.last = Some(front);
            host.changed(Part::Settings);
        }
        let was = (self.watch.playing(), self.watch.watching());
        match self.watch.read(game, film, (self.clock)()) {
            Some(true) => host.stance(Some(self.stance())),
            Some(false) => host.stance(None),
            None => {}
        }
        if (self.watch.playing(), self.watch.watching()) != was {
            host.changed(Part::Settings);
        }
    }

    /// What the app `id` says of itself, when it is the last one seen.
    fn declared(&self, id: &str) -> Option<Why> {
        self.last
            .as_ref()
            .filter(|front| front.id == id)
            .and_then(|front| front.declared)
    }

    /// What it holds during a game, as the user chose.
    fn stance(&self) -> Stance {
        self.prefs.meanwhile.stance()
    }

    /// The game and the film under way end now (the module is turned
    /// off).
    fn stop(&mut self, host: &mut dyn Host) {
        if self.watch.stop().is_some() {
            host.stance(None);
        }
    }

    /// The game under way ends now (the user said the app in front is
    /// not one).
    fn stop_game(&mut self, host: &mut dyn Host) {
        if self.watch.stop_game().is_some() {
            host.stance(None);
        }
    }

    /// The name people know the app `id` by.
    fn name_of<'a>(&'a self, id: &'a str) -> &'a str {
        self.names
            .get(id)
            .map(String::as_str)
            .filter(|name| !name.is_empty())
            .unwrap_or(id)
    }

    /// The app `front`'s name, or "an app" when nothing names it.
    fn shown_name<'a>(&'a self, front: &'a Front, tr: &'a Tr) -> &'a str {
        if !front.name.is_empty() {
            &front.name
        } else if !front.id.is_empty() {
            &front.id
        } else {
            tr.get("games.an_app")
        }
    }

    fn save(&self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        match saved {
            Ok(()) => host.problem(None),
            Err(why) => {
                crate::log::warning!("the games settings were not saved: {why}");
                let text = host.tr().with("games.unsaved", &[("why", &why)]);
                host.problem(Some(text));
            }
        }
        host.changed(Part::Settings);
    }

    /// What the page says of the last app in front, and its button.
    fn last_controls(&self, tr: &Tr, controls: &mut Vec<Control>) -> Option<String> {
        let front = self.last.as_ref()?;
        let app = self.shown_name(front, tr);
        match self.why(front) {
            Some(why) => {
                if self.watch.playing()
                    && let Some(at) = self.watch.since().and_then(daytime::of)
                {
                    let time = format!("{:02}:{:02}", at.hour, at.minute);
                    controls.push(Control::Say(
                        tr.with("games.since", &[("time", &time), ("app", app)]),
                    ));
                }
                let (said, press) = match why {
                    Why::Says => ("games.says", "games.ignore"),
                    Why::Steam => ("games.steam", "games.ignore"),
                    Why::Marked => ("games.marked", "games.unmark"),
                };
                controls.push(Control::Say(tr.with(said, &[("app", app)])));
                controls.push(Control::Press {
                    key: IGNORE,
                    title: tr.with(press, &[("app", app)]),
                });
            }
            None => controls.push(Control::Press {
                key: MARK,
                title: tr.with("games.mark", &[("app", app)]),
            }),
        }
        Some(front.id.clone())
    }

    /// The apps in `ids`, by name, for a line of the page.
    fn names_of(&self, ids: &[String]) -> String {
        let names: Vec<&str> = ids.iter().map(|id| self.name_of(id)).collect();
        names.join(", ")
    }
}

impl Default for Games {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for Games {
    fn id(&self) -> &'static str {
        "games"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("games.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<GamesPrefs>();
        self.prefs = prefs;
        if let Some(why) = why {
            let text = host.tr().with("games.unreadable", &[("why", &why)]);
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
        if let Some(front) = (self.front)() {
            self.read(front, host);
        }
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        match (input.key, input.value) {
            (ON, Value::Set(on)) => {
                self.prefs.on = on;
                if !on {
                    self.stop(host);
                    self.last = None;
                    self.next_at = None;
                }
            }
            (MEANWHILE, Value::Pick(i)) => {
                let Some(&meanwhile) = Meanwhile::ALL.get(i) else {
                    return;
                };
                self.prefs.meanwhile = meanwhile;
                // A game or a film under way follows at once.
                if self.watch.aside() {
                    host.stance(Some(self.stance()));
                }
            }
            (IGNORE, Value::Press) => {
                let Some(id) = self.offered.borrow().clone() else {
                    return;
                };
                let counted = self.prefs.marked.contains(&id);
                self.prefs.marked.retain(|marked| *marked != id);
                // Counted by the user only, forgetting that is enough; an
                // app that says it is a game is ignored from now on.
                if (!counted || self.declared(&id).is_some()) && !self.prefs.ignored.contains(&id) {
                    self.prefs.ignored.push(id.clone());
                }
                if self.last.as_ref().is_some_and(|front| front.id == id) {
                    self.stop_game(host);
                }
            }
            (FILMS, Value::Set(on)) => {
                self.prefs.films = on;
                if !on && self.watch.stop_film().is_some() {
                    host.stance(None);
                }
            }
            (MARK, Value::Press) => {
                let Some(id) = self.offered.borrow().clone() else {
                    return;
                };
                let ignored = self.prefs.ignored.contains(&id);
                self.prefs.ignored.retain(|ignored| *ignored != id);
                // Ignored once, an app that says it is a game is one again
                // as soon as it is no longer ignored.
                let declared = ignored && self.declared(&id).is_some();
                if !declared && !self.prefs.marked.contains(&id) {
                    self.prefs.marked.push(id);
                }
            }
            (FORGET, Value::Press) => {
                self.prefs.ignored.clear();
                self.prefs.marked.clear();
            }
            _ => return,
        }
        self.save(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let mut section = sensing::switch_section(
            tr.get("games.title").to_string(),
            ON,
            tr.get("games.on").to_string(),
            self.prefs.on,
            Some(tr.get("games.on_about").to_string()),
            Vec::new(),
        )
        .with_bubble(ON, Bubble::Hush)
        .in_band(Band::Quiet);
        let mut offered = None;
        if self.prefs.on {
            section.controls.push(Control::Pick {
                key: MEANWHILE,
                title: tr.get("games.meanwhile").to_string(),
                options: Meanwhile::ALL
                    .iter()
                    .map(|m| tr.get(m.label()).to_string())
                    .collect(),
                chosen: Meanwhile::ALL
                    .iter()
                    .position(|&m| m == self.prefs.meanwhile),
                about: None,
                style: PickStyle::Row(Drawings::None),
            });
            section.controls.push(Control::Switch {
                key: FILMS,
                title: tr.get("games.films").to_string(),
                on: self.prefs.films,
                about: Some(tr.get("games.films_about").to_string()),
            });
            if self.watch.watching()
                && let Some(at) = self.watch.film_since().and_then(daytime::of)
            {
                let time = format!("{:02}:{:02}", at.hour, at.minute);
                let app = self
                    .film_app
                    .as_deref()
                    .unwrap_or_else(|| tr.get("games.an_app"));
                section.controls.push(Control::Say(
                    tr.with("games.film_since", &[("time", &time), ("app", app)]),
                ));
            }
            offered = self.last_controls(tr, &mut section.controls);
            if !self.prefs.marked.is_empty() {
                let apps = self.names_of(&self.prefs.marked);
                section.controls.push(Control::Say(
                    tr.with("games.marked_list", &[("apps", &apps)]),
                ));
            }
            if !self.prefs.ignored.is_empty() {
                let apps = self.names_of(&self.prefs.ignored);
                section.controls.push(Control::Say(
                    tr.with("games.ignored_list", &[("apps", &apps)]),
                ));
            }
            if !self.prefs.marked.is_empty() || !self.prefs.ignored.is_empty() {
                section.controls.push(Control::Press {
                    key: FORGET,
                    title: tr.get("games.forget").to_string(),
                });
            }
        }
        *self.offered.borrow_mut() = offered;
        vec![section]
    }
}
