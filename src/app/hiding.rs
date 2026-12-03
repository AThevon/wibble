//! Hiding, the app's side (docs/creature.md, "Hiding"): when the creature
//! comes back on its own, how its window is cut at the edge it hides at
//! (both pure: [`HideTimer`], [`cut_at`]), and the core's part: what to
//! close before it goes, the menu while it hides. The behaviour does the
//! hiding itself.
//!
//! The timer runs on a clock that counts the Mac's sleep, so an hour asked
//! for is an hour of the user's day: hidden before a night's sleep, it is
//! back when the Mac wakes. During a call or a Focus it waits for the end
//! before it comes back on its own (a click or the shortcut bring it back
//! at once, quietly).
//!
//! A call or a screen share sends it out of sight on its own
//! ([`ForCall`], while a module holds `Stance::Out`): it leaves at the
//! nearest edge once nothing of Wibble's is being read (Settings, the
//! welcome), comes back when the call ends, and stays if the user calls
//! it back meanwhile. Sent by `Stance::Gone` (a game in front), nothing
//! of it shows once it is out of sight ([`vanishes`]): no peek at the
//! edge, nothing to click, nothing drawn, until it comes back. The same
//! goes for a hide the user asks for (the menu, the pocket, the menu
//! bar) while Settings say it hides completely ([`Hiding::whole`]); a drop
//! at an edge always leaves it peeking. While nothing of it shows, its
//! icon is in the menu bar even if turned off, to call it back.

use objc2_foundation::{NSPoint, NSRect};

use crate::behavior::World;
use crate::creature::scene::{HideEdge, HidePhase};
use crate::daytime::Moment;
use crate::module::HideFor;
use crate::ui::design::motion;

use super::core::Core;

/// The core's hiding: its timer on a clock that counts sleep.
pub(crate) struct Hiding {
    pub timer: HideTimer,
    /// What the call under way did to it.
    pub call: ForCall,
    /// The hide under way was asked for by the user while it hides
    /// completely: nothing of it shows once it is tucked away.
    pub whole: bool,
    epoch: Moment,
}

impl Hiding {
    pub fn new() -> Hiding {
        Hiding {
            timer: HideTimer::default(),
            call: ForCall::default(),
            whole: false,
            epoch: Moment::now(),
        }
    }

    /// Seconds since the app started, the Mac's sleep included.
    fn now(&self) -> f64 {
        Moment::now()
            .saturating_duration_since(self.epoch)
            .as_secs_f64()
    }
}

impl Core {
    /// Out of the way for `length` (`None`: the setting's), at the edge
    /// nearest in `world`: the welcome, the pocket, the detail view and the
    /// bubble go first.
    pub(crate) fn hide(&mut self, length: Option<HideFor>, world: &World) {
        // Not while it swaps for another kind: that is its own way down;
        // nor while it is out of sight for the welcome, or coming in.
        if self.creature.is_hidden()
            || self.swap.is_some()
            || self.creature.is_backstage()
            || self.creature.is_arriving()
        {
            return;
        }
        // A welcome under way is put aside, as when its window is closed.
        self.pause_welcome();
        self.pocket.hide();
        self.detail.hide();
        self.expression.put_away();
        let edge = self.creature.nearest_edge(world);
        if self.creature.hide(edge, motion::reduced()) {
            if let Some(length) = length {
                self.hiding.timer.ask(length);
            }
            self.hiding.whole = false;
            self.after_hiding_changed();
        }
    }

    /// Hidden at the user's asking (the menu, the pocket, the menu bar):
    /// as [`Core::hide`], completely when Settings say so.
    pub(crate) fn hide_asked(&mut self, length: Option<HideFor>, world: &World) {
        let was = self.creature.is_hidden();
        self.hide(length, world);
        if !was && self.creature.is_hidden() {
            self.hiding.whole = self.setup.hide_whole;
        }
    }

    /// Back from hiding, now.
    pub(crate) fn come_back(&mut self) {
        if self.creature.is_hidden() && self.swap.is_none() {
            self.creature.come_back();
            self.after_hiding_changed();
        }
    }

