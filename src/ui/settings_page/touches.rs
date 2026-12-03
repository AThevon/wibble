//! The window's small touches (docs/design.md, "The window's touches"),
//! pure: what each moving part is `t` seconds in, so the app's keyframes
//! (sampled once, played by Core Animation) and the snapshots' poses show
//! the same motion.
//!
//! - the portrait on Wibble › Looks breathes (1 to 1.02 over 4 s) and
//!   squashes once, as a blink, when the theme or the kind changes;
//! - a dot waiting for a permission sends a ring out, gently, again and
//!   again (a tile, a service's page);
//! - the wibble of the shared screen fades out of what others see and
//!   back, once, when the switch turns;
//! - a row of Reactions and calm shows the bubble of its gesture, once, as
//!   the pointer comes over it;
//! - a tile turns as a switch card does (`ui::pocket::flip`) when its
//!   service turns on.
//!
//! With Reduce Motion none of them plays ([`still`]); none runs while
//! nothing shows it, and none computes anything frame by frame.

use std::f64::consts::PI;

use std::cell::Cell;
use std::rc::Rc;

use objc2::rc::{Retained, Weak};
use objc2::{MainThreadMarker, Message};
use objc2_quartz_core::{CALayer, CATransaction};

use crate::ui::design::keyframes;
use crate::ui::design::motion;
use crate::ui::design::spring::SQUASH;
use crate::ui::pocket::flip::{self, Frame, Turn};

/// The breath: its period and how big it gets.
pub const BREATH_PERIOD: f64 = 4.0;
pub const BREATH: f64 = 1.02;
/// The blink's length, the squash at its height (the press's).
pub const BLINK: f64 = 0.32;
const BLINK_PEAK: f64 = 0.4;
/// A waiting dot's ring: its period, how far it goes (times the dot) and
/// how strong it starts, over the part of the period it moves in.
pub const PULSE_PERIOD: f64 = 1.6;
pub const PULSE_REACH: f64 = 2.4;
pub const PULSE_FROM: f64 = 0.45;
const PULSE_MOVING: f64 = 0.6;
/// The wibble fading out of the shared screen, or back: how long, and how
/// small it gets gone.
pub const VANISH: f64 = 0.45;
pub const VANISH_SCALE: f64 = 0.7;
/// A row's bubble: how long it shows, and how far it rises.
pub const BUBBLE: f64 = 1.2;
const BUBBLE_FROM: f64 = 0.4;
const BUBBLE_RISE: (f64, f64, f64) = (-6.0, 4.0, 10.0);

/// Whether the touches hold still: Reduce Motion.
pub fn still() -> bool {
    motion::reduced()
}

/// Smooth from 0 to 1 over `u` in 0..1.
fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The breath's scale `t` seconds in.
pub fn breath(t: f64) -> f64 {
    1.0 + (BREATH - 1.0) * 0.5 * (1.0 - (2.0 * PI * t / BREATH_PERIOD).cos())
}

/// The blink's width and height scales `t` seconds in: squashed at
/// [`BLINK_PEAK`] of the way, back at its end.
pub fn blink(t: f64) -> (f64, f64) {
    let u = (t / BLINK).clamp(0.0, 1.0);
    let k = if u < BLINK_PEAK {
        ease(u / BLINK_PEAK)
    } else {
        ease((1.0 - u) / (1.0 - BLINK_PEAK))
    };
    (1.0 + (SQUASH.0 - 1.0) * k, 1.0 + (SQUASH.1 - 1.0) * k)
}

/// A waiting dot's ring `t` seconds in: its scale (times the dot) and its
/// opacity. It goes out over the first part of the period, then rests.
pub fn pulse(t: f64) -> (f64, f64) {
    let u = (t.rem_euclid(PULSE_PERIOD)) / PULSE_PERIOD;
    if u >= PULSE_MOVING {
        return (1.0, 0.0);
    }
    let e = 1.0 - (1.0 - u / PULSE_MOVING).powi(3);
    (1.0 + (PULSE_REACH - 1.0) * e, PULSE_FROM * (1.0 - e))
}

