//! An alert a module holds until the user saw it (`Host::alert`): when
//! its bubble comes out, how the creature calls for attention, the small
//! sign it makes again while it is not seen, and what a click on the
//! creature does meanwhile. Pure.
//!
//! The bubble does not go by itself: it stays until a click on the
//! creature (or on the bubble's one button), which only says "seen" and
//! does not open the pocket that time. It steps aside for a question waiting for a yes
//! or no and for an answer, and while it cannot show (the creature
//! carried, a call, the pocket, the window or the menu open); it comes
//! back after, without calling again. A module that lets go of its alert
//! and holds it again (the user was away and is back) gets the whole
//! call once more.

use crate::creature::Reaction;
use crate::module::{Alert, Call, Input, Value};

/// Between two small signs while the alert is not seen, seconds.
pub(crate) const RENUDGE: f64 = 150.0;
/// No more sign once the alert has been out this long: the bubble stays.
pub(crate) const RENUDGE_FOR: f64 = 30.0 * 60.0;
/// The second beat of a call comes this long after the first.
pub(crate) const BEAT: f64 = 0.9;

/// The alert held now, as the machine reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Held {
    pub serial: u32,
    pub call: Call,
    pub renudge: bool,
}

/// What to do about the alert this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Nothing,
    /// The bubble comes out with the call's first beat, announced.
    Show(Call),
    /// The bubble comes out again after it stepped aside: no call.
    Reshow,
    /// The bubble goes in (not seen: it comes back).
    Hide,
    /// The call's second beat.
    Beat(Call),
    /// A small sign: it is still there.
    Nudge,
}

/// Where the alert stands.
#[derive(Debug, Default)]
pub(crate) struct Tending {
    /// The alert whose call played, while its module still holds it.
    played: Option<u32>,
    /// Its bubble is out.
    out: bool,
    /// When its call played.
    since: f64,
    /// When the creature last made a sign for it.
    signed: f64,
    /// The second beat to come, and when.
    beat: Option<(Call, f64)>,
}

impl Tending {
    /// One tick: `held` is the alert a module holds, `showable` whether
    /// its bubble may be out now, `now` seconds since launch.
    pub(crate) fn step(&mut self, held: Option<Held>, showable: bool, now: f64) -> Step {
        let Some(held) = held else {
            // Let go of: held again, it calls again.
            self.played = None;
            self.beat = None;
            return self.put_away();
        };
        if !showable {
            self.beat = None;
            return self.put_away();
        }
        if self.played != Some(held.serial) {
            self.played = Some(held.serial);
            self.out = true;
            self.since = now;
            self.signed = now;
            self.beat = Some((held.call, now + BEAT));
            return Step::Show(held.call);
        }
        if !self.out {
            self.out = true;
            // Back in sight: that is sign enough for a while.
            self.signed = now;
            return Step::Reshow;
        }
        if let Some((call, at)) = self.beat
            && now >= at
        {
            self.beat = None;
            return Step::Beat(call);
        }
        if held.renudge && now - self.signed >= RENUDGE && now - self.since < RENUDGE_FOR {
            self.signed = now;
            return Step::Nudge;
        }
        Step::Nothing
    }

    fn put_away(&mut self) -> Step {
        if std::mem::take(&mut self.out) {
            Step::Hide
        } else {
            Step::Nothing
        }
    }

    /// Its bubble is out.
    pub(crate) fn is_out(&self) -> bool {
        self.out
    }

    /// The user saw it: its bubble is put away by who heard the click.
    pub(crate) fn seen(&mut self) {
        self.out = false;
        self.beat = None;
    }
}

/// The reaction that opens a call: above a nap, so it wakes one. In a
/// Focus only the pulses of `QUIET_PRIORITY` and up play: each call
/// keeps one such beat (the knock, the ring, the cheer), so a Focus
/// shortens the call to that beat and never silences it; the startle
/// before a knock, the look after a ring and the joy after a cheer are
/// left out there.
pub(crate) fn first_beat(call: Call) -> Reaction {
    match call {
        Call::Knock => Reaction::Surprised,
        Call::Ring => Reaction::MeetingSoon,
        Call::Cheer => Reaction::Done,
    }
}

/// The reaction that follows it.
pub(crate) fn second_beat(call: Call) -> Reaction {
    match call {
        Call::Knock => Reaction::Nudge,
        Call::Ring => Reaction::Curious,
        Call::Cheer => Reaction::Delighted,
    }
}

/// What may come out over the creature's head this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Room {
    /// The alert's bubble: the creature can show it (`can_alert`), no
    /// question waits for a yes or no, no answer is being said.
    pub alert: bool,
    /// Anything ordinary (a remark, what a module notices, a pebble):
    /// never while an alert is held, seen or not yet shown. It waits.
    pub ordinary: bool,
}

/// The room there is, an alert `held` or not: one thing over its head,
/// the alert before anything ordinary, a question and an answer before
/// the alert.
pub(crate) fn room(
    held: bool,
    can_alert: bool,
    asking: bool,
    answering: bool,
    stage_free: bool,
) -> Room {
    Room {
        alert: can_alert && !asking && !answering,
        ordinary: stage_free && !held,
    }
}

