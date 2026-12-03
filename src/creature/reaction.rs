//! Reactions: short performances the creature gives when something happens
//! (docs/creature.md), and the queue that decides which one plays.
//!
//! Three sorts:
//! - **pulses** play once for their [`Reaction::duration`] (Done, Surprised…);
//! - **holds** stay until the next reaction or [`ReactionQueue::release_hold`]
//!   (Failed: it droops until something happens or the pointer comes near;
//!   Expecting: it waits for what is brought to it until it is dropped or
//!   taken away, [`ReactionQueue::end`]);
//! - **modes** switch a lasting state on (Dance, Quiet, Focus) and never take
//!   the stage; DanceEnd, QuietEnd and FocusEnd switch one off, Calm switches
//!   them all off and ends a hold.
//!
//! Rules, in [`ReactionQueue::push`] and [`ReactionQueue::update`]:
//! - a reaction pushed again while it waits, or while it plays, coalesces;
//! - one pushed within its [`Reaction::cooldown`] of its last start is dropped;
//! - Nudge starts at most [`NUDGE_SERIES`] times until [`NUDGE_RESET`] seconds
//!   pass without one, or Calm;
//! - in Quiet or Focus mode, pulses under [`QUIET_PRIORITY`] are dropped;
//! - the waiting reaction with the highest [`Reaction::priority`] (the oldest
//!   on a tie) starts when the stage is free, and interrupts a playing one of
//!   lower priority; any pulse ends a hold;
//! - a reaction waiting longer than [`MAX_PENDING_AGE`] is dropped.

use std::mem::Discriminant;

/// A waiting reaction older than this (seconds) no longer fits what happened.
pub const MAX_PENDING_AGE: f64 = 4.0;
/// Nudges in a row, at most.
pub const NUDGE_SERIES: u32 = 3;
/// Seconds without a nudge that start a new series.
pub const NUDGE_RESET: f64 = 60.0;
/// In Quiet and Focus modes, only pulses at least this important play.
pub const QUIET_PRIORITY: u8 = 6;
/// The tempo when the music's is unknown.
pub const DEFAULT_BPM: u16 = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reaction {
    /// Background work started (the think loop itself follows
    /// `Mood::thinking`).
    Thinking,
    /// A reply or a job is ready: proud bubble.
    Done,
    /// Something failed: sad droop, held.
    Failed,
    /// Something waits on the user (a permission, a meeting soon): knocks on the glass.
    Nudge,
    /// Something new arrived (a message).
    Surprised,
    /// The user is away: a yawn.
    Sleepy,
    /// The user is back.
    Wake,
    /// Music plays (mode): dances at `bpm`.
    Dance { bpm: u16 },
    /// A call started (mode): quiet, no sound, no particles.
    Quiet,
    /// Focus mode (mode): calm, damped, few reactions.
    Focus,
    /// Ends every mode, and a hold.
    Calm,
    /// The music stopped (mode): ends Dance only.
    DanceEnd,
    /// The call ended (mode): ends Quiet only.
    QuietEnd,
    /// Focus mode is off (mode): ends Focus only.
    FocusEnd,
    /// Something good happened to it (a success, a treat).
    Delighted,
    /// Something to look at.
    Curious,
    /// A meeting starts soon: knocks on the glass with the antenna ringing
    /// like a phone. Not part of the nudge series.
    MeetingSoon,
    /// It says a remark of its own in the speech bubble: a glance up at
    /// the bubble, then a little nod (procedural, every kind).
    Remark,
    /// Something is being brought to it (a drag over its body): it gets
    /// ready to catch, held until the catch or [`ReactionQueue::end`].
    Expecting,
    /// It caught the one thing dropped on it.
    Catch,
    /// It caught several things at once.
    CatchMany,
    /// What it held was taken from its arms: empty-handed again.
    Gave,
}

/// How a reaction occupies the stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Pulse,
    Hold,
    Mode,
}

impl Reaction {
    pub fn sort(self) -> Sort {
        match self {
            Self::Failed | Self::Expecting => Sort::Hold,
            Self::Dance { .. }
            | Self::Quiet
            | Self::Focus
            | Self::Calm
            | Self::DanceEnd
            | Self::QuietEnd
            | Self::FocusEnd => Sort::Mode,
            _ => Sort::Pulse,
        }
    }

