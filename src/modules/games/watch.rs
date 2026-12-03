//! When a game starts and ends, from readings of the app in front: a pure
//! state machine, tested without a Mac.

use crate::modules::sensing::Debounce;

/// A game must stay in front this long before it counts (a Cmd-Tab
/// through it does not).
const STARTS_AFTER: u64 = 2;
/// Another app must stay in front this long before the game counts as
/// over (a look at a chat, a quick Cmd-Tab and back).
pub(super) const ENDS_AFTER: u64 = 5;

/// Whether a game is in front, as readings come.
#[derive(Debug)]
pub(super) struct Watch {
    playing: Debounce<bool>,
    /// When the game under way started, for the Settings page.
    since: Option<u64>,
}

impl Default for Watch {
    fn default() -> Self {
        Self {
            playing: Debounce::new(false),
            since: None,
        }
    }
}

impl Watch {
    /// The app in front at `at` is a game, or not: `Some(true)` when a
    /// game starts, `Some(false)` when it ends, `None` when nothing
    /// changes.
    pub(super) fn read(&mut self, game: bool, at: u64) -> Option<bool> {
        let hold = if game { STARTS_AFTER } else { ENDS_AFTER };
        let settled = self.playing.settle(game, at, hold)?;
        self.since = settled.then(|| at.saturating_sub(STARTS_AFTER));
        Some(settled)
    }

    /// Whether a game is under way.
    pub(super) fn playing(&self) -> bool {
        *self.playing.shown()
    }

    /// When the game under way started, if one is.
    pub(super) fn since(&self) -> Option<u64> {
        self.since
    }

    /// Watching stops: `Some(false)` when that ends a game under way.
    pub(super) fn stop(&mut self) -> Option<bool> {
        let was_playing = self.playing();
        self.playing.reset(false);
        self.since = None;
        was_playing.then_some(false)
    }
}
