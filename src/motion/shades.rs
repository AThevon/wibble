//! A melow's "coucou" back from hiding (docs/melow.md, "The sunglasses and the eyes"):
//! its eyes are behind its sunglasses, so the engine slides them down its
//! nose for the "^ ^" over the frame, its brows up, holds a beat with its
//! eyes open on you, then pushes them back up with a little toss of the
//! head and a ting. Timed on the coucou's clock (`body`, [`super::Animator`]),
//! over whatever its return's clips do with the glasses (they keep them on).

use glam::{Quat, Vec3};

use super::Animator;
use super::meta::{ClipId, Event};

/// Seconds since the coucou began: the glasses slide down over `DOWN`, as
/// its eyes come up over the floor (the "^ ^" lasts 0.95 s, then its eyes
/// open on you over the frame), and go back up over `PUSH`, a ting as they
/// reach the top.
const DOWN: (f32, f32) = (0.12, 0.42);
const PUSH: (f32, f32) = (1.32, 1.52);
/// The brows go up with the glasses and come down a little after them.
const BROWS_DOWN: (f32, f32) = (1.4, 1.7);
/// How far the brows go up (1 the clips' full raise, 12 mm).
const BROWS_UP: f32 = 1.0;
/// The toss of the head that sends them home: back this far (radians),
/// at its most as they reach the top, gone `TOSS_BACK` seconds later.
const TOSS: f32 = 0.09;
const TOSS_IN: f32 = 0.12;
const TOSS_BACK: f32 = 0.3;
/// The whole peek, seconds.
pub(super) const PEEK_SECONDS: f32 = PUSH.1 + TOSS_BACK;

/// The peek at `t` seconds: how far down the glasses are (0 .. 1, of the
/// way to lowered all the way), how far up the brows, the head's toss.
/// `most`: how far down they got before the peek was cut short (1 when
/// it was not): they go back up from there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Peek {
    pub down: f32,
    pub brows: f32,
    pub toss: f32,
}

/// How far down the glasses have slid at `t`, eased out (it slides them,
/// quick then settling).
fn fall(t: f32) -> f32 {
    1.0 - (1.0 - ((t - DOWN.0) / (DOWN.1 - DOWN.0)).clamp(0.0, 1.0)).powi(2)
}

pub(super) fn peek_at(t: f32, most: f32) -> Peek {
    let ease = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    // Up eased in and out (a push).
    let fall = fall(t).min(most);
    let down = fall * (1.0 - ease((t - PUSH.0) / (PUSH.1 - PUSH.0)));
    let brows = BROWS_UP * fall * (1.0 - ease((t - BROWS_DOWN.0) / (BROWS_DOWN.1 - BROWS_DOWN.0)));
    let toss = TOSS
        * if t < PUSH.1 {
            ease((t - (PUSH.1 - TOSS_IN)) / TOSS_IN)
        } else {
            1.0 - ease((t - PUSH.1) / TOSS_BACK)
        };
    Peek { down, brows, toss }
}

impl Animator {
    /// Its peek starts with the coucou, if it wears glasses the engine can
    /// lower.
    pub(super) fn start_peek(&mut self) {
        if self.rig.glasses.is_some() {
            self.peek = Some(0.0);
            self.peek_most = 1.0;
        }
    }

    /// Cut short (its ta-da, or hiding again): the glasses go back up now,
    /// from as far down as they got (still on their way down, they do not
    /// drop the rest of the way first).
    pub(super) fn hurry_peek(&mut self) {
        if let Some(t) = &mut self.peek {
            if *t < PUSH.0 {
                self.peek_most = self.peek_most.min(fall(*t));
            }
            *t = t.max(PUSH.0);
        }
    }

    /// The glasses, the brows and the head at this moment of the peek,
    /// over the clips' pose; the ting as the glasses reach the top.
    pub(super) fn peek_layer(&mut self, dt: f32) {
        let (Some(t), Some((glasses, lowered))) = (self.peek, self.rig.glasses) else {
            return;
        };
        let peek = peek_at(t, self.peek_most);
        if let Some(local) = self.pose.locals.get_mut(glasses) {
            local.t = local.t.lerp(lowered.t, peek.down);
            local.r = local.r.slerp(lowered.r, peek.down).normalize();
        }
        let up = self.meta.shades.as_ref().map_or(Vec3::ZERO, |s| s.brow_up);
        for brow in self.rig.brows {
            self.rig
                .translate(&self.skeleton, &mut self.pose, brow, up * peek.brows);
        }
        self.rig.rotate(
            &self.skeleton,
            &mut self.pose,
            self.rig.crown,
            Quat::from_rotation_x(-peek.toss),
        );
        if t - dt < PUSH.1 && t >= PUSH.1 {
            // Its emit puts the star at the glasses and plays the sweep.
            self.events.push((ClipId::ComeBackTada, Event::Ting));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glasses_go_down_hold_and_come_back_up() {
        assert_eq!(peek_at(0.0, 1.0).down, 0.0);
        assert!(peek_at(DOWN.1, 1.0).down > 0.999);
        // The "^ ^" and the eyes open on you, both over the frame.
        for t in [0.5, 0.95, 1.2] {
            let peek = peek_at(t, 1.0);
            assert!(peek.down > 0.999 && peek.brows > 0.999 * BROWS_UP, "{t}");
            assert_eq!(peek.toss, 0.0);
        }
        assert!(peek_at(PUSH.1, 1.0).down < 1e-6);
        assert!((peek_at(PUSH.1, 1.0).toss - TOSS).abs() < 1e-6);
        let done = peek_at(PEEK_SECONDS, 1.0);
        assert!(done.down < 1e-6 && done.brows < 1e-6 && done.toss.abs() < 1e-6);
    }

    #[test]
    fn the_peek_moves_smoothly() {
        let mut last = peek_at(0.0, 1.0);
        let mut t = 0.0;
        while t < PEEK_SECONDS {
            t += 1.0 / 120.0;
            let now = peek_at(t, 1.0);
            assert!((now.down - last.down).abs() < 0.08, "{t}");
            assert!((now.brows - last.brows).abs() < 0.08, "{t}");
            assert!((now.toss - last.toss).abs() < 0.01, "{t}");
            last = now;
        }
    }

    #[test]
    fn a_peek_cut_short_on_its_way_down_goes_back_up_from_there() {
        for cut in [0.0, 0.1, 0.2, 0.3, 0.41, 0.6] {
            let most = fall(cut).min(1.0);
            let before = peek_at(cut, 1.0);
            let after = peek_at(PUSH.0, most);
            assert!((after.down - before.down).abs() < 1e-5, "{cut}");
            assert!((after.brows - before.brows).abs() < 1e-5, "{cut}");
            let mut last = after;
            let mut t = PUSH.0;
            while t < PEEK_SECONDS {
                t += 1.0 / 120.0;
                let now = peek_at(t, most);
                assert!((now.down - last.down).abs() < 0.08, "{cut} {t}");
                assert!((now.brows - last.brows).abs() < 0.08, "{cut} {t}");
                last = now;
            }
            assert!(last.down < 1e-6 && last.brows < 1e-6, "{cut}");
        }
    }
}