    /// Higher interrupts lower (0..=9).
    pub fn priority(self) -> u8 {
        match self {
            Self::Failed => 8,
            Self::Done => 7,
            Self::Nudge | Self::MeetingSoon => 6,
            Self::Surprised | Self::Catch | Self::CatchMany => 5,
            Self::Delighted | Self::Wake | Self::Gave => 4,
            Self::Thinking | Self::Expecting => 3,
            Self::Curious | Self::Remark => 2,
            Self::Sleepy => 1,
            Self::Dance { .. }
            | Self::Quiet
            | Self::Focus
            | Self::Calm
            | Self::DanceEnd
            | Self::QuietEnd
            | Self::FocusEnd => 0,
        }
    }

    /// Seconds after it starts before it may start again.
    pub fn cooldown(self) -> f64 {
        match self {
            Self::Failed | Self::Done | Self::Delighted => 2.0,
            // A drag may come and go, a second drop follow the first.
            Self::Expecting | Self::Catch | Self::CatchMany => 0.3,
            Self::Gave => 1.0,
            Self::Surprised => 3.0,
            Self::Thinking | Self::Wake | Self::Remark => 5.0,
            Self::Nudge | Self::MeetingSoon => 8.0,
            Self::Curious => 10.0,
            Self::Sleepy => 60.0,
            Self::Dance { .. }
            | Self::Quiet
            | Self::Focus
            | Self::Calm
            | Self::DanceEnd
            | Self::QuietEnd
            | Self::FocusEnd => 0.0,
        }
    }

    /// Seconds a pulse holds the stage (its clip's length, docs/creature.md); for a
    /// hold, the least it shows before a lower pulse may end it. Zero for modes.
    pub fn duration(self) -> f64 {
        match self {
            Self::Done => 1.8,
            Self::Failed => 1.5,
            Self::Nudge | Self::MeetingSoon => 1.0,
            Self::Surprised => 0.8,
            Self::Thinking => 1.0,
            Self::Delighted | Self::Remark | Self::Catch => 1.2,
            Self::Curious | Self::Wake | Self::CatchMany | Self::Gave => 1.5,
            // Anything may take the stage from it: the catch does.
            Self::Expecting => 0.0,
            Self::Sleepy => 2.0,
            Self::Dance { .. }
            | Self::Quiet
            | Self::Focus
            | Self::Calm
            | Self::DanceEnd
            | Self::QuietEnd
            | Self::FocusEnd => 0.0,
        }
    }

    fn key(self) -> Discriminant<Self> {
        std::mem::discriminant(&self)
    }
}

/// The lasting states the mode reactions set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modes {
    pub focus: bool,
    pub in_call: bool,
    pub music_bpm: Option<u16>,
}