    /// A call or a screen share sends it out of sight, and its end calls
    /// it back: before [`Core::tend_hiding`], on every tick.
    pub(crate) fn tend_call(&mut self, world: &World) {
        // Settings or the welcome being read stay open, and so does the
        // pocket (a question being typed or dictated to it, which turns
        // the microphone on): it goes once they are closed. Nor while it
        // cannot hide (in the hand, not on the desktop yet): nothing is
        // closed for a hide that would not happen.
        let free = self.swap.is_none()
            && self.welcome.is_none()
            && !self.detail.is_visible()
            && !self.pocket.is_visible()
            && !self.creature.is_carried()
            && !self.creature.is_backstage()
            && !self.creature.is_arriving();
        let out = self.stances.is_out();
        let hidden = self.creature.is_hidden();
        match self.hiding.call.tick(out, hidden, free) {
            Some(Move::Leave) => self.hide(Some(HideFor::UntilCalled), world),
            Some(Move::Return) => self.come_back(),
            None => {}
        }
    }

    /// Out of sight for a game, or hidden completely at the user's
    /// asking: nothing of it on screen (see [`vanishes`]).
    pub(crate) fn vanished(&self) -> bool {
        let phase = self.creature.hiding().map(|(_, phase)| phase);
        vanishes(self.stances.is_gone(), self.hiding.call, phase)
            || hidden_whole(self.hiding.whole, phase)
    }

    /// After the behaviour's steps: a hide that started on its own (a drop
    /// at an edge) closes what is open; the time up calls it back; the menu
    /// follows.
    pub(crate) fn tend_hiding(&mut self) {
        // A swap goes underground and back on its own, the windows open.
        if self.swap.is_some() {
            return;
        }
        let hidden = self.creature.is_hidden();
        let now = self.hiding.now();
        let hushed = self.creature.is_hushed();
        if self
            .hiding
            .timer
            .tick(hidden, now, self.setup.hide_for, hushed)
        {
            self.creature.come_back();
        }
        // An answer kept while a call or a Focus went on: once it ends,
        // the creature comes back to say it.
        if hidden && !hushed && self.expression.has_answer() {
            self.creature.come_back();
        }
        if self.creature.is_hidden() != self.hiding.timer.was_hidden {
            self.after_hiding_changed();
        }
    }

    /// The creature went or came back: nothing stays open over its
    /// hiding place, and the menu offers the other way.
    fn after_hiding_changed(&mut self) {
        let hidden = self.creature.is_hidden();
        self.hiding.timer.was_hidden = hidden;
        if !hidden {
            self.hiding.whole = false;
        }
        if hidden {
            self.pause_welcome();
            self.pocket.hide();
            self.detail.hide();
            self.expression.put_away();
        }
        self.refresh_menu();
    }
}

/// What a call or a screen share did to the creature, so its end undoes
/// only that. Pure.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ForCall {
    /// No call, or one that has not sent it away yet.
    #[default]
    Idle,
    /// Told to leave on the last tick: gone if it hides now.
    Leaving,
    /// Out of sight for the call: its end brings it back.
    Gone,
    /// In sight or hidden by the user's own hand: the call's end changes
    /// nothing (it hid before the call, or was called back during it).
    Left,
}

/// What the core does for a call on this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Move {
    Leave,
    Return,
}

impl ForCall {
    /// One tick: `out` while a call or a share wants it out of sight,
    /// `hidden` whether it hides now, `free` whether it may leave now
    /// (nothing of Wibble's is being read).
    pub fn tick(&mut self, out: bool, hidden: bool, free: bool) -> Option<Move> {
        if !out {
            let gone = matches!(self, ForCall::Gone | ForCall::Leaving);
            *self = ForCall::Idle;
            return (gone && hidden).then_some(Move::Return);
        }
        match *self {
            // Hidden already: by the user, who decides when it is back.
            ForCall::Idle if hidden => *self = ForCall::Left,
            ForCall::Idle if free => {
                *self = ForCall::Leaving;
                return Some(Move::Leave);
            }
            ForCall::Idle => {}
            // It could not hide (carried, swapping): asked again.
            ForCall::Leaving => *self = if hidden { ForCall::Gone } else { ForCall::Idle },
            // Called back during the call: it stays.
            ForCall::Gone if !hidden => *self = ForCall::Left,
            ForCall::Gone | ForCall::Left => {}
        }
        None
    }
}

