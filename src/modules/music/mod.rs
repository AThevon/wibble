//! Dances to the music: while Music or Spotify plays, this module holds the
//! `Dance` stance at the song's tempo, and lets go once the music has been
//! paused or stopped for a few seconds.
//!
//! Wibble only listens: both players post a notice to every app each time they
//! play, pause, stop or change track, and macOS tells when one quits. No
//! permission is asked and nothing is polled; music already playing when
//! Wibble starts is seen at its next pause, play or track change. The dance
//! keeps `DEFAULT_BPM` unless the user allows Wibble to ask Music each song's
//! tempo ("Ask Music the tempo", off by default): then one AppleScript
//! question per new song, which macOS asks the user about the first time.
//! Spotify is only heard through its notices. Music in a browser is not seen.

pub mod notices;
pub(crate) mod players;
mod strings;
mod watch;

#[cfg(test)]
mod tests;

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use super::access::{self, Access, Permission};
use super::sensing;
use crate::creature::reaction::DEFAULT_BPM;
use crate::i18n::{Strings, Tr};
use crate::module::{
    Band, Bubble, Control, ControlKey, Host, Icon, Input, Link, Module, Page, Part, Section, Shelf,
    Stance, Status, Tile, Value,
};
use notices::Listener;
use players::{Notice, Player};
use watch::{Playing, Step, Watch};

/// "Dance to the music".
const ON: ControlKey = ControlKey::new("on");
/// "Ask Music the tempo".
const ASK_TEMPO: ControlKey = ControlKey::new("ask_tempo");

/// The music module's settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct MusicPrefs {
    pub(crate) on: bool,
    /// Ask Music each song's tempo (Apple events: macOS asks the user once).
    pub(crate) ask_tempo: bool,
}

impl Default for MusicPrefs {
    fn default() -> Self {
        Self {
            on: true,
            ask_tempo: false,
        }
    }
}

/// What a tempo question answers: the tempo, `None` when Music does not
/// know it, or why it could not be asked.
type Answer = Result<Option<u16>, String>;

/// Starts listening; `None` when the Mac must not be watched.
type Listen = Box<dyn Fn() -> Option<Listener>>;
/// Starts a tempo question off the main thread.
type Ask = Box<dyn Fn() -> Receiver<Answer>>;

/// What Wibble knows of one player.
#[derive(Clone, Debug, Default)]
struct Heard {
    playing: bool,
    track: Option<String>,
}

pub struct Music {
    prefs: MusicPrefs,
    /// What went wrong with the settings file, in the user's words.
    trouble: Option<String>,
    listen: Listen,
    listener: Option<Listener>,
    ask: Ask,
    heard: [Heard; 2],
    /// The Music track whose tempo is known, and the tempo.
    tempo: Option<(String, Option<u16>)>,
    /// The tempo question under way, for that track.
    asking: Option<(String, Receiver<Answer>)>,
    /// Music refused Wibble's question (Automation permission).
    refused: bool,
    watch: Watch,
}

impl Music {
    /// The module; it starts listening at the first `poll` with its switch on.
    pub fn new() -> Self {
        Self::with(
            Box::new(|| sensing::may_watch().then(Listener::start)),
            Box::new(ask_on_a_thread),
        )
    }

