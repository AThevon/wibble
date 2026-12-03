//! One account's quotas out of two sources: what the status line tap wrote
//! down (every open session of Claude Code writes the last figures it was
//! given, an idle one those of yesterday, each over the other's), and what
//! Claude Code answered when asked. Pure.

use super::SAME_WINDOW;
use super::lines::Window;

/// A lower figure for the same window is believed once the higher one was
/// not written for this long: a quota given back, not an idle session.
const GIVEN_BACK: u64 = 10 * 60;
/// Past this long after the last answer, the tap alone is believed again.
const ANSWER_STANDS: u64 = 2 * 60 * 60;

/// Whether `a` and `b` are the ends of one window (they are given a little
/// apart), or which is later.
fn later(a: Option<u64>, b: Option<u64>) -> Option<std::cmp::Ordering> {
    let (a, b) = (a?, b?);
    Some(if a.abs_diff(b) <= SAME_WINDOW {
        std::cmp::Ordering::Equal
    } else {
        a.cmp(&b)
    })
}

#[derive(Clone, Copy, Debug)]
struct Held {
    window: Window,
    /// When a session last wrote this figure (or a higher one).
    at: u64,
}

/// What the tap wrote, the sessions told apart: in one window a quota only
/// grows, so the highest figure is the newest; a window that ends later is
/// newer than one that ends sooner.
#[derive(Debug, Default)]
pub(crate) struct Tapped {
    held: Vec<Held>,
}

impl Tapped {
    /// What the tap's file holds, written at `at`.
    pub(crate) fn take(&mut self, written: &[Window], at: u64, now: u64) {
        // A window no session names any more goes once its end passed.
        self.held.retain(|h| {
            written.iter().any(|w| w.span == h.window.span)
                || (h.window.resets_at.is_some() && !h.window.reset_by(now))
        });
        for window in written {
            let fresh = Held {
                window: *window,
                at,
            };
            let Some(held) = self.held.iter_mut().find(|h| h.window.span == window.span) else {
                self.held.push(fresh);
                continue;
            };
            use std::cmp::Ordering::*;
            let newer = match later(window.resets_at, held.window.resets_at) {
                None | Some(Greater) => true,
                Some(Less) => false,
                Some(Equal) => window.used >= held.window.used || at > held.at + GIVEN_BACK,
            };
            if newer {
                *held = fresh;
            }
        }
        self.held.sort_by_key(|h| h.window.span);
    }

    fn windows(&self) -> Vec<Window> {
        self.held.iter().map(|h| h.window).collect()
    }

    fn at(&self) -> Option<u64> {
        self.held.iter().map(|h| h.at).max()
    }
}

/// What the tap said when Claude Code last answered: past it, the quota
/// grew since.
#[derive(Debug, Default)]
pub(crate) struct Floor {
    answered: u64,
    windows: Vec<Window>,
}

