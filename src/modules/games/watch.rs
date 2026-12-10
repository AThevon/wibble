//! When a game or a full-screen film starts and ends, from readings of the
//! app in front: a pure state machine, tested without a Mac.

use crate::modules::sensing::Debounce;

/// A game or a film must stay in front this long before it counts (a
/// Cmd-Tab through it does not).
const STARTS_AFTER: u64 = 2;
/// Another app must stay in front this long before the game counts as
/// over (a look at a chat, a quick Cmd-Tab and back).
pub(super) const ENDS_AFTER: u64 = 5;
/// A film must be gone this long before it counts as over: paused for a
/// word or a sip, out of full screen to pick the next episode, it still
/// plays.
pub(super) const FILM_ENDS_AFTER: u64 = 10;

/// One reason to step aside, as readings come.
#[derive(Debug)]
struct Reason {
    on: Debounce<bool>,
    ends_after: u64,
    /// When the one under way started, for the Settings page.
    since: Option<u64>,
}

impl Reason {
    fn new(ends_after: u64) -> Self {
        Self {
            on: Debounce::new(false),
            ends_after,
            since: None,
        }
    }

    fn read(&mut self, now: bool, at: u64) {
        let hold = if now { STARTS_AFTER } else { self.ends_after };
        if let Some(settled) = self.on.settle(now, at, hold) {
            self.since = settled.then(|| at.saturating_sub(STARTS_AFTER));
        }
    }

    fn on(&self) -> bool {
        *self.on.shown()
    }

    fn stop(&mut self) {
        self.on.reset(false);
        self.since = None;
    }
}

/// Whether a game or a full-screen film is in front, as readings come.
#[derive(Debug)]
pub(super) struct Watch {
    game: Reason,
    film: Reason,
}

impl Default for Watch {
    fn default() -> Self {
        Self {
            game: Reason::new(ENDS_AFTER),
            film: Reason::new(FILM_ENDS_AFTER),
        }
    }
}

impl Watch {
    /// The app in front at `at` is a game, or plays a film in full
    /// screen, or neither: `Some(true)` when the creature should step
    /// aside, `Some(false)` when it may come back, `None` when nothing
    /// changes.
    pub(super) fn read(&mut self, game: bool, film: bool, at: u64) -> Option<bool> {
        let was = self.aside();
        self.game.read(game, at);
        self.film.read(film, at);
        self.changed(was)
    }

    /// Whether a game or a film is under way.
    pub(super) fn aside(&self) -> bool {
        self.game.on() || self.film.on()
    }

    /// Whether a game is under way.
    pub(super) fn playing(&self) -> bool {
        self.game.on()
    }

    /// Whether a film is under way.
    pub(super) fn watching(&self) -> bool {
        self.film.on()
    }

    /// When the game under way started, if one is.
    pub(super) fn since(&self) -> Option<u64> {
        self.game.since
    }

    /// When the film under way started, if one is.
    pub(super) fn film_since(&self) -> Option<u64> {
        self.film.since
    }

    /// Watching stops: `Some(false)` when that lets the creature come back.
    pub(super) fn stop(&mut self) -> Option<bool> {
        let was = self.aside();
        self.game.stop();
        self.film.stop();
        self.changed(was)
    }

    /// The game under way ends now (the user said it is none):
    /// `Some(false)` when that lets the creature come back.
    pub(super) fn stop_game(&mut self) -> Option<bool> {
        let was = self.aside();
        self.game.stop();
        self.changed(was)
    }

    /// The film under way ends now (films no longer count): `Some(false)`
    /// when that lets the creature come back.
    pub(super) fn stop_film(&mut self) -> Option<bool> {
        let was = self.aside();
        self.film.stop();
        self.changed(was)
    }

    fn changed(&self, was: bool) -> Option<bool> {
        let now = self.aside();
        (now != was).then_some(now)
    }
}