    /// The module, hearing the notices named `names` (Music's, then
    /// Spotify's) instead of the players' own, even on a safe boot, and
    /// asking Music nothing (it answers that it does not know the tempo):
    /// for a test on the main thread that posts its own notices, which
    /// nothing else on the Mac hears.
    #[doc(hidden)]
    pub fn hearing(names: [&'static str; 2]) -> Self {
        Self::with(
            Box::new(move || Some(Listener::hearing(names))),
            Box::new(|| {
                let (answer, answers) = mpsc::channel();
                let _ = answer.send(Ok(None));
                answers
            }),
        )
    }

    fn with(listen: Listen, ask: Ask) -> Self {
        Self {
            prefs: MusicPrefs::default(),
            trouble: None,
            listen,
            listener: None,
            ask,
            heard: Default::default(),
            tempo: None,
            asking: None,
            refused: false,
            watch: Watch::default(),
        }
    }

    /// What plays now: Music first, then Spotify.
    fn playing(&self) -> Playing {
        let music = &self.heard[Player::Music.index()];
        if music.playing {
            let tempo = match (&self.tempo, &music.track) {
                (Some((known, tempo)), Some(track)) if known == track => *tempo,
                _ => None,
            };
            return Playing::Plays(tempo);
        }
        if self.heard[Player::Spotify.index()].playing {
            return Playing::Plays(None);
        }
        Playing::Stopped
    }

    fn hear(&mut self, notice: Notice) {
        let heard = &mut self.heard[notice.player.index()];
        heard.playing = notice.playing;
        if notice.track.is_some() || !notice.playing {
            heard.track = notice.track;
        }
        if notice.player == Player::Music && notice.playing {
            self.maybe_ask();
        }
    }

    /// Asks the tempo of the song Music plays, when allowed and not known.
    fn maybe_ask(&mut self) {
        let music = &self.heard[Player::Music.index()];
        let Some(track) = music.track.clone().filter(|_| music.playing) else {
            return;
        };
        let known = self.tempo.as_ref().is_some_and(|(t, _)| *t == track);
        let under_way = self.asking.as_ref().is_some_and(|(t, _)| *t == track);
        if self.prefs.ask_tempo && !self.refused && !known && !under_way {
            self.asking = Some((track, (self.ask)()));
        }
    }

    /// Takes the tempo question's answer, if in. Whether it is still awaited.
    fn collect(&mut self, host: &mut dyn Host) -> bool {
        let Some((track, answers)) = &self.asking else {
            return false;
        };
        let answer = match answers.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => return true,
            Err(TryRecvError::Disconnected) => Err("the question was lost".to_string()),
        };
        let tempo = match answer {
            Ok(tempo) => tempo,
            Err(error) if players::is_refusal(&error) => {
                self.refused = true;
                self.tell_problem(host);
                host.changed(Part::Settings);
                None
            }
            Err(error) => {
                crate::log::warning!("could not ask Music the tempo: {error}");
                None
            }
        };
        self.tempo = Some((track.clone(), tempo));
        self.asking = None;
        false
    }

    /// One poll at `now` (seconds since the epoch).
    fn tick(&mut self, now: u64, host: &mut dyn Host) {
        if !self.prefs.on {
            return;
        }
        if self.listener.is_none() {
            self.listener = (self.listen)();
        }
        let notices = self.listener.as_ref().map(Listener::drain);
        for notice in notices.into_iter().flatten() {
            self.hear(notice);
        }
        // While Music is asked the song's tempo (a fraction of a second),
        // the dance waits for it rather than start at the wrong beat.
        if self.collect(host) && self.heard[Player::Music.index()].playing {
            return;
        }
        let step = self.watch.read(self.playing(), now);
        express(step, host);
    }

    /// Stops listening and forgets what was heard.
    fn stop(&mut self, host: &mut dyn Host) {
        self.listener = None;
        self.heard = Default::default();
        self.asking = None;
        express(self.watch.stop(), host);
    }

    /// The refusal first, else what went wrong with the settings file.
    fn tell_problem(&self, host: &mut dyn Host) {
        let text = if self.refused {
            Some(host.tr().get("music.refused").to_string())
        } else {
            self.trouble.clone()
        };
        host.problem(text);
    }

    fn save(&mut self, host: &mut dyn Host) {
        let saved = host.prefs().write(&self.prefs);
        self.trouble = saved.err().map(|why| {
            crate::log::warning!("the music settings were not saved: {why}");
            host.tr().with("music.unsaved", &[("why", &why)])
        });
        self.tell_problem(host);
        host.changed(Part::Settings);
    }

    fn tempo_note(&self, tr: &Tr) -> String {
        if self.prefs.ask_tempo {
            tr.get("music.tempo_on").to_string()
        } else {
            let bpm = DEFAULT_BPM.to_string();
            tr.with("music.tempo_off", &[("bpm", &bpm)])
        }
    }
}

