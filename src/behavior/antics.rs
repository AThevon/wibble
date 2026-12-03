//! Antics: the little acts it plays on its own when nothing happens (a big
//! stretch, a wave at the pointer, a sneeze, a happy hop...), chosen now and
//! then when a rest ends (docs/creature.md, "Antics").
//!
//! The picker is pure: rare (a gap after each one, longer when the user
//! chose Calm), varied (each antic has its own cooldown, and never the same
//! twice in a row), and only what fits the moment (a wave needs the
//! pointer near, a look at the time a meeting soon). Never during a call or
//! a Focus, never while the user is away: the caller asks only then.

use serde::{Deserialize, Serialize};

use super::Creature;
use super::dice::Dice;
use super::doing::{Doing, Next, Rest};
use crate::creature::scene::Antic;

/// How lively it is on its own (a setting).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Liveliness {
    /// Gentle antics only, and rarely.
    #[serde(rename = "calm")]
    Calm,
    #[default]
    #[serde(rename = "lively")]
    Lively,
    /// Antics often.
    #[serde(rename = "very_lively")]
    VeryLively,
}

impl Liveliness {
    /// The weight of an antic among the choices when a rest ends (a stroll
    /// weighs 0.60).
    pub fn weight(self) -> f64 {
        match self {
            Liveliness::Calm => 0.05,
            Liveliness::Lively => 0.14,
            Liveliness::VeryLively => 0.32,
        }
    }

    /// Seconds after an antic before another may come.
    pub fn gap(self) -> f64 {
        match self {
            Liveliness::Calm => 300.0,
            Liveliness::Lively => 90.0,
            Liveliness::VeryLively => 25.0,
        }
    }

    /// Whether `antic` belongs to this liveliness: Calm keeps the gentle ones.
    pub fn allows(self, antic: Antic) -> bool {
        match self {
            Liveliness::Calm => matches!(
                antic,
                Antic::Stretch | Antic::Hum | Antic::SlowBlink | Antic::CheckTime
            ),
            Liveliness::Lively | Liveliness::VeryLively => {
                !matches!(antic, Antic::Tada | Antic::Arrive)
            }
        }
    }
}

/// What the picker knows of the moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Moment {
    /// The pointer is within a few meters of it, and not on it.
    pub pointer_near: bool,
    /// A meeting starts soon (the agenda says so).
    pub meeting_soon: bool,
}

/// Each antic's weight among the others, and the seconds before it may come
/// again.
fn tuning(antic: Antic) -> (f64, f64) {
    match antic {
        Antic::Stretch => (1.0, 240.0),
        Antic::Wave => (1.4, 150.0),
        Antic::Sneeze => (0.45, 600.0),
        Antic::PeekAround => (1.0, 200.0),
        Antic::Hop => (1.2, 90.0),
        Antic::Hum => (0.8, 300.0),
        Antic::Trip => (0.45, 600.0),
        Antic::Balance => (0.7, 300.0),
        Antic::SlowBlink => (1.0, 150.0),
        Antic::CheckTime => (3.0, 240.0),
        Antic::Tada | Antic::Arrive => (0.0, 0.0),
    }
}

/// Whether `antic` fits `moment`.
fn fits(antic: Antic, moment: Moment) -> bool {
    match antic {
        Antic::Wave | Antic::SlowBlink => moment.pointer_near,
        Antic::CheckTime => moment.meeting_soon,
        Antic::Tada | Antic::Arrive => false,
        _ => true,
    }
}

/// When each antic last played, and which came last.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Antics {
    /// Seconds since the last antic (any).
    since_any: f64,
    /// Seconds since each of `Antic::IDLE` played.
    since: [f64; Antic::IDLE.len()],
    last: Option<Antic>,
}

impl Default for Antics {
    fn default() -> Self {
        // A first antic waits a little after launch, then each may come.
        Antics {
            since_any: 0.0,
            since: [f64::INFINITY; Antic::IDLE.len()],
            last: None,
        }
    }
}

impl Antics {
    pub fn update(&mut self, dt: f64) {
        self.since_any += dt;
        for since in &mut self.since {
            *since += dt;
        }
    }

