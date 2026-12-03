//! How the edit mode moves, pure: the shiver of every tile as it begins
//! (about 0.4 s, each a little after the one before, nearest the head
//! first), the creature shivering with them, then nothing moves while
//! the pocket is composed; the nudge of a click elsewhere (the pocket
//! jumps a little and settles, "Done" pulses once); with Reduce Motion
//! no shiver, and "Done"'s ring flashing for the nudge. The curves are
//! sampled once and played by Core Animation (`ui::design::keyframes`).

use objc2::rc::Retained;
use objc2_core_foundation::CGFloat;
use objc2_foundation::{NSArray, NSPoint, NSString, NSValue};
use objc2_quartz_core::{
    CACurrentMediaTime, CAKeyframeAnimation, CALayer, CAMediaTiming, CATransform3D,
    NSValueCATransform3DAdditions,
};

use crate::ui::design::keyframes;
use crate::ui::terrarium::opening;

/// The shiver, seconds.
pub const SHIVER: f64 = 0.4;
/// Between two tiles' shivers.
pub const SHIVER_STAGGER: f64 = 0.02;
/// The most a tile turns in its shiver, degrees.
const SHIVER_MOST: f64 = 1.6;
/// The nudge, seconds, and how high the pocket jumps, points.
pub const NUDGE: f64 = 0.45;
pub const NUDGE_LIFT: f64 = 6.0;
/// "Done"'s pulse, seconds, and its biggest.
pub const PULSE: f64 = 0.5;
const PULSE_MOST: f64 = 0.12;

/// A tile's turn `t` seconds into its shiver, radians (counter-clockwise):
/// left, right, a little less each time, still at the end.
pub fn shiver(t: f64) -> f64 {
    // Its keys: the share of the shiver and the turn there, degrees.
    const KEYS: [(f64, f64); 6] = [
        (0.0, 0.0),
        (0.15, -1.0),
        (0.35, 0.94),
        (0.55, -0.62),
        (0.75, 0.38),
        (1.0, 0.0),
    ];
    let u = (t / SHIVER).clamp(0.0, 1.0);
    let degrees = KEYS
        .windows(2)
        .find(|pair| u <= pair[1].0)
        .map_or(0.0, |pair| {
            let ((u0, a0), (u1, a1)) = (pair[0], pair[1]);
            let k = ((u - u0) / (u1 - u0)).clamp(0.0, 1.0);
            // Eased between two keys: no corner at a turn.
            let k = 0.5 - 0.5 * (std::f64::consts::PI * k).cos();
            a0 + (a1 - a0) * k
        });
    (degrees * SHIVER_MOST).to_radians()
}

/// Each tile's wait before its shiver, from its rank out of the head
/// (`layout::ranks`: nearest first).
pub fn shiver_delays(ranks: &[usize]) -> Vec<f64> {
    ranks
        .iter()
        .map(|rank| *rank as f64 * SHIVER_STAGGER)
        .collect()
}

/// How high the pocket stands `t` seconds into its nudge, points: up
/// fast, back down past its place a hair, settled.
pub fn nudge(t: f64) -> f64 {
    let u = (t / NUDGE).clamp(0.0, 1.0);
    if u < 0.3 {
        let k = u / 0.3;
        NUDGE_LIFT * (1.0 - (1.0 - k) * (1.0 - k))
    } else {
        let k = (u - 0.3) / 0.7;
        // A damped swing down to rest.
        NUDGE_LIFT * (std::f64::consts::PI * 1.5 * k).cos() * (1.0 - k).powi(2)
    }
}

/// "Done"'s size `t` seconds into its pulse: up to 1.12, back a hair
/// under 1, at rest.
pub fn pulse(t: f64) -> f64 {
    let u = (t / PULSE).clamp(0.0, 1.0);
    if u < 0.3 {
        1.0 + PULSE_MOST * (u / 0.3)
    } else if u < 0.6 {
        let k = (u - 0.3) / 0.3;
        1.0 + PULSE_MOST - (PULSE_MOST + 0.03) * k
    } else {
        let k = (u - 0.6) / 0.4;
        0.97 + 0.03 * k
    }
}

/// With Reduce Motion, "Done"'s ring `t` seconds into its flash: on,
/// then off.
pub fn flash(t: f64) -> f64 {
    let u = (t / PULSE).clamp(0.0, 1.0);
    if u < 0.2 {
        u / 0.2
    } else {
        1.0 - (u - 0.2) / 0.8
    }
}

/// The transform turning `layer` by `angle` about the middle of its
/// frame (in its superlayer).
pub fn turned_about_middle(layer: &CALayer, angle: f64) -> CATransform3D {
    // From its bounds and position: its frame is the turned one's box.
    let size = layer.bounds().size;
    let anchor = layer.anchorPoint();
    let position = layer.position();
    let middle = NSPoint::new(
        position.x + (0.5 - anchor.x) * size.width,
        position.y + (0.5 - anchor.y) * size.height,
    );
    opening::turned(
        (1.0, 1.0),
        angle,
        middle,
        NSPoint::new(position.x, position.y),
    )
}

/// The transform turning `layer` by `angle` about a point given as a
/// share of its size (its tile's middle, for a tile's mark).
pub fn turned_about(layer: &CALayer, about: (f64, f64), angle: f64) -> CATransform3D {
    let size = layer.bounds().size;
    let anchor = layer.anchorPoint();
    let position = layer.position();
    let point = NSPoint::new(
        position.x + (about.0 - anchor.x) * size.width,
        position.y + (about.1 - anchor.y) * size.height,
    );
    opening::turned(
        (1.0, 1.0),
        angle,
        point,
        NSPoint::new(position.x, position.y),
    )
}

