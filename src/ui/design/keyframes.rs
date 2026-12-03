//! Motion given as values sampled in time and played by Core Animation:
//! a switch card's turn (`ui::pocket::flip`), the window's small touches
//! (`ui::settings_page::touches`). The values are computed once, when a
//! motion starts; Core Animation plays them, so nothing runs frame by
//! frame on our side, and nothing at all once they end.

use objc2::rc::Retained;
use objc2_core_foundation::CGRect;
use objc2_foundation::{NSArray, NSNumber, NSObjectNSKeyValueCoding, NSRect, NSString, NSValue};
use objc2_quartz_core::{
    CAKeyframeAnimation, CALayer, CAMediaTiming, CATransform3D, NSValueCATransform3DAdditions,
};

/// The rate motion is sampled at.
pub const RATE: f64 = 60.0;

/// `curve` from 0 to `duration` seconds, sampled at [`RATE`], both ends
/// included.
pub fn sample(duration: f64, curve: impl Fn(f64) -> f64) -> Vec<f64> {
    sample_with(duration, curve)
}

/// [`sample`] for any value (a transform).
pub fn sample_with<T>(duration: f64, curve: impl Fn(f64) -> T) -> Vec<T> {
    let frames = (duration * RATE).ceil().max(1.0) as usize;
    (0..=frames)
        .map(|i| curve(duration * i as f64 / frames as f64))
        .collect()
}

/// Plays `values` on `key_path` of `layer`, evenly over `duration`, and
/// leaves it at the last one.
pub fn play_numbers(layer: &CALayer, key_path: &str, values: &[f64], duration: f64) {
    play(layer, key_path, numbers(values), duration, false);
}

/// The same for a rectangle (a layer's `bounds`).
pub fn play_rects(layer: &CALayer, key_path: &str, rects: &[CGRect], duration: f64) {
    let values: Vec<Retained<NSValue>> = rects
        .iter()
        // SAFETY: a plain rectangle boxed in an NSValue.
        .map(|rect| unsafe { NSValue::valueWithRect(NSRect::new(rect.origin, rect.size)) })
        .collect();
    play(layer, key_path, values, duration, false);
}

/// The same for a layer's `transform`.
pub fn play_transforms(layer: &CALayer, transforms: &[CATransform3D], duration: f64) {
    let values: Vec<Retained<NSValue>> = transforms
        .iter()
        // SAFETY: a plain struct boxed in an NSValue.
        .map(|transform| unsafe { NSValue::valueWithCATransform3D(*transform) })
        .collect();
    play(layer, "transform", values, duration, false);
}

/// Plays `values` on `key_path` of `layer` over `period`, again and again
/// until it is taken off ([`stop`]); the layer's own value is left as it
/// was.
pub fn repeat_numbers(layer: &CALayer, key_path: &str, values: &[f64], period: f64) {
    play(layer, key_path, numbers(values), period, true);
}

/// Takes the motion off `key_path` of `layer`, leaving it as set.
pub fn stop(layer: &CALayer, key_path: &str) {
    layer.removeAnimationForKey(&NSString::from_str(key_path));
}

/// Whether `key_path` of `layer` is moving.
pub fn playing(layer: &CALayer, key_path: &str) -> bool {
    // SAFETY: the animation is only looked at, on the main thread.
    unsafe { layer.animationForKey(&NSString::from_str(key_path)) }.is_some()
}

fn numbers(values: &[f64]) -> Vec<Retained<NSValue>> {
    values
        .iter()
        .map(|value| Retained::into_super(NSNumber::new_f64(*value)))
        .collect()
}

fn play(
    layer: &CALayer,
    key_path: &str,
    values: Vec<Retained<NSValue>>,
    duration: f64,
    repeat: bool,
) {
    let Some(last) = values.last().cloned() else {
        return;
    };
    let key = NSString::from_str(key_path);
    let animation = CAKeyframeAnimation::animationWithKeyPath(Some(&key));
    let values = NSArray::from_retained_slice(&values);
    // SAFETY: an array of NSValues is an array of objects.
    let values: Retained<NSArray> = unsafe { Retained::cast_unchecked(values) };
    // SAFETY: an array of NSValues of the key path's type.
    unsafe { animation.setValues(Some(&values)) };
    animation.setDuration(duration.max(1.0 / RATE));
    if repeat {
        animation.setRepeatCount(f32::INFINITY);
    } else {
        // SAFETY: the key paths used are a layer's animatable properties, given their own type.
        unsafe { layer.setValue_forKeyPath(Some(&last), &key) };
    }
    layer.addAnimation_forKey(&animation, Some(&key));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curve_is_sampled_from_its_start_to_its_end() {
        let values = sample(0.5, |t| t * 2.0);
        assert_eq!(values.len(), 31);
        assert_eq!(values[0], 0.0);
        assert!((values[30] - 1.0).abs() < 1e-9);
    }
}