/// The quotas to show, and when they were given: the answer, with what the
/// tap saw grow since; the tap alone without an answer, or an old one.
pub(crate) fn settle(
    tapped: &Tapped,
    asked: Option<(Vec<Window>, u64)>,
    floor: &mut Floor,
) -> (Vec<Window>, Option<u64>) {
    let tap = tapped.windows();
    let Some((mut windows, answered)) = asked else {
        return (tap, tapped.at());
    };
    if floor.answered != answered {
        *floor = Floor {
            answered,
            windows: tap.clone(),
        };
    }
    let tap_at = tapped.at().unwrap_or(0);
    if tap_at > answered + ANSWER_STANDS {
        return (tap, Some(tap_at));
    }
    let mut at = answered;
    for window in &mut windows {
        let Some(held) = tapped.held.iter().find(|h| h.window.span == window.span) else {
            continue;
        };
        use std::cmp::Ordering::*;
        let grew = match later(held.window.resets_at, window.resets_at) {
            Some(Greater) => true,
            Some(Equal) => {
                let known = floor
                    .windows
                    .iter()
                    .find(|w| {
                        w.span == window.span
                            && later(w.resets_at, held.window.resets_at) == Some(Equal)
                    })
                    .map_or(0.0, |w| w.used);
                held.window.used > window.used.max(known)
            }
            _ => false,
        };
        if grew && held.at > answered {
            *window = held.window;
            at = at.max(held.at);
        }
    }
    windows.sort_by_key(|w| w.span);
    (windows, Some(at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::agents::lines::Span;

    const NOW: u64 = 1_795_567_500;

    fn week(used: f32, resets_at: u64) -> Window {
        Window {
            span: Span::Week,
            used,
            resets_at: Some(resets_at),
        }
    }

    fn five(used: f32, resets_at: u64) -> Window {
        Window {
            span: Span::FiveHours,
            ..week(used, resets_at)
        }
    }

    #[test]
    fn an_idle_session_never_takes_back_what_a_busy_one_said() {
        // Five sessions of one Mac, as they wrote over each other.
        let end = NOW + 9 * 3600;
        let mut tapped = Tapped::default();
        for (i, used) in [70.0, 92.0, 93.0, 87.0, 93.0, 70.0].into_iter().enumerate() {
            tapped.take(&[week(used, end)], NOW + i as u64, NOW + i as u64);
        }
        assert_eq!(tapped.windows(), [week(93.0, end)]);
        // Its end is given a little apart from one session to the next.
        tapped.take(&[week(94.0, end + 2)], NOW + 8, NOW + 8);
        assert_eq!(tapped.windows(), [week(94.0, end + 2)]);
        // The next week opens; a session of the last one says nothing.
        let next = end + 7 * 86_400;
        tapped.take(&[week(1.0, next)], end + 60, end + 60);
        tapped.take(&[week(94.0, end)], end + 62, end + 62);
        assert_eq!(tapped.windows(), [week(1.0, next)]);
    }

    #[test]
    fn a_quota_given_back_is_believed_once_the_higher_figure_stopped() {
        let end = NOW + 86_400;
        let mut tapped = Tapped::default();
        tapped.take(&[week(80.0, end)], NOW, NOW);
        tapped.take(&[week(5.0, end)], NOW + 60, NOW + 60);
        assert_eq!(tapped.windows(), [week(80.0, end)]);
        tapped.take(&[week(5.0, end)], NOW + 700, NOW + 700);
        assert_eq!(tapped.windows(), [week(5.0, end)]);
    }

    #[test]
    fn a_window_no_longer_given_goes_once_it_ended() {
        let mut tapped = Tapped::default();
        let both = [five(40.0, NOW + 600), week(20.0, NOW + 86_400)];
        tapped.take(&both, NOW, NOW);
        // Another session, started before the first, has no 5-hour window.
        tapped.take(&both[1..], NOW + 10, NOW + 10);
        assert_eq!(tapped.windows().len(), 2);
        tapped.take(&both[1..], NOW + 700, NOW + 700);
        assert_eq!(tapped.windows(), [both[1]]);
    }

    #[test]
    fn the_answer_counts_and_the_tap_only_adds_what_grew_since() {
        let end = NOW + 86_400;
        let mut tapped = Tapped::default();
        let mut floor = Floor::default();
        // Without an answer, the tap alone.
        tapped.take(&[week(30.0, end)], NOW - 100, NOW - 100);
        assert_eq!(
            settle(&tapped, None, &mut floor),
            (vec![week(30.0, end)], Some(NOW - 100))
        );
        // The answer, over idle sessions' figures.
        let asked = Some((vec![week(42.0, end)], NOW));
        assert_eq!(
            settle(&tapped, asked.clone(), &mut floor),
            (vec![week(42.0, end)], Some(NOW))
        );
        // A session goes on past it.
        tapped.take(&[week(44.0, end + 1)], NOW + 30, NOW + 30);
        assert_eq!(
            settle(&tapped, asked, &mut floor),
            (vec![week(44.0, end + 1)], Some(NOW + 30))
        );
    }

    #[test]
    fn a_quota_given_back_shows_at_the_next_answer() {
        let end = NOW + 86_400;
        let mut tapped = Tapped::default();
        let mut floor = Floor::default();
        tapped.take(&[week(90.0, end)], NOW - 5, NOW - 5);
        let asked = Some((vec![week(5.0, end)], NOW));
        settle(&tapped, asked.clone(), &mut floor);
        // The idle session goes on writing 90.
        tapped.take(&[week(90.0, end)], NOW + 60, NOW + 60);
        assert_eq!(settle(&tapped, asked, &mut floor).0, [week(5.0, end)]);
    }

    #[test]
    fn a_plan_without_a_five_hour_window_shows_none() {
        let mut tapped = Tapped::default();
        let end = NOW + 86_400;
        tapped.take(&[five(60.0, NOW + 3600), week(10.0, end)], NOW - 60, NOW);
        let (windows, _) = settle(
            &tapped,
            Some((vec![week(11.0, end)], NOW)),
            &mut Floor::default(),
        );
        assert_eq!(windows, [week(11.0, end)]);
    }

    #[test]
    fn a_new_week_the_tap_saw_first_shows_and_an_old_answer_gives_way() {
        let end = NOW + 60;
        let next = end + 7 * 86_400;
        let mut tapped = Tapped::default();
        let mut floor = Floor::default();
        let asked = Some((vec![week(95.0, end)], NOW));
        settle(&tapped, asked.clone(), &mut floor);
        tapped.take(&[week(1.0, next)], end + 5, end + 5);
        assert_eq!(settle(&tapped, asked, &mut floor).0, [week(1.0, next)]);
        // Not answered for hours (off line, an older Claude Code): the tap.
        let late = NOW + 3 * 3600;
        let mut tapped = Tapped::default();
        tapped.take(&[five(8.0, late + 600)], late, late);
        let old = Some((vec![week(50.0, next)], NOW));
        assert_eq!(
            settle(&tapped, old, &mut Floor::default()),
            (vec![five(8.0, late + 600)], Some(late))
        );
    }
}