/// The alert was seen: the first one held is let go of, and its module
/// is to be told with a press on its `Alert::seen`. `None` when none is
/// held.
pub(crate) fn take_seen<'a>(
    alerts: impl Iterator<Item = &'a mut Option<Alert>>,
) -> Option<(usize, Input)> {
    alerts.enumerate().find_map(|(slot, alert)| {
        let alert = alert.take()?;
        let press = Input {
            key: alert.seen,
            value: Value::Press,
        };
        Some((slot, press))
    })
}

/// What a click on the creature does, once it is neither hidden nor in
/// its welcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tap {
    /// The alert over its head is seen: nothing opens.
    Seen,
    /// The pocket is edited: it only nudges.
    NudgePocket,
    ClosePocket,
    CloseDetail,
    OpenPocket,
}

/// A click on the creature: an alert out over its head is said seen and
/// nothing else happens; else a click opens the pocket, a second one (or
/// one while the detail view is open) closes what is open.
pub(crate) fn tap(alert_out: bool, editing: bool, pocket: bool, detail: bool) -> Tap {
    if alert_out {
        Tap::Seen
    } else if editing {
        Tap::NudgePocket
    } else if pocket {
        Tap::ClosePocket
    } else if detail {
        Tap::CloseDetail
    } else {
        Tap::OpenPocket
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KNOCK: Held = Held {
        serial: 1,
        call: Call::Knock,
        renudge: true,
    };

    #[test]
    fn it_stays_until_it_is_let_go_of() {
        let mut tending = Tending::default();
        assert_eq!(tending.step(None, true, 0.0), Step::Nothing);
        assert_eq!(
            tending.step(Some(KNOCK), true, 1.0),
            Step::Show(Call::Knock)
        );
        assert!(tending.is_out());
        assert_eq!(
            tending.step(Some(KNOCK), true, 2.0),
            Step::Beat(Call::Knock)
        );
        // An ordinary bubble would have gone long ago: this one is out an
        // hour later, never hidden on its own.
        let mut now = 2.0;
        while now < 3600.0 {
            now += 1.0;
            let step = tending.step(Some(KNOCK), true, now);
            assert!(matches!(step, Step::Nothing | Step::Nudge), "{step:?}");
            assert!(tending.is_out());
        }
        assert_eq!(tending.step(None, true, now + 1.0), Step::Hide);
        assert!(!tending.is_out());
        assert_eq!(tending.step(None, true, now + 2.0), Step::Nothing);
    }

    #[test]
    fn the_call_plays_once_then_it_only_shows_again() {
        let mut tending = Tending::default();
        assert_eq!(
            tending.step(Some(KNOCK), true, 0.0),
            Step::Show(Call::Knock)
        );
        // The pocket opens over it before the second beat: no beat later.
        assert_eq!(tending.step(Some(KNOCK), false, 0.5), Step::Hide);
        assert_eq!(tending.step(Some(KNOCK), false, 5.0), Step::Nothing);
        assert_eq!(tending.step(Some(KNOCK), true, 9.0), Step::Reshow);
        assert_eq!(tending.step(Some(KNOCK), true, 10.0), Step::Nothing);
    }

    #[test]
    fn a_new_alert_calls_again_even_over_the_one_out() {
        let mut tending = Tending::default();
        tending.step(Some(KNOCK), true, 0.0);
        let ring = Held {
            serial: 2,
            call: Call::Ring,
            renudge: true,
        };
        assert_eq!(tending.step(Some(ring), true, 4.0), Step::Show(Call::Ring));
        assert_eq!(tending.step(Some(ring), true, 5.0), Step::Beat(Call::Ring));
    }

    #[test]
    fn let_go_of_and_held_again_it_calls_again() {
        // The user went away (the module lets go) and came back.
        let mut tending = Tending::default();
        tending.step(Some(KNOCK), true, 0.0);
        assert_eq!(tending.step(None, true, 60.0), Step::Hide);
        assert_eq!(
            tending.step(Some(KNOCK), true, 900.0),
            Step::Show(Call::Knock)
        );
    }

    #[test]
    fn it_does_not_show_while_it_cannot() {
        let mut tending = Tending::default();
        assert_eq!(tending.step(Some(KNOCK), false, 0.0), Step::Nothing);
        assert!(!tending.is_out());
        // The call waits for the moment it can show.
        assert_eq!(
            tending.step(Some(KNOCK), true, 30.0),
            Step::Show(Call::Knock)
        );
    }

    #[test]
    fn a_small_sign_now_and_then_never_a_loop() {
        let mut tending = Tending::default();
        tending.step(Some(KNOCK), true, 0.0);
        let mut signs = Vec::new();
        let mut now = 0.0;
        while now < 3.0 * 3600.0 {
            now += 0.5;
            if tending.step(Some(KNOCK), true, now) == Step::Nudge {
                signs.push(now);
            }
        }
        assert_eq!(signs.first(), Some(&RENUDGE));
        for pair in signs.windows(2) {
            assert!(pair[1] - pair[0] >= RENUDGE, "{pair:?}");
        }
        // For half an hour, then the bubble stays without a sign.
        assert_eq!(signs.len(), (RENUDGE_FOR / RENUDGE) as usize - 1);
        assert!(signs.iter().all(|at| *at < RENUDGE_FOR));
    }

    #[test]
    fn no_sign_when_the_module_asks_for_none() {
        let quiet = Held {
            renudge: false,
            ..KNOCK
        };
        let mut tending = Tending::default();
        tending.step(Some(quiet), true, 0.0);
        tending.step(Some(quiet), true, 1.0);
        let mut now = 1.0;
        while now < 1200.0 {
            now += 1.0;
            assert_eq!(tending.step(Some(quiet), true, now), Step::Nothing);
        }
    }

    #[test]
    fn back_in_sight_the_next_sign_waits_its_full_time() {
        let mut tending = Tending::default();
        tending.step(Some(KNOCK), true, 0.0);
        tending.step(Some(KNOCK), true, 1.0);
        assert_eq!(tending.step(Some(KNOCK), false, 100.0), Step::Hide);
        assert_eq!(tending.step(Some(KNOCK), true, 200.0), Step::Reshow);
        assert_eq!(tending.step(Some(KNOCK), true, 201.0), Step::Nothing);
        assert_eq!(
            tending.step(Some(KNOCK), true, 200.0 + RENUDGE),
            Step::Nudge
        );
    }

    #[test]
    fn seen_it_is_put_away_and_the_module_lets_go() {
        let mut tending = Tending::default();
        tending.step(Some(KNOCK), true, 0.0);
        tending.seen();
        assert!(!tending.is_out());
        assert_eq!(tending.step(None, true, 0.1), Step::Nothing);
    }

    #[test]
    fn each_call_wakes_a_nap_and_keeps_a_beat_that_passes_a_focus() {
        use crate::creature::reaction::QUIET_PRIORITY;
        for call in [Call::Knock, Call::Ring, Call::Cheer] {
            assert!(first_beat(call).priority() > Reaction::Sleepy.priority());
            assert_ne!(first_beat(call), second_beat(call));
            // In a Focus the pulses under `QUIET_PRIORITY` are dropped:
            // one beat of each call is not.
            let loudest = first_beat(call)
                .priority()
                .max(second_beat(call).priority());
            assert!(loudest >= QUIET_PRIORITY, "{call:?}");
        }
        // The sign made again is the knock on the glass: it passes too.
        assert!(Reaction::Nudge.priority() >= QUIET_PRIORITY);
    }

    #[test]
    fn held_nothing_ordinary_comes_out_and_it_waits_for_a_question_or_an_answer() {
        // Free stage, nothing held: the ordinary may come.
        let free = room(false, true, false, false, true);
        assert!(free.ordinary);
        // Held: nothing ordinary, whether its bubble can be out or not
        // (the pocket open, the user in a call): never two things, and
        // the ordinary waits.
        for can_alert in [true, false] {
            let held = room(true, can_alert, false, false, true);
            assert!(!held.ordinary);
            assert_eq!(held.alert, can_alert);
        }
        // A question waiting for a yes or no, an answer: before the alert.
        assert!(!room(true, true, true, false, true).alert);
        assert!(!room(true, true, false, true, true).alert);
        // And nothing ordinary on a stage that is not free anyway.
        assert!(!room(false, true, false, false, false).ordinary);
    }

    #[test]
    fn seen_the_first_alert_held_is_let_go_of_and_its_module_pressed() {
        use crate::module::ControlKey;
        let alert = |serial: u32, seen: &'static str| Alert {
            serial,
            text: "The battery is at 80%.".into(),
            call: Call::Cheer,
            renudge: true,
            seen: ControlKey::new(seen),
        };
        let mut slots = [None, Some(alert(1, "seen")), None, Some(alert(2, "other"))];
        let (slot, press) = take_seen(slots.iter_mut()).expect("one is held");
        assert_eq!(slot, 1);
        assert_eq!(press.key, ControlKey::new("seen"));
        assert_eq!(press.value, Value::Press);
        // Let go of at once: the bubble does not come back before its
        // module answers; the other module's still waits.
        assert!(slots[1].is_none());
        assert!(slots[3].is_some());
        let mut none: [Option<Alert>; 2] = [None, None];
        assert!(take_seen(none.iter_mut()).is_none());
    }

    #[test]
    fn a_click_says_the_alert_seen_and_does_not_open_the_pocket() {
        assert_eq!(tap(true, false, false, false), Tap::Seen);
        // Whatever else is so, the alert out comes first.
        assert_eq!(tap(true, true, true, true), Tap::Seen);
        // Without one, a click does what it always did.
        assert_eq!(tap(false, false, false, false), Tap::OpenPocket);
        assert_eq!(tap(false, false, true, false), Tap::ClosePocket);
        assert_eq!(tap(false, false, false, true), Tap::CloseDetail);
        assert_eq!(tap(false, true, true, false), Tap::NudgePocket);
    }
}
