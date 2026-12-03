//! Springs (docs/design.md): everything touchable moves on one.
//! Core Animation runs them in the app; [`SpringState`] steps the same
//! equation at 1/240 s, as the design mock does, for tests and for motion
//! driven frame by frame.
//!
//! A spring of response `r` and damping fraction `d` has mass 1, stiffness
//! (2 pi / r)^2 and damping 4 pi d / r.

use std::f64::consts::PI;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSNumber, NSObjectNSKeyValueCoding, NSString};
use objc2_quartz_core::{
    CALayer, CAMediaTiming, CASpringAnimation, CATransaction, CATransition, kCATransitionFade,
};

use super::motion;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    /// Seconds for one undamped period.
    pub response: f64,
    /// The fraction of critical damping: below 1 it overshoots.
    pub damping: f64,
}

/// The step the springs are integrated at.
pub const STEP: f64 = 1.0 / 240.0;
/// What a spring becomes with Reduce Motion: an opacity fade this long.
pub const REDUCED_FADE: f64 = 0.12;

/// A pressed pebble's scale, x and y, until it is released.
pub const SQUASH: (f64, f64) = (1.06, 0.90);
/// A new message settles in from this far below, at this scale.
pub const SETTLE_FROM_Y: f64 = 10.0;
pub const SETTLE_FROM_SCALE: f64 = 0.97;

impl Spring {
    /// A click squashes a pebble, release springs it back.
    pub const PRESS: Spring = Spring::new(0.32, 0.55);
    /// Hover lift and tilt.
    pub const HOVER: Spring = Spring::new(0.32, 0.55);
    /// A new message settling in.
    pub const SETTLE: Spring = Spring::new(0.38, 0.6);
    /// The nav selection pebble sliding to its entry.
    pub const SELECT: Spring = Spring::new(0.36, 0.7);

    pub const fn new(response: f64, damping: f64) -> Self {
        Self { response, damping }
    }

    pub fn stiffness(self) -> f64 {
        (2.0 * PI / self.response).powi(2)
    }

    pub fn damping_coefficient(self) -> f64 {
        4.0 * PI * self.damping / self.response
    }

    /// A Core Animation spring on `key_path`, from `from` to `to`, lasting
    /// until it settles.
    pub fn animation(self, key_path: &NSString, from: f64, to: f64) -> Retained<CASpringAnimation> {
        let animation = CASpringAnimation::animationWithKeyPath(Some(key_path));
        animation.setMass(1.0);
        animation.setStiffness(self.stiffness());
        animation.setDamping(self.damping_coefficient());
        animation.setInitialVelocity(0.0);
        // SAFETY: NSNumber is a valid value for a scalar key path.
        unsafe {
            animation.setFromValue(Some(&NSNumber::new_f64(from)));
            animation.setToValue(Some(&NSNumber::new_f64(to)));
        }
        animation.setDuration(animation.settlingDuration());
        animation
    }
}

/// A spring stepped by hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringState {
    pub spring: Spring,
    pub value: f64,
    pub velocity: f64,
    pub target: f64,
}

impl SpringState {
    pub fn new(spring: Spring, from: f64, to: f64) -> Self {
        Self {
            spring,
            value: from,
            velocity: 0.0,
            target: to,
        }
    }

    /// One step of `dt` seconds (semi-implicit Euler, as the mock steps it).
    pub fn step(&mut self, dt: f64) {
        let force = -self.spring.stiffness() * (self.value - self.target)
            - self.spring.damping_coefficient() * self.velocity;
        self.velocity += force * dt;
        self.value += self.velocity * dt;
    }

    /// `seconds` of motion, in steps of [`STEP`] at most.
    pub fn advance(&mut self, mut seconds: f64) {
        while seconds > 0.0 {
            let dt = seconds.min(STEP);
            self.step(dt);
            seconds -= dt;
        }
    }

    /// Whether it is at rest within `tolerance` of its target.
    pub fn is_settled(&self, tolerance: f64) -> bool {
        (self.value - self.target).abs() < tolerance && self.velocity.abs() < tolerance * 10.0
    }
}

/// How a spring moves from one value to another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Response {
    /// The farthest it goes past the target, as a fraction of the target.
    pub overshoot: f64,
    /// When it last strays more than the tolerance from the target.
    pub settle: f64,
}

/// Steps `spring` from `from` to `to` for two seconds.
pub fn response(spring: Spring, from: f64, to: f64, tolerance: f64) -> Response {
    let mut state = SpringState::new(spring, from, to);
    let (mut peak, mut settle, mut t) = (0.0_f64, 0.0, 0.0);
    while t <= 2.0 {
        let past = (state.value - to) * (to - from).signum();
        peak = peak.max(past);
        if (state.value - to).abs() > tolerance {
            settle = t;
        }
        state.step(STEP);
        t += STEP;
    }
    Response {
        overshoot: peak / to.abs(),
        settle,
    }
}