    /// Long enough since the last antic for another.
    pub fn ready(&self, lively: Liveliness) -> bool {
        self.since_any >= lively.gap()
    }

    /// The last antic picked.
    pub fn last(&self) -> Option<Antic> {
        self.last
    }

    /// What may play now, with its weight: what the liveliness allows,
    /// fits the moment, is past its own cooldown and is not the last one.
    pub fn choices(&self, lively: Liveliness, moment: Moment) -> Vec<(Antic, f64)> {
        Antic::IDLE
            .iter()
            .enumerate()
            .filter(|(i, antic)| {
                let (_, cooldown) = tuning(**antic);
                lively.allows(**antic)
                    && fits(**antic, moment)
                    && self.since[*i] >= cooldown
                    && self.last != Some(**antic)
            })
            .map(|(_, antic)| (*antic, tuning(*antic).0))
            .collect()
    }

    /// An antic for now, counted as played; `None` when none may.
    pub fn pick(&mut self, lively: Liveliness, moment: Moment, dice: &mut Dice) -> Option<Antic> {
        if !self.ready(lively) {
            return None;
        }
        let picked = dice.pick(&self.choices(lively, moment)).copied()?;
        self.played(picked);
        Some(picked)
    }

    /// `antic` played now.
    pub fn played(&mut self, antic: Antic) {
        self.since_any = 0.0;
        if let Some(i) = Antic::IDLE.iter().position(|a| *a == antic) {
            self.since[i] = 0.0;
        }
        self.last = Some(antic);
    }
}

/// Playing an antic.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Acting {
    pub(super) antic: Antic,
    /// Seconds before it ends.
    pub(super) left: f64,
}

impl Acting {
    pub fn new(antic: Antic) -> Acting {
        Acting {
            antic,
            left: antic.seconds(),
        }
    }

    pub fn step(&mut self, c: &mut Creature, dt: f64) -> Next {
        if c.fondness.glowing() {
            // Petted: it stops to enjoy it.
            return Next::Go(c.usual_rest());
        }
        self.left -= dt;
        if self.left > 0.0 {
            return Next::Stay;
        }
        Next::Go(Doing::Rest(Rest::for_secs(c.dice.between(1.5, 3.5))))
    }
}

impl Creature {
    /// How lively it is on its own.
    pub fn set_liveliness(&mut self, lively: Liveliness) {
        self.lively = lively;
    }

    /// A meeting starts soon: it may look at the time.
    pub fn set_meeting_soon(&mut self, soon: bool) {
        self.meeting_soon = soon;
    }

    /// The antic it plays now, if any.
    pub fn antic(&self) -> Option<Antic> {
        match self.doing {
            Doing::Antic(acting) => Some(acting.antic),
            Doing::Entrance(entrance) => entrance.antic(),
            _ => None,
        }
    }

    /// Whether an antic may be chosen when this rest ends.
    pub(super) fn antic_ready(&self) -> bool {
        !self.hushed() && !self.is_away() && self.antics.ready(self.lively)
    }

    /// An antic for now (the pointer near, a meeting soon), facing the
    /// pointer for those played at it; `None` when none fits.
    pub(super) fn offer_antic(&mut self) -> Option<Doing> {
        let reach = 3.0 * self.body.ppm();
        let origin = self.body.origin();
        let pointer = self.pointer.at();
        let on_it = pointer.is_some_and(|p| self.body.footprint.hits(p - self.body.pos));
        let moment = Moment {
            pointer_near: !on_it && pointer.is_some_and(|p| p.distance(origin) <= reach),
            meeting_soon: self.meeting_soon,
        };
        let antic = self.antics.pick(self.lively, moment, &mut self.dice)?;
        if matches!(antic, Antic::Wave | Antic::SlowBlink)
            && let Some(p) = pointer
        {
            self.body.face_toward(p.x - origin.x);
        }
        Some(Doing::Antic(Acting::new(antic)))
    }

