//! Petting: rubbing warms it, warm enough it glows with hearts.

use super::*;
use crate::behavior::Overhead;

/// Points of rubbing that reach the glow at size 1.
fn glow_rub() -> f64 {
    Temperament::JELLY.warmth_glow * 150.0
}

#[test]
fn rubbing_past_the_threshold_glows_and_shows_hearts() {
    let world = room();
    let mut c = jelly(400.0);
    c.rub(glow_rub() * 0.5);
    c.tick(TICK, &world, Attention::default());
    assert!(!c.is_glowing());
    assert!(matches!(
        c.overhead(Attention::default()),
        Overhead::Nothing
    ));
    let half = c.scene(Attention::default()).petting;
    assert!(half > 0.0 && half < 0.6, "{half}");
    c.rub(glow_rub() * 0.6);
    assert!(c.is_glowing());
    assert!(matches!(
        c.overhead(Attention::default()),
        Overhead::Hearts { .. }
    ));
    run(&mut c, &world, 1.0);
    assert!(c.scene(Attention::default()).petting > 0.95);
    // It glows a moment after the last rub, then calms down.
    run(&mut c, &world, Temperament::JELLY.glow);
    assert!(!c.is_glowing());
    run(&mut c, &world, 2.0);
    assert!(c.scene(Attention::default()).petting < 0.05);
}

#[test]
fn rubbing_fades_when_it_stops() {
    let world = room();
    let mut c = jelly(400.0);
    c.rub(glow_rub() * 0.8);
    run(&mut c, &world, 1.0);
    c.rub(glow_rub() * 0.5);
    assert!(!c.is_glowing(), "the first rub had faded");
}

#[test]
fn no_warmth_while_carried() {
    let world = room();
    let mut c = jelly(400.0);
    c.lift();
    c.rub(glow_rub() * 3.0);
    c.tick(TICK, &world, Attention::default());
    assert!(!c.is_glowing());
    assert_eq!(c.fondness.warmth, 0.0);
    assert!(matches!(
        c.overhead(Attention::default()),
        Overhead::Nothing
    ));
}

#[test]
fn petted_it_stops_strolling() {
    let world = room();
    let mut c = jelly(300.0);
    c.go(Doing::Stroll(crate::behavior::doing::Stroll::to(700.0)));
    c.rub(glow_rub() * 1.1);
    c.tick(TICK, &world, Attention::default());
    assert!(matches!(c.doing, Doing::Rest(_)));
}
