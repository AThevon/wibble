//! When the dance starts, changes tempo and stops, from what the players
//! say: a pure state machine, tested without a Mac.

use crate::creature::reaction::DEFAULT_BPM;

/// Whether music plays, and at what tempo when known.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Playing {
    #[default]
    Stopped,
    /// Playing; the song's tempo, if known.
    Plays(Option<u16>),
}

/// What the dance becomes after a reading, when it changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    /// It starts, or goes on at another tempo.
    Dance(u16),
    /// It stops.
    End,
}

/// Paused or stopped this long, the dance ends (skipping a track does not).
const STOPS_AFTER: u64 = 8;
/// Tempos are folded by octaves into this range, where a dance looks right.
const SLOWEST: u16 = 70;
const FASTEST: u16 = 180;

#[derive(Debug, Default)]
pub(super) struct Watch {
    /// The tempo it dances to, while it does.
    dancing: Option<u16>,
    stopped_since: Option<u64>,
}

impl Watch {
    /// What plays at `at`; `None` when the dance stays as it is.
    pub(super) fn read(&mut self, playing: Playing, at: u64) -> Option<Step> {
        match playing {
            Playing::Plays(bpm) => {
                self.stopped_since = None;
                let bpm = dance_tempo(bpm);
                let fresh = self.dancing != Some(bpm);
                self.dancing = Some(bpm);
                fresh.then_some(Step::Dance(bpm))
            }
            Playing::Stopped => {
                self.dancing?;
                let since = *self.stopped_since.get_or_insert(at);
                if at.saturating_sub(since) < STOPS_AFTER {
                    return None;
                }
                self.dancing = None;
                self.stopped_since = None;
                Some(Step::End)
            }
        }
    }

    /// Watching stops: `Some(Step::End)` when a dance was under way.
    pub(super) fn stop(&mut self) -> Option<Step> {
        self.stopped_since = None;
        self.dancing.take().map(|_| Step::End)
    }
}

/// The tempo to dance at: the track's, folded into a danceable range by
/// halving or doubling, or `DEFAULT_BPM` when unknown.
pub(super) fn dance_tempo(bpm: Option<u16>) -> u16 {
    let Some(mut bpm) = bpm.filter(|&bpm| bpm > 0) else {
        return DEFAULT_BPM;
    };
    while bpm < SLOWEST {
        bpm *= 2;
    }
    while bpm > FASTEST {
        bpm /= 2;
    }
    bpm
}
