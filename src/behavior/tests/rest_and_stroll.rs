//! Resting, strolling and dozing, and what it picks next.

use super::*;
use crate::behavior::doing::Stroll;
use crate::creature::Reaction;
use crate::creature::kind::CAILLOU;
use crate::creature::scene::SceneActivity;

#[test]
fn a_stroll_reaches_its_spot_and_rests_there() {
    let world = room();
    let mut c = jelly(300.0);
    c.go(Doing::Stroll(Stroll::to(500.0)));
    let mut seen_walking = false;
    run_with(&mut c, &world, 0.5, Attention::default(), |c| {
        seen_walking |= c.activity() == SceneActivity::Walking;
    });
    assert!(seen_walking);
    let speed = c.scene(Attention::default()).velocity.x;
    let expected = (Temperament::JELLY.stroll_speed * 150.0) as f32;
    assert!((speed - expected).abs() < 0.5, "{speed} vs {expected}");
    assert!(c.facing() > 0.0, "it faces where it goes");
    // 200 pt at 31.5 pt/s: about six seconds and a half.
    run(&mut c, &world, 7.0);
    assert_eq!(c.position().x, 500.0);
    assert_eq!(c.activity(), SceneActivity::Idle);
}

/// A caillou is heavy: it gets going over its `stroll_start`, then
/// waddles at its own, slower pace.
#[test]
fn a_caillou_gets_going_slowly() {
    let world = room();
    let t = &Temperament::CAILLOU;
    let mut c = Creature::new(300.0, CAILLOU.footprint(1.0), t, 1);
    c.go(Doing::Stroll(Stroll::to(700.0)));
    run(&mut c, &world, 0.15);
    let early = c.scene(Attention::default()).velocity.x;
    let pace = (t.stroll_speed * 150.0) as f32;
    assert!(early > 0.0 && early < 0.5 * pace, "{early} of {pace}");
    run(&mut c, &world, t.stroll_start + 0.2);
    let speed = c.scene(Attention::default()).velocity.x;
    assert!((speed - pace).abs() < 0.5, "{speed} vs {pace}");
    assert!(pace < (Temperament::JELLY.stroll_speed * 150.0) as f32);
}

#[test]
fn strolls_stay_between_the_walls() {
    let world = World::for_area(0.0, 600.0, 800.0, &Footprint::jelly(1.0));
    for seed in 0..20 {
        let mut c = Creature::new(world.left, Footprint::jelly(1.0), &Temperament::JELLY, seed);
        for _ in 0..12 {
            let next = c.start_stroll(&world);
            let target = match next {
                Doing::Stroll(s) => s.target,
                Doing::Roll(r) => r.target,
                other => panic!("a stroll starts: {other:?}"),
            };
            assert!((world.left..=world.right).contains(&target), "{target}");
            c.go(next);
            for _ in 0..600 {
                c.tick(TICK, &world, Attention::default());
                let x = c.position().x;
                assert!(x >= world.left - 1e-9 && x <= world.right + 1e-9, "{x}");
                if !matches!(c.doing, Doing::Stroll(_) | Doing::Roll(_)) {
                    break;
                }
            }
            c.go(Doing::Rest(Rest::for_secs(1000.0)));
        }
    }
}

#[test]
fn a_rest_never_picks_a_toy_during_a_focus_or_a_call() {
    let world = room();
    for hush in [Reaction::Focus, Reaction::Quiet] {
        let mut c = jelly(400.0);
        c.react(hush);
        c.tick(TICK, &world, Attention::default());
        for _ in 0..3000 {
            let next = c.choose_next(&world);
            assert!(
                !matches!(next, Doing::Eat(_) | Doing::Chase(_) | Doing::Hiccup(_)),
                "{next:?}"
            );
            assert!(c.toy.is_none() && c.foam.is_none());
        }
    }
    // Without them, it does now and then.
    let mut c = jelly(400.0);
    let toys = (0..3000)
        .filter(|_| {
            let next = c.choose_next(&world);
            c.toy = None;
            matches!(next, Doing::Eat(_) | Doing::Chase(_) | Doing::Hiccup(_))
        })
        .count();
    assert!(toys > 100, "{toys}");
}

#[test]
fn with_the_detail_view_open_it_only_rests_turned_toward_it() {
    let world = room();
    let open = Attention {
        panel_open: true,
        ..Attention::default()
    };
    // Near the right edge, strolling right: it stops and turns to the middle.
    let mut c = jelly(world.right - 20.0);
    c.go(Doing::Stroll(Stroll::to(world.right)));
    c.face(crate::behavior::Side::Right);
    run_with(&mut c, &world, 30.0, open, |c| {
        assert_eq!(c.activity(), SceneActivity::Idle);
    });
    assert_eq!(c.facing(), -1.0);
    // Dozing, it wakes for it.
    let mut c = jelly(400.0);
    c.go(Doing::Doze(crate::behavior::doing::Doze { left: 60.0 }));
    c.tick(TICK, &world, open);
    assert_eq!(c.activity(), SceneActivity::Idle);
}

#[test]
fn a_wake_ends_a_nap_but_a_yawn_does_not() {
    let world = room();
    let mut c = jelly(400.0);
    c.go(Doing::Doze(crate::behavior::doing::Doze { left: 100.0 }));
    c.react(Reaction::Sleepy);
    c.tick(TICK, &world, Attention::default());
    assert_eq!(c.activity(), SceneActivity::Sleeping);
    c.react(Reaction::Wake);
    c.tick(TICK, &world, Attention::default());
    assert_eq!(c.activity(), SceneActivity::Idle);
}

#[test]
fn a_minute_alone_on_a_wide_display_rests_strolls_and_dozes_inside_it() {
    let fp = Footprint::jelly(1.0);
    let world = World::for_area(0.0, 1440.0, 900.0, &fp);
    let mut c = Creature::new(600.0, fp, &Temperament::JELLY, SEED);
    let mut seen: Vec<SceneActivity> = vec![];
    for _ in 0..(60.0 / TICK) as usize {
        c.tick(TICK, &world, Attention::default());
        let p = c.position();
        assert!(p.x >= world.left && p.x <= world.right, "{p}");
        assert!(p.y >= 0.0 && p.y <= world.top, "{p}");
        let activity = c.activity();
        if !seen.contains(&activity) {
            seen.push(activity);
        }
    }
    for wanted in [
        SceneActivity::Idle,
        SceneActivity::Walking,
        SceneActivity::Sleeping,
    ] {
        assert!(seen.contains(&wanted), "{wanted:?} not in {seen:?}");
    }
}

/// Dice that, in this minute, rest, stroll and doze.
const SEED: u64 = 4;

#[test]
fn away_for_five_minutes_it_lies_down_and_sleeps_until_the_user_is_back() {
    let world = room();
    let mut c = Creature::new(400.0, Footprint::jelly(1.0), &Temperament::JELLY, SEED);
    c.set_away(true);
    c.react(Reaction::Sleepy);
    run(&mut c, &world, crate::behavior::drowse::AWAY_SLEEP - 1.0);
    assert!(!c.away.asleep, "not before five minutes");
    run(&mut c, &world, 30.0);
    // Whatever it was doing (a toy, a roll), it is down within the minute
    // and stays down.
    run_with(&mut c, &world, 120.0, Attention::default(), |c| {
        assert_eq!(c.activity(), SceneActivity::Sleeping);
    });
    c.set_away(false);
    c.react(Reaction::Wake);
    run(&mut c, &world, 0.5);
    assert_ne!(c.activity(), SceneActivity::Sleeping);
}