/// The wibble of the shared screen `t` seconds into going (`hidden`) or
/// coming back: its opacity and scale; the dashed place it leaves shows
/// as it goes (`1 - opacity`).
pub fn vanish(hidden: bool, t: f64) -> (f64, f64) {
    let u = ease(t / VANISH);
    let shown = if hidden { 1.0 - u } else { u };
    (shown, VANISH_SCALE + (1.0 - VANISH_SCALE) * shown)
}

/// A row's bubble `t` seconds in: its opacity, scale and rise (y up).
pub fn bubble(t: f64) -> (f64, f64, f64) {
    let u = (t / BUBBLE).clamp(0.0, 1.0);
    let (low, mid, high) = BUBBLE_RISE;
    if u < 0.25 {
        let e = ease(u / 0.25);
        (
            e,
            BUBBLE_FROM + (1.0 - BUBBLE_FROM) * e,
            low + (mid - low) * e,
        )
    } else if u < 0.7 {
        (1.0, 1.0, mid)
    } else {
        let e = ease((u - 0.7) / 0.3);
        (1.0 - e, 1.0 - 0.1 * e, mid + (high - mid) * e)
    }
}

/// A loop playing on a layer, until [`Looping::stop`].
pub struct Looping {
    layer: Retained<CALayer>,
    on: Rc<Cell<bool>>,
}

impl Looping {
    /// Stops it: the layer as set, and Reduce Motion no more followed.
    pub fn stop(&self) {
        self.on.set(false);
        for key in ["transform.scale", "opacity"] {
            keyframes::stop(&self.layer, key);
        }
    }
}

/// How much of a tile's turn its tint holds before it fades.
const TINT_HOLD: f64 = 0.35;

/// A tile turning on, frame by frame at [`flip::FRAME_RATE`]: a switch
/// card's turn (its fill spreading from where it was turned on, its pop,
/// its dot popping in), the fill a tint of `accent` that fades once it
/// has spread, so the tile is left as any tile on.
pub fn tile_turn() -> Vec<(Frame, f64)> {
    let frames = Turn::pressed(true).frames();
    let last = frames.len().saturating_sub(1).max(1) as f64;
    frames
        .into_iter()
        .enumerate()
        .map(|(i, frame)| (frame, tint(i as f64 / last)))
        .collect()
}

/// The tile's turn `t` seconds in, as [`tile_turn`] plays it.
pub fn tile_turn_at(t: f64) -> (Frame, f64) {
    let frames = tile_turn();
    let i = ((t * flip::FRAME_RATE).round() as usize).min(frames.len() - 1);
    frames[i]
}

/// The tint's opacity `u` of the way through a tile's turn.
fn tint(u: f64) -> f64 {
    1.0 - ease((u - TINT_HOLD) / (1.0 - TINT_HOLD))
}

/// Starts `layer` breathing (on its `transform.scale`), and keeps it so as
/// Reduce Motion turns off and on: still with it on.
pub fn keep_breathing(mtm: MainThreadMarker, layer: &CALayer) -> Looping {
    let values = keyframes::sample(BREATH_PERIOD, breath);
    keep_looping(mtm, layer, vec![("transform.scale", values)], BREATH_PERIOD)
}

/// Starts `ring` pulsing out of a dot (its scale and opacity), and keeps
/// it so as Reduce Motion turns off and on; with it on, the ring is gone.
pub fn keep_pulsing(mtm: MainThreadMarker, ring: &CALayer) -> Looping {
    let scale = keyframes::sample(PULSE_PERIOD, |t| pulse(t).0);
    let alpha = keyframes::sample(PULSE_PERIOD, |t| pulse(t).1);
    keep_looping(
        mtm,
        ring,
        vec![("transform.scale", scale), ("opacity", alpha)],
        PULSE_PERIOD,
    )
}