fn number_at(layer: &CALayer, key: &NSString) -> Option<f64> {
    let value = layer.valueForKeyPath(key)?;
    let value: &AnyObject = &value;
    value
        .downcast_ref::<NSNumber>()
        .map(|n: &NSNumber| n.as_f64())
}

/// `key_path` on `layer` as shown on screen now (its presentation), else
/// as set.
pub fn current(layer: &CALayer, key_path: &str) -> Option<f64> {
    let key = NSString::from_str(key_path);
    // SAFETY: the presentation copy is only read, on the main thread.
    let shown = unsafe { layer.presentationLayer() };
    shown
        .as_deref()
        .and_then(|shown| number_at(shown, &key))
        .or_else(|| number_at(layer, &key))
}

/// Sets `key_path` on `layer` to `to` with no animation at all.
pub fn set(layer: &CALayer, key_path: &str, to: f64) {
    let key = NSString::from_str(key_path);
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    // SAFETY: the key paths used are a layer's scalar properties.
    unsafe { layer.setValue_forKeyPath(Some(&NSNumber::new_f64(to)), &key) };
    CATransaction::commit();
}

/// Springs `key_path` on `layer` to `to` from wherever it is on screen now;
/// with Reduce Motion it fades to it in [`REDUCED_FADE`] instead.
pub fn animate(layer: &CALayer, key_path: &str, to: f64, spring: Spring) {
    let key = NSString::from_str(key_path);
    let from = current(layer, key_path).unwrap_or(to);
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    if motion::reduced() {
        fade(layer);
    } else if (from - to).abs() > 1e-6 {
        layer.addAnimation_forKey(&spring.animation(&key, from, to), Some(&key));
    }
    // SAFETY: the key paths used are a layer's scalar properties.
    unsafe { layer.setValue_forKeyPath(Some(&NSNumber::new_f64(to)), &key) };
    CATransaction::commit();
}

/// Crossfades `layer` to whatever it is changed to in the same transaction.
pub fn fade(layer: &CALayer) {
    let fade = CATransition::animation();
    // SAFETY: the transition type constants are immutable statics.
    fade.setType(unsafe { kCATransitionFade });
    fade.setDuration(REDUCED_FADE);
    layer.addAnimation_forKey(&fade, Some(&NSString::from_str("reduced-fade")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coefficients_follow_the_master_formula() {
        let press = Spring::PRESS;
        assert!((press.stiffness() - (2.0 * PI / 0.32).powi(2)).abs() < 1e-9);
        assert!((press.damping_coefficient() - 4.0 * PI * 0.55 / 0.32).abs() < 1e-9);
        // 4 pi / r is critical damping for mass 1, so `damping` is the ratio.
        let critical = 2.0 * press.stiffness().sqrt();
        assert!((press.damping_coefficient() / critical - 0.55).abs() < 1e-9);
    }

    #[test]
    fn a_released_press_overshoots_by_a_little_over_one_percent() {
        // The mock's curve: 0.90 back to 1, peak 1.012, calm within 0.01 at 0.22 s.
        let release = response(Spring::PRESS, SQUASH.1, 1.0, 0.01);
        assert!((release.overshoot - 0.0118).abs() < 0.0005, "{release:?}");
        assert!((release.settle - 0.217).abs() < 0.01, "{release:?}");
        // The overshoot is the damped oscillator's, exp(-pi d / sqrt(1 - d^2)) of the travel.
        let d: f64 = 0.55;
        let expected = 0.10 * (-PI * d / (1.0 - d * d).sqrt()).exp();
        assert!((release.overshoot - expected).abs() < 0.001);
        // The width comes back from 1.06 the other way, below 1.
        let width = response(Spring::PRESS, SQUASH.0, 1.0, 0.01);
        assert!((width.overshoot - 0.0071).abs() < 0.0005, "{width:?}");
    }

    #[test]
    fn the_window_stretches_out_past_its_size_then_settles() {
        let e = crate::ui::design::habitat::current().emergence;
        let x = response(e.x, e.from.0, 1.0, 0.01);
        let y = response(e.y, e.from.1, 1.0, 0.01);
        assert!((x.overshoot - 0.073).abs() < 0.002, "{x:?}");
        assert!((y.overshoot - 0.134).abs() < 0.002, "{y:?}");
        assert!(x.settle < 0.5 && y.settle < 0.55, "{x:?} {y:?}");
    }

    #[test]
    fn the_stepper_comes_to_rest() {
        let mut state = SpringState::new(Spring::SELECT, 0.0, 100.0);
        state.advance(1.5);
        assert!(state.is_settled(0.05), "{state:?}");
        // More damping, less overshoot.
        let select = response(Spring::SELECT, 0.0, 1.0, 0.01);
        let press = response(Spring::PRESS, 0.0, 1.0, 0.01);
        assert!(select.overshoot < press.overshoot);
    }
}