    /// Plays `antic` now, whatever the picker would say (the reel, a test).
    pub fn play_antic(&mut self, antic: Antic) {
        if !self.is_free() && !matches!(self.doing, Doing::Antic(_)) {
            return;
        }
        self.antics.played(antic);
        self.go(Doing::Antic(Acting::new(antic)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn everything() -> Moment {
        Moment {
            pointer_near: true,
            meeting_soon: true,
        }
    }

    #[test]
    fn nothing_comes_before_the_gap() {
        let mut antics = Antics::default();
        let mut dice = Dice::new(1);
        assert_eq!(
            antics.pick(Liveliness::Lively, everything(), &mut dice),
            None
        );
        antics.update(Liveliness::Lively.gap());
        assert!(
            antics
                .pick(Liveliness::Lively, everything(), &mut dice)
                .is_some()
        );
        // Just played: the gap again.
        assert_eq!(
            antics.pick(Liveliness::Lively, everything(), &mut dice),
            None
        );
    }

    #[test]
    fn calm_waits_longer_and_keeps_the_gentle_ones() {
        assert!(Liveliness::Calm.gap() > Liveliness::Lively.gap());
        assert!(Liveliness::Lively.gap() > Liveliness::VeryLively.gap());
        assert!(Liveliness::Calm.weight() < Liveliness::VeryLively.weight());
        let antics = Antics::default();
        for (antic, _) in antics.choices(Liveliness::Calm, everything()) {
            assert!(
                matches!(
                    antic,
                    Antic::Stretch | Antic::Hum | Antic::SlowBlink | Antic::CheckTime
                ),
                "{antic:?}"
            );
        }
    }

    #[test]
    fn never_the_same_twice_in_a_row() {
        let mut antics = Antics::default();
        let mut dice = Dice::new(9);
        let mut last = None;
        for _ in 0..300 {
            antics.update(10_000.0);
            let picked = antics.pick(Liveliness::VeryLively, everything(), &mut dice);
            assert!(picked.is_some());
            assert_ne!(picked, last);
            last = picked;
        }
    }

    #[test]
    fn each_waits_for_its_own_cooldown() {
        let mut antics = Antics::default();
        antics.played(Antic::Sneeze);
        antics.update(Liveliness::VeryLively.gap());
        antics.played(Antic::Hop);
        antics.update(Liveliness::VeryLively.gap());
        let now = antics.choices(Liveliness::VeryLively, everything());
        assert!(!now.iter().any(|(a, _)| *a == Antic::Sneeze), "{now:?}");
        assert!(!now.iter().any(|(a, _)| *a == Antic::Hop), "last one");
        antics.update(600.0);
        let later = antics.choices(Liveliness::VeryLively, everything());
        assert!(later.iter().any(|(a, _)| *a == Antic::Sneeze));
    }

    #[test]
    fn only_what_fits_the_moment() {
        let antics = Antics::default();
        let alone = antics.choices(Liveliness::Lively, Moment::default());
        for antic in [Antic::Wave, Antic::SlowBlink, Antic::CheckTime, Antic::Tada] {
            assert!(!alone.iter().any(|(a, _)| *a == antic), "{antic:?}");
        }
        assert!(alone.iter().any(|(a, _)| *a == Antic::Hop));
        let meeting = antics.choices(
            Liveliness::Lively,
            Moment {
                meeting_soon: true,
                ..Moment::default()
            },
        );
        assert!(meeting.iter().any(|(a, _)| *a == Antic::CheckTime));
    }

    #[test]
    fn the_picks_are_varied() {
        let mut antics = Antics::default();
        let mut dice = Dice::new(4);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..400 {
            antics.update(10_000.0);
            if let Some(antic) = antics.pick(Liveliness::Lively, everything(), &mut dice) {
                seen.insert(antic);
            }
        }
        assert_eq!(seen.len(), Antic::IDLE.len(), "{seen:?}");
    }

    #[test]
    fn every_antic_lasts_its_clip() {
        for antic in Antic::IDLE {
            let seconds = antic.seconds();
            assert!((1.0..=4.5).contains(&seconds), "{antic:?} {seconds}");
        }
    }
}
