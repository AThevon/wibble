//! The dish, the marble and the suds.

use super::*;
use crate::behavior::foam::DRY_AFTER;
use crate::behavior::toys::{
    self, DISH_STAND, FOAM_AWAY, FOAM_BUBBLES, HICCUP_SECONDS, MARBLE_RADIUS, MARBLE_ROUNDS,
    PLAY_DROP, PLAY_SECONDS, ToyOut,
};
use crate::behavior::{Side, ToyView};
use crate::creature::Reaction;
use crate::creature::scene::{SceneActivity, ToyKind};

fn wide() -> World {
    World::for_area(0.0, 1600.0, 800.0, &Footprint::jelly(1.0))
}

fn dish(c: &Creature) -> Option<ToyView> {
    c.props()
        .into_iter()
        .find(|t| matches!(t.kind, ToyKind::Dish { .. }))
}

fn marble(c: &Creature) -> Option<ToyView> {
    c.props()
        .into_iter()
        .find(|t| matches!(t.kind, ToyKind::Marble { .. }))
}

/// Once it is back to resting, it stays so: no second toy in the test.
fn keep_resting(c: &mut Creature) {
    if let Doing::Rest(rest) = &mut c.doing {
        rest.left = 1000.0;
    }
}

#[test]
fn the_jelly_waddles_to_its_dish_and_eats_the_three_berries() {
    let world = wide();
    let mut c = jelly(600.0);
    assert!(c.serve_dish(&world));
    let served = dish(&c).unwrap();
    let away = (served.x - c.body.middle()).abs();
    assert!(away > 120.0, "set down a little way off: {away}");
    assert_eq!(served.kind, ToyKind::Dish { berries: 3 });
    assert!(!served.held);
    // It walks there: the scene says so.
    c.tick(TICK, &world, Attention::default());
    assert_eq!(c.activity(), SceneActivity::Walking);
    let mut eating_at = None;
    let mut berries = Vec::new();
    run_with(&mut c, &world, 20.0, Attention::default(), |c| {
        let scene = c.scene(Attention::default());
        if let Some(toy) = scene.toy.filter(|t| t.held) {
            eating_at.get_or_insert((c.body.middle(), c.body.side, toy.position.x));
            if let ToyKind::Dish { berries: b } = toy.kind
                && berries.last() != Some(&b)
            {
                berries.push(b);
            }
        }
        keep_resting(c);
    });
    let (middle, side, rel) = eating_at.expect("it ate");
    // The dish under its berry hand (`socket_hand_R`: screen left facing right).
    assert!(
        (f64::from(rel).abs() - DISH_STAND * 150.0).abs() < 1.0,
        "{rel}"
    );
    assert_eq!(side == Side::Right, rel < 0.0);
    assert!((middle + f64::from(rel) - served.x).abs() < 1.0);
    assert_eq!(berries, vec![3, 2, 1, 0]);
    assert!(dish(&c).is_none(), "the empty dish has gone");
    assert_eq!(c.toy, None);
}

#[test]
fn a_marble_rolls_in_and_the_jelly_plays_three_rounds_then_lets_it_be() {
    let world = wide();
    let mut c = jelly(500.0);
    assert!(c.roll_marble(&world));
    let first = marble(&c).unwrap();
    assert!(
        first.x > c.body.middle() + 300.0,
        "from the far edge: {}",
        first.x
    );
    let (mut playing, mut held, mut dropped_in_air, mut rolled) = (0.0, 0.0, false, false);
    let mut rounds_seen = 0;
    let mut was_playing = false;
    run_with(&mut c, &world, 60.0, Attention::default(), |c| {
        let scene = c.scene(Attention::default());
        let now = scene.activity == SceneActivity::Playing;
        if now {
            playing += TICK;
            if !was_playing {
                rounds_seen += 1;
            }
        }
        was_playing = now;
        if let Some(toy) = scene.toy {
            if toy.held {
                held += TICK;
                assert_eq!(scene.activity, SceneActivity::Playing);
            } else if now && toy.position.y > 100.0 {
                dropped_in_air = true;
            }
        }
        if marble(c).is_some_and(|m| m.spin.abs() > 1.0) {
            rolled = true;
        }
        keep_resting(c);
    });
    assert_eq!(rounds_seen, MARBLE_ROUNDS as usize);
    assert!((playing - PLAY_SECONDS * 3.0).abs() < 0.2, "{playing}");
    assert!((held - PLAY_DROP * 3.0).abs() < 0.2, "{held}");
    assert!(dropped_in_air, "it drops off the loop");
    assert!(rolled);
    assert!(marble(&c).is_none(), "popped at the end");
    assert_ne!(c.activity(), SceneActivity::Chasing);
}

/// A loose marble at `x`, `y` going `vx`, by a dozing jelly.
fn by_a_marble(x: f64, y: f64, vx: f64) -> Creature {
    let mut c = jelly(200.0);
    c.toy = Some(ToyOut::Marble(toys::test_marble(x, y, vx)));
    c.go(Doing::Doze(crate::behavior::doing::Doze { left: 1000.0 }));
    c
}