/// Whether nothing of the creature shows: a module holds `Stance::Gone`
/// (`gone`), the hide under way is the one it sent (`call`), and it is
/// tucked at its edge (`phase`). It leaves and comes back in sight; hidden
/// by the user's own hand, or called back, it is left as it is.
pub(crate) fn vanishes(gone: bool, call: ForCall, phase: Option<HidePhase>) -> bool {
    gone && call == ForCall::Gone && phase == Some(HidePhase::Peeking)
}

/// Whether nothing of the creature shows for a hide the user asked for
/// completely (`whole`): once tucked at its edge (`phase`); it leaves and
/// comes back in sight.
pub(crate) fn hidden_whole(whole: bool, phase: Option<HidePhase>) -> bool {
    whole && phase == Some(HidePhase::Peeking)
}

/// The time it hides for, and since when.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct HideTimer {
    /// The length asked for the next hide (the menu's choices), over the
    /// setting.
    asked: Option<HideFor>,
    /// Since when it hides (seconds on the clock), and for how long
    /// (`None`: until called).
    since: Option<(f64, Option<f64>)>,
    /// Whether it hid on the last tick.
    pub was_hidden: bool,
}

impl HideTimer {
    /// The next hide lasts `length`, whatever the setting says.
    pub fn ask(&mut self, length: HideFor) {
        self.asked = Some(length);
    }

    /// One tick: whether the creature hides now (`hidden`), at `now`
    /// (seconds on a clock that counts sleep), the setting's length, and
    /// whether a call or a Focus is on. True when it is time to call it back.
    pub fn tick(&mut self, hidden: bool, now: f64, setting: HideFor, hushed: bool) -> bool {
        if !hidden {
            self.since = None;
            self.asked = None;
            return false;
        }
        let (since, length) = *self.since.get_or_insert_with(|| {
            let length = self.asked.take().unwrap_or(setting).seconds();
            (now, length)
        });
        let Some(length) = length else {
            return false;
        };
        !hushed && now - since >= length
    }

    /// Seconds before it comes back on its own, while it hides with a time.
    #[cfg(test)]
    pub fn left(&self, now: f64) -> Option<f64> {
        let (since, length) = self.since?;
        Some((length? - (now - since)).max(0.0))
    }
}

/// The creature's window `frame` (already kept on its display) with its
/// edge on `edge` of the display's visible area, so whatever goes past it
/// is cut: the floor for the bottom (never over the Dock), the side
/// otherwise.
pub(crate) fn cut_at(frame: NSRect, edge: HideEdge, visible: NSRect) -> NSRect {
    let mut origin = frame.origin;
    match edge {
        HideEdge::Bottom => origin.y = origin.y.max(visible.origin.y),
        HideEdge::Left => origin.x = origin.x.max(visible.origin.x),
        HideEdge::Right => {
            origin.x = origin
                .x
                .min(visible.origin.x + visible.size.width - frame.size.width);
        }
        // Never over the menu bar.
        HideEdge::Top => {
            origin.y = origin
                .y
                .min(visible.origin.y + visible.size.height - frame.size.height);
        }
    }
    NSRect::new(NSPoint::new(origin.x, origin.y), frame.size)
}

#[cfg(test)]
mod tests {
    use objc2_foundation::NSSize;

    use super::*;