/// Plays `tracks` on `layer` over `period` again and again while motion
/// is not reduced, following the setting until it is stopped or the
/// layer goes.
fn keep_looping(
    mtm: MainThreadMarker,
    layer: &CALayer,
    tracks: Vec<(&'static str, Vec<f64>)>,
    period: f64,
) -> Looping {
    fn play(layer: &CALayer, tracks: &[(&'static str, Vec<f64>)], period: f64) {
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        for (key, values) in tracks {
            if still() {
                keyframes::stop(layer, key);
            } else {
                keyframes::repeat_numbers(layer, key, values, period);
            }
        }
        CATransaction::commit();
    }
    play(layer, &tracks, period);
    let on = Rc::new(Cell::new(true));
    let weak = Weak::from(layer);
    let playing = on.clone();
    motion::on_change(mtm, move |_| {
        let Some(layer) = weak.load() else {
            return false;
        };
        if !playing.get() {
            return false;
        }
        play(&layer, &tracks, period);
        true
    });
    Looping {
        layer: layer.retain(),
        on,
    }
}

/// Sets `layer`'s scale to `scale` on its width and height alone, with
/// no motion: a pose (a scale on all three axes is a 3D transform, which
/// a snapshot does not draw).
pub fn set_scale(layer: &CALayer, scale: f64) {
    crate::ui::design::spring::set(layer, "transform.scale.x", scale);
    crate::ui::design::spring::set(layer, "transform.scale.y", scale);
}

/// Squashes `layer` once, as a blink (its `transform.scale.x` and `.y`).
pub fn blink_once(layer: &CALayer) {
    if still() {
        return;
    }
    let frames = keyframes::sample(BLINK, |t| blink(t).0);
    let ys = keyframes::sample(BLINK, |t| blink(t).1);
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    keyframes::play_numbers(layer, "transform.scale.x", &frames, BLINK);
    keyframes::play_numbers(layer, "transform.scale.y", &ys, BLINK);
    CATransaction::commit();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_breath_goes_from_its_size_to_a_little_more_and_back() {
        assert!((breath(0.0) - 1.0).abs() < 1e-9);
        assert!((breath(BREATH_PERIOD / 2.0) - BREATH).abs() < 1e-9);
        assert!((breath(BREATH_PERIOD) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn a_blink_squashes_as_a_press_and_comes_back() {
        assert_eq!(blink(0.0), (1.0, 1.0));
        let (x, y) = blink(BLINK * BLINK_PEAK);
        assert!((x - SQUASH.0).abs() < 1e-9 && (y - SQUASH.1).abs() < 1e-9);
        assert_eq!(blink(BLINK), (1.0, 1.0));
    }

    #[test]
    fn a_ring_goes_out_fading_then_rests_unseen() {
        let (scale, alpha) = pulse(0.0);
        assert!((scale - 1.0).abs() < 1e-9 && (alpha - PULSE_FROM).abs() < 1e-9);
        let (scale, alpha) = pulse(PULSE_PERIOD * 0.59);
        assert!(scale > 2.3 && alpha < 0.01);
        assert_eq!(pulse(PULSE_PERIOD * 0.8), (1.0, 0.0));
        // Each period alike.
        assert_eq!(pulse(0.3), pulse(0.3 + PULSE_PERIOD));
    }

    #[test]
    fn the_wibble_fades_out_of_the_shared_screen_and_back() {
        assert_eq!(vanish(true, 0.0), (1.0, 1.0));
        assert_eq!(vanish(true, VANISH), (0.0, VANISH_SCALE));
        assert_eq!(vanish(false, 0.0), (0.0, VANISH_SCALE));
        assert_eq!(vanish(false, VANISH), (1.0, 1.0));
    }

    #[test]
    fn a_bubble_comes_up_holds_and_goes() {
        assert_eq!(bubble(0.0).0, 0.0);
        assert_eq!(bubble(BUBBLE * 0.5), (1.0, 1.0, 4.0));
        let (alpha, _, rise) = bubble(BUBBLE);
        assert!(alpha.abs() < 1e-9 && (rise - 10.0).abs() < 1e-9);
    }

    #[test]
    fn a_tile_turns_as_a_switch_card_and_is_left_as_any_tile_on() {
        let frames = tile_turn();
        let (first, tint) = frames[0];
        assert_eq!((first.flood, tint), (0.0, 1.0));
        let (last, tint) = *frames.last().unwrap();
        assert_eq!(last, Frame::rest(true));
        assert!(tint.abs() < 1e-9);
        // It pops past its size, as the card does.
        assert!(frames.iter().any(|(frame, _)| frame.scale.1 > 1.0));
    }
}
