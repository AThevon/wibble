//! Pointer play: the jiggle detector, the hunt, the pounce, the catch.

use super::*;
use crate::behavior::PointerPlay;
use crate::creature::scene::SceneActivity;

/// The pointer shaken on the spot around `at`: `reach` points either side,
/// one way then the other each tick.
fn shaken(at: DVec2, reach: f64, tick: usize) -> DVec2 {
    let side = if tick.is_multiple_of(2) { 1.0 } else { -1.0 };
    at + DVec2::new(side * reach, 0.0)
}

/// `seconds` with the pointer shaken around `at`; what it did, in order.
fn shake_for(
    c: &mut Creature,
    world: &World,
    at: DVec2,
    reach: f64,
    seconds: f64,
    mut each: impl FnMut(&Creature),
) -> Vec<SceneActivity> {
    let mut seen: Vec<SceneActivity> = vec![];
    for tick in 0..(seconds / TICK).round() as usize {
        c.see_pointer(Some(shaken(at, reach, tick)));
        c.tick(TICK, world, Attention::default());
        each(c);
        let activity = c.activity();
        if seen.last() != Some(&activity) {
            seen.push(activity);
        }
    }
    seen
}

/// A spot beside the jelly at `x`, a little above its hand.
fn beside(c: &Creature) -> DVec2 {
    DVec2::new(c.body.middle() + 160.0, 80.0)
}

#[test]
fn a_jiggle_is_noticed_and_a_straight_sweep_is_not() {
    let world = room();
    let t = Temperament::JELLY;
    let mut c = jelly(400.0);
    let at = beside(&c);
    for tick in 0..20 {
        c.see_pointer(Some(shaken(at, 40.0, tick)));
        c.pointer.sense(c.clock, &t, 150.0);
        c.clock += TICK;
    }
    assert!(c.pointer.jiggling());
    // The same speed in a straight line.
    let mut c = jelly(400.0);
    for tick in 0..20 {
        c.see_pointer(Some(DVec2::new(100.0 + 80.0 * tick as f64, 80.0)));
        c.pointer.sense(c.clock, &t, 150.0);
        c.clock += TICK;
    }
    assert!(!c.pointer.jiggling());
    // A slow wiggle is a hand resting, not play.
    let mut c = jelly(400.0);
    for tick in 0..20 {
        c.see_pointer(Some(shaken(at, 4.0, tick)));
        c.pointer.sense(c.clock, &t, 150.0);
        c.clock += TICK;
    }
    assert!(!c.pointer.jiggling());
    // Out of sight, it forgets.
    c.see_pointer(None);
    c.tick(TICK, &world, Attention::default());
    assert!(!c.pointer.jiggling());
}

#[test]
fn off_it_never_hunts() {
    let world = room();
    let mut c = jelly(400.0);
    c.set_pointer_play(PointerPlay::Off);
    let at = beside(&c);
    let seen = shake_for(&mut c, &world, at, 40.0, 20.0, |_| {});
    assert!(!seen.contains(&SceneActivity::Hunting), "{seen:?}");
    assert!(!seen.contains(&SceneActivity::ChasingHoop), "{seen:?}");
}

#[test]
fn chase_hunts_and_pounces_but_never_holds_the_pointer() {
    let world = room();
    let mut c = jelly(400.0);
    let at = beside(&c);
    let mut alert = false;
    let seen = shake_for(&mut c, &world, at, 12.0, 15.0, |c| {
        assert_eq!(c.captured_pointer(), None);
        alert |= c.overhead(Attention::default()) == crate::behavior::Overhead::Alert;
    });
    let hunt = seen.iter().position(|&a| a == SceneActivity::Hunting);
    let hunt = hunt.unwrap_or_else(|| panic!("it hunts: {seen:?}"));
    assert_eq!(
        seen.get(hunt + 1),
        Some(&SceneActivity::Falling),
        "then pounces: {seen:?}"
    );
    assert!(alert, "a startled look first");
}

#[test]
fn catch_holds_a_pointer_within_reach_then_lets_go() {
    let world = room();
    let t = Temperament::JELLY;
    let mut c = jelly(400.0);
    c.set_pointer_play(PointerPlay::Catch);
    let at = beside(&c);
    let (mut held_for, mut caught_at) = (0.0, None);
    let mut clock = 0.0;
    shake_for(&mut c, &world, at, 12.0, 8.0, |c| {
        clock += TICK;
        if let Some(hand) = c.captured_pointer() {
            caught_at.get_or_insert(clock);
            held_for += TICK;
            assert!(hand.distance(c.body.hand()) < 1e-9);
        }
    });
    let caught_at = caught_at.expect("it caught the pointer");
    assert!(
        (held_for - t.hold_pointer).abs() <= 2.0 * TICK,
        "held {held_for} s"
    );
    // Its rest after the catch: no new hunt that soon, jiggle as you may.
    assert!(caught_at + t.hunt_rest > 8.0);
    let seen = shake_for(&mut c, &world, at, 12.0, 5.0, |c| {
        assert_eq!(c.captured_pointer(), None);
    });
    assert!(!seen.contains(&SceneActivity::Hunting), "{seen:?}");
}