    #[test]
    fn hidden_completely_nothing_shows_once_tucked_away() {
        assert!(hidden_whole(true, Some(HidePhase::Peeking)));
        // Going and coming back are seen.
        assert!(!hidden_whole(true, Some(HidePhase::Leaving)));
        assert!(!hidden_whole(true, Some(HidePhase::Returning)));
        assert!(!hidden_whole(true, None));
        // A little (or dropped at an edge): it peeks.
        assert!(!hidden_whole(false, Some(HidePhase::Peeking)));
    }

    #[test]
    fn nothing_shows_only_once_tucked_away_for_a_game() {
        assert!(vanishes(true, ForCall::Gone, Some(HidePhase::Peeking)));
        // Going and coming back are seen.
        assert!(!vanishes(true, ForCall::Gone, Some(HidePhase::Leaving)));
        assert!(!vanishes(true, ForCall::Gone, Some(HidePhase::Returning)));
        assert!(!vanishes(true, ForCall::Leaving, Some(HidePhase::Leaving)));
        // Hidden by the user before, or called back: left as it is.
        assert!(!vanishes(true, ForCall::Left, Some(HidePhase::Peeking)));
        assert!(!vanishes(true, ForCall::Left, None));
        // Out for a call: its peek stays.
        assert!(!vanishes(false, ForCall::Gone, Some(HidePhase::Peeking)));
    }

    #[test]
    fn it_comes_back_once_its_time_is_up() {
        let mut timer = HideTimer::default();
        assert!(!timer.tick(true, 100.0, HideFor::Quarter, false));
        assert_eq!(timer.left(100.0), Some(900.0));
        assert!(!timer.tick(true, 999.0, HideFor::Quarter, false));
        assert!(timer.tick(true, 1000.0, HideFor::Quarter, false));
        // Back: the next hide starts its own time.
        assert!(!timer.tick(false, 1001.0, HideFor::Quarter, false));
        assert!(!timer.tick(true, 2000.0, HideFor::Hour, false));
        assert!(!timer.tick(true, 2000.0 + 3599.0, HideFor::Hour, false));
        assert!(timer.tick(true, 2000.0 + 3600.0, HideFor::Hour, false));
    }

    #[test]
    fn until_called_it_stays_put() {
        let mut timer = HideTimer::default();
        for t in [0.0, 3600.0, 86_400.0 * 3.0] {
            assert!(!timer.tick(true, t, HideFor::UntilCalled, false));
        }
        assert_eq!(timer.left(10.0), None);
    }

    #[test]
    fn a_length_asked_wins_over_the_setting_once() {
        let mut timer = HideTimer::default();
        timer.ask(HideFor::UntilCalled);
        assert!(!timer.tick(true, 0.0, HideFor::Quarter, false));
        assert!(!timer.tick(true, 5000.0, HideFor::Quarter, false));
        timer.tick(false, 5001.0, HideFor::Quarter, false);
        assert!(!timer.tick(true, 6000.0, HideFor::Quarter, false));
        assert!(timer.tick(true, 6900.0, HideFor::Quarter, false));
    }

    #[test]
    fn a_change_of_setting_while_hidden_keeps_its_time() {
        let mut timer = HideTimer::default();
        timer.tick(true, 0.0, HideFor::Hour, false);
        assert!(!timer.tick(true, 900.0, HideFor::Quarter, false));
    }

    #[test]
    fn a_call_or_a_focus_makes_it_wait() {
        let mut timer = HideTimer::default();
        timer.tick(true, 0.0, HideFor::Quarter, false);
        assert!(!timer.tick(true, 2000.0, HideFor::Quarter, true));
        assert!(timer.tick(true, 2500.0, HideFor::Quarter, false));
    }

    #[test]
    fn the_mac_asleep_counts() {
        // The clock counts sleep: a jump of hours on waking is time up.
        let mut timer = HideTimer::default();
        timer.tick(true, 10.0, HideFor::Hour, false);
        assert!(timer.tick(true, 10.0 + 8.0 * 3600.0, HideFor::Hour, false));
    }

