//! What the speech bubble owes the user once they asked it something (the
//! pocket's Ask field, the shortcut, the pocket's chat gone back in): the
//! dots while the answer is on its way, then the answer, until it was
//! seen. Pure.
//!
//! Nothing done on the way loses it: the pocket opened again or closed by
//! a click elsewhere, the creature carried or hidden, a call, a window of
//! Wibble's over it. While it cannot show, it waits, and it shows again
//! as soon as it can. An answer is seen once it was out long enough while
//! the user was at the Mac (`present`), or clicked, or read where the
//! whole conversation shows (the big window on Talk, the pocket's chat);
//! a new question replaces it. The dots take no click: they only say an
//! answer is coming, and the pointer goes through them.

/// How long an answer must be out, with the user at the Mac, to count as
/// seen: the time a remark of its length shows (`remark::showing_for`),
/// half again, and a few seconds more, since the user asked for it.
pub(crate) fn reading_time(text: &str) -> f64 {
    super::remark::showing_for(text) * 1.5 + 4.0
}

/// The user counts as at the Mac while some keyboard, mouse or trackpad
/// input came within this many seconds.
pub(crate) const PRESENT: f64 = 20.0;

/// The longest step counted at once, seconds: a tick that came late (the
/// Mac asleep, the app stalled) does not read an answer by itself.
const LONGEST_STEP: f64 = 0.5;

/// What is owed, with `D` the dots' contents and `A` the answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Owed<D, A> {
    /// Nothing asked, or the answer was seen.
    #[default]
    Nothing,
    /// The answer is on its way: its dots.
    Coming(D),
    /// The answer came; `read`, the seconds it was out with the user at
    /// the Mac, out of `needed`.
    Come { answer: A, read: f64, needed: f64 },
}

impl<D, A> Owed<D, A> {
    /// The answer on its way, `dots` its contents now (what is being
    /// done beside them), or `None`: nothing coming any more (stopped,
    /// shown elsewhere). An answer come waits all the same.
    pub(crate) fn set_coming(&mut self, dots: Option<D>) {
        match (dots, &*self) {
            (_, Owed::Come { .. }) => {}
            (Some(dots), _) => *self = Owed::Coming(dots),
            (None, _) => *self = Owed::Nothing,
        }
    }

    /// The answer came, to be out for `needed` seconds while the user is
    /// at the Mac.
    pub(crate) fn came(&mut self, answer: A, needed: f64) {
        *self = Owed::Come {
            answer,
            read: 0.0,
            needed,
        };
    }

    /// Seen (a click on it, the conversation read elsewhere) or replaced
    /// by a new question: nothing owed.
    pub(crate) fn clear(&mut self) {
        *self = Owed::Nothing;
    }

    /// `elapsed` seconds went by with the answer `out` over the creature's
    /// head, the user `present` or not: true when it was seen just now
    /// (then nothing is owed any more).
    pub(crate) fn step(&mut self, out: bool, present: bool, elapsed: f64) -> bool {
        let Owed::Come { read, needed, .. } = self else {
            return false;
        };
        if out && present {
            *read += elapsed.clamp(0.0, LONGEST_STEP);
        }
        if *read >= *needed {
            *self = Owed::Nothing;
            return true;
        }
        false
    }

    /// The dots of the answer on its way, if it is.
    pub(crate) fn coming(&self) -> Option<&D> {
        match self {
            Owed::Coming(dots) => Some(dots),
            _ => None,
        }
    }

    /// The answer that came, not seen yet.
    pub(crate) fn answer(&self) -> Option<&A> {
        match self {
            Owed::Come { answer, .. } => Some(answer),
            _ => None,
        }
    }

    pub(crate) fn answer_mut(&mut self) -> Option<&mut A> {
        match self {
            Owed::Come { answer, .. } => Some(answer),
            _ => None,
        }
    }

    /// Something is owed: the dots or the answer.
    pub(crate) fn is_owed(&self) -> bool {
        !matches!(self, Owed::Nothing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type O = Owed<&'static str, &'static str>;

    #[test]
    fn the_dots_go_when_nothing_comes_any_more_but_an_answer_waits() {
        let mut owed = O::default();
        owed.set_coming(Some("searching"));
        assert_eq!(owed.coming(), Some(&"searching"));
        owed.set_coming(None);
        assert!(!owed.is_owed());
        owed.set_coming(Some("thinking"));
        owed.came("It's sunny.", 10.0);
        // The conversation says nothing comes any more: the answer stays.
        owed.set_coming(None);
        assert_eq!(owed.answer(), Some(&"It's sunny."));
        // Nor do dots of something else push it out.
        owed.set_coming(Some("again"));
        assert_eq!(owed.answer(), Some(&"It's sunny."));
    }

    #[test]
    fn an_answer_is_seen_only_once_out_long_enough_with_the_user_there() {
        let mut owed = O::default();
        owed.came("It's sunny.", 2.0);
        // Covered (the pocket opened again, carried, a call): it waits,
        // however long.
        for _ in 0..1000 {
            assert!(!owed.step(false, true, 0.5));
        }
        // Out, the user away from the Mac: it waits too.
        for _ in 0..1000 {
            assert!(!owed.step(true, false, 0.5));
        }
        assert!(owed.answer().is_some());
        // Out, the user there: read in its time.
        assert!(!owed.step(true, true, 0.5));
        assert!(!owed.step(true, true, 0.5));
        assert!(!owed.step(true, true, 0.5));
        assert!(owed.step(true, true, 0.5));
        assert!(!owed.is_owed());
        assert!(!owed.step(true, true, 0.5), "seen once");
    }

    #[test]
    fn a_late_tick_does_not_read_an_answer_by_itself() {
        let mut owed = O::default();
        owed.came("It's sunny.", 2.0);
        // The Mac slept a minute with it out: half a second counted.
        assert!(!owed.step(true, true, 60.0));
        assert!(!owed.step(true, true, -3.0));
        assert!(owed.answer().is_some());
    }

    #[test]
    fn a_new_question_or_a_click_clears_it() {
        let mut owed = O::default();
        owed.came("It's sunny.", 10.0);
        owed.clear();
        assert!(!owed.is_owed());
        owed.set_coming(Some("thinking"));
        owed.clear();
        assert!(!owed.is_owed());
    }

    #[test]
    fn a_longer_answer_stays_longer() {
        let short = reading_time("Yes.");
        let long = reading_time(&"word ".repeat(40));
        assert!(short >= 10.0, "{short}");
        assert!(long > short);
    }
}