/// Plays the shiver on `layer`, `delay` seconds from now, added to what
/// the layer shows meanwhile (an opening still under way plays on).
pub fn play_shiver(layer: &CALayer, delay: f64) {
    play_shiver_about(layer, (0.5, 0.5), delay);
}

/// [`play_shiver`] about a point of the layer given as a share of its
/// size (`(0.5, 0.0)`: the middle of its bottom, a creature's feet).
pub fn play_shiver_about(layer: &CALayer, about: (f64, f64), delay: f64) {
    let frame = layer.frame();
    let middle = NSPoint::new(frame.size.width * about.0, frame.size.height * about.1);
    // About the layer's own middle, added to its transform.
    let anchor = layer.anchorPoint();
    let pivot = NSPoint::new(anchor.x * frame.size.width, anchor.y * frame.size.height);
    let values: Vec<Retained<NSValue>> = keyframes::sample_with(SHIVER, |t| {
        let transform = opening::turned((1.0, 1.0), shiver(t), middle, pivot);
        // SAFETY: a plain struct boxed in an NSValue.
        unsafe { NSValue::valueWithCATransform3D(transform) }
    });
    let animation =
        CAKeyframeAnimation::animationWithKeyPath(Some(&NSString::from_str("transform")));
    let values = NSArray::from_retained_slice(&values);
    // SAFETY: an array of NSValues is an array of objects.
    let values: Retained<NSArray> = unsafe { Retained::cast_unchecked(values) };
    // SAFETY: an array of NSValue-wrapped transforms, as the key path expects.
    unsafe { animation.setValues(Some(&values)) };
    animation.setDuration(SHIVER);
    animation.setAdditive(true);
    if delay > 0.0 {
        animation.setBeginTime(CACurrentMediaTime() + delay);
    }
    layer.addAnimation_forKey(&animation, Some(&NSString::from_str(SHIVER_KEY)));
}

/// The shiver's key on a layer.
const SHIVER_KEY: &str = "edit-shiver";

/// Plays the nudge's jump on `layer` (the whole case).
pub fn play_nudge(layer: &CALayer) {
    let transforms: Vec<CATransform3D> = keyframes::sample_with(NUDGE, |t| {
        let mut transform = turned_about_middle(layer, 0.0);
        transform.m42 += nudge(t) as CGFloat;
        transform
    });
    keyframes::play_transforms(layer, &transforms, NUDGE);
}

/// Plays "Done"'s pulse on `layer`, about its middle.
pub fn play_pulse(layer: &CALayer) {
    let frame = layer.frame();
    let middle = NSPoint::new(
        frame.origin.x + frame.size.width / 2.0,
        frame.origin.y + frame.size.height / 2.0,
    );
    let position = layer.position();
    let pivot = NSPoint::new(position.x, position.y);
    let transforms: Vec<CATransform3D> = keyframes::sample_with(PULSE, |t| {
        let scale = pulse(t);
        opening::transform((scale, scale), middle, pivot)
    });
    keyframes::play_transforms(layer, &transforms, PULSE);
}

/// Plays the flash on `layer`'s opacity (Reduce Motion's nudge).
pub fn play_flash(layer: &CALayer) {
    let values = keyframes::sample(PULSE, flash);
    keyframes::play_numbers(layer, "opacity", &values, PULSE);
    layer.setOpacity(0.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shiver_turns_both_ways_a_little_less_each_time_and_ends_still() {
        assert_eq!(shiver(0.0), 0.0);
        assert!(shiver(SHIVER).abs() < 1e-9);
        assert!(shiver(1.0).abs() < 1e-9, "still after it");
        let most = SHIVER_MOST.to_radians();
        let left = shiver(0.15 * SHIVER);
        let right = shiver(0.35 * SHIVER);
        assert!(left < 0.0 && right > 0.0);
        assert!(left.abs() <= most + 1e-9 && right.abs() < left.abs());
        assert!(shiver(0.55 * SHIVER).abs() < right.abs());
        // Never past its most, at any frame.
        for i in 0..=100 {
            assert!(shiver(SHIVER * f64::from(i) / 100.0).abs() <= most + 1e-9);
        }
    }

    #[test]
    fn the_tiles_shiver_one_after_the_other_nearest_the_head_first() {
        let delays = shiver_delays(&[2, 0, 1]);
        assert_eq!(delays, vec![0.04, 0.0, 0.02]);
    }

    #[test]
    fn the_nudge_jumps_up_and_settles_where_it_was() {
        assert_eq!(nudge(0.0), 0.0);
        let top = (0..=45)
            .map(|i| nudge(f64::from(i) / 100.0))
            .fold(0.0, f64::max);
        assert!((top - NUDGE_LIFT).abs() < 0.3, "{top}");
        assert!(nudge(NUDGE).abs() < 1e-9);
        // Down past its place a little, never far.
        let low = (0..=45)
            .map(|i| nudge(f64::from(i) / 100.0))
            .fold(0.0, f64::min);
        assert!(low < 0.0 && low > -NUDGE_LIFT / 2.0, "{low}");
    }

    #[test]
    fn done_pulses_once_and_rests_at_its_size() {
        assert_eq!(pulse(0.0), 1.0);
        assert!((pulse(0.3 * PULSE) - 1.12).abs() < 1e-9);
        assert!((pulse(0.6 * PULSE) - 0.97).abs() < 1e-9);
        assert!((pulse(PULSE) - 1.0).abs() < 1e-9);
        assert_eq!(flash(0.0), 0.0);
        assert!((flash(0.2 * PULSE) - 1.0).abs() < 1e-9);
        assert!(flash(PULSE).abs() < 1e-9);
    }
}
