//! The hoop chase and sleeping while the user is away.

use super::*;
use crate::behavior::drowse::AWAY_SLEEP;
use crate::creature::scene::SceneActivity;

/// Runs `c` with the pointer resting at `pointer` (floor-relative) until
/// `stop` says so or `seconds` pass; the activities its scene went through.
fn rest_pointer(
    c: &mut Creature,
    pointer: DVec2,
    seconds: f64,
    mut stop: impl FnMut(&Creature) -> bool,
) -> Vec<SceneActivity> {
    let world = room();
    let mut seen: Vec<SceneActivity> = vec![];
    for _ in 0..(seconds / TICK).round() as usize {
        c.see_pointer(Some(pointer));
        c.tick(TICK, &world, Attention::default());
        let activity = c.scene(Attention::default()).activity;
        if seen.last() != Some(&activity) {
            seen.push(activity);
        }
        if stop(c) {
            break;
        }
    }
    seen
}

#[test]
fn a_resting_pointer_gets_a_hoop_chase_through_the_hole() {
    let mut c = jelly(400.0);
    let pointer = DVec2::new(400.0 + 90.0 + 140.0, 100.0);
    let mut closest = f64::INFINITY;
    let mut landed = false;
    let seen = rest_pointer(&mut c, pointer, 600.0, |c| {
        if c.activity() == SceneActivity::Falling {
            let hole = c.body.origin() + DVec2::new(0.0, 0.31 * 150.0);
            closest = closest.min(hole.distance(pointer));
        }
        landed |= closest.is_finite() && c.activity() == SceneActivity::Idle;
        landed
    });
    assert!(seen.contains(&SceneActivity::ChasingHoop), "{seen:?}");
    assert!(landed, "it leapt and landed: {seen:?}");
    assert!(
        closest < 0.125 * 150.0,
        "the pointer went through the hole: {closest} pt off"
    );
    assert!(!c.hoop_chasing(), "one leap ends the game");
    assert!(c.captured_pointer().is_none(), "a hoop holds nothing");
}

#[test]
fn no_hoop_chase_for_a_pointer_on_the_floor() {
    let mut c = jelly(400.0);
    let seen = rest_pointer(&mut c, DVec2::new(650.0, 10.0), 300.0, |_| false);
    assert!(!seen.contains(&SceneActivity::ChasingHoop), "{seen:?}");
}

#[test]
fn away_long_enough_it_sleeps_until_the_user_is_back() {
    let world = room();
    let mut c = Creature::new(400.0, Footprint::jelly(1.0), &Temperament::JELLY, 5);
    c.set_away(true);
    run(&mut c, &world, AWAY_SLEEP - 10.0);
    assert!(!c.away.asleep, "not yet (it may nap on its own)");
    run(&mut c, &world, 60.0);
    assert_eq!(c.activity(), SceneActivity::Sleeping);
    run(&mut c, &world, 600.0);
    assert_eq!(
        c.activity(),
        SceneActivity::Sleeping,
        "it sleeps while away"
    );
    // A reaction does not wake it while the user is away.
    c.react(crate::creature::Reaction::Curious);
    run(&mut c, &world, 1.0);
    assert_eq!(c.activity(), SceneActivity::Sleeping);
    c.set_away(false);
    assert_eq!(c.activity(), SceneActivity::Idle, "back: awake");
    assert!(!c.is_away());
}

#[test]
fn kept_busy_while_away_it_stays_up() {
    let world = room();
    let mut c = Creature::new(400.0, Footprint::jelly(1.0), &Temperament::JELLY, 5);
    c.set_away(true);
    let busy = Attention {
        working: true,
        ..Attention::default()
    };
    run_with(&mut c, &world, AWAY_SLEEP + 30.0, busy, |_| {});
    assert!(!c.away.asleep);
}