    #[test]
    fn a_call_sends_it_away_and_its_end_brings_it_back() {
        let mut call = ForCall::default();
        assert_eq!(call.tick(false, false, true), None);
        assert_eq!(call.tick(true, false, true), Some(Move::Leave));
        // It hides: nothing more is asked while the call lasts.
        for _ in 0..3 {
            assert_eq!(call.tick(true, true, true), None);
        }
        assert_eq!(call, ForCall::Gone);
        assert_eq!(call.tick(false, true, true), Some(Move::Return));
        assert_eq!(call.tick(false, false, true), None);
        // The next call sends it away again.
        assert_eq!(call.tick(true, false, true), Some(Move::Leave));
    }

    #[test]
    fn called_back_during_the_call_it_stays_until_the_next_one() {
        let mut call = ForCall::default();
        call.tick(true, false, true);
        call.tick(true, true, true);
        // A click or the shortcut: back in sight.
        for _ in 0..3 {
            assert_eq!(call.tick(true, false, true), None);
        }
        assert_eq!(call, ForCall::Left);
        // Hidden again by hand: the end of the call leaves it there.
        assert_eq!(call.tick(true, true, true), None);
        assert_eq!(call.tick(false, true, true), None);
        assert_eq!(call, ForCall::Idle);
    }

    #[test]
    fn hidden_before_the_call_it_is_not_brought_back_by_its_end() {
        let mut call = ForCall::default();
        assert_eq!(call.tick(true, true, true), None);
        assert_eq!(call.tick(false, true, true), None);
    }

    #[test]
    fn it_waits_for_settings_to_close_and_asks_again_when_it_could_not_hide() {
        let mut call = ForCall::default();
        // Settings are being read.
        assert_eq!(call.tick(true, false, false), None);
        assert_eq!(call.tick(true, false, true), Some(Move::Leave));
        // Carried at that moment: it did not hide.
        assert_eq!(call.tick(true, false, true), None);
        assert_eq!(call.tick(true, false, true), Some(Move::Leave));
        assert_eq!(call.tick(true, true, true), None);
        // The call ends before it is seen hiding: back all the same.
        let mut short = ForCall::default();
        assert_eq!(short.tick(true, false, true), Some(Move::Leave));
        assert_eq!(short.tick(false, true, true), Some(Move::Return));
    }

    #[test]
    fn told_to_stay_during_the_call_it_comes_back_at_once() {
        // The setting turned off during a call: `out` ends, the call not.
        let mut call = ForCall::default();
        call.tick(true, false, true);
        call.tick(true, true, true);
        assert_eq!(call.tick(false, true, true), Some(Move::Return));
    }

    fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
        NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
    }

    #[test]
    fn the_window_is_cut_at_its_edge_of_the_visible_area() {
        // A display with a 70 pt Dock at the bottom and a menu bar.
        let visible = rect(0.0, 70.0, 1440.0, 805.0);
        let window = rect(600.0, 43.0, 180.0, 252.0);
        let bottom = cut_at(window, HideEdge::Bottom, visible);
        assert_eq!(
            bottom.origin,
            NSPoint::new(600.0, 70.0),
            "never over the Dock"
        );
        assert_eq!(bottom.size, window.size);
        let past_right = rect(1350.0, 300.0, 180.0, 252.0);
        assert_eq!(
            cut_at(past_right, HideEdge::Right, visible).origin.x,
            1440.0 - 180.0
        );
        let past_left = rect(-90.0, 300.0, 180.0, 252.0);
        assert_eq!(cut_at(past_left, HideEdge::Left, visible).origin.x, 0.0);
        // Over the top (a welcome's peek): never over the menu bar.
        let past_top = rect(600.0, 760.0, 180.0, 252.0);
        assert_eq!(
            cut_at(past_top, HideEdge::Top, visible).origin.y,
            875.0 - 252.0
        );
        // A Dock on the left: the peek stays clear of it.
        let docked = rect(80.0, 0.0, 1360.0, 875.0);
        assert_eq!(cut_at(past_left, HideEdge::Left, docked).origin.x, 80.0);
    }
}