#[test]
fn a_still_pointer_ends_the_hunt() {
    let world = room();
    let mut c = jelly(400.0);
    // Far out of pouncing reach on the floor's level, past a wall it cannot pass.
    let at = DVec2::new(world.right + 200.0, 60.0);
    c.body.pos.x = world.right;
    let seen = shake_for(
        &mut c,
        &world,
        at - DVec2::new(150.0, 0.0),
        40.0,
        2.0,
        |_| {},
    );
    assert!(seen.contains(&SceneActivity::Hunting), "{seen:?}");
    for _ in 0..((Temperament::JELLY.hunt_patience + 1.0) / TICK) as usize {
        c.see_pointer(Some(at));
        c.tick(TICK, &world, Attention::default());
    }
    assert_ne!(c.activity(), SceneActivity::Hunting);
}

#[test]
fn a_hunt_waits_out_a_call() {
    let world = room();
    let mut c = jelly(400.0);
    c.react(crate::creature::Reaction::Quiet);
    let at = beside(&c);
    let seen = shake_for(&mut c, &world, at, 40.0, 5.0, |_| {});
    assert!(!seen.contains(&SceneActivity::Hunting), "{seen:?}");
}

/// A tiggy at `x`, resting with time to spare.
fn tiggy(x: f64) -> Creature {
    use crate::creature::kind::TIGGY;
    let mut c = Creature::new(x, TIGGY.footprint(1.0), TIGGY.temperament, 1);
    c.go(Doing::Rest(Rest::for_secs(1000.0)));
    c
}

#[test]
fn a_tiggy_creeps_the_last_stretch_and_waits_coiled_before_it_pounces() {
    let world = room();
    let t = Temperament::TIGGY;
    let stalk = t.stalk.unwrap();
    let mut c = tiggy(300.0);
    let at = DVec2::new(c.body.middle() + 240.0, 60.0);
    let ppm = c.body.ppm();
    let (mut fastest_near, mut coiled, mut last_x) = (0.0f64, 0.0f64, c.body.pos.x);
    let mut pounced = false;
    let seen = shake_for(&mut c, &world, at, 12.0, 12.0, |c| {
        let speed = (c.body.pos.x - last_x).abs() / TICK;
        last_x = c.body.pos.x;
        pounced |= c.activity() == SceneActivity::Falling;
        if pounced || c.activity() != SceneActivity::Hunting {
            return;
        }
        // The pointer is shaken 12 points either side of `at`.
        let gap = (at.x - c.body.hand().x).abs();
        if gap < stalk.near * ppm - 14.0 && gap > t.pounce_at * ppm + 14.0 {
            fastest_near = fastest_near.max(speed);
        }
        if gap <= t.pounce_at * ppm + 14.0 && speed < 1e-6 {
            coiled += TICK;
        }
    });
    let hunt = seen.iter().position(|&a| a == SceneActivity::Hunting);
    let hunt = hunt.unwrap_or_else(|| panic!("it hunts: {seen:?}"));
    assert_eq!(
        seen.get(hunt + 1),
        Some(&SceneActivity::Falling),
        "{seen:?}"
    );
    assert!(
        fastest_near <= stalk.speed * ppm + 1e-6,
        "it creeps near: {fastest_near}"
    );
    assert!(
        coiled >= stalk.wiggle.0 - TICK,
        "coiled only {coiled} s before the pounce"
    );
}

#[test]
fn a_tiggys_long_pounce_falls_short_and_it_plays_it_off_before_the_next() {
    let world = room();
    let mut c = tiggy(300.0);
    let at = DVec2::new(c.body.middle() + 240.0, 60.0);
    let ppm = c.body.ppm();
    let (mut flew, mut landed_gap, mut back_on_ground) = (false, None, None);
    let mut still_after = 0.0f64;
    let mut last_x = c.body.pos.x;
    let mut alert_after_landing = false;
    shake_for(&mut c, &world, at, 12.0, 14.0, |c| {
        let falling = c.activity() == SceneActivity::Falling;
        if falling {
            flew = true;
        } else if flew && landed_gap.is_none() {
            landed_gap = Some(at.x - c.body.hand().x);
            back_on_ground = Some(c.clock);
        }
        if let Some(t0) = back_on_ground {
            let moved = (c.body.pos.x - last_x).abs() > 1e-6;
            // (the tick it lands on still carries the last of the leap)
            let after = c.clock - t0;
            // Playing the miss off is no startle: no `!` over its head.
            if after < 1.3 && c.overhead(Attention::default()) == crate::behavior::Overhead::Alert {
                alert_after_landing = true;
            }
            if after > 1e-9 && after < 1.3 && (moved || falling) {
                still_after = f64::MAX;
            } else if still_after < f64::MAX {
                still_after = c.clock - t0;
            }
        }
        last_x = c.body.pos.x;
    });
    let gap = landed_gap.expect("it pounced and landed");
    // Its paws come down short of the pointer (shaken 12 points about it).
    assert!(gap > 0.1 * ppm, "landed {gap} points short");
    assert!(gap < 0.35 * ppm, "landed {gap} points short");
    // It stays put a moment, playing it off, before it goes on.
    assert!(still_after < f64::MAX, "it hunted on at once");
    assert!(
        !alert_after_landing,
        "a '!' over it as it plays the miss off"
    );
}