impl Default for Music {
    fn default() -> Self {
        Self::new()
    }
}

/// Tells the creature what the dance became.
fn express(step: Option<Step>, host: &mut dyn Host) {
    match step {
        Some(Step::Dance(bpm)) => host.stance(Some(Stance::Dance { bpm })),
        Some(Step::End) => host.stance(None),
        None => {}
    }
}

impl Module for Music {
    fn id(&self) -> &'static str {
        "music"
    }

    fn strings(&self) -> &'static Strings {
        &strings::STRINGS
    }

    fn name(&self, tr: &Tr) -> String {
        tr.get("music.title").to_string()
    }

    fn start(&mut self, host: &mut dyn Host) {
        let (prefs, why) = host.prefs().read::<MusicPrefs>();
        self.prefs = prefs;
        if let Some(why) = why {
            self.trouble = Some(host.tr().with("music.unreadable", &[("why", &why)]));
            self.tell_problem(host);
        }
    }

    fn poll(&mut self, host: &mut dyn Host, _now: Instant) {
        self.tick(sensing::now_secs(), host);
    }

    fn input(&mut self, input: Input, host: &mut dyn Host) {
        match (input.key, input.value) {
            (ON, Value::Set(on)) => {
                self.prefs.on = on;
                if !on {
                    self.stop(host);
                }
            }
            (ASK_TEMPO, Value::Set(ask)) => {
                self.prefs.ask_tempo = ask;
                self.refused = false;
                self.tempo = None;
                self.asking = None;
                self.maybe_ask();
            }
            _ => return,
        }
        self.save(host);
    }

    fn settings(&self, tr: &Tr) -> Vec<Section> {
        let section = sensing::switch_section(
            tr.get("music.title").to_string(),
            ON,
            tr.get("music.on").to_string(),
            self.prefs.on,
            Some(tr.get("music.on_about").to_string()),
            Vec::new(),
        )
        .with_bubble(ON, Bubble::Dance)
        .in_band(Band::Reacts);
        // Its service: its main switch (the dance's, the same setting), the
        // tempo it may ask Music, with its permission, and a way to its
        // dance on Wibble's reactions.
        let mut controls = vec![Control::Switch {
            key: ON,
            title: tr.get("music.listen").to_string(),
            on: self.prefs.on,
            about: Some(tr.get("music.on_about").to_string()),
        }];
        if self.prefs.on {
            controls.push(Control::Switch {
                key: ASK_TEMPO,
                title: tr.get("music.ask_tempo").to_string(),
                on: self.prefs.ask_tempo,
                about: Some(self.tempo_note(tr)),
            });
        }
        controls.push(Control::reaction_link(tr, tr.get("music.on")));
        let state = (self.prefs.on && self.prefs.ask_tempo).then(|| {
            if self.refused {
                Access::Denied
            } else if self.tempo.is_some() {
                Access::Granted
            } else {
                Access::NotYet
            }
        });
        let tile = Tile {
            icon: Icon::Music,
            shelf: Shelf::Apps,
            status: Status::of(self.prefs.on, state != Some(Access::Denied)),
            permission: Some(access::words(tr, Permission::Automation)),
        };
        let title = tr.get("music.title");
        vec![
            section,
            Section::new(Page::Services, title, controls)
                .with_main(ON)
                .with_tile(tile),
            // Not asked yet (nothing played since): not needed now.
            access::section(
                tr,
                Permission::Automation,
                state.filter(|s| *s != Access::NotYet),
                title,
                Link::Service("music"),
            ),
        ]
    }
}

/// Asks Music the tempo on a thread of its own.
fn ask_on_a_thread() -> Receiver<Answer> {
    let (answer, answers) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name("wibble-music-tempo".to_string())
        .spawn(move || {
            let _ = answer.send(players::ask_tempo());
        });
    if let Err(why) = spawned {
        crate::log::warning!("could not ask Music the tempo: {why}");
    }
    answers
}