fn marble_vx(c: &Creature) -> f64 {
    c.scene_toy(DVec2::ZERO)
        .map_or(f64::NAN, |t| f64::from(t.velocity.x))
}

#[test]
fn the_marble_bounces_and_comes_to_rest_on_the_floor() {
    let world = wide();
    let mut c = by_a_marble(400.0, 120.0, 200.0);
    let (mut bounces, mut falling, mut rested) = (0, false, false);
    let mut before = 120.0;
    for _ in 0..150 {
        c.tend_toys(TICK, &world);
        let Some(m) = marble(&c) else { break };
        assert!(m.y >= 0.0);
        // It touches the floor inside a tick: seen as going up after down.
        if falling && m.y >= before {
            bounces += 1;
        }
        falling = m.y < before;
        before = m.y;
        rested |= m.y == 0.0 && marble_vx(&c).abs() < 1e-6;
    }
    assert!(bounces >= 2, "{bounces}");
    assert!(rested, "rolled to a stop");
}

/// A sprig's dandelion puff let go up in the air floats down slowly, the
/// air slowing it across, and settles where it lands, near: no bounce, no
/// roll away (docs/sprig.md, "Its play").
#[test]
fn a_dandelion_puff_floats_down_and_settles_near() {
    let world = wide();
    let mut c = by_a_marble(400.0, 110.0, 90.0);
    if let Some(ToyOut::Marble(m)) = &mut c.toy {
        m.look = crate::creature::scene::ToyLook::Dandelion;
        m.vy = 75.0;
    }
    let (mut landed_at, mut x_then, mut fastest) = (None, 0.0, 0.0_f64);
    // Six seconds: landed, and lying there still (it goes after five).
    for i in 0..180 {
        c.tend_toys(TICK, &world);
        let Some(m) = marble(&c) else { break };
        if let Some(ToyOut::Marble(toy)) = &c.toy {
            fastest = fastest.max(-toy.vy);
        }
        if m.y == 0.0 && landed_at.is_none() {
            landed_at = Some(i as f64 * TICK);
            x_then = m.x;
        }
    }
    let landed = landed_at.expect("it lands");
    // 110 points up at 150 points a metre: a marble falls in a quarter of
    // a second, a puff floats down over more than a second and a half.
    assert!(landed > 1.5, "floated down in {landed} s");
    assert!(fastest <= 0.4 * 150.0 + 1e-6, "fell at {fastest} pt/s");
    let m = marble(&c).expect("still there, settled by it");
    assert_eq!(m.y, 0.0);
    assert!(m.x - 400.0 < 70.0, "drifted only a little: {}", m.x - 400.0);
    assert!((m.x - x_then).abs() < 6.0, "settled where it landed");
}

#[test]
fn a_quick_pointer_flicks_the_marble() {
    let world = wide();
    let mut c = by_a_marble(400.0, 0.0, 0.0);
    let r = MARBLE_RADIUS * 150.0;
    c.see_pointer(Some(DVec2::new(370.0, r)));
    c.clock += TICK;
    c.see_pointer(Some(DVec2::new(400.0, r)));
    c.tend_toys(TICK, &world);
    assert!(marble_vx(&c) > 300.0, "{}", marble_vx(&c));
}

#[test]
fn the_jelly_hiccups_suds_beside_it_and_they_scrub_away_bubble_by_bubble() {
    let world = wide();
    let mut c = jelly(500.0);
    c.face(Side::Right);
    assert!(c.hiccup());
    run(&mut c, &world, HICCUP_SECONDS - 0.1);
    assert!(c.props().is_empty(), "not landed yet");
    run(&mut c, &world, 0.2);
    let pile = c.props()[0];
    assert_eq!(pile.kind, ToyKind::Foam { left: FOAM_BUBBLES });
    let off = pile.x - c.body.middle();
    assert!(
        (off - FOAM_AWAY * 150.0).abs() < 1.0,
        "beside it, ahead: {off}"
    );
    c.tap_suds();
    let ToyKind::Foam { left } = c.props()[0].kind else {
        panic!()
    };
    assert!(left < FOAM_BUBBLES && left > 0);
    for _ in 0..4 {
        c.tap_suds();
    }
    assert_eq!(c.props()[0].kind, ToyKind::Foam { left: 0 });
    run(&mut c, &world, 1.0);
    assert!(c.props().is_empty());
}