impl Modes {
    fn quiet(self) -> bool {
        self.focus || self.in_call
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Playing {
    reaction: Reaction,
    started: f64,
}

#[derive(Clone, Debug, Default)]
pub struct ReactionQueue {
    clock: f64,
    /// Waiting, with when each was pushed.
    pending: Vec<(Reaction, f64)>,
    current: Option<Playing>,
    /// When each kind last started.
    started: Vec<(Discriminant<Reaction>, f64)>,
    /// Nudges in the current series, and when the last one started.
    nudges: (u32, f64),
    modes: Modes,
}

impl ReactionQueue {
    /// Offers `reaction`; returns whether it was taken (to wait, or as a mode).
    pub fn push(&mut self, reaction: Reaction) -> bool {
        if reaction.sort() == Sort::Mode {
            self.set_mode(reaction);
            return true;
        }
        if self.modes.quiet() && reaction.priority() < QUIET_PRIORITY {
            return false;
        }
        if let Some(waiting) = self
            .pending
            .iter_mut()
            .find(|(r, _)| r.key() == reaction.key())
        {
            *waiting = (reaction, self.clock);
            return true;
        }
        // It expects for as long as it is on stage, not for a set time.
        let playing = self.current.is_some_and(|p| {
            p.reaction.key() == reaction.key()
                && (reaction == Reaction::Expecting
                    || self.clock - p.started < p.reaction.duration())
        });
        if playing || self.cooling(reaction) || self.nudged_enough(reaction) {
            return false;
        }
        self.pending.push((reaction, self.clock));
        true
    }

    /// Advances `dt` seconds: ends a finished pulse, drops stale waiting
    /// reactions, and starts the most important one if it may.
    pub fn update(&mut self, dt: f64) {
        self.clock += dt.max(0.0);
        let clock = self.clock;
        self.pending
            .retain(|&(_, at)| clock - at <= MAX_PENDING_AGE);
        if let Some(playing) = self.current
            && playing.reaction.sort() == Sort::Pulse
            && clock - playing.started >= playing.reaction.duration()
        {
            self.current = None;
        }
        let Some(best) = self.best_pending() else {
            return;
        };
        let candidate = self.pending[best].0;
        let may_start = match self.current {
            None => true,
            Some(playing) if playing.reaction.sort() == Sort::Hold => {
                candidate.priority() > playing.reaction.priority()
                    || clock - playing.started >= playing.reaction.duration()
            }
            Some(playing) => candidate.priority() > playing.reaction.priority(),
        };
        if may_start {
            self.pending.remove(best);
            self.start(candidate);
        }
    }

    /// The reaction on stage and how long it has played (seconds).
    pub fn current(&self) -> Option<(Reaction, f64)> {
        self.current.map(|p| (p.reaction, self.clock - p.started))
    }

    /// The reactions waiting, oldest first.
    pub fn pending(&self) -> impl Iterator<Item = Reaction> + '_ {
        self.pending.iter().map(|&(r, _)| r)
    }

    pub fn modes(&self) -> Modes {
        self.modes
    }

    /// Ends a hold (the pointer came near the drooping creature).
    pub fn release_hold(&mut self) {
        if self
            .current
            .is_some_and(|p| p.reaction.sort() == Sort::Hold)
        {
            self.current = None;
        }
    }

    /// Ends `reaction` if it is the one on stage, and forgets it if it
    /// waits (the drag it expected went away).
    pub fn end(&mut self, reaction: Reaction) {
        self.pending.retain(|(r, _)| r.key() != reaction.key());
        if self
            .current
            .is_some_and(|p| p.reaction.key() == reaction.key())
        {
            self.current = None;
        }
    }

    fn set_mode(&mut self, reaction: Reaction) {
        match reaction {
            Reaction::Dance { bpm } => self.modes.music_bpm = Some(bpm),
            Reaction::Quiet => self.modes.in_call = true,
            Reaction::Focus => self.modes.focus = true,
            Reaction::DanceEnd => self.modes.music_bpm = None,
            Reaction::QuietEnd => self.modes.in_call = false,
            Reaction::FocusEnd => self.modes.focus = false,
            _ => {
                self.modes = Modes::default();
                self.nudges = (0, 0.0);
                self.release_hold();
            }
        }
    }

    fn best_pending(&self) -> Option<usize> {
        // Oldest first, so on a tie the earliest wins.
        (0..self.pending.len())
            .rev()
            .max_by_key(|&i| self.pending[i].0.priority())
    }

    fn start(&mut self, reaction: Reaction) {
        self.current = Some(Playing {
            reaction,
            started: self.clock,
        });
        match self
            .started
            .iter_mut()
            .find(|(key, _)| *key == reaction.key())
        {
            Some(entry) => entry.1 = self.clock,
            None => self.started.push((reaction.key(), self.clock)),
        }
        if reaction == Reaction::Nudge {
            let (count, last) = self.nudges;
            let fresh = count == 0 || self.clock - last >= NUDGE_RESET;
            self.nudges = (if fresh { 1 } else { count + 1 }, self.clock);
        }
    }

    fn cooling(&self, reaction: Reaction) -> bool {
        self.started
            .iter()
            .any(|&(key, at)| key == reaction.key() && self.clock - at < reaction.cooldown())
    }

    fn nudged_enough(&self, reaction: Reaction) -> bool {
        let (count, last) = self.nudges;
        reaction == Reaction::Nudge && count >= NUDGE_SERIES && self.clock - last < NUDGE_RESET
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn queue_with(reactions: &[Reaction]) -> ReactionQueue {
        let mut queue = ReactionQueue::default();
        for &reaction in reactions {
            queue.push(reaction);
        }
        queue
    }

    fn on_stage(queue: &ReactionQueue) -> Option<Reaction> {
        queue.current().map(|(reaction, _)| reaction)
    }

    #[test]
    fn a_burst_coalesces_and_the_most_important_plays_first() {
        let mut queue = queue_with(&[
            Reaction::Surprised,
            Reaction::Surprised,
            Reaction::Curious,
            Reaction::Done,
            Reaction::Surprised,
        ]);
        assert_eq!(queue.pending().count(), 3);
        queue.update(0.0);
        assert_eq!(on_stage(&queue), Some(Reaction::Done));
        // Done lasts 1.8 s; then the next most important.
        queue.update(1.9);
        assert_eq!(on_stage(&queue), Some(Reaction::Surprised));
        queue.update(0.9);
        assert_eq!(on_stage(&queue), Some(Reaction::Curious));
    }

    #[test]
    fn it_expects_what_is_brought_until_the_catch_or_until_it_goes_away() {
        // Held as long as the drag is over it.
        let mut queue = queue_with(&[Reaction::Expecting]);
        queue.update(0.0);
        queue.update(30.0);
        assert_eq!(on_stage(&queue), Some(Reaction::Expecting));
        assert!(!queue.push(Reaction::Expecting), "already expecting");
        // The catch takes the stage at once, then leaves it free.
        assert!(queue.push(Reaction::Catch));
        queue.update(0.0);
        assert_eq!(on_stage(&queue), Some(Reaction::Catch));
        queue.update(1.3);
        assert_eq!(on_stage(&queue), None);
        // The drag goes away: it stops expecting, on stage or waiting.
        let mut queue = queue_with(&[Reaction::Expecting]);
        queue.update(1.0);
        queue.end(Reaction::Expecting);
        assert_eq!(on_stage(&queue), None);
        let mut queue = queue_with(&[Reaction::Done]);
        queue.update(0.0);
        queue.push(Reaction::Expecting);
        queue.end(Reaction::Expecting);
        assert_eq!(queue.pending().count(), 0);
        queue.end(Reaction::Expecting);
        assert_eq!(on_stage(&queue), Some(Reaction::Done), "only what it names");
    }

    #[test]
    fn a_second_drop_is_caught_right_after_the_first_and_a_call_keeps_it_still() {
        let mut queue = queue_with(&[Reaction::Catch]);
        queue.update(0.0);
        queue.update(0.5);
        assert!(queue.push(Reaction::CatchMany));
        queue.update(1.0);
        assert_eq!(on_stage(&queue), Some(Reaction::CatchMany));
        queue.update(2.0);
        assert!(queue.push(Reaction::Gave));
        queue.update(0.0);
        assert_eq!(on_stage(&queue), Some(Reaction::Gave));
        // In a call or a Focus it catches without a show.
        let mut queue = queue_with(&[Reaction::Quiet]);
        for reaction in [
            Reaction::Expecting,
            Reaction::Catch,
            Reaction::CatchMany,
            Reaction::Gave,
        ] {
            assert!(!queue.push(reaction), "{reaction:?}");
        }
        queue.update(0.1);
        assert_eq!(on_stage(&queue), None);
    }

    #[test]
    fn ties_go_to_the_oldest() {
        let mut queue = queue_with(&[Reaction::Wake, Reaction::Delighted]);
        queue.update(0.0);
        assert_eq!(on_stage(&queue), Some(Reaction::Wake));
    }

    #[test]
    fn higher_priority_interrupts_lower() {
        let mut queue = queue_with(&[Reaction::Curious]);
        queue.update(0.1);
        assert!(!queue.push(Reaction::Curious), "already playing");
        queue.push(Reaction::Failed);
        queue.update(0.1);
        assert_eq!(on_stage(&queue), Some(Reaction::Failed));
        // A lower one waits behind a playing pulse.
        let mut queue = queue_with(&[Reaction::Done]);
        queue.update(0.0);
        queue.push(Reaction::Surprised);
        queue.update(0.5);
        assert_eq!(on_stage(&queue), Some(Reaction::Done));
    }

    #[test]
    fn cooldown_drops_repeats() {
        let mut queue = queue_with(&[Reaction::Surprised]);
        queue.update(0.0);
        queue.update(1.0);
        assert_eq!(on_stage(&queue), None);
        assert!(!queue.push(Reaction::Surprised), "1 s after it started");
        queue.update(2.5);
        assert!(queue.push(Reaction::Surprised), "3.5 s after");
    }

    #[test]
    fn stale_reactions_are_dropped() {
        let mut queue = queue_with(&[Reaction::Failed]);
        queue.update(0.0);
        // Curious waits behind the hold, which only a higher one interrupts
        // before its minimum, then grows too old.
        queue.push(Reaction::Curious);
        queue.update(1.0);
        queue.update(MAX_PENDING_AGE);
        assert_eq!(queue.pending().count(), 0);
    }

    #[test]
    fn a_hold_stays_until_the_next_event_or_a_release() {
        let mut queue = queue_with(&[Reaction::Failed]);
        queue.update(0.0);
        queue.update(30.0);
        assert_eq!(on_stage(&queue), Some(Reaction::Failed));
        queue.push(Reaction::Curious);
        queue.update(0.1);
        assert_eq!(
            on_stage(&queue),
            Some(Reaction::Curious),
            "any pulse ends it"
        );

        let mut queue = queue_with(&[Reaction::Failed]);
        queue.update(0.0);
        queue.release_hold();
        assert_eq!(on_stage(&queue), None);
    }

    #[test]
    fn nudges_come_three_at_a_time() {
        let mut queue = ReactionQueue::default();
        let mut started = 0;
        for _ in 0..6 {
            if queue.push(Reaction::Nudge) {
                queue.update(0.0);
                started += 1;
            }
            queue.update(Reaction::Nudge.cooldown());
        }
        assert_eq!(started, NUDGE_SERIES);
        queue.update(NUDGE_RESET);
        assert!(queue.push(Reaction::Nudge), "a new series");
    }

    #[test]
    fn modes_last_until_calm_and_quiet_the_small_stuff() {
        let mut queue = queue_with(&[Reaction::Quiet, Reaction::Dance { bpm: 96 }]);
        assert_eq!(
            queue.modes(),
            Modes {
                focus: false,
                in_call: true,
                music_bpm: Some(96)
            }
        );
        queue.update(0.0);
        assert_eq!(on_stage(&queue), None, "modes never take the stage");
        assert!(!queue.push(Reaction::Surprised), "quiet during a call");
        assert!(queue.push(Reaction::Nudge), "a meeting soon still knocks");
        queue.push(Reaction::Calm);
        assert_eq!(queue.modes(), Modes::default());
        assert!(queue.push(Reaction::Surprised));
    }

    #[test]
    fn each_mode_ends_on_its_own() {
        let mut queue = queue_with(&[
            Reaction::Quiet,
            Reaction::Focus,
            Reaction::Dance { bpm: 96 },
        ]);
        queue.push(Reaction::QuietEnd);
        assert_eq!(
            queue.modes(),
            Modes {
                focus: true,
                in_call: false,
                music_bpm: Some(96)
            },
            "the call ended, focus and music go on"
        );
        queue.push(Reaction::DanceEnd);
        assert_eq!(queue.modes().music_bpm, None);
        assert!(queue.modes().focus);
        queue.push(Reaction::FocusEnd);
        assert_eq!(queue.modes(), Modes::default());
        // Ending one mode leaves a droop and the nudge series alone.
        let mut queue = queue_with(&[Reaction::Failed]);
        queue.update(0.0);
        queue.push(Reaction::QuietEnd);
        assert_eq!(on_stage(&queue), Some(Reaction::Failed));
        assert_eq!(Reaction::FocusEnd.sort(), Sort::Mode);
    }
}
