//! Petting: rubbing the pointer over the creature warms it up; warm enough,
//! it glows (hearts) for a moment after the last rub.

use super::doing::Doing;
use super::{Creature, Temperament};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Fondness {
    /// Meters of recent rubbing, fading.
    pub(super) warmth: f64,
    /// Seconds of glow left.
    pub(super) glow_left: f64,
    /// What the scene shows, 0 .. 1, eased.
    pub(super) shown: f64,
}

impl Fondness {
    fn rub(&mut self, meters: f64, t: &Temperament) {
        self.warmth = (self.warmth + meters).min(t.warmth_glow);
        if self.warmth >= t.warmth_glow {
            self.glow_left = t.glow;
        }
    }

    pub fn update(&mut self, dt: f64, t: &Temperament) {
        self.warmth = (self.warmth - t.warmth_fade * dt).max(0.0);
        self.glow_left = (self.glow_left - dt).max(0.0);
        let target = if self.glowing() {
            1.0
        } else {
            (self.warmth / t.warmth_glow.max(1e-6)).min(1.0)
        };
        let blend = 1.0 - (-dt / t.glow_ease.max(1e-3)).exp();
        self.shown += (target - self.shown) * blend;
    }

    pub fn glowing(&self) -> bool {
        self.glow_left > 0.0
    }

    /// The petting the scene shows, 0 .. 1.
    pub fn glow(&self) -> f32 {
        self.shown.clamp(0.0, 1.0) as f32
    }
}

impl Creature {
    /// The pointer rubbed `distance` points over it. Not while it plays with
    /// a jiggling pointer, nor carried or hanging.
    pub fn rub(&mut self, distance: f64) {
        if self.pointer.jiggling()
            || matches!(
                self.doing,
                Doing::Carried(_) | Doing::Hang(_) | Doing::Hide(_)
            )
        {
            return;
        }
        let meters = distance.abs() / self.body.ppm();
        self.fondness.rub(meters, self.temperament);
    }
}