#[test]
fn by_its_suds_the_jelly_stays_awake_watches_them_and_is_proud_once_clean() {
    let world = wide();
    let mut c = jelly(500.0);
    c.face(Side::Right);
    assert!(c.hiccup());
    run(&mut c, &world, HICCUP_SECONDS + 0.2);
    // Its scene shows the pile, to watch and wince at.
    assert!(matches!(
        c.scene(Attention::default()).toy.map(|t| t.kind),
        Some(ToyKind::Foam { .. })
    ));
    // A minute and more of picks, before it dries: never asleep, never off
    // on a stroll.
    run_with(&mut c, &world, DRY_AFTER - 5.0, Attention::default(), |c| {
        assert_eq!(c.activity(), SceneActivity::Idle, "stays by its suds");
    });
    for _ in 0..8 {
        c.tap_suds();
    }
    c.tick(TICK, &world, Attention::default());
    assert_eq!(
        c.scene(Attention::default()).reaction.map(|r| r.reaction),
        Some(Reaction::Done)
    );
}

#[test]
fn a_toy_waits_for_a_free_jelly_on_the_floor() {
    let world = wide();
    let mut c = jelly(500.0);
    c.lift();
    assert!(!c.serve_dish(&world));
    assert!(!c.roll_marble(&world));
    let mut c = jelly(500.0);
    assert!(c.serve_dish(&world));
    assert!(!c.roll_marble(&world), "one toy at a time");
}

#[test]
fn a_kind_plays_with_its_own_toys_only() {
    use crate::creature::kind::{CAILLOU, TIGGY};
    use crate::creature::scene::ToyLook;
    let world = wide();
    // Tiggy: its two balls, no dish, no suds.
    let mut c = jelly(500.0);
    c.set_toys(TIGGY.toys);
    assert!(!c.serve_dish(&world), "no dish");
    assert!(!c.hiccup(), "no suds");
    assert!(!c.roll_ball(&world, ToyLook::Marble), "not its ball");
    assert!(c.roll_ball(&world, ToyLook::Feather));
    assert_eq!(
        marble(&c).map(|m| m.kind),
        Some(ToyKind::Marble {
            look: ToyLook::Feather
        })
    );
    // The feather skates, rocking, never rolling over.
    let pose = marble(&c).unwrap().pose(150.0);
    assert!(pose.rotation.angle_between(glam::Quat::IDENTITY) < 0.5);
    // Its first ball is the one rolled by default.
    let mut c = jelly(500.0);
    c.set_toys(TIGGY.toys);
    assert!(c.roll_marble(&world));
    assert_eq!(
        marble(&c).map(|m| m.kind),
        Some(ToyKind::Marble {
            look: ToyLook::Yarn
        })
    );
    // Caillou: its crystals and its pebble, no suds.
    let mut c = jelly(500.0);
    c.set_toys(CAILLOU.toys);
    assert!(!c.hiccup());
    assert!(c.serve_dish(&world));
    let mut c = jelly(500.0);
    c.set_toys(CAILLOU.toys);
    assert!(c.roll_marble(&world));
    assert_eq!(
        marble(&c).map(|m| m.kind),
        Some(ToyKind::Marble {
            look: ToyLook::Pebble
        })
    );
}

#[test]
fn by_itself_it_takes_out_only_its_own_toys() {
    use crate::creature::kind::TIGGY;
    use crate::creature::scene::ToyLook;
    let world = wide();
    let mut c = Creature::new(500.0, Footprint::jelly(1.0), &Temperament::TIGGY, 3);
    c.set_toys(TIGGY.toys);
    let mut looks = std::collections::HashSet::new();
    for _ in 0..4000 {
        c.toy = None;
        c.foam = None;
        c.go(Doing::Rest(Rest::for_secs(1000.0)));
        let next = c.choose_next(&world);
        assert!(
            !matches!(next, Doing::Eat(_) | Doing::Hiccup(_)),
            "{next:?}"
        );
        if let Some(ToyKind::Marble { look }) = marble(&c).map(|view| view.kind) {
            looks.insert(look);
        }
    }
    assert_eq!(
        looks,
        [ToyLook::Yarn, ToyLook::Feather].into_iter().collect(),
        "both its balls, by turns"
    );
}

#[test]
fn a_swap_drops_the_toy_out_the_new_kind_cannot_show() {
    use crate::creature::kind::{CAILLOU, MELOW, TIGGY};
    let world = wide();
    // The jelly's marble, then Tiggy: gone, and it stops going after it.
    let mut c = jelly(500.0);
    assert!(c.roll_marble(&world));
    c.tick(TICK, &world, Attention::default());
    c.set_toys(TIGGY.toys);
    assert!(marble(&c).is_none());
    assert!(!matches!(c.doing, Doing::Chase(_) | Doing::Play(_)));
    // The jelly's dish, then Melow's juice tray: not the same dish.
    let mut c = jelly(500.0);
    assert!(c.serve_dish(&world));
    c.set_toys(MELOW.toys);
    assert!(dish(&c).is_none());
    assert!(!matches!(c.doing, Doing::Eat(_)));
    // Its own ball stays out across a swap to itself.
    let mut c = jelly(500.0);
    c.set_toys(CAILLOU.toys);
    assert!(c.roll_marble(&world));
    c.set_toys(CAILLOU.toys);
    assert!(marble(&c).is_some());
}
